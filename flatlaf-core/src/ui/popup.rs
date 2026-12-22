//! Popups (port of `FlatPopupFactory`).
//!
//! Popup contents are placed into a container that has no parent. By default
//! popups are painted on top of the contents of the owner window ("overlay").
//! A [`PopupHost`] (installed by the windowing layer) may show popups in
//! native windows instead.
//!
//! All coordinates are relative to the owner window.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::laf::client_properties as cp;
use crate::ui::border::{Border, FlatLineBorder};
use crate::ui::component::{Component, Kind};
use crate::ui::flat_border::{FlatDropShadowBorder, FlatPopupMenuBorder};
use crate::ui::flat_ui_utils as fuu;
use crate::util::color::Color;
use crate::util::geom::{Insets, Point, Rectangle};
use crate::util::ui_scale::scale_f;

/// Client property set on popup contents if the popup window uses a native border.
pub const KEY_POPUP_USES_NATIVE_BORDER: &str = "FlatLaf.internal.FlatPopupFactory.popupUsesNativeBorder";

/// Client property that marks the popup menu of a combo box.
pub const KEY_COMBO_POPUP: &str = "__flatlaf.comboPopup";

/// Hook for showing popups in native windows.
pub trait PopupHost {
    /// Area available for popups (relative to the window); `None` for the window area.
    fn screen_bounds(&self, _window: Component) -> Option<Rectangle> {
        None
    }
    fn popup_shown(&self, _popup: &Popup) {}
    fn popup_hidden(&self, _popup: &Popup) {}
}

thread_local! {
    static HOST: RefCell<Option<Rc<dyn PopupHost>>> = const { RefCell::new(None) };
    static POPUPS: RefCell<Vec<Popup>> = const { RefCell::new(Vec::new()) };
}

pub fn set_popup_host(h: Option<Rc<dyn PopupHost>>) {
    HOST.with(|x| *x.borrow_mut() = h);
}
fn host() -> Option<Rc<dyn PopupHost>> {
    HOST.with(|h| h.borrow().clone())
}

/// A visible popup.
#[derive(Clone)]
pub struct Popup(Rc<PopupData>);

struct PopupData {
    container: Component,
    contents: Component,
    owner: Option<Component>,
    window: Option<Component>,
    corner_radius: i32,
    border_width: f32,
    border_color: Option<Color>,
    shadow: Option<FlatDropShadowBorder>,
    hidden: Cell<bool>,
    native: Cell<bool>,
    native_border: Cell<bool>,
}

impl PartialEq for Popup {
    fn eq(&self, o: &Popup) -> bool {
        Rc::ptr_eq(&self.0, &o.0)
    }
}

/// Top-level component (usually a window) that contains the component;
/// continues at the owner for components in popups.
pub fn top_level(c: Component) -> Component {
    let mut r = c.root();
    while let Some(o) = r.with(|d| d.popup_owner) {
        if !o.is_alive() {
            break;
        }
        r = o.root();
    }
    r
}

fn option(owner: Option<Component>, contents: Component, client_key: &str, ui_key: &str) -> Value {
    for c in [owner, Some(contents)].into_iter().flatten() {
        let v = c.client_property(client_key);
        if !v.is_null() {
            return v;
        }
    }
    ui_manager::get(ui_key)
}

fn ui_key(contents: Component, name: &str) -> String {
    let p = if !contents.client_property(KEY_COMBO_POPUP).is_null() {
        "ComboBox"
    } else {
        match contents.kind() {
            Kind::PopupMenu => "PopupMenu",
            Kind::ToolTip => "ToolTip",
            _ => "Popup",
        }
    };
    format!("{p}.{name}")
}

fn border_color(contents: Component) -> Option<Color> {
    let b = contents.border()?;
    let a = b.as_any();
    a.downcast_ref::<FlatPopupMenuBorder>().and_then(|b| b.line_color()).or_else(|| a.downcast_ref::<FlatLineBorder>().and_then(|b| b.line_color()))
}

/// Shows a popup at the given location (`PopupFactory.getPopup()` and `Popup.show()`).
pub fn show(owner: Option<Component>, contents: Component, x: i32, y: i32) -> Popup {
    let corner_radius = option(owner, contents, cp::POPUP_BORDER_CORNER_RADIUS, &ui_key(contents, "borderCornerRadius")).as_int().unwrap_or(0);
    let border_width = option(owner, contents, cp::POPUP_ROUNDED_BORDER_WIDTH, &ui_key(contents, "roundedBorderWidth")).as_float().unwrap_or(1.0);
    let shadow = if option(owner, contents, cp::POPUP_DROP_SHADOW_PAINTED, "Popup.dropShadowPainted").as_bool().unwrap_or(false) {
        Some(FlatDropShadowBorder::new(
            ui_manager::get_ui_color("Popup.dropShadowColor"),
            ui_manager::get_insets("Popup.dropShadowInsets").unwrap_or_default(),
            fuu::ui_float("Popup.dropShadowOpacity", 0.5),
        ))
    } else {
        None
    };
    let container = Component::new_raw(Kind::Panel);
    let ltr = contents.is_left_to_right();
    container.with_mut(|d| {
        d.is_popup = true;
        d.popup_owner = owner;
        d.ltr = ltr;
    });
    container.add(contents);
    let border_color = border_color(contents);
    if corner_radius > 0 {
        contents.put_client_property(KEY_POPUP_USES_NATIVE_BORDER, Value::Bool(true));
    }
    let p = Popup(Rc::new(PopupData {
        container,
        contents,
        owner,
        window: owner.map(top_level),
        corner_radius,
        border_width: if border_width > 0.0 { border_width } else { 1.0 },
        border_color,
        shadow,
        hidden: Cell::new(false),
        native: Cell::new(false),
        native_border: Cell::new(false),
    }));
    let s = contents.preferred_size();
    container.set_bounds_xywh(x, y, s.width, s.height);
    p.layout();
    POPUPS.with(|v| v.borrow_mut().push(p.clone()));
    if let Some(h) = host() {
        h.popup_shown(&p);
    }
    p.repaint();
    p
}

impl Popup {
    pub fn contents(&self) -> Component {
        self.0.contents
    }
    pub fn container(&self) -> Component {
        self.0.container
    }
    pub fn owner(&self) -> Option<Component> {
        self.0.owner
    }
    /// Window (or other root component) that owns this popup.
    pub fn window(&self) -> Option<Component> {
        self.0.window
    }
    /// Bounds relative to the window (without shadow).
    pub fn bounds(&self) -> Rectangle {
        self.0.container.bounds()
    }
    /// Radius of rounded corners; zero for square corners.
    pub fn border_corner_radius(&self) -> i32 {
        self.0.corner_radius
    }
    /// Width of the border of popups with rounded corners.
    pub fn rounded_border_width(&self) -> f32 {
        self.0.border_width
    }
    /// Color of the border of popups with rounded corners.
    pub fn border_color(&self) -> Option<Color> {
        self.0.border_color
    }
    /// Bounds including shadow.
    pub fn outer_bounds(&self) -> Rectangle {
        fuu::add_insets_rect(self.bounds(), self.shadow_insets())
    }
    pub fn shadow_insets(&self) -> Insets {
        self.0.shadow.as_ref().map(|s| s.border_insets(self.0.container)).unwrap_or_default()
    }
    pub fn is_visible(&self) -> bool {
        !self.0.hidden.get()
    }
    /// Whether the popup is shown in its own native window (without shadow and rounded corners).
    pub fn is_native(&self) -> bool {
        self.0.native.get()
    }
    /// Invoked by the windowing layer if it shows the popup in a native window.
    pub fn set_native(&self, v: bool) {
        if self.0.native.replace(v) != v {
            self.repaint();
            self.0.container.repaint();
        }
    }
    /// Invoked by the windowing layer if the window system paints border and rounded corners.
    pub fn set_native_border(&self, v: bool) {
        if self.0.native_border.replace(v) != v {
            self.0.container.repaint();
        }
    }
    pub fn set_location(&self, x: i32, y: i32) {
        self.repaint();
        self.0.container.set_location(x, y);
        self.repaint();
    }
    pub fn set_size(&self, width: i32, height: i32) {
        self.repaint();
        self.0.container.set_size(width, height);
        self.layout();
        self.repaint();
    }
    /// Resizes the popup to the preferred size of its contents.
    pub fn pack(&self) {
        let s = self.0.contents.preferred_size();
        self.set_size(s.width, s.height);
    }
    fn layout(&self) {
        let s = self.0.container.size();
        self.0.contents.set_bounds_xywh(0, 0, s.width, s.height);
        self.0.container.validate();
    }
    /// Requests a repaint of the area covered by the popup (including shadow).
    pub fn repaint(&self) {
        if let Some(w) = self.0.window.filter(|w| w.is_alive()) {
            w.repaint_rect(self.outer_bounds());
        }
    }
    pub fn hide(&self) {
        if self.0.hidden.replace(true) {
            return;
        }
        POPUPS.with(|v| v.borrow_mut().retain(|p| p != self));
        self.repaint();
        if let Some(h) = host() {
            h.popup_hidden(self);
        }
        if self.0.contents.is_alive() {
            self.0.contents.put_client_property(KEY_POPUP_USES_NATIVE_BORDER, Value::Null);
            self.0.container.remove(self.0.contents);
        }
        self.0.container.dispose();
    }

    /// Paints the popup; the origin of the graphics context is the origin of the window.
    pub fn paint(&self, g: &mut Graphics2D) {
        let d = &self.0;
        if !d.container.is_valid() {
            self.layout();
        } else {
            d.container.validate();
        }
        let b = self.bounds();
        g.save();
        g.translate_i(b.x, b.y);
        if let Some(s) = d.shadow.as_ref().filter(|_| !self.is_native()) {
            let i = self.shadow_insets();
            s.paint_border(d.container, g, -i.left, -i.top, b.width + i.left + i.right, b.height + i.top + i.bottom);
        }
        let (w, h) = (b.width as f32, b.height as f32);
        let arc = if self.is_native() { 0.0 } else { scale_f(d.corner_radius.max(0) as f32) * 2.0 };
        g.save();
        if arc > 0.0 {
            let old = fuu::set_rendering_hints(g);
            g.clip(&fuu::create_component_rectangle(0.0, 0.0, w, h, arc));
            fuu::reset_rendering_hints(g, old);
        } else {
            g.clip_rect(0.0, 0.0, w, h);
        }
        if let Some(bg) = d.contents.background() {
            g.set_color(bg);
            g.fill_rect(0, 0, b.width, b.height);
        }
        d.container.paint(g);
        g.restore();
        if let (true, Some(bc)) = (d.corner_radius > 0 && !d.native_border.get(), d.border_color) {
            let old = fuu::set_rendering_hints(g);
            g.set_color(bc);
            fuu::paint_outline(g, 0.0, 0.0, w, h, scale_f(d.border_width), arc);
            fuu::reset_rendering_hints(g, old);
        }
        g.restore();
    }
}

/// Visible popups of a window (bottom to top).
pub fn popups(window: Component) -> Vec<Popup> {
    POPUPS.with(|v| v.borrow().iter().filter(|p| p.0.window == Some(window)).cloned().collect())
}

/// Hides all popups of a window.
pub fn hide_popups_of(window: Component) {
    for p in popups(window) {
        p.hide();
    }
}

/// All visible popups.
pub fn all_popups() -> Vec<Popup> {
    POPUPS.with(|v| v.borrow().clone())
}

/// Popup that contains the component.
pub fn popup_of(c: Component) -> Option<Popup> {
    let r = c.root();
    POPUPS.with(|v| v.borrow().iter().find(|p| p.0.container == r).cloned())
}

/// Top-most popup at the given location.
pub fn popup_at(window: Component, x: i32, y: i32) -> Option<Popup> {
    popups(window).into_iter().rev().find(|p| p.bounds().contains(x, y))
}

/// Deepest component at the given location of a window (including popups).
pub fn component_at(window: Component, x: i32, y: i32) -> Option<Component> {
    if let Some(p) = popup_at(window, x, y) {
        let b = p.bounds();
        return p.0.contents.component_at(x - b.x, y - b.y);
    }
    window.component_at(x, y)
}

/// Paints all popups of a window that are not shown in native windows.
pub fn paint_popups(window: Component, g: &mut Graphics2D) {
    for p in popups(window).iter().filter(|p| !p.is_native()) {
        p.paint(g);
    }
}

/// Area in which popups of the component may be shown (relative to the window).
pub fn screen_bounds(c: Component) -> Rectangle {
    let w = top_level(c);
    host().and_then(|h| h.screen_bounds(w)).unwrap_or_else(|| w.local_bounds())
}

/// Location of a point of a component relative to the window.
pub fn to_window(c: Component, p: Point) -> Point {
    let l = c.location_in_root();
    Point::new(p.x + l.x, p.y + l.y)
}
