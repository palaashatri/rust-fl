use flatlaf::swing::constants::VERTICAL;
use flatlaf::swing::layout::FlowLayout;
use flatlaf::swing::scroll::{set_scrollable, Scrollable};
use flatlaf::util::ui_scale::scale;
use flatlaf::{Component, Dimension, Rectangle};
use std::rc::Rc;

/// Panel that uses the width of the viewport.
pub struct ScrollablePanel;

impl ScrollablePanel {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Component {
        let p = Component::panel(FlowLayout::centered());
        set_scrollable(p, Some(Rc::new(ScrollablePanel)));
        p
    }
}

impl Scrollable for ScrollablePanel {
    fn preferred_viewport_size(&self, c: Component) -> Dimension {
        Dimension::new(c.preferred_size().width, scale(400))
    }
    fn unit_increment(&self, _c: Component, _visible: Rectangle, _orientation: i32, _direction: i32) -> i32 {
        scale(50)
    }
    fn block_increment(&self, _c: Component, visible: Rectangle, orientation: i32, _direction: i32) -> i32 {
        if orientation == VERTICAL {
            visible.height
        } else {
            visible.width
        }
    }
    fn tracks_width(&self, _c: Component, _viewport: Dimension) -> bool {
        true
    }
}
