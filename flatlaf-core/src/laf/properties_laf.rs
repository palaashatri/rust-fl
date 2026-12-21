//! A FlatLaf theme defined by a properties file (port of `com.formdev.flatlaf.FlatPropertiesLaf`).
//!
//! The base theme is specified with `@baseTheme` (`light`, `dark`, `intellij`,
//! `darcula`, `maclight` or `macdark`).

use super::{FlatLaf, ThemeSource};
use crate::defaults::properties::Properties;
use std::path::Path;
use std::rc::Rc;

pub struct FlatPropertiesLaf;

impl FlatPropertiesLaf {
    /// Creates a look and feel from properties.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(name: &str, properties: Properties) -> FlatLaf {
        let base_theme = properties.get("@baseTheme").unwrap_or("light").to_lowercase();
        let dark = matches!(base_theme.as_str(), "dark" | "darcula" | "macdark");
        let chain: Vec<&str> = match base_theme.as_str() {
            "dark" => vec!["FlatLaf", "FlatDarkLaf"],
            "intellij" => vec!["FlatLaf", "FlatLightLaf", "FlatIntelliJLaf"],
            "darcula" => vec!["FlatLaf", "FlatDarkLaf", "FlatDarculaLaf"],
            "maclight" => vec!["FlatLaf", "FlatLightLaf", "FlatMacLightLaf"],
            "macdark" => vec!["FlatLaf", "FlatDarkLaf", "FlatMacDarkLaf"],
            _ => vec!["FlatLaf", "FlatLightLaf"],
        };
        FlatLaf::new_with_source(
            name,
            "com.formdev.flatlaf.FlatPropertiesLaf",
            dark,
            chain.into_iter().map(String::from).collect(),
            ThemeSource::Properties(Rc::new(properties)),
        )
    }

    /// Creates a look and feel from properties text.
    pub fn from_str(name: &str, text: &str) -> FlatLaf {
        FlatPropertiesLaf::new(name, Properties::parse(text))
    }

    /// Creates a look and feel from a properties file.
    pub fn from_file(name: &str, path: impl AsRef<Path>) -> std::io::Result<FlatLaf> {
        Ok(FlatPropertiesLaf::from_str(name, &std::fs::read_to_string(path)?))
    }
}

