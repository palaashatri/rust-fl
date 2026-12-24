//! Converters between values and texts (`com.jidesoft.converter`).
//!
//! [`to_string`] and [`from_string`] use the converter that is registered for a type.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use flatlaf::swing::renderer::value_text;
use flatlaf::util::date_format::{format_date_time, parse_date_time, MONTHS};
use flatlaf::util::number_format::{parse_number_prefix, value_to_f64, NumberFormat};
use flatlaf::{Color, Dimension, Font, Insets, Point, Rectangle, Value};

use crate::context::{date_value, double_value, int_of, value_to_date, AnyValue, Context, Registry, TypeKey};
use crate::range::{IntegerRange, LongRange, NumericRange, Range, TimeRange};

/// Converts between values and texts.
pub trait ObjectConverter {
    /// Returns an empty text for `Value::Null` and values that are not supported.
    fn to_text(&self, v: &Value, context: &Context) -> String;
    /// Returns `Value::Null` if the text can not be converted.
    fn to_value(&self, s: &str, context: &Context) -> Value;
    fn supports_to_value(&self) -> bool {
        true
    }
}

pub const FRACTION_NUMBER: &str = "Fraction Number";
pub const NATURAL_NUMBER: &str = "Natural Number";
pub const PERCENT: &str = "Percent";
pub const CURRENCY: &str = "Currency";
pub const YEAR_NAME: &str = "YearName";
pub const MONTH_NAME: &str = "MonthName";
pub const QUARTER_NAME: &str = "QuarterName";
pub const PASSWORD: &str = "Password";
pub const MULTILINE_STRING: &str = "MultilineString";
pub const FONT_NAME: &str = "FontName";
pub const COLOR_RGB: &str = "";
pub const COLOR_RGBA: &str = "Color.rgba";
pub const COLOR_HEX: &str = "Color.Hex";
pub const COLOR_HEX_WITH_ALPHA: &str = "Color.HexWithAlpha";
pub const DATE_TIME: &str = "DateTime";
pub const TIME: &str = "Time";
pub const MONTH: &str = "Calendar.Month";
pub const RANGE: &str = "Range";

/// Uses the text of values; texts are not converted (`DefaultObjectConverter`).
pub struct DefaultConverter;

impl ObjectConverter for DefaultConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        value_to_f64(v).filter(|_| matches!(v, Value::Object(_))).map_or_else(|| value_text(v), |f| f.to_string())
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        Value::str(s)
    }
}

/// Kind of the numbers that a [`NumberConverter`] creates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberKind {
    Byte,
    Short,
    Int,
    Long,
    /// An integer that is not negative.
    Natural,
    Float,
    Double,
    Percent,
    Currency,
    /// An integer without separators; other texts are not changed.
    Year,
}

thread_local! {
    static GROUPING: Cell<bool> = const { Cell::new(true) };
}

/// Converts numbers (`IntegerConverter`, `DoubleConverter`, `PercentConverter` etc.).
/// Text after a number is ignored. A context can contain the pattern of a
/// [`NumberFormat`] as user object.
pub struct NumberConverter {
    pub kind: NumberKind,
    pub format: NumberFormat,
    /// Whether to omit the sign of numbers that are rounded to zero.
    pub avoid_negative_zero: bool,
}

impl NumberConverter {
    pub fn new(kind: NumberKind) -> NumberConverter {
        let format = match kind {
            NumberKind::Float | NumberKind::Double => NumberFormat::decimal(),
            NumberKind::Percent => NumberFormat::percent(),
            NumberKind::Currency => NumberFormat::currency("$"),
            NumberKind::Year => NumberFormat { grouping: false, ..NumberFormat::integer() },
            _ => NumberFormat::integer(),
        };
        NumberConverter { kind, format, avoid_negative_zero: false }
    }
    pub fn with_format(kind: NumberKind, format: NumberFormat) -> NumberConverter {
        NumberConverter { kind, format, avoid_negative_zero: false }
    }
    /// Whether converters may write separators between groups of digits.
    pub fn is_grouping_used() -> bool {
        GROUPING.get()
    }
    pub fn set_grouping_used(v: bool) {
        GROUPING.set(v);
    }
    fn parse(&self, s: &str) -> Option<f64> {
        if let Some(v) = self.format.parse(s) {
            return Some(v);
        }
        let v = parse_number_prefix(s)?.0;
        // "25" means 25%, but 0.25 is a fraction
        Some(if v.abs() >= 1.0 { v / self.format.multiplier } else { v })
    }
}

impl ObjectConverter for NumberConverter {
    fn to_text(&self, v: &Value, context: &Context) -> String {
        let Some(n) = value_to_f64(v) else { return String::new() };
        let mut f = context.user_object().as_str().map_or_else(|| self.format.clone(), NumberFormat::pattern);
        f.grouping &= GROUPING.get();
        let s = f.format(n);
        match s.strip_prefix('-') {
            Some(p) if self.avoid_negative_zero && !p.contains(|c: char| ('1'..='9').contains(&c)) => p.into(),
            _ => s,
        }
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        if self.kind == NumberKind::Year {
            return s.parse::<i32>().map_or_else(|_| Value::str(s), Value::Int);
        }
        let Some(v) = self.parse(s) else { return Value::Null };
        match self.kind {
            NumberKind::Byte => Value::Object(Rc::new(v as i8)),
            NumberKind::Short => Value::Object(Rc::new(v as i16)),
            NumberKind::Long => Value::Object(Rc::new(v as i64)),
            NumberKind::Int | NumberKind::Year => Value::Int(v as i32),
            NumberKind::Natural => Value::Int((v as i32).max(0)),
            NumberKind::Float => Value::Float(v as f32),
            NumberKind::Double | NumberKind::Percent | NumberKind::Currency => double_value(v),
        }
    }
}

/// Converts `True` and `False`; other texts can be used for display.
pub struct BooleanConverter {
    pub true_text: String,
    pub false_text: String,
}
impl Default for BooleanConverter {
    fn default() -> BooleanConverter {
        BooleanConverter { true_text: "True".into(), false_text: "False".into() }
    }
}
impl ObjectConverter for BooleanConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        v.as_bool().map_or(String::new(), |b| if b { &self.true_text } else { &self.false_text }.clone())
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        let is = |t: &str, u: &str| s.eq_ignore_ascii_case(t) || s.eq_ignore_ascii_case(u);
        if is(&self.true_text, "true") {
            true.into()
        } else if is(&self.false_text, "false") {
            false.into()
        } else {
            Value::Null
        }
    }
}

/// Shows line breaks as `\n` in a single line. Texts are not converted back.
pub struct MultilineStringConverter;
impl ObjectConverter for MultilineStringConverter {
    fn to_text(&self, v: &Value, c: &Context) -> String {
        DefaultConverter.to_text(v, c).replace("\r\n", "\n").replace('\n', "\\n")
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        Value::str(s)
    }
}

/// Converts file names to `PathBuf` objects.
pub struct FileConverter;
impl ObjectConverter for FileConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        v.as_object::<PathBuf>().map_or(String::new(), |p| p.display().to_string())
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        if s.trim().is_empty() { Value::Null } else { Value::Object(Rc::new(PathBuf::from(s))) }
    }
}

/// Shows the same character for each character of a text.
pub struct PasswordConverter {
    pub echo_char: char,
}
impl ObjectConverter for PasswordConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        value_text(v).chars().map(|_| self.echo_char).collect()
    }
    fn to_value(&self, _: &str, _: &Context) -> Value {
        Value::Null
    }
    fn supports_to_value(&self) -> bool {
        false
    }
}

/// Converts colors to `255, 0, 0` (`RgbColorConverter`) or `#FF0000` (`HexColorConverter`).
/// With alpha, it is the last number of the first format, and is before the color in the second one.
pub struct ColorConverter {
    pub hex: bool,
    pub alpha: bool,
}
impl ObjectConverter for ColorConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        let Some(c) = v.as_color() else { return String::new() };
        match (self.hex, self.alpha) {
            (false, false) => format!("{}, {}, {}", c.r, c.g, c.b),
            (false, true) => format!("{}, {}, {}, {}", c.r, c.g, c.b, c.a),
            (true, false) => format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b),
            (true, true) => format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b),
        }
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        let s = s.trim();
        let color = |r, g, b, a| Value::color(Color::rgba(r, g, b, if self.alpha { a } else { 255 }));
        if self.hex {
            let digits = s.strip_prefix('#').or_else(|| s.strip_prefix("0x")).unwrap_or(s);
            let Some(v) = u32::from_str_radix(digits, 16).ok().filter(|_| digits.len() <= 8) else { return Value::Null };
            let [a, r, g, b] = v.to_be_bytes();
            return color(r, g, b, if digits.len() > 6 { a } else { 255 });
        }
        let parts: Option<Vec<u8>> = s.split([',', ' ', ';']).filter(|p| !p.is_empty()).map(|p| p.parse::<i32>().ok().map(|v| v as u8)).collect();
        match parts.as_deref() {
            None | Some([]) => Value::Null,
            Some(p) => {
                let at = |i: usize| p.get(i).copied();
                color(p[0], at(1).unwrap_or(0), at(2).unwrap_or(0), at(3).unwrap_or(255))
            }
        }
    }
}

/// Converts fonts to `Dialog, BoldItalic, 12`.
pub struct FontConverter;
const FONT_STYLES: [&str; 4] = ["Plain", "Bold", "Italic", "BoldItalic"];

impl ObjectConverter for FontConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        let Some(f) = v.as_font() else { return String::new() };
        let style = usize::from(f.is_bold()) + 2 * usize::from(f.is_italic());
        format!("{}, {}, {}", f.family(), FONT_STYLES[style], f.size())
    }
    /// Style and size are optional.
    fn to_value(&self, s: &str, _: &Context) -> Value {
        let mut parts = s.split(',').map(str::trim);
        let Some(name) = parts.next().filter(|n| !n.is_empty()) else { return Value::Null };
        let rest: Vec<&str> = parts.collect();
        let style = rest.iter().find_map(|p| FONT_STYLES.iter().position(|s| s.eq_ignore_ascii_case(&p.replace(' ', "")))).unwrap_or(0);
        let size = rest.iter().find_map(|p| p.parse::<f32>().ok()).unwrap_or(10.0);
        Value::Font(Font::new(name, [0, Font::BOLD, Font::ITALIC, Font::BOLD | Font::ITALIC][style], size))
    }
}

/// Converts names of font families; optionally only those of installed fonts.
#[derive(Default)]
pub struct FontNameConverter {
    pub ensure_font_existence: bool,
}
impl ObjectConverter for FontNameConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        v.as_str().unwrap_or_default().into()
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        if s.is_empty() || self.ensure_font_existence && !flatlaf::fonts::family_exists(s) {
            return Value::Null;
        }
        Value::str(s)
    }
}

/// Geometry that is converted to a list of integers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryKind {
    Insets,
    Dimension,
    Point,
    Rectangle,
}
/// Converts insets (top, left, bottom, right), dimensions, points and rectangles to `1; 2; 3; 4`.
/// Missing numbers are 0. Points and rectangles are stored in `Value::Object`.
pub struct GeometryConverter {
    pub kind: GeometryKind,
    pub separator: String,
}
impl GeometryConverter {
    pub fn new(kind: GeometryKind) -> GeometryConverter {
        GeometryConverter { kind, separator: "; ".into() }
    }
}
impl ObjectConverter for GeometryConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        let numbers = match self.kind {
            GeometryKind::Insets => v.as_insets().map(|i| vec![i.top, i.left, i.bottom, i.right]),
            GeometryKind::Dimension => v.as_dimension().map(|d| vec![d.width, d.height]),
            GeometryKind::Point => v.as_object::<Point>().map(|p| vec![p.x, p.y]),
            GeometryKind::Rectangle => v.as_object::<Rectangle>().map(|r| vec![r.x, r.y, r.width, r.height]),
        };
        let f = NumberFormat { grouping: GROUPING.get(), ..NumberFormat::integer() };
        numbers.unwrap_or_default().into_iter().map(|n| f.format(n as f64)).collect::<Vec<_>>().join(&self.separator)
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        if s.trim().is_empty() {
            return Value::Null;
        }
        let mut n = split(s, &self.separator).map(|p| parse_number_prefix(p.trim()).map_or(0, |v| v.0 as i32));
        let mut next = || n.next().unwrap_or(0);
        let (a, b, c, d) = (next(), next(), next(), next());
        match self.kind {
            GeometryKind::Insets => Value::Insets(Insets::new(a, b, c, d)),
            GeometryKind::Dimension => Value::Dimension(Dimension::new(a, b)),
            GeometryKind::Point => Value::Object(Rc::new(Point::new(a, b))),
            GeometryKind::Rectangle => Value::Object(Rc::new(Rectangle::new(a, b, c, d))),
        }
    }
}

/// Splits at a separator; spaces around it are optional.
fn split<'a>(s: &'a str, separator: &'a str) -> impl Iterator<Item = &'a str> {
    let t = separator.trim();
    let separator = if t.is_empty() { separator } else { t };
    s.split(separator).map(move |p| if t.is_empty() { p } else { p.trim() })
}

/// Converts lists with the converters for their elements (`DefaultArrayConverter` and `StringArrayConverter`).
pub struct ArrayConverter {
    pub separator: String,
    /// Type of the elements that are created from texts.
    pub element: TypeKey,
}
impl ObjectConverter for ArrayConverter {
    fn to_text(&self, v: &Value, c: &Context) -> String {
        let Value::List(l) = v else { return String::new() };
        let c = c.element();
        l.iter().map(|v| to_string_in(v, &c)).collect::<Vec<_>>().join(&self.separator)
    }
    fn to_value(&self, s: &str, c: &Context) -> Value {
        let c = c.element();
        let items = if s.is_empty() { vec![] } else { split(s, &self.separator).map(|p| from_string_in(p, self.element, &c)).collect() };
        Value::List(Rc::new(items))
    }
}

/// Converts between some values and their names.
pub struct EnumConverter {
    pub name: String,
    pub values: Vec<(Value, String)>,
    /// Value for unknown names.
    pub default: Value,
    /// If not strict, then unknown values and names are converted by using their text.
    pub strict: bool,
}
impl EnumConverter {
    pub fn new<V: Into<Value>>(name: &str, values: impl IntoIterator<Item = (V, &'static str)>) -> EnumConverter {
        EnumConverter { name: name.into(), values: values.into_iter().map(|(v, s)| (v.into(), s.into())).collect(), default: Value::Null, strict: true }
    }
    /// The context for registering the converter.
    pub fn context(&self) -> Context {
        Context::new(&self.name)
    }
    fn name_of(&self, v: &Value) -> Option<&str> {
        self.values.iter().find(|x| x.0 == *v).map(|x| x.1.as_str())
    }
}
impl ObjectConverter for EnumConverter {
    fn to_text(&self, v: &Value, c: &Context) -> String {
        self.name_of(v).map_or_else(|| if self.strict { String::new() } else { DefaultConverter.to_text(v, c) }, String::from)
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        self.values.iter().find(|x| x.1 == s).map_or_else(|| if self.strict { self.default.clone() } else { Value::str(s) }, |x| x.0.clone())
    }
}

/// Converts lists with several values of an [`EnumConverter`].
pub struct MultipleEnumConverter {
    pub separator: String,
    pub converter: EnumConverter,
}
impl MultipleEnumConverter {
    pub fn context(&self) -> Context {
        self.converter.context().array()
    }
}
impl ObjectConverter for MultipleEnumConverter {
    fn to_text(&self, v: &Value, c: &Context) -> String {
        let Value::List(l) = v else { return String::new() };
        l.iter().map(|v| self.converter.to_text(v, c)).collect::<Vec<_>>().join(&self.separator)
    }
    fn to_value(&self, s: &str, c: &Context) -> Value {
        if s.is_empty() {
            return Value::Null;
        }
        Value::List(Rc::new(split(s, &self.separator).map(|p| self.converter.to_value(p, c)).collect()))
    }
}

/// Converts dates and times; the contexts [`DATE_TIME`] and [`TIME`] select the format.
/// Texts that are not a date are not changed. A context can contain another pattern as user object.
pub struct DateConverter {
    /// The first pattern is used for the text; the others are accepted.
    pub date_formats: Vec<String>,
    pub time_formats: Vec<String>,
    pub date_time_formats: Vec<String>,
}
impl Default for DateConverter {
    fn default() -> DateConverter {
        let list = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let dates = ["MMM d, yyyy", "MMMM d, yyyy", "M/d/yy", "yyyy-MM-dd"];
        let times = ["h:mm:ss a", "h:mm a", "H:mm:ss", "H:mm"];
        let both = |separator: &str| dates.iter().flat_map(|d| times.iter().map(|t| format!("{d}{separator}{t}")).collect::<Vec<_>>()).collect::<Vec<_>>();
        DateConverter { date_formats: list(&dates), time_formats: list(&times), date_time_formats: [both(", "), both(" ")].concat() }
    }
}
impl DateConverter {
    fn formats(&self, c: &Context) -> &[String] {
        match c.name() {
            DATE_TIME => &self.date_time_formats,
            TIME => &self.time_formats,
            _ => &self.date_formats,
        }
    }
    fn parse(formats: &[String], s: &str) -> Option<NaiveDateTime> {
        formats.iter().find_map(|f| parse_date_time(f, s))
    }
}
impl ObjectConverter for DateConverter {
    fn to_text(&self, v: &Value, c: &Context) -> String {
        let Some(d) = value_to_date(v) else { return value_text(v) };
        let pattern = c.user_object().as_str().or(self.formats(c).first().map(String::as_str)).unwrap_or_default();
        format_date_time(pattern, d)
    }
    fn to_value(&self, s: &str, c: &Context) -> Value {
        if s.trim().is_empty() {
            return Value::Null;
        }
        let user = c.user_object().as_str().and_then(|p| parse_date_time(p, s));
        user.or_else(|| Self::parse(self.formats(c), s)).map_or_else(|| Value::str(s), date_value)
    }
}

/// Converts a date to its month and year, e.g. `11/23`.
pub struct MonthConverter {
    pub formats: Vec<String>,
}
impl Default for MonthConverter {
    fn default() -> MonthConverter {
        MonthConverter { formats: ["MM/yy", "MMM yyyy", "MM.yyyy", "yyyy-MM"].map(String::from).to_vec() }
    }
}
impl ObjectConverter for MonthConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        value_to_date(v).zip(self.formats.first()).map_or(String::new(), |(d, f)| format_date_time(f, d))
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        // "2023-11" is not month 2023
        let month_first = |f: &&String| !f.starts_with("MM") || f.starts_with("MMM") || s.find(|c: char| !c.is_ascii_digit()).is_some_and(|i| i < 3);
        self.formats.iter().filter(month_first).find_map(|f| parse_date_time(f, s)).map_or(Value::Null, date_value)
    }
}

/// Converts the number of a month (0 - 11) to its name.
pub struct MonthNameConverter {
    /// Pattern with `M`: `MMM` for short and `MMMM` for full names.
    pub pattern: String,
}
impl Default for MonthNameConverter {
    fn default() -> MonthNameConverter {
        MonthNameConverter { pattern: "MMM".into() }
    }
}
impl ObjectConverter for MonthNameConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        let d = int_of(v).and_then(|m| NaiveDate::from_ymd_opt(2000, m.rem_euclid(12) as u32 + 1, 1));
        d.map_or(String::new(), |d| flatlaf::util::date_format::format_date(&self.pattern, d))
    }
    /// Accepts names and numbers starting with 1.
    fn to_value(&self, s: &str, _: &Context) -> Value {
        let s = s.trim().to_lowercase();
        let name = MONTHS.iter().position(|m| s.len() >= 3 && m.to_lowercase().starts_with(&s)).map(|i| i as i32);
        name.or_else(|| s.parse().ok().filter(|n| (1..=12).contains(n)).map(|n: i32| n - 1)).map_or(Value::Null, Value::Int)
    }
}

/// Converts the number of a quarter (0 - 3) to `Qtr 1` to `Qtr 4`.
pub struct QuarterNameConverter {
    /// `{0}` is replaced by the number.
    pub pattern: String,
}
impl Default for QuarterNameConverter {
    fn default() -> QuarterNameConverter {
        QuarterNameConverter { pattern: "Qtr {0}".into() }
    }
}
impl ObjectConverter for QuarterNameConverter {
    fn to_text(&self, v: &Value, _: &Context) -> String {
        int_of(v).filter(|q| (0..4).contains(q)).map_or(String::new(), |q| self.pattern.replace("{0}", &(q + 1).to_string()))
    }
    fn to_value(&self, s: &str, c: &Context) -> Value {
        (0..4).map(Value::Int).find(|q| self.to_text(q, c).eq_ignore_ascii_case(s.trim())).unwrap_or(Value::Null)
    }
}

/// Converts ranges to a single value, to `1 - 5` with the context [`RANGE`], or else to `(Multiple)`.
/// The ranges are stored in `Value::Object`. Texts are not converted to ranges.
pub struct RangeConverter;
impl ObjectConverter for RangeConverter {
    fn to_text(&self, v: &Value, c: &Context) -> String {
        let bounds = if let Some(r) = v.as_object::<IntegerRange>() {
            (Value::Int(r.lower()), Value::Int(r.upper()))
        } else if let Some(r) = v.as_object::<LongRange>() {
            (Value::Object(Rc::new(r.lower())), Value::Object(Rc::new(r.upper())))
        } else if let Some(r) = v.as_object::<NumericRange>() {
            (double_value(r.lower()), double_value(r.upper()))
        } else if let Some(r) = v.as_object::<TimeRange>() {
            (date_value(r.lower()), date_value(r.upper()))
        } else {
            return String::new();
        };
        let default = Context::default();
        let (a, b) = (to_string_in(&bounds.0, &default), to_string_in(&bounds.1, &default));
        if a == b {
            a
        } else if c.name() == RANGE {
            format!("{a} - {b}")
        } else {
            "(Multiple)".into()
        }
    }
    fn to_value(&self, _: &str, _: &Context) -> Value {
        Value::Null
    }
    fn supports_to_value(&self) -> bool {
        false
    }
}

thread_local! {
    static REGISTRY: Rc<Registry<Rc<dyn ObjectConverter>>> = Rc::default();
}

/// The registered converters (`ObjectConverterManager`). The default ones are registered at the first use.
pub fn registry() -> Rc<Registry<Rc<dyn ObjectConverter>>> {
    let r = REGISTRY.with(Rc::clone);
    if r.begin_init() {
        register_defaults(&r);
    }
    r
}

/// Registers the default converters.
pub fn register_defaults(r: &Registry<Rc<dyn ObjectConverter>>) {
    use NumberKind::*;
    let number = |key: TypeKey, kind: NumberKind, context: &str| r.register(key, Rc::new(NumberConverter::new(kind)), context);
    fn key<T: 'static>() -> TypeKey {
        TypeKey::of::<T>()
    }
    r.register(key::<AnyValue>(), Rc::new(DefaultConverter), "");
    r.register(key::<String>(), Rc::new(DefaultConverter), "");
    r.register(key::<String>(), Rc::new(MultilineStringConverter), MULTILINE_STRING);
    r.register(key::<String>(), Rc::new(FontNameConverter::default()), FONT_NAME);
    r.register(key::<String>(), Rc::new(PasswordConverter { echo_char: '*' }), PASSWORD);
    for (k, kind) in [(key::<f64>(), Double), (key::<f32>(), Float)] {
        number(k, kind, "");
        number(k, kind, FRACTION_NUMBER);
        number(k, Percent, PERCENT);
        number(k, Currency, CURRENCY);
    }
    for (k, kind) in [(key::<i32>(), Int), (key::<i64>(), Long), (key::<i16>(), Short), (key::<i8>(), Byte)] {
        number(k, kind, "");
    }
    number(key::<i32>(), Natural, NATURAL_NUMBER);
    number(key::<i32>(), Year, YEAR_NAME);
    r.register(key::<i32>(), Rc::new(MonthNameConverter::default()), MONTH_NAME);
    r.register(key::<i32>(), Rc::new(QuarterNameConverter::default()), QUARTER_NAME);
    r.register(key::<bool>(), Rc::new(BooleanConverter::default()), "");
    r.register(key::<crate::decimal::BigDecimal>(), Rc::new(crate::decimal::DecimalConverter::default()), "");
    r.register(key::<PathBuf>(), Rc::new(FileConverter), "");
    for (hex, alpha, context) in [(false, false, COLOR_RGB), (false, true, COLOR_RGBA), (true, false, COLOR_HEX), (true, true, COLOR_HEX_WITH_ALPHA)] {
        r.register(key::<Color>(), Rc::new(ColorConverter { hex, alpha }), context);
    }
    r.register(key::<Font>(), Rc::new(FontConverter), "");
    for (k, kind) in [(key::<Insets>(), GeometryKind::Insets), (key::<Dimension>(), GeometryKind::Dimension), (key::<Point>(), GeometryKind::Point), (key::<Rectangle>(), GeometryKind::Rectangle)] {
        r.register(k, Rc::new(GeometryConverter::new(kind)), "");
    }
    r.register(key::<Vec<Value>>(), Rc::new(ArrayConverter { separator: "; ".into(), element: key::<String>() }), "");
    for k in [key::<NaiveDateTime>(), key::<NaiveDate>(), key::<flatlaf::swing::spinner::DateTime>()] {
        for context in ["", DATE_TIME, TIME] {
            r.register(k, Rc::new(DateConverter::default()), context);
        }
        r.register(k, Rc::new(MonthConverter::default()), MONTH);
    }
    for k in [key::<IntegerRange>(), key::<LongRange>(), key::<NumericRange>(), key::<TimeRange>()] {
        for context in ["", RANGE] {
            r.register(k, Rc::new(RangeConverter), context);
        }
    }
}

/// Converts a value with the converter that is registered for its type.
pub fn to_string(v: &Value) -> String {
    to_string_in(v, &Context::default())
}
/// Converts a value with the converter that is registered for its type and the context.
pub fn to_string_in(v: &Value, context: &Context) -> String {
    if v.is_null() {
        return String::new();
    }
    registry().get(TypeKey::of_value(v), context).map_or(String::new(), |c| c.to_text(v, context))
}
/// Converts a text to a value of the given type.
pub fn from_string(s: &str, key: TypeKey) -> Value {
    from_string_in(s, key, &Context::default())
}
/// Converts a text to a value of the given type with the converter for the context.
pub fn from_string_in(s: &str, key: TypeKey, context: &Context) -> Value {
    registry().get(key, context).filter(|c| c.supports_to_value()).map_or(Value::Null, |c| c.to_value(s, context))
}

/// Quarter (0 - 3) of a date.
pub(crate) fn quarter(d: NaiveDateTime) -> i32 {
    d.month0() as i32 / 3
}

/// Uses a converter for the texts of a formatted text field or an editor.
pub struct ConverterFormatter {
    pub converter: Rc<dyn ObjectConverter>,
    pub context: Context,
}
impl ConverterFormatter {
    pub fn new(converter: Rc<dyn ObjectConverter>, context: impl Into<Context>) -> ConverterFormatter {
        ConverterFormatter { converter, context: context.into() }
    }
}
impl flatlaf::swing::text::Formatter for ConverterFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        let v = self.converter.to_value(s, &self.context);
        (!v.is_null()).then_some(v)
    }
    fn value_to_string(&self, v: &Value) -> String {
        self.converter.to_text(v, &self.context)
    }
}
