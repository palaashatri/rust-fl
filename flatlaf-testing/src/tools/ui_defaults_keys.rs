//! Collects all UI defaults keys and stores them in a file that the theme editor uses
//! for code completion (port of `UIDefaultsKeysDump`).

use std::collections::BTreeSet;
use std::path::PathBuf;

use flatlaf::laf::themes::*;
use flatlaf::laf::LookAndFeel;
use flatlaf::util::system_info::{set_platform_override, Platform};
use flatlaf::{UIDefaults, Value};

use super::{root_dir, write_file};
use crate::test_laf::FlatTestLaf;

/// Keys that are defined in `BasicLookAndFeel` but not used in FlatLaf.
const UNUSED: &[&str] = &[
    "Button.textIconGap",
    "Button.textShiftOffset",
    "CheckBox.textIconGap",
    "CheckBox.textShiftOffset",
    "RadioButton.textIconGap",
    "RadioButton.textShiftOffset",
    "TabbedPane.contentOpaque",
    "TabbedPane.selectedTabPadInsets",
    "TabbedPane.shadow",
    "TabbedPane.tabsOverlapBorder",
    "ToggleButton.textIconGap",
    "ToggleButton.textShiftOffset",
];

fn ignore(key: &str) -> bool {
    key.starts_with("FlatLaf.internal.") || ["Menu.acceleratorFont", "CheckBoxMenuItem.acceleratorFont", "RadioButtonMenuItem.acceleratorFont"].contains(&key) || UNUSED.contains(&key)
}

/// Localized texts are in resource bundles in Java and not in the UI defaults.
pub fn is_localized(defaults: &UIDefaults, key: &str) -> bool {
    let mnemonic = key.contains("Mnemonic") || key.contains("mnemonic");
    mnemonic && !matches!(defaults.get_raw(key), Some(Value::Bool(_))) || ["Text", "ToolTip", "DialogTitle"].iter().any(|e| key.ends_with(e)) && matches!(defaults.get_raw(key), Some(Value::Str(_)))
}

pub fn keys_file() -> PathBuf {
    root_dir().join("flatlaf-theme-editor/resources/FlatLafUIKeys.txt")
}

/// Keys used in the core themes.
pub fn collect_keys() -> BTreeSet<String> {
    set_platform_override(Some(Platform::Linux));
    flatlaf_swingx::install();
    flatlaf_jide_oss::install();
    FlatTestLaf::install_addons();
    let mut keys = BTreeSet::new();
    for laf in [FlatLightLaf::new(), FlatDarkLaf::new(), FlatIntelliJLaf::new(), FlatDarculaLaf::new(), FlatTestLaf::new()] {
        let defaults = laf.get_defaults();
        keys.extend(defaults.keys().filter(|k| !ignore(k) && !is_localized(&defaults, k)).cloned());
    }
    set_platform_override(None);
    keys
}

/// Adds new keys to the file.
pub fn dump() -> Result<PathBuf, String> {
    let file = keys_file();
    let existing = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut keys: BTreeSet<String> = existing.lines().filter(|k| !UNUSED.contains(k)).map(String::from).collect();
    keys.extend(collect_keys());
    let mut content = keys.into_iter().collect::<Vec<_>>().join("\n");
    content.push('\n');
    write_file(&file, &content)?;
    Ok(file)
}
