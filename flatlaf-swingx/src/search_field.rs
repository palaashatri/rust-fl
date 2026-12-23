//! Search fields.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::laf::client_properties::{TEXT_FIELD_LEADING_COMPONENT, TEXT_FIELD_TRAILING_COMPONENT};
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::event::{Event, KeyEventKind};
use flatlaf::swing::constants::HORIZONTAL;
use flatlaf::swing::layout::BoxLayout;
use flatlaf::swing::menu::PopupMenuEvent;
use flatlaf::ui::timer::{self, Timer};
use flatlaf::{ui_manager, Component, Value};

use crate::search::RecentSearches;

/// When the text is searched.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchMode {
    /// while typing, after a small delay
    #[default]
    Instant,
    /// only with key `ENTER` or the find button
    Regular,
}

/// Location of the buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayoutStyle {
    /// Find button before the text, clear button after the text.
    #[default]
    Mac,
    /// All buttons after the text. The clear button replaces the find button in mode [`SearchMode::Instant`],
    /// and is not shown in mode [`SearchMode::Regular`].
    Vista,
}

struct Data {
    find_button: Component,
    clear_button: Component,
    popup_button: Component,
    leading: Component,
    trailing: Component,
    mode: Cell<SearchMode>,
    layout: Cell<LayoutStyle>,
    delay: Cell<u64>,
    separate_popup_button: Cell<bool>,
    menu: Cell<Option<Component>>,
    recent: RefCell<Option<Rc<RecentSearches>>>,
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
        let new_button = |prefix: &str| {
            let b = Component::button("");
            b.put_client_property("JButton.buttonType", Value::str("toolBarButton"));
            b.set_focusable(false);
            set_icons(b, prefix);
            b
        };
        let new_panel = || {
            let p = Component::panel(BoxLayout::horizontal());
            p.set_opaque(false);
            p
        };
        let data = Data {
            find_button: new_button(""),
            clear_button: new_button("clear"),
            popup_button: new_button("popup"),
            leading: new_panel(),
            trailing: new_panel(),
            mode: Cell::default(),
            layout: Cell::default(),
            delay: Cell::new(DELAY),
            separate_popup_button: Cell::default(),
            menu: Cell::default(),
            recent: RefCell::default(),
            last: RefCell::default(),
            instant: Timer::new(),
            listeners: RefCell::default(),
        };
        let f = JXSearchField::attach(c, data);
        let d = &f.data;
        f.layout_buttons();
        c.put_client_property(TEXT_FIELD_LEADING_COMPONENT, Value::Object(Rc::new(d.leading)));
        c.put_client_property(TEXT_FIELD_TRAILING_COMPONENT, Value::Object(Rc::new(d.trailing)));

        let on_click = |b: Component, action: fn(&JXSearchField)| {
            b.on_action(move |_| {
                if let Some(f) = JXSearchField::of(c) {
                    action(&f);
                }
            });
        };
        on_click(d.clear_button, |f| f.clear());
        on_click(d.popup_button, |f| f.show_find_popup());
        on_click(d.find_button, |f| {
            // the first click only moves the focus to the field
            let focused = f.has_focus();
            f.request_focus();
            if focused || f.search_mode() == SearchMode::Instant {
                f.search(f.search_mode() == SearchMode::Regular);
                f.add_recent();
            }
        });
        c.on_text_change(move |c| {
            let Some(f) = JXSearchField::of(c) else { return };
            f.update_buttons();
            if f.search_mode() == SearchMode::Instant {
                f.data.instant.start(f.data.delay.get(), None, move || {
                    if let Some(f) = c.is_alive().then(|| JXSearchField::of(c)).flatten() {
                        f.search(false);
                    }
                });
            }
        });
        c.add_property_listener(Rc::new(|c, name, _, _| {
            if let Some(f) = JXSearchField::of(c).filter(|_| matches!(name, "enabled" | "editable")) {
                f.update_buttons();
            }
        }));
        flatlaf::ui::add_event_handler(
            c,
            Rc::new(move |c, e| {
                let (Event::Key(e), Some(f)) = (e, JXSearchField::of(c)) else { return false };
                if e.kind != KeyEventKind::Pressed || e.modifiers != 0 {
                    return false;
                }
                match e.key.as_str() {
                    "ENTER" => {
                        f.search(f.search_mode() == SearchMode::Regular);
                        f.add_recent();
                        true
                    }
                    "ESCAPE" if !c.text().is_empty() && c.is_editable() => {
                        f.clear();
                        true
                    }
                    _ => false,
                }
            }),
        );
        f
    }

    fn clear(&self) {
        self.component.set_text("");
        if self.search_mode() == SearchMode::Instant {
            self.search(false);
        }
    }
    /// Places the buttons depending on the layout style.
    fn layout_buttons(&self) {
        let d = &self.data;
        d.leading.remove_all();
        d.trailing.remove_all();
        match (d.layout.get(), d.separate_popup_button.get()) {
            (LayoutStyle::Mac, separate) => {
                d.leading.add(d.find_button);
                d.trailing.add(d.clear_button);
                if separate { &d.trailing } else { &d.leading }.add(d.popup_button);
            }
            (LayoutStyle::Vista, _) => [d.find_button, d.clear_button, d.popup_button].iter().for_each(|b| {
                d.trailing.add(*b);
            }),
        }
        self.update_buttons();
    }
    fn update_buttons(&self) {
        let d = &self.data;
        let c = self.component;
        let has_text = !c.text().is_empty();
        let has_menu = d.menu.get().is_some() || d.recent.borrow().is_some();
        let vista = d.layout.get() == LayoutStyle::Vista;
        let clear = has_text && !(vista && d.mode.get() == SearchMode::Regular);
        d.clear_button.set_visible(clear);
        d.popup_button.set_visible(has_menu);
        d.find_button.set_visible((!has_menu || d.separate_popup_button.get()) && !(vista && clear));
        [d.find_button, d.popup_button].iter().for_each(|b| {
            b.set_enabled(c.is_enabled());
        });
        d.clear_button.set_enabled(c.is_enabled() && c.is_editable());
        d.leading.set_visible(!vista);
        c.revalidate();
        c.repaint();
    }

    pub fn search_mode(&self) -> SearchMode {
        self.data.mode.get()
    }
    pub fn set_search_mode(&self, m: SearchMode) {
        self.data.mode.set(m);
        self.data.instant.stop();
        self.update_buttons();
    }
    pub fn layout_style(&self) -> LayoutStyle {
        self.data.layout.get()
    }
    pub fn set_layout_style(&self, l: LayoutStyle) {
        self.data.layout.set(l);
        self.layout_buttons();
    }
    /// Time in milliseconds between the last typed character and the search in mode [`SearchMode::Instant`]. Default is 180.
    pub fn instant_search_delay(&self) -> u64 {
        self.data.delay.get()
    }
    pub fn set_instant_search_delay(&self, millis: u64) {
        self.data.delay.set(millis);
    }
    /// Whether the button for the popup menu is shown in addition to the find button, instead of replacing it.
    pub fn is_use_separate_popup_button(&self) -> bool {
        self.data.separate_popup_button.get()
    }
    pub fn set_use_separate_popup_button(&self, v: bool) {
        self.data.separate_popup_button.set(v);
        self.layout_buttons();
    }
    /// Menu that is shown if the popup button is clicked, instead of the recent searches.
    pub fn find_popup_menu(&self) -> Option<Component> {
        self.data.menu.get()
    }
    pub fn set_find_popup_menu(&self, menu: Option<Component>) {
        self.data.menu.set(menu);
        self.update_buttons();
    }
    pub fn find_button(&self) -> Component {
        self.data.find_button
    }
    pub fn cancel_button(&self) -> Component {
        self.data.clear_button
    }
    pub fn popup_button(&self) -> Component {
        self.data.popup_button
    }

    /// Adds a listener that is invoked with the text if it should be searched.
    pub fn on_search(&self, f: impl Fn(&str) + 'static) {
        self.data.listeners.borrow_mut().push(Rc::new(f));
    }
    /// If not `always`, then a text that was already searched is not searched again.
    fn search(&self, always: bool) {
        self.data.instant.stop();
        let text = self.component.text();
        if always || *self.data.last.borrow() != text {
            *self.data.last.borrow_mut() = text.clone();
            for l in self.data.listeners.borrow().clone() {
                l(&text);
            }
            self.component.fire(ListenerKind::Action);
        }
    }

    /// Recent searches; `None` if they are not remembered.
    pub fn recent_searches(&self) -> Option<Vec<String>> {
        self.data.recent.borrow().as_ref().map(|r| r.texts())
    }
    /// Sets the searches shown in the popup menu of the search icon (the newest first).
    pub fn set_recent_searches(&self, recent: Option<Vec<String>>) {
        self.set_recent_searches_store(recent.map(|r| {
            let s = RecentSearches::new(r);
            s.set_max(MAX_RECENT);
            Rc::new(s)
        }));
    }
    /// Uses a store for the recent searches, e.g. one that [stores them in a file](RecentSearches::with_file).
    /// It can be shared by several search fields.
    pub fn set_recent_searches_store(&self, store: Option<Rc<RecentSearches>>) {
        *self.data.recent.borrow_mut() = store;
        self.update_buttons();
    }
    fn add_recent(&self) {
        let r = self.data.recent.borrow().clone();
        if let Some(r) = r {
            r.put(&self.component.text());
        }
    }
    fn show_find_popup(&self) {
        let c = self.component;
        if let Some(menu) = self.data.menu.get() {
            menu.show_popup(c, 0, c.height());
            return;
        }
        let Some(recent) = self.data.recent.borrow().clone() else { return };
        let popup = Component::new_popup_menu();
        for s in recent.texts() {
            let item = Component::menu_item(&s);
            let this = self.clone();
            item.on_action(move |i| {
                this.component.set_text(&i.text());
                this.search(this.search_mode() == SearchMode::Regular);
            });
            popup.add(item);
        }
        if recent.is_empty() {
            let none = Component::menu_item("No Recent Searches");
            none.set_enabled(false);
            popup.add(none);
        } else {
            popup.add(Component::separator(HORIZONTAL));
            let clear = Component::menu_item("Clear Recent Searches");
            clear.on_action(move |_| recent.clear());
            popup.add(clear);
        }
        popup.add_popup_menu_listener(|p, e| {
            if e == PopupMenuEvent::WillBecomeInvisible {
                timer::invoke_later(move || p.dispose());
            }
        });
        popup.show_popup(c, 0, c.height());
    }
}

/// Sets the icons of a button, for example `SearchField.popupIcon` and `SearchField.popupRolloverIcon`.
fn set_icons(button: Component, prefix: &str) {
    let icon = |state: &str| {
        let name = format!("{prefix}{state}Icon");
        ui_manager::get_icon(&format!("SearchField.{}{}", name[..1].to_lowercase(), &name[1..]))
    };
    button.set_icon(icon(""));
    button.set_prop("rolloverIcon", icon("Rollover").map_or(Value::Null, Value::Icon));
    button.set_prop("pressedIcon", icon("Pressed").map_or(Value::Null, Value::Icon));
}
