//! Port of `TestUtils`.
#![allow(dead_code)]

use std::sync::{Mutex, MutexGuard};

use flatlaf::defaults::ui_manager;
use flatlaf::laf::system_properties;
use flatlaf::laf::themes::{FlatIntelliJLaf, FlatLightLaf};
use flatlaf::util::ui_scale;
use flatlaf::Color;

pub const FACTORS: [f32; 15] = [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 2.75, 3.0, 3.25, 3.5, 3.75, 4.0, 5.0, 6.0];

/// Installs the look and feel. Keep the result until the test ends, because the scale factor is global.
pub fn setup(with_focus: bool) -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    ui_manager::reset();
    ui_scale::reset_for_tests();
    system_properties::set(system_properties::UI_SCALE, "1x");
    if with_focus {
        FlatIntelliJLaf::setup();
    } else {
        FlatLightLaf::setup();
    }
    system_properties::clear(system_properties::UI_SCALE);
    lock
}

pub fn scale_font(factor: f32) {
    reset_font();
    let font = ui_manager::get_font("defaultFont").unwrap();
    ui_manager::put("defaultFont", font.derive_size((font.size() as f32 * factor).round()));
}

pub fn reset_font() {
    ui_manager::put("defaultFont", flatlaf::Value::Null);
}

pub fn rgb(rgb: u32) -> Color {
    Color::from_argb(0xff000000 | rgb)
}
