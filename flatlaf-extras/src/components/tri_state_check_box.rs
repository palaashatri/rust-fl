//! Check box with three states (port of `FlatTriStateCheckBox`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::laf::client_properties::{SELECTED_STATE, SELECTED_STATE_INDETERMINATE};
use flatlaf::swing::button::set_toggle_handler;
use flatlaf::ui::component::ListenerKind;
use flatlaf::{Component, Value};

use super::FlatStyleableComponent;

/// State of a [`FlatTriStateCheckBox`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Unselected,
    Indeterminate,
    Selected,
}

type StateListener = Rc<dyn Fn(State, State)>;

struct Data {
    state: Cell<State>,
    allow_indeterminate: Cell<bool>,
    alt_state_cycle_order: Cell<bool>,
    listeners: RefCell<Vec<StateListener>>,
}

/// A check box that can have the states "unselected", "indeterminate" and "selected".
///
/// By default, clicking changes the state from unselected over indeterminate to selected.
/// The alternative order, which starts at indeterminate, can be enabled for
/// all check boxes with the UI default `FlatTriStateCheckBox.altStateCycleOrder`.
#[derive(Clone)]
pub struct FlatTriStateCheckBox {
    component: Component,
    data: Rc<Data>,
}

impl std::ops::Deref for FlatTriStateCheckBox {
    type Target = Component;
    fn deref(&self) -> &Component {
        &self.component
    }
}
impl From<&FlatTriStateCheckBox> for Component {
    fn from(c: &FlatTriStateCheckBox) -> Component {
        c.component
    }
}
impl FlatStyleableComponent for FlatTriStateCheckBox {
    fn component(&self) -> Component {
        self.component
    }
}

impl FlatTriStateCheckBox {
    /// Creates a check box with initial state "indeterminate".
    pub fn new(text: &str) -> FlatTriStateCheckBox {
        FlatTriStateCheckBox::with_state(text, State::Indeterminate)
    }
    pub fn with_state(text: &str, state: State) -> FlatTriStateCheckBox {
        let c = Component::check_box(text);
        let data = Rc::new(Data {
            state: Cell::new(State::Unselected),
            allow_indeterminate: Cell::new(true),
            alt_state_cycle_order: Cell::new(ui_manager::get_bool("FlatTriStateCheckBox.altStateCycleOrder")),
            listeners: RefCell::default(),
        });
        let check_box = FlatTriStateCheckBox { component: c, data };
        // the handler is owned by the component
        let weak = Rc::downgrade(&check_box.data);
        c.put_client_property("FlatTriStateCheckBox.data", Value::Object(check_box.data.clone()));
        set_toggle_handler(
            c,
            Some(Rc::new(move |component| {
                if let Some(data) = weak.upgrade() {
                    let c = FlatTriStateCheckBox { component, data };
                    c.set_state(c.next_state(c.state()));
                }
            })),
        );
        check_box.set_state(state);
        check_box
    }

    pub fn state(&self) -> State {
        self.data.state.get()
    }
    pub fn set_state(&self, state: State) {
        let old = self.data.state.replace(state);
        if old == state {
            return;
        }
        let c = self.component;
        c.put_client_property(SELECTED_STATE, (state == State::Indeterminate).then_some(SELECTED_STATE_INDETERMINATE));
        let selected = state != State::Unselected;
        if c.is_selected() != selected {
            // fires change event
            c.set_selected(selected);
        } else {
            c.fire(ListenerKind::Change);
        }
        for l in self.data.listeners.borrow().clone() {
            l(old, state);
        }
        c.repaint();
    }
    /// Adds a listener that is invoked with the old and the new state.
    pub fn on_state_change(&self, f: impl Fn(State, State) + 'static) {
        self.data.listeners.borrow_mut().push(Rc::new(f));
    }

    /// State after clicking the check box.
    pub fn next_state(&self, state: State) -> State {
        let indeterminate = self.is_allow_indeterminate();
        match (self.is_alt_state_cycle_order(), state) {
            // default cycle order: UNSELECTED --> INDETERMINATE --> SELECTED
            (false, State::Unselected) if indeterminate => State::Indeterminate,
            (false, State::Unselected | State::Indeterminate) => State::Selected,
            (false, State::Selected) => State::Unselected,
            // alternative cycle order: INDETERMINATE --> UNSELECTED --> SELECTED
            (true, State::Unselected) => State::Selected,
            (true, State::Selected) if indeterminate => State::Indeterminate,
            (true, State::Selected | State::Indeterminate) => State::Unselected,
        }
    }

    /// `None` if indeterminate.
    pub fn checked(&self) -> Option<bool> {
        match self.state() {
            State::Unselected => Some(false),
            State::Indeterminate => None,
            State::Selected => Some(true),
        }
    }
    pub fn set_checked(&self, value: Option<bool>) {
        self.set_state(match value {
            None => State::Indeterminate,
            Some(true) => State::Selected,
            Some(false) => State::Unselected,
        });
    }
    /// Sets the state to either selected or unselected.
    pub fn set_selected(&self, selected: bool) {
        self.set_checked(Some(selected));
    }
    pub fn is_indeterminate(&self) -> bool {
        self.state() == State::Indeterminate
    }
    pub fn set_indeterminate(&self, indeterminate: bool) {
        if indeterminate {
            self.set_state(State::Indeterminate);
        } else if self.is_indeterminate() {
            self.set_state(State::Unselected);
        }
    }
    /// Whether the user can select the state "indeterminate".
    pub fn is_allow_indeterminate(&self) -> bool {
        self.data.allow_indeterminate.get()
    }
    pub fn set_allow_indeterminate(&self, allow: bool) {
        self.data.allow_indeterminate.set(allow);
    }
    pub fn is_alt_state_cycle_order(&self) -> bool {
        self.data.alt_state_cycle_order.get()
    }
    pub fn set_alt_state_cycle_order(&self, alt: bool) {
        self.data.alt_state_cycle_order.set(alt);
    }
}
