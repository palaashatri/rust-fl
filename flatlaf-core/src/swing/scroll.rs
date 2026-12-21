//! Scroll panes and viewports (`JScrollPane`, `JViewport`, `Scrollable`).

use crate::ui::component::{Component, Kind};
use crate::util::geom::Rectangle;

/// Increment of a scroll bar in a scroll pane, computed by the view.
pub fn scroll_pane_increment(_sb: Component, _direction: i32, _block: bool) -> Option<i32> {
    None
}

/// Visible part of a component (`JComponent.getVisibleRect()`).
pub fn visible_rect(c: Component) -> Rectangle {
    let mut r = c.local_bounds();
    let (mut dx, mut dy) = (0, 0);
    let mut x = c;
    while let Some(p) = x.parent() {
        let b = x.bounds();
        dx += b.x;
        dy += b.y;
        r = r.intersection(&Rectangle::new(-dx, -dy, p.width(), p.height()));
        x = p;
    }
    r
}

/// Scrolls the enclosing viewport (`JComponent.scrollRectToVisible()`).
pub fn scroll_rect_to_visible(c: Component, mut r: Rectangle) {
    let mut x = c;
    while let Some(p) = x.parent() {
        let b = x.bounds();
        r = r.translated(b.x, b.y);
        if p.kind() == Kind::Viewport {
            return;
        }
        x = p;
    }
}
