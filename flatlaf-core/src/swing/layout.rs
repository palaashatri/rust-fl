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

fn default_alignment_x(c: Component) -> f32 {
    match c.kind() {
        k if k.is_button() || k == Kind::Label => 0.0,
        _ => 0.5,
    }
}

impl BoxLayout {
    pub fn horizontal() -> Rc<BoxLayout> {
        Rc::new(BoxLayout { vertical: false })
    }
    pub fn vertical() -> Rc<BoxLayout> {
        Rc::new(BoxLayout { vertical: true })
    }
    /// (main, cross) size
    fn mc(&self, d: Dimension) -> (i32, i32) {
        if self.vertical {
            (d.height, d.width)
        } else {
            (d.width, d.height)
        }
    }
    fn alignment(&self, c: Component) -> f32 {
        if self.vertical {
            c.client_property("alignmentX").as_float().unwrap_or_else(|| default_alignment_x(c))
        } else {
            c.client_property("alignmentY").as_float().unwrap_or(0.5)
        }
    }
    fn size(&self, p: Component, f: SizeFn) -> Dimension {
        let mut main = 0i64;
        // cross axis: aligned size requirements
        let (mut asc, mut desc) = (0f32, 0f32);
        for c in visible_children(p) {
            let (m, x) = self.mc(f(c));
            main += m as i64;
            let a = self.alignment(c);
            asc = asc.max((a * x as f32).floor());
            desc = desc.max(x as f32 - (a * x as f32).floor());
        }
        let (m, x) = (main.min(i16::MAX as i64 * 2) as i32, (asc + desc) as i32);
        add(if self.vertical { Dimension::new(x, m) } else { Dimension::new(m, x) }, p.insets())
    }
}

impl LayoutManager for BoxLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, PREF)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, MIN)
    }
    fn maximum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, Component::maximum_size)
    }
    fn layout_container(&self, p: Component) {
        let ch = visible_children(p);
        let r = p.local_bounds().inset(p.insets());
        let (alloc_main, alloc_cross) = self.mc(r.size());
        let sizes: Vec<[(i32, i32); 3]> = ch.iter().map(|c| [self.mc(c.minimum_size()), self.mc(c.preferred_size()), self.mc(c.maximum_size())]).collect();
        // main axis (SizeRequirements.calculateTiledPositions)
        let pref: i64 = sizes.iter().map(|s| s[1].0 as i64).sum();
        let grow = alloc_main as i64 >= pref;
        let play: Vec<i64> = sizes.iter().map(|s| if grow { (s[2].0 - s[1].0).max(0) as i64 } else { (s[1].0 - s[0].0).max(0) as i64 }).collect();
        let total: i64 = play.iter().sum();
        let diff = (alloc_main as i64 - pref).abs();
        let factor = if total == 0 { 0.0 } else { (diff as f64 / total as f64).min(1.0) };
        let mut pos = 0;
        let mut spans = Vec::new();
        for (s, pl) in sizes.iter().zip(&play) {
            let d = (factor * *pl as f64) as i32;
            let len = if grow { s[1].0 + d } else { s[1].0 - d };
            spans.push((pos, len));
            pos += len;
        }
        if !grow || factor < 1.0 {
            // distribute rounding error to components that may change their size
            let mut rest = alloc_main - pos;
            let flexible: Vec<usize> = (0..spans.len()).filter(|i| play[*i] > 0).collect();
            for i in flexible {
                if rest == 0 || total == 0 {
                    break;
                }
                let s = rest.signum();
                spans[i].1 += s;
                for x in &mut spans[i + 1..] {
                    x.0 += s;
                }
                rest -= s;
            }
        }
        // cross axis (calculateAlignedPositions)
        let (mut asc, mut desc) = (0i64, 0i64);
        for (c, s) in ch.iter().zip(&sizes) {
            let a = self.alignment(*c);
            let x = s[1].1 as f32;
            asc = asc.max((a * x) as i64);
            desc = desc.max((x - a * x) as i64);
        }
        let total_align = if asc + desc > 0 { asc as f32 / (asc + desc) as f32 } else { 0.5 };
        let ltr = p.is_left_to_right();
        let base = (alloc_cross as f32 * if self.vertical && !ltr { 1.0 - total_align } else { total_align }) as i32;
        for ((c, s), (mp, ml)) in ch.iter().zip(&sizes).zip(&spans) {
            let mut a = self.alignment(*c);
            if self.vertical && !ltr {
                a = 1.0 - a;
            }
            let max = s[2].1 as f32;
            let asc = ((max * a) as i32).min(base);
            let desc = ((max * (1.0 - a)) as i32).min(alloc_cross - base);
            let (cp, cl) = (base - asc, asc + desc);
            if self.vertical {
                c.set_bounds_xywh(r.x + cp, r.y + mp, cl, *ml);
            } else {
                let x = if ltr { r.x + mp } else { r.x + r.width - mp - ml };
                c.set_bounds_xywh(x, r.y + cp, *ml, cl);
            }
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
