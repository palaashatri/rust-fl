//! Color functions (port of `com.formdev.flatlaf.util.ColorFunctions`).

use super::color::Color;
use super::hsl;
use std::fmt;

/// Mix colors in sRGB space (default).
pub const RGB: i32 = 0;
/// Mix colors in linear RGB space.
pub const LRGB: i32 = 1;
/// Mix colors in Oklab space.
pub const OKLAB: i32 = 2;

/// `Math.round(float)` semantics of Java.
#[inline]
pub fn java_round(v: f32) -> i32 {
    (v + 0.5).floor() as i32
}

pub fn lighten(color: Color, amount: f32) -> Color {
    hsl_increase_decrease(color, amount, 2, true)
}
pub fn darken(color: Color, amount: f32) -> Color {
    hsl_increase_decrease(color, amount, 2, false)
}
pub fn saturate(color: Color, amount: f32) -> Color {
    hsl_increase_decrease(color, amount, 1, true)
}
pub fn desaturate(color: Color, amount: f32) -> Color {
    hsl_increase_decrease(color, amount, 1, false)
}
pub fn spin(color: Color, angle: f32) -> Color {
    hsl_increase_decrease(color, angle, 0, true)
}

fn hsl_increase_decrease(color: Color, amount: f32, hsl_index: usize, increase: bool) -> Color {
    let mut hsl = hsl::from_rgb(color);
    let alpha = color.a as f32 / 255.0;
    let amount2 = if increase { amount } else { -amount };
    if hsl_index == 0 {
        hsl[0] = (hsl[0] + amount2) % 360.0;
    } else {
        hsl[hsl_index] = clamp(hsl[hsl_index] + (amount2 * 100.0));
    }
    hsl::to_rgb(hsl[0], hsl[1], hsl[2], alpha)
}

/// Sets the alpha of a color. `amount` in range 0-1.
pub fn fade(color: Color, amount: f32) -> Color {
    let new_alpha = java_round(255.0 * amount).clamp(0, 255);
    color.with_alpha(new_alpha as u8)
}

/// Mixes two colors in sRGB space. `weight` is in range 0-1; larger weight uses more of `color1`.
pub fn mix(color1: Color, color2: Color, weight: f32) -> Color {
    mix_method(color1, color2, weight, RGB)
}

pub fn mix_method(color1: Color, color2: Color, weight: f32, method: i32) -> Color {
    if weight >= 1.0 {
        return color1;
    }
    if weight <= 0.0 {
        return color2;
    }
    if color1 == color2 {
        return color1;
    }
    match method {
        LRGB => mix_linear_rgb(color1, color2, weight),
        OKLAB => mix_oklab(color1, color2, weight),
        _ => mix_rgb(color1, color2, weight),
    }
}

fn mix_rgb(c1: Color, c2: Color, w: f32) -> Color {
    Color::from_ints(
        java_round(lerp(c1.r as f32, c2.r as f32, w)),
        java_round(lerp(c1.g as f32, c2.g as f32, w)),
        java_round(lerp(c1.b as f32, c2.b as f32, w)),
        java_round(lerp(c1.a as f32, c2.a as f32, w)),
    )
}

fn mix_linear_rgb(c1: Color, c2: Color, w: f32) -> Color {
    let a = to_linear_rgb(c1);
    let b = to_linear_rgb(c2);
    from_linear_rgb([lerp(a[0], b[0], w), lerp(a[1], b[1], w), lerp(a[2], b[2], w), lerp(a[3], b[3], w)])
}

fn mix_oklab(c1: Color, c2: Color, w: f32) -> Color {
    let a = to_oklab(c1);
    let b = to_oklab(c2);
    from_oklab([lerp(a[0], b[0], w), lerp(a[1], b[1], w), lerp(a[2], b[2], w), lerp(a[3], b[3], w)])
}

#[inline]
fn lerp(v1: f32, v2: f32, w: f32) -> f32 {
    v2 + ((v1 - v2) * w)
}

/// Mixes with white.
pub fn tint(color: Color, weight: f32) -> Color {
    mix(Color::WHITE, color, weight)
}
pub fn tint_method(color: Color, weight: f32, method: i32) -> Color {
    mix_method(Color::WHITE, color, weight, method)
}
/// Mixes with black.
pub fn shade(color: Color, weight: f32) -> Color {
    mix(Color::BLACK, color, weight)
}
pub fn shade_method(color: Color, weight: f32, method: i32) -> Color {
    mix_method(Color::BLACK, color, weight, method)
}

/// Relative luminance (0-1).
pub fn luma(color: Color) -> f32 {
    let r = gamma_correction(color.r as f32 / 255.0);
    let g = gamma_correction(color.g as f32 / 255.0);
    let b = gamma_correction(color.b as f32 / 255.0);
    (0.2126 * r) + (0.7152 * g) + (0.0722 * b)
}

fn gamma_correction(value: f32) -> f32 {
    if value <= 0.03928 {
        value / 12.92
    } else {
        ((value as f64 + 0.055) / 1.055).powf(2.4) as f32
    }
}

/// Whether the color is dark (luma below 43%).
pub fn is_dark(color: Color) -> bool {
    luma(color) < 0.43
}

/// Applies color functions to a color.
pub fn apply_functions(color: Color, functions: &[ColorFunction]) -> Color {
    if functions.len() == 1 {
        match &functions[0] {
            ColorFunction::Mix { color2, weight } => return mix(color, *color2, weight / 100.0),
            ColorFunction::Mix2 { color1, weight, method } => return mix_method(*color1, color, weight / 100.0, *method),
            _ => {}
        }
    }

    let hsl = hsl::from_rgb(color);
    let alpha = color.a as f32 / 255.0;
    let mut hsla = [hsl[0], hsl[1], hsl[2], alpha * 100.0];
    for f in functions {
        f.apply(&mut hsla);
    }
    hsl::to_rgb(hsla[0], hsla[1], hsla[2], hsla[3] / 100.0)
}

pub fn clamp(value: f32) -> f32 {
    value.clamp(0.0, 100.0)
}

fn clamp1(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

/// A color function that operates on HSLA values (hue 0-360, others 0-100).
#[derive(Clone, Debug, PartialEq)]
pub enum ColorFunction {
    HslIncreaseDecrease { hsl_index: usize, increase: bool, amount: f32, relative: bool, auto_inverse: bool },
    HslChange { hsl_index: usize, value: f32 },
    Fade { amount: f32 },
    Mix { color2: Color, weight: f32 },
    Mix2 { color1: Color, weight: f32, method: i32 },
}

impl ColorFunction {
    pub fn apply(&self, hsla: &mut [f32; 4]) {
        match *self {
            ColorFunction::HslIncreaseDecrease { hsl_index, increase, amount, relative, auto_inverse } => {
                let mut amount2 = if increase { amount } else { -amount };
                if hsl_index == 0 {
                    hsla[0] = (hsla[0] + amount2) % 360.0;
                    return;
                }
                let should_inverse = if increase { hsla[hsl_index] > 65.0 } else { hsla[hsl_index] < 35.0 };
                if auto_inverse && should_inverse {
                    amount2 = -amount2;
                }
                hsla[hsl_index] = clamp(if relative {
                    hsla[hsl_index] * ((100.0 + amount2) / 100.0)
                } else {
                    hsla[hsl_index] + amount2
                });
            }
            ColorFunction::HslChange { hsl_index, value } => {
                hsla[hsl_index] = if hsl_index == 0 { value % 360.0 } else { clamp(value) };
            }
            ColorFunction::Fade { amount } => {
                hsla[3] = clamp(amount);
            }
            ColorFunction::Mix { color2, weight } => {
                let color1 = hsl::to_rgb(hsla[0], hsla[1], hsla[2], hsla[3] / 100.0);
                let color = mix(color1, color2, weight / 100.0);
                let hsl = hsl::from_rgb(color);
                hsla[..3].copy_from_slice(&hsl);
                hsla[3] = (color.a as f32 / 255.0) * 100.0;
            }
            ColorFunction::Mix2 { color1, weight, method } => {
                let color2 = hsl::to_rgb(hsla[0], hsla[1], hsla[2], hsla[3] / 100.0);
                let color = mix_method(color1, color2, weight / 100.0, method);
                let hsl = hsl::from_rgb(color);
                hsla[..3].copy_from_slice(&hsl);
                hsla[3] = (color.a as f32 / 255.0) * 100.0;
            }
        }
    }
}

impl fmt::Display for ColorFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColorFunction::HslIncreaseDecrease { hsl_index, increase, amount, relative, auto_inverse } => {
                let name = match (hsl_index, increase) {
                    (0, _) => "spin",
                    (1, true) => "saturate",
                    (1, false) => "desaturate",
                    (2, true) => "lighten",
                    (2, false) => "darken",
                    (3, true) => "fadein",
                    _ => "fadeout",
                };
                write!(
                    f,
                    "{}({:.0}%{}{})",
                    name,
                    amount,
                    if *relative { " relative" } else { "" },
                    if *auto_inverse { " autoInverse" } else { "" }
                )
            }
            ColorFunction::HslChange { hsl_index, value } => {
                let name = ["changeHue", "changeSaturation", "changeLightness", "changeAlpha"][*hsl_index];
                write!(f, "{}({:.0}{})", name, value, if *hsl_index == 0 { "" } else { "%" })
            }
            ColorFunction::Fade { amount } => write!(f, "fade({:.0}%)", amount),
            ColorFunction::Mix { color2, weight } => write!(f, "mix(#{:08x},{:.0}%)", color2.argb(), weight),
            ColorFunction::Mix2 { color1, weight, .. } => write!(f, "mix2(#{:08x},{:.0}%)", color1.argb(), weight),
        }
    }
}

//---- linear RGB ----

pub(crate) fn to_linear_rgb(color: Color) -> [f32; 4] {
    [
        to_linear(color.r as f32 / 255.0),
        to_linear(color.g as f32 / 255.0),
        to_linear(color.b as f32 / 255.0),
        color.a as f32 / 255.0,
    ]
}

pub(crate) fn from_linear_rgb(lrgb: [f32; 4]) -> Color {
    Color::from_floats(clamp1(from_linear(lrgb[0])), clamp1(from_linear(lrgb[1])), clamp1(from_linear(lrgb[2])), clamp1(lrgb[3]))
}

fn from_linear(x: f32) -> f32 {
    if x >= 0.0031308 {
        (1.055 * (x as f64).powf(1.0 / 2.4) - 0.055) as f32
    } else {
        12.92 * x
    }
}

fn to_linear(x: f32) -> f32 {
    if x >= 0.04045 {
        ((x as f64 + 0.055) / (1.0 + 0.055)).powf(2.4) as f32
    } else {
        x / 12.92
    }
}

//---- Oklab ----

#[allow(clippy::excessive_precision)]
pub(crate) fn to_oklab(color: Color) -> [f32; 4] {
    let [r, g, b, a] = to_linear_rgb(color);
    let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;
    let l_ = (l as f64).cbrt() as f32;
    let m_ = (m as f64).cbrt() as f32;
    let s_ = (s as f64).cbrt() as f32;
    [
        0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
        a,
    ]
}

#[allow(clippy::excessive_precision)]
pub(crate) fn from_oklab(oklab: [f32; 4]) -> Color {
    let [ll, a, b, alpha] = oklab;
    let l_ = ll + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = ll - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = ll - 0.0894841775 * a - 1.2914855480 * b;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    from_linear_rgb([
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
        alpha,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn darken_lighten() {
        // values verified against FlatLaf dumps
        let white = Color::rgb(255, 255, 255);
        let f = ColorFunction::HslIncreaseDecrease { hsl_index: 2, increase: false, amount: 3.0, relative: false, auto_inverse: true };
        assert_eq!(apply_functions(white, &[f]), Color::rgb(0xf7, 0xf7, 0xf7));
        let f = ColorFunction::HslIncreaseDecrease { hsl_index: 2, increase: false, amount: 10.0, relative: false, auto_inverse: true };
        assert_eq!(apply_functions(white, &[f]), Color::rgb(0xe6, 0xe6, 0xe6));
    }

    #[test]
    fn mix_basic() {
        assert_eq!(mix(Color::WHITE, Color::BLACK, 0.5), Color::rgb(128, 128, 128));
        assert_eq!(fade(Color::RED, 0.5).a, 128);
    }

    // port of `TestColorFunctions`

    const DELTA: f32 = 0.0001;

    fn c(rgb: u32) -> Color {
        Color::from_argb(0xff000000 | rgb)
    }
    #[track_caller]
    fn near(expected: [f32; 4], actual: [f32; 4], delta: f32) {
        assert!(expected.iter().zip(actual).all(|(e, a)| (e - a).abs() <= delta), "{expected:?} != {actual:?}");
    }

    #[test]
    fn color_functions() {
        // lighten, darken
        assert_eq!(c(0xff6666), lighten(Color::RED, 0.2));
        assert_eq!(c(0x990000), darken(Color::RED, 0.2));

        // saturate, desaturate
        assert_eq!(c(0x9c3030), saturate(c(0x884444), 0.2));
        assert_eq!(c(0x745858), desaturate(c(0x884444), 0.2));

        // spin
        assert_eq!(c(0xffaa00), spin(Color::RED, 40.0));
        assert_eq!(c(0xff00aa), spin(Color::RED, -40.0));

        // fade
        assert_eq!(Color::from_argb(0x33ff0000), fade(Color::RED, 0.2));
        assert_eq!(Color::from_argb(0xccff0000), fade(Color::RED, 0.8));
        assert_eq!(Color::from_argb(0xccff0000), fade(Color::from_argb(0x10ff0000), 0.8));

        // mix
        assert_eq!(c(0x1ae600), mix(Color::RED, Color::GREEN, 0.1));
        assert_eq!(c(0x40bf00), mix(Color::RED, Color::GREEN, 0.25));
        assert_eq!(c(0x808000), mix(Color::RED, Color::GREEN, 0.5));
        assert_eq!(c(0xbf4000), mix(Color::RED, Color::GREEN, 0.75));
        assert_eq!(c(0xe61a00), mix(Color::RED, Color::GREEN, 0.9));

        // tint
        assert_eq!(c(0xff40ff), tint(Color::MAGENTA, 0.25));
        assert_eq!(c(0xff80ff), tint(Color::MAGENTA, 0.5));
        assert_eq!(c(0xffbfff), tint(Color::MAGENTA, 0.75));

        // shade
        assert_eq!(c(0xbf00bf), shade(Color::MAGENTA, 0.25));
        assert_eq!(c(0x800080), shade(Color::MAGENTA, 0.5));
        assert_eq!(c(0x400040), shade(Color::MAGENTA, 0.75));
    }

    #[test]
    fn color_functions_with_color_spaces() {
        // mix
        assert_eq!(c(0x808000), mix_method(Color::RED, Color::GREEN, 0.5, RGB));
        assert_eq!(c(0xbcbc00), mix_method(Color::RED, Color::GREEN, 0.5, LRGB));
        assert_eq!(c(0xd0a800), mix_method(Color::RED, Color::GREEN, 0.5, OKLAB));
        assert_eq!(c(0xbf4000), mix_method(Color::RED, Color::GREEN, 0.75, RGB));
        assert_eq!(c(0xe18900), mix_method(Color::RED, Color::GREEN, 0.75, LRGB));
        assert_eq!(c(0xed7300), mix_method(Color::RED, Color::GREEN, 0.75, OKLAB));

        // tint
        assert_eq!(c(0xff80ff), tint_method(Color::MAGENTA, 0.5, RGB));
        assert_eq!(c(0xffbcff), tint_method(Color::MAGENTA, 0.5, LRGB));
        assert_eq!(c(0xffa6ff), tint_method(Color::MAGENTA, 0.5, OKLAB));
        assert_eq!(c(0xffbfff), tint_method(Color::MAGENTA, 0.75, RGB));
        assert_eq!(c(0xffe1ff), tint_method(Color::MAGENTA, 0.75, LRGB));
        assert_eq!(c(0xffd4ff), tint_method(Color::MAGENTA, 0.75, OKLAB));

        // shade
        assert_eq!(c(0x800080), shade_method(Color::MAGENTA, 0.5, RGB));
        assert_eq!(c(0xbc00bc), shade_method(Color::MAGENTA, 0.5, LRGB));
        assert_eq!(c(0x630063), shade_method(Color::MAGENTA, 0.5, OKLAB));
        assert_eq!(c(0x400040), shade_method(Color::MAGENTA, 0.75, RGB));
        assert_eq!(c(0x890089), shade_method(Color::MAGENTA, 0.75, LRGB));
        assert_eq!(c(0x220022), shade_method(Color::MAGENTA, 0.75, OKLAB));
    }

    #[test]
    fn luma_values() {
        assert_eq!(0.0, luma(Color::BLACK));
        assert_eq!(1.0, luma(Color::WHITE));

        assert_eq!(0.2126, luma(Color::RED));
        assert_eq!(0.7152, luma(Color::GREEN));
        assert_eq!(0.0722, luma(Color::BLUE));

        assert_eq!(0.9278, luma(Color::YELLOW));
        assert_eq!(0.7874, luma(Color::CYAN));

        assert_eq!(0.051269464, luma(Color::DARK_GRAY));
        assert_eq!(0.21586052, luma(Color::GRAY));
        assert_eq!(0.52711517, luma(Color::LIGHT_GRAY));
    }

    #[test]
    fn is_dark_values() {
        assert!(is_dark(Color::BLACK));
        assert!(is_dark(Color::DARK_GRAY));
        assert!(is_dark(Color::GRAY));
        assert!(is_dark(Color::RED));
        assert!(is_dark(Color::BLUE));

        assert!(!is_dark(Color::WHITE));
        assert!(!is_dark(Color::LIGHT_GRAY));
        assert!(!is_dark(Color::GREEN));
        assert!(!is_dark(Color::YELLOW));
        assert!(!is_dark(Color::CYAN));
    }

    #[test]
    fn linear_rgb() {
        // common 8-bit values
        near([0.0, 0.000304, 0.002428, 1.0], to_linear_rgb(Color::rgb(0, 1, 8)), DELTA);
        near([0.003035, 0.003347, 0.051269, 1.0], to_linear_rgb(Color::rgb(10, 11, 64)), DELTA);
        near([0.215861, 0.527115, 1.0, 1.0], to_linear_rgb(Color::rgb(128, 192, 255)), DELTA);

        // alpha must not change
        near([0.0, 0.0, 0.0, 128.0 / 255.0], to_linear_rgb(Color::rgba(0, 0, 0, 128)), 0.0);
        assert_eq!(Color::rgba(0, 0, 0, 128), from_linear_rgb(to_linear_rgb(Color::rgba(0, 0, 0, 128))));

        // all 256 8-bit values
        for i in (0..255).step_by(3) {
            let c = Color::rgb(i, i + 1, i + 2);
            assert_eq!(c, from_linear_rgb(to_linear_rgb(c)));
            assert_eq!(mix_method(c, Color::GREEN, 0.3, LRGB), mix_method(Color::GREEN, c, 1.0 - 0.3, LRGB));
        }
    }

    #[test]
    fn oklab() {
        // known reference values
        near([0.0, 0.0, 0.0, 1.0], to_oklab(Color::BLACK), 0.0);
        near([1.0, 0.0, 0.0, 1.0], to_oklab(Color::WHITE), DELTA);
        near([0.6280, 0.2249, 0.1258, 1.0], to_oklab(Color::RED), DELTA);
        near([0.8664, -0.2339, 0.1795, 1.0], to_oklab(Color::GREEN), DELTA);
        near([0.4520, -0.0324, -0.3116, 1.0], to_oklab(Color::BLUE), DELTA);

        // gray
        near([0.8077962, 0.0, 0.0, 1.0], to_oklab(Color::LIGHT_GRAY), DELTA);
        near([0.5998708, 0.0, 0.0, 1.0], to_oklab(Color::GRAY), DELTA);

        // round trip
        oklab_round_trip(Color::WHITE);
        oklab_round_trip(Color::LIGHT_GRAY);
        oklab_round_trip(Color::GRAY);
        oklab_round_trip(Color::DARK_GRAY);
        oklab_round_trip(Color::BLACK);
        oklab_round_trip(Color::RED);
        oklab_round_trip(Color::PINK);
        oklab_round_trip(Color::ORANGE);
        oklab_round_trip(Color::YELLOW);
        oklab_round_trip(Color::GREEN);
        oklab_round_trip(Color::MAGENTA);
        oklab_round_trip(Color::CYAN);
        oklab_round_trip(Color::BLUE);
    }

    fn oklab_round_trip(c: Color) {
        assert_eq!(c.argb(), from_oklab(to_oklab(c)).argb());
        assert_eq!(mix_method(c, Color::GREEN, 0.3, OKLAB), mix_method(Color::GREEN, c, 1.0 - 0.3, OKLAB));
    }
}
