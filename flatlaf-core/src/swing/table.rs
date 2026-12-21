use crate::ui::component::Component;
use crate::util::geom::*;
pub fn should_show_cell_focus_indicator(_t: Component) -> bool { true }
pub fn is_dragged_column(_h: Component, _x: i32) -> bool { false }
pub fn configure_enclosing_scroll_pane(_sp: Component, _view: Option<Component>) {}
pub struct TableScrollable;
impl super::scroll::Scrollable for TableScrollable {
    fn preferred_viewport_size(&self, c: Component) -> Dimension { c.preferred_size() }
    fn unit_increment(&self, _c: Component, _v: Rectangle, _o: i32, _d: i32) -> i32 { 1 }
}
