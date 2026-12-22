//! FlatLaf configuration properties (port of `com.formdev.flatlaf.FlatSystemProperties`).
//!
//! In Java these are JVM system properties. In Rust they are read from an in-process
//! property map, which falls back to environment variables (with `.` replaced by `_`
//! and upper-cased, e.g. `FLATLAF_UISCALE` for `flatlaf.uiScale`).

use std::collections::HashMap;
use std::sync::RwLock;

pub const UI_SCALE: &str = "flatlaf.uiScale";
pub const UI_SCALE_ENABLED: &str = "flatlaf.uiScale.enabled";
pub const UI_SCALE_ALLOW_SCALE_DOWN: &str = "flatlaf.uiScale.allowScaleDown";
pub const USE_UBUNTU_FONT: &str = "flatlaf.useUbuntuFont";
pub const USE_WINDOW_DECORATIONS: &str = "flatlaf.useWindowDecorations";
pub const USE_JETBRAINS_CUSTOM_DECORATIONS: &str = "flatlaf.useJetBrainsCustomDecorations";
pub const MENUBAR_EMBEDDED: &str = "flatlaf.menuBarEmbedded";
pub const ANIMATION: &str = "flatlaf.animation";
pub const USE_ROUNDED_POPUP_BORDER: &str = "flatlaf.useRoundedPopupBorder";
pub const REUSE_VISIBLE_POPUP_WINDOW: &str = "flatlaf.reuseVisiblePopupWindow";
pub const USE_TEXT_Y_CORRECTION: &str = "flatlaf.useTextYCorrection";
pub const UPDATE_UI_ON_SYSTEM_FONT_CHANGE: &str = "flatlaf.updateUIOnSystemFontChange";
pub const USE_NATIVE_LIBRARY: &str = "flatlaf.useNativeLibrary";
pub const NATIVE_LIBRARY_PATH: &str = "flatlaf.nativeLibraryPath";
pub const USE_SUB_MENU_SAFE_TRIANGLE: &str = "flatlaf.useSubMenuSafeTriangle";
pub const USE_SYSTEM_FILE_CHOOSER: &str = "flatlaf.useSystemFileChooser";

/// Shows the menu bars of frames at the top of the screen on macOS.
pub const APPLE_USE_SCREEN_MENU_BAR: &str = "apple.laf.useScreenMenuBar";
/// Name of the application in the application menu on macOS. Must be set before the event loop is started.
pub const APPLE_APPLICATION_NAME: &str = "apple.awt.application.name";

/// Antialiasing of text: `off`, `on`, `lcd` (same as `lcd_hrgb`), `lcd_hbgr`, `lcd_vrgb` or `lcd_vbgr`.
/// Overrides the settings of the desktop. Must be set before the event loop is started.
pub const AWT_USE_SYSTEM_AA_FONT_SETTINGS: &str = "awt.useSystemAAFontSettings";

static PROPS: RwLock<Option<HashMap<String, String>>> = RwLock::new(None);

/// Sets a property (like `System.setProperty`).
pub fn set(key: &str, value: &str) {
    PROPS.write().unwrap().get_or_insert_with(HashMap::new).insert(key.to_string(), value.to_string());
}

/// Removes a property.
pub fn clear(key: &str) {
    if let Some(m) = PROPS.write().unwrap().as_mut() {
        m.remove(key);
    }
}

/// Gets a property (like `System.getProperty`), falling back to environment variables.
pub fn get(key: &str) -> Option<String> {
    if let Some(m) = PROPS.read().unwrap().as_ref() {
        if let Some(v) = m.get(key) {
            return Some(v.clone());
        }
    }
    let env = key.replace('.', "_").to_uppercase();
    std::env::var(env).ok()
}

/// Returns `true` if the property is `"true"`, `false` if `"false"`, otherwise `default`.
pub fn get_boolean(key: &str, default: bool) -> bool {
    match get(key) {
        Some(v) if v.eq_ignore_ascii_case("true") => true,
        Some(v) if v.eq_ignore_ascii_case("false") => false,
        _ => default,
    }
}

/// Like `get_boolean` but returns `default` (which may be `None`) for unknown values.
pub fn get_boolean_strict(key: &str, default: Option<bool>) -> Option<bool> {
    match get(key) {
        Some(v) if v.eq_ignore_ascii_case("true") => Some(true),
        Some(v) if v.eq_ignore_ascii_case("false") => Some(false),
        _ => default,
    }
}
