//! HSL color conversion (port of `com.formdev.flatlaf.util.HSLColor`).
//!
//! Hue is in degrees 0-360, saturation and lightness are percentages 0-100.

use super::color::Color;

/// An immutable HSL color with alpha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HslColor {
    rgb: Color,
    hsl: [f32; 3],
    alpha: f32,
}

impl HslColor {
    pub fn from_color(rgb: Color) -> HslColor {
        HslColor { rgb, hsl: from_rgb(rgb), alpha: rgb.a as f32 / 255.0 }
    }

    pub fn from_hsl(h: f32, s: f32, l: f32, alpha: f32) -> HslColor {
        let rgb = to_rgb(h, s, l, alpha);
        HslColor { rgb, hsl: [h, s, l], alpha }
    }

    pub fn hue(&self) -> f32 {
        self.hsl[0]
    }
    pub fn saturation(&self) -> f32 {
        self.hsl[1]
    }
    pub fn luminance(&self) -> f32 {
        self.hsl[2]
    }
    pub fn alpha(&self) -> f32 {
        self.alpha
    }
    pub fn rgb(&self) -> Color {
        self.rgb
    }

    /// Color with hue adjusted to `degrees`.
    pub fn adjust_hue(&self, degrees: f32) -> Color {
        to_rgb(degrees, self.hsl[1], self.hsl[2], self.alpha)
    }
    /// Color with luminance adjusted to `percent`.
    pub fn adjust_luminance(&self, percent: f32) -> Color {
        to_rgb(self.hsl[0], self.hsl[1], percent, self.alpha)
    }
    /// Color with saturation adjusted to `percent`.
    pub fn adjust_saturation(&self, percent: f32) -> Color {
        to_rgb(self.hsl[0], percent, self.hsl[2], self.alpha)
    }
    /// Darker shade (`percent` 0-100).
    pub fn adjust_shade(&self, percent: f32) -> Color {
        let multiplier = (100.0 - percent) / 100.0;
        let l = (self.hsl[2] * multiplier).max(0.0);
        to_rgb(self.hsl[0], self.hsl[1], l, self.alpha)
    }
    /// Lighter tone (`percent` 0-100).
    pub fn adjust_tone(&self, percent: f32) -> Color {
        let multiplier = (100.0 + percent) / 100.0;
        let l = (self.hsl[2] * multiplier).min(100.0);
        to_rgb(self.hsl[0], self.hsl[1], l, self.alpha)
    }
    /// Complementary color (hue rotated by 180 degrees).
    pub fn complementary(&self) -> Color {
        let hue = (self.hsl[0] + 180.0) % 360.0;
        to_rgb(hue, self.hsl[1], self.hsl[2], 1.0)
    }
}

/// Converts an RGB color to HSL values `[h, s, l]`.
pub fn from_rgb(color: Color) -> [f32; 3] {
    let r = color.r as f32 / 255.0;
    let g = color.g as f32 / 255.0;
    let b = color.b as f32 / 255.0;

    let min = r.min(g.min(b));
    let max = r.max(g.max(b));

    let mut h = 0.0f32;
    if max == min {
        h = 0.0;
    } else if max == r {
        h = ((60.0 * (g - b) / (max - min)) + 360.0) % 360.0;
    } else if max == g {
        h = (60.0 * (b - r) / (max - min)) + 120.0;
    } else if max == b {
        h = (60.0 * (r - g) / (max - min)) + 240.0;
    }

    let l = (max + min) / 2.0;

    let s = if max == min {
        0.0
    } else if l <= 0.5 {
        (max - min) / (max + min)
    } else {
        (max - min) / (2.0 - max - min)
    };

    [h, s * 100.0, l * 100.0]
}

/// Converts HSL values to an RGB color. `alpha` is in range 0-1.
pub fn to_rgb(h: f32, s: f32, l: f32, alpha: f32) -> Color {
    let s = s.clamp(0.0, 100.0);
    let l = l.clamp(0.0, 100.0);
    let alpha = alpha.clamp(0.0, 1.0);

    let mut h = h % 360.0;
    h /= 360.0;
    let s = s / 100.0;
    let l = l / 100.0;

    let q = if l < 0.5 { l * (1.0 + s) } else { (l + s) - (s * l) };
    let p = 2.0 * l - q;

    let r = hue_to_rgb(p, q, h + (1.0 / 3.0)).max(0.0).min(1.0);
    let g = hue_to_rgb(p, q, h).max(0.0).min(1.0);
    let b = hue_to_rgb(p, q, h - (1.0 / 3.0)).max(0.0).min(1.0);

    Color::from_floats(r, g, b, alpha)
}

/// Converts HSL array to RGB.
pub fn to_rgb_arr(hsl: [f32; 3], alpha: f32) -> Color {
    to_rgb(hsl[0], hsl[1], hsl[2], alpha)
}

fn hue_to_rgb(p: f32, q: f32, mut h: f32) -> f32 {
    if h < 0.0 {
        h += 1.0;
    }
    if h > 1.0 {
        h -= 1.0;
    }
    if 6.0 * h < 1.0 {
        return p + ((q - p) * 6.0 * h);
    }
    if 2.0 * h < 1.0 {
        return q;
    }
    if 3.0 * h < 2.0 {
        return p + ((q - p) * 6.0 * ((2.0 / 3.0) - h));
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        for c in [Color::rgb(0x38, 0x9f, 0xd6), Color::rgb(0, 0, 0), Color::rgb(255, 255, 255), Color::rgb(0xdb, 0x58, 0x60)] {
            let hsl = from_rgb(c);
            assert_eq!(to_rgb(hsl[0], hsl[1], hsl[2], 1.0), c);
        }
    }
}
