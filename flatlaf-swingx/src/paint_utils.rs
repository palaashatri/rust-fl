//! Color and gradient helpers (`PaintUtils` and `ColorUtilities`).

use flatlaf::graphics::{Graphics2D, Image, Paint};
use flatlaf::{Color, Insets, Rectangle};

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

/// Color between two colors; `t` is between 0 and 1.
pub fn interpolate(from: Color, to: Color, t: f32) -> Color {
    let f = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t + 0.5) as u8;
    Color { r: f(from.r, to.r), g: f(from.g, to.g), b: f(from.b, to.b), a: f(from.a, to.a) }
}
pub fn remove_alpha(c: Color) -> Color {
    set_alpha(c, 255)
}
pub fn set_alpha(c: Color, alpha: u8) -> Color {
    Color { a: alpha, ..c }
}
/// Hue, saturation and brightness.
fn hsb(c: Color) -> (f32, f32, f32) {
    let (max, min) = (c.r.max(c.g).max(c.b) as f32, c.r.min(c.g).min(c.b) as f32);
    (hue(c), if max == 0.0 { 0.0 } else { (max - min) / max }, max / 255.0)
}
fn hue(c: Color) -> f32 {
    let (r, g, b) = (c.r as f32, c.g as f32, c.b as f32);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        (g - b) / d
    } else if max == g {
        2.0 + (b - r) / d
    } else {
        4.0 + (r - g) / d
    };
    (h / 6.0).rem_euclid(1.0)
}
fn from_hue(h: f32, max: f32, min: f32, round: f32) -> Color {
    let f = |shift: f32| {
        let k = ((h + shift).rem_euclid(1.0) * 6.0 - 3.0).abs() - 1.0;
        ((min + (max - min) * k.clamp(0.0, 1.0)) * 255.0 + round) as u8
    };
    Color::rgb(f(0.0), f(-1.0 / 3.0), f(-2.0 / 3.0))
}
/// Changes the saturation (0–1) in the HSB color model.
pub fn set_saturation(c: Color, saturation: f32) -> Color {
    let (h, _, b) = hsb(c);
    set_alpha(from_hue(h, b, b * (1.0 - saturation), 0.5), c.a)
}
/// Changes the brightness (0–1) in the HSB color model.
pub fn set_brightness(c: Color, brightness: f32) -> Color {
    let (h, s, _) = hsb(c);
    set_alpha(from_hue(h, brightness, brightness * (1.0 - s), 0.5), c.a)
}
/// Color in the format `#rrggbb`.
pub fn to_hex_string(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}
/// Hue, saturation and luminance; all between 0 and 1.
pub fn rgb_to_hsl(c: Color) -> [f32; 3] {
    let (max, min) = (c.r.max(c.g).max(c.b) as f32 / 255.0, c.r.min(c.g).min(c.b) as f32 / 255.0);
    let (l, d) = ((max + min) / 2.0, max - min);
    let s = if d == 0.0 { 0.0 } else { d / if l <= 0.5 { max + min } else { 2.0 - max - min } };
    [hue(c), s, l]
}
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Color {
    let d = s * l.min(1.0 - l);
    from_hue(h, l + d, l - d, 0.0)
}

/// Gradients with coordinates between 0 and 1, for [`resize_gradient`].
pub mod gradients {
    use flatlaf::graphics::Paint;
    use flatlaf::Color;

    fn two(c1: u32, c2: u32) -> Paint {
        Paint::vertical_gradient(Color::from_rgb_u32(c1), 0.0, Color::from_rgb_u32(c2), 1.0)
    }
    fn four(colors: [u32; 4]) -> Paint {
        Paint::LinearGradient { x1: 0.0, y1: 0.0, x2: 0.0, y2: 1.0, fractions: vec![0.0, 0.5, 0.51, 1.0], colors: colors.map(Color::from_rgb_u32).to_vec() }
    }
    pub fn blue_experience() -> Paint {
        two(0xa8ccf1, 0x2c3d92)
    }
    pub fn mac_osx_selected() -> Paint {
        two(0x518dec, 0x2460c0)
    }
    pub fn mac_osx() -> Paint {
        two(0xa7d2fa, 0x6393ce)
    }
    pub fn aerith() -> Paint {
        two(0xffffff, 0x406ea1)
    }
    pub fn gray() -> Paint {
        two(0xe2e2e2, 0xfaf8f8)
    }
    pub fn red_xp() -> Paint {
        two(0xec5151, 0xc02424)
    }
    pub fn night_gray() -> Paint {
        two(0x666f7f, 0x262d3d)
    }
    pub fn night_gray_light() -> Paint {
        two(0x818a9b, 0x3a4252)
    }
    pub fn orange_delight() -> Paint {
        four([0xf8c04b, 0xfd9806, 0xf38500, 0xfe7c00])
    }
    pub fn black_star() -> Paint {
        four([0x363e4e, 0x202737, 0x4a5260, 0x7b8491])
    }
}

/// Multiplies the points of a linear gradient with a size. Other paints are not changed.
pub fn resize_gradient(p: &Paint, width: i32, height: i32) -> Paint {
    let (w, h) = (width as f32, height as f32);
    let mut p = p.clone();
    if let Paint::Gradient { x1, y1, x2, y2, .. } | Paint::LinearGradient { x1, y1, x2, y2, .. } = &mut p {
        (*x1, *y1, *x2, *y2) = (*x1 * w, *y1 * h, *x2 * w, *y2 * h);
    }
    p
}

/// Checkerboard, e.g. as background of transparent colors. The squares have half of the size.
pub fn checker_paint(c1: Color, c2: Color, size: i32) -> Paint {
    let half = size / 2;
    let image = Image::paint(size.max(2) as u32, size.max(2) as u32, |g| {
        g.set_color(c2);
        g.fill_rect(0, 0, size, size);
        g.set_color(c1);
        g.fill_rect(half, 0, half, half);
        g.fill_rect(0, half, half, half);
    });
    match image {
        Some(image) => Paint::Texture { image, x: 0.0, y: 0.0, width: size.max(2) as f32, height: size.max(2) as f32 },
        None => Paint::Color(c1),
    }
}
/// White and gray squares of 10 pixels.
pub fn default_checker_paint() -> Paint {
    checker_paint(Color::WHITE, Color::from_rgb_u32(0x808080), 20)
}

/// Paints an image like a border: the corners keep their size, the edges are repeated
/// and the center is stretched or repeated (`GraphicsUtilities.tileStretchPaint`).
pub fn tile_stretch_paint(g: &mut Graphics2D, image: &Image, r: Rectangle, insets: Insets) {
    let (iw, ih) = (image.width() as i32, image.height() as i32);
    let columns = [(0, insets.left, r.x, insets.left), (insets.left, iw - insets.width(), r.x + insets.left, r.width - insets.width()), (iw - insets.right, insets.right, r.x + r.width - insets.right, insets.right)];
    let rows = [(0, insets.top, r.y, insets.top), (insets.top, ih - insets.height(), r.y + insets.top, r.height - insets.height()), (ih - insets.bottom, insets.bottom, r.y + r.height - insets.bottom, insets.bottom)];
    for (sy, sh, dy, dh) in rows {
        for (sx, sw, dx, dw) in columns {
            g.draw_image_region(image, Rectangle::new(dx, dy, dw, dh), Rectangle::new(sx, sy, sw, sh));
        }
    }
}

/// Scaled copy of an image whose larger side has the given size (`GraphicsUtilities.createThumbnail`).
pub fn thumbnail(image: &Image, size: u32) -> Option<Image> {
    let (w, h) = (image.width(), image.height());
    if w >= h { image.scaled_smooth(size, (size * h / w.max(1)).max(1)) } else { image.scaled_smooth((size * w / h).max(1), size) }
}
