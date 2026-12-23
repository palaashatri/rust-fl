//! Split panes (port of `FlatSplitPaneUI` and the layout and divider of `BasicSplitPaneUI`).

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::laf::client_properties::{SPLIT_PANE_EXPANDABLE_SIDE, SPLIT_PANE_EXPANDABLE_SIDE_LEFT, SPLIT_PANE_EXPANDABLE_SIDE_RIGHT};
use crate::laf::input_maps;
use crate::ui::component::{Component, Cursor, Kind};
use crate::ui::event::{Event, KeyEventKind, MouseEvent, MouseEventKind};
use crate::ui::flat::arrow_button::{with_arrow, ArrowStyle, FlatArrowButtonUI};
use crate::ui::flat_ui_utils::{self as fuu, EAST, NORTH, SOUTH, WEST};
use crate::ui::styles::FlatSplitPaneUIStyle;
use crate::ui::styling::StyleFields;
use crate::ui::{focus, install_border, install_colors_and_font, install_opaque, with_ui, ComponentUI};
use crate::util::geom::{Dimension, Rectangle};
use crate::util::ui_scale::scale;

/// Distance (in pixels) that the divider is moved with the keyboard.
const KEYBOARD_DIVIDER_MOVE_OFFSET: i32 = 3;

/// Indices of the sizes.
const LEFT: usize = 0;
const RIGHT: usize = 1;
const DIVIDER: usize = 2;

/// State while the divider is dragged (`BasicSplitPaneDivider.DragController`).
#[derive(Clone, Copy)]
struct Drag {
    offset: i32,
    min: i32,
    max: i32,
}

pub struct FlatSplitPaneUI {
    pub s: FlatSplitPaneUIStyle,
    divider: Cell<Option<Component>>,
    left_button: Cell<Option<Component>>,
    right_button: Cell<Option<Component>>,

    // layout manager
    sizes: Cell<[i32; 3]>,
    last_size: Cell<i32>,
    do_reset: Cell<bool>,
    location_is_set: Cell<bool>,
    ignore_location_change: Cell<bool>,
    painted: Cell<bool>,
    /// Whether a collapsed component stays collapsed if the split pane is resized.
    keep_hidden: Cell<bool>,

    keyboard_resize: Cell<bool>,
    drag: Cell<Option<Drag>>,
    last_drag_location: Cell<i32>,
    hover: Cell<bool>,
}

/// Paints the divider and handles its events; the state is stored in [`FlatSplitPaneUI`].
struct DividerUI;

/// Size of the divider in pixels.
pub(crate) fn divider_size(c: Component) -> i32 {
    scale(c.prop_int("dividerSize"))
}

/// Invoked if the divider location was set (`BasicSplitPaneUI.setDividerLocation()`).
pub(crate) fn divider_location_changed(c: Component, location: i32) {
    with_ui::<FlatSplitPaneUI, _>(c, |ui| {
        if ui.ignore_location_change.replace(false) {
            return;
        }
        ui.location_is_set.set(true);
        if ui.keep_hidden.get() && !ui.is_collapsed_location(c, location) {
            ui.keep_hidden.set(false);
        }
        c.revalidate();
        c.repaint();
    });
}

pub(crate) fn reset_to_preferred_sizes(c: Component) {
    with_ui::<FlatSplitPaneUI, _>(c, |ui| ui.do_reset.set(true));
    c.revalidate();
    c.repaint();
}

impl FlatSplitPaneUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatSplitPaneUI {
        FlatSplitPaneUI {
            s: FlatSplitPaneUIStyle::new(),
            divider: Cell::new(None),
            left_button: Cell::new(None),
            right_button: Cell::new(None),
            sizes: Cell::new([0; 3]),
            last_size: Cell::new(0),
            do_reset: Cell::new(false),
            location_is_set: Cell::new(false),
            ignore_location_change: Cell::new(false),
            painted: Cell::new(false),
            keep_hidden: Cell::new(false),
            keyboard_resize: Cell::new(false),
            drag: Cell::new(None),
            last_drag_location: Cell::new(-1),
            hover: Cell::new(false),
        }
    }

    /// The divider component of a split pane.
    pub fn divider(&self) -> Option<Component> {
        self.divider.get()
    }
    /// The buttons that collapse or expand the left and right component.
    pub fn one_touch_buttons(&self) -> Option<(Component, Component)> {
        self.left_button.get().zip(self.right_button.get())
    }

    //---- divider location ----

    /// Location of the divider component.
    fn location(&self, c: Component) -> i32 {
        self.divider.get().map_or(0, |d| primary(c, d.location().x, d.location().y))
    }
    fn is_left_collapsed(&self, c: Component) -> bool {
        c.divider_location() == start(c)
    }
    fn is_right_collapsed(&self, c: Component) -> bool {
        c.divider_location() == self.end_location(c)
    }
    /// Location of the divider if the right component is collapsed.
    fn end_location(&self, c: Component) -> i32 {
        let i = c.insets();
        primary(c, c.width() - i.right, c.height() - i.bottom) - divider_size(c)
    }
    fn is_collapsed_location(&self, c: Component, location: i32) -> bool {
        location == start(c) || location == primary(c, c.width(), c.height()) - divider_size(c) - start(c)
    }
    fn min_location(&self, c: Component) -> i32 {
        c.left_component().filter(|l| l.is_visible()).map_or(0, |l| size_of(c, l.minimum_size()) + start(c))
    }
    fn max_location(&self, c: Component) -> i32 {
        let max = c.right_component().map_or(0, |r| self.end_location(c) - if r.is_visible() { size_of(c, r.minimum_size()) } else { 0 });
        max.max(self.min_location(c))
    }

    //---- layout (`BasicHorizontalLayoutManager` and `BasicVerticalLayoutManager`) ----

    fn components(&self, c: Component) -> [Option<Component>; 3] {
        [c.left_component(), c.right_component(), self.divider.get()].map(|x| x.filter(|x| x.is_visible()))
    }

    fn layout_size(&self, c: Component, f: impl Fn(Component) -> Dimension) -> Dimension {
        let (mut p, mut s) = (0, 0);
        for ch in [c.left_component(), c.right_component(), self.divider.get()].into_iter().flatten() {
            let d = f(ch);
            p += size_of(c, d);
            s = s.max(if c.is_horizontal_split() { d.height } else { d.width });
        }
        let d = if c.is_horizontal_split() { Dimension::new(p, s) } else { Dimension::new(s, p) };
        fuu::add_insets_dim(d, c.insets())
    }

    fn do_layout(&self, c: Component) {
        let insets = c.insets();
        if c.width() <= 0 || c.height() <= 0 {
            self.last_size.set(0);
            return;
        }
        let location = c.divider_location();
        let available = primary(c, c.width() - insets.width(), c.height() - insets.height());
        let offset = start(c);
        let divider_size = divider_size(c);
        let last = self.last_size.get();
        let mut sizes = self.sizes.get();
        if self.do_reset.get() && !self.location_is_set.get() || location < 0 {
            self.reset_sizes(c, available, &mut sizes);
        } else if last <= 0 || available == last || !self.painted.get() || divider_size != sizes[DIVIDER] {
            sizes[DIVIDER] = divider_size;
            // set divider location
            let [l, r, _] = self.components(c);
            let max = available - divider_size;
            let left = (location - offset).min(max).max(0);
            match (l, r) {
                (Some(_), Some(_)) => (sizes[LEFT], sizes[RIGHT]) = (left, max - left),
                (Some(_), None) => (sizes[LEFT], sizes[RIGHT]) = (max, 0),
                (None, Some(_)) => (sizes[LEFT], sizes[RIGHT]) = (0, max),
                _ => {}
            }
        } else {
            self.distribute_space(c, available - last, self.keep_hidden.get(), &mut sizes);
        }
        self.do_reset.set(false);
        self.location_is_set.set(false);
        self.last_size.set(available);
        self.sizes.set(sizes);

        // set the bounds of each component
        let mut next = offset;
        let comps = self.components(c);
        for i in [LEFT, DIVIDER, RIGHT] {
            if let Some(ch) = comps[i] {
                if c.is_horizontal_split() {
                    ch.set_bounds_xywh(next, insets.top, sizes[i], c.height() - insets.height());
                } else {
                    ch.set_bounds_xywh(insets.left, next, c.width() - insets.width(), sizes[i]);
                }
                next += sizes[i];
            }
        }
        if self.painted.get() {
            let new = self.location(c);
            if new != location - offset {
                self.store_location(c, new);
            }
        }
        self.layout_divider(c);
    }

    /// Updates the property without doing a layout.
    fn store_location(&self, c: Component, location: i32) {
        let last = c.prop_int("lastDividerLocation");
        self.ignore_location_change.set(true);
        c.set_divider_location(location);
        self.ignore_location_change.set(false);
        c.set_prop("lastDividerLocation", last);
    }

    fn reset_sizes(&self, c: Component, available: i32, sizes: &mut [i32; 3]) {
        let comps = self.components(c);
        let get = |f: &dyn Fn(Component) -> Dimension| comps.map(|x| x.map_or(-1, |x| size_of(c, f(x))));
        let total = |v: &[i32; 3]| v.iter().filter(|s| **s != -1).sum::<i32>();
        let mut v = get(&|x| x.preferred_size());
        if total(&v) > available {
            v = get(&|x| x.minimum_size());
        }
        *sizes = v;
        self.distribute_space(c, available - total(&v), false, sizes);
    }

    /// Distributes additional (or missing) space between the components.
    fn distribute_space(&self, c: Component, space: i32, keep_hidden: bool, sizes: &mut [i32; 3]) {
        let [l, r, _] = self.components(c);
        let is_empty = |x: Option<Component>| x.is_some_and(|x| size_of(c, x.size()) == 0);
        let (mut l_valid, mut r_valid) = (l.is_some(), r.is_some());
        if keep_hidden {
            if is_empty(l) {
                // if both are hidden, force them both to be valid
                l_valid = r_valid && is_empty(r);
            } else if is_empty(r) {
                r_valid = false;
            }
        }
        match (l.filter(|_| l_valid), r.filter(|_| r_valid)) {
            (Some(l), Some(r)) => {
                let weight = (c.prop("resizeWeight").as_float().unwrap_or(0.0) as f64 * 1e6).round() / 1e6;
                let l_extra = (weight * space as f64) as i32;
                sizes[LEFT] += l_extra;
                sizes[RIGHT] += space - l_extra;
                let (l_min, r_min) = (size_of(c, l.minimum_size()), size_of(c, r.minimum_size()));
                match (sizes[LEFT] >= l_min, sizes[RIGHT] >= r_min) {
                    (false, false) => {
                        if sizes[LEFT] < 0 {
                            sizes[RIGHT] += sizes[LEFT];
                            sizes[LEFT] = 0;
                        } else if sizes[RIGHT] < 0 {
                            sizes[LEFT] += sizes[RIGHT];
                            sizes[RIGHT] = 0;
                        }
                    }
                    (false, true) => take_space(sizes, LEFT, RIGHT, l_min, r_min),
                    (true, false) => take_space(sizes, RIGHT, LEFT, r_min, l_min),
                    _ => {}
                }
                sizes[LEFT] = sizes[LEFT].max(0);
                sizes[RIGHT] = sizes[RIGHT].max(0);
            }
            (Some(_), None) => sizes[LEFT] = (sizes[LEFT] + space).max(0),
            (None, Some(_)) => sizes[RIGHT] = (sizes[RIGHT] + space).max(0),
            _ => {}
        }
    }

    //---- divider ----

    /// `BasicSplitPaneDivider.oneTouchExpandableChanged()`
    fn update_one_touch_buttons(&self, c: Component) {
        let Some(divider) = self.divider.get() else { return };
        if c.prop_bool("oneTouchExpandable") && self.left_button.get().is_none() {
            for left in [true, false] {
                let b = FlatArrowButtonUI::new(self.button_direction(c, left), self.arrow_style()).into_component();
                b.set_cursor(Cursor::Default);
                b.on_action(move |_| {
                    if c.is_alive() {
                        with_ui::<Self, _>(c, |ui| ui.one_touch(c, left));
                    }
                });
                divider.add(b);
                if left { &self.left_button } else { &self.right_button }.set(Some(b));
            }
        }
        c.revalidate();
    }
    fn arrow_style(&self) -> ArrowStyle {
        ArrowStyle {
            arrow_type: self.s.arrow_type.get(),
            foreground: self.s.one_touch_arrow_color.get(),
            disabled_foreground: None,
            hover_foreground: self.s.one_touch_hover_arrow_color.get(),
            hover_background: None,
            pressed_foreground: self.s.one_touch_pressed_arrow_color.get(),
            pressed_background: None,
        }
    }
    fn button_direction(&self, c: Component, left: bool) -> i32 {
        match (c.is_horizontal_split(), left) {
            (false, true) => NORTH,
            (false, false) => SOUTH,
            (true, true) => WEST,
            (true, false) => EAST,
        }
    }

    /// Collapses a side, or expands the collapsed other side
    /// (`BasicSplitPaneDivider.OneTouchActionHandler`).
    fn one_touch(&self, c: Component, to_minimum: bool) {
        let (location, first) = (self.location(c), start(c));
        let last = c.prop_int("lastDividerLocation");
        let is_other_collapsed = if to_minimum { location >= self.end_location(c) } else { location == first };
        let new = if is_other_collapsed {
            last.min(self.max_location(c))
        } else if to_minimum {
            first
        } else {
            primary(c, c.width(), c.height()) - divider_size(c) - first
        };
        self.keep_hidden.set(!is_other_collapsed);
        if location != new {
            c.set_divider_location(new);
            c.set_prop("lastDividerLocation", location);
        }
    }

    fn is_buttons_centered(&self, c: Component) -> bool {
        self.s.one_touch_buttons_placement.get().as_deref() == Some("center") && c.prop_bool("oneTouchExpandable") && self.left_button.get().is_some()
    }

    /// Lays out the one touch buttons (`FlatDividerLayout`).
    fn layout_divider(&self, c: Component) {
        let (Some(d), Some((left, right))) = (self.divider.get(), self.one_touch_buttons()) else { return };
        if !c.prop_bool("oneTouchExpandable") {
            left.set_bounds_xywh(-5, -5, 1, 1);
            right.set_bounds_xywh(-5, -5, 1, 1);
            return;
        }
        let touch_size = ui_manager::get_int_or("SplitPane.oneTouchButtonSize", 6);
        let touch_offset = ui_manager::get_int_or("SplitPane.oneTouchButtonOffset", 2);
        let is_centered = ui_manager::get("SplitPane.centerOneTouchButtons").as_bool().unwrap_or(true);
        // along the divider and across the divider
        let vertical = !c.is_horizontal_split();
        let i = d.insets();
        let (thickness, start, inset, both) = if vertical { (d.height(), i.left, i.top, i.top + i.bottom) } else { (d.width(), i.top, i.left, i.left + i.right) };
        let block = (thickness - both).max(0).min(touch_size);
        let (start, across) = if is_centered { (start, (thickness - block) / 2) } else { (0, inset) };
        // increase side of buttons, which makes them easier to hit by the user
        // and avoids cut arrows at small divider sizes
        let extra = scale(4);
        let len = block * 2 + extra;
        let leading_gap = start + touch_offset;

        // hide buttons if not applicable
        let (left_collapsed, right_collapsed) = (self.is_left_collapsed(c), self.is_right_collapsed(c));
        if left_collapsed || right_collapsed {
            left.set_visible(!left_collapsed);
            right.set_visible(!right_collapsed);
        } else {
            let side = c.client_property_str(SPLIT_PANE_EXPANDABLE_SIDE);
            left.set_visible(side.as_deref() != Some(SPLIT_PANE_EXPANDABLE_SIDE_LEFT));
            right.set_visible(side.as_deref() != Some(SPLIT_PANE_EXPANDABLE_SIDE_RIGHT));
        }

        // move buttons to center or trailing side
        let placement = self.s.one_touch_buttons_placement.get();
        let center = placement.as_deref() == Some("center");
        let trailing = (placement.as_deref() == Some("trailing")) != (vertical && !c.is_left_to_right() && !center);
        let buttons_len = [left, right].into_iter().filter(|b| b.is_visible()).count() as i32 * len;
        let divider_len = if vertical { d.width() } else { d.height() };
        let mut pos = if center {
            (divider_len - buttons_len) / 2
        } else if trailing {
            divider_len - buttons_len - leading_gap
        } else {
            leading_gap
        };
        for b in [left, right] {
            b.set_bounds(if vertical { Rectangle::new(pos, across, len, block) } else { Rectangle::new(across, pos, block, len) });
            if b.is_visible() {
                pos += len;
            }
        }
    }

    fn paint_divider(&self, g: &mut Graphics2D, c: Component, d: Component) {
        let color = if c.prop_bool("continuousLayout") && self.drag.get().is_some() {
            self.s.pressed_color.get()
        } else if self.hover.get() && self.drag.get().is_none() {
            self.s.hover_color.get()
        } else {
            None
        };
        if let Some(col) = fuu::derive_color(color.as_ref(), c.background()) {
            g.set_color(col);
            g.fill_rect(0, 0, d.width(), d.height());
        }
    }

    fn paint_style(&self, g: &mut Graphics2D, c: Component, r: Rectangle) {
        if self.s.style.get().as_deref() == Some("plain") || self.is_buttons_centered(c) {
            return;
        }
        let Some(col) = self.s.grip_color.color() else { return };
        let old = fuu::set_rendering_hints(g);
        g.set_color(col);
        fuu::paint_grip(g, r.x, r.y, r.width, r.height, !c.is_horizontal_split(), self.s.grip_dot_count.get(), self.s.grip_dot_size.get(), self.s.grip_gap.get(), true);
        fuu::reset_rendering_hints(g, old);
    }

    fn repaint_divider(&self) {
        if self.s.hover_color.is_some() || self.s.pressed_color.is_some() {
            if let Some(d) = self.divider.get() {
                d.repaint();
            }
        }
    }

    //---- mouse ----

    fn divider_mouse(&self, c: Component, d: Component, e: &MouseEvent) -> bool {
        match e.kind {
            MouseEventKind::Entered | MouseEventKind::Exited => {
                self.hover.set(e.kind == MouseEventKind::Entered);
                self.repaint_divider();
                false
            }
            MouseEventKind::Pressed => {
                if self.drag.get().is_none() && c.is_enabled() {
                    self.start_drag(c, d, primary(c, e.x, e.y));
                }
                true
            }
            MouseEventKind::Dragged => {
                if let Some(drag) = self.drag.get() {
                    self.drag_to(c, drag_location(c, d, drag, e));
                }
                true
            }
            MouseEventKind::Released => {
                if let Some(drag) = self.drag.take() {
                    let location = drag_location(c, d, drag, e);
                    self.drag_to(c, location);
                    self.last_drag_location.set(-1);
                    if !c.prop_bool("continuousLayout") {
                        c.set_divider_location(location);
                    }
                    self.repaint_divider();
                }
                true
            }
            _ => false,
        }
    }
    fn start_drag(&self, c: Component, d: Component, offset: i32) {
        let (Some(l), Some(r)) = (c.left_component(), c.right_component()) else { return };
        if offset < -1 || offset >= primary(c, d.width(), d.height()) {
            return;
        }
        let min = if l.is_visible() { size_of(c, l.minimum_size()) + start(c) } else { 0 };
        let max = (self.end_location(c) - if r.is_visible() { size_of(c, r.minimum_size()) } else { 0 }).max(0);
        // not draggable if there is no space
        if max > 0 && max >= min {
            self.drag.set(Some(Drag { offset, min, max }));
            self.repaint_divider();
            self.drag_to(c, self.location(c).clamp(min, max));
        }
    }
    fn drag_to(&self, c: Component, location: i32) {
        if self.last_drag_location.replace(location) == location {
            return;
        }
        if c.prop_bool("continuousLayout") {
            c.set_divider_location(location);
        } else {
            c.repaint();
        }
    }

    //---- keyboard ----

    fn perform_action(&self, c: Component, action: &str) -> bool {
        match action {
            "negativeIncrement" | "positiveIncrement" | "selectMin" | "selectMax" => {
                if !self.keyboard_resize.get() {
                    return false;
                }
                let i = c.insets();
                c.set_divider_location(match action {
                    "negativeIncrement" => (self.location(c) - KEYBOARD_DIVIDER_MOVE_OFFSET).max(0),
                    "positiveIncrement" => self.location(c) + KEYBOARD_DIVIDER_MOVE_OFFSET,
                    "selectMin" => 0,
                    _ => primary(c, c.width() - i.right, c.height() - i.bottom),
                });
            }
            "startResize" => {
                let target = if self.keyboard_resize.get() { c.ancestor_of_kind(Kind::SplitPane) } else { Some(c) };
                if let Some(t) = target {
                    t.request_focus();
                }
            }
            "toggleFocus" => {
                let Some(f) = focus::focus_owner() else { return true };
                if let Some(n) = next_side(c, f) {
                    let is_same_side = |s: Option<Component>| s.is_some_and(|s| is_descending_from(f, s) && is_descending_from(n, s));
                    if !is_same_side(c.left_component()) && !is_same_side(c.right_component()) {
                        n.request_focus();
                    }
                }
            }
            "focusOutForward" | "focusOutBackward" => {
                let cycle = focus::focus_cycle(c.root());
                let inside = |x: &Component| is_descending_from(*x, c);
                let (Some(first), Some(last)) = (cycle.iter().position(inside), cycle.iter().rposition(inside)) else { return true };
                let n = cycle.len();
                let next = cycle[if action == "focusOutForward" { (last + 1) % n } else { (first + n - 1) % n }];
                if !is_descending_from(next, c) {
                    next.request_focus();
                }
            }
            _ => return false,
        }
        true
    }
}

/// Takes space from a component to reach the minimum size of the other one.
fn take_space(sizes: &mut [i32; 3], small: usize, large: usize, small_min: i32, large_min: i32) {
    let missing = small_min - sizes[small];
    if sizes[large] - missing < large_min {
        // both below minimum, just make sure that both sizes are positive
        if sizes[small] < 0 {
            sizes[large] += sizes[small];
            sizes[small] = 0;
        }
    } else {
        sizes[large] -= missing;
        sizes[small] = small_min;
    }
}

/// Chooses the value for the axis along which the components are split.
fn primary(c: Component, horizontal: i32, vertical: i32) -> i32 {
    if c.is_horizontal_split() {
        horizontal
    } else {
        vertical
    }
}
fn size_of(c: Component, d: Dimension) -> i32 {
    primary(c, d.width, d.height)
}
/// Left or top inset.
fn start(c: Component) -> i32 {
    let i = c.insets();
    primary(c, i.left, i.top)
}
fn drag_location(c: Component, d: Component, drag: Drag, e: &MouseEvent) -> i32 {
    (primary(c, e.x + d.x(), e.y + d.y()) - drag.offset).max(drag.min).min(drag.max)
}

fn is_descending_from(c: Component, ancestor: Component) -> bool {
    c == ancestor || ancestor.is_ancestor_of(c)
}
fn next_side(c: Component, focus: Component) -> Option<Component> {
    let (l, r) = (c.left_component(), c.right_component());
    let mut next = None;
    if l.is_some_and(|l| is_descending_from(focus, l)) {
        next = r.and_then(first_focusable);
    } else if r.is_some_and(|r| is_descending_from(focus, r)) {
        next = l.and_then(first_focusable);
    }
    next.or_else(|| match c.ancestor_of_kind(Kind::SplitPane) {
        Some(p) => next_side(p, focus),
        None => l.and_then(first_focusable).or_else(|| r.and_then(first_focusable)),
    })
}
fn first_focusable(c: Component) -> Option<Component> {
    focus::focus_cycle(c).first().copied()
}

impl ComponentUI for FlatSplitPaneUI {
    fn is_title_bar_caption_at(&self, _c: Component, _x: i32, _y: i32) -> Option<Option<bool>> {
        Some(None)
    }
    fn install_ui(&self, c: Component) {
        install_border(c, "SplitPane.");
        install_colors_and_font(c, "SplitPane.");
        install_opaque(c, true);
        c.install_prop("dividerSize", ui_manager::get_int_or("SplitPane.dividerSize", 10));
        let d = Component::new_raw(Kind::SplitPaneDivider);
        d.set_ui(Some(Rc::new(DividerUI)));
        c.add(d);
        self.divider.set(Some(d));
        self.update_cursor(c);
        self.update_one_touch_buttons(c);
    }
    fn uninstall_ui(&self, _c: Component) {
        for x in [self.left_button.take(), self.right_button.take(), self.divider.take()].into_iter().flatten().filter(|x| x.is_alive()) {
            x.dispose();
        }
    }

    fn paint(&self, _g: &mut Graphics2D, c: Component) {
        if !self.painted.replace(true) && c.divider_location() < 0 {
            self.ignore_location_change.set(true);
            c.set_divider_location(self.location(c));
            self.ignore_location_change.set(false);
        }
    }
    fn paint_overlay(&self, g: &mut Graphics2D, c: Component) {
        // paint drag divider if layout is not continuous
        let location = self.last_drag_location.get();
        if location == -1 || c.prop_bool("continuousLayout") {
            return;
        }
        let size = divider_size(c);
        let r = if c.is_horizontal_split() { Rectangle::new(location, 0, size, c.height()) } else { Rectangle::new(0, location, c.width(), size) };
        if let Some(col) = fuu::derive_color(self.s.dragging_color.get().as_ref(), c.background()) {
            g.set_color(col);
            g.fill_rect(r.x, r.y, r.width, r.height);
        }
        self.paint_style(g, c, r);
    }

    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        Some(self.layout_size(c, |x| x.preferred_size()))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        Some(self.layout_size(c, |x| x.minimum_size()))
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i32::MAX, i32::MAX))
    }
    fn layout(&self, c: Component) -> bool {
        self.do_layout(c);
        true
    }

    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            "orientation" => {
                for (b, left) in [(self.left_button.get(), true), (self.right_button.get(), false)] {
                    if let Some(b) = b {
                        with_arrow(b, |u| u.direction.set(self.button_direction(c, left)));
                    }
                }
                self.update_cursor(c);
                self.last_size.set(0);
                self.sizes.set([0; 3]);
            }
            "oneTouchExpandable" => self.update_one_touch_buttons(c),
            "dividerLocation" => self.layout_divider(c),
            "continuousLayout" => self.last_drag_location.set(-1),
            SPLIT_PANE_EXPANDABLE_SIDE | "componentOrientation" | "enabled" => {
                self.update_cursor(c);
                c.revalidate();
                c.repaint();
            }
            _ => {}
        }
    }

    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        self.perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Focus(f) => {
                self.keyboard_resize.set(f.gained);
                c.repaint();
                false
            }
            Event::Key(k) if k.kind == KeyEventKind::Pressed => {
                input_maps::lookup_action("SplitPane.ancestorInputMap", &k.key_stroke()).is_some_and(|a| self.perform_action(c, &a))
            }
            _ => false,
        }
    }

    //---- styling ----

    fn style_type(&self, _c: Component) -> Option<String> {
        Some("SplitPane".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn style_applied(&self, c: Component) {
        for b in [self.left_button.get(), self.right_button.get()].into_iter().flatten() {
            with_arrow(b, |u| *u.style.borrow_mut() = self.arrow_style());
        }
        c.revalidate();
        c.repaint();
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl FlatSplitPaneUI {
    fn update_cursor(&self, c: Component) {
        if let Some(d) = self.divider.get() {
            d.set_cursor(match (c.is_enabled(), c.is_horizontal_split()) {
                (false, _) => Cursor::Default,
                (true, true) => Cursor::ResizeE,
                (true, false) => Cursor::ResizeS,
            });
        }
    }
}

impl DividerUI {
    fn with<R>(d: Component, f: impl FnOnce(&FlatSplitPaneUI, Component) -> R) -> Option<R> {
        let c = d.parent()?;
        with_ui::<FlatSplitPaneUI, _>(c, |ui| f(ui, c))
    }
}

impl ComponentUI for DividerUI {
    fn update(&self, g: &mut Graphics2D, d: Component) {
        self.paint(g, d);
    }
    fn paint(&self, g: &mut Graphics2D, d: Component) {
        Self::with(d, |ui, c| ui.paint_divider(g, c, d));
    }
    fn paint_overlay(&self, g: &mut Graphics2D, d: Component) {
        Self::with(d, |ui, c| ui.paint_style(g, c, d.local_bounds()));
    }
    fn preferred_size(&self, d: Component) -> Option<Dimension> {
        Self::with(d, |_, c| {
            let size = divider_size(c);
            if c.is_horizontal_split() {
                Dimension::new(size, 1)
            } else {
                Dimension::new(1, size)
            }
        })
    }
    fn layout(&self, d: Component) -> bool {
        Self::with(d, |ui, c| ui.layout_divider(c));
        true
    }
    fn handle_event(&self, d: Component, e: &Event) -> bool {
        match e {
            Event::Mouse(m) => Self::with(d, |ui, c| ui.divider_mouse(c, d, m)).unwrap_or(false),
            _ => false,
        }
    }
    /// Tool tip texts of the one touch buttons.
    fn tooltip_text(&self, d: Component, x: i32, y: i32) -> Option<String> {
        Self::with(d, |ui, c| {
            let (left, right) = ui.one_touch_buttons()?;
            let hit = |b: Component| b.is_visible() && b.bounds().contains(x, y);
            let is_left = hit(left);
            if !is_left && !hit(right) {
                return None;
            }
            let other_collapsed = if is_left { ui.is_right_collapsed(c) } else { ui.is_left_collapsed(c) };
            let key = match (c.is_horizontal_split(), is_left, other_collapsed) {
                (false, true, true) => "SplitPaneDivider.expandBottomToolTipText",
                (false, true, false) => "SplitPaneDivider.collapseTopToolTipText",
                (false, false, true) => "SplitPaneDivider.expandTopToolTipText",
                (false, false, false) => "SplitPaneDivider.collapseBottomToolTipText",
                (true, true, true) => "SplitPaneDivider.expandRightToolTipText",
                (true, true, false) => "SplitPaneDivider.collapseLeftToolTipText",
                (true, false, true) => "SplitPaneDivider.expandLeftToolTipText",
                (true, false, false) => "SplitPaneDivider.collapseRightToolTipText",
            };
            // get text from client property, or use default
            c.client_property_str(key).or_else(|| ui_manager::get_string(key))
        })
        .flatten()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
