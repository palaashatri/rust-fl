//! Color and gradient helpers (`PaintUtils` and `ColorUtilities`).

use flatlaf::Color;

/// Blends a color over another one.
pub fn blend(old: Option<Color>, c: Color) -> Color {
    let Some(old) = old.filter(|_| c.a < 255) else { return c };
    let a = c.a as u32 + 1;
    let f = |o: u8, n: u8| ((o as u32 * (256 - a) + n as u32 * a) >> 8) as u8;
    Color { r: f(old.r, c.r), g: f(old.g, c.g), b: f(old.b, c.b), a: 255 }
}

/// Black or white, whichever has more contrast to the background.
pub fn compute_foreground(background: Color) -> Color {
    let luma = background.r as u32 * 30 + background.g as u32 * 59 + background.b as u32 * 11;
    if luma >= 12800 { Color::rgb(0, 0, 0) } else { Color::rgb(255, 255, 255) }
}
