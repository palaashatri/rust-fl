//! Split panes (`JSplitPane`).

use std::cell::Cell;
use std::rc::Rc;

use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::style_fields;
use crate::ui::component::{Component, Kind};
use crate::ui::flat::split_pane as ui;

/// The components are split along the y axis.
pub const VERTICAL_SPLIT: i32 = 0;
/// The components are split along the x axis.
pub const HORIZONTAL_SPLIT: i32 = 1;

style_fields! {
    /// Properties of split panes.
    pub struct SplitPaneProps {
        "orientation" orientation: i32 = HORIZONTAL_SPLIT,
        "dividerLocation" divider_location: i32 = -1,
        "lastDividerLocation" last_divider_location: i32 = 0,
        "dividerSize" divider_size: i32 = 0,
        "continuousLayout" continuous_layout: bool = ui_manager::get_bool("SplitPane.continuousLayout"),
        "oneTouchExpandable" one_touch_expandable: bool = false,
        "resizeWeight" resize_weight: f32 = 0.0,
    }
}

#[derive(Default)]
struct SplitModel {
    left: Cell<Option<Component>>,
    right: Cell<Option<Component>>,
}

pub(crate) fn init(c: Component) {
    c.set_model(Rc::new(SplitModel::default()));
}

fn model(c: Component) -> Rc<SplitModel> {
    c.model::<SplitModel>().expect("split pane")
}

impl Component {
    /// Creates a split pane ([`HORIZONTAL_SPLIT`] or [`VERTICAL_SPLIT`]).
    pub fn split_pane(orientation: i32, left: Component, right: Component) -> Component {
        let c = Component::new(Kind::SplitPane);
        c.set_prop("orientation", orientation);
        c.set_left_component(Some(left));
        c.set_right_component(Some(right));
        c
    }

    /// The left or top component.
    pub fn left_component(self) -> Option<Component> {
        model(self).left.get().filter(|c| c.is_alive() && c.parent() == Some(self))
    }
    /// The right or bottom component.
    pub fn right_component(self) -> Option<Component> {
        model(self).right.get().filter(|c| c.is_alive() && c.parent() == Some(self))
    }
    pub fn set_left_component(self, c: Option<Component>) {
        self.replace_side(self.left_component(), c);
        model(self).left.set(c);
    }
    pub fn set_right_component(self, c: Option<Component>) {
        self.replace_side(self.right_component(), c);
        model(self).right.set(c);
    }
    fn replace_side(self, old: Option<Component>, new: Option<Component>) {
        if old == new {
            return;
        }
        if let Some(o) = old {
            self.remove(o);
        }
        if let Some(n) = new {
            self.add(n);
        }
        self.revalidate();
        self.repaint();
    }

    /// Location of the divider in pixels (`-1` if not yet known).
    pub fn divider_location(self) -> i32 {
        self.prop_int("dividerLocation")
    }
    pub fn set_divider_location(self, location: i32) {
        let old = self.divider_location();
        self.set_prop("dividerLocation", location);
        ui::divider_location_changed(self, location);
        self.set_prop("lastDividerLocation", old);
    }
    /// Sets the divider location as a fraction (0 to 1) of the size of the split pane.
    pub fn set_divider_location_ratio(self, location: f64) {
        let size = if self.is_horizontal_split() { self.width() } else { self.height() };
        self.set_divider_location(((size - ui::divider_size(self)) as f64 * location.clamp(0.0, 1.0)) as i32);
    }
    /// Lays out the components based on their preferred sizes.
    pub fn reset_to_preferred_sizes(self) {
        ui::reset_to_preferred_sizes(self);
    }
    pub(crate) fn is_horizontal_split(self) -> bool {
        self.prop_int("orientation") == HORIZONTAL_SPLIT
    }

    /// Defines how to distribute extra space: `0` gives all to the right component, `1` to the left.
    pub fn set_resize_weight(self, weight: f32) {
        self.set_prop("resizeWeight", Value::Float(weight.clamp(0.0, 1.0)));
    }
}
