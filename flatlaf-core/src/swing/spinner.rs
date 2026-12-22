//! Spinners (`JSpinner`, `SpinnerNumberModel`, `SpinnerListModel`, `SpinnerDateModel`
//! and `BasicSpinnerUI`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::constants::*;
use super::renderer::value_text;
use super::text::Formatter;
use crate::defaults::value::Value;
use crate::style_fields;
use crate::ui::component::{Component, Kind, ListenerKind};

/// Layout constraint of the editor.
pub const EDITOR: &str = "Editor";

style_fields! {
    /// Properties of spinners.
    pub struct SpinnerProps {
        "toolTipText" tool_tip_text: Option<String> = None,
    }
}

/// `SpinnerModel`
pub trait SpinnerModel {
    fn value(&self) -> Value;
    /// Sets the value; returns `false` if the value is not allowed.
    fn set_value(&self, v: &Value) -> bool;
    fn next_value(&self) -> Option<Value>;
    fn previous_value(&self) -> Option<Value>;
    /// Formatter for the editor; `None` for a read-only editor.
    fn formatter(self: Rc<Self>) -> Option<Rc<dyn Formatter>>;
    /// Columns of the editor.
    fn columns(&self) -> i32 {
        0
    }
    fn alignment(&self) -> i32 {
        LEADING
    }
}

/// Formats a number like `DecimalFormat` with pattern `#,##0.###`.
pub fn format_decimal(v: f64, max_fraction: usize, grouping: bool) -> String {
    let s = format!("{:.*}", max_fraction, v.abs());
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let frac = frac.trim_end_matches('0');
    let mut out = String::new();
    if v < 0.0 && (int != "0" || !frac.is_empty()) {
        out.push('-');
    }
    for (i, ch) in int.chars().enumerate() {
        if grouping && i > 0 && (int.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if !frac.is_empty() {
        out.push('.');
        out.push_str(frac);
    }
    out
}

/// Model for numbers (`SpinnerNumberModel`).
pub struct NumberModel {
    value: Cell<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: f64,
    integer: bool,
}

impl Default for NumberModel {
    fn default() -> Self {
        NumberModel::int(0, None, None, 1)
    }
}

impl NumberModel {
    pub fn int(value: i32, min: Option<i32>, max: Option<i32>, step: i32) -> NumberModel {
        NumberModel { value: Cell::new(value as f64), min: min.map(f64::from), max: max.map(f64::from), step: step as f64, integer: true }
    }
    pub fn float(value: f64, min: Option<f64>, max: Option<f64>, step: f64) -> NumberModel {
        NumberModel { value: Cell::new(value), min, max, step, integer: false }
    }
    fn to_value(&self, v: f64) -> Value {
        if self.integer {
            Value::Int(v as i32)
        } else {
            Value::Object(Rc::new(v))
        }
    }
    fn number(v: &Value) -> Option<f64> {
        v.as_object::<f64>().copied().or(match v {
            Value::Int(i) => Some(*i as f64),
            Value::Float(f) => Some(*f as f64),
            _ => None,
        })
    }
    fn step_by(&self, d: f64) -> Option<Value> {
        let n = self.value.get() + d;
        (self.min.is_none_or(|m| n >= m) && self.max.is_none_or(|m| n <= m)).then(|| self.to_value(n))
    }
}

struct NumberFormatter {
    integer: bool,
    min: Option<f64>,
    max: Option<f64>,
}

impl Formatter for NumberFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        let v: f64 = s.trim().replace(',', "").parse().ok()?;
        if !v.is_finite() || self.min.is_some_and(|m| v < m) || self.max.is_some_and(|m| v > m) {
            return None;
        }
        Some(if self.integer { Value::Int(v as i32) } else { Value::Object(Rc::new(v)) })
    }
    fn value_to_string(&self, v: &Value) -> String {
        NumberModel::number(v).map(|n| format_decimal(n, 3, true)).unwrap_or_default()
    }
}

impl SpinnerModel for NumberModel {
    fn value(&self) -> Value {
        self.to_value(self.value.get())
    }
    fn set_value(&self, v: &Value) -> bool {
        match NumberModel::number(v) {
            Some(n) => {
                self.value.set(n);
                true
            }
            None => false,
        }
    }
    fn next_value(&self) -> Option<Value> {
        self.step_by(self.step)
    }
    fn previous_value(&self) -> Option<Value> {
        self.step_by(-self.step)
    }
    fn formatter(self: Rc<Self>) -> Option<Rc<dyn Formatter>> {
        Some(Rc::new(NumberFormatter { integer: self.integer, min: self.min, max: self.max }))
    }
    fn columns(&self) -> i32 {
        let len = |v: Option<f64>| v.map(|v| format_decimal(v, 3, true).chars().count()).unwrap_or(0);
        len(self.min).max(len(self.max)) as i32
    }
    fn alignment(&self) -> i32 {
        RIGHT
    }
}

/// Model for a list of values (`SpinnerListModel`).
pub struct ListModel {
    items: Vec<Value>,
    index: Cell<usize>,
}

impl ListModel {
    pub fn new<T: Into<Value>>(items: impl IntoIterator<Item = T>) -> ListModel {
        ListModel { items: items.into_iter().map(Into::into).collect(), index: Cell::new(0) }
    }
}

struct ListFormatter(Rc<ListModel>);

impl Formatter for ListFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        self.0.items.iter().find(|v| value_text(v) == s).cloned()
    }
    fn value_to_string(&self, v: &Value) -> String {
        value_text(v)
    }
}

impl SpinnerModel for ListModel {
    fn value(&self) -> Value {
        self.items.get(self.index.get()).cloned().unwrap_or(Value::Null)
    }
    fn set_value(&self, v: &Value) -> bool {
        match self.items.iter().position(|x| x == v) {
            Some(i) => {
                self.index.set(i);
                true
            }
            None => false,
        }
    }
    fn next_value(&self) -> Option<Value> {
        self.items.get(self.index.get() + 1).cloned()
    }
    fn previous_value(&self) -> Option<Value> {
        self.items.get(self.index.get().checked_sub(1)?).cloned()
    }
    fn formatter(self: Rc<Self>) -> Option<Rc<dyn Formatter>> {
        Some(Rc::new(ListFormatter(self)))
    }
}

/// A date and time without time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DateTime {
    pub year: i32,
    /// 1 - 12
    pub month: u32,
    /// 1 - 31
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl DateTime {
    /// Days since 1970-01-01.
    fn days(&self) -> i64 {
        let y = self.year as i64 - (self.month <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + self.day as i64 - 1;
        era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
    }
    /// Seconds since 1970-01-01.
    pub fn to_unix(&self) -> i64 {
        self.days() * 86400 + self.hour as i64 * 3600 + self.minute as i64 * 60 + self.second as i64
    }
    pub fn from_unix(t: i64) -> DateTime {
        let z = t.div_euclid(86400) + 719468;
        let s = t.rem_euclid(86400) as u32;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
        DateTime { year: (yoe + era * 400) as i32 + (month <= 2) as i32, month, day: (doy - (153 * mp + 2) / 5 + 1) as u32, hour: s / 3600, minute: s / 60 % 60, second: s % 60 }
    }
    fn add_months(&self, n: i32) -> DateTime {
        let m = self.year * 12 + self.month as i32 - 1 + n;
        let mut d = DateTime { year: m.div_euclid(12), month: m.rem_euclid(12) as u32 + 1, ..*self };
        let next = DateTime { day: 1, ..d }.days();
        let days = DateTime { year: d.year + (d.month == 12) as i32, month: d.month % 12 + 1, day: 1, ..d }.days() - next;
        d.day = d.day.min(days as u32);
        d
    }
}

/// Calendar field changed by a date spinner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarField {
    Year,
    Month,
    Day,
    Hour,
    Minute,
}

/// Model for dates (`SpinnerDateModel`).
pub struct DateModel {
    value: Cell<DateTime>,
    pub field: CalendarField,
}

impl DateModel {
    pub fn new(value: DateTime, field: CalendarField) -> DateModel {
        DateModel { value: Cell::new(value), field }
    }
    fn step(&self, n: i32) -> Value {
        let v = self.value.get();
        let secs = |s: i64| DateTime::from_unix(v.to_unix() + s * n as i64);
        let d = match self.field {
            CalendarField::Year => v.add_months(12 * n),
            CalendarField::Month => v.add_months(n),
            CalendarField::Day => secs(86400),
            CalendarField::Hour => secs(3600),
            CalendarField::Minute => secs(60),
        };
        Value::Object(Rc::new(d))
    }
}

struct DateFormatter;

/// Formats as `M/d/yy, h:mm a` (US locale).
impl Formatter for DateFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        let (date, time) = s.trim().split_once([',', ' '])?;
        let mut d = date.split('/').map(|x| x.trim().parse::<i32>().ok());
        let (month, day, year) = (d.next()??, d.next()??, d.next()??);
        let time = time.trim_start_matches(',').trim().to_uppercase();
        let (t, pm) = match time.strip_suffix("PM") {
            Some(t) => (t, true),
            None => (time.strip_suffix("AM")?, false),
        };
        let (h, m) = t.trim().split_once(':')?;
        let (h, m): (u32, u32) = (h.parse().ok()?, m.trim().parse().ok()?);
        if !(1..=12).contains(&month) || !(1..=31).contains(&day) || !(1..=12).contains(&h) || m > 59 {
            return None;
        }
        let year = if year < 100 { if year < 70 { 2000 + year } else { 1900 + year } } else { year };
        Some(Value::Object(Rc::new(DateTime { year, month: month as u32, day: day as u32, hour: h % 12 + if pm { 12 } else { 0 }, minute: m, second: 0 })))
    }
    fn value_to_string(&self, v: &Value) -> String {
        let Some(d) = v.as_object::<DateTime>() else { return String::new() };
        let h = if d.hour % 12 == 0 { 12 } else { d.hour % 12 };
        format!("{}/{}/{:02}, {}:{:02} {}", d.month, d.day, d.year.rem_euclid(100), h, d.minute, if d.hour >= 12 { "PM" } else { "AM" })
    }
}

impl SpinnerModel for DateModel {
    fn value(&self) -> Value {
        Value::Object(Rc::new(self.value.get()))
    }
    fn set_value(&self, v: &Value) -> bool {
        match v.as_object::<DateTime>() {
            Some(d) => {
                self.value.set(*d);
                true
            }
            None => false,
        }
    }
    fn next_value(&self) -> Option<Value> {
        Some(self.step(1))
    }
    fn previous_value(&self) -> Option<Value> {
        Some(self.step(-1))
    }
    fn formatter(self: Rc<Self>) -> Option<Rc<dyn Formatter>> {
        Some(Rc::new(DateFormatter))
    }
    fn columns(&self) -> i32 {
        0
    }
}

struct State {
    model: RefCell<Rc<dyn SpinnerModel>>,
    updating: Cell<bool>,
}

pub(crate) fn init(c: Component) {
    c.set_model(Rc::new(State { model: RefCell::new(Rc::new(NumberModel::int(0, None, None, 1))), updating: Cell::new(false) }));
}

fn state(c: Component) -> Rc<State> {
    c.model::<State>().expect("spinner model")
}

/// Creates the editor for the current model.
pub(crate) fn create_editor(c: Component) {
    if c.spinner_editor().is_some() {
        return;
    }
    let m = state(c).model.borrow().clone();
    let e = Component::new(Kind::FormattedTextField);
    e.set_name(Some("Spinner.formattedTextField"));
    match m.clone().formatter() {
        Some(f) => e.set_formatter(Some(f)),
        None => e.set_editable(false),
    }
    e.set_field_value(m.value());
    e.set_prop("columns", m.columns());
    e.set_prop("horizontalAlignment", m.alignment());
    e.on_change(move |e| {
        // text field value changed
        if let Some(sp) = e.parent().filter(|p| p.kind() == Kind::Spinner) {
            let st = state(sp);
            if !st.updating.get() && !sp.set_spinner_value(e.field_value()) {
                e.set_field_value(sp.spinner_value());
            }
        }
    });
    e.set_enabled(c.is_enabled());
    c.set_spinner_editor(e);
}

impl Component {
    /// Creates a spinner.
    pub fn spinner(m: Rc<dyn SpinnerModel>) -> Component {
        let c = Component::new(Kind::Spinner);
        c.set_spinner_model(m);
        c
    }
    pub fn spinner_model(self) -> Rc<dyn SpinnerModel> {
        state(self).model.borrow().clone()
    }
    pub fn set_spinner_model(self, m: Rc<dyn SpinnerModel>) {
        *state(self).model.borrow_mut() = m;
        if let Some(e) = self.spinner_editor() {
            e.dispose();
        }
        create_editor(self);
        self.fire(ListenerKind::Change);
    }
    pub fn spinner_value(self) -> Value {
        self.spinner_model().value()
    }
    /// Sets the value and updates the editor; returns `false` if the value is not allowed.
    pub fn set_spinner_value(self, v: Value) -> bool {
        let st = state(self);
        let m = self.spinner_model();
        let old = m.value();
        if !m.set_value(&v) {
            return false;
        }
        st.updating.set(true);
        if let Some(e) = self.spinner_editor().filter(|e| e.kind() == Kind::FormattedTextField) {
            e.set_field_value(m.value());
        }
        st.updating.set(false);
        if value_text(&old) != value_text(&m.value()) || matches!(old, Value::Object(_)) {
            self.fire(ListenerKind::Change);
        }
        true
    }
    pub fn spinner_editor(self) -> Option<Component> {
        self.children().into_iter().find(|c| c.layout_constraints().is_some_and(|k| k.as_str() == Some(EDITOR)))
    }
    /// Replaces the editor component.
    pub fn set_spinner_editor(self, e: Component) {
        let old = self.spinner_editor();
        if let Some(o) = old {
            self.remove(o);
        }
        self.add_with(e, Value::str(EDITOR));
        self.fire_property_change("editor", &Value::Null, &Value::Object(Rc::new(e)));
        self.revalidate();
        self.repaint();
    }
}

/// Text field of the spinner editor (the editor itself or its first text field child).
pub fn editor_text_field(c: Component) -> Option<Component> {
    let e = c.spinner_editor()?;
    if e.kind().is_text_field() {
        return Some(e);
    }
    e.children().into_iter().find(|x| x.kind().is_text_field())
}

/// Changes the value to the next or previous value (`BasicSpinnerUI.ArrowButtonHandler`).
pub fn step(c: Component, next: bool) {
    if !c.is_enabled() {
        return;
    }
    if let Some(e) = editor_text_field(c).filter(|e| e.kind() == Kind::FormattedTextField) {
        e.commit_edit();
    }
    let m = c.spinner_model();
    if let Some(v) = if next { m.next_value() } else { m.previous_value() } {
        c.set_spinner_value(v);
        if let Some(e) = editor_text_field(c) {
            e.select_all();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(format_decimal(1234567.0, 3, true), "1,234,567");
        assert_eq!(format_decimal(-0.5, 3, true), "-0.5");
        assert_eq!(format_decimal(-0.0001, 3, true), "0");
        assert_eq!(format_decimal(3.7182, 3, true), "3.718");
        let m = NumberModel::int(9, Some(0), Some(10), 1);
        assert_eq!(m.next_value(), Some(Value::Int(10)));
        assert_eq!(m.columns(), 2);
        m.set_value(&Value::Int(10));
        assert_eq!(m.next_value(), None);
    }

    #[test]
    fn dates() {
        let d = DateTime { year: 2024, month: 1, day: 31, hour: 13, minute: 5, second: 0 };
        assert_eq!(DateTime::from_unix(d.to_unix()), d);
        assert_eq!(d.add_months(1).day, 29);
        assert_eq!(d.add_months(-2), DateTime { year: 2023, month: 11, day: 30, ..d });
        let f = DateFormatter;
        let s = f.value_to_string(&Value::Object(Rc::new(d)));
        assert_eq!(s, "1/31/24, 1:05 PM");
        assert_eq!(f.string_to_value(&s).unwrap().as_object::<DateTime>(), Some(&d));
    }
}
