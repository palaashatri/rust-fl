//! Layout managers.

use std::rc::Rc;

use flatlaf::swing::layout::{FlowAlign, FlowLayout};
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::LayoutManager;
use flatlaf::util::ui_scale::scale;
use flatlaf::{Component, Dimension};

/// Arranges components in a column; all have the width of the parent (`VerticalLayout`).
pub struct VerticalLayout {
    /// space between components (unscaled)
    pub gap: i32,
}

impl VerticalLayout {
    pub fn new(gap: i32) -> Rc<VerticalLayout> {
        Rc::new(VerticalLayout { gap })
    }
    fn size(&self, parent: Component, f: impl Fn(Component) -> Dimension) -> Dimension {
        let mut d = Dimension::new(0, 0);
        for (i, c) in parent.children().into_iter().filter(|c| c.is_visible()).enumerate() {
            let s = f(c);
            d.width = d.width.max(s.width);
            d.height += s.height + if i > 0 { scale(self.gap) } else { 0 };
        }
        fuu::add_insets_dim(d, parent.insets())
    }
}

impl LayoutManager for VerticalLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        self.size(parent, |c| c.preferred_size())
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        self.size(parent, |c| c.preferred_size())
    }
    fn layout_container(&self, parent: Component) {
        let i = parent.insets();
        let mut y = i.top;
        for c in parent.children().into_iter().filter(|c| c.is_visible()) {
            let h = c.preferred_size().height;
            c.set_bounds_xywh(i.left, y, parent.width() - i.width(), h);
            y += h + scale(self.gap);
        }
    }
}

/// Arranges components in a row; all have the height of the parent (`HorizontalLayout`).
pub struct HorizontalLayout {
    /// space between components (unscaled)
    pub gap: i32,
}

impl HorizontalLayout {
    pub fn new(gap: i32) -> Rc<HorizontalLayout> {
        Rc::new(HorizontalLayout { gap })
    }
}

impl LayoutManager for HorizontalLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        let mut d = Dimension::new(0, 0);
        for (i, c) in parent.children().into_iter().filter(|c| c.is_visible()).enumerate() {
            let s = c.preferred_size();
            d.width += s.width + if i > 0 { scale(self.gap) } else { 0 };
            d.height = d.height.max(s.height);
        }
        fuu::add_insets_dim(d, parent.insets())
    }
    fn layout_container(&self, parent: Component) {
        let i = parent.insets();
        let mut x = i.left;
        for c in parent.children().into_iter().filter(|c| c.is_visible()) {
            let w = c.preferred_size().width;
            c.set_bounds_xywh(x, i.top, w, parent.height() - i.height());
            x += w + scale(self.gap);
        }
    }
}

/// Puts all components on top of each other (`StackLayout`). All have the size of the parent.
///
/// The first component is at the top.
pub struct StackLayout;

impl LayoutManager for StackLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        max_size(parent, |c| c.preferred_size())
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        max_size(parent, |c| c.minimum_size())
    }
    fn layout_container(&self, parent: Component) {
        for c in parent.children() {
            c.set_bounds_xywh(0, 0, parent.width(), parent.height());
        }
    }
}

fn max_size(parent: Component, f: impl Fn(Component) -> Dimension) -> Dimension {
    let size = |d: Dimension, s: Dimension| Dimension::new(d.width.max(s.width), d.height.max(s.height));
    fuu::add_insets_dim(parent.children().into_iter().filter(|c| c.is_visible()).map(f).fold(Dimension::new(0, 0), size), parent.insets())
}

/// `FlowLayout` whose preferred height is large enough for all rows (`WrapLayout`).
pub struct WrapLayout {
    pub align: FlowAlign,
    /// space between components (unscaled)
    pub hgap: i32,
    pub vgap: i32,
}

impl WrapLayout {
    pub fn new(align: FlowAlign, hgap: i32, vgap: i32) -> Rc<WrapLayout> {
        Rc::new(WrapLayout { align, hgap, vgap })
    }
    /// Size for the current width of the parent.
    fn size(&self, parent: Component, f: impl Fn(Component) -> Dimension) -> Dimension {
        let (hgap, vgap, insets) = (scale(self.hgap), scale(self.vgap), parent.insets());
        // use the width of the parent of a component that is not yet visible
        let width = std::iter::successors(Some(parent), |c| c.parent()).map(|c| c.width()).find(|w| *w > 0).unwrap_or(i32::MAX);
        let available = width.saturating_sub(insets.width() + 2 * hgap);
        let (mut size, mut row) = (Dimension::new(0, 0), Dimension::new(0, 0));
        let add = |size: &mut Dimension, row: Dimension| {
            size.width = size.width.max(row.width);
            size.height += row.height + if size.height > 0 { vgap } else { 0 };
        };
        for d in parent.children().into_iter().filter(|c| c.is_visible()).map(f) {
            if row.width > 0 && row.width + hgap + d.width > available {
                add(&mut size, row);
                row = Dimension::new(0, 0);
            }
            row.width += d.width + if row.width > 0 { hgap } else { 0 };
            row.height = row.height.max(d.height);
        }
        add(&mut size, row);
        Dimension::new(size.width + insets.width() + 2 * hgap, size.height + insets.height() + 2 * vgap)
    }
}

impl LayoutManager for WrapLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        self.size(parent, |c| c.preferred_size())
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        self.size(parent, |c| c.minimum_size())
    }
    fn layout_container(&self, parent: Component) {
        FlowLayout::new(self.align, scale(self.hgap), scale(self.vgap)).layout_container(parent);
    }
}
