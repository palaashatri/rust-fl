//! Buttons that always show the same state.

use std::rc::Rc;

use flatlaf::laf::client_properties::{COMPONENT_FOCUS_OWNER, SELECTED_STATE, SELECTED_STATE_INDETERMINATE};
use flatlaf::ui::event::Event;
use flatlaf::{ui, Component, Value};

fn fixed(c: Component) -> Component {
    c.set_focusable(false);
    c.set_state_focused(false);
    // the user can not change the state
    ui::add_event_handler(c, Rc::new(|_, e| matches!(e, Event::Mouse(_) | Event::Key(_))));
    c
}

pub fn test_state_button() -> Component {
    fixed(Component::button(""))
}
pub fn test_state_toggle_button() -> Component {
    fixed(Component::toggle_button(""))
}
pub fn test_state_check_box() -> Component {
    fixed(Component::check_box(""))
}
pub fn test_state_radio_button() -> Component {
    fixed(Component::radio_button(""))
}
pub fn test_default_button() -> Component {
    let c = Component::button("");
    c.set_shown_as_default(true);
    c
}

pub trait TestStates {
    fn set_state_hover(self, v: bool);
    fn set_state_pressed(self, v: bool);
    fn set_state_focused(self, v: bool);
    fn set_state_selected(self, v: bool);
    fn set_state_indeterminate(self, v: bool);
    fn is_state_indeterminate(self) -> bool;
    fn set_state_default(self, v: bool);
}

impl TestStates for Component {
    fn set_state_hover(self, v: bool) {
        self.set_rollover(v);
    }
    fn set_state_pressed(self, v: bool) {
        self.set_pressed(v);
    }
    fn set_state_focused(self, v: bool) {
        let predicate: Rc<dyn Fn(Component) -> bool> = Rc::new(move |_| v);
        self.put_client_property(COMPONENT_FOCUS_OWNER, Value::Object(Rc::new(predicate)));
    }
    fn set_state_selected(self, v: bool) {
        self.set_selected(v);
    }
    fn set_state_indeterminate(self, v: bool) {
        self.put_client_property(SELECTED_STATE, v.then_some(SELECTED_STATE_INDETERMINATE));
        self.set_selected(v);
    }
    fn is_state_indeterminate(self) -> bool {
        self.client_property(SELECTED_STATE).as_str() == Some(SELECTED_STATE_INDETERMINATE)
    }
    fn set_state_default(self, v: bool) {
        self.set_shown_as_default(v);
    }
}
