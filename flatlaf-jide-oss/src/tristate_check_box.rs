//! Check box with three states.

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::button::set_toggle_handler;
use flatlaf::ui::component::ListenerKind;
use flatlaf::Component;

/// State of a [`TristateCheckBox`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TristateState {
    #[default]
    Unselected,
    Selected,
    Mixed,
}

pub(crate) struct Data {
    state: Cell<TristateState>,
}

component_type! {
    /// A check box with three states (`TristateCheckBox`).
    TristateCheckBox, Data
}

impl TristateCheckBox {
    pub fn new(text: &str) -> TristateCheckBox {
        let c = Component::check_box(text);
        let b = TristateCheckBox::attach(c, Data { state: Cell::default() });
        set_toggle_handler(
            c,
            Some(Rc::new(|c| {
                if let Some(b) = TristateCheckBox::of(c) {
                    b.set_state(b.next_state());
                }
            })),
        );
        b
    }
    fn next_state(&self) -> TristateState {
        match self.state() {
            TristateState::Unselected => TristateState::Selected,
            TristateState::Selected => TristateState::Mixed,
            TristateState::Mixed => TristateState::Unselected,
        }
    }
    pub fn state(&self) -> TristateState {
        self.data.state.get()
    }
    pub fn set_state(&self, state: TristateState) {
        if self.data.state.replace(state) == state {
            return;
        }
        let c = self.component;
        c.put_client_property("JButton.selectedState", (state == TristateState::Mixed).then_some("indeterminate"));
        let selected = state != TristateState::Unselected;
        if c.is_selected() != selected {
            // fires change event
            c.set_selected(selected);
        } else {
            c.fire(ListenerKind::Change);
        }
        c.repaint();
    }
    pub fn is_mixed(&self) -> bool {
        self.state() == TristateState::Mixed
    }
    pub fn set_mixed(&self, mixed: bool) {
        if mixed {
            self.set_state(TristateState::Mixed);
        } else if self.is_mixed() {
            self.set_state(TristateState::Unselected);
        }
    }
}
