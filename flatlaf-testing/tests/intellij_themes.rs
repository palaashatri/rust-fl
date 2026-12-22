//! Compares all UI defaults of the bundled IntelliJ themes with the Java version.

use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::laf::{self, system_properties, LookAndFeel};
use flatlaf::ui_manager as uim;
use flatlaf::util::system_info::{self, Platform};
use flatlaf::{FlatLaf, Value};
use flatlaf_intellij_themes::*;
use flatlaf_testing::dump;
use std::collections::BTreeMap;

fn setup() {
    system_info::set_platform_override(Some(Platform::Linux));
    system_properties::set(system_properties::UI_SCALE, "1x");
    laf::resources::set_locale(Some("en"));
}

/// All values as text.
fn values(laf: FlatLaf) -> BTreeMap<String, String> {
    uim::reset();
    let keys: Vec<String> = laf.get_defaults().keys().cloned().collect();
    laf.setup();
    // resolved values of lazy values are stored in the defaults
    keys.into_iter()
        .filter(|k| !k.contains("InputMap") && !k.starts_with("FlatLaf.internal."))
        .map(|k| {
            let v = match uim::get(&k) {
                // colors, insets, etc. used by borders and icons are checked in the dump
                Value::Border(_) | Value::Icon(_) => "object".to_string(),
                v => format!("{v:?}"),
            };
            (k, v)
        })
        .collect()
}

#[test]
fn ui_defaults() {
    setup();
    let light = values(FlatLightLaf::new());
    let dark = values(FlatDarkLaf::new());
    let text = include_str!("../dumps/uidefaults/IntelliJThemes.txt");
    let mut count = 0;
    let mut errors = Vec::new();
    for section in text.split("\n[com.").skip(1) {
        let (class, body) = section.split_once("]\n").unwrap();
        let class = format!("com.{class}");
        let info = FLAT_ALL_IJ_THEMES.iter().find(|i| i.class_name == class).unwrap();
        let diff = dump::parse(body);
        let actual = values((info.create)());
        let laf = uim::look_and_feel().unwrap();
        assert_eq!((laf.name().as_str(), laf.class_name(), laf.is_dark()), (info.name, class.clone(), info.dark));
        let r = dump::compare(&diff.iter().filter(|(k, _)| !k.starts_with('-')).map(|(k, v)| (k.clone(), v.clone())).collect(), &laf.get_defaults());
        assert!(r.unported.is_empty(), "{:?}", r.unported);
        errors.extend(r.errors.iter().map(|e| format!("{class}: {e}")));
        // all other values are equal to the base theme
        let base = if info.dark { &dark } else { &light };
        let removed: Vec<&str> = body.lines().filter_map(|l| l.strip_prefix('-')).collect();
        for k in base.keys().chain(actual.keys()) {
            if diff.contains_key(k) {
                continue;
            }
            let expected = base.get(k).filter(|_| !removed.contains(&k.as_str()));
            if expected != actual.get(k) {
                errors.push(format!("{class}: {k}: expected {expected:?}, got {:?}", actual.get(k)));
            }
        }
        count += 1;
    }
    assert_eq!(count, FLAT_ALL_IJ_THEMES.len());
    assert!(errors.is_empty(), "{} errors\n{}", errors.len(), errors[..errors.len().min(100)].join("\n"));
}

#[test]
fn install() {
    setup();
    uim::reset();
    let n = uim::installed_look_and_feels().len();
    install_all_laf_infos();
    assert_eq!(uim::installed_look_and_feels().len(), n + 46);
    assert!(FlatArcDarkIJTheme::setup());
    assert_eq!(uim::look_and_feel().unwrap().id(), "FlatLaf - Arc Dark");
    assert_eq!(create_by_name("Dracula (Material)").unwrap().class_name(), "com.formdev.flatlaf.intellijthemes.materialthemeuilite.FlatMTDraculaIJTheme");
    assert_eq!(create_by_name("FlatNordIJTheme").unwrap().name(), "Nord");
    assert!(create_by_name("Unknown").is_none());
}
