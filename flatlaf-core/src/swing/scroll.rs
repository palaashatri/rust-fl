//! Scroll panes and viewports (`JScrollPane`, `JViewport`, `Scrollable`).

use crate::ui::component::Component;

/// Increment of a scroll bar in a scroll pane, computed by the view.
pub fn scroll_pane_increment(_sb: Component, _direction: i32, _block: bool) -> Option<i32> {
    None
}
