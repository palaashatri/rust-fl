//! Filters for images (`org.jdesktop.swingx.image`).
//!
//! The filters work on non-premultiplied ARGB values. Pixels outside of the image have the
//! color of the nearest pixel.

use flatlaf::graphics::Image;
use flatlaf::Color;

/// Changes an image without changing its size (`BufferedImageOp`).
pub trait ImageFilter {
    /// Filters non-premultiplied ARGB values that are stored row by row.
    fn filter_argb(&self, width: usize, height: usize, argb: &[u32]) -> Vec<u32>;
    fn filter(&self, image: &Image) -> Image {
        let (w, h) = (image.width(), image.height());
        Image::from_argb(w, h, &self.filter_argb(w as usize, h as usize, &image.to_argb())).unwrap_or_else(|| image.clone())
    }
}

/// Mixes all pixels with a color (`ColorTintFilter`). The alpha values are not changed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorTintFilter {
    pub color: Color,
    /// between 0 (image not changed) and 1 (only the color)
    pub mix: f32,
}

impl ImageFilter for ColorTintFilter {
    fn filter_argb(&self, _: usize, _: usize, argb: &[u32]) -> Vec<u32> {
        let m = self.mix.clamp(0.0, 1.0);
        let f = |v: u8, c: u8| (v as f32 * (1.0 - m)) as u8 + (c as f32 * m) as u8;
        argb.iter()
            .map(|p| {
                let [a, r, g, b] = p.to_be_bytes();
                u32::from_be_bytes([a, f(r, self.color.r), f(g, self.color.g), f(b, self.color.b)])
            })
            .collect()
    }
}

/// Applies a one-dimensional filter to all rows and then to all columns.
fn separable(w: usize, h: usize, argb: &[u32], f: impl Fn(&[u32], &mut [u32])) -> Vec<u32> {
    if w == 0 || h == 0 {
        return argb.to_vec();
    }
    // the result is transposed, so that two passes give the original orientation
    let pass = |src: &[u32], w: usize, h: usize| {
        let mut out = vec![0; src.len()];
        let mut line = vec![0; w];
        for (y, row) in src.chunks(w).enumerate() {
            f(row, &mut line);
            for (x, p) in line.iter().enumerate() {
                out[x * h + y] = *p;
            }
        }
        out
    };
    pass(&pass(argb, w, h), h, w)
}

/// Averages the pixels in a square (`FastBlurFilter`). The time does not depend on the radius.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FastBlurFilter {
    pub radius: usize,
}

impl Default for FastBlurFilter {
    fn default() -> FastBlurFilter {
        FastBlurFilter { radius: 3 }
    }
}

fn box_blur(row: &[u32], out: &mut [u32], radius: usize) {
    let (n, last) = (2 * radius as i64 + 1, row.len() as i64 - 1);
    let at = |i: i64| row[i.clamp(0, last) as usize].to_be_bytes().map(|v| v as i64);
    let mut sum = [0i64; 4];
    for i in -(radius as i64)..=radius as i64 {
        at(i).iter().zip(&mut sum).for_each(|(v, s)| *s += v);
    }
    for (x, o) in out.iter_mut().enumerate() {
        *o = u32::from_be_bytes(sum.map(|s| (s / n) as u8));
        let (add, sub) = (at(x as i64 + radius as i64 + 1), at(x as i64 - radius as i64));
        for k in 0..4 {
            sum[k] += add[k] - sub[k];
        }
    }
}

impl ImageFilter for FastBlurFilter {
    fn filter_argb(&self, w: usize, h: usize, argb: &[u32]) -> Vec<u32> {
        separable(w, h, argb, |r, o| box_blur(r, o, self.radius))
    }
}

/// Repeated [`FastBlurFilter`], which is similar to a gaussian blur (`StackBlurFilter`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackBlurFilter {
    pub radius: usize,
    pub iterations: usize,
}

impl Default for StackBlurFilter {
    fn default() -> StackBlurFilter {
        StackBlurFilter::new(3)
    }
}

impl StackBlurFilter {
    pub fn new(radius: usize) -> StackBlurFilter {
        StackBlurFilter { radius, iterations: 3 }
    }
    /// Distance up to which pixels have an effect.
    pub fn effective_radius(&self) -> usize {
        self.radius * self.iterations
    }
}

impl ImageFilter for StackBlurFilter {
    fn filter_argb(&self, w: usize, h: usize, argb: &[u32]) -> Vec<u32> {
        let blur = FastBlurFilter { radius: self.radius };
        (0..self.iterations).fold(argb.to_vec(), |p, _| blur.filter_argb(w, h, &p))
    }
}

/// Gaussian blur (`GaussianBlurFilter`). The standard deviation is a third of the radius.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GaussianBlurFilter {
    pub radius: usize,
}

impl Default for GaussianBlurFilter {
    fn default() -> GaussianBlurFilter {
        GaussianBlurFilter { radius: 3 }
    }
}

impl GaussianBlurFilter {
    fn kernel(&self) -> Vec<f32> {
        let r = self.radius as f32;
        let s = 2.0 * (r / 3.0).powi(2);
        let k: Vec<f32> = (0..=2 * self.radius).map(|i| if r == 0.0 { 1.0 } else { (-(i as f32 - r).powi(2) / s).exp() }).collect();
        let sum: f32 = k.iter().sum();
        k.iter().map(|v| v / sum).collect()
    }
}

impl ImageFilter for GaussianBlurFilter {
    fn filter_argb(&self, w: usize, h: usize, argb: &[u32]) -> Vec<u32> {
        let kernel = self.kernel();
        separable(w, h, argb, |row, out| {
            for (x, o) in out.iter_mut().enumerate() {
                let mut sum = [0.0f32; 4];
                for (i, k) in kernel.iter().enumerate() {
                    let p = row[(x + i).saturating_sub(self.radius).min(row.len() - 1)].to_be_bytes();
                    sum.iter_mut().zip(p).for_each(|(s, v)| *s += k * v as f32);
                }
                *o = u32::from_be_bytes(sum.map(|s| (s + 0.5) as u8));
            }
        })
    }
}

/// Shadow of an image (`ShadowRenderer`). The result is larger than the image by `size` at each side.
pub fn shadow(image: &Image, size: usize, opacity: f32, color: Color) -> Option<Image> {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let (width, height) = (w + 2 * size, h + 2 * size);
    let mut alpha = vec![0u32; width * height];
    for (y, row) in image.to_argb().chunks(w.max(1)).enumerate() {
        for (x, p) in row.iter().enumerate() {
            alpha[(y + size) * width + x + size] = p >> 24;
        }
    }
    let opacity = opacity.clamp(0.0, 1.0);
    let blurred = separable(width, height, &alpha, |row, out| {
        for (x, o) in out.iter_mut().enumerate() {
            let window = &row[x.saturating_sub(size)..(x + size).min(row.len())];
            *o = window.iter().sum::<u32>() / (2 * size).max(1) as u32;
        }
    });
    let argb: Vec<u32> = blurred.iter().map(|a| u32::from_be_bytes([(*a as f32 * opacity) as u8, color.r, color.g, color.b])).collect();
    Image::from_argb(width as u32, height as u32, &argb)
}

/// Creates reflections of images (`ReflectionRenderer`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReflectionRenderer {
    /// at the top of the reflection
    pub opacity: f32,
    /// height of the reflection, relative to the height of the image
    pub length: f32,
    /// Reflections are not blurred if this is 0.
    pub blur_radius: usize,
}

impl Default for ReflectionRenderer {
    fn default() -> ReflectionRenderer {
        ReflectionRenderer { opacity: 0.35, length: 0.4, blur_radius: 0 }
    }
}

impl ReflectionRenderer {
    fn margin(&self) -> usize {
        StackBlurFilter::new(self.blur_radius).effective_radius()
    }
    /// The reflection only. If it is blurred, then it has a margin of three times the radius.
    pub fn create_reflection(&self, image: &Image) -> Option<Image> {
        let (w, h) = (image.width() as usize, image.height() as usize);
        let (height, m) = ((h as f32 * self.length) as usize, self.margin());
        let (src, width) = (image.to_argb(), w + 2 * m);
        let mut argb = vec![0; width * (height + 2 * m)];
        for y in 0..height.min(h) {
            let opacity = (self.opacity * 255.0).floor() / 255.0 * (1.0 - y as f32 / height as f32);
            for x in 0..w {
                let p = src[(h - 1 - y) * w + x];
                argb[(y + m) * width + x + m] = (((p >> 24) as f32 * opacity) as u32) << 24 | (p & 0xffffff);
            }
        }
        if self.blur_radius > 0 {
            argb = StackBlurFilter::new(self.blur_radius).filter_argb(width, height + 2 * m, &argb);
        }
        Image::from_argb(width as u32, (height + 2 * m) as u32, &argb)
    }
    /// The image with its reflection below.
    pub fn append_reflection(&self, image: &Image) -> Option<Image> {
        let (reflection, m) = (self.create_reflection(image)?, self.margin() as f32);
        Image::paint(reflection.width(), image.height() + reflection.height(), |g| {
            g.draw_image(image, m, 0.0);
            g.draw_image(&reflection, 0.0, image.height() as f32 - m);
        })
    }
}
