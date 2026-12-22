//! Icons (port of `com.formdev.flatlaf.icons`).

mod animated;
mod flat;
mod scaled;
pub use animated::*;
pub use flat::with_tree_icon_color;
pub use flat::*;
pub use scaled::*;

use std::any::Any;
use std::fmt;
use std::rc::Rc;

use crate::defaults::value::Value;
use crate::graphics::{Graphics2D, Image};
use crate::ui::component::Component;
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
#[derive(Clone)]
pub struct ImageIcon {
    pub image: Image,
    /// logical size (image may be larger for HiDPI)
    pub width: i32,
    pub height: i32,
}

impl fmt::Debug for ImageIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ImageIcon({}x{})", self.width, self.height)
    }
}

impl ImageIcon {
    pub fn new(image: Image) -> ImageIcon {
        let (w, h) = (image.width() as i32, image.height() as i32);
        ImageIcon { image, width: w, height: h }
    }
    pub fn with_size(image: Image, width: i32, height: i32) -> ImageIcon {
        ImageIcon { image, width, height }
    }
}

impl Icon for ImageIcon {
    fn icon_width(&self) -> i32 {
        self.width
    }
    fn icon_height(&self) -> i32 {
        self.height
    }
    fn paint_icon(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        g.draw_image_scaled(&self.image, x as f32, y as f32, self.width as f32, self.height as f32);
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}


/// Icon for boolean values in tables (`FlatTableUI.FlatBooleanRenderer`).
pub fn boolean_renderer_icon(selected: bool) -> Rc<dyn Icon> {
    let mut i = flat::FlatCheckBoxIcon::new();
    i.selected = Some(selected);
    Rc::new(i)
}
