//! Layout managers (`JideBoxLayout`, `JideBorderLayout`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::swing::constants::{HORIZONTAL, VERTICAL};
use flatlaf::swing::layout::{CENTER, EAST, LINE_END, LINE_START, NORTH, PAGE_END, PAGE_START, SOUTH, WEST};
use flatlaf::ui::flat_ui_utils::add_insets_dim;
use flatlaf::ui::LayoutManager;
use flatlaf::{Component, Dimension, Rectangle};

/// Constraint for components that always have their preferred size.
pub const FIX: &str = "fix";
/// Constraint for components that share the available space (default).
pub const FLEXIBLE: &str = "flexible";
/// Constraint for the component that gets the remaining space. Only the first one does.
pub const VARY: &str = "vary";

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Stretch {
    Fix,
    Flexible,
    Vary,
}

/// A component to arrange in a row or column.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Item {
    pub preferred: i32,
    pub minimum: i32,
    pub stretch: Stretch,
}

pub(crate) fn stretch(c: Component) -> Stretch {
    match c.layout_constraints().as_ref().and_then(|v| v.as_str()) {
        Some(FIX) => Stretch::Fix,
        Some(VARY) => Stretch::Vary,
        _ => Stretch::Flexible,
    }
}
fn along(d: Dimension, horizontal: bool) -> i32 {
    if horizontal { d.width } else { d.height }
}
pub(crate) fn item(c: Component, horizontal: bool) -> Item {
    Item { preferred: along(c.preferred_size(), horizontal), minimum: along(c.minimum_size(), horizontal), stretch: stretch(c) }
}

/// Distributes the available space.
pub(crate) fn distribute(items: &[Item], available: i32) -> Vec<i32> {
    let vary = items.iter().position(|i| i.stretch == Stretch::Vary);
    let mut sizes: Vec<i32> = items.iter().map(|i| if i.stretch == Stretch::Vary { i.minimum } else { i.preferred }).collect();
    let extra = available - sizes.iter().sum::<i32>();
    if let Some(v) = vary.filter(|_| extra >= 0) {
        sizes[v] += extra;
        return sizes;
    }
    let flexible: Vec<usize> = (0..items.len()).filter(|i| items[*i].stretch == Stretch::Flexible).collect();
    // grow in proportion to the preferred size; shrink in proportion to the space that can be saved
    let weight = |i: usize| if extra >= 0 { items[i].preferred } else { (items[i].preferred - items[i].minimum).max(0) };
    let total: i32 = flexible.iter().map(|i| weight(*i)).sum();
    if total <= 0 {
        return sizes;
    }
    let mut rest = extra + flexible.iter().map(|i| sizes[*i]).sum::<i32>();
    for (n, i) in flexible.iter().enumerate() {
        let last = n == flexible.len() - 1;
        let size = if last { rest } else { (sizes[*i] as f64 + extra as f64 * weight(*i) as f64 / total as f64).floor() as i32 };
        sizes[*i] = if last && vary.is_none() { size.max(items[*i].minimum) } else { size.max(0) };
        rest -= sizes[*i];
    }
    sizes
}

/// Arranges components in a row or column. The constraint of a component ([`FIX`], [`FLEXIBLE`] or
/// [`VARY`]) specifies how its size changes.
#[derive(Debug)]
pub struct JideBoxLayout {
    axis: Cell<i32>,
    gap: Cell<i32>,
}

impl JideBoxLayout {
    /// `axis`: `HORIZONTAL` or `VERTICAL`
    pub fn new(axis: i32, gap: i32) -> Rc<JideBoxLayout> {
        Rc::new(JideBoxLayout { axis: Cell::new(axis), gap: Cell::new(gap) })
    }
    pub fn horizontal(gap: i32) -> Rc<JideBoxLayout> {
        JideBoxLayout::new(HORIZONTAL, gap)
    }
    pub fn vertical(gap: i32) -> Rc<JideBoxLayout> {
        JideBoxLayout::new(VERTICAL, gap)
    }
    pub fn axis(&self) -> i32 {
        self.axis.get()
    }
    pub fn set_axis(&self, axis: i32) {
        self.axis.set(axis);
    }
    pub fn gap(&self) -> i32 {
        self.gap.get()
    }
    pub fn set_gap(&self, gap: i32) {
        self.gap.set(gap);
    }
    fn visible(p: Component) -> Vec<Component> {
        p.children().into_iter().filter(|c| c.is_visible()).collect()
    }
    fn gaps(&self, count: usize) -> i32 {
        self.gap.get() * (count as i32 - 1).max(0)
    }
    fn size(&self, p: Component, f: impl Fn(Component) -> Dimension) -> Dimension {
        let horizontal = self.axis.get() == HORIZONTAL;
        let list = JideBoxLayout::visible(p);
        let gaps = self.gaps(list.len());
        let mut d = Dimension::default();
        for s in list.into_iter().map(f) {
            d = if horizontal { Dimension::new(d.width + s.width, d.height.max(s.height)) } else { Dimension::new(d.width.max(s.width), d.height + s.height) };
        }
        *(if horizontal { &mut d.width } else { &mut d.height }) += gaps;
        add_insets_dim(d, p.insets())
    }
}

impl LayoutManager for JideBoxLayout {
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, Component::preferred_size)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        let horizontal = self.axis.get() == HORIZONTAL;
        self.size(p, |c| {
            let (min, pref) = (c.minimum_size(), c.preferred_size());
            match (stretch(c), horizontal) {
                (Stretch::Fix, true) => Dimension::new(pref.width, min.height),
                (Stretch::Fix, false) => Dimension::new(min.width, pref.height),
                _ => min,
            }
        })
    }
    fn layout_container(&self, p: Component) {
        let horizontal = self.axis.get() == HORIZONTAL;
        let r = p.local_bounds().inset(p.insets());
        let list = JideBoxLayout::visible(p);
        let items: Vec<Item> = list.iter().map(|c| item(*c, horizontal)).collect();
        let sizes = distribute(&items, along(r.size(), horizontal) - self.gaps(list.len()));
        let rtl = horizontal && !p.is_left_to_right();
        let mut pos = if horizontal { r.x } else { r.y };
        for (c, size) in list.into_iter().zip(sizes) {
            c.set_bounds(match (horizontal, rtl) {
                (true, false) => Rectangle::new(pos, r.y, size, r.height),
                (true, true) => Rectangle::new(2 * r.x + r.width - pos - size, r.y, size, r.height),
                _ => Rectangle::new(r.x, pos, r.width, size),
            });
            pos += size + self.gap.get();
        }
    }
}

/// Like a border layout, but the components at the top and at the bottom are only as wide as the
/// center.
#[derive(Clone, Copy, Debug, Default)]
pub struct JideBorderLayout {
    pub hgap: i32,
    pub vgap: i32,
}

/// Components at the top, bottom, left, right and center.
type Parts = [Option<Component>; 5];

impl JideBorderLayout {
    pub fn new(hgap: i32, vgap: i32) -> Rc<JideBorderLayout> {
        Rc::new(JideBorderLayout { hgap, vgap })
    }
    fn parts(&self, p: Component) -> Parts {
        let mut parts = Parts::default();
        let ltr = p.is_left_to_right();
        for c in p.children().into_iter().filter(|c| c.is_visible()) {
            let i = match c.layout_constraints().as_ref().and_then(|v| v.as_str()).unwrap_or(CENTER) {
                NORTH | PAGE_START => 0,
                SOUTH | PAGE_END => 1,
                WEST => 2,
                EAST => 3,
                LINE_START => if ltr { 2 } else { 3 },
                LINE_END => if ltr { 3 } else { 2 },
                _ => 4,
            };
            parts[i] = Some(c);
        }
        parts
    }
    fn size(&self, p: Component, f: fn(Component) -> Dimension) -> Dimension {
        let [top, bottom, left, right, center] = self.parts(p).map(|c| c.map(f));
        let mut d = center.unwrap_or_default();
        for s in [left, right].into_iter().flatten() {
            d.height = d.height.max(s.height);
        }
        for s in [top, bottom].into_iter().flatten() {
            d = Dimension::new(d.width.max(s.width), d.height + s.height + self.vgap);
        }
        for s in [left, right].into_iter().flatten() {
            d.width += s.width + self.hgap;
        }
        add_insets_dim(d, p.insets())
    }
}

impl LayoutManager for JideBorderLayout {
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, Component::preferred_size)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, Component::minimum_size)
    }
    fn layout_container(&self, p: Component) {
        let r = p.local_bounds().inset(p.insets());
        let [top, bottom, left, right, center] = self.parts(p);
        let size = |c: Option<Component>| c.map(|c| c.preferred_size()).unwrap_or_default();
        let space = |v: i32, c: Option<Component>, gap: i32| if c.is_some() { v + gap } else { 0 };
        let (w, e) = (space(size(left).width, left, self.hgap), space(size(right).width, right, self.hgap));
        let (n, s) = (space(size(top).height, top, self.vgap), space(size(bottom).height, bottom, self.vgap));
        let inner = Rectangle::new(r.x + w, r.y + n, r.width - w - e, r.height - n - s);
        let set = |c: Option<Component>, x, y, w, h| c.into_iter().for_each(|c| c.set_bounds_xywh(x, y, w, h));
        set(top, inner.x, r.y, inner.width, n - self.vgap);
        set(bottom, inner.x, inner.y + inner.height + self.vgap, inner.width, s - self.vgap);
        set(left, r.x, inner.y, w - self.hgap, inner.height);
        set(right, inner.x + inner.width + self.hgap, inner.y, e - self.hgap, inner.height);
        set(center, inner.x, inner.y, inner.width, inner.height);
    }
}
