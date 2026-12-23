//! Resizes windows and internal frames (port of `FlatWindowResizer`).

use std::cell::Cell;
use std::rc::{Rc, Weak};

use crate::defaults::ui_manager;
use crate::swing::internal_frame;
use crate::swing::window::{self, ResizeDirection};
use crate::ui::component::{Component, Cursor, Kind, PropertyListener};
use crate::ui::event::{Event, MouseEvent, MouseEventKind};
use crate::ui::flat_ui_utils as fuu;
use crate::ui::add_event_handler;
use crate::util::geom::{Dimension, Insets, Point, Rectangle};
use crate::util::system_info;
use crate::util::ui_scale::scale;

use ResizeDirection::*;

fn cursor(d: ResizeDirection) -> Cursor {
    match d {
        North => Cursor::ResizeN,
        South => Cursor::ResizeS,
        East => Cursor::ResizeE,
        West => Cursor::ResizeW,
        NorthEast => Cursor::ResizeNE,
        NorthWest => Cursor::ResizeNW,
        SouthEast => Cursor::ResizeSE,
        SouthWest => Cursor::ResizeSW,
    }
}

/// Invisible component at the edge of the window.
struct DragBorder {
    component: Component,
    /// leading, center and trailing direction
    directions: [ResizeDirection; 3],
    direction: Cell<ResizeDirection>,
    leading_corner: Cell<i32>,
    trailing_corner: Cell<i32>,
}

impl DragBorder {
    fn new(directions: [ResizeDirection; 3]) -> DragBorder {
        let component = Component::new_raw(Kind::Custom(""));
        component.set_name(Some("FlatWindowResizer"));
        component.with_mut(|d| {
            d.opaque = false;
            d.visible = false;
            d.cursor = cursor(directions[1]);
        });
        DragBorder { component, directions, direction: Cell::new(directions[1]), leading_corner: Cell::new(0), trailing_corner: Cell::new(0) }
    }
    fn mouse_moved(&self, e: &MouseEvent) {
        let horizontal = matches!(self.directions[1], North | South);
        let (pos, len) = if horizontal { (e.x, self.component.width()) } else { (e.y, self.component.height()) };
        let d = if pos <= self.leading_corner.get() {
            self.directions[0]
        } else if pos >= len - self.trailing_corner.get() {
            self.directions[2]
        } else {
            self.directions[1]
        };
        self.direction.set(d);
        self.component.set_cursor(cursor(d));
    }
}

/// Handles resizing of a window or an internal frame.
pub struct FlatWindowResizer {
    /// root pane or internal frame
    resize_comp: Component,
    border_drag_thickness: i32,
    corner_drag_width: i32,
    honor_frame_minimum_size: bool,
    honor_dialog_minimum_size: bool,
    /// top, bottom, left, right
    borders: [DragBorder; 4],
    /// Shows the resize cursor while resizing.
    center: Option<Component>,
    /// distance of the mouse to the edges of the window
    drag_offsets: Cell<Insets>,
    dragging: Cell<bool>,
    listener: PropertyListener,
    window: Cell<Option<Component>>,
}

impl FlatWindowResizer {
    /// Resizer for a window.
    pub fn for_window(root_pane: Component) -> Rc<FlatWindowResizer> {
        Self::new(root_pane, true)
    }
    pub fn for_internal_frame(frame: Component) -> Rc<FlatWindowResizer> {
        Self::new(frame, false)
    }

    fn new(resize_comp: Component, is_window: bool) -> Rc<FlatWindowResizer> {
        let r = Rc::new_cyclic(|this: &Weak<FlatWindowResizer>| {
            let w = this.clone();
            let border = |d| {
                let b = DragBorder::new(d);
                let w = this.clone();
                add_event_handler(
                    b.component,
                    Rc::new(move |c, e| match (e, w.upgrade()) {
                        (Event::Mouse(e), Some(r)) => {
                            r.mouse_event(c, e);
                            true
                        }
                        _ => false,
                    }),
                );
                b
            };
            FlatWindowResizer {
                resize_comp,
                border_drag_thickness: fuu::ui_int("RootPane.borderDragThickness", 5),
                corner_drag_width: fuu::ui_int("RootPane.cornerDragWidth", 16),
                honor_frame_minimum_size: ui_manager::get_bool("RootPane.honorFrameMinimumSizeOnResize"),
                honor_dialog_minimum_size: ui_manager::get_bool("RootPane.honorDialogMinimumSizeOnResize"),
                borders: [
                    border([NorthWest, North, NorthEast]),
                    border([SouthWest, South, SouthEast]),
                    border([NorthWest, West, SouthWest]),
                    border([NorthEast, East, SouthEast]),
                ],
                center: is_window.then(|| {
                    let c = Component::new_raw(Kind::Custom(""));
                    c.set_name(Some("FlatWindowResizer"));
                    c.with_mut(|d| {
                        d.opaque = false;
                        d.visible = false;
                    });
                    c
                }),
                drag_offsets: Cell::default(),
                dragging: Cell::new(false),
                listener: Rc::new(move |_, name, _, _| {
                    if let Some(r) = w.upgrade() {
                        match name {
                            "ancestor" => r.ancestor_changed(),
                            "resizable" | "maximized" | "fullScreen" | "maximum" => r.update_visibility(),
                            _ => {}
                        }
                    }
                }),
                window: Cell::new(None),
            }
        });
        // for root panes, insert after glass pane
        let first = usize::from(is_window);
        for (i, b) in r.borders.iter().map(|b| b.component).chain(r.center).enumerate() {
            resize_comp.insert(b, first + i, None);
        }
        resize_comp.add_property_listener(r.listener.clone());
        r.ancestor_changed();
        r
    }

    pub fn uninstall(&self) {
        self.resize_comp.remove_property_listener(&self.listener);
        if let Some(w) = self.window.take().filter(|w| w.is_alive()) {
            w.remove_property_listener(&self.listener);
        }
        for c in self.borders.iter().map(|b| b.component).chain(self.center) {
            c.dispose();
        }
    }

    fn is_window(&self) -> bool {
        self.resize_comp.kind() == Kind::RootPane
    }

    fn ancestor_changed(&self) {
        if self.is_window() {
            if let Some(w) = self.window.take().filter(|w| w.is_alive()) {
                w.remove_property_listener(&self.listener);
            }
            let w = self.resize_comp.parent().filter(|p| p.kind().is_window());
            self.window.set(w);
            if let Some(w) = w {
                w.add_property_listener(self.listener.clone());
            }
        }
        self.update_visibility();
    }

    /// Updates the bounds of the borders.
    pub fn do_layout(&self) {
        let (w, h) = (self.resize_comp.width(), self.resize_comp.height());
        if w <= 0 || h <= 0 || !self.borders[0].component.is_visible() {
            return;
        }
        let i = if self.is_window() { Insets::default() } else { self.resize_comp.insets() };
        let thickness = scale(self.border_drag_thickness);
        let (top, bottom, left, right) = (i.top.max(thickness), i.bottom.max(thickness), i.left.max(thickness), i.right.max(thickness));
        let inner_height = h - top - bottom;
        let [t, b, l, r] = &self.borders;
        t.component.set_bounds_xywh(0, 0, w, top);
        b.component.set_bounds_xywh(0, h - bottom, w, bottom);
        l.component.set_bounds_xywh(0, top, left, inner_height);
        r.component.set_bounds_xywh(w - right, top, right, inner_height);

        // set corner drag widths
        let delta = scale(self.corner_drag_width - self.border_drag_thickness);
        for x in [t, b] {
            x.leading_corner.set(left + delta);
            x.trailing_corner.set(right + delta);
        }
        for x in [l, r] {
            x.leading_corner.set(delta);
            x.trailing_corner.set(delta);
        }
        if let Some(c) = self.center.filter(|c| c.is_visible()) {
            c.set_bounds(self.resize_comp.local_bounds());
        }
    }

    fn update_visibility(&self) {
        let v = self.is_window_resizable();
        if v != self.borders[0].component.is_visible() {
            for b in &self.borders {
                b.component.set_visible(v);
            }
            if v {
                self.do_layout();
            }
        }
    }

    fn is_window_resizable(&self) -> bool {
        if !self.is_window() {
            return self.resize_comp.prop_bool("resizable");
        }
        self.window.get().is_some_and(|w| w.prop_bool("resizable") && !window::is_full_screen(w) && !window::is_maximized(w))
    }
    fn window_bounds(&self) -> Rectangle {
        match self.window.get().filter(|_| self.is_window()) {
            Some(w) => w.bounds(),
            None => self.resize_comp.bounds(),
        }
    }
    fn set_window_bounds(&self, r: Rectangle) {
        match self.window.get().filter(|_| self.is_window()) {
            Some(w) => {
                w.set_bounds(r);
                w.validate();
                self.resize_comp.repaint();
            }
            None => internal_frame::resize_frame(self.resize_comp, r),
        }
    }
    /// Limit new window bounds to parent bounds?
    fn parent_bounds(&self) -> Option<Rectangle> {
        if self.is_window() {
            // limit to screen bounds on Linux, because there the window manager does not allow
            // moving windows out of the screen
            return self.window.get().filter(|_| system_info::is_linux()).and_then(|w| window::host()?.screen_bounds(Some(w)));
        }
        self.resize_comp.parent().map(|p| p.local_bounds())
    }
    fn minimum_size(&self) -> Dimension {
        let honor = match self.window.get().filter(|_| self.is_window()) {
            Some(w) if w.kind() == Kind::Frame => self.honor_frame_minimum_size,
            Some(_) => self.honor_dialog_minimum_size,
            None => true,
        };
        if honor {
            self.window.get().unwrap_or(self.resize_comp).minimum_size()
        } else {
            Dimension::new(scale(150), scale(50))
        }
    }
    fn maximum_size(&self) -> Option<Dimension> {
        (!self.is_window()).then(|| self.resize_comp.maximum_size())
    }

    //---- mouse handling ----

    fn mouse_event(&self, c: Component, e: &MouseEvent) {
        let Some(b) = self.borders.iter().find(|b| b.component == c) else { return };
        match e.kind {
            MouseEventKind::Moved | MouseEventKind::Entered => b.mouse_moved(e),
            MouseEventKind::Pressed if e.is_left() && self.is_window_resizable() => self.begin(b, e),
            MouseEventKind::Dragged if self.dragging.get() && self.is_window_resizable() => self.drag(b.direction.get(), e),
            MouseEventKind::Released if self.dragging.replace(false) => {
                if let Some(c) = self.center {
                    c.set_visible(false);
                } else {
                    internal_frame::end_resizing_frame(self.resize_comp);
                }
            }
            _ => {}
        }
    }
    /// Mouse location in the coordinate system of the window bounds.
    fn mouse_location(&self, e: &MouseEvent) -> Point {
        let p = if self.is_window() {
            self.window_bounds().location()
        } else {
            let p = self.resize_comp.parent().map(|p| p.location_in_root()).unwrap_or(Point::new(0, 0));
            Point::new(-p.x, -p.y)
        };
        Point::new(p.x + e.window_x, p.y + e.window_y)
    }

    fn begin(&self, b: &DragBorder, e: &MouseEvent) {
        let d = b.direction.get();
        if let (Some(w), Some(h)) = (self.window.get(), window::host()) {
            if h.begin_resize(w, d) {
                // window is now resized by the window system
                return;
            }
        }
        // compute offsets of mouse position to window edges
        let p = self.mouse_location(e);
        let r = self.window_bounds();
        self.drag_offsets.set(Insets::new(p.y - r.y, p.x - r.x, r.bottom() - p.y, r.right() - p.x));
        self.dragging.set(true);
        match self.center {
            Some(c) => {
                c.set_bounds(self.resize_comp.local_bounds());
                c.set_cursor(cursor(d));
                c.set_visible(true);
            }
            None => internal_frame::begin_resizing_frame(self.resize_comp),
        }
    }

    fn drag(&self, d: ResizeDirection, e: &MouseEvent) {
        let p = self.mouse_location(e);
        let o = self.drag_offsets.get();
        let old = self.window_bounds();
        let mut r = old;
        let parent = self.parent_bounds();

        // compute new window bounds
        if matches!(d, North | NorthWest | NorthEast) {
            r.y = p.y - o.top;
            if let Some(b) = parent {
                r.y = r.y.max(b.y);
            }
            r.height += old.y - r.y;
        }
        if matches!(d, South | SouthWest | SouthEast) {
            r.height = p.y + o.bottom - r.y;
            if let Some(b) = parent {
                r.height = r.height.min(b.bottom() - r.y);
            }
        }
        if matches!(d, West | NorthWest | SouthWest) {
            r.x = p.x - o.left;
            if let Some(b) = parent {
                r.x = r.x.max(b.x);
            }
            r.width += old.x - r.x;
        }
        if matches!(d, East | NorthEast | SouthEast) {
            r.width = p.x + o.right - r.x;
            if let Some(b) = parent {
                r.width = r.width.min(b.right() - r.x);
            }
        }

        let change_width = |r: &mut Rectangle, w: i32| {
            if r.x != old.x {
                r.x -= w - r.width;
            }
            r.width = w;
        };
        let change_height = |r: &mut Rectangle, h: i32| {
            if r.y != old.y {
                r.y -= h - r.height;
            }
            r.height = h;
        };
        // apply minimum window size
        let min = self.minimum_size();
        if r.width < min.width {
            change_width(&mut r, min.width);
        }
        if r.height < min.height {
            change_height(&mut r, min.height);
        }
        // apply maximum window size
        if let Some(max) = self.maximum_size() {
            if r.width > max.width {
                change_width(&mut r, max.width);
            }
            if r.height > max.height {
                change_height(&mut r, max.height);
            }
        }
        if r != old {
            self.set_window_bounds(r);
        }
    }
}
