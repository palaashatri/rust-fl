//! Icons (port of `com.formdev.flatlaf.icons`).

mod animated;
mod flat;
mod scaled;
pub use animated::*;
pub use flat::with_tree_icon_color;
pub use flat::*;
pub use scaled::*;

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;
use std::time::Instant;

use crate::defaults::value::Value;
use crate::graphics::{AnimatedImage, Graphics2D, Image};
use crate::ui::component::Component;
use crate::ui::timer;
use crate::ui::styling::{self, StyleResult};

/// An icon (port of `javax.swing.Icon`).
pub trait Icon: Any + fmt::Debug {
    /// Path of the type, for tools that show information about components.
    fn type_name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
    fn icon_width(&self) -> i32;
    fn icon_height(&self) -> i32;
    /// Paints the icon at `(x, y)`. `c` is the component that paints the icon (may be `None`).
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32);
    /// Whether this icon was installed by the look and feel (`UIResource`).
    fn is_ui_resource(&self) -> bool {
        true
    }
    /// Icon to use if the component is disabled (`FlatLaf.DisabledIconProvider`);
    /// `None` if the icon does not provide one (images are grayed).
    fn disabled_icon(&self) -> Option<Rc<dyn Icon>> {
        None
    }
    /// Creates a copy (used by styling to modify an icon per component).
    fn clone_icon(&self) -> Option<Rc<dyn Icon>> {
        None
    }
    /// Whether this object supports styling (`StyleableObject`).
    fn is_styleable(&self) -> bool {
        false
    }
    /// Applies a style property; returns the old value.
    fn apply_style_property(&self, key: &str, _value: &Value) -> StyleResult {
        styling::unknown(key)
    }
    fn styleable_infos(&self) -> Vec<(String, &'static str)> {
        Vec::new()
    }
    fn styleable_value(&self, _key: &str) -> Option<Value> {
        None
    }
    fn as_any(&self) -> &dyn Any;
}

/// Icon that paints an image (`javax.swing.ImageIcon`).
///
/// Animated GIFs are supported. Components are repainted if the next frame should be shown.
#[derive(Clone)]
pub struct ImageIcon {
    /// image, or first frame of an animated image
    pub image: Image,
    /// logical size (image may be larger for HiDPI)
    pub width: i32,
    pub height: i32,
    animation: Option<Rc<Animation>>,
}

impl fmt::Debug for ImageIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ImageIcon({}x{})", self.width, self.height)
    }
}

impl ImageIcon {
    pub fn new(image: Image) -> ImageIcon {
        let (w, h) = (image.width() as i32, image.height() as i32);
        ImageIcon::with_size(image, w, h)
    }
    pub fn with_size(image: Image, width: i32, height: i32) -> ImageIcon {
        ImageIcon { image, width, height, animation: None }
    }
    /// Creates an icon from a PNG or GIF file.
    pub fn from_data(data: &[u8]) -> Option<ImageIcon> {
        if let Some(i) = Image::decode_png(data) {
            return Some(ImageIcon::new(i));
        }
        let a = AnimatedImage::decode_gif(data)?;
        let mut i = ImageIcon::new(a.frames[0].image.clone());
        if a.frames.len() > 1 {
            i.animation = Some(Rc::new(Animation::new(a)));
        }
        Some(i)
    }
    pub fn is_animated(&self) -> bool {
        self.animation.is_some()
    }
}

impl Icon for ImageIcon {
    fn icon_width(&self) -> i32 {
        self.width
    }
    fn icon_height(&self) -> i32 {
        self.height
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let image = self.animation.as_ref().map_or(&self.image, |a| a.current_frame(c));
        g.draw_image_scaled(image, x as f32, y as f32, self.width as f32, self.height as f32);
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// State of an animated image that is painted in an icon.
struct Animation {
    image: AnimatedImage,
    start: Cell<Option<Instant>>,
    /// components to repaint for the next frame
    components: RefCell<Vec<Component>>,
}

impl Animation {
    fn new(image: AnimatedImage) -> Animation {
        Animation { image, start: Cell::new(None), components: RefCell::default() }
    }
    /// Returns the frame to paint and repaints the component when the next frame should be shown.
    fn current_frame(self: &Rc<Self>, c: Option<Component>) -> &Image {
        let now = Instant::now();
        let start = self.start.get().unwrap_or(now);
        self.start.set(Some(start));
        let (index, remaining) = self.image.frame_at(now.duration_since(start).as_millis() as u64);
        if let (Some(c), Some(remaining)) = (c, remaining) {
            let mut components = self.components.borrow_mut();
            if components.is_empty() {
                let a = self.clone();
                timer::start(remaining, None, move || {
                    for c in a.components.take() {
                        if c.is_alive() {
                            c.repaint();
                        }
                    }
                });
            }
            if !components.contains(&c) {
                components.push(c);
            }
        }
        &self.image.frames[index].image
    }
}

/// Icon for boolean values in tables (`FlatTableUI.FlatBooleanRenderer`).
pub fn boolean_renderer_icon(selected: bool) -> Rc<dyn Icon> {
    let mut i = flat::FlatCheckBoxIcon::new();
    i.selected = Some(selected);
    Rc::new(i)
}
