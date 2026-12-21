//! JIDE Common Layer add-on for FlatLaf (port of `flatlaf-jide-oss`).
//!
//! Call [`install`] before setting up a look and feel.

use std::rc::Rc;
use std::sync::Arc;

use flatlaf::laf::addons::{register_addon, FlatDefaultsAddon};
use flatlaf::laf::client_properties as cp;
use flatlaf::{FlatLaf, UIDefaults, Value};

/// UI defaults for JIDE components (port of `FlatJideOssDefaultsAddon`).
pub struct FlatJideOssDefaultsAddon;

impl FlatDefaultsAddon for FlatJideOssDefaultsAddon {
    fn get_defaults(&self, laf_class: &str) -> Option<String> {
        match laf_class.rsplit('.').next()? {
            "FlatLaf" => Some(include_str!("../resources/FlatLaf.properties").to_string()),
            _ => None,
        }
    }

    fn after_defaults_loading(&self, _laf: &FlatLaf, defaults: &mut UIDefaults) {
        // TristateCheckBox
        defaults.put("TristateCheckBox.icon", Value::Null);
        defaults.put(
            "TristateCheckBox.setMixed.clientProperty",
            Value::List(Rc::new(vec![Value::str(cp::SELECTED_STATE), Value::str(cp::SELECTED_STATE_INDETERMINATE)])),
        );
        defaults.put("TristateCheckBox.clearMixed.clientProperty", Value::List(Rc::new(vec![Value::str(cp::SELECTED_STATE), Value::Null])));
    }

    fn priority(&self) -> i32 {
        11
    }
    fn id(&self) -> &str {
        "com.formdev.flatlaf.jideoss.FlatJideOssDefaultsAddon"
    }
}

/// Registers the add-on (replaces Java's `ServiceLoader` discovery).
pub fn install() {
    register_addon(Arc::new(FlatJideOssDefaultsAddon));
}
