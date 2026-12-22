//! Font descriptor (port of the parts of `java.awt.Font` used by FlatLaf).
//!
//! This is a pure description (family, style, size). Glyph loading and
//! rendering is done by [`crate::graphics::text`].

use std::fmt;
use std::rc::Rc;

/// A font: family, style bits and size in points.
#[derive(Clone, PartialEq)]
pub struct Font {
    family: Rc<str>,
    style: i32,
    size: f32,
}

impl Font {
    pub const PLAIN: i32 = 0;
    pub const BOLD: i32 = 1;
    pub const ITALIC: i32 = 2;

    /// Logical font family names (like Java).
    pub const DIALOG: &'static str = "Dialog";
    pub const DIALOG_INPUT: &'static str = "DialogInput";
    pub const SANS_SERIF: &'static str = "SansSerif";
    pub const SERIF: &'static str = "Serif";
    pub const MONOSPACED: &'static str = "Monospaced";

    pub const LOGICAL_FAMILIES: [&'static str; 5] = ["Dialog", "DialogInput", "Monospaced", "SansSerif", "Serif"];

    pub fn new(family: &str, style: i32, size: f32) -> Font {
        // logical font families of Java (names are case-insensitive)
        let logical = Font::LOGICAL_FAMILIES.iter().find(|f| f.eq_ignore_ascii_case(family));
        Font { family: Rc::from(logical.copied().unwrap_or(family)), style, size }
    }

    pub fn family(&self) -> &str {
        &self.family
    }
    /// Java `Font.getName()`: for this port identical to the family.
    pub fn name(&self) -> &str {
        &self.family
    }
    pub fn style(&self) -> i32 {
        self.style
    }
    /// Size as integer (rounded like Java `Font.getSize()`).
    pub fn size(&self) -> i32 {
        (self.size + 0.5) as i32
    }
    pub fn size2d(&self) -> f32 {
        self.size
    }
    pub fn is_bold(&self) -> bool {
        self.style & Font::BOLD != 0
    }
    pub fn is_italic(&self) -> bool {
        self.style & Font::ITALIC != 0
    }
    pub fn is_plain(&self) -> bool {
        self.style == 0
    }

    pub fn derive_size(&self, size: f32) -> Font {
        Font { family: self.family.clone(), style: self.style, size }
    }
    pub fn derive_style(&self, style: i32) -> Font {
        Font { family: self.family.clone(), style, size: self.size }
    }
    pub fn derive(&self, style: i32, size: f32) -> Font {
        Font { family: self.family.clone(), style, size }
    }

    pub fn style_name(&self) -> &'static str {
        match self.style & 3 {
            0 => "plain",
            1 => "bold",
            2 => "italic",
            _ => "bolditalic",
        }
    }
}

impl fmt::Debug for Font {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.family, self.style_name(), self.size())
    }
}

impl fmt::Display for Font {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}
