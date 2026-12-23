//! Stored state of the theme editor.

use flatlaf_extras::prefs::Preferences;

#[cfg(not(test))]
const PREFS_ROOT_PATH: &str = "flatlaf-theme-editor";

/// Preferences of the theme editor.
pub fn state() -> Preferences {
    #[cfg(test)]
    {
        thread_local!(static STATE: Preferences = Preferences::in_memory());
        STATE.with(Clone::clone)
    }
    #[cfg(not(test))]
    Preferences::user_node(PREFS_ROOT_PATH)
}

/// Stores a value if it is not the default value.
pub fn put_bool(key: &str, value: bool, default: bool) {
    if value != default {
        state().put_bool(key, value);
    } else {
        state().remove(key);
    }
}

/// Stores a value if it is not empty.
pub fn put_string(key: &str, value: Option<&str>) {
    match value.filter(|v| !v.is_empty()) {
        Some(v) => state().put(key, v),
        None => state().remove(key),
    }
}
