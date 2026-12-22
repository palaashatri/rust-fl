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
