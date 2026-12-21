//! SwingX add-on for FlatLaf (port of `flatlaf-swingx`).
//!
//! Call [`install`] before setting up a look and feel.

use std::sync::Arc;

use flatlaf::laf::addons::{register_addon, FlatDefaultsAddon};

/// UI defaults for SwingX components (port of `FlatSwingXDefaultsAddon`).
pub struct FlatSwingXDefaultsAddon;

impl FlatDefaultsAddon for FlatSwingXDefaultsAddon {
    fn get_defaults(&self, laf_class: &str) -> Option<String> {
        match laf_class.rsplit('.').next()? {
            "FlatLaf" => Some(include_str!("../resources/FlatLaf.properties").to_string()),
            "FlatLightLaf" => Some(include_str!("../resources/FlatLightLaf.properties").to_string()),
            "FlatDarkLaf" => Some(include_str!("../resources/FlatDarkLaf.properties").to_string()),
            _ => None,
        }
    }
    fn priority(&self) -> i32 {
        10
    }
    fn id(&self) -> &str {
        "com.formdev.flatlaf.swingx.FlatSwingXDefaultsAddon"
    }
}

/// Registers the add-on (replaces Java's `ServiceLoader` discovery).
pub fn install() {
    register_addon(Arc::new(FlatSwingXDefaultsAddon));
}
