//! Spinners (`JSpinner`, `SpinnerNumberModel`, `SpinnerListModel`, `SpinnerDateModel`
//! and `BasicSpinnerUI`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};

use super::constants::*;
use super::renderer::value_text;
use super::text::Formatter;
use crate::defaults::value::Value;
use crate::style_fields;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::util::date_format;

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
    /// Invoked with the text field of the editor before the user changes the value with buttons or keys.
    fn before_step(&self, _editor: Component) {}
    /// Invoked with the text field of the editor after the user has changed the value with buttons or keys.
    fn after_step(&self, editor: Component) {
        editor.select_all();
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
    Second,
    AmPm,
}

/// Default pattern of date spinners in US locale.
const DATE_PATTERN: &str = "M/d/yy, h:mm a";

/// Model for dates (`SpinnerDateModel`).
/// If the user changes the value with buttons or keys, then the field at the caret is changed.
pub struct DateModel {
    value: Cell<DateTime>,
    field: Cell<CalendarField>,
    pattern: String,
    lenient: bool,
    /// overwrite mode, commits on valid edit, rejects invalid
    editing: [bool; 3],
    range: (Option<DateTime>, Option<DateTime>),
}

impl DateModel {
    pub fn new(value: DateTime, field: CalendarField) -> DateModel {
        DateModel { value: Cell::new(value), field: Cell::new(field), pattern: DATE_PATTERN.to_string(), lenient: false, editing: [false; 3], range: (None, None) }
    }
    /// Sets the pattern of the editor, as in `java.text.SimpleDateFormat`.
    pub fn with_pattern(mut self, pattern: &str) -> DateModel {
        self.pattern = pattern.to_string();
        self
    }
    /// Sets minimum and maximum.
    pub fn with_range(mut self, min: Option<DateTime>, max: Option<DateTime>) -> DateModel {
        self.range = (min, max);
        self
    }
    /// If `true`, then e.g. February 30 is parsed as March 1 or 2.
    pub fn with_lenient(mut self, lenient: bool) -> DateModel {
        self.lenient = lenient;
        self
    }
    /// Sets options for typing; see the fields of [`DateFormatter`].
    pub fn with_editing_options(mut self, overwrite_mode: bool, commits_on_valid_edit: bool, rejects_invalid: bool) -> DateModel {
        self.editing = [overwrite_mode, commits_on_valid_edit, rejects_invalid];
        self
    }
    pub fn pattern(&self) -> &str {
        &self.pattern
    }
    pub fn is_lenient(&self) -> bool {
        self.lenient
    }
    pub fn date(&self) -> DateTime {
        self.value.get()
    }
    /// Field that is changed by [`SpinnerModel::next_value`].
    pub fn calendar_field(&self) -> CalendarField {
        self.field.get()
    }
    pub fn set_calendar_field(&self, field: CalendarField) {
        self.field.set(field);
    }
    /// Fields with their locations in the text.
    fn fields(&self) -> Vec<(CalendarField, std::ops::Range<usize>)> {
        let fields = to_naive(self.value.get()).map(|d| date_format::date_fields(&self.pattern, d)).unwrap_or_default();
        let field = |c| {
            Some(match c {
                'y' => CalendarField::Year,
                'M' | 'L' => CalendarField::Month,
                'd' | 'D' | 'E' | 'F' | 'w' | 'W' => CalendarField::Day,
                'H' | 'k' | 'h' | 'K' => CalendarField::Hour,
                'm' => CalendarField::Minute,
                's' => CalendarField::Second,
                'a' => CalendarField::AmPm,
                _ => return None,
            })
        };
        fields.into_iter().filter_map(|(c, r)| Some((field(c)?, r))).collect()
    }
    fn step(&self, n: i32) -> Option<Value> {
        let v = self.value.get();
        let secs = |s: i64| DateTime::from_unix(v.to_unix() + s * n as i64);
        let d = match self.field.get() {
            CalendarField::Year => v.add_months(12 * n),
            CalendarField::Month => v.add_months(n),
            CalendarField::Day => secs(86400),
            CalendarField::Hour => secs(3600),
            CalendarField::Minute => secs(60),
            CalendarField::Second => secs(1),
            CalendarField::AmPm => secs(43200),
        };
        self.is_in_range(d).then(|| Value::Object(Rc::new(d)))
    }
    fn is_in_range(&self, d: DateTime) -> bool {
        self.range.0.is_none_or(|min| min <= d) && self.range.1.is_none_or(|max| d <= max)
    }
}

fn to_naive(d: DateTime) -> Option<NaiveDateTime> {
    NaiveDate::from_ymd_opt(d.year, d.month, d.day)?.and_hms_opt(d.hour, d.minute, d.second)
}

/// Formatter for dates (`InternationalFormatter`), whose values are [`DateTime`]s.
#[derive(Clone, Debug, Default)]
pub struct DateFormatter {
    pub pattern: String,
    /// see [`DateModel::with_lenient`]
    pub lenient: bool,
    pub overwrite_mode: bool,
    pub commits_on_valid_edit: bool,
    /// if `true`, then edits that would make the text invalid are rejected
    pub rejects_invalid: bool,
}

impl Formatter for DateFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        let d = if self.lenient { date_format::parse_date_time(&self.pattern, s) } else { date_format::parse_date_time_strict(&self.pattern, s) }?;
        Some(Value::Object(Rc::new(DateTime { year: d.year(), month: d.month(), day: d.day(), hour: d.hour(), minute: d.minute(), second: d.second() })))
    }
    fn value_to_string(&self, v: &Value) -> String {
        v.as_object::<DateTime>().and_then(|d| to_naive(*d)).map(|d| date_format::format_date_time(&self.pattern, d)).unwrap_or_default()
    }
    fn accepts_change(&self, text: &str) -> bool {
        !self.rejects_invalid || self.string_to_value(text).is_some()
    }
    fn is_overwrite_mode(&self) -> bool {
        self.overwrite_mode
    }
    fn commits_on_valid_edit(&self) -> bool {
        self.commits_on_valid_edit
    }
}

impl SpinnerModel for DateModel {
    fn value(&self) -> Value {
        Value::Object(Rc::new(self.value.get()))
    }
    fn set_value(&self, v: &Value) -> bool {
        match v.as_object::<DateTime>() {
            Some(d) if self.is_in_range(*d) => {
                self.value.set(*d);
                true
            }
            _ => false,
        }
    }
    fn next_value(&self) -> Option<Value> {
        self.step(1)
    }
    fn previous_value(&self) -> Option<Value> {
        self.step(-1)
    }
    fn formatter(self: Rc<Self>) -> Option<Rc<dyn Formatter>> {
        let [overwrite_mode, commits_on_valid_edit, rejects_invalid] = self.editing;
        Some(Rc::new(DateFormatter { pattern: self.pattern.clone(), lenient: self.lenient, overwrite_mode, commits_on_valid_edit, rejects_invalid }))
    }
    fn before_step(&self, editor: Component) {
        let (caret, fields) = (editor.selection_start(), self.fields());
        if let Some(f) = fields.iter().find(|f| f.1.contains(&caret)).or_else(|| fields.iter().find(|f| f.1.end == caret)) {
            self.field.set(f.0);
        }
    }
    fn after_step(&self, editor: Component) {
        if let Some(f) = self.fields().into_iter().find(|f| f.0 == self.field.get()) {
            editor.select(f.1.start, f.1.end);
        }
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
    e.add_property_listener(Rc::new(move |e, name, _, _| {
        // not for changes of the text, which are committed later
        if name != "value" {
            return;
        }
        if let Some(sp) = e.parent().filter(|p| p.kind() == Kind::Spinner) {
            let st = state(sp);
            if !st.updating.get() && !sp.set_spinner_value(e.field_value()) {
                e.set_field_value(sp.spinner_value());
            }
        }
    }));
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
    let m = c.spinner_model();
    if let Some(e) = editor_text_field(c).filter(|e| e.kind() == Kind::FormattedTextField) {
        m.before_step(e);
        e.commit_edit();
    }
    if let Some(v) = if next { m.next_value() } else { m.previous_value() } {
        c.set_spinner_value(v);
        if let Some(e) = editor_text_field(c) {
            m.after_step(e);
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
    fn typing() {
        use crate::laf::themes::FlatLightLaf;
        use crate::swing::{input, window};
        use crate::ui::event::{KeyEvent, KeyEventKind};
        let typed = |w, c: char| input::key_event(w, &KeyEvent { kind: KeyEventKind::Typed, key: c.to_string(), ch: Some(c), modifiers: 0, consumed: false });
        FlatLightLaf::setup();
        let sp = Component::spinner(Rc::new(NumberModel::int(5, Some(0), Some(100), 1)));
        let w = window::frame("Test");
        window::set_content_pane(w, sp);
        w.set_size(200, 100);
        window::show(w);
        window::set_active(Some(w));
        let e = editor_text_field(sp).unwrap();
        e.request_focus();
        e.select_all();
        typed(w, '4');
        typed(w, '2');
        assert_eq!((e.text().as_str(), sp.spinner_value()), ("42", Value::Int(5)));
        e.commit_edit();
        assert_eq!(sp.spinner_value(), Value::Int(42));
        // not in range
        typed(w, '9');
        assert!(!e.commit_edit());
        e.revert_edit();
        assert_eq!((e.text().as_str(), sp.spinner_value()), ("42", Value::Int(42)));
    }

    #[test]
    fn dates() {
        let d = DateTime { year: 2024, month: 1, day: 31, hour: 13, minute: 5, second: 0 };
        assert_eq!(DateTime::from_unix(d.to_unix()), d);
        assert_eq!(d.add_months(1).day, 29);
        assert_eq!(d.add_months(-2), DateTime { year: 2023, month: 11, day: 30, ..d });
        let f = DateFormatter { pattern: DATE_PATTERN.to_string(), ..DateFormatter::default() };
        let s = f.value_to_string(&Value::Object(Rc::new(d)));
        assert_eq!(s, "1/31/24, 1:05 PM");
        assert_eq!(f.string_to_value(&s).unwrap().as_object::<DateTime>(), Some(&d));
        assert!(f.string_to_value("2/30/24, 1:05 PM").is_none());

        let m = DateModel::new(d, CalendarField::Day).with_pattern("yyyy-MM-dd HH:mm:ss");
        let sp = Component::spinner(Rc::new(m));
        let e = editor_text_field(sp).unwrap();
        assert_eq!(e.text(), "2024-01-31 13:05:00");
        e.select(5, 5);
        step(sp, true);
        assert_eq!((e.text().as_str(), e.selected_text().as_deref()), ("2024-02-29 13:05:00", Some("02")));
        e.select(19, 19);
        step(sp, false);
        assert_eq!((e.text().as_str(), e.selected_text().as_deref()), ("2024-02-29 13:04:59", Some("59")));
    }
}
