//! A panel with a pocket calculator (`Calculator`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind};
use flatlaf::ui::LayoutManager;
use flatlaf::util::ui_scale::scale;
use flatlaf::{Component, Dimension, Insets, Value};

/// Arithmetic operator of a [`Calculator`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Add,
    Minus,
    Multiply,
    Divide,
}

impl Operator {
    fn from_char(c: char) -> Option<Operator> {
        match c {
            '+' => Some(Operator::Add),
            '-' => Some(Operator::Minus),
            '*' => Some(Operator::Multiply),
            '/' => Some(Operator::Divide),
            _ => None,
        }
    }
    fn apply(self, a: f64, b: f64) -> f64 {
        match self {
            Operator::Add => a + b,
            Operator::Minus => a - b,
            Operator::Multiply => a * b,
            Operator::Divide => a / b,
        }
    }
}

/// Clears the calculator, for [`Calculator::input`].
pub const CHAR_CLEAR: char = 'c';
/// Changes the sign.
pub const CHAR_NEGATIVE: char = '!';
/// Removes the last digit.
pub const CHAR_BACKSPACE: char = '\u{8}';

struct Data {
    display: RefCell<String>,
    result: Cell<f64>,
    operator: Cell<Option<Operator>>,
    /// second operand, for pressing `=` again
    last_operand: Cell<Option<f64>>,
    /// whether the next digit starts a new number
    new_number: Cell<bool>,
    calculated: Cell<bool>,
    overflow: Cell<bool>,
    button_size: Cell<Dimension>,
    gap: Cell<i32>,
    keys_registered: RefCell<Vec<Component>>,
    #[allow(clippy::type_complexity)]
    format: RefCell<Option<Rc<dyn Fn(f64) -> String>>>,
}

component_type! {
    /// The buttons of a pocket calculator, without a display. The number is the [display text](Calculator::display_text),
    /// which fires the property change `"displayText"` and change events. Fires an action event if `=` is pressed.
    Calculator, Data
}

/// Text and input character of the buttons, with column, row and number of columns.
const BUTTONS: &[(&str, char, i32, i32, i32)] = &[
    ("7", '7', 0, 0, 1),
    ("8", '8', 1, 0, 1),
    ("9", '9', 2, 0, 1),
    ("/", '/', 3, 0, 1),
    ("4", '4', 0, 1, 1),
    ("5", '5', 1, 1, 1),
    ("6", '6', 2, 1, 1),
    ("*", '*', 3, 1, 1),
    ("1", '1', 0, 2, 1),
    ("2", '2', 1, 2, 1),
    ("3", '3', 2, 2, 1),
    ("-", '-', 3, 2, 1),
    ("0", '0', 0, 3, 1),
    (".", '.', 1, 3, 1),
    ("\u{b1}", CHAR_NEGATIVE, 2, 3, 1),
    ("+", '+', 3, 3, 1),
    ("C", CHAR_CLEAR, 0, 4, 1),
    ("\u{2190}", CHAR_BACKSPACE, 1, 4, 1),
    ("=", '=', 2, 4, 2),
];

impl Calculator {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Calculator {
        let c = Component::panel(Rc::new(CalculatorLayout));
        let data = Data {
            display: RefCell::default(),
            result: Cell::new(0.0),
            operator: Cell::new(None),
            last_operand: Cell::new(None),
            new_number: Cell::new(true),
            calculated: Cell::new(false),
            overflow: Cell::new(false),
            button_size: Cell::new(Dimension::new(24, 24)),
            gap: Cell::new(2),
            keys_registered: RefCell::default(),
            format: RefCell::default(),
        };
        let calculator = Calculator::attach(c, data);
        for &(text, input, ..) in BUTTONS {
            let b = Component::button(text);
            b.set_prop("margin", Insets::new(0, 0, 0, 0));
            b.put_client_property("requestFocusEnabled", false);
            b.set_focusable(false);
            b.put_client_property("JButton.squareSize", true);
            b.on_action(move |_| {
                if let Some(calculator) = Calculator::of(c) {
                    calculator.input(input);
                }
            });
            c.add(b);
        }
        calculator
    }
    /// Text for the display. Empty at the beginning, `E` for errors like a division by zero.
    pub fn display_text(&self) -> String {
        self.data.display.borrow().clone()
    }
    pub fn set_display_text(&self, t: &str) {
        let old = self.data.display.replace(t.to_string());
        if old != t {
            self.component.fire_property_change("displayText", &Value::str(&old), &Value::str(t));
            self.component.fire(ListenerKind::Change);
        }
    }
    pub fn result(&self) -> f64 {
        self.data.result.get()
    }
    pub fn operator(&self) -> Option<Operator> {
        self.data.operator.get()
    }
    /// Whether the result is not a number.
    pub fn is_overflow(&self) -> bool {
        self.data.overflow.get()
    }
    /// Whether the display shows a result.
    pub fn is_result_calculated(&self) -> bool {
        self.data.calculated.get()
    }
    /// Sets the number to start with, which is replaced by the next digit.
    pub fn set_initial_value(&self, v: &str) {
        self.clear();
        self.set_display_text(v);
        self.data.new_number.set(true);
    }
    /// Sets the function that converts results to text.
    pub fn set_display_format(&self, f: impl Fn(f64) -> String + 'static) {
        *self.data.format.borrow_mut() = Some(Rc::new(f));
    }
    /// Unscaled size of the buttons.
    pub fn button_size(&self) -> Dimension {
        self.data.button_size.get()
    }
    pub fn set_button_size(&self, d: Dimension) {
        self.data.button_size.set(d);
        self.component.revalidate();
    }
    pub fn button_gap(&self) -> i32 {
        self.data.gap.get()
    }
    pub fn set_button_gap(&self, gap: i32) {
        self.data.gap.set(gap);
        self.component.revalidate();
    }

    fn number(&self) -> f64 {
        self.data.display.borrow().parse().unwrap_or(0.0)
    }
    fn show_result(&self, r: f64) {
        self.data.result.set(r);
        self.data.new_number.set(true);
        if r.is_finite() {
            let format = self.data.format.borrow().clone();
            self.set_display_text(&format.map_or_else(|| r.to_string(), |f| f(r)));
        } else {
            self.data.result.set(f64::NAN);
            self.data.overflow.set(true);
            self.set_display_text("E");
        }
    }
    pub fn clear(&self) {
        let d = &self.data;
        d.result.set(0.0);
        d.operator.set(None);
        d.last_operand.set(None);
        d.new_number.set(true);
        d.calculated.set(false);
        d.overflow.set(false);
        self.set_display_text("0");
    }
    /// Computes the result, like the button `=`.
    pub fn commit(&self) {
        self.input('=');
    }
    /// Handles a button: a digit, `.`, an operator, `=`, [`CHAR_CLEAR`], [`CHAR_NEGATIVE`] or [`CHAR_BACKSPACE`].
    pub fn input(&self, c: char) {
        let d = &self.data;
        if c == CHAR_CLEAR {
            self.clear();
            return;
        }
        if d.overflow.get() {
            return;
        }
        match c {
            '0'..='9' | '.' => {
                if d.calculated.replace(false) {
                    d.operator.set(None);
                }
                let mut t = if d.new_number.replace(false) { String::new() } else { self.display_text() };
                if c != '.' || !t.contains('.') {
                    t.push(c);
                }
                self.set_display_text(&t);
            }
            CHAR_NEGATIVE => {
                let t = self.display_text();
                if !t.is_empty() {
                    self.set_display_text(&t.strip_prefix('-').map_or_else(|| format!("-{t}"), str::to_string));
                    d.result.set(if d.calculated.get() { -d.result.get() } else { d.result.get() });
                }
            }
            CHAR_BACKSPACE => {
                if !d.new_number.get() {
                    let mut t = self.display_text();
                    t.pop();
                    self.set_display_text(&t);
                }
            }
            '=' => {
                let Some(op) = d.operator.get() else { return };
                let operand = if d.calculated.get() { d.last_operand.get().unwrap_or(0.0) } else { self.number() };
                d.last_operand.set(Some(operand));
                d.calculated.set(true);
                self.show_result(op.apply(d.result.get(), operand));
                if d.overflow.get() {
                    d.calculated.set(false);
                }
                self.component.fire(ListenerKind::Action);
            }
            _ => {
                let Some(op) = Operator::from_char(c) else { return };
                if d.calculated.get() {
                    // continue with the result
                } else if d.operator.get().is_none() {
                    d.result.set(self.number());
                } else if d.new_number.get() {
                    // a second operator without a number between is ignored
                    return;
                } else {
                    // e.g. the second operator of 1 + 2 + 3
                    let r = d.operator.get().map_or(0.0, |o| o.apply(d.result.get(), self.number()));
                    self.show_result(r);
                }
                d.calculated.set(false);
                d.new_number.set(true);
                d.operator.set(Some(op));
            }
        }
    }

    /// Whether a key can be used as input.
    pub fn is_valid_key_event(e: &KeyEvent) -> bool {
        Calculator::input_of(e).is_some()
    }
    fn input_of(e: &KeyEvent) -> Option<char> {
        match e.kind {
            KeyEventKind::Typed => match e.ch? {
                c @ ('0'..='9' | '.' | '+' | '-' | '*' | '/' | '=' | CHAR_NEGATIVE) => Some(c),
                'c' | 'C' if e.modifiers == 0 => Some(CHAR_CLEAR),
                ',' => Some('.'),
                _ => None,
            },
            KeyEventKind::Pressed => match e.key.as_str() {
                "ENTER" => Some('='),
                "BACK_SPACE" => Some(CHAR_BACKSPACE),
                "DELETE" => Some(CHAR_CLEAR),
                _ => None,
            },
            _ => None,
        }
    }
    /// Controls the calculator with the keys that are typed while a component or one of its descendants is focused.
    pub fn register_keyboard_actions(&self, c: Component) {
        if self.data.keys_registered.borrow().contains(&c) {
            return;
        }
        self.data.keys_registered.borrow_mut().push(c);
        // the handler of an earlier registration is still installed
        let installed = format!("__jide.calculator.{:p}", Rc::as_ptr(&self.data));
        if c.client_property_bool(&installed, false) {
            return;
        }
        c.put_client_property(&installed, true);
        let data = Rc::downgrade(&self.data);
        let calculator = self.component;
        flatlaf::ui::add_event_handler(
            c,
            Rc::new(move |c, e| {
                let (Some(d), Event::Key(k)) = (data.upgrade(), e) else { return false };
                if !d.keys_registered.borrow().contains(&c) || !calculator.is_alive() {
                    return false;
                }
                match (Calculator::input_of(k), Calculator::of(calculator)) {
                    (Some(input), Some(calculator)) => {
                        calculator.input(input);
                        true
                    }
                    _ => false,
                }
            }),
        );
    }
    pub fn unregister_keyboard_actions(&self, c: Component) {
        self.data.keys_registered.borrow_mut().retain(|k| *k != c);
    }
}

struct CalculatorLayout;

impl LayoutManager for CalculatorLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        let Some(c) = Calculator::of(parent) else { return Dimension::default() };
        let (d, gap, i) = (c.button_size(), scale(c.button_gap()), parent.insets());
        Dimension::new(4 * scale(d.width) + 3 * gap + i.width(), 5 * scale(d.height) + 4 * gap + i.height())
    }
    fn layout_container(&self, parent: Component) {
        let Some(c) = Calculator::of(parent) else { return };
        let (d, gap, i) = (c.button_size(), scale(c.button_gap()), parent.insets());
        let (w, h) = (scale(d.width), scale(d.height));
        for (b, &(_, _, column, row, columns)) in parent.children().into_iter().zip(BUTTONS) {
            b.set_bounds_xywh(i.left + column * (w + gap), i.top + row * (h + gap), columns * (w + gap) - gap, h);
        }
    }
}
