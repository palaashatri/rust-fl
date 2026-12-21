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

//---- root panes ----

const MENU_BAR: &str = "__flatlaf.menuBar";

/// Root pane that contains the component (`SwingUtilities.getRootPane()`).
pub fn root_pane(c: Component) -> Option<Component> {
    if c.kind() == Kind::RootPane {
        return Some(c);
    }
    c.ancestor_of_kind(Kind::RootPane)
}
/// Whether the root pane belongs to a window (and not to an internal frame).
pub fn is_window_root_pane(rp: Component) -> bool {
    rp.parent().is_some_and(|p| p.kind().is_window())
}
/// Menu bar of a root pane.
pub fn menu_bar(rp: Component) -> Option<Component> {
    rp.client_property(MENU_BAR).as_object::<Component>().copied().filter(|m| m.is_alive())
}
/// `JRootPane.getWindowDecorationStyle() != NONE`
pub fn has_window_decorations(rp: Component) -> bool {
    rp.client_property_bool("__flatlaf.windowDecorations", false)
}
/// Whether the menu bar is shown in the title pane.
pub fn is_menu_bar_embedded(_rp: Component) -> bool {
    false
}
/// Minimum width of the title if the menu bar is embedded in the title pane; `None` if not embedded.
pub(crate) fn embedded_menu_bar_min_title_width(_menu_bar: Component) -> Option<i32> {
    None
}
/// Whether the component is a horizontal glue (`Box.createHorizontalGlue()`).
pub(crate) fn is_horizontal_glue(c: Component) -> bool {
    c.kind() == Kind::Panel && c.child_count() == 0 && c.minimum_size().width == 0 && c.maximum_size().width >= i16::MAX as i32
}
