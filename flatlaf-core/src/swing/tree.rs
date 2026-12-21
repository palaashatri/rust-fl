use crate::ui::component::Component;
use crate::util::geom::*;
pub struct TreeScrollable;
impl super::scroll::Scrollable for TreeScrollable {
    fn preferred_viewport_size(&self, c: Component) -> Dimension { c.preferred_size() }
    fn unit_increment(&self, _c: Component, _v: Rectangle, _o: i32, _d: i32) -> i32 { 1 }
}
