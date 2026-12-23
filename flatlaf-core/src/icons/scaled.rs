//! Scaled images (port of `ScaledImageIcon` and `MultiResolutionImageSupport`).

use std::any::Any;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use super::{Animation, Icon, ImageIcon};
use crate::graphics::{Graphics2D, Image};
use crate::ui::component::Component;
use crate::util::color::Color;
use crate::util::ui_scale::{self, scale};

/// Icon that scales an image to the user scale factor.
///
/// Several variants of the image with different sizes may be given;
/// the one that fits best to the size on the screen is used.
/// Animated images are supported; their frames are not cached, but painted scaled directly.
#[derive(Clone)]
pub struct ScaledImageIcon {
    variants: Vec<Image>,
    width: i32,
    height: i32,
    /// scaled image
    cache: RefCell<Option<Image>>,
    animation: Option<Rc<Animation>>,
}

impl fmt::Debug for ScaledImageIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ScaledImageIcon({}x{})", self.width, self.height)
    }
}

impl ScaledImageIcon {
    pub fn new(icon: &ImageIcon) -> ScaledImageIcon {
        ScaledImageIcon::with_size(icon, icon.width, icon.height)
    }
    pub fn with_size(icon: &ImageIcon, width: i32, height: i32) -> ScaledImageIcon {
        ScaledImageIcon { animation: icon.animation.clone(), ..ScaledImageIcon::multi_resolution(vec![icon.image.clone()], width, height) }
    }
    /// Creates an icon from images that show the same in different resolutions.
    pub fn multi_resolution(variants: Vec<Image>, width: i32, height: i32) -> ScaledImageIcon {
        ScaledImageIcon { variants, width, height, cache: RefCell::new(None), animation: None }
    }
}

/// Returns the smallest image that is not smaller than the destination size,
/// or the largest image (`MultiResolutionImageSupport.getResolutionVariant()`).
pub fn resolution_variant(variants: &[Image], width: u32, height: u32) -> Option<&Image> {
    let area = |i: &&Image| i.width() as u64 * i.height() as u64;
    variants.iter().filter(|i| i.width() >= width && i.height() >= height).min_by_key(area).or_else(|| variants.iter().max_by_key(area))
}

impl Icon for ScaledImageIcon {
    fn icon_width(&self) -> i32 {
        scale(self.width)
    }
    fn icon_height(&self) -> i32 {
        scale(self.height)
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let (w, h) = (self.icon_width(), self.icon_height());
        // size in device pixels
        let factor = g.scale_factor() * ui_scale::user_scale_factor();
        let (dw, dh) = ((self.width as f32 * factor).round() as u32, (self.height as f32 * factor).round() as u32);
        let speed = |iw: u32, ih: u32| dw > iw && dw % iw == 0 && iw <= 16 && ih <= 16;
        if let Some(a) = &self.animation {
            let image = a.current_frame(c);
            if speed(image.width(), image.height()) {
                if let Some(i) = image.scaled_smooth(dw, dh) {
                    return g.draw_image_scaled(&i, x as f32, y as f32, w as f32, h as f32);
                }
            }
            return g.draw_image_scaled(image, x as f32, y as f32, w as f32, h as f32);
        }
        let Some(image) = resolution_variant(&self.variants, dw, dh).filter(|i| i.width() > 0 && i.height() > 0) else {
            // paint red rectangle if there is no image
            g.set_color(Color::rgb(255, 0, 0));
            return g.fill_rect(x, y, w, h);
        };
        let (iw, ih) = (image.width(), image.height());
        let cached = self.cache.borrow().clone().filter(|i| i.width() == dw && i.height() == dh);
        let scaled = if (iw, ih) == (dw, dh) {
            Some(image.clone())
        } else if cached.is_some() {
            cached
        } else {
            // avoid blurred icons if scaling small images by an integer factor
            let s = if speed(iw, ih) || (dw <= iw && dh <= ih) { image.scaled_smooth(dw, dh) } else { image.scaled_bicubic(dw, dh) };
            *self.cache.borrow_mut() = s.clone();
            s
        };
        if let Some(i) = scaled {
            g.draw_image_scaled(&i, x as f32, y as f32, w as f32, h as f32);
        }
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
