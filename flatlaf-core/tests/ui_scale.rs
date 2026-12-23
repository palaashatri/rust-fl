//! User scale factor (port of `TestUIScale`).

use std::sync::{Mutex, MutexGuard};

use flatlaf::defaults::ui_manager;
use flatlaf::util::font::Font;
use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::laf::{self, system_properties};
use flatlaf::util::ui_scale;

fn setup() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // disable platform specific fonts
    system_properties::set("flatlaf.uiScale.fontSizeDivider", "12");
    system_properties::clear(system_properties::UI_SCALE);
    font_size(12);
    ui_manager::reset();
    ui_scale::reset_for_tests();
    lock
}

fn font_size(size: i32) {
    let font = format!("{{instance}}java.awt.Font,Dialog,0,{size}");
    laf::set_global_extra_defaults(Some([("defaultFont".to_string(), font)].into_iter().collect()));
}

fn default_font(size: i32, expected_scale: f32) {
    ui_manager::put("defaultFont", Font::new("Dialog", 0, size as f32));
    assert_scale(expected_scale);
}

/// Rounds scale factor to 1/100.
fn z(zoom: f32, scale: f32) -> f32 {
    (zoom * scale * 100.0).round() / 100.0
}

#[track_caller]
fn zoom(zoom: f32, expected_scale: f32, expected_laf_font: i32, expected_app_font: i32) {
    ui_scale::set_zoom_factor(zoom);
    assert_scale_and_fonts(expected_scale, expected_laf_font, expected_app_font);
}

#[track_caller]
fn assert_scale_and_fonts(expected_scale: f32, expected_laf_font: i32, expected_app_font: i32) {
    assert_scale(expected_scale);
    let laf_font = ui_manager::with_look_and_feel_defaults(|d| d.get_raw("defaultFont").and_then(|f| f.as_font().cloned())).unwrap();
    let app_font = ui_manager::get_font("defaultFont").unwrap();
    assert_eq!(laf_font.size(), expected_laf_font);
    if expected_app_font > 0 {
        assert_eq!(app_font.size(), expected_app_font);
    } else {
        assert_eq!(app_font, laf_font);
    }
}

#[track_caller]
fn assert_scale(expected: f32) {
    assert_eq!(ui_scale::user_scale_factor(), expected);
}

#[test]
fn custom_scale_factor() {
    let _lock = setup();
    system_properties::set(system_properties::UI_SCALE, "1.25x");
    assert_scale(1.25);

    system_properties::set(system_properties::UI_SCALE, "2x");
    ui_scale::reset_for_tests();
    assert_scale(2.0);

    system_properties::clear(system_properties::UI_SCALE);
}

#[test]
fn label_font_scaling() {
    let _lock = setup();
    let sizes = (8..14).map(|s| (s, 1.0)).chain((14..17).map(|s| (s, 1.25))).chain((17..20).map(|s| (s, 1.5)));
    for (size, expected) in sizes.chain((20..23).map(|s| (s, 1.75))).chain((23..26).map(|s| (s, 2.0))).chain([(26, 2.25)]) {
        ui_manager::put("Label.font", Font::new("Dialog", 0, size as f32));
        assert_scale(expected);
    }
}

#[test]
fn default_font_scaling() {
    let _lock = setup();
    FlatLightLaf::setup();

    default_font(8, 1.0);
    default_font(9, 1.0);
    default_font(10, 1.0);
    default_font(11, 1.0);
    default_font(12, 1.0);
    default_font(13, 1.0);
    default_font(14, 1.25);
    default_font(15, 1.25);
    default_font(16, 1.25);
    default_font(17, 1.5);
    default_font(18, 1.5);
    default_font(19, 1.5);
    default_font(20, 1.75);
    default_font(21, 1.75);
    default_font(22, 1.75);
    default_font(23, 2.0);
    default_font(24, 2.0);
    default_font(25, 2.0);
    default_font(26, 2.25);
}

#[test]
fn initial_scale_factor_and_font_sizes() {
    let _lock = setup();
    FlatLightLaf::setup();
    assert_scale_and_fonts(1.0, 12, -1);

    font_size(18);
    FlatDarkLaf::setup();
    assert_scale_and_fonts(1.5, 18, -1);
}

#[test]
fn zoom_without_look_and_feel() {
    let _lock = setup();
    ui_scale::set_zoom_factor(1.1);
    assert_scale(1.1);

    ui_scale::set_zoom_factor(1.3);
    assert_scale(1.3);

    ui_scale::set_zoom_factor(2.3);
    assert_scale(2.3);
}

#[test]
fn zoom_1x() {
    let _lock = setup();
    FlatLightLaf::setup();
    zoom(0.7, 0.7, 8, -1);
    zoom(0.75, 0.75, 9, -1);
    zoom(0.8, 0.8, 10, -1);
    zoom(0.9, 0.9, 11, -1);
    zoom(1.0, 1.0, 12, -1);
    zoom(1.1, 1.1, 13, -1);
    zoom(1.2, 1.2, 14, -1);
    zoom(1.25, 1.25, 15, -1);
    zoom(1.3, 1.3, 16, -1);
    zoom(1.4, 1.4, 17, -1);
    zoom(1.5, 1.5, 18, -1);
    zoom(1.6, 1.6, 19, -1);
    zoom(1.7, 1.7, 20, -1);
    zoom(1.75, 1.75, 21, -1);
    zoom(1.8, 1.8, 22, -1);
    zoom(1.9, 1.9, 23, -1);
    zoom(2.0, 2.0, 24, -1);
    zoom(2.25, 2.25, 27, -1);
    zoom(2.5, 2.5, 30, -1);
    zoom(2.75, 2.75, 33, -1);
    zoom(3.0, 3.0, 36, -1);
    zoom(4.0, 4.0, 48, -1);
}

#[test]
fn zoom_1_5x() {
    let _lock = setup();
    font_size(18);
    FlatLightLaf::setup();

    zoom(0.7, 1.05, 13, -1);
    zoom(0.75, 1.13, 14, -1);
    zoom(0.8, 1.2, 14, -1);
    zoom(0.9, 1.35, 16, -1);
    zoom(1.0, 1.5, 18, -1);
    zoom(1.1, 1.65, 20, -1);
    zoom(1.2, 1.8, 22, -1);
    zoom(1.25, 1.88, 23, -1);
    zoom(1.3, 1.95, 23, -1);
    zoom(1.4, 2.1, 25, -1);
    zoom(1.5, 2.25, 27, -1);
    zoom(1.6, 2.4, 29, -1);
    zoom(1.7, 2.55, 31, -1);
    zoom(1.75, 2.63, 32, -1);
    zoom(1.8, 2.7, 32, -1);
    zoom(1.9, 2.85, 34, -1);
    zoom(2.0, 3.0, 36, -1);
    zoom(2.25, 3.38, 41, -1);
    zoom(2.5, 3.75, 45, -1);
    zoom(2.75, 4.13, 50, -1);
    zoom(3.0, 4.5, 54, -1);
    zoom(4.0, 6.0, 72, -1);
}

#[test]
fn zoom_app_font_1x() {
    let _lock = setup();
    FlatLightLaf::setup();
    ui_manager::put("defaultFont", Font::new("Dialog", 0, 14.0));

    zoom(1.0, 1.25, 12, 14);
    zoom(1.1, 1.38, 13, 15);
    zoom(1.25, 1.56, 15, 17);
    zoom(1.5, 1.88, 18, 20);
    zoom(1.75, 2.19, 21, 23);
    zoom(2.0, 2.5, 24, 26);
    zoom(1.0, 1.25, 12, 13);
    zoom(2.0, 2.5, 24, 26);
}

#[test]
fn zoom_with_laf_change() {
    let _lock = setup();
    FlatLightLaf::setup();
    assert_scale_and_fonts(1.0, 12, -1);
    zoom(1.1, 1.1, 13, -1);

    FlatDarkLaf::setup();
    assert_scale_and_fonts(1.1, 13, -1);
    zoom(1.2, 1.2, 14, -1);

    FlatLightLaf::setup();
    assert_scale_and_fonts(1.2, 14, -1);
    zoom(1.3, 1.3, 16, -1);

    font_size(18);
    FlatDarkLaf::setup();
    assert_scale_and_fonts(1.95, 23, -1);
    zoom(1.4, 2.1, 25, -1);

    FlatLightLaf::setup();
    assert_scale_and_fonts(2.1, 25, -1);
    zoom(1.5, 2.25, 27, -1);
}

#[test]
fn zoom_with_default_font_change() {
    let _lock = setup();
    FlatLightLaf::setup();
    assert_scale_and_fonts(1.0, 12, -1);

    let zoom1 = 1.4;
    zoom(zoom1, zoom1, 17, -1);
    default_font(8, z(zoom1, 1.0));
    default_font(9, z(zoom1, 1.0));
    default_font(10, z(zoom1, 1.0));
    default_font(11, z(zoom1, 1.0));
    default_font(12, z(zoom1, 1.0));
    default_font(13, z(zoom1, 1.0));
    default_font(14, z(zoom1, 1.25));
    default_font(15, z(zoom1, 1.25));
    default_font(16, z(zoom1, 1.25));
    default_font(17, z(zoom1, 1.5));
    default_font(18, z(zoom1, 1.5));
    default_font(19, z(zoom1, 1.5));
    default_font(20, z(zoom1, 1.75));
    default_font(21, z(zoom1, 1.75));
    default_font(22, z(zoom1, 1.75));
    default_font(23, z(zoom1, 2.0));
    default_font(24, z(zoom1, 2.0));
    default_font(25, z(zoom1, 2.0));
    default_font(26, z(zoom1, 2.25));

    let zoom2 = 1.8;
    zoom(zoom2, 4.05, 22, 33);
    default_font(8, z(zoom2, 1.0));
    default_font(9, z(zoom2, 1.0));
    default_font(10, z(zoom2, 1.0));
    default_font(11, z(zoom2, 1.0));
    default_font(12, z(zoom2, 1.0));
    default_font(13, z(zoom2, 1.0));
    default_font(14, z(zoom2, 1.25));
    default_font(15, z(zoom2, 1.25));
    default_font(16, z(zoom2, 1.25));
    default_font(17, z(zoom2, 1.5));
    default_font(18, z(zoom2, 1.5));
    default_font(19, z(zoom2, 1.5));
    default_font(20, z(zoom2, 1.75));
    default_font(21, z(zoom2, 1.75));
    default_font(22, z(zoom2, 1.75));
    default_font(23, z(zoom2, 2.0));
    default_font(24, z(zoom2, 2.0));
    default_font(25, z(zoom2, 2.0));
    default_font(26, z(zoom2, 2.25));
}
