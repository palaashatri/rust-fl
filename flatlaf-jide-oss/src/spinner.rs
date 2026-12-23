//! Spinners for points and dates (package `com.jidesoft.spinner`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::spinner::{self, CalendarField, DateModel, DateTime, SpinnerModel};
use flatlaf::swing::text::Formatter;
use flatlaf::ui::event::Event;
use flatlaf::ui::add_event_handler;
use flatlaf::{Component, Point, Value};

/// Coordinate of a point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointField {
    #[default]
    X,
    Y,
}

/// Converts points to and from texts like `(1, 2)`. The parentheses are optional when parsing.
#[derive(Clone, Copy, Debug, Default)]
pub struct PointFormatter;

impl Formatter for PointFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        let s = s.trim();
        let s = s.strip_prefix('(').unwrap_or(s);
        let s = s.strip_suffix(')').unwrap_or(s);
        let mut n = s.split(',').map(|n| n.trim().parse::<i32>().ok());
        let p = Point::new(n.next()??, n.next()??);
        n.next().is_none().then(|| Value::Object(Rc::new(p)))
    }
    fn value_to_string(&self, v: &Value) -> String {
        v.as_object::<Point>().map(|p| format!("({}, {})", p.x, p.y)).unwrap_or_default()
    }
}

/// Model for points. The next and the previous value differ in one of the coordinates.
#[derive(Debug, Default)]
pub struct SpinnerPointModel {
    point: Cell<Point>,
    field: Cell<PointField>,
}

impl SpinnerPointModel {
    pub fn new(p: Point) -> SpinnerPointModel {
        SpinnerPointModel { point: Cell::new(p), field: Cell::default() }
    }
    pub fn point(&self) -> Point {
        self.point.get()
    }
    /// Coordinate that is changed by [`SpinnerModel::next_value`].
    pub fn field(&self) -> PointField {
        self.field.get()
    }
    pub fn set_field(&self, f: PointField) {
        self.field.set(f);
    }
    fn step(&self, n: i32) -> Option<Value> {
        let mut p = self.point.get();
        let v = if self.field.get() == PointField::X { &mut p.x } else { &mut p.y };
        *v = v.checked_add(n)?;
        Some(Value::Object(Rc::new(p)))
    }
}

impl SpinnerModel for SpinnerPointModel {
    fn value(&self) -> Value {
        Value::Object(Rc::new(self.point.get()))
    }
    fn set_value(&self, v: &Value) -> bool {
        v.as_object::<Point>().map(|p| self.point.set(*p)).is_some()
    }
    fn next_value(&self) -> Option<Value> {
        self.step(1)
    }
    fn previous_value(&self) -> Option<Value> {
        self.step(-1)
    }
    fn formatter(self: Rc<Self>) -> Option<Rc<dyn Formatter>> {
        Some(Rc::new(PointFormatter))
    }
    fn columns(&self) -> i32 {
        8
    }
    fn before_step(&self, editor: Component) {
        let comma = editor.text().chars().position(|c| c == ',').unwrap_or(0);
        self.field.set(if editor.selection_start() <= comma + 1 { PointField::X } else { PointField::Y });
    }
    fn after_step(&self, editor: Component) {
        let text: Vec<char> = editor.text().chars().collect();
        let comma = text.iter().position(|c| *c == ',').unwrap_or(0);
        match self.field.get() {
            PointField::X => editor.select(1, comma),
            PointField::Y => editor.select(comma + 2, text.len() - 1),
        }
    }
}

pub(crate) struct PointData {
    model: Rc<SpinnerPointModel>,
}

component_type! {
    /// A spinner for points. The buttons and arrow keys change the coordinate at the caret.
    PointSpinner, PointData
}

impl PointSpinner {
    pub fn new(p: Point) -> PointSpinner {
        let model = Rc::new(SpinnerPointModel::new(p));
        PointSpinner::attach(Component::spinner(model.clone()), PointData { model })
    }
    pub fn model(&self) -> Rc<SpinnerPointModel> {
        self.data.model.clone()
    }
    pub fn point(&self) -> Point {
        self.data.model.point()
    }
    pub fn set_point(&self, p: Point) {
        self.component.set_spinner_value(Value::Object(Rc::new(p)));
    }
}

pub(crate) struct DateData {
    options: RefCell<Options>,
}

#[derive(Clone)]
struct Options {
    pattern: String,
    lenient: bool,
    overwrite_mode: bool,
    commits_on_valid_edit: bool,
    allows_invalid: bool,
    range: (Option<DateTime>, Option<DateTime>),
}

component_type! {
    /// A spinner for dates and times. The buttons and arrow keys change the field at the caret.
    ///
    /// Typed characters replace the characters at the caret, the value is set after each edit, and edits that would
    /// make the text invalid are rejected. All of this can be switched off.
    DateSpinner, DateData
}

macro_rules! option {
    ($(#[$m:meta])* $get:ident, $set:ident, $field:ident) => {
        $(#[$m])*
        pub fn $get(&self) -> bool {
            self.data.options.borrow().$field
        }
        pub fn $set(&self, v: bool) {
            self.data.options.borrow_mut().$field = v;
            self.update();
        }
    };
}

impl DateSpinner {
    /// Creates a spinner. The pattern is the same as in `java.text.SimpleDateFormat`, e.g. `yyyy/MM/dd HH:mm`.
    pub fn new(pattern: &str, value: DateTime) -> DateSpinner {
        let o = Options { pattern: pattern.to_string(), lenient: false, overwrite_mode: true, commits_on_valid_edit: true, allows_invalid: false, range: (None, None) };
        let model = create_model(&o, value);
        DateSpinner::attach(Component::spinner(model), DateData { options: RefCell::new(o) })
    }
    pub fn date(&self) -> DateTime {
        self.component.spinner_value().as_object::<DateTime>().copied().unwrap_or_else(|| DateTime::from_unix(0))
    }
    pub fn set_date(&self, d: DateTime) {
        self.component.set_spinner_value(Value::Object(Rc::new(d)));
    }
    pub fn set_format(&self, pattern: &str) {
        self.data.options.borrow_mut().pattern = pattern.to_string();
        self.update();
    }
    /// Sets minimum and maximum.
    pub fn set_range(&self, min: Option<DateTime>, max: Option<DateTime>) {
        self.data.options.borrow_mut().range = (min, max);
        self.update();
    }
    option! {
        /// Whether typed characters replace existing characters.
        is_overwrite_mode, set_overwrite_mode, overwrite_mode
    }
    option! {
        /// Whether the value is set after each edit. Otherwise it is set with the Enter key or if the focus is lost.
        is_commits_on_valid_edit, set_commits_on_valid_edit, commits_on_valid_edit
    }
    option! {
        /// Whether the text may be invalid while editing.
        is_allows_invalid, set_allows_invalid, allows_invalid
    }
    option! {
        /// Whether e.g. February 30 is accepted and means March 1 or 2.
        is_lenient, set_lenient, lenient
    }
    fn update(&self) {
        let m = create_model(&self.data.options.borrow(), self.date());
        self.component.set_spinner_model(m);
    }
}

fn create_model(o: &Options, value: DateTime) -> Rc<DateModel> {
    let m = DateModel::new(value, CalendarField::Day).with_pattern(&o.pattern).with_lenient(o.lenient).with_range(o.range.0, o.range.1);
    Rc::new(m.with_editing_options(o.overwrite_mode, o.commits_on_valid_edit, !o.allows_invalid))
}

/// Whether the wheel changes the value; the event handler is installed only once.
const WHEEL_SUPPORT: &str = "JideSwing.spinnerWheelSupport";

/// Changes the value of a spinner by one step if the mouse wheel is rotated over it (`SpinnerWheelSupport`).
pub fn install_mouse_wheel_support(spinner: Component) {
    if spinner.client_property(WHEEL_SUPPORT).is_null() {
        add_event_handler(
            spinner,
            Rc::new(|c, e| match e {
                Event::Wheel(w) if w.delta_y != 0.0 && c.client_property(WHEEL_SUPPORT) == Value::Bool(true) => {
                    spinner::step(c, w.delta_y < 0.0);
                    true
                }
                _ => false,
            }),
        );
    }
    spinner.put_client_property(WHEEL_SUPPORT, Value::Bool(true));
}
pub fn uninstall_mouse_wheel_support(spinner: Component) {
    if !spinner.client_property(WHEEL_SUPPORT).is_null() {
        spinner.put_client_property(WHEEL_SUPPORT, Value::Bool(false));
    }
}
