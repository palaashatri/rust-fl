//! Exact decimal numbers (`BigDecimalRange`, `BigDecimalConverter` and `BigDecimalMathUtils`).
//!
//! The other modules use `f64`. Put a [`BigDecimal`] into a [`Value`] with [`decimal_value`]; the
//! comparators and converters of this crate support such values.

use std::fmt;
use std::num::NonZeroU64;
use std::rc::Rc;

pub use bigdecimal::BigDecimal;
use bigdecimal::{Context as MathContext, FromPrimitive, RoundingMode, ToPrimitive, Zero};
use flatlaf::util::number_format::NumberFormat;
use flatlaf::Value;

use crate::context::Context;
use crate::converter::{NumberConverter, ObjectConverter};
use crate::range::Range;

pub fn decimal_value(v: BigDecimal) -> Value {
    Value::Object(Rc::new(v))
}

//---- statistics ----

fn round(v: BigDecimal, digits: NonZeroU64) -> BigDecimal {
    if v.digits() > digits.get() { v.with_precision_round(digits, RoundingMode::HalfEven) } else { v }
}

pub fn sum(v: &[BigDecimal]) -> BigDecimal {
    v.iter().sum()
}
/// Mean value, rounded to a number of significant digits. `None` if there are no values.
pub fn mean(v: &[BigDecimal], digits: NonZeroU64) -> Option<BigDecimal> {
    exact_mean(v).map(|m| round(m, digits))
}
fn exact_mean(v: &[BigDecimal]) -> Option<BigDecimal> {
    (!v.is_empty()).then(|| sum(v) / BigDecimal::from(v.len() as u64))
}
fn exact_variance(v: &[BigDecimal], sample: bool) -> Option<BigDecimal> {
    let m = exact_mean(v)?;
    let n = v.len() - usize::from(sample && v.len() > 1);
    Some(v.iter().map(|x| (x - &m).square()).sum::<BigDecimal>() / BigDecimal::from(n as u64))
}
/// Variance of all values, or that of a sample of values.
pub fn variance(v: &[BigDecimal], sample: bool, digits: NonZeroU64) -> Option<BigDecimal> {
    exact_variance(v, sample).map(|v| round(v, digits))
}
/// Standard deviation of all values, or that of a sample of values.
pub fn standard_deviation(v: &[BigDecimal], sample: bool, digits: NonZeroU64) -> Option<BigDecimal> {
    sqrt(&exact_variance(v, sample)?, digits)
}
/// Square root; `None` for negative numbers.
pub fn sqrt(v: &BigDecimal, digits: NonZeroU64) -> Option<BigDecimal> {
    v.sqrt_with_context(&MathContext::new(digits, RoundingMode::HalfEven))
}
/// Range from the smallest to the largest value.
pub fn range(v: &[BigDecimal]) -> Option<DecimalRange> {
    Some(DecimalRange { min: v.iter().min()?.clone(), max: v.iter().max()?.clone() })
}

//---- range ----

/// Range of decimal numbers (`BigDecimalRange`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecimalRange {
    pub min: BigDecimal,
    pub max: BigDecimal,
}
impl DecimalRange {
    /// The bounds may be in any order.
    pub fn new(a: BigDecimal, b: BigDecimal) -> DecimalRange {
        if b < a { DecimalRange { min: b, max: a } } else { DecimalRange { min: a, max: b } }
    }
    /// Changes the size by a factor and keeps the center.
    pub fn stretch(&self, factor: &BigDecimal) -> DecimalRange {
        self.stretch_both(factor, factor)
    }
    /// Changes the distances of both bounds to the center.
    pub fn stretch_both(&self, lower: &BigDecimal, upper: &BigDecimal) -> DecimalRange {
        let (center, half) = ((&self.min + &self.max).half(), (&self.max - &self.min).half());
        DecimalRange { min: &center - &half * lower, max: &center + &half * upper }
    }
    /// The range at a position (0 - 1) between this range and another one.
    pub fn intermediate(&self, target: &DecimalRange, position: &BigDecimal) -> DecimalRange {
        let at = |a: &BigDecimal, b: &BigDecimal| a + (b - a) * position;
        DecimalRange { min: at(&self.min, &target.min), max: at(&self.max, &target.max) }
    }
    /// The smallest range that contains both ranges.
    pub fn union(&self, other: &DecimalRange) -> DecimalRange {
        DecimalRange { min: (&self.min).min(&other.min).clone(), max: (&self.max).max(&other.max).clone() }
    }
}
impl Default for DecimalRange {
    /// From 0 to 1.
    fn default() -> DecimalRange {
        DecimalRange { min: 0.into(), max: 1.into() }
    }
}
impl Range for DecimalRange {
    type Item = BigDecimal;
    fn lower(&self) -> BigDecimal {
        self.min.clone()
    }
    fn upper(&self) -> BigDecimal {
        self.max.clone()
    }
    fn adjust(&mut self, lower: Option<BigDecimal>, upper: Option<BigDecimal>) {
        let size = &self.max - &self.min;
        (self.min, self.max) = match (lower, upper) {
            (Some(a), Some(b)) => (a, b),
            (Some(a), None) => (a.clone(), a + size),
            (None, Some(b)) => (&b - size, b),
            (None, None) => return,
        };
    }
    fn minimum(&self) -> f64 {
        self.min.to_f64().unwrap_or_default()
    }
    fn maximum(&self) -> f64 {
        self.max.to_f64().unwrap_or_default()
    }
    fn contains(&self, v: &BigDecimal) -> bool {
        *v >= self.min && *v <= self.max
    }
}
impl fmt::Display for DecimalRange {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} - {}", self.min.to_plain_string(), self.max.to_plain_string())
    }
}

//---- converter ----

/// Converts decimal numbers (`BigDecimalConverter`). Text after a number is ignored.
///
/// In contrast to Java, no digits are lost when texts are converted to numbers.
/// A context can contain the pattern of a [`NumberFormat`] as user object.
pub struct DecimalConverter {
    pub format: NumberFormat,
}
impl Default for DecimalConverter {
    /// Two fraction digits.
    fn default() -> DecimalConverter {
        DecimalConverter { format: NumberFormat { min_fraction_digits: 2, max_fraction_digits: 2, ..NumberFormat::decimal() } }
    }
}
impl ObjectConverter for DecimalConverter {
    fn to_text(&self, v: &Value, context: &Context) -> String {
        let Some(n) = v.as_object::<BigDecimal>() else { return String::new() };
        let mut f = context.user_object().as_str().map_or_else(|| self.format.clone(), NumberFormat::pattern);
        f.grouping &= NumberConverter::is_grouping_used();
        let n = n * BigDecimal::from_f64(f.multiplier).unwrap_or_else(|| 1.into());
        f.format_digits(&n.to_plain_string())
    }
    fn to_value(&self, s: &str, _: &Context) -> Value {
        let (sign, s) = s.strip_prefix('-').map_or(("", s), |s| ("-", s));
        let s = s.strip_prefix(&self.format.prefix).unwrap_or(s);
        let Some(v) = parse_prefix(s) else { return Value::Null };
        let v = if sign.is_empty() { v } else { -v };
        let multiplier = BigDecimal::from_f64(self.format.multiplier).filter(|m| !m.is_zero());
        decimal_value(multiplier.map_or_else(|| v.clone(), |m| &v / m))
    }
}
/// The number at the start of a text. Commas between digits are ignored.
fn parse_prefix(s: &str) -> Option<BigDecimal> {
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    let integer = s.bytes().take_while(|c| c.is_ascii_digit() || *c == b',').count();
    let mut end = integer;
    if s[end..].starts_with('.') {
        end += 1 + digits(&s[end + 1..]);
    }
    let number = s[..end].replace(',', "");
    if !number.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let exponent = s[end..].strip_prefix('E').map_or(0, |e| {
        let sign = usize::from(e.starts_with('-'));
        e[..sign + digits(&e[sign..])].parse::<i32>().unwrap_or(0)
    });
    format!("{number}E{exponent}").parse().ok()
}
