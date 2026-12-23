//! Parsing of numbers (`org.jdesktop.swingx.text`).

use flatlaf::swing::spinner::format_decimal;
use flatlaf::swing::text::Formatter;
pub use flatlaf::util::number_format::parse_number_prefix;
use flatlaf::Value;

/// Parses a number. Other than [`parse_number_prefix`], the text must not contain anything else
/// (`NumberFormatExt`). The error is the index of the first wrong character.
pub fn parse_number_strict(s: &str) -> Result<f64, usize> {
    match parse_number_prefix(s) {
        Some((v, n)) if n == s.len() => Ok(v),
        r => Err(r.map_or(0, |r| r.1)),
    }
}

/// Type of the values of a [`StrictNumberFormatter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberType {
    Int,
    Float,
}

/// Formatter for numbers that rejects values which are outside of the range of the type
/// (`StrictNumberFormatter`), instead of changing them.
#[derive(Clone, Copy, Debug)]
pub struct StrictNumberFormatter {
    pub number_type: NumberType,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Whether the whole text must be a number, instead of only its start.
    pub complete: bool,
    /// Maximum number of digits after the decimal point.
    pub fraction_digits: usize,
}

impl StrictNumberFormatter {
    pub fn int(min: Option<i32>, max: Option<i32>) -> StrictNumberFormatter {
        StrictNumberFormatter { number_type: NumberType::Int, min: min.map(f64::from), max: max.map(f64::from), complete: false, fraction_digits: 0 }
    }
    pub fn float(min: Option<f64>, max: Option<f64>) -> StrictNumberFormatter {
        StrictNumberFormatter { number_type: NumberType::Float, min, max, complete: false, fraction_digits: 3 }
    }
    /// Converts a text. The error describes the reason.
    pub fn parse(&self, s: &str) -> Result<Value, String> {
        let v = if self.complete { parse_number_strict(s).ok() } else { parse_number_prefix(s).map(|r| r.0) };
        let v = v.ok_or_else(|| format!("\"{s}\" is not a number"))?;
        let (low, high) = match self.number_type {
            NumberType::Int => (i32::MIN as f64, i32::MAX as f64),
            NumberType::Float => (f32::MIN as f64, f32::MAX as f64),
        };
        if v < self.min.map_or(low, |m| m.max(low)) || v > self.max.map_or(high, |m| m.min(high)) {
            return Err("Value not within min/max range".into());
        }
        Ok(match self.number_type {
            NumberType::Int => Value::Int(v as i32),
            NumberType::Float => Value::Float(v as f32),
        })
    }
}

impl Formatter for StrictNumberFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        self.parse(s).ok()
    }
    fn value_to_string(&self, v: &Value) -> String {
        match v {
            Value::Int(i) => format_decimal(*i as f64, 0, true),
            Value::Float(f) => format_decimal(*f as f64, self.fraction_digits, true),
            _ => String::new(),
        }
    }
}
