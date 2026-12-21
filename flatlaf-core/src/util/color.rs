//! RGBA color type (port of the parts of `java.awt.Color` that FlatLaf relies on).

use std::fmt;

/// An sRGB color with 8-bit red, green, blue and alpha components.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const WHITE: Color = Color::rgb(255, 255, 255);
    pub const LIGHT_GRAY: Color = Color::rgb(192, 192, 192);
    pub const GRAY: Color = Color::rgb(128, 128, 128);
    pub const DARK_GRAY: Color = Color::rgb(64, 64, 64);
    pub const BLACK: Color = Color::rgb(0, 0, 0);
    pub const RED: Color = Color::rgb(255, 0, 0);
    pub const PINK: Color = Color::rgb(255, 175, 175);
    pub const ORANGE: Color = Color::rgb(255, 200, 0);
    pub const YELLOW: Color = Color::rgb(255, 255, 0);
    pub const GREEN: Color = Color::rgb(0, 255, 0);
    pub const MAGENTA: Color = Color::rgb(255, 0, 255);
    pub const CYAN: Color = Color::rgb(0, 255, 255);
    pub const BLUE: Color = Color::rgb(0, 0, 255);
    pub const TRANSPARENT: Color = Color::rgba(0, 0, 0, 0);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
        Color { r, g, b, a }
    }

    /// Creates a color from integer components, clamped to 0-255 (like `new Color(int,int,int,int)`).
    pub fn from_ints(r: i32, g: i32, b: i32, a: i32) -> Color {
        let c = |v: i32| v.clamp(0, 255) as u8;
        Color { r: c(r), g: c(g), b: c(b), a: c(a) }
    }

    /// Creates an opaque color from a `0xRRGGBB` value (like `new Color(int)`).
    pub const fn from_rgb_u32(rgb: u32) -> Color {
        Color { r: (rgb >> 16) as u8, g: (rgb >> 8) as u8, b: rgb as u8, a: 255 }
    }

    /// Creates a color from a `0xAARRGGBB` value (like `new Color(int, true)`).
    pub const fn from_argb(argb: u32) -> Color {
        Color { r: (argb >> 16) as u8, g: (argb >> 8) as u8, b: argb as u8, a: (argb >> 24) as u8 }
    }

    /// Creates a color from float components in range 0-1 (like `new Color(float,float,float,float)`).
    pub fn from_floats(r: f32, g: f32, b: f32, a: f32) -> Color {
        let c = |v: f32| ((v * 255.0 + 0.5) as i32).clamp(0, 255) as u8;
        Color { r: c(r), g: c(g), b: c(b), a: c(a) }
    }

    /// Returns the color as `0xAARRGGBB` (like `Color.getRGB()`).
    pub const fn argb(&self) -> u32 {
        ((self.a as u32) << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// Returns the color as `0xRRGGBB` (without alpha).
    pub const fn rgb_u32(&self) -> u32 {
        self.argb() & 0xffffff
    }

    pub const fn with_alpha(self, a: u8) -> Color {
        Color { a, ..self }
    }

    pub fn red(&self) -> i32 {
        self.r as i32
    }
    pub fn green(&self) -> i32 {
        self.g as i32
    }
    pub fn blue(&self) -> i32 {
        self.b as i32
    }
    pub fn alpha(&self) -> i32 {
        self.a as i32
    }

    pub fn is_opaque(&self) -> bool {
        self.a == 255
    }

    /// Hex string in FlatLaf notation: `#rrggbb` or `#rrggbbaa`.
    pub fn to_hex(&self) -> String {
        if self.a == 255 {
            format!("#{:06x}", self.rgb_u32())
        } else {
            format!("#{:06x}{:02x}", self.rgb_u32(), self.a)
        }
    }

    /// Like `java.awt.Color.brighter()`.
    pub fn brighter(&self) -> Color {
        const FACTOR: f64 = 0.7;
        let (mut r, mut g, mut b) = (self.r as i32, self.g as i32, self.b as i32);
        let i = (1.0 / (1.0 - FACTOR)) as i32;
        if r == 0 && g == 0 && b == 0 {
            return Color::rgba(i as u8, i as u8, i as u8, self.a);
        }
        if r > 0 && r < i {
            r = i;
        }
        if g > 0 && g < i {
            g = i;
        }
        if b > 0 && b < i {
            b = i;
        }
        Color::from_ints(
            ((r as f64 / FACTOR) as i32).min(255),
            ((g as f64 / FACTOR) as i32).min(255),
            ((b as f64 / FACTOR) as i32).min(255),
            self.a as i32,
        )
    }

    /// Like `java.awt.Color.darker()`.
    pub fn darker(&self) -> Color {
        const FACTOR: f64 = 0.7;
        Color::from_ints(
            ((self.r as f64 * FACTOR) as i32).max(0),
            ((self.g as f64 * FACTOR) as i32).max(0),
            ((self.b as f64 * FACTOR) as i32).max(0),
            self.a as i32,
        )
    }

    /// Converts to premultiplied tiny-skia color.
    pub fn to_skia(&self) -> tiny_skia::Color {
        tiny_skia::Color::from_rgba8(self.r, self.g, self.b, self.a)
    }
}

impl fmt::Debug for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}
