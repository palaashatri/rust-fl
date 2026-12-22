//! Properties of the base themes of the edited themes (port of `FlatThemePropertiesBaseManager`).

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::rc::{Rc, Weak};

use flatlaf::defaults::properties::Properties;
use flatlaf::laf::icon_colors::FlatIconColors;
use flatlaf::laf::{self, resources};

use crate::properties_support::{is_dark, BasePropertyProvider, PropertiesSupport};

const CORE_THEMES: &[&str] = &["FlatLaf", "FlatLightLaf", "FlatDarkLaf", "FlatIntelliJLaf", "FlatDarculaLaf", "FlatMacLightLaf", "FlatMacDarkLaf"];

type Providers = RefCell<HashMap<String, Weak<PropertiesSupport>>>;

#[derive(Default)]
pub struct PropertiesBaseManager {
    providers: Rc<Providers>,
}

impl PropertiesBaseManager {
    /// Creates the provider for an opened file.
    pub fn create(&self, file: &Path, support: &Rc<PropertiesSupport>) -> Rc<dyn BasePropertyProvider> {
        let name = file.file_name().unwrap_or_default().to_string_lossy().trim_end_matches(".properties").to_string();
        let is_core_theme = file.parent().is_some_and(|p| p.to_string_lossy().replace('\\', "/").ends_with("/com/formdev/flatlaf"));
        self.providers.borrow_mut().insert(name.clone(), Rc::downgrade(support));
        Rc::new(Provider { core_base_theme: core_base_theme(&name), name, is_core_theme, providers: self.providers.clone() })
    }

    pub fn clear(&self) {
        self.providers.borrow_mut().clear();
    }
}

fn core_themes() -> Rc<HashMap<&'static str, Properties>> {
    thread_local!(static THEMES: Rc<HashMap<&'static str, Properties>> = Rc::new(
        CORE_THEMES.iter().map(|&n| (n, Properties::parse(resources::core_properties(n).unwrap_or_default()))).collect()
    ));
    THEMES.with(Rc::clone)
}

/// All keys that are defined in core themes (without platform and light/dark prefixes).
pub fn defined_core_keys() -> Rc<BTreeSet<String>> {
    fn load() -> BTreeSet<String> {
        let special = laf::ui_key_special_prefixes();
        let mut result = BTreeSet::new();
        for properties in core_themes().values() {
            'keys: for key in properties.keys() {
                if key.starts_with("*.") || key.starts_with('@') {
                    continue;
                }
                let mut key = key.as_str();
                while key.starts_with('[') {
                    let Some(close) = key.find(']') else { continue 'keys };
                    if special.iter().any(|p| *p == key[..close + 1]) {
                        break; // keep special prefix
                    }
                    key = &key[close + 1..];
                }
                result.insert(key.to_string());
            }
        }
        result
    }
    thread_local!(static KEYS: Rc<BTreeSet<String>> = Rc::new(load()));
    KEYS.with(Rc::clone)
}

fn core_base_theme(name: &str) -> Option<&'static str> {
    Some(match name {
        "FlatLightLaf" => "light",
        "FlatDarkLaf" => "dark",
        "FlatIntelliJLaf" => "intellij",
        "FlatDarculaLaf" => "darcula",
        "FlatMacLightLaf" => "maclight",
        "FlatMacDarkLaf" => "macdark",
        _ => return None,
    })
}

fn base_files(name: &str, base_theme: &str) -> &'static [&'static str] {
    match name {
        // core themes
        "FlatLightLaf" | "FlatDarkLaf" => &["FlatLaf"],
        "FlatIntelliJLaf" | "FlatMacLightLaf" => &["FlatLightLaf", "FlatLaf"],
        "FlatDarculaLaf" | "FlatMacDarkLaf" => &["FlatDarkLaf", "FlatLaf"],
        // custom themes based on core themes
        _ => {
            let files: &[&str] = match base_theme {
                "dark" => &["FlatDarkLaf", "FlatLaf"],
                "intellij" => &["FlatIntelliJLaf", "FlatLightLaf", "FlatLaf"],
                "darcula" => &["FlatDarculaLaf", "FlatDarkLaf", "FlatLaf"],
                "maclight" => &["FlatMacLightLaf", "FlatLightLaf", "FlatLaf"],
                "macdark" => &["FlatMacDarkLaf", "FlatDarkLaf", "FlatLaf"],
                _ => &["FlatLightLaf", "FlatLaf"],
            };
            // exclude base properties if editing base properties
            if name == "FlatLaf" {
                &files[..files.len() - 1]
            } else {
                files
            }
        }
    }
}

struct Provider {
    name: String,
    is_core_theme: bool,
    core_base_theme: Option<&'static str>,
    providers: Rc<Providers>,
}

impl Provider {
    fn opened(&self, base_file: &str) -> Option<Rc<PropertiesSupport>> {
        self.providers.borrow().get(base_file)?.upgrade()
    }
}

impl BasePropertyProvider for Provider {
    fn property(&self, key: &str, base_theme: &str) -> Option<String> {
        // override base theme for core themes
        let base_theme = self.core_base_theme.unwrap_or(base_theme);
        let base_files = base_files(&self.name, base_theme);

        // search in opened editors
        let get = |p: &Properties| p.get(key).map(str::to_string);
        if let Some(v) = base_files.iter().find_map(|f| get(&*self.opened(f)?.properties())) {
            return Some(v);
        }

        // search in core themes
        if !self.is_core_theme {
            let themes = core_themes();
            let names = std::iter::once(self.name.as_str()).chain(base_files.iter().copied());
            if let Some(v) = names.filter_map(|n| themes.get(n)).find_map(get) {
                return Some(v);
            }
        }

        // search in icon colors
        if key.starts_with("Actions.") || key.starts_with("Objects.") {
            let dark = is_dark(base_theme);
            return FlatIconColors::values().iter().find(|c| c.key == key && (c.light != dark || c.dark == dark)).map(|c| format!("#{:06x}", c.rgb));
        }
        None
    }

    fn add_all_keys(&self, all_keys: &mut HashSet<String>, base_theme: &str) {
        let base_files = base_files(&self.name, self.core_base_theme.unwrap_or(base_theme));

        // search in opened editors
        for f in base_files {
            if let Some(support) = self.opened(f) {
                all_keys.extend(support.properties().keys().cloned());
            }
        }

        // search in core themes
        if !self.is_core_theme {
            let themes = core_themes();
            for p in std::iter::once(self.name.as_str()).chain(base_files.iter().copied()).filter_map(|n| themes.get(n)) {
                all_keys.extend(p.keys().cloned());
            }
        }

        // icon colors
        all_keys.extend(FlatIconColors::values().iter().map(|c| c.key.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flatlaf::swing::document::Document;

    #[test]
    fn base_properties() {
        let m = PropertiesBaseManager::default();
        let support = |name: &str, text: &str| {
            let s = PropertiesSupport::new(Rc::new(Document::plain(text)));
            s.set_base_property_provider(m.create(Path::new(name), &s));
            s
        };
        let my = support("/themes/MyTheme.properties", "@baseTheme = dark\nfoo = 1");
        assert_eq!(my.property("foo").as_deref(), Some("1"));
        // core theme
        assert_eq!(my.property("@background").as_deref(), Some("#3c3f41"));
        assert_eq!(my.property("Actions.Red").as_deref(), Some("#c75450"));
        assert!(my.all_keys().contains("Button.background") && my.all_keys().contains("foo"));

        // base theme that is opened in another editor
        let dark = support("/themes/FlatDarkLaf.properties", "@background = #123456");
        assert_eq!(my.property("@background").as_deref(), Some("#123456"));
        assert_eq!(dark.property("Actions.Red").as_deref(), Some("#c75450"));

        let light = support("/themes/Other.properties", "");
        assert_eq!(light.property("Actions.Red").as_deref(), Some("#db5860"));
    }

    #[test]
    fn core_keys() {
        let keys = defined_core_keys();
        assert!(keys.contains("Button.arc") && keys.contains("[style].h1"));
        assert!(!keys.iter().any(|k| k.starts_with('@') || k.starts_with("[mac]")));
    }
}
