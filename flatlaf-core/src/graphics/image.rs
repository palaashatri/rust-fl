//! Raster images (counterpart of `java.awt.image.BufferedImage`).

use crate::util::color::Color;
use crate::util::gray_filter::GrayFilter;
use std::rc::Rc;
use tiny_skia::Pixmap;

/// An immutable, reference counted RGBA image (premultiplied alpha).
#[derive(Clone)]
pub struct Image {
    pixmap: Rc<Pixmap>,
}

impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Image({}x{})", self.width(), self.height())
    }
}

impl Image {
    pub fn from_pixmap(p: Pixmap) -> Image {
        Image { pixmap: Rc::new(p) }
    }

    /// Creates a transparent image.
    pub fn new(width: u32, height: u32) -> Option<Image> {
        Pixmap::new(width.max(1), height.max(1)).map(Image::from_pixmap)
    }

    /// Creates an image by painting into it.
    pub fn paint(width: u32, height: u32, f: impl FnOnce(&mut super::Graphics2D)) -> Option<Image> {
        let mut p = Pixmap::new(width.max(1), height.max(1))?;
        {
            let mut g = super::Graphics2D::new(&mut p);
            f(&mut g);
        }
        Some(Image::from_pixmap(p))
    }

    /// Decodes a PNG image.
    pub fn decode_png(data: &[u8]) -> Option<Image> {
        Pixmap::decode_png(data).ok().map(Image::from_pixmap)
    }

    /// Loads a PNG image from a file.
    pub fn load_png(path: impl AsRef<std::path::Path>) -> Option<Image> {
        Pixmap::load_png(path).ok().map(Image::from_pixmap)
    }

    /// Creates an image from non-premultiplied RGBA bytes.
    pub fn from_rgba(width: u32, height: u32, rgba: &[u8]) -> Option<Image> {
        let mut p = Pixmap::new(width, height)?;
        for (dst, src) in p.pixels_mut().iter_mut().zip(rgba.chunks_exact(4)) {
            *dst = tiny_skia::ColorU8::from_rgba(src[0], src[1], src[2], src[3]).premultiply();
        }
        Some(Image::from_pixmap(p))
    }

    pub fn width(&self) -> u32 {
        self.pixmap.width()
    }
    pub fn height(&self) -> u32 {
        self.pixmap.height()
    }
    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }

    /// Returns the (non-premultiplied) color of a pixel.
    pub fn pixel(&self, x: u32, y: u32) -> Option<Color> {
        let p = self.pixmap.pixel(x, y)?.demultiply();
        Some(Color::rgba(p.red(), p.green(), p.blue(), p.alpha()))
    }

    /// Applies a per-pixel filter on non-premultiplied ARGB values.
    pub fn filter(&self, f: impl Fn(u32) -> u32) -> Image {
        let mut p = (*self.pixmap).clone();
        for px in p.pixels_mut() {
            let c = px.demultiply();
            let argb = ((c.alpha() as u32) << 24) | ((c.red() as u32) << 16) | ((c.green() as u32) << 8) | c.blue() as u32;
            let r = f(argb);
            *px = tiny_skia::ColorU8::from_rgba((r >> 16) as u8, (r >> 8) as u8, r as u8, (r >> 24) as u8).premultiply();
        }
        Image::from_pixmap(p)
    }

    /// Scales the image by averaging pixels (`Image.getScaledInstance(..., SCALE_SMOOTH)`).
    pub fn scaled_smooth(&self, width: u32, height: u32) -> Option<Image> {
        let (sw, sh) = (self.width(), self.height());
        let src = self.pixmap.pixels();
        let mut p = Pixmap::new(width.max(1), height.max(1))?;
        // source pixels and weights for each destination pixel
        let weights = |src: u32, dst: u32| -> Vec<Vec<(usize, f32)>> {
            let f = src as f32 / dst as f32;
            (0..dst)
                .map(|i| {
                    let (a, b) = (i as f32 * f, (i + 1) as f32 * f);
                    (a as u32..(b.ceil() as u32).min(src)).map(|j| (j as usize, (b.min(j as f32 + 1.0) - a.max(j as f32)).max(0.0) / f)).collect()
                })
                .collect()
        };
        let (wx, wy) = (weights(sw, p.width()), weights(sh, p.height()));
        let dw = p.width() as usize;
        for (y, wy) in wy.iter().enumerate() {
            for (x, wx) in wx.iter().enumerate() {
                let mut s = [0f32; 4];
                for (sy, fy) in wy {
                    for (sx, fx) in wx {
                        let c = src[sy * sw as usize + sx];
                        for (s, v) in s.iter_mut().zip([c.red(), c.green(), c.blue(), c.alpha()]) {
                            *s += v as f32 * fx * fy;
                        }
                    }
                }
                let a = s[3].round().min(255.0) as u8;
                let v = |i: usize| (s[i].round() as u8).min(a);
                if let Some(c) = tiny_skia::PremultipliedColorU8::from_rgba(v(0), v(1), v(2), a) {
                    p.pixels_mut()[y * dw + x] = c;
                }
            }
        }
        Some(Image::from_pixmap(p))
    }

    /// Scales the image with bicubic interpolation (for enlarging images).
    pub fn scaled_bicubic(&self, width: u32, height: u32) -> Option<Image> {
        let mut p = Pixmap::new(width.max(1), height.max(1))?;
        let paint = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() };
        let t = tiny_skia::Transform::from_scale(p.width() as f32 / self.width() as f32, p.height() as f32 / self.height() as f32);
        p.draw_pixmap(0, 0, self.pixmap.as_ref().as_ref(), &paint, t, None);
        Some(Image::from_pixmap(p))
    }

    /// Applies a gray filter (for disabled icons).
    pub fn gray_filtered(&self, filter: &GrayFilter) -> Image {
        self.filter(|argb| filter.filter_argb(argb))
    }

    /// Encodes as PNG.
    pub fn encode_png(&self) -> Option<Vec<u8>> {
        self.pixmap.encode_png().ok()
    }
}
