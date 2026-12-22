//! Checks the list of UI defaults keys that the theme editor uses for code completion
//! (counterpart of `UIDefaultsKeysDump`).

use std::collections::BTreeSet;

use flatlaf::laf::themes::*;
use flatlaf::laf::LookAndFeel;
use flatlaf::Value;
use flatlaf_testing::test_laf::FlatTestLaf;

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

#[test]
fn keys() {
    use flatlaf::util::system_info::{set_platform_override, Platform};
    set_platform_override(Some(Platform::Linux));
    flatlaf_swingx::install();
    flatlaf_jide_oss::install();
    FlatTestLaf::install_addons();
    let known: BTreeSet<&str> = include_str!("../../flatlaf-theme-editor/resources/FlatLafUIKeys.txt").lines().collect();
    let mut keys = BTreeSet::new();
    for laf in [FlatLightLaf::new(), FlatDarkLaf::new(), FlatIntelliJLaf::new(), FlatDarculaLaf::new(), FlatTestLaf::new()] {
        let defaults = laf.get_defaults();
        // localized texts are in resource bundles in Java
        let localized = |k: &str| k.contains("Mnemonic") || k.contains("mnemonic") || ["Text", "ToolTip", "DialogTitle"].iter().any(|e| k.ends_with(e)) && matches!(defaults.get_raw(k), Some(Value::Str(_)));
        keys.extend(defaults.keys().filter(|k| !ignore(k) && !localized(k)).cloned());
    }
    let missing: Vec<_> = keys.iter().filter(|k| !known.contains(k.as_str())).collect();
    assert!(missing.is_empty(), "add to FlatLafUIKeys.txt: {missing:#?}");
}
