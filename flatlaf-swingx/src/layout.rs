//! Layout managers.

use std::rc::Rc;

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
