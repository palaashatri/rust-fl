//! Tools for the bundled IntelliJ themes: ports of `IJThemesClassGenerator`, `IJThemesDump`,
//! `IJThemesDuplicateNameChecker` and `IJThemesUpdater`.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use flatlaf::defaults::loader::KEY_PROPERTIES;
use flatlaf::json::{self, Json};
use flatlaf::laf::system_properties;
use flatlaf::{laf, ui_manager as uim, Value};
use flatlaf_demo::intellijthemes::{IJThemeInfo, IJThemesManager};

use super::{key_prefix, root_dir, write_file};

fn themes_dir() -> PathBuf {
    root_dir().join("flatlaf-intellij-themes/themes")
}

/// Bundled themes; themes in sub folders are at the end.
fn themes() -> Vec<Rc<IJThemeInfo>> {
    let mut m = IJThemesManager::default();
    m.load_bundled_themes();
    let mut themes = m.bundled_themes;
    themes.retain(|t| t.resource_name.is_some());
    themes.sort_by_key(|t| t.resource_name.as_ref().is_some_and(|n| n.contains('/')));
    themes
}

//---- IJThemesClassGenerator ----

pub fn generated_file() -> PathBuf {
    root_dir().join("flatlaf-intellij-themes/src/themes.rs")
}

/// Creates the list of themes in crate `flatlaf-intellij-themes` and
/// a Markdown table from `themes.json`.
pub fn generate() -> (String, String) {
    let mut code = String::from("// Generated with `flatlaf-tools generate-intellij-themes`. DO NOT MODIFY.\n\nuse crate::ij_themes;\n\nij_themes! {\n");
    let mut table = String::from("Name | Class\n-----|------\n");
    for t in themes() {
        let (Some(resource), Some(url)) = (&t.resource_name, &t.source_code_url) else { continue };
        let folder = resource.split_once('/').map(|(f, _)| f);
        let name = t.name.split_once('/').map_or(t.name.as_str(), |(_, n)| n.trim());
        let material = folder == Some("material-theme-ui-lite");
        let mut ty = String::from(if material { "FlatMT" } else { "Flat" });
        for word in name.split([' ', '-']) {
            let mut chars = word.chars();
            ty.extend(chars.next().map(|c| c.to_ascii_uppercase()));
            ty.push_str(chars.as_str());
        }
        ty += "IJTheme";
        let name = format!("{name}{}", if material { " (Material)" } else { "" });
        let class = format!("com.formdev.flatlaf.intellijthemes{}.{ty}", folder.map(|f| format!(".{}", f.replace('-', ""))).unwrap_or_default());
        let _ = writeln!(code, "    {ty}, \"{name}\", \"{class}\", {}, \"{resource}\";", t.dark);
        let _ = writeln!(table, "[{name}]({url}) | `flatlaf_intellij_themes::{ty}`");
    }
    code += "}\n";
    (code, table)
}

//---- IJThemesDump ----

/// The properties that are created from an IntelliJ theme are stored in the UI defaults.
pub fn enable_properties_recording() {
    system_properties::set(KEY_PROPERTIES, "true");
}

/// Dumps the properties of an IntelliJ theme to folder `dir` whenever such a theme is installed.
pub fn install(dir: &Path) {
    enable_properties_recording();
    let dir = dir.to_path_buf();
    uim::add_property_change_listener(move |name, _, _| {
        let Some(laf) = uim::look_and_feel().filter(|_| name == "lookAndFeel") else { return };
        let class_name = laf.class_name();
        let name = match class_name.strip_prefix("com.formdev.flatlaf.intellijthemes.") {
            Some(n) => n.rsplit('.').next().unwrap_or(n).to_string(),
            None if class_name.contains("IntelliJTheme") => laf.name(),
            None => return,
        };
        if let Some(Err(e)) = dump_properties().map(|s| write_file(&dir.join(format!("{name}.properties")), &s)) {
            flatlaf::util::logging::severe(&e);
        }
    });
}

/// Properties of the current theme in the format of FlatLaf properties files.
/// Returns `None` if recording is not enabled.
pub fn dump_properties() -> Option<String> {
    let Value::StrMap(properties) = uim::get(KEY_PROPERTIES) else { return None };
    let mut s = format!("@baseTheme = {}\n", if laf::is_laf_dark() { "dark" } else { "light" });
    let mut last_prefix = None;
    for (key, value) in properties.iter().collect::<BTreeMap<_, _>>() {
        let prefix = key_prefix(key);
        if last_prefix != Some(prefix) {
            last_prefix = Some(prefix);
            let _ = write!(s, "\n\n#---- {prefix} ----\n\n");
        }
        let _ = writeln!(s, "{key:<50} = {}", value.replace(';', "; \\\n\t"));
    }
    Some(s)
}

//---- IJThemesDuplicateNameChecker ----

/// Names that are used in more than one theme file. This is important because
/// the names are used for theme specific UI defaults.
pub fn duplicate_names() -> Result<Vec<String>, String> {
    let mut names = HashSet::new();
    let mut duplicates = Vec::new();
    for t in themes() {
        let (Some(resource), Some(_), Some(_)) = (&t.resource_name, &t.source_code_url, &t.source_code_path) else { continue };
        let text = std::fs::read_to_string(themes_dir().join(resource)).map_err(|e| format!("{resource}: {e}"))?;
        let name = theme_name(&text).map_err(|e| format!("{resource}: {e}"))?;
        if !names.insert(name.clone()) {
            duplicates.push(name);
        }
    }
    Ok(duplicates)
}

fn theme_name(text: &str) -> Result<String, String> {
    let json = json::parse(text).map_err(|e| e.to_string())?;
    json.get("name").and_then(Json::as_str).map(String::from).ok_or_else(|| "not a theme".to_string())
}

//---- IJThemesUpdater ----

/// Address from which a theme can be downloaded.
fn download_url(t: &IJThemeInfo) -> Option<String> {
    let mut url = format!("{}/{}", t.source_code_url.as_ref()?, t.source_code_path.as_ref()?);
    if url.contains("github.com") {
        url += "?raw=true";
    } else if url.contains("gitlab.com") {
        url = url.replace("/blob/", "/raw/");
    }
    Some(url.replace(' ', "%20"))
}

/// Downloads all themes from the source code repositories (requires the program `curl`).
/// Returns `false` if a theme could not be updated.
pub fn update() -> bool {
    let mut ok = true;
    for t in themes().iter().filter(|t| !t.discontinued) {
        let (Some(url), Some(resource)) = (download_url(t), &t.resource_name) else {
            println!("    {} NOT downloaded. Needs manual update from release on JetBrains Plugin portal.", t.name);
            continue;
        };
        println!("Download {url}");
        if let Err(e) = download(&url, &themes_dir().join(resource)) {
            eprintln!("    {e}");
            ok = false;
        }
    }
    ok
}

fn download(url: &str, file: &Path) -> Result<(), String> {
    let out = std::process::Command::new("curl").args(["--fail", "--silent", "--show-error", "--location", "--proto", "=https", "--", url]).output().map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let text = String::from_utf8(out.stdout).map_err(|e| e.to_string())?;
    // do not replace the theme with something else
    theme_name(text.trim_start_matches('\u{feff}'))?;
    write_file(file, &text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_list_is_up_to_date() {
        let (code, table) = generate();
        assert_eq!(std::fs::read_to_string(generated_file()).unwrap(), code);
        assert_eq!(table.lines().count(), 2 + flatlaf_intellij_themes::FLAT_ALL_IJ_THEMES.len());
    }

    #[test]
    fn duplicate_theme_names() {
        // same as in the Java version
        assert_eq!(duplicate_names(), Ok(["Dracula", "Solarized Dark", "Solarized Light"].map(String::from).to_vec()));
    }

    #[test]
    fn download_urls() {
        let t = |url: &str, path: &str| IJThemeInfo { source_code_url: Some(url.into()), source_code_path: Some(path.into()), ..Default::default() };
        assert_eq!(download_url(&t("https://github.com/a/b", "blob/master/x y.json")).as_deref(), Some("https://github.com/a/b/blob/master/x%20y.json?raw=true"));
        assert_eq!(download_url(&t("https://gitlab.com/a/b", "blob/master/x.json")).as_deref(), Some("https://gitlab.com/a/b/raw/master/x.json"));
        assert_eq!(download_url(&IJThemeInfo::default()), None);
    }

    #[test]
    fn properties() {
        enable_properties_recording();
        flatlaf_intellij_themes::FlatArcIJTheme::setup();
        let s = dump_properties().unwrap();
        system_properties::clear(KEY_PROPERTIES);
        assert!(s.starts_with("@baseTheme = light\n\n\n#----"), "{}", &s[..200]);
        assert!(s.contains("\n#---- Button ----\n\nButton."), "{s}");
    }
}
