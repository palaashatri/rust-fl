//! Add-ons that contribute UI defaults (port of `com.formdev.flatlaf.FlatDefaultsAddon`).
//!
//! In Java, add-ons are found with `ServiceLoader`. In Rust they are registered
//! explicitly with [`register_addon`] (e.g. by the `flatlaf-swingx` and
//! `flatlaf-jide-oss` crates).

use super::FlatLaf;
use crate::defaults::UIDefaults;
use std::sync::{Arc, RwLock};

/// A UI defaults add-on.
pub trait FlatDefaultsAddon: Send + Sync {
    /// Returns properties text for a look and feel class (simple name, e.g. `FlatLaf`, `FlatDarkLaf`).
    fn get_defaults(&self, laf_class: &str) -> Option<String>;

    /// Allows modifying UI defaults after loading.
    fn after_defaults_loading(&self, _laf: &FlatLaf, _defaults: &mut UIDefaults) {}

    /// Priority used to sort add-ons (lower first). Default is 10000.
    fn priority(&self) -> i32 {
        10000
    }

    /// Unique id (used to avoid duplicate registration).
    fn id(&self) -> &str;
}

static ADDONS: RwLock<Vec<Arc<dyn FlatDefaultsAddon>>> = RwLock::new(Vec::new());

/// Registers an add-on (ignored if an add-on with same id is already registered).
pub fn register_addon(addon: Arc<dyn FlatDefaultsAddon>) {
    let mut a = ADDONS.write().unwrap();
    if a.iter().any(|x| x.id() == addon.id()) {
        return;
    }
    a.push(addon);
    a.sort_by_key(|x| x.priority());
}

/// Unregisters an add-on by id.
pub fn unregister_addon(id: &str) {
    ADDONS.write().unwrap().retain(|x| x.id() != id);
}

/// Returns registered add-ons sorted by priority.
pub fn addons() -> Vec<Arc<dyn FlatDefaultsAddon>> {
    ADDONS.read().unwrap().clone()
}
