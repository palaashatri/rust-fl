//! Split pane with any number of components (`JideSplitPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::icons::Icon;
use flatlaf::swing::constants::{HORIZONTAL, VERTICAL};
use flatlaf::ui::component::{Cursor, Kind, ListenerKind};
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::flat::arrow_button::{with_arrow, ArrowStyle, FlatArrowButtonUI};
use flatlaf::ui::flat_ui_utils::{self as fuu, add_insets_dim, EAST, NORTH, SOUTH, WEST};
use flatlaf::ui::LayoutManager;
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension, Rectangle, Value};

use crate::layouts::{distribute, item, Item};

struct Pane {
    component: Component,
    /// width or height; `None` if the pane was not yet laid out
    size: Option<i32>,
    collapsed: bool,
}

#[derive(Clone, Copy)]
struct Drag {
    divider: usize,
    /// distance of the mouse to the start of the divider
    offset: i32,
    /// new location, if the panes are not resized while dragging
    location: Option<i32>,
}

pub(crate) struct Data {
    panes: RefCell<Vec<Pane>>,
    dividers: RefCell<Vec<Component>>,
    horizontal: Cell<bool>,
    divider_size: Cell<i32>,
    step: Cell<i32>,
    continuous: Cell<bool>,
    gripper: Cell<bool>,
    one_touch: Cell<bool>,
    /// icons of the buttons to collapse the first and the second pane
    one_touch_icons: RefCell<[Option<Rc<dyn Icon>>; 2]>,
    resizable: Cell<bool>,
    proportional: Cell<bool>,
    even: Cell<bool>,
    /// for all panes, the sum is one
    proportions: RefCell<Option<Vec<f64>>>,
    drag: Cell<Option<Drag>>,
    updating: Cell<bool>,
}

component_type! {
    /// Shows components side by side or one below the other, with dividers that the user can move
    /// (`JideSplitPane`).
    ///
    /// The components (see [`add_pane`](JideSplitPane::add_pane)) can have one of the constraints
    /// [`FIX`](crate::FIX), [`FLEXIBLE`](crate::FLEXIBLE) and [`VARY`](crate::VARY).
    /// Fires the property change `"dividerLocation"` and [change](Component::on_change) events if a
    /// divider was moved.
    JideSplitPane, Data
}

/// Whether one of the panes beside a divider is hidden with the buttons of the divider.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DividerState {
    FirstCollapsed,
    Normal,
    SecondCollapsed,
}

struct Layout;

impl JideSplitPane {
    /// `orientation`: `HORIZONTAL` (side by side) or `VERTICAL`
    pub fn new(orientation: i32) -> JideSplitPane {
        let c = Component::panel(Rc::new(Layout));
        let p = JideSplitPane::attach(
            c,
            Data {
                panes: RefCell::default(),
                dividers: RefCell::default(),
                horizontal: Cell::new(orientation == HORIZONTAL),
                divider_size: Cell::new(ui_manager::get_int_or("JideSplitPane.dividerSize", 3)),
                step: Cell::new(0),
                continuous: Cell::new(false),
                gripper: Cell::new(false),
                one_touch: Cell::new(false),
                one_touch_icons: RefCell::default(),
                resizable: Cell::new(true),
                proportional: Cell::new(false),
                even: Cell::new(true),
                proportions: RefCell::default(),
                drag: Cell::new(None),
                updating: Cell::new(false),
            },
        );
        // the new location of a divider is painted above the panes
        c.set_paint_filter(Some(Rc::new(|g, c, paint| {
            paint(g);
            if let Some(p) = JideSplitPane::of(c) {
                p.paint_drag(g);
            }
        })));
        p
    }

    //---- panes ----

    pub fn add_pane(&self, c: impl Into<Component>) {
        self.insert_pane(c, None, self.pane_count());
    }
    /// Adds a pane with one of the constraints [`FIX`](crate::FIX), [`FLEXIBLE`](crate::FLEXIBLE)
    /// and [`VARY`](crate::VARY).
    pub fn add_pane_with(&self, c: impl Into<Component>, constraint: &str) {
        self.insert_pane(c, Some(constraint), self.pane_count());
    }
    pub fn insert_pane(&self, c: impl Into<Component>, constraint: Option<&str>, index: usize) {
        self.sync();
        let at = self.data.panes.borrow().get(index).and_then(|p| self.component.index_of(p.component)).unwrap_or(self.component.child_count());
        self.component.insert(c.into(), at, constraint.map(Value::str));
        self.sync();
        self.update();
    }
    /// Replaces the pane at the given index.
    pub fn set_pane_at(&self, c: impl Into<Component>, constraint: Option<&str>, index: usize) {
        let state = self.data.panes.borrow().get(index).map(|p| (p.component, p.size));
        let proportions = self.data.proportions.borrow().clone();
        let Some((old, size)) = state else { return };
        self.remove_pane(old);
        self.insert_pane(c, constraint, index);
        self.data.panes.borrow_mut()[index].size = size;
        *self.data.proportions.borrow_mut() = proportions;
    }
    pub fn remove_pane(&self, c: impl Into<Component>) {
        self.component.remove(c.into());
        self.sync();
        self.update();
    }
    pub fn pane_count(&self) -> usize {
        self.sync();
        self.data.panes.borrow().len()
    }
    pub fn pane_at(&self, index: usize) -> Option<Component> {
        self.sync();
        self.data.panes.borrow().get(index).map(|p| p.component)
    }
    pub fn index_of_pane(&self, c: impl Into<Component>) -> Option<usize> {
        self.sync();
        let c = c.into();
        self.data.panes.borrow().iter().position(|p| p.component == c)
    }
    /// The component of the divider after the pane with the given index.
    pub fn divider_at(&self, index: usize) -> Option<Component> {
        self.sync();
        self.data.dividers.borrow().get(index).copied()
    }

    /// Adds and removes dividers after components were added or removed.
    fn sync(&self) {
        let d = &self.data;
        let c = self.component;
        let children: Vec<Component> = c.children().into_iter().filter(|x| !d.dividers.borrow().contains(x)).collect();
        let same = d.panes.borrow().iter().map(|p| p.component).eq(children.iter().copied());
        if d.updating.get() || same && d.dividers.borrow().len() == children.len().saturating_sub(1) {
            return;
        }
        d.updating.set(true);
        let mut old = d.panes.take();
        let mut proportions = d.proportions.take();
        // removed panes
        for i in (0..old.len()).rev().filter(|i| !children.contains(&old[*i].component)).collect::<Vec<_>>() {
            old.remove(i);
            if let Some(p) = &mut proportions {
                p.remove(i);
                let sum: f64 = p.iter().sum();
                p.iter_mut().for_each(|x| *x /= if sum > 0.0 { sum } else { 1.0 });
            }
        }
        // new panes
        for (i, x) in children.iter().enumerate() {
            if old.get(i).map(|p| p.component) == Some(*x) {
                continue;
            }
            match old.iter().position(|p| p.component == *x) {
                Some(from) => {
                    let p = old.remove(from);
                    old.insert(i, p);
                    if let Some(p) = &mut proportions {
                        let v = p.remove(from);
                        p.insert(i, v);
                    }
                }
                None => {
                    old.insert(i, Pane { component: *x, size: None, collapsed: false });
                    if let Some(p) = &mut proportions {
                        let new = 1.0 / (p.len() + 1) as f64;
                        p.iter_mut().for_each(|x| *x *= 1.0 - new);
                        p.insert(i, new);
                    }
                }
            }
        }
        *d.panes.borrow_mut() = old;
        *d.proportions.borrow_mut() = proportions.filter(|p| !p.is_empty());

        let mut dividers = d.dividers.borrow().clone();
        while dividers.len() + 1 > children.len().max(1) {
            if let Some(x) = dividers.pop() {
                c.remove(x);
                x.dispose();
            }
        }
        while dividers.len() + 1 < children.len() {
            dividers.push(self.create_divider(dividers.len()));
        }
        *d.dividers.borrow_mut() = dividers.clone();
        for (i, x) in dividers.into_iter().enumerate() {
            let at = c.index_of(children[i + 1]).unwrap_or_default();
            if at == 0 || c.child(at - 1) != Some(x) {
                if x.parent().is_some() {
                    c.remove(x);
                }
                let at = c.index_of(children[i + 1]).unwrap_or_default();
                c.insert(x, at, None);
            }
        }
        d.updating.set(false);
    }
    fn update(&self) {
        self.component.revalidate();
        self.component.repaint();
    }

    //---- properties ----

    pub fn orientation(&self) -> i32 {
        if self.data.horizontal.get() { HORIZONTAL } else { VERTICAL }
    }
    pub fn set_orientation(&self, orientation: i32) {
        let old = self.orientation();
        if orientation == old {
            return;
        }
        self.data.horizontal.set(orientation == HORIZONTAL);
        self.data.panes.borrow_mut().iter_mut().for_each(|p| p.size = None);
        self.recreate_dividers();
        self.component.fire_property_change("orientation", &Value::Int(old), &Value::Int(orientation));
    }
    fn recreate_dividers(&self) {
        self.sync();
        for (i, x) in self.data.dividers.borrow().iter().enumerate() {
            self.init_divider(*x, i);
        }
        self.update();
    }
    /// Size of the dividers. At least 8 if the panes can be collapsed.
    pub fn divider_size(&self) -> i32 {
        if self.data.one_touch.get() { self.data.divider_size.get().max(8) } else { self.data.divider_size.get() }
    }
    pub fn set_divider_size(&self, v: i32) {
        let old = self.data.divider_size.replace(v);
        self.component.fire_property_change("dividerSize", &Value::Int(old), &Value::Int(v));
        self.update();
    }
    /// If greater than zero, dividers are moved by a multiple of this size.
    pub fn divider_step_size(&self) -> i32 {
        self.data.step.get()
    }
    pub fn set_divider_step_size(&self, v: i32) {
        self.data.step.set(v.max(0));
    }
    /// Whether the panes are resized while a divider is moved. Otherwise when it is released.
    pub fn is_continuous_layout(&self) -> bool {
        self.data.continuous.get()
    }
    pub fn set_continuous_layout(&self, v: bool) {
        self.data.continuous.set(v);
    }
    pub fn is_show_gripper(&self) -> bool {
        self.data.gripper.get()
    }
    pub fn set_show_gripper(&self, v: bool) {
        self.data.gripper.set(v);
        self.component.repaint();
    }
    /// Whether the dividers have buttons to collapse the panes.
    pub fn is_one_touch_expandable(&self) -> bool {
        self.data.one_touch.get()
    }
    pub fn set_one_touch_expandable(&self, v: bool) {
        self.data.one_touch.set(v);
        self.recreate_dividers();
    }
    /// Icons of the buttons in the dividers that collapse the first (left or top) and the second pane.
    pub fn one_touch_icons(&self) -> [Option<Rc<dyn Icon>>; 2] {
        self.data.one_touch_icons.borrow().clone()
    }
    /// Replaces the arrows of the buttons in the dividers; `None` for an arrow.
    pub fn set_one_touch_icons(&self, first: Option<Rc<dyn Icon>>, second: Option<Rc<dyn Icon>>) {
        *self.data.one_touch_icons.borrow_mut() = [first, second];
        self.recreate_dividers();
    }
    /// Whether the user can move the dividers.
    pub fn is_drag_resizable(&self) -> bool {
        self.data.resizable.get()
    }
    pub fn set_drag_resizable(&self, v: bool) {
        self.data.resizable.set(v);
        self.recreate_dividers();
    }
    /// Whether the panes keep their share of the size.
    pub fn is_proportional_layout(&self) -> bool {
        self.data.proportional.get()
    }
    pub fn set_proportional_layout(&self, v: bool) {
        self.data.proportional.set(v);
        if !v {
            self.data.proportions.take();
        }
        self.update();
    }
    /// Whether all panes get the same size if the layout is proportional and no proportions are set.
    pub fn is_initially_even(&self) -> bool {
        self.data.even.get()
    }
    pub fn set_initially_even(&self, v: bool) {
        self.data.even.set(v);
        self.update();
    }
    /// Shares of all panes except the last one.
    pub fn proportions(&self) -> Option<Vec<f64>> {
        self.sync();
        self.data.proportions.borrow().as_ref().map(|p| p[..p.len() - 1].to_vec())
    }
    /// Sets the shares of all panes except the last one, which gets the rest.
    pub fn set_proportions(&self, proportions: Option<&[f64]>) -> Result<(), String> {
        let count = self.pane_count();
        let new = match proportions {
            Some(p) if p.len() + 1 != count => return Err(format!("{} proportions for {count} panes", p.len())),
            Some(p) if p.iter().any(|x| *x < 0.0) || p.iter().sum::<f64>() > 1.0 + 1e-9 => return Err("sum of proportions is greater than one".into()),
            p => p.map(|p| [p, &[(1.0 - p.iter().sum::<f64>()).max(0.0)]].concat()),
        };
        *self.data.proportions.borrow_mut() = new;
        self.component.fire_property_change("proportions", &Value::Null, &Value::Null);
        self.update();
        Ok(())
    }
    /// Forgets the sizes that the user has set.
    pub fn reset_to_preferred_sizes(&self) {
        for p in self.data.panes.borrow_mut().iter_mut() {
            p.size = None;
            p.collapsed = false;
        }
        self.data.proportions.take();
        self.update();
    }

    //---- divider locations ----

    fn is_horizontal(&self) -> bool {
        self.data.horizontal.get()
    }
    fn start(&self, c: Component) -> i32 {
        if self.is_horizontal() { c.x() } else { c.y() }
    }
    fn length(&self, c: Component) -> i32 {
        if self.is_horizontal() { c.width() } else { c.height() }
    }
    /// Location of a divider in this component.
    pub fn divider_location(&self, divider: usize) -> i32 {
        self.component.validate();
        self.divider_at(divider).map_or(0, |d| self.start(d))
    }
    pub fn divider_locations(&self) -> Vec<i32> {
        (0..self.pane_count().saturating_sub(1)).map(|i| self.divider_location(i)).collect()
    }
    pub fn set_divider_locations(&self, locations: &[i32]) {
        for (i, l) in locations.iter().enumerate() {
            self.set_divider_location(i, *l);
        }
    }
    /// Moves a divider. No pane gets smaller than its minimum size. If necessary, further
    /// dividers are moved.
    pub fn set_divider_location(&self, divider: usize, location: i32) {
        self.component.validate();
        let Some(c) = self.divider_at(divider) else { return };
        let old = self.start(c);
        let mut delta = location - old;
        let horizontal = self.is_horizontal();
        {
            let mut panes = self.data.panes.borrow_mut();
            let shown = |p: &Pane| p.component.is_visible() && !p.collapsed;
            let mut before: Vec<usize> = (0..=divider).rev().filter(|i| shown(&panes[*i])).collect();
            let mut after: Vec<usize> = (divider + 1..panes.len()).filter(|i| shown(&panes[*i])).collect();
            if delta < 0 {
                std::mem::swap(&mut before, &mut after);
            }
            let Some(grow) = before.first().filter(|_| !after.is_empty()) else { return };
            let wanted = delta.abs();
            let mut moved = 0;
            for i in after {
                let size = panes[i].size.unwrap_or(0);
                let v = (wanted - moved).min(size - item(panes[i].component, horizontal).minimum).max(0);
                panes[i].size = Some(size - v);
                moved += v;
            }
            panes[*grow].size = Some(panes[*grow].size.unwrap_or(0) + moved);
            delta = moved * delta.signum();
            let mut proportions = self.data.proportions.borrow_mut();
            if self.data.proportional.get() {
                let mut p = proportions.take().unwrap_or_else(|| vec![0.0; panes.len()]);
                let list: Vec<usize> = (0..panes.len()).filter(|i| shown(&panes[*i])).collect();
                let hidden: f64 = p.iter().enumerate().filter(|x| !list.contains(&x.0)).map(|x| x.1).sum();
                let total: i32 = list.iter().filter_map(|i| panes[*i].size).sum();
                for i in list {
                    p[i] = (1.0 - hidden) * panes[i].size.unwrap_or(0) as f64 / total.max(1) as f64;
                }
                *proportions = Some(p);
            }
        }
        if delta == 0 {
            return;
        }
        self.update();
        self.component.fire_property_change("dividerLocation", &Value::Int(old), &Value::Int(old + delta));
        self.component.fire(ListenerKind::Change);
    }
    /// Limits for moving a divider with the mouse: neither other dividers are moved nor is a
    /// pane made smaller than its minimum size.
    pub fn divider_range(&self, divider: usize) -> (i32, i32) {
        self.component.validate();
        let Some(c) = self.divider_at(divider) else { return (0, 0) };
        let location = self.start(c);
        let panes = self.data.panes.borrow();
        let shown = |p: &&Pane| p.component.is_visible() && !p.collapsed;
        let free = |p: Option<&Pane>| p.map_or(0, |p| (self.length(p.component) - item(p.component, self.is_horizontal()).minimum).max(0));
        (location - free(panes[..=divider].iter().rev().find(shown)), location + free(panes[divider + 1..].iter().find(shown)))
    }

    //---- collapse ----

    /// Indices of the panes beside a divider.
    fn neighbors(&self, divider: usize) -> Option<(usize, usize)> {
        let panes = self.data.panes.borrow();
        let first = panes.get(..=divider)?.iter().rposition(|p| p.component.is_visible())?;
        Some((first, panes.iter().skip(divider + 1).position(|p| p.component.is_visible())? + divider + 1))
    }
    pub fn divider_state(&self, divider: usize) -> DividerState {
        let Some((a, b)) = self.neighbors(divider) else { return DividerState::Normal };
        let panes = self.data.panes.borrow();
        match (panes[a].collapsed, panes[b].collapsed) {
            (true, _) => DividerState::FirstCollapsed,
            (_, true) => DividerState::SecondCollapsed,
            _ => DividerState::Normal,
        }
    }
    pub fn set_divider_state(&self, divider: usize, state: DividerState) {
        let Some((a, b)) = self.neighbors(divider) else { return };
        let old = self.divider_location(divider);
        {
            let mut panes = self.data.panes.borrow_mut();
            for (i, collapsed) in [(a, state == DividerState::FirstCollapsed), (b, state == DividerState::SecondCollapsed)] {
                let other = if i == a { b } else { a };
                if panes[i].collapsed != collapsed {
                    panes[i].collapsed = collapsed;
                    // the other pane gets the space, or gives it back
                    let size = panes[i].size.unwrap_or(0);
                    if let Some(s) = panes[other].size.as_mut() {
                        *s += if collapsed { size } else { -size };
                    }
                }
            }
        }
        self.update();
        self.component.fire_property_change("dividerLocation", &Value::Int(old), &Value::Int(self.divider_location(divider)));
        self.component.fire(ListenerKind::Change);
    }
    /// Moves the divider to the first pane: collapses it, or shows the second one again.
    pub fn collapse(&self, divider: usize) {
        let normal = self.divider_state(divider) == DividerState::SecondCollapsed;
        self.set_divider_state(divider, if normal { DividerState::Normal } else { DividerState::FirstCollapsed });
    }
    /// Moves the divider to the second pane: collapses it, or shows the first one again.
    pub fn expand(&self, divider: usize) {
        let normal = self.divider_state(divider) == DividerState::FirstCollapsed;
        self.set_divider_state(divider, if normal { DividerState::Normal } else { DividerState::SecondCollapsed });
    }

    //---- dividers ----

    fn create_divider(&self, index: usize) -> Component {
        let d = Component::new_raw(Kind::Custom("JideSplitPaneDivider"));
        let c = self.component;
        d.set_painter(move |g, d| {
            if let Some(p) = JideSplitPane::of(c) {
                p.paint_divider(g, d);
            }
        });
        flatlaf::ui::add_event_handler(d, Rc::new(move |d, e| JideSplitPane::of(c).is_some_and(|p| p.divider_event(d, e))));
        self.init_divider(d, index);
        d
    }
    fn init_divider(&self, d: Component, _index: usize) {
        let h = self.is_horizontal();
        d.set_cursor(match (self.data.resizable.get(), h) {
            (false, _) => Cursor::Default,
            (_, true) => Cursor::ResizeEW,
            _ => Cursor::ResizeNS,
        });
        for b in d.children() {
            d.remove(b);
            b.dispose();
        }
        if !self.data.one_touch.get() {
            return;
        }
        let c = self.component;
        for (n, direction) in (if h { [WEST, EAST] } else { [NORTH, SOUTH] }).into_iter().enumerate() {
            let color = |k| ui_manager::get_ui_color(k);
            let style = ArrowStyle {
                foreground: color("SplitPaneDivider.oneTouchArrowColor"),
                hover_foreground: color("SplitPaneDivider.oneTouchHoverArrowColor"),
                pressed_foreground: color("SplitPaneDivider.oneTouchPressedArrowColor"),
                ..ArrowStyle::default()
            };
            let ui = FlatArrowButtonUI::new(direction, style);
            ui.arrow_width.set(6);
            let b = ui.into_component();
            with_arrow(b, |ui| {
                *ui.on_press.borrow_mut() = Some(Rc::new(move |b, pressed| {
                    let Some(p) = JideSplitPane::of(c).filter(|_| pressed) else { return };
                    let index = p.data.dividers.borrow().iter().position(|d| Some(*d) == b.parent());
                    match (index, n) {
                        (Some(i), 0) => p.collapse(i),
                        (Some(i), _) => p.expand(i),
                        _ => {}
                    }
                }));
            });
            if let Some(icon) = self.data.one_touch_icons.borrow()[n].clone() {
                b.set_painter(move |g, b| icon.paint_icon(Some(b), g, (b.width() - icon.icon_width()) / 2, (b.height() - icon.icon_height()) / 2));
            }
            b.set_cursor(Cursor::Default);
            let (len, start) = (scale(10), scale(if n == 0 { 10 } else { 25 }));
            let size = scale(self.divider_size());
            b.set_bounds(if h { Rectangle::new(0, start, size, len) } else { Rectangle::new(start, 0, len, size) });
            d.add(b);
        }
    }
    fn paint_divider(&self, g: &mut Graphics2D, d: Component) {
        if !self.data.gripper.get() {
            return;
        }
        let get = |k: &str, v| ui_manager::get_int_or(k, v);
        g.set_color(ui_manager::get_color("SplitPaneDivider.gripColor").unwrap_or(Color::rgb(128, 128, 128)));
        fuu::paint_grip(g, 0, 0, d.width(), d.height(), !self.is_horizontal(), get("SplitPaneDivider.gripDotCount", 3), get("SplitPaneDivider.gripDotSize", 3), get("SplitPaneDivider.gripGap", 2), true);
    }
    fn paint_drag(&self, g: &mut Graphics2D) {
        let Some((d, l)) = self.data.drag.get().and_then(|d| Some((d, d.location?))) else { return };
        let Some(c) = self.divider_at(d.divider) else { return };
        let mut b = c.bounds();
        *(if self.is_horizontal() { &mut b.x } else { &mut b.y }) = l;
        g.set_color(ui_manager::get_color("SplitPaneDivider.draggingColor").unwrap_or(Color::rgb(64, 64, 64)));
        g.fill_rect(b.x, b.y, b.width, b.height);
    }
    fn divider_event(&self, d: Component, e: &Event) -> bool {
        let Event::Mouse(m) = e else { return false };
        let along = if self.is_horizontal() { m.x } else { m.y };
        match (m.kind, self.data.drag.get()) {
            (MouseEventKind::Pressed, _) if m.is_left() && self.data.resizable.get() && self.component.is_enabled() => {
                let Some(divider) = self.data.dividers.borrow().iter().position(|x| *x == d) else { return false };
                self.data.drag.set(Some(Drag { divider, offset: along, location: None }));
            }
            (MouseEventKind::Dragged, Some(drag)) => {
                let (min, max) = self.divider_range(drag.divider);
                let now = self.start(d);
                let mut delta = along - drag.offset;
                if self.data.step.get() > 0 {
                    delta = delta / self.data.step.get() * self.data.step.get();
                }
                let l = (now + delta).clamp(min, max);
                if self.data.continuous.get() {
                    self.set_divider_location(drag.divider, l);
                } else {
                    self.data.drag.set(Some(Drag { location: Some(l), ..drag }));
                    self.component.repaint();
                }
            }
            (MouseEventKind::Released, Some(drag)) => {
                self.data.drag.set(None);
                if let Some(l) = drag.location {
                    self.set_divider_location(drag.divider, l);
                }
                self.component.repaint();
            }
            _ => return false,
        }
        true
    }

    //---- layout ----

    fn size(&self, f: fn(Component) -> Dimension) -> Dimension {
        self.sync();
        let list: Vec<Component> = self.data.panes.borrow().iter().map(|p| p.component).filter(|c| c.is_visible()).collect();
        let dividers = scale(self.divider_size()) * (list.len() as i32 - 1).max(0);
        let mut d = Dimension::default();
        for s in list.into_iter().map(f) {
            d = if self.is_horizontal() { Dimension::new(d.width + s.width, d.height.max(s.height)) } else { Dimension::new(d.width.max(s.width), d.height + s.height) };
        }
        *(if self.is_horizontal() { &mut d.width } else { &mut d.height }) += dividers;
        add_insets_dim(d, self.component.insets())
    }
    fn do_layout(&self) {
        self.sync();
        let horizontal = self.is_horizontal();
        let r = self.component.local_bounds().inset(self.component.insets());
        let divider_size = scale(self.divider_size());
        let list: Vec<(Component, bool)> = self.data.panes.borrow().iter().map(|p| (p.component, p.component.is_visible())).collect();
        let shown = list.iter().filter(|p| p.1).count() as i32;
        let available = ((if horizontal { r.width } else { r.height }) - (shown - 1).max(0) * divider_size).max(0);
        self.calculate_sizes(available);
        let mut pos = if horizontal { r.x } else { r.y };
        let bounds = |pos, size| if horizontal { Rectangle::new(pos, r.y, size, r.height) } else { Rectangle::new(r.x, pos, r.width, size) };
        let mut any = false;
        for (i, (c, visible)) in list.into_iter().enumerate() {
            if i > 0 {
                let d = self.data.dividers.borrow()[i - 1];
                let show = visible && any;
                if d.is_visible() != show {
                    d.with_mut(|d| d.visible = show);
                }
                if show {
                    d.set_bounds(bounds(pos, divider_size));
                    pos += divider_size;
                }
            }
            if visible {
                any = true;
                let p = &self.data.panes.borrow()[i];
                let size = if p.collapsed { 0 } else { p.size.unwrap_or(0) };
                c.set_bounds(bounds(pos, size));
                pos += size;
            }
        }
    }
    fn calculate_sizes(&self, available: i32) {
        let d = &self.data;
        let horizontal = self.is_horizontal();
        let mut panes = d.panes.borrow_mut();
        let list: Vec<usize> = (0..panes.len()).filter(|i| panes[*i].component.is_visible() && !panes[*i].collapsed).collect();
        if d.proportional.get() && d.even.get() && d.proportions.borrow().is_none() && !panes.is_empty() {
            *d.proportions.borrow_mut() = Some(vec![1.0 / panes.len() as f64; panes.len()]);
        }
        if let Some(p) = d.proportions.borrow().as_ref().filter(|_| d.proportional.get()) {
            let sum: f64 = list.iter().map(|i| p[*i]).sum();
            let mut rest = available;
            for (n, i) in list.iter().enumerate() {
                let share = if sum > 0.0 { p[*i] / sum } else { 1.0 / list.len() as f64 };
                let size = if n == list.len() - 1 { rest } else { ((available as f64 * share).round() as i32).min(rest) };
                panes[*i].size = Some(size);
                rest -= size;
            }
            return;
        }
        let current: i32 = list.iter().map(|i| panes[*i].size.unwrap_or(-1)).sum();
        if current == available && list.iter().all(|i| panes[*i].size.is_some()) {
            return;
        }
        let items: Vec<Item> = list
            .iter()
            .map(|i| {
                let v = item(panes[*i].component, horizontal);
                Item { preferred: panes[*i].size.unwrap_or(v.preferred), ..v }
            })
            .collect();
        for (i, size) in list.into_iter().zip(distribute(&items, available)) {
            panes[i].size = Some(size.max(0));
        }
    }
}

impl LayoutManager for Layout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        JideSplitPane::of(p).map(|p| p.size(Component::preferred_size)).unwrap_or_default()
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        JideSplitPane::of(p).map(|p| p.size(Component::minimum_size)).unwrap_or_default()
    }
    fn layout_container(&self, p: Component) {
        if let Some(p) = JideSplitPane::of(p) {
            p.do_layout();
        }
    }
}
