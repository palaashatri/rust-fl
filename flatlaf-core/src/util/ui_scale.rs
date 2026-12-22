//! User interface scaling (port of `com.formdev.flatlaf.util.UIScale`).
//!
//! FlatLaf supports two kinds of scaling: system scaling (done by the windowing
//! backend, e.g. HiDPI displays) and user scaling (derived from the default font
//! size, a custom scale factor or a zoom factor). This module implements user scaling.

use super::geom::{Dimension, Insets};
use super::system_info;
use crate::defaults::ui_manager;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

/// Property name fired when user scale factor changes.
pub const PROP_USER_SCALE_FACTOR: &str = "userScaleFactor";
/// Property name fired when zoom factor changes.
pub const PROP_ZOOM_FACTOR: &str = "zoomFactor";

static SCALE_FACTOR: AtomicU32 = AtomicU32::new(0x3f80_0000); // 1.0
static UNZOOMED_SCALE_FACTOR: AtomicU32 = AtomicU32::new(0x3f80_0000);
static ZOOM_FACTOR: AtomicU32 = AtomicU32::new(0x3f80_0000);

type Listener = Box<dyn Fn(&str, f32, f32) + Send + Sync>;
static LISTENERS: Mutex<Vec<(u64, Listener)>> = Mutex::new(Vec::new());
static NEXT_LISTENER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
static SUPPORTED_ZOOM: Mutex<Vec<f32>> = Mutex::new(Vec::new());

fn load(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}
fn store(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed)
}

/// Adds a listener that is invoked with `(property, old, new)` when scale or zoom factor changes.
/// Returns an id to remove the listener.
pub fn add_property_change_listener(l: impl Fn(&str, f32, f32) + Send + Sync + 'static) -> u64 {
    let id = NEXT_LISTENER.fetch_add(1, Ordering::Relaxed);
    LISTENERS.lock().unwrap().push((id, Box::new(l)));
    id
}

pub fn remove_property_change_listener(id: u64) {
    LISTENERS.lock().unwrap().retain(|(i, _)| *i != id);
}

fn fire(prop: &str, old: f32, new: f32) {
    let listeners = LISTENERS.lock().unwrap();
    for (_, l) in listeners.iter() {
        l(prop, old, new);
    }
}

/// System scaling is handled by the windowing backend.
pub fn is_system_scaling_enabled() -> bool {
    true
}

fn is_user_scaling_enabled() -> bool {
    crate::laf::system_properties::get_boolean(crate::laf::system_properties::UI_SCALE_ENABLED, true)
}

/// Computes the scale factor from the given font size (like `computeFontScaleFactor(Font)`).
pub fn compute_font_scale_factor(font_size: i32, font_family: &str) -> f32 {
    compute_scale_factor(font_size, font_family)
}

fn compute_scale_factor(font_size: i32, font_family: &str) -> f32 {
    if let Some(div) = crate::laf::system_properties::get("flatlaf.uiScale.fontSizeDivider") {
        if let Ok(d) = div.trim().parse::<i32>() {
            return font_size as f32 / (d.max(10) as f32);
        }
    }
    let mut divider = 12.0f32;
    if system_info::is_windows() {
        if font_family == "Tahoma" {
            divider = 11.0;
        }
    } else if system_info::is_macos() {
        divider = 13.0;
    } else if system_info::is_linux() {
        divider = if system_info::is_kde() { 13.0 } else { 15.0 };
    }
    font_size as f32 / divider
}

/// Updates the user scale factor based on the default font (invoked by FlatLaf after loading defaults).
pub fn update_scale_factor_from_font(font_size: i32, font_family: &str, laf_changed: bool) {
    if !is_user_scaling_enabled() {
        return;
    }
    let custom = custom_scale_factor();
    if custom > 0.0 {
        set_user_scale_factor(custom, false);
        return;
    }
    let mut f = compute_font_scale_factor(font_size, font_family);
    if laf_changed {
        f /= zoom_factor();
    }
    set_user_scale_factor(f, true);
}

thread_local! {
    static IGNORE_FONT_CHANGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Updates the user scale factor after "defaultFont" or "Label.font" was changed in UI defaults.
pub(crate) fn font_changed() {
    if IGNORE_FONT_CHANGE.with(|i| i.get()) {
        return;
    }
    let font = crate::laf::current_flatlaf().and_then(|_| ui_manager::get_font("defaultFont")).or_else(|| ui_manager::get_font("Label.font"));
    if let Some(font) = font {
        update_scale_factor_from_font(font.size(), font.family(), false);
    }
}

/// Applies custom scale factor (`flatlaf.uiScale` system property) to a font size.
pub fn apply_custom_scale_factor(font_size: i32, font_family: &str) -> i32 {
    if !is_user_scaling_enabled() {
        return font_size;
    }
    let scale = custom_scale_factor();
    if scale <= 0.0 {
        return font_size;
    }
    let font_scale = compute_scale_factor(font_size, font_family);
    if scale == font_scale {
        return font_size;
    }
    crate::util::color_functions::java_round((font_size as f32 / font_scale) * scale).max(1)
}

fn custom_scale_factor() -> f32 {
    parse_scale_factor(crate::laf::system_properties::get(crate::laf::system_properties::UI_SCALE).as_deref())
}

/// Parses scale factors like `1.5`, `1.5x`, `150%` or `144dpi`.
pub fn parse_scale_factor(s: Option<&str>) -> f32 {
    let Some(mut s) = s else { return -1.0 };
    let mut units = 1.0f32;
    if let Some(t) = s.strip_suffix('x') {
        s = t;
    } else if let Some(t) = s.strip_suffix("dpi") {
        units = 96.0;
        s = t;
    } else if let Some(t) = s.strip_suffix('%') {
        units = 100.0;
        s = t;
    }
    match s.trim().parse::<f32>() {
        Ok(v) if v > 0.0 => v / units,
        _ => -1.0,
    }
}

/// Whether the custom scale factor has been applied. FlatLaf themes also do this when they are installed.
static INITIALIZED: AtomicBool = AtomicBool::new(false);

#[cold]
fn initialize() {
    if !INITIALIZED.swap(true, Ordering::Relaxed) && is_user_scaling_enabled() {
        let custom = custom_scale_factor();
        if custom > 0.0 {
            set_user_scale_factor(custom, false);
        }
    }
}

/// Returns the user scale factor.
pub fn user_scale_factor() -> f32 {
    if !INITIALIZED.load(Ordering::Relaxed) {
        initialize();
    }
    load(&SCALE_FACTOR)
}

/// Sets the (unzoomed) user scale factor.
pub fn set_user_scale_factor(mut unzoomed: f32, normalize: bool) {
    if normalize {
        unzoomed = normalize_scale_factor(unzoomed);
    }
    unzoomed = unzoomed.max(0.1);
    if unzoomed == load(&UNZOOMED_SCALE_FACTOR) {
        return;
    }
    store(&UNZOOMED_SCALE_FACTOR, unzoomed);
    set_scale_factor(unzoomed * zoom_factor());
}

fn set_scale_factor(scale: f32) {
    let scale = (scale * 100.0).round() / 100.0;
    let old = load(&SCALE_FACTOR);
    if scale == old {
        return;
    }
    store(&SCALE_FACTOR, scale);
    fire(PROP_USER_SCALE_FACTOR, old, scale);
}

fn normalize_scale_factor(f: f32) -> f32 {
    if f < 1.0 {
        if crate::laf::system_properties::get_boolean(crate::laf::system_properties::UI_SCALE_ALLOW_SCALE_DOWN, false) {
            (f * 10.0).round() / 10.0
        } else {
            1.0
        }
    } else if f > 1.0 {
        (f * 4.0).round() / 4.0
    } else {
        f
    }
}

/// Scales a float value.
pub fn scale_f(value: f32) -> f32 {
    let s = user_scale_factor();
    if s == 1.0 {
        value
    } else {
        value * s
    }
}

/// Scales an integer value (rounds).
pub fn scale(value: i32) -> i32 {
    let s = user_scale_factor();
    if s == 1.0 {
        value
    } else {
        crate::util::color_functions::java_round(value as f32 * s)
    }
}

/// Scales an integer value (truncates).
pub fn scale2(value: i32) -> i32 {
    let s = user_scale_factor();
    if s == 1.0 {
        value
    } else {
        (value as f32 * s) as i32
    }
}

pub fn unscale_f(value: f32) -> f32 {
    let s = user_scale_factor();
    if s == 1.0 {
        value
    } else {
        value / s
    }
}

pub fn unscale(value: i32) -> i32 {
    let s = user_scale_factor();
    if s == 1.0 {
        value
    } else {
        crate::util::color_functions::java_round(value as f32 / s)
    }
}

pub fn scale_dimension(d: Dimension) -> Dimension {
    if user_scale_factor() == 1.0 {
        d
    } else {
        Dimension::new(scale(d.width), scale(d.height))
    }
}

pub fn scale_insets(i: Insets) -> Insets {
    if user_scale_factor() == 1.0 {
        i
    } else {
        Insets::new(scale(i.top), scale(i.left), scale(i.bottom), scale(i.right))
    }
}

//---- zoom ----

pub fn zoom_factor() -> f32 {
    load(&ZOOM_FACTOR)
}

/// Sets the zoom factor. Returns `true` if changed.
/// FlatLaf's default font is updated by `laf::on_zoom_changed()`.
pub fn set_zoom_factor(zoom: f32) -> bool {
    let zoom = zoom.max(0.1);
    let old = zoom_factor();
    if old == zoom {
        return false;
    }
    store(&ZOOM_FACTOR, zoom);
    set_scale_factor(load(&UNZOOMED_SCALE_FACTOR) * zoom);
    IGNORE_FONT_CHANGE.with(|i| i.set(true));
    crate::laf::on_zoom_changed(old, zoom);
    IGNORE_FONT_CHANGE.with(|i| i.set(false));
    fire(PROP_ZOOM_FACTOR, old, zoom);
    true
}

pub fn supported_zoom_factors() -> Vec<f32> {
    let z = SUPPORTED_ZOOM.lock().unwrap();
    if z.is_empty() {
        vec![1.0, 1.1, 1.25, 1.5, 1.75, 2.0]
    } else {
        z.clone()
    }
}

pub fn set_supported_zoom_factors(factors: &[f32]) {
    let mut v = factors.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(v.contains(&1.0), "supportedZoomFactors array must contain value 1f");
    *SUPPORTED_ZOOM.lock().unwrap() = v;
}

fn binary_search(v: &[f32], x: f32) -> isize {
    match v.binary_search_by(|p| p.partial_cmp(&x).unwrap()) {
        Ok(i) => i as isize,
        Err(i) => -(i as isize) - 1,
    }
}

pub fn zoom_in() -> bool {
    let z = supported_zoom_factors();
    let i = binary_search(&z, zoom_factor());
    let next = if i >= 0 { i + 1 } else { -i - 1 };
    if next as usize >= z.len() {
        return false;
    }
    set_zoom_factor(z[next as usize])
}

pub fn zoom_out() -> bool {
    let z = supported_zoom_factors();
    let i = binary_search(&z, zoom_factor());
    let prev = if i >= 0 { i - 1 } else { -i - 2 };
    if prev < 0 {
        return false;
    }
    set_zoom_factor(z[prev as usize])
}

pub fn zoom_reset() -> bool {
    set_zoom_factor(1.0)
}

/// Resets all scale factors (for tests).
pub fn reset_for_tests() {
    store(&SCALE_FACTOR, 1.0);
    store(&UNZOOMED_SCALE_FACTOR, 1.0);
    store(&ZOOM_FACTOR, 1.0);
    INITIALIZED.store(false, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse() {
        assert_eq!(parse_scale_factor(Some("1.5x")), 1.5);
        assert_eq!(parse_scale_factor(Some("150%")), 1.5);
        assert_eq!(parse_scale_factor(Some("144dpi")), 1.5);
        assert_eq!(parse_scale_factor(Some("abc")), -1.0);
    }
}
