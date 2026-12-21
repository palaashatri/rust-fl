//! Gray filter for disabled icons (port of `com.formdev.flatlaf.util.GrayFilter`).

use super::color::Color;

/// An image filter that turns an image into a grayscale image.
/// Brightness and contrast range from -100 to 100, alpha from 0 to 100.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrayFilter {
    brightness: f32,
    contrast: f32,
    alpha: i32,
    orig_brightness: i32,
    orig_contrast: i32,
}

impl Default for GrayFilter {
    fn default() -> Self {
        GrayFilter::new(0, 0, 100)
    }
}

impl GrayFilter {
    /// Creates the default disabled icon filter for light or dark themes.
    pub fn create_disabled_icon_filter(dark: bool) -> GrayFilter {
        if dark {
            GrayFilter::new(-20, -70, 100)
        } else {
            GrayFilter::new(25, -25, 100)
        }
    }

    pub fn new(brightness: i32, contrast: i32, alpha: i32) -> GrayFilter {
        let ob = brightness.clamp(-100, 100);
        let oc = contrast.clamp(-100, 100);
        GrayFilter {
            orig_brightness: ob,
            orig_contrast: oc,
            alpha: alpha.clamp(0, 100),
            brightness: ((ob as f64).powi(3) / (100.0 * 100.0)) as f32,
            contrast: oc as f32 / 100.0,
        }
    }

    pub fn brightness(&self) -> i32 {
        self.orig_brightness
    }
    pub fn contrast(&self) -> i32 {
        self.orig_contrast
    }
    pub fn alpha(&self) -> i32 {
        self.alpha
    }

    /// Filters a single ARGB pixel.
    pub fn filter_argb(&self, rgb: u32) -> u32 {
        let mut gray =
            (0.30 * ((rgb >> 16) & 0xff) as f64 + 0.59 * ((rgb >> 8) & 0xff) as f64 + 0.11 * (rgb & 0xff) as f64) as i32;
        let b = self.brightness;
        if b >= 0.0 {
            gray = ((gray as f32 + b * 255.0) / (1.0 + b)) as i32;
        } else {
            gray = (gray as f32 / (1.0 - b)) as i32;
        }
        let c = self.contrast;
        if c >= 0.0 {
            if gray >= 127 {
                gray = (gray as f32 + (255 - gray) as f32 * c) as i32;
            } else {
                gray = (gray as f32 - gray as f32 * c) as i32;
            }
        } else {
            gray = (127.0 + (gray - 127) as f32 * (c + 1.0)) as i32;
        }
        let gray = gray.clamp(0, 255) as u32;
        let a = if self.alpha != 100 { ((((rgb >> 24) & 0xff) as i32 * self.alpha / 100) as u32) << 24 } else { rgb & 0xff00_0000 };
        a | (gray << 16) | (gray << 8) | gray
    }

    pub fn filter_color(&self, c: Color) -> Color {
        Color::from_argb(self.filter_argb(c.argb()))
    }
}
