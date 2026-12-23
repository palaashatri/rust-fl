//! Layout managers (`BorderLayout`, `FlowLayout`, `GridLayout`, `BoxLayout`, `CardLayout`).

use std::cell::RefCell;
use std::rc::Rc;

use crate::defaults::value::Value;
use crate::ui::component::{Component, Kind};
use crate::ui::LayoutManager;
use crate::util::geom::{Dimension, Insets, Rectangle};

/// Constraints of [`BorderLayout`].
pub const NORTH: &str = "North";
pub const SOUTH: &str = "South";
pub const EAST: &str = "East";
pub const WEST: &str = "West";
pub const CENTER: &str = "Center";
pub const LINE_START: &str = "Before";
pub const LINE_END: &str = "After";
pub const PAGE_START: &str = "First";
pub const PAGE_END: &str = "Last";

fn visible_children(p: Component) -> Vec<Component> {
    p.children().into_iter().filter(|c| c.is_visible()).collect()
}
fn add(d: Dimension, i: Insets) -> Dimension {
    Dimension::new(d.width + i.width(), d.height + i.height())
}
type SizeFn = fn(Component) -> Dimension;
const PREF: SizeFn = Component::preferred_size;
const MIN: SizeFn = Component::minimum_size;

/// `java.awt.BorderLayout`
#[derive(Clone, Copy, Debug, Default)]
pub struct BorderLayout {
    pub hgap: i32,
    pub vgap: i32,
}

struct BorderParts {
    north: Option<Component>,
    south: Option<Component>,
    west: Option<Component>,
    east: Option<Component>,
    center: Option<Component>,
}

impl BorderLayout {
    pub fn new(hgap: i32, vgap: i32) -> Rc<BorderLayout> {
        Rc::new(BorderLayout { hgap, vgap })
    }
    fn parts(&self, p: Component) -> BorderParts {
        let mut b = BorderParts { north: None, south: None, west: None, east: None, center: None };
        let ltr = p.is_left_to_right();
        for c in p.children() {
            let k = c.layout_constraints();
            let slot = match k.as_ref().and_then(|v| v.as_str()).unwrap_or(CENTER) {
                NORTH | PAGE_START => &mut b.north,
                SOUTH | PAGE_END => &mut b.south,
                WEST => &mut b.west,
                EAST => &mut b.east,
                LINE_START if ltr => &mut b.west,
                LINE_START => &mut b.east,
                LINE_END if ltr => &mut b.east,
                LINE_END => &mut b.west,
                _ => &mut b.center,
            };
            *slot = Some(c);
        }
        for s in [&mut b.north, &mut b.south, &mut b.west, &mut b.east, &mut b.center] {
            *s = s.filter(|c| c.is_visible());
        }
        b
    }
    fn size(&self, p: Component, f: SizeFn) -> Dimension {
        let b = self.parts(p);
        let mut d = Dimension::default();
        for c in [b.east, b.west].into_iter().flatten() {
            let s = f(c);
            d.width += s.width + self.hgap;
            d.height = d.height.max(s.height);
        }
        if let Some(c) = b.center {
            let s = f(c);
            d.width += s.width;
            d.height = d.height.max(s.height);
        }
        for c in [b.north, b.south].into_iter().flatten() {
            let s = f(c);
            d.width = d.width.max(s.width);
            d.height += s.height + self.vgap;
        }
        add(d, p.insets())
    }
}

impl LayoutManager for BorderLayout {
    fn maximum_layout_size(&self, _p: Component) -> Dimension {
        Dimension::new(i32::MAX, i32::MAX)
    }
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, PREF)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, MIN)
    }
    fn layout_container(&self, p: Component) {
        let b = self.parts(p);
        let i = p.insets();
        let (mut top, mut bottom, mut left, mut right) = (i.top, p.height() - i.bottom, i.left, p.width() - i.right);
        if let Some(c) = b.north {
            c.set_size(right - left, c.height());
            let h = c.preferred_size().height;
            c.set_bounds_xywh(left, top, right - left, h);
            top += h + self.vgap;
        }
        if let Some(c) = b.south {
            c.set_size(right - left, c.height());
            let h = c.preferred_size().height;
            c.set_bounds_xywh(left, bottom - h, right - left, h);
            bottom -= h + self.vgap;
        }
        if let Some(c) = b.east {
            c.set_size(c.width(), bottom - top);
            let w = c.preferred_size().width;
            c.set_bounds_xywh(right - w, top, w, bottom - top);
            right -= w + self.hgap;
        }
        if let Some(c) = b.west {
            c.set_size(c.width(), bottom - top);
            let w = c.preferred_size().width;
            c.set_bounds_xywh(left, top, w, bottom - top);
            left += w + self.hgap;
        }
        if let Some(c) = b.center {
            c.set_bounds_xywh(left, top, right - left, bottom - top);
        }
    }
}

/// Alignment of components in a [`FlowLayout`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowAlign {
    Left,
    Center,
    Right,
    Leading,
    Trailing,
}

/// `java.awt.FlowLayout`
#[derive(Clone, Copy, Debug)]
pub struct FlowLayout {
    pub align: FlowAlign,
    pub hgap: i32,
    pub vgap: i32,
}

impl Default for FlowLayout {
    fn default() -> Self {
        FlowLayout { align: FlowAlign::Center, hgap: 5, vgap: 5 }
    }
}

impl FlowLayout {
    pub fn new(align: FlowAlign, hgap: i32, vgap: i32) -> Rc<FlowLayout> {
        Rc::new(FlowLayout { align, hgap, vgap })
    }
    /// Default layout of panels (centered, gap 5).
    pub fn centered() -> Rc<FlowLayout> {
        FlowLayout::new(FlowAlign::Center, 5, 5)
    }
    fn size(&self, p: Component, f: SizeFn) -> Dimension {
        let mut d = Dimension::default();
        for (n, c) in visible_children(p).into_iter().enumerate() {
            let s = f(c);
            d.width += s.width + if n > 0 { self.hgap } else { 0 };
            d.height = d.height.max(s.height);
        }
        d.width += self.hgap * 2;
        d.height += self.vgap * 2;
        add(d, p.insets())
    }
}

impl LayoutManager for FlowLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, PREF)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, MIN)
    }
    fn layout_container(&self, p: Component) {
        let i = p.insets();
        let max = p.width() - (i.width() + self.hgap * 2);
        let ltr = p.is_left_to_right();
        let mut y = i.top + self.vgap;
        let mut row: Vec<(Component, Dimension)> = Vec::new();
        let mut x = 0;
        let place = |row: &mut Vec<(Component, Dimension)>, y: i32, x: i32| -> i32 {
            let h = row.iter().map(|r| r.1.height).max().unwrap_or(0);
            let free = max - x;
            let mut px = i.left + self.hgap;
            px += match self.align {
                FlowAlign::Left => if ltr { 0 } else { free },
                FlowAlign::Center => free / 2,
                FlowAlign::Right => if ltr { free } else { 0 },
                FlowAlign::Leading => 0,
                FlowAlign::Trailing => free,
            };
            for (c, d) in row.drain(..) {
                let cy = y + (h - d.height) / 2;
                let cx = if ltr { px } else { p.width() - px - d.width };
                c.set_bounds_xywh(cx, cy, d.width, d.height);
                px += d.width + self.hgap;
            }
            h
        };
        for c in visible_children(p) {
            let d = c.preferred_size();
            if x == 0 || x + d.width <= max {
                if x > 0 {
                    x += self.hgap;
                }
                x += d.width;
                row.push((c, d));
            } else {
                let h = place(&mut row, y, x);
                y += self.vgap + h;
                x = d.width;
                row.push((c, d));
            }
        }
        place(&mut row, y, x);
    }
}

/// `java.awt.GridLayout`
#[derive(Clone, Copy, Debug)]
pub struct GridLayout {
    pub rows: i32,
    pub cols: i32,
    pub hgap: i32,
    pub vgap: i32,
}

impl GridLayout {
    pub fn new(rows: i32, cols: i32, hgap: i32, vgap: i32) -> Rc<GridLayout> {
        Rc::new(GridLayout { rows, cols, hgap, vgap })
    }
    fn dims(&self, n: i32) -> (i32, i32) {
        if self.rows > 0 {
            (self.rows, (n + self.rows - 1) / self.rows)
        } else {
            let c = self.cols.max(1);
            ((n + c - 1) / c, c)
        }
    }
    fn size(&self, p: Component, f: SizeFn) -> Dimension {
        let ch = p.children();
        let (r, c) = self.dims(ch.len() as i32);
        let (mut w, mut h) = (0, 0);
        for x in ch {
            let d = f(x);
            w = w.max(d.width);
            h = h.max(d.height);
        }
        add(Dimension::new(c * w + (c - 1).max(0) * self.hgap, r * h + (r - 1).max(0) * self.vgap), p.insets())
    }
}

impl LayoutManager for GridLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, PREF)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, MIN)
    }
    fn layout_container(&self, p: Component) {
        let ch = p.children();
        if ch.is_empty() {
            return;
        }
        let (rows, cols) = self.dims(ch.len() as i32);
        let i = p.insets();
        let gaps_w = (cols - 1) * self.hgap;
        let gaps_h = (rows - 1) * self.vgap;
        let (w, h) = (p.width() - i.width(), p.height() - i.height());
        let (cw, chh) = ((w - gaps_w) / cols, (h - gaps_h) / rows);
        let (ex, ey) = ((w - (cw * cols + gaps_w)) / 2, (h - (chh * rows + gaps_h)) / 2);
        let ltr = p.is_left_to_right();
        for (n, c) in ch.into_iter().enumerate() {
            let (r, col) = (n as i32 / cols, n as i32 % cols);
            let x = if ltr { i.left + ex + col * (cw + self.hgap) } else { p.width() - i.right - cw - ex - col * (cw + self.hgap) };
            c.set_bounds_xywh(x, i.top + ey + r * (chh + self.vgap), cw, chh);
        }
    }
}

/// `javax.swing.BoxLayout`. Alignments are taken from the client properties
/// `alignmentX` and `alignmentY` of the children.
#[derive(Clone, Copy, Debug)]
pub struct BoxLayout {
    pub vertical: bool,
}

/// Size requirements of a component along an axis (`SizeRequirements`).
#[derive(Clone, Copy)]
struct Requirements {
    min: i32,
    pref: i32,
    max: i32,
    alignment: f32,
}

impl Requirements {
    /// Requirements for placing components side by side.
    fn tiled(v: &[Requirements]) -> Requirements {
        let sum = |f: fn(&Requirements) -> i32| v.iter().map(|r| f(r) as i64).sum::<i64>().min(i32::MAX as i64) as i32;
        Requirements { min: sum(|r| r.min), pref: sum(|r| r.pref), max: sum(|r| r.max), alignment: 0.5 }
    }
    /// Requirements for aligning components.
    fn aligned(v: &[Requirements]) -> Requirements {
        // (ascent, descent)
        let max = |f: fn(&Requirements) -> i32| {
            v.iter().fold((0, 0), |(a, d), r| {
                let ascent = (r.alignment * f(r) as f32) as i32;
                (a.max(ascent), d.max(f(r) - ascent))
            })
        };
        let total = |(a, d): (i32, i32)| (a as i64 + d as i64).min(i32::MAX as i64) as i32;
        let min = max(|r| r.min);
        let alignment = if total(min) > 0 { (min.0 as f32 / total(min) as f32).clamp(0.0, 1.0) } else { 0.0 };
        Requirements { min: total(min), pref: total(max(|r| r.pref)), max: total(max(|r| r.max)), alignment }
    }

    /// Offsets and lengths of components placed side by side.
    fn tiled_positions(v: &[Requirements], allocated: i32, forward: bool) -> Vec<(i32, i32)> {
        let sum = |f: fn(&Requirements) -> i32| v.iter().map(|r| f(r) as i64).sum::<i64>();
        let (min, pref, max, allocated64) = (sum(|r| r.min), sum(|r| r.pref), sum(|r| r.max), allocated as i64);
        let expand = allocated64 >= pref;
        let range = if expand { max - pref } else { pref - min };
        let play = (allocated64 - pref).abs().min(range) as f32;
        let factor = if range == 0 { 0.0 } else { play / range as f32 };
        let mut offset = if forward { 0 } else { allocated };
        v.iter()
            .map(|r| {
                let len = if expand { r.pref + (factor * (r.max - r.pref) as f32) as i32 } else { (r.pref as f32 - factor * (r.pref - r.min) as f32) as i32 };
                if forward {
                    offset += len;
                    (offset - len, len)
                } else {
                    let o = offset - len;
                    offset = o.max(0);
                    (o, len)
                }
            })
            .collect()
    }
    /// Offsets and lengths of aligned components.
    fn aligned_positions(v: &[Requirements], total: Requirements, allocated: i32, normal: bool) -> Vec<(i32, i32)> {
        let align = |a: f32| if normal { a } else { 1.0 - a };
        let total_ascent = (allocated as f32 * align(total.alignment)) as i32;
        let total_descent = allocated - total_ascent;
        v.iter()
            .map(|r| {
                let max_ascent = (r.max as f32 * align(r.alignment)) as i32;
                let (ascent, descent) = (total_ascent.min(max_ascent), total_descent.min(r.max - max_ascent));
                (total_ascent - ascent, ascent + descent)
            })
            .collect()
    }
}

/// `Component.getAlignmentX()` and `Component.getAlignmentY()`
fn alignment(c: Component, horizontal: bool) -> f32 {
    if let Some(a) = c.client_property(if horizontal { "alignmentX" } else { "alignmentY" }).as_float() {
        return a;
    }
    match c.kind() {
        k if horizontal && (k.is_button() || matches!(k, Kind::Label | Kind::ToolBarSeparator)) => 0.0,
        _ => match c.layout() {
            Some(l) => match (l.as_ref() as &dyn std::any::Any).downcast_ref::<BoxLayout>() {
                Some(b) => b.total(&b.requirements(c, horizontal), horizontal).alignment,
                None => 0.5,
            },
            None => 0.5,
        },
    }
}

impl BoxLayout {
    pub fn horizontal() -> Rc<BoxLayout> {
        Rc::new(BoxLayout { vertical: false })
    }
    pub fn vertical() -> Rc<BoxLayout> {
        Rc::new(BoxLayout { vertical: true })
    }
    fn requirements(&self, p: Component, horizontal: bool) -> Vec<Requirements> {
        let of = |d: Dimension| if horizontal { d.width } else { d.height };
        visible_children(p)
            .into_iter()
            .map(|c| Requirements { min: of(c.minimum_size()), pref: of(c.preferred_size()), max: of(c.maximum_size()), alignment: alignment(c, horizontal) })
            .collect()
    }
    fn total(&self, v: &[Requirements], horizontal: bool) -> Requirements {
        if horizontal == self.vertical {
            Requirements::aligned(v)
        } else {
            Requirements::tiled(v)
        }
    }
    fn size(&self, p: Component, f: fn(Requirements) -> i32) -> Dimension {
        let of = |horizontal| f(self.total(&self.requirements(p, horizontal), horizontal));
        let (d, i) = (Dimension::new(of(true), of(false)), p.insets());
        Dimension::new(d.width.saturating_add(i.width()), d.height.saturating_add(i.height()))
    }
}

impl LayoutManager for BoxLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, |r| r.pref)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, |r| r.min)
    }
    fn maximum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, |r| r.max)
    }
    fn layout_container(&self, p: Component) {
        let i = p.insets();
        let ltr = p.is_left_to_right();
        let positions = |horizontal: bool| {
            let v = self.requirements(p, horizontal);
            let allocated = if horizontal { p.width() - i.width() } else { p.height() - i.height() };
            let forward = ltr || !horizontal;
            if horizontal == self.vertical {
                Requirements::aligned_positions(&v, Requirements::aligned(&v), allocated, forward)
            } else {
                Requirements::tiled_positions(&v, allocated, forward)
            }
        };
        for ((c, (x, w)), (y, h)) in visible_children(p).into_iter().zip(positions(true)).zip(positions(false)) {
            c.set_bounds_xywh(i.left + x, i.top + y, w, h);
        }
    }
}

impl Component {
    /// Invisible component with fixed size (`Box.createRigidArea()`).
    pub fn rigid_area(w: i32, h: i32) -> Component {
        Component::filler(Dimension::new(w, h), Dimension::new(w, h), Dimension::new(w, h))
    }
    /// Invisible component that takes all free space (`Box.createGlue()`).
    pub fn glue() -> Component {
        let m = i16::MAX as i32;
        Component::filler(Dimension::default(), Dimension::default(), Dimension::new(m, m))
    }
    pub fn horizontal_glue() -> Component {
        Component::filler(Dimension::default(), Dimension::default(), Dimension::new(i16::MAX as i32, 0))
    }
    pub fn vertical_glue() -> Component {
        Component::filler(Dimension::default(), Dimension::default(), Dimension::new(0, i16::MAX as i32))
    }
    pub fn horizontal_strut(w: i32) -> Component {
        Component::filler(Dimension::new(w, 0), Dimension::new(w, 0), Dimension::new(w, i16::MAX as i32))
    }
    pub fn vertical_strut(h: i32) -> Component {
        Component::filler(Dimension::new(0, h), Dimension::new(0, h), Dimension::new(i16::MAX as i32, h))
    }
    /// `Box.Filler`
    pub fn filler(min: Dimension, pref: Dimension, max: Dimension) -> Component {
        let c = Component::new_raw(Kind::Custom(""));
        c.set_minimum_size(Some(min));
        c.set_preferred_size(Some(pref));
        c.set_maximum_size(Some(max));
        c
    }
    /// Panel with a layout manager.
    pub fn panel(layout: Rc<dyn LayoutManager>) -> Component {
        let c = Component::new(Kind::Panel);
        c.set_layout(Some(layout));
        c
    }
    /// Adds a component with [`BorderLayout`] constraints.
    pub fn add_to(self, child: Component, constraints: &str) {
        self.add_with(child, Value::str(constraints));
    }
}

/// `java.awt.CardLayout`: shows one child at a time; constraints are the card names.
#[derive(Default)]
pub struct CardLayout {
    current: RefCell<Option<String>>,
}

impl CardLayout {
    pub fn new() -> Rc<CardLayout> {
        Rc::new(CardLayout::default())
    }
    pub fn show(&self, p: Component, name: &str) {
        *self.current.borrow_mut() = Some(name.to_string());
        self.update(p);
        p.revalidate();
        p.repaint();
    }
    fn update(&self, p: Component) {
        let cur = self.current.borrow().clone();
        for (i, c) in p.children().into_iter().enumerate() {
            let name = c.layout_constraints().and_then(|v| v.as_str().map(|s| s.to_string()));
            c.set_visible(if cur.is_some() { name == cur } else { i == 0 });
        }
    }
}

impl LayoutManager for CardLayout {
    fn add_layout_component(&self, p: Component, _c: Component, _k: Option<&Value>) {
        self.update(p);
    }
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        let (mut w, mut h) = (0, 0);
        for c in p.children() {
            let d = c.preferred_size();
            w = w.max(d.width);
            h = h.max(d.height);
        }
        add(Dimension::new(w, h), p.insets())
    }
    fn layout_container(&self, p: Component) {
        let r: Rectangle = p.local_bounds().inset(p.insets());
        for c in p.children() {
            c.set_bounds(r);
        }
    }
}

/// Layout manager built from closures: `(preferred size, layout)`.
pub struct FnLayout<P: Fn(Component) -> Dimension, L: Fn(Component)>(pub P, pub L);

impl<P: Fn(Component) -> Dimension + 'static, L: Fn(Component) + 'static> LayoutManager for FnLayout<P, L> {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        (self.0)(p)
    }
    fn layout_container(&self, p: Component) {
        (self.1)(p)
    }
}
