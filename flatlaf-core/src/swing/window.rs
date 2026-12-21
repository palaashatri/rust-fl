//! Windows, root panes and internal frames (`JFrame`, `JDialog`, `JRootPane`, `JInternalFrame`).

use std::rc::Rc;

use crate::icons::Icon;
use crate::style_fields;
use crate::ui::component::{Component, Kind};
use crate::util::geom::Rectangle;

style_fields! {
    /// Properties of windows.
    pub struct WindowProps {
        "title" title: Option<String> = None,
        "icon" icon: Option<Rc<dyn Icon>> = None,
        "resizable" resizable: bool = true,
        "undecorated" undecorated: bool = false,
        "maximized" maximized: bool = false,
        "iconified" iconified: bool = false,
        "fullScreen" full_screen: bool = false,
        "alwaysOnTop" always_on_top: bool = false,
        "modal" modal: bool = false,
    }
}

style_fields! {
    /// Properties of internal frames.
    pub struct InternalFrameProps {
        "title" title: Option<String> = None,
        "frameIcon" frame_icon: Option<Rc<dyn Icon>> = None,
        "closable" closable: bool = false,
        "maximizable" maximizable: bool = false,
        "iconable" iconable: bool = false,
        "resizable" resizable: bool = false,
        "selected" selected: bool = false,
        "icon" icon: bool = false,
        "maximum" maximum: bool = false,
        "closed" closed: bool = false,
        "normalX" normal_x: i32 = 0,
        "normalY" normal_y: i32 = 0,
        "normalWidth" normal_width: i32 = 0,
        "normalHeight" normal_height: i32 = 0,
    }
}

impl InternalFrameProps {
    /// Bounds in normal (not maximized) state.
    pub fn normal_bounds(&self) -> Rectangle {
        Rectangle::new(self.normal_x.get(), self.normal_y.get(), self.normal_width.get(), self.normal_height.get())
    }
    pub fn set_normal_bounds(&self, r: Rectangle) {
        self.normal_x.set(r.x);
        self.normal_y.set(r.y);
        self.normal_width.set(r.width);
        self.normal_height.set(r.height);
    }
}

/// Whether the window that contains the component is a maximized frame.
pub fn is_maximized(c: Component) -> bool {
    c.window().filter(|w| w.kind() == Kind::Frame).map(|w| w.prop_bool("maximized")).unwrap_or(false)
}
/// Whether the window that contains the component is in full screen mode.
pub fn is_full_screen(c: Component) -> bool {
    c.window().map(|w| w.prop_bool("fullScreen")).unwrap_or(false)
}
