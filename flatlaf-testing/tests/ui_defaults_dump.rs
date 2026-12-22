//! Compares all UI defaults of the core themes with the dumps of the Java version.

use flatlaf::laf::system_properties;
use flatlaf::laf::themes::*;
use flatlaf::laf::LookAndFeel;
use flatlaf::ui_manager as uim;
use flatlaf::util::system_info::{self, Platform};
use flatlaf::FlatLaf;
use flatlaf_testing::dump::{self, Dump};
use flatlaf_testing::test_laf::FlatTestLaf;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

macro_rules! dump_file {
    ($n:literal) => {
        include_str!(concat!("../dumps/uidefaults/", $n, ".txt"))
    };
}

fn check(name: &str, laf: FlatLaf, dump: &Dump, platform: Platform) {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    system_info::set_platform_override(Some(platform));
    // result must not depend on fonts of the computer
    std::env::set_var("FLATLAF_NO_SYSTEM_FONTS", "1");
    for f in ["Liberation Mono", "Segoe UI", "Segoe UI Light", "Segoe UI Semibold", "Helvetica Neue", "Consolas", "Menlo", "Monaco", "Liberation Sans", "Ubuntu Medium", "Ubuntu Light", "HelveticaNeue-Medium", "HelveticaNeue-Thin"] {
        flatlaf::fonts::add_virtual_family(f);
    }
    // upstream Linux dumps were created on GNOME with "Liberation Sans 11" (11pt = 15px at 96dpi)
    if platform == Platform::Linux {
        system_info::set_desktop_override(Some(system_info::Desktop::Gnome));
        std::env::set_var("FLATLAF_GTK_FONT_NAME", "Liberation Sans 11");
    }
    // dumps contain unscaled values
    system_properties::set(system_properties::UI_SCALE, "1x");
    flatlaf_swingx::install();
    flatlaf_jide_oss::install();
    flatlaf::laf::resources::set_locale(Some("en"));
    flatlaf::util::ui_scale::reset_for_tests();

    uim::reset();
    let defaults = laf.get_defaults();
    laf.setup();
    let r = dump::compare(dump, &defaults);
    eprintln!("{name}: compared {}, errors {}, unported {}, skipped {}", r.compared, r.errors.len(), r.unported.len(), r.skipped.len());
    for u in &r.unported {
        eprintln!("  unported {u}");
    }
    system_info::set_platform_override(None);
    assert!(r.errors.is_empty(), "{name}: {} differences\n{}", r.errors.len(), r.errors.join("\n"));
}

#[test]
fn light() {
    check("light", FlatLightLaf::new(), &dump::parse(dump_file!("FlatLightLaf_1.8.0")), Platform::Windows);
}
#[test]
fn dark() {
    check("dark", FlatDarkLaf::new(), &dump::parse(dump_file!("FlatDarkLaf_1.8.0")), Platform::Windows);
}
#[test]
fn intellij() {
    let base = dump::parse(dump_file!("FlatLightLaf_1.8.0"));
    check("intellij", FlatIntelliJLaf::new(), &dump::apply_diff(&base, dump_file!("FlatIntelliJLaf_1.8.0")), Platform::Windows);
}
#[test]
fn darcula() {
    let base = dump::parse(dump_file!("FlatDarkLaf_1.8.0"));
    check("darcula", FlatDarculaLaf::new(), &dump::apply_diff(&base, dump_file!("FlatDarculaLaf_1.8.0")), Platform::Windows);
}
#[test]
fn mac_light() {
    check("mac_light", FlatMacLightLaf::new(), &dump::parse(dump_file!("FlatMacLightLaf_1.8.0")), Platform::Windows);
}
#[test]
fn mac_dark() {
    check("mac_dark", FlatMacDarkLaf::new(), &dump::parse(dump_file!("FlatMacDarkLaf_1.8.0")), Platform::Windows);
}
#[test]
fn light_linux() {
    let base = dump::parse(dump_file!("FlatLightLaf_1.8.0"));
    check("light_linux", FlatLightLaf::new(), &dump::apply_diff(&base, dump_file!("FlatLightLaf_1.8.0-linux")), Platform::Linux);
}
#[test]
fn dark_linux() {
    let base = dump::parse(dump_file!("FlatDarkLaf_1.8.0"));
    check("dark_linux", FlatDarkLaf::new(), &dump::apply_diff(&base, dump_file!("FlatDarkLaf_1.8.0-linux")), Platform::Linux);
}
#[test]
fn light_mac() {
    let base = dump::parse(dump_file!("FlatLightLaf_1.8.0"));
    check("light_mac", FlatLightLaf::new(), &dump::apply_diff(&base, dump_file!("FlatLightLaf_1.8.0-mac")), Platform::MacOS);
}
#[test]
fn dark_mac() {
    let base = dump::parse(dump_file!("FlatDarkLaf_1.8.0"));
    check("dark_mac", FlatDarkLaf::new(), &dump::apply_diff(&base, dump_file!("FlatDarkLaf_1.8.0-mac")), Platform::MacOS);
}
#[test]
fn test_laf() {
    FlatTestLaf::install_addons();
    check("test", FlatTestLaf::new(), &dump::parse(dump_file!("FlatTestLaf_1.8.0")), Platform::Windows);
}
