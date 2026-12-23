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

impl PartialEq for Image {
    fn eq(&self, o: &Image) -> bool {
        Rc::ptr_eq(&self.pixmap, &o.pixmap) || self.pixmap == o.pixmap
    }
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
        for (dst, src) in p.pixels_mut().iter_mut().zip(rgba.as_chunks::<4>().0) {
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

    /// All pixels as non-premultiplied ARGB values, row by row.
    pub fn to_argb(&self) -> Vec<u32> {
        let argb = |p: &tiny_skia::PremultipliedColorU8| {
            let c = p.demultiply();
            u32::from_be_bytes([c.alpha(), c.red(), c.green(), c.blue()])
        };
        self.pixmap.pixels().iter().map(argb).collect()
    }
    /// Creates an image from non-premultiplied ARGB values.
    pub fn from_argb(width: u32, height: u32, argb: &[u32]) -> Option<Image> {
        let mut p = Pixmap::new(width, height).filter(|_| argb.len() == width as usize * height as usize)?;
        for (px, c) in p.pixels_mut().iter_mut().zip(argb) {
            let [a, r, g, b] = c.to_be_bytes();
            *px = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
        }
        Some(Image::from_pixmap(p))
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

/// Images that are shown one after another (e.g. an animated GIF).
#[derive(Clone)]
pub struct AnimatedImage {
    pub frames: Vec<Frame>,
    /// how often all frames are shown; `None` if the animation does not end
    pub loops: Option<u32>,
}

/// Image of an [`AnimatedImage`].
#[derive(Clone)]
pub struct Frame {
    pub image: Image,
    /// time in milliseconds until the next frame is shown
    pub delay: u64,
}

impl AnimatedImage {
    /// Decodes a GIF image. Images that are not animated have one frame.
    pub fn decode_gif(data: &[u8]) -> Option<AnimatedImage> {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(data).ok()?;
        let (width, height) = (decoder.width() as usize, decoder.height() as usize);
        let mut canvas = vec![0u8; width * height * 4];
        let mut frames = Vec::new();
        while let Ok(Some(f)) = decoder.read_next_frame() {
            // offsets of the frame pixels within the image
            let (left, top, w, h) = (f.left as usize, f.top as usize, f.width as usize, f.height as usize);
            let offset = |i: usize| {
                let (x, y) = (left + i % w, top + i / w);
                (x < width && y < height).then_some((y * width + x) * 4)
            };
            let previous = (f.dispose == gif::DisposalMethod::Previous).then(|| canvas.clone());
            for (i, src) in f.buffer.as_chunks::<4>().0.iter().enumerate().filter(|(_, src)| src[3] != 0) {
                if let Some(o) = offset(i) {
                    canvas[o..o + 4].copy_from_slice(src);
                }
            }
            frames.push(Frame { image: Image::from_rgba(width as u32, height as u32, &canvas)?, delay: (f.delay as u64 * 10).max(20) });
            if let Some(p) = previous {
                canvas = p;
            } else if f.dispose == gif::DisposalMethod::Background {
                for o in (0..w * h).filter_map(offset) {
                    canvas[o..o + 4].fill(0);
                }
            }
        }
        let loops = match decoder.repeat() {
            gif::Repeat::Infinite => None,
            // the first run is not counted
            gif::Repeat::Finite(n) => Some(n as u32 + 1),
        };
        (!frames.is_empty()).then_some(AnimatedImage { frames, loops })
    }

    /// Returns the index of the frame that is shown `elapsed` milliseconds after the start
    /// and the time until the next frame should be shown (`None` if the animation ended).
    pub fn frame_at(&self, elapsed: u64) -> (usize, Option<u64>) {
        let duration: u64 = self.frames.iter().map(|f| f.delay).sum();
        if duration == 0 || self.frames.len() < 2 || self.loops.is_some_and(|l| elapsed / duration >= l as u64) {
            return (self.frames.len().saturating_sub(1), None);
        }
        let mut t = elapsed % duration;
        for (i, f) in self.frames.iter().enumerate() {
            if t < f.delay {
                return (i, Some(f.delay - t));
            }
            t -= f.delay;
        }
        (0, Some(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animated_gif() {
        let a = AnimatedImage::decode_gif(include_bytes!("../../../flatlaf-testing/resources/animated-spinner16.gif")).unwrap();
        assert!(a.frames.len() > 1);
        assert!(a.frames.iter().all(|f| f.image.width() == 16 && f.image.height() == 16));
        assert_eq!(a.loops, None);
        let d = a.frames[0].delay;
        assert_eq!(a.frame_at(0), (0, Some(d)));
        assert_eq!(a.frame_at(d), (1, Some(a.frames[1].delay)));
        let duration: u64 = a.frames.iter().map(|f| f.delay).sum();
        assert_eq!(a.frame_at(duration + 1), (0, Some(d - 1)));
        // frames are different
        assert!(a.frames[0].image.pixmap().data() != a.frames[1].image.pixmap().data());

        let once = AnimatedImage { loops: Some(1), ..a.clone() };
        assert_eq!(once.frame_at(duration), (a.frames.len() - 1, None));
    }
}
