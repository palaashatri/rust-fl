//! Blending modes for images (`BlendComposite`).

use flatlaf::graphics::{Graphics2D, Image};

use crate::image_filters::ImageFilter;
use crate::paint_utils::{hsl_to_rgb, rgb_to_hsl};

/// How the color of an image is mixed with the color below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlendMode {
    Average,
    Stamp,
    Darken,
    Multiply,
    ColorBurn,
    InverseColorBurn,
    SoftBurn,
    Subtract,
    Lighten,
    Screen,
    ColorDodge,
    InverseColorDodge,
    SoftDodge,
    Add,
    Overlay,
    SoftLight,
    HardLight,
    VividLight,
    LinearLight,
    PinLight,
    HardMix,
    Reflect,
    Glow,
    Freeze,
    Heat,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
    Negation,
    Red,
    Green,
    Blue,
}

use BlendMode::*;

impl BlendMode {
    pub const ALL: [BlendMode; 35] = [
        Average, Stamp, Darken, Multiply, ColorBurn, InverseColorBurn, SoftBurn, Subtract, Lighten, Screen, ColorDodge, InverseColorDodge, SoftDodge, Add, Overlay, SoftLight,
        HardLight, VividLight, LinearLight, PinLight, HardMix, Reflect, Glow, Freeze, Heat, Difference, Exclusion, Hue, Saturation, Color, Luminosity, Negation, Red, Green, Blue,
    ];

    /// Result for one color channel of modes that work on single channels.
    fn channel(self, s: i32, d: i32) -> i32 {
        // division that gives a large value instead of an error
        let div = |a: i32, b: i32| if b == 0 { i32::MAX } else { a / b };
        let burn = |a: i32, b: i32, shift: i32| if a == 0 { 0 } else { (255 - (((255 - b) << shift) / a)).max(0) };
        let dodge = |a: i32, b: i32, shift: i32| if a == 255 { 255 } else { ((b << shift) / (255 - a)).min(255) };
        match self {
            Average => (s + d) >> 1,
            Stamp => (d + 2 * s - 256).clamp(0, 255),
            Darken => s.min(d),
            Lighten => s.max(d),
            Multiply => (s * d) >> 8,
            Screen => 255 - (((255 - s) * (255 - d)) >> 8),
            ColorBurn => burn(s, d, 8),
            InverseColorBurn => burn(d, s, 8),
            SoftBurn if d + s < 256 => dodge(d, s, 7),
            SoftBurn => burn(s, d, 7),
            Subtract => (s + d - 256).max(0),
            ColorDodge => dodge(s, d, 8),
            InverseColorDodge => dodge(d, s, 8),
            SoftDodge if d + s < 256 => dodge(s, d, 7),
            SoftDodge => burn(d, s, 7),
            Add => (s + d).min(255),
            Overlay if d < 128 => (d * s) >> 7,
            Overlay => 255 - (((255 - d) * (255 - s)) >> 7),
            HardLight => Overlay.channel(d, s),
            SoftLight => {
                let m = s * d / 255;
                m + d * (255 - ((255 - d) * (255 - s) / 255) - m) / 255
            }
            VividLight if s < 128 => burn(s, d, 7),
            VividLight => dodge(s, d, 7),
            LinearLight if s < 128 => (d + 2 * s - 255).max(0),
            LinearLight => (d + 2 * (s - 128)).min(255),
            PinLight if s < 128 => d.min(2 * s),
            PinLight => d.max(2 * (s - 128)),
            HardMix => if s < 256 - d { 0 } else { 255 },
            Reflect => div(d * d, 255 - s).min(255),
            Glow => div(s * s, 255 - d).min(255),
            Freeze => (255 - div((255 - d) * (255 - d), s).min(255)).max(0),
            Heat => (255 - div((255 - s) * (255 - s), d).min(255)).max(0),
            Difference => (d - s).abs(),
            Exclusion => d + s - ((d * s) >> 7),
            Negation => 255 - (255 - s - d).abs(),
            Hue | Saturation | Color | Luminosity | Red | Green | Blue => d,
        }
    }

    /// Mixes an ARGB color (not premultiplied) with the one below. `alpha` is the strength of the effect.
    pub fn blend(self, src: u32, dst: u32, alpha: f32) -> u32 {
        let ([sa, s @ ..], [da, d @ ..]) = (src.to_be_bytes(), dst.to_be_bytes());
        let hsl = |c: [u8; 3]| rgb_to_hsl(flatlaf::Color::rgb(c[0], c[1], c[2]));
        let rgb = |h: f32, s: f32, l: f32| {
            let c = hsl_to_rgb(h, s, l);
            [c.r, c.g, c.b]
        };
        let c: [u8; 3] = match self {
            Red => [s[0], d[1], d[2]],
            Green => [d[0], s[1], d[2]],
            Blue => [d[0], d[1], s[2]],
            Hue | Saturation | Color | Luminosity => {
                let (s, d) = (hsl(s), hsl(d));
                match self {
                    Hue => rgb(s[0], d[1], d[2]),
                    Saturation => rgb(d[0], s[1], d[2]),
                    Color => rgb(s[0], s[1], d[2]),
                    _ => rgb(d[0], d[1], s[2]),
                }
            }
            _ => std::array::from_fn(|i| self.channel(s[i] as i32, d[i] as i32) as u8),
        };
        let a = if self == Add { (sa as i32 + da as i32).min(255) } else { sa as i32 + da as i32 - sa as i32 * da as i32 / 255 };
        let mix = |d: u8, r: i32| (d as f32 + (r - d as i32) as f32 * alpha) as u8;
        u32::from_be_bytes([mix(da, a), mix(d[0], c[0] as i32), mix(d[1], c[1] as i32), mix(d[2], c[2] as i32)])
    }

    /// Mixes an image with the image below. Both must have the same size.
    pub fn blend_images(self, src: &Image, dst: &Image, alpha: f32) -> Option<Image> {
        let (s, d) = (src.to_argb(), dst.to_argb());
        let size = (src.width(), src.height());
        let out: Vec<u32> = s.iter().zip(&d).map(|(s, d)| self.blend(*s, *d, alpha)).collect();
        if size == (dst.width(), dst.height()) { Image::from_argb(size.0, size.1, &out) } else { None }
    }
}

/// Paints an image with a blending mode. `x` and `y` are in device pixels, and the clip is ignored.
pub fn draw_blended(g: &mut Graphics2D, image: &Image, x: i32, y: i32, mode: BlendMode, alpha: f32) {
    let src = image.to_argb();
    let (w, h) = (g.width() as i32, g.height() as i32);
    let iw = image.width() as i32;
    let pixels = g.pixmap().pixels_mut();
    for (i, s) in src.iter().enumerate() {
        let (px, py) = (x + i as i32 % iw, y + i as i32 / iw);
        if px >= 0 && py >= 0 && px < w && py < h {
            let p = &mut pixels[(py * w + px) as usize];
            let c = p.demultiply();
            let [a, r, g, b] = mode.blend(*s, u32::from_be_bytes([c.alpha(), c.red(), c.green(), c.blue()]), alpha).to_be_bytes();
            *p = flatlaf::graphics::ColorU8::from_rgba(r, g, b, a).premultiply();
        }
    }
}

/// Paints an image and applies a filter to the result in the bounds of the image (`FilterComposite`).
/// `x` and `y` are in device pixels, and the clip is ignored.
pub fn draw_filtered(g: &mut Graphics2D, image: &Image, x: i32, y: i32, alpha: f32, filter: &dyn ImageFilter) {
    let (w, h) = (g.width() as i32, g.height() as i32);
    let (x1, y1) = (x.max(0), y.max(0));
    let (x2, y2) = ((x + image.width() as i32).min(w), (y + image.height() as i32).min(h));
    if x1 >= x2 || y1 >= y2 {
        return;
    }
    let src = image.to_argb();
    let at = |px: i32, py: i32| (py * w + px) as usize;
    let pixels = g.pixmap().pixels_mut();
    let area = || (y1..y2).flat_map(|py| (x1..x2).map(move |px| (px, py)));
    let over = |s: u32, d: u32| {
        let ([sa, s @ ..], [da, d @ ..]) = (s.to_be_bytes(), d.to_be_bytes());
        let (sa, da) = (sa as f32 / 255.0 * alpha.clamp(0.0, 1.0), da as f32 / 255.0);
        let a = sa + da * (1.0 - sa);
        let c = |i: usize| if a == 0.0 { 0 } else { ((s[i] as f32 * sa + d[i] as f32 * da * (1.0 - sa)) / a).round() as u8 };
        u32::from_be_bytes([(a * 255.0).round() as u8, c(0), c(1), c(2)])
    };
    let composed: Vec<u32> = area()
        .map(|(px, py)| {
            let d = pixels[at(px, py)].demultiply();
            over(src[((py - y) * image.width() as i32 + px - x) as usize], u32::from_be_bytes([d.alpha(), d.red(), d.green(), d.blue()]))
        })
        .collect();
    for ((px, py), c) in area().zip(filter.filter_argb((x2 - x1) as usize, (y2 - y1) as usize, &composed)) {
        let [a, r, g, b] = c.to_be_bytes();
        pixels[at(px, py)] = flatlaf::graphics::ColorU8::from_rgba(r, g, b, a).premultiply();
    }
}

/// Color with the given alpha, e.g. for painting a tint with [`BlendMode::Color`].
pub fn solid_image(width: u32, height: u32, c: flatlaf::Color) -> Option<Image> {
    let argb = u32::from_be_bytes([c.a, c.r, c.g, c.b]);
    Image::from_argb(width, height, &vec![argb; width as usize * height as usize])
}
