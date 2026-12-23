//! Components that the user can resize at their border (`Resizable`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::window;
use flatlaf::ui::component::Cursor;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::LayoutManager;
use flatlaf::util::ui_scale::{scale, scale_insets};
use flatlaf::{ui_manager, Component, Dimension, Insets, Point, Rectangle, Value};

/// Corners and sides where a component can be resized. Values can be combined.
pub mod corner {
    pub const NONE: i32 = 0;
    pub const UPPER_LEFT: i32 = 1;
    pub const UPPER: i32 = 2;
    pub const UPPER_RIGHT: i32 = 4;
    pub const RIGHT: i32 = 8;
    pub const LOWER_RIGHT: i32 = 16;
    pub const LOWER: i32 = 32;
    pub const LOWER_LEFT: i32 = 64;
    pub const LEFT: i32 = 128;
    pub const ALL: i32 = 255;
}
use corner::*;

#[derive(Clone, Copy)]
struct Drag {
    corner: i32,
    /// mouse location in the window, or on the screen for windows
    start: Point,
    bounds: Rectangle,
}

struct Data {
    corners: Cell<i32>,
    corner_size: Cell<i32>,
    insets: Cell<Option<Insets>>,
    snap: Cell<i32>,
    top_level: Cell<bool>,
    drag: Cell<Option<Drag>>,
}

component_type! {
    /// Makes a component resizable: the user can drag the sides and corners of its border.
    ///
    /// Dragging changes the preferred size of the component, or the bounds if its parent has no
    /// layout manager. If [top level](Resizable::set_top_level), the window is resized.
    /// Fires the property changes `"beginResizing"`, `"resizing"` and `"endResizing"`.
    Resizable, Data
}

const KEY_INSTALLED: &str = "__jide.resizable.installed";

impl Resizable {
    pub fn install(c: impl Into<Component>) -> Resizable {
        let c = c.into();
        if let Some(r) = Resizable::of(c) {
            r.set_resizable_corners(ALL);
            return r;
        }
        let data = Data { corners: Cell::new(ALL), corner_size: Cell::new(16), insets: Cell::new(None), snap: Cell::new(1), top_level: Cell::new(false), drag: Cell::new(None) };
        let r = Resizable::attach(c, data);
        if !c.client_property_bool(KEY_INSTALLED, false) {
            c.put_client_property(KEY_INSTALLED, true);
            flatlaf::ui::add_event_handler(c, Rc::new(|c, e| Resizable::of(c).is_some_and(|r| r.handle_event(e))));
        }
        r
    }
    pub fn uninstall(&self) {
        self.data.corners.set(NONE);
        self.component.set_cursor(Cursor::Default);
    }
    /// Combination of the constants in [`corner`].
    pub fn resizable_corners(&self) -> i32 {
        self.data.corners.get()
    }
    pub fn set_resizable_corners(&self, corners: i32) {
        let old = self.data.corners.replace(corners);
        self.component.fire_property_change("resizableCorners", &Value::Int(old), &Value::Int(corners));
    }
    /// Length of the corners at the border.
    pub fn resize_corner_size(&self) -> i32 {
        self.data.corner_size.get()
    }
    pub fn set_resize_corner_size(&self, v: i32) {
        let old = self.data.corner_size.replace(v);
        self.component.fire_property_change("resizeCornerSize", &Value::Int(old), &Value::Int(v));
    }
    /// Width of the area at the border that can be dragged. By default the insets of the component.
    pub fn resize_insets(&self) -> Insets {
        self.data.insets.get().map_or_else(|| self.component.insets(), scale_insets)
    }
    pub fn set_resize_insets(&self, i: Option<Insets>) {
        self.data.insets.set(i);
    }
    /// The size changes by a multiple of this value.
    pub fn snap_grid_size(&self) -> i32 {
        self.data.snap.get()
    }
    pub fn set_snap_grid_size(&self, v: i32) {
        self.data.snap.set(v.max(1));
    }
    /// Whether the window is resized instead of the component.
    pub fn is_top_level(&self) -> bool {
        self.data.top_level.get()
    }
    pub fn set_top_level(&self, v: bool) {
        self.data.top_level.set(v);
    }

    /// The corner or side at a location, [`corner::NONE`] if it is not at the border or not resizable.
    pub fn corner_at(&self, p: Point) -> i32 {
        let (w, h) = (self.component.width(), self.component.height());
        let i = self.resize_insets();
        if p.x < 0 || p.y < 0 || p.x >= w || p.y >= h || Rectangle::new(i.left, i.top, w - i.width(), h - i.height()).contains(p.x, p.y) {
            return NONE;
        }
        let size = scale(self.data.corner_size.get());
        let part = |v: i32, len: i32| if v < size.min(len / 2) { 0 } else if v >= len - size.min(len / 2) { 2 } else { 1 };
        let c = [[UPPER_LEFT, UPPER, UPPER_RIGHT], [LEFT, NONE, RIGHT], [LOWER_LEFT, LOWER, LOWER_RIGHT]][part(p.y, h)][part(p.x, w)];
        c & self.data.corners.get()
    }
    fn cursor(corner: i32) -> Cursor {
        match corner {
            UPPER_LEFT => Cursor::ResizeNW,
            UPPER => Cursor::ResizeN,
            UPPER_RIGHT => Cursor::ResizeNE,
            RIGHT => Cursor::ResizeE,
            LOWER_RIGHT => Cursor::ResizeSE,
            LOWER => Cursor::ResizeS,
            LOWER_LEFT => Cursor::ResizeSW,
            LEFT => Cursor::ResizeW,
            _ => Cursor::Default,
        }
    }
    /// Component whose size changes.
    fn target(&self) -> Component {
        self.component.window().filter(|_| self.is_top_level()).unwrap_or(self.component)
    }
    fn mouse_location(&self, p: Point) -> Point {
        let l = self.component.location_in_root();
        let w = if self.is_top_level() { self.component.window().map(|w| w.location()).unwrap_or_default() } else { Point::default() };
        Point::new(l.x + p.x + w.x, l.y + p.y + w.y)
    }
    fn handle_event(&self, e: &Event) -> bool {
        let Event::Mouse(m) = e else { return false };
        match (m.kind, self.data.drag.get()) {
            (MouseEventKind::Moved, _) => {
                self.component.set_cursor(Resizable::cursor(self.corner_at(m.point())));
                false
            }
            (MouseEventKind::Exited, None) => {
                self.component.set_cursor(Cursor::Default);
                false
            }
            (MouseEventKind::Pressed, _) if m.is_left() => {
                let corner = self.corner_at(m.point());
                if corner == NONE {
                    return false;
                }
                self.data.drag.set(Some(Drag { corner, start: self.mouse_location(m.point()), bounds: self.target().bounds() }));
                self.component.fire_property_change("beginResizing", &Value::Null, &Value::Int(corner));
                true
            }
            (MouseEventKind::Dragged, Some(d)) => {
                let p = self.mouse_location(m.point());
                self.resize(d.corner, d.bounds, p.x - d.start.x, p.y - d.start.y);
                self.component.fire_property_change("resizing", &Value::Null, &Value::Int(d.corner));
                true
            }
            (MouseEventKind::Released, Some(d)) => {
                self.data.drag.set(None);
                self.component.fire_property_change("endResizing", &Value::Null, &Value::Int(d.corner));
                true
            }
            _ => false,
        }
    }
    /// Resizes the component as if a corner or side was dragged.
    pub fn resize(&self, corner: i32, bounds: Rectangle, dx: i32, dy: i32) {
        let t = self.target();
        let (min, max) = (t.minimum_size(), t.maximum_size());
        let snap = scale(self.data.snap.get());
        let change = |size: i32, delta: i32, min: i32, max: i32| (size + delta / snap * snap).min(max).max(min.min(size));
        let left = corner & (UPPER_LEFT | LEFT | LOWER_LEFT) != 0;
        let right = corner & (UPPER_RIGHT | RIGHT | LOWER_RIGHT) != 0;
        let top = corner & (UPPER_LEFT | UPPER | UPPER_RIGHT) != 0;
        let bottom = corner & (LOWER_LEFT | LOWER | LOWER_RIGHT) != 0;
        let w = change(bounds.width, if left { -dx } else if right { dx } else { 0 }, min.width, max.width);
        let h = change(bounds.height, if top { -dy } else if bottom { dy } else { 0 }, min.height, max.height);
        let r = Rectangle::new(bounds.x + if left { bounds.width - w } else { 0 }, bounds.y + if top { bounds.height - h } else { 0 }, w, h);
        let no_layout = t.parent().is_some_and(|p| p.layout().is_none());
        if t != self.component || no_layout {
            t.set_bounds(r);
        }
        if t == self.component {
            t.set_preferred_size(Some(Dimension::new(w, h)));
            t.revalidate();
        }
    }
}

/// A panel with a border that the user can drag to resize it (`ResizablePanel`).
pub fn resizable_panel(layout: Rc<dyn LayoutManager>) -> Resizable {
    let c = Component::panel(layout);
    c.set_border(ui_manager::get_border("Resizable.resizeBorder"));
    Resizable::install(c)
}

/// Replaces the decoration of a frame or dialog by a border that the user can drag to resize the
/// window (`ResizableFrame`, `ResizableDialog`, `ResizableWindow`). Use before showing the window.
pub fn make_window_resizable(w: Component) -> Option<Resizable> {
    window::set_undecorated(w, true);
    let rp = window::root_pane(w)?;
    rp.put_client_property("JRootPane.titleBarShowTitle", false);
    rp.set_border(ui_manager::get_border("Resizable.resizeBorder"));
    let r = Resizable::install(rp);
    r.set_top_level(true);
    Some(r)
}
