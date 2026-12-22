//! Tool bars (`JToolBar`) and docking of tool bars (`BasicToolBarUI`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::constants::*;
use super::layout::{BorderLayout, BoxLayout, EAST, NORTH, SOUTH, WEST};
use super::window;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::laf::client_properties::{WINDOW_STYLE, WINDOW_STYLE_SMALL};
use crate::style_fields;
use crate::ui::border::FlatLineBorder;
use crate::ui::component::{Component, Kind};
use crate::ui::event::{MouseEvent, MouseEventKind};
use crate::ui::popup::{self, Popup};
use crate::util::geom::{Dimension, Insets, Point};

style_fields! {
    /// Properties of tool bars.
    pub struct ToolBarProps {
        "orientation" orientation: i32 = HORIZONTAL,
        "margin" margin: Option<Insets> = None,
        "floatable" floatable: bool = true,
        "rollover" rollover: bool = false,
        "borderPainted" border_painted: bool = true,
    }
}

/// Docking state of a tool bar.
#[derive(Default)]
struct Docking {
    /// container that contains the tool bar when docked
    source: Cell<Option<Component>>,
    constraint: RefCell<Option<Value>>,
    /// window that contains the floating tool bar
    window: Cell<Option<Component>>,
    preview: RefCell<Option<Popup>>,
    origin: Cell<Option<Point>>,
}

fn box_layout(orientation: i32) -> Rc<BoxLayout> {
    if orientation == VERTICAL {
        BoxLayout::vertical()
    } else {
        BoxLayout::horizontal()
    }
}

pub(crate) fn init(c: Component) {
    c.set_model(Rc::new(Docking::default()));
    c.set_layout(Some(box_layout(HORIZONTAL)));
}

/// Updates the layout and the separators after the orientation was changed.
pub(crate) fn orientation_changed(c: Component) {
    let o = c.prop_int("orientation");
    if c.layout().is_some_and(|l| (l.as_ref() as &dyn std::any::Any).is::<BoxLayout>()) {
        c.set_layout(Some(box_layout(o)));
    }
    for s in c.children() {
        update_separator(c, s, true);
    }
}

/// Separators are painted across the direction of the tool bar.
pub(crate) fn update_separator(c: Component, s: Component, swap_size: bool) {
    if s.kind() != Kind::ToolBarSeparator {
        return;
    }
    let o = if c.prop_int("orientation") == VERTICAL { HORIZONTAL } else { VERTICAL };
    if s.prop_int("orientation") == o {
        return;
    }
    s.set_prop("orientation", o);
    if let Some(d) = s.prop("separatorSize").as_dimension().filter(|_| swap_size) {
        s.set_prop("separatorSize", Value::Dimension(Dimension::new(d.height, d.width)));
    }
}

impl Component {
    /// Creates a tool bar with the given orientation ([`HORIZONTAL`] or [`VERTICAL`]).
    pub fn tool_bar(orientation: i32) -> Component {
        let c = Component::new(Kind::ToolBar);
        c.set_prop("orientation", orientation);
        c
    }
    /// Whether the user can move the tool bar to another edge of its container,
    /// or to its own window.
    pub fn set_floatable(self, floatable: bool) {
        self.set_prop("floatable", floatable);
    }
    /// Window that contains the tool bar, if it is floating.
    pub fn floating_window(self) -> Option<Component> {
        docking(self).window.get().filter(|w| w.is_alive())
    }
}

fn docking(c: Component) -> Rc<Docking> {
    c.model::<Docking>().expect("tool bar")
}

//---- docking ----

/// Moves a tool bar with the mouse (`BasicToolBarUI.DockingListener`).
pub(crate) fn docking_mouse(c: Component, e: &MouseEvent) -> bool {
    if !c.is_enabled() || !c.prop_bool("floatable") {
        return false;
    }
    let d = docking(c);
    match e.kind {
        MouseEventKind::Pressed if e.is_left() => {
            d.origin.set(Some(e.point()));
            true
        }
        MouseEventKind::Dragged if d.origin.get().is_some() => {
            show_preview(c, e);
            true
        }
        MouseEventKind::Released => {
            let is_dragging = hide_preview(&d);
            if d.origin.take().is_some() && is_dragging {
                match docking_constraint(c, e) {
                    Some(k) => dock(c, Some(k)),
                    None => float(c, e),
                }
            }
            true
        }
        _ => false,
    }
}

/// Container to which the tool bar can be docked.
fn docking_source(c: Component) -> Option<Component> {
    if c.floating_window().is_some() {
        docking(c).source.get().filter(|s| s.is_alive())
    } else {
        c.parent()
    }
}

/// Edge of the container at the mouse location; `None` if the tool bar can not be docked there.
fn docking_constraint(c: Component, e: &MouseEvent) -> Option<&'static str> {
    let source = docking_source(c)?;
    let p = if c.floating_window().is_some() {
        // location relative to the window of the container
        let (w, s) = (c.window()?, source.window()?);
        let l = source.location_in_root();
        Point::new(w.x() + e.window_x - s.x() - l.x, w.y() + e.window_y - s.y() - l.y)
    } else {
        c.convert_point(e.point(), source)
    };
    if !source.contains(p.x, p.y) || !source.layout().is_some_and(|l| (l.as_ref() as &dyn std::any::Any).is::<BorderLayout>()) {
        return None;
    }
    let sensitivity = if c.prop_int("orientation") == HORIZONTAL { c.height() } else { c.width() };
    let is_blocked = |k: &str| source.children().into_iter().any(|x| x != c && x.layout_constraints().is_some_and(|v| v.as_str() == Some(k)));
    [
        (NORTH, p.y < sensitivity),
        (SOUTH, p.y >= source.height() - sensitivity),
        (EAST, p.x >= source.width() - sensitivity),
        (WEST, p.x < sensitivity),
    ]
    .into_iter()
    .find(|(k, hit)| *hit && !is_blocked(k))
    .map(|x| x.0)
}

fn hide_preview(d: &Docking) -> bool {
    let Some(p) = d.preview.take() else { return false };
    let contents = p.contents();
    p.hide();
    contents.dispose();
    true
}

/// Shows where the tool bar will be placed.
fn show_preview(c: Component, e: &MouseEvent) {
    let d = docking(c);
    hide_preview(&d);
    let constraint = docking_constraint(c, e);
    let vertical = match constraint {
        Some(k) => k == EAST || k == WEST,
        None => c.prop_int("orientation") == VERTICAL,
    };
    let (w, h) = (c.width(), c.height());
    let size = if vertical == (c.prop_int("orientation") == VERTICAL) { Dimension::new(w, h) } else { Dimension::new(h, w) };
    let prefix = if constraint.is_some() { "docking" } else { "floating" };
    let color = |k: &str| ui_manager::get_color(&format!("ToolBar.{prefix}{k}"));
    let p = Component::new(Kind::Panel);
    p.set_background(color("Background"));
    p.set_border(Some(Rc::new(FlatLineBorder::new(Insets::new(1, 1, 1, 1), color("Foreground"), 1.0, 0))));
    p.set_preferred_size(Some(size));
    let popup = popup::show(Some(c), p, e.window_x - size.width / 2, e.window_y - size.height / 2);
    *d.preview.borrow_mut() = Some(popup);
}

/// Docks a tool bar at an edge of its container; `None` restores the last docking location.
pub fn dock(c: Component, constraint: Option<&str>) {
    let d = docking(c);
    let Some(source) = docking_source(c) else { return };
    let k = constraint.map(Value::str).or_else(|| d.constraint.borrow().clone()).unwrap_or_else(|| Value::str(NORTH));
    if let Some(p) = c.parent() {
        p.remove(c);
        p.revalidate();
    }
    let vertical = matches!(k.as_str(), Some(EAST | WEST));
    set_orientation(c, if vertical { VERTICAL } else { HORIZONTAL });
    source.add_with(c, k);
    source.revalidate();
    source.repaint();
    if let Some(w) = d.window.take().filter(|w| w.is_alive()) {
        w.set_visible(false);
        w.dispose();
    }
}

/// Moves a tool bar to its own window.
fn float(c: Component, e: &MouseEvent) {
    let d = docking(c);
    let Some(owner) = c.window() else { return };
    let location = Point::new(owner.x() + e.window_x - c.width() / 2, owner.y() + e.window_y - c.height() / 2);
    if let Some(w) = c.floating_window() {
        w.set_location(location.x, location.y);
        return;
    }
    let Some(source) = c.parent() else { return };
    d.source.set(Some(source));
    *d.constraint.borrow_mut() = c.layout_constraints();
    source.remove(c);
    source.revalidate();
    source.repaint();
    set_orientation(c, HORIZONTAL);
    let w = window::dialog(Some(owner), &c.name().unwrap_or_default(), false);
    w.set_prop("resizable", false);
    if let Some(rp) = window::root_pane(w) {
        rp.put_client_property(WINDOW_STYLE, Value::str(WINDOW_STYLE_SMALL));
    }
    window::content_pane(w).add(c);
    d.window.set(Some(w));
    window::pack(w);
    w.set_location(location.x, location.y);
    // closing the window docks the tool bar
    window::on_closing(w, move |_| {
        dock(c, None);
        false
    });
    window::show(w);
}

/// Changes the orientation and rotates the margin.
fn set_orientation(c: Component, orientation: i32) {
    if c.prop_int("orientation") == orientation {
        return;
    }
    if let Some(m) = c.margin() {
        c.set_prop("margin", Value::Insets(Insets::new(m.left, m.top, m.right, m.bottom)));
    }
    c.set_prop("orientation", orientation);
}
