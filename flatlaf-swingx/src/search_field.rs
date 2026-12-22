//! Search fields.

use std::cell::RefCell;
use std::rc::Rc;

use flatlaf::laf::client_properties::{TEXT_FIELD_LEADING_COMPONENT, TEXT_FIELD_SHOW_CLEAR_BUTTON};
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::event::{Event, KeyEventKind};
use flatlaf::ui::timer::Timer;
use flatlaf::{ui_manager, Component, Value};

use crate::util::component_type;

struct Data {
    button: Component,
    recent: RefCell<Option<Vec<String>>>,
    /// text that was searched last
    last: RefCell<String>,
    instant: Timer,
    listeners: RefCell<Vec<Rc<dyn Fn(&str)>>>,
}

component_type! {
    /// A text field with search icon, clear button and optional popup menu that contains recent
    /// searches (`JXSearchField`).
    ///
    /// The search is started while typing (with a small delay) or with key `ENTER`.
    /// Key `ESCAPE` clears the text.
    JXSearchField, Data
}

const DELAY: u64 = 180;
const MAX_RECENT: usize = 10;

impl JXSearchField {
    pub fn new(prompt: &str) -> JXSearchField {
        let c = Component::text_field("", 0);
        c.put_client_property("JTextField.placeholderText", Value::str(prompt));
        c.put_client_property(TEXT_FIELD_SHOW_CLEAR_BUTTON, Value::Bool(true));
        let button = Component::button("");
        button.put_client_property("JButton.buttonType", Value::str("toolBarButton"));
        button.set_focusable(false);
        let f = JXSearchField::attach(
            c,
            Data { button, recent: RefCell::default(), last: RefCell::default(), instant: Timer::new(), listeners: RefCell::default() },
        );
        f.update_icons();
        c.put_client_property(TEXT_FIELD_LEADING_COMPONENT, Value::Object(Rc::new(button)));

        button.on_action(move |_| {
            if let Some(f) = JXSearchField::of(c) {
                if f.data.recent.borrow().as_ref().is_some_and(|r| !r.is_empty()) {
                    f.show_recent_popup();
                } else {
                    f.search();
                }
            }
        });
        c.on_text_change(move |c| {
            if let Some(f) = JXSearchField::of(c) {
                f.data.instant.start(DELAY, None, move || {
                    if let Some(f) = c.is_alive().then(|| JXSearchField::of(c)).flatten() {
                        f.search();
                    }
                });
            }
        });
        flatlaf::ui::add_event_handler(
            c,
            Rc::new(move |c, e| {
                let (Event::Key(e), Some(f)) = (e, JXSearchField::of(c)) else { return false };
                if e.kind != KeyEventKind::Pressed || e.modifiers != 0 {
                    return false;
                }
                match e.key.as_str() {
                    "ENTER" => {
                        f.search();
                        f.add_recent();
                        true
                    }
                    "ESCAPE" if !c.text().is_empty() => {
                        c.set_text("");
                        f.search();
                        true
                    }
                    _ => false,
                }
            }),
        );
        f
    }

    fn update_icons(&self) {
        let popup = self.data.recent.borrow().is_some();
        let icon = |state: &str| {
            let key = if popup { format!("SearchField.popup{state}Icon") } else { format!("SearchField.{}{}", if state.is_empty() { "icon".into() } else { state.to_lowercase() }, if state.is_empty() { "" } else { "Icon" }) };
            ui_manager::get_icon(&key)
        };
        self.data.button.set_icon(icon(""));
        self.data.button.set_prop("rolloverIcon", icon("Rollover").map_or(Value::Null, Value::Icon));
        self.data.button.set_prop("pressedIcon", icon("Pressed").map_or(Value::Null, Value::Icon));
    }

    /// Adds a listener that is invoked with the text if it should be searched.
    pub fn on_search(&self, f: impl Fn(&str) + 'static) {
        self.data.listeners.borrow_mut().push(Rc::new(f));
    }
    fn search(&self) {
        self.data.instant.stop();
        let text = self.component.text();
        if *self.data.last.borrow() != text {
            *self.data.last.borrow_mut() = text.clone();
            for l in self.data.listeners.borrow().clone() {
                l(&text);
            }
            self.component.fire(ListenerKind::Action);
        }
    }

    /// Recent searches; `None` if they are not remembered.
    pub fn recent_searches(&self) -> Option<Vec<String>> {
        self.data.recent.borrow().clone()
    }
    /// Sets the searches shown in the popup menu of the search icon (the newest first).
    pub fn set_recent_searches(&self, recent: Option<Vec<String>>) {
        *self.data.recent.borrow_mut() = recent;
        self.update_icons();
    }
    fn add_recent(&self) {
        let text = self.component.text();
        if let Some(r) = self.data.recent.borrow_mut().as_mut().filter(|_| !text.is_empty()) {
            r.retain(|s| *s != text);
            r.insert(0, text);
            r.truncate(MAX_RECENT);
        }
    }
    fn show_recent_popup(&self) {
        let c = self.component;
        let popup = Component::new_popup_menu();
        for s in self.recent_searches().unwrap_or_default() {
            let item = Component::menu_item(&s);
            let this = self.clone();
            item.on_action(move |i| {
                this.component.set_text(&i.text());
                this.search();
            });
            popup.add(item);
        }
        popup.add(Component::separator(flatlaf::swing::constants::HORIZONTAL));
        let clear = Component::menu_item("Clear Recent Searches");
        let this = self.clone();
        clear.on_action(move |_| this.set_recent_searches(Some(Vec::new())));
        popup.add(clear);
        popup.show_popup(c, 0, c.height());
    }
}
