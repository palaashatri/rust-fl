use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use flatlaf::json::{self, Json};
use flatlaf::util::logging;

/// Information about a theme.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IJThemeInfo {
    pub name: String,
    /// File name in folder `themes` of `flatlaf-intellij-themes`.
    pub resource_name: Option<String>,
    pub discontinued: bool,
    pub dark: bool,
    pub license: Option<String>,
    pub license_file: Option<String>,
    pub plugin_url: Option<String>,
    pub source_code_url: Option<String>,
    pub source_code_path: Option<String>,
    pub theme_file: Option<PathBuf>,
    pub laf_class_name: Option<String>,
}

impl IJThemeInfo {
    pub fn core(name: &str, dark: bool, laf_class_name: &str) -> IJThemeInfo {
        IJThemeInfo { name: name.to_string(), dark, laf_class_name: Some(laf_class_name.to_string()), ..Default::default() }
    }

    pub fn tooltip(&self) -> String {
        if let Some(f) = &self.theme_file {
            return f.display().to_string();
        }
        match &self.license {
            None => self.name.clone(),
            Some(l) => format!("Name: {}\nLicense: {l}\nSource Code: {}", self.name, self.source_code_url.as_deref().unwrap_or("")),
        }
    }
}

#[derive(Default)]
pub struct IJThemesManager {
    pub bundled_themes: Vec<Rc<IJThemeInfo>>,
    pub more_themes: Vec<Rc<IJThemeInfo>>,
    last_modified: Vec<(PathBuf, Option<SystemTime>)>,
}

fn last_modified(f: &Path) -> Option<SystemTime> {
    f.metadata().and_then(|m| m.modified()).ok()
}

fn sort(themes: &mut [Rc<IJThemeInfo>]) {
    themes.sort_by_key(|t| t.name.to_lowercase());
}

impl IJThemesManager {
    /// Loads infos from `themes.json` (sorted by name).
    pub fn load_bundled_themes(&mut self) {
        self.bundled_themes.clear();
        let themes = match json::parse(include_str!("../../resources/intellijthemes/themes.json")) {
            Ok(Json::Object(o)) => o,
            Ok(_) => return,
            Err(e) => return logging::severe(&format!("themes.json: {e}")),
        };
        for (resource_name, value) in &themes {
            let s = |key: &str| value.get(key).and_then(Json::as_str).map(str::to_string);
            let b = |key: &str| s(key).as_deref() == Some("true");
            self.bundled_themes.push(Rc::new(IJThemeInfo {
                name: s("name").unwrap_or_default(),
                resource_name: Some(resource_name.clone()),
                discontinued: b("discontinued"),
                dark: b("dark"),
                license: s("license"),
                license_file: s("licenseFile"),
                plugin_url: s("pluginUrl"),
                source_code_url: s("sourceCodeUrl"),
                source_code_path: s("sourceCodePath"),
                theme_file: None,
                laf_class_name: s("lafClassName"),
            }));
        }
        sort(&mut self.bundled_themes);
    }

    /// Searches for `*.theme.json` and `*.properties` files in the current directory.
    pub fn load_themes_from_directory(&mut self) {
        self.last_modified.clear();
        self.more_themes.clear();
        let Ok(dir) = std::env::current_dir() else { return };
        let Ok(files) = std::fs::read_dir(&dir) else { return };
        self.last_modified.push((dir.clone(), last_modified(&dir)));
        for f in files.flatten().map(|f| f.path()) {
            let file_name = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let Some(name) = file_name.strip_suffix(".properties").or_else(|| file_name.strip_suffix(".theme.json")) else { continue };
            self.last_modified.push((f.clone(), last_modified(&f)));
            self.more_themes.push(Rc::new(IJThemeInfo { name: name.to_string(), theme_file: Some(f), ..Default::default() }));
        }
        sort(&mut self.more_themes);
    }

    pub fn have_themes_from_directory_changed(&self) -> bool {
        self.last_modified.iter().any(|(f, t)| last_modified(f) != *t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn bundled_themes() {
        let mut m = IJThemesManager::default();
        m.load_bundled_themes();
        assert!(m.bundled_themes.len() >= 40);
        let mut names = HashSet::new();
        for t in &m.bundled_themes {
            assert!(names.insert(&t.name), "duplicate name '{}'", t.name);
            let class_name = t.laf_class_name.as_deref().expect("class name");
            let info = flatlaf_intellij_themes::FLAT_ALL_IJ_THEMES.iter().find(|i| i.class_name == class_name);
            assert_eq!(info.map(|i| i.dark), Some(t.dark), "{}", t.name);
        }
    }
}
