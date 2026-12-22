//! Option panes (`JOptionPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::layout::{BorderLayout, CENTER};
use super::renderer::value_text;
use super::selection::SelectionMode;
use super::window;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::icons::Icon;
use crate::style_fields;
use crate::ui::component::{Component, Kind};
use crate::ui::event::{Event, MouseEventKind};
use crate::ui::flat::option_pane as ui;
use crate::ui::LayoutManager;
use crate::util::geom::Dimension;

/// Message types.
pub const ERROR_MESSAGE: i32 = 0;
pub const INFORMATION_MESSAGE: i32 = 1;
pub const WARNING_MESSAGE: i32 = 2;
pub const QUESTION_MESSAGE: i32 = 3;
pub const PLAIN_MESSAGE: i32 = -1;

/// Option types.
pub const DEFAULT_OPTION: i32 = -1;
pub const YES_NO_OPTION: i32 = 0;
pub const YES_NO_CANCEL_OPTION: i32 = 1;
pub const OK_CANCEL_OPTION: i32 = 2;

/// Results.
pub const YES_OPTION: i32 = 0;
pub const NO_OPTION: i32 = 1;
pub const CANCEL_OPTION: i32 = 2;
pub const OK_OPTION: i32 = 0;
pub const CLOSED_OPTION: i32 = -1;

style_fields! {
    /// Properties of option panes.
    pub struct OptionPaneProps {
        "messageType" message_type: i32 = PLAIN_MESSAGE,
        "optionType" option_type: i32 = DEFAULT_OPTION,
        "icon" icon: Option<Rc<dyn Icon>> = None,
        "wantsInput" wants_input: bool = false,
        "maxCharactersPerLine" max_characters_per_line: i32 = i32::MAX,
    }
}

/// Message of an option pane, or label of an option.
#[derive(Clone)]
pub enum Message {
    Text(String),
    Icon(Rc<dyn Icon>),
    Component(Component),
    /// Several messages, which are placed below each other.
    List(Vec<Message>),
}

impl From<&str> for Message {
    fn from(s: &str) -> Message {
        Message::Text(s.to_string())
    }
}
impl From<String> for Message {
    fn from(s: String) -> Message {
        Message::Text(s)
    }
}
impl From<Component> for Message {
    fn from(c: Component) -> Message {
        Message::Component(c)
    }
}
impl From<Rc<dyn Icon>> for Message {
    fn from(i: Rc<dyn Icon>) -> Message {
        Message::Icon(i)
    }
}
impl<T: Into<Message>> From<Vec<T>> for Message {
    fn from(v: Vec<T>) -> Message {
        Message::List(v.into_iter().map(Into::into).collect())
    }
}

type ValueListener = Rc<dyn Fn(Component, i32)>;
type Validator = Rc<dyn Fn(Component, i32) -> bool>;

/// Message, options and result of an option pane.
#[derive(Default)]
pub(crate) struct OptionPaneModel {
    pub message: RefCell<Option<Message>>,
    pub options: RefCell<Option<Vec<Message>>>,
    pub initial_option: Cell<Option<usize>>,
    pub selection_values: RefCell<Option<Vec<Value>>>,
    pub initial_selection_value: RefCell<Value>,
    pub input_value: RefCell<Option<Value>>,
    pub value: Cell<Option<i32>>,
    listeners: RefCell<Vec<ValueListener>>,
    validator: RefCell<Option<Validator>>,
}

pub(crate) fn init(c: Component) {
    c.set_model(Rc::new(OptionPaneModel::default()));
}
pub(crate) fn model(c: Component) -> Rc<OptionPaneModel> {
    c.model::<OptionPaneModel>().expect("option pane")
}

impl Component {
    /// Creates an option pane.
    pub fn option_pane(message: impl Into<Message>, message_type: i32, option_type: i32) -> Component {
        let c = Component::new(Kind::OptionPane);
        *model(c).message.borrow_mut() = Some(message.into());
        c.set_prop("messageType", message_type);
        c.set_prop("optionType", option_type);
        ui::rebuild(c);
        c
    }
    pub fn set_message(self, message: impl Into<Message>) {
        *model(self).message.borrow_mut() = Some(message.into());
        ui::rebuild(self);
    }
    pub fn message(self) -> Message {
        model(self).message.borrow().clone().unwrap_or(Message::List(Vec::new()))
    }
    /// Whether the user can enter or select a value.
    pub fn wants_input(self) -> bool {
        self.prop_bool("wantsInput")
    }
    /// Sets the options that the user can choose from; `None` for the buttons of the option type.
    pub fn set_options(self, options: Option<Vec<Message>>, initial: Option<usize>) {
        let m = model(self);
        *m.options.borrow_mut() = options;
        m.initial_option.set(initial);
        ui::rebuild(self);
    }
    /// Lets the user input a text, or choose one of the given values.
    pub fn set_wants_input(self, values: Option<Vec<Value>>, initial: Value) {
        let m = model(self);
        *m.selection_values.borrow_mut() = values;
        *m.initial_selection_value.borrow_mut() = initial;
        self.set_prop("wantsInput", true);
        ui::rebuild(self);
    }
    /// The value that the user has entered or selected.
    pub fn input_value(self) -> Option<Value> {
        model(self).input_value.borrow().clone()
    }
    /// Chosen option (e.g. [`YES_OPTION`]), or index of the chosen custom option;
    /// `None` if the user has not yet chosen an option.
    pub fn option_value(self) -> Option<i32> {
        model(self).value.get()
    }
    pub fn set_option_value(self, v: i32) {
        let m = model(self);
        let validator = m.validator.borrow().clone();
        if validator.is_some_and(|f| !f(self, v)) {
            return;
        }
        m.value.set(Some(v));
        let listeners = m.listeners.borrow().clone();
        for l in listeners {
            l(self, v);
        }
    }
    /// Sets a function that is invoked before the option value is changed. If it returns `false`, then the
    /// value is not changed and the dialog stays open (similar to overriding `JOptionPane.setValue()`).
    pub fn set_option_validator(self, f: impl Fn(Component, i32) -> bool + 'static) {
        *model(self).validator.borrow_mut() = Some(Rc::new(f));
    }
    /// Invoked if the user has chosen an option.
    pub fn on_option_value(self, f: impl Fn(Component, i32) + 'static) {
        model(self).listeners.borrow_mut().push(Rc::new(f));
    }
    /// Creates a modal dialog that contains this option pane and is closed
    /// if an option was chosen (`JOptionPane.createDialog()`).
    pub fn create_option_dialog(self, parent: Option<Component>, title: &str) -> Component {
        let d = window::dialog(parent.and_then(|p| p.window()), title, true);
        let content = window::content_pane(d);
        content.set_layout(Some(BorderLayout::new(0, 0)));
        content.add_with(self, Value::str(CENTER));
        d.set_prop("resizable", false);
        window::set_dialog_decoration_style(d, window_type(self));
        d.set_left_to_right(self.is_left_to_right());
        window::pack(d);
        window::set_location_relative_to(d, parent);
        self.on_option_value(move |c, _| {
            if d.is_alive() && d.is_visible() && c.window() == Some(d) {
                window::close(d);
            }
        });
        d
    }
}

/// `JRootPane.setWindowDecorationStyle()`
fn window_type(c: Component) -> i32 {
    use window::decoration::*;
    match c.prop_int("messageType") {
        ERROR_MESSAGE => ERROR_DIALOG,
        QUESTION_MESSAGE => QUESTION_DIALOG,
        WARNING_MESSAGE => WARNING_DIALOG,
        INFORMATION_MESSAGE => INFORMATION_DIALOG,
        _ => PLAIN_DIALOG,
    }
}

/// Shows an option pane in a dialog. The function returns immediately;
/// `on_close` is invoked with the chosen option when the dialog is closed.
pub fn show_dialog(pane: Component, parent: Option<Component>, title: &str, on_close: impl FnOnce(Component, i32) + 'static) -> Component {
    let d = pane.create_option_dialog(parent, title);
    let f = RefCell::new(Some(Box::new(on_close)));
    window::on_closed(d, move |d| {
        if let Some(f) = f.take() {
            f(pane, pane.option_value().unwrap_or(CLOSED_OPTION));
        }
        d.dispose();
    });
    window::show(d);
    ui::select_initial_value(pane);
    d
}

fn title(key: &str) -> String {
    ui_manager::get_string(key).unwrap_or_default()
}

/// `JOptionPane.showMessageDialog()`
pub fn show_message_dialog(parent: Option<Component>, message: impl Into<Message>, title: Option<&str>, message_type: i32) -> Component {
    let t = title.map(str::to_string).unwrap_or_else(|| self::title("OptionPane.messageDialogTitle"));
    show_dialog(Component::option_pane(message, message_type, DEFAULT_OPTION), parent, &t, |_, _| {})
}

/// `JOptionPane.showConfirmDialog()`
pub fn show_confirm_dialog(
    parent: Option<Component>,
    message: impl Into<Message>,
    title: Option<&str>,
    option_type: i32,
    message_type: i32,
    on_close: impl FnOnce(i32) + 'static,
) -> Component {
    let t = title.map(str::to_string).unwrap_or_else(|| self::title("OptionPane.titleText"));
    show_dialog(Component::option_pane(message, message_type, option_type), parent, &t, |_, v| on_close(v))
}

/// `JOptionPane.showInputDialog()`; `on_close` gets the entered text or the selected value.
pub fn show_input_dialog(
    parent: Option<Component>,
    message: impl Into<Message>,
    title: Option<&str>,
    message_type: i32,
    selection_values: Option<Vec<Value>>,
    initial: Value,
    on_close: impl FnOnce(Option<Value>) + 'static,
) -> Component {
    let t = title.map(str::to_string).unwrap_or_else(|| self::title("OptionPane.inputDialogTitle"));
    let p = Component::option_pane(message, message_type, OK_CANCEL_OPTION);
    p.set_wants_input(selection_values, initial);
    show_dialog(p, parent, &t, |p, _| on_close(p.input_value()))
}

/// `JOptionPane.showOptionDialog()`; `on_close` gets the index of the chosen option.
pub fn show_option_dialog(
    parent: Option<Component>,
    message: impl Into<Message>,
    title: &str,
    message_type: i32,
    options: Vec<Message>,
    initial: Option<usize>,
    on_close: impl FnOnce(i32) + 'static,
) -> Component {
    let p = Component::option_pane(message, message_type, DEFAULT_OPTION);
    p.set_options(Some(options), initial);
    show_dialog(p, parent, title, |_, v| on_close(v))
}

/// Creates the component for the input of the user.
/// Returns the input component and the component that should be added to the option pane.
pub(crate) fn create_input(c: Component) -> (Component, Component) {
    let m = model(c);
    let initial = m.initial_selection_value.borrow().clone();
    let values = m.selection_values.borrow().clone();
    let submit = move |_: Component| {
        if c.is_alive() {
            c.set_input_value_from_component();
            c.set_option_value(OK_OPTION);
        }
    };
    match values {
        Some(v) if v.len() < 20 => {
            let cb = Component::combo_box(v);
            cb.set_name(Some("OptionPane.comboBox"));
            if !initial.is_null() {
                cb.set_selected_item(initial);
            }
            (cb, cb)
        }
        Some(v) => {
            let index = v.iter().position(|x| *x == initial);
            let l = Component::list(v);
            l.set_name(Some("OptionPane.list"));
            l.set_prop("visibleRowCount", 10);
            l.set_selection_mode(SelectionMode::Single);
            let sp = Component::scroll_pane(l);
            sp.set_name(Some("OptionPane.scrollPane"));
            if let Some(i) = index {
                l.set_selected_index(Some(i));
                l.ensure_index_is_visible(i);
            }
            crate::ui::add_event_handler(
                l,
                Rc::new(move |l, e| {
                    if let Event::Mouse(e) = e {
                        if e.kind == MouseEventKind::Pressed && e.click_count == 2 && l.selected_index().is_some() {
                            submit(l);
                            return true;
                        }
                    }
                    false
                }),
            );
            (l, sp)
        }
        None => {
            let t = Component::text_field("", 20);
            t.set_name(Some("OptionPane.textField"));
            if !initial.is_null() {
                t.set_text(&value_text(&initial));
                t.select_all();
            }
            t.on_action(submit);
            (t, t)
        }
    }
}

impl Component {
    /// Takes over the value of the input component.
    pub(crate) fn set_input_value_from_component(self) {
        let v = ui::input_component(self).and_then(|i| match i.kind() {
            Kind::ComboBox => Some(i.selected_item()),
            Kind::List => i.selected_index().and_then(|x| i.list_item(x)),
            _ => Some(Value::str(&i.text())),
        });
        *model(self).input_value.borrow_mut() = v;
    }
}

/// Lays out messages below each other (used instead of `GridBagLayout`).
/// Scroll panes and panels take the available height.
pub(crate) struct MessageLayout {
    pub gap: i32,
}

impl MessageLayout {
    fn size(&self, p: Component, f: fn(Component) -> Dimension) -> Dimension {
        let mut d = Dimension::default();
        for s in p.children().into_iter().filter(|c| c.is_visible()).map(f) {
            d.width = d.width.max(s.width);
            d.height += s.height + self.gap;
        }
        let i = p.insets();
        Dimension::new(d.width + i.width(), d.height + i.height())
    }
}

impl LayoutManager for MessageLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, Component::preferred_size)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, Component::minimum_size)
    }
    fn layout_container(&self, p: Component) {
        let i = p.insets();
        let (w, h) = (p.width() - i.width(), p.height() - i.height());
        let pref = self.preferred_layout_size(p);
        let use_min = p.width() < pref.width || p.height() < pref.height;
        let ch: Vec<Component> = p.children().into_iter().filter(|c| c.is_visible()).collect();
        let mut heights: Vec<i32> = ch.iter().map(|c| if use_min { c.minimum_size() } else { c.preferred_size() }.height).collect();
        let extra = h - heights.iter().map(|x| x + self.gap).sum::<i32>();
        let grow: Vec<usize> = (0..ch.len()).filter(|i| matches!(ch[*i].kind(), Kind::ScrollPane | Kind::Panel)).collect();
        let mut y = i.top;
        if grow.is_empty() {
            y += extra / 2;
        } else {
            let mut rest = extra;
            for (k, g) in grow.iter().enumerate() {
                let e = rest / (grow.len() - k) as i32;
                heights[*g] = (heights[*g] + e).max(0);
                rest -= e;
            }
        }
        for (c, ch) in ch.iter().zip(heights) {
            c.set_bounds_xywh(i.left, y, w, ch);
            y += ch + self.gap;
        }
    }
}
