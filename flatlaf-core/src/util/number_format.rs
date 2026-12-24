//! Formats and parses numbers like `java.text.DecimalFormat` (US English).

use crate::Value;

/// How numbers are rounded that have too many digits (`java.math.RoundingMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RoundingMode {
    /// Away from zero.
    Up,
    /// Towards zero.
    Down,
    /// Towards positive infinity.
    Ceiling,
    /// Towards negative infinity.
    Floor,
    HalfUp,
    HalfDown,
    #[default]
    HalfEven,
}

/// Format for numbers (`DecimalFormat`).
#[derive(Clone, Debug, PartialEq)]
pub struct NumberFormat {
    pub min_integer_digits: usize,
    /// Higher digits are omitted if there are more.
    pub max_integer_digits: usize,
    pub min_fraction_digits: usize,
    pub max_fraction_digits: usize,
    /// Whether `,` is written between groups of three digits.
    pub grouping: bool,
    /// Numbers are multiplied before they are formatted; e.g. 100 for percent.
    pub multiplier: f64,
    pub prefix: String,
    pub suffix: String,
    pub rounding: RoundingMode,
}

impl NumberFormat {
    /// Up to three fraction digits, with grouping (`NumberFormat.getNumberInstance()`).
    pub fn decimal() -> NumberFormat {
        NumberFormat {
            min_integer_digits: 1,
            max_integer_digits: usize::MAX,
            min_fraction_digits: 0,
            max_fraction_digits: 3,
            grouping: true,
            multiplier: 1.0,
            prefix: String::new(),
            suffix: String::new(),
            rounding: RoundingMode::HalfEven,
        }
    }
    pub fn integer() -> NumberFormat {
        NumberFormat { max_fraction_digits: 0, ..NumberFormat::decimal() }
    }
    pub fn percent() -> NumberFormat {
        NumberFormat { multiplier: 100.0, suffix: "%".into(), ..NumberFormat::integer() }
    }
    /// Amount with two fraction digits after a currency symbol.
    pub fn currency(symbol: &str) -> NumberFormat {
        NumberFormat { min_fraction_digits: 2, max_fraction_digits: 2, prefix: symbol.into(), ..NumberFormat::decimal() }
    }
    /// Format for a pattern like `#,##0.00`, `000` or `$0.#`. Exponents and separate patterns for
    /// negative numbers are not supported.
    pub fn pattern(pattern: &str) -> NumberFormat {
        let is_digit = |c: char| matches!(c, '#' | '0' | ',' | '.');
        let (mut affixes, mut digits) = ([String::new(), String::new()], String::new());
        let mut quoted = false;
        for c in pattern.split(';').next().unwrap_or_default().chars() {
            match c {
                '\'' => quoted = !quoted,
                c if !quoted && is_digit(c) => digits.push(c),
                c => affixes[usize::from(!digits.is_empty())].push(c),
            }
        }
        let [prefix, suffix] = affixes;
        let (integer, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
        let count = |s: &str, c: char| s.matches(c).count();
        NumberFormat {
            min_integer_digits: if fraction.contains('#') && !digits.contains('0') { 1 } else { count(integer, '0') },
            max_integer_digits: usize::MAX,
            min_fraction_digits: count(fraction, '0'),
            max_fraction_digits: count(fraction, '0') + count(fraction, '#'),
            grouping: integer.contains(','),
            multiplier: if prefix.contains('%') || suffix.contains('%') { 100.0 } else { 1.0 },
            prefix,
            suffix,
            rounding: RoundingMode::HalfEven,
        }
    }

    pub fn format(&self, v: f64) -> String {
        if v.is_nan() {
            return "NaN".into();
        }
        let v = v * self.multiplier;
        let mut out = String::from(if v.is_sign_negative() { "-" } else { "" });
        out.push_str(&self.prefix);
        if v.is_infinite() {
            return out + "\u{221e}" + &self.suffix;
        }
        self.push_digits(out, &round(v.abs(), v < 0.0, self.max_fraction_digits, self.rounding))
    }
    /// Formats a decimal number of any length that is given as text, e.g. `-12.5`.
    /// It is not multiplied with [`NumberFormat::multiplier`].
    pub fn format_digits(&self, v: &str) -> String {
        let (sign, v) = v.strip_prefix('-').map_or(("", v), |v| ("-", v));
        let v = if v.contains('.') { v.into() } else { format!("{v}.") };
        let exact = format!("{v:0<width$}", width = v.find('.').unwrap_or(0) + 1 + self.max_fraction_digits);
        let digits = round_digits(&exact, !sign.is_empty(), self.max_fraction_digits, self.rounding);
        self.push_digits(format!("{sign}{}", self.prefix), &digits)
    }
    fn push_digits(&self, mut out: String, digits: &str) -> String {
        let (integer, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        let mut integer = if integer == "0" { "" } else { integer };
        integer = &integer[integer.len().saturating_sub(self.max_integer_digits)..];
        let mut fraction = String::from(fraction);
        while fraction.len() > self.min_fraction_digits && fraction.ends_with('0') {
            fraction.pop();
        }
        let zeros = self.min_integer_digits.saturating_sub(integer.len());
        let n = zeros + integer.len();
        for (i, c) in std::iter::repeat_n('0', zeros).chain(integer.chars()).enumerate() {
            if self.grouping && i > 0 && (n - i) % 3 == 0 {
                out.push(',');
            }
            out.push(c);
        }
        if !fraction.is_empty() {
            out.push('.');
            out.push_str(&fraction);
        } else if n == 0 {
            out.push('0');
        }
        out + &self.suffix
    }
    /// Parses a number at the start of a text; prefix and suffix are required.
    pub fn parse(&self, s: &str) -> Option<f64> {
        let (negative, rest) = s.strip_prefix('-').map_or((false, s), |r| (true, r));
        let rest = rest.strip_prefix(&self.prefix)?;
        let (v, n) = parse_number_prefix(rest).filter(|_| !rest.starts_with('-'))?;
        if !rest[n..].starts_with(&self.suffix) {
            return None;
        }
        let v = v / self.multiplier;
        Some(if negative { -v } else { v })
    }
}

/// Digits of a positive number with the given number of fraction digits.
fn round(v: f64, negative: bool, digits: usize, mode: RoundingMode) -> String {
    // more digits do not exist
    let digits = digits.min(1074);
    if mode == RoundingMode::HalfEven {
        return format!("{v:.digits$}");
    }
    round_digits(&format!("{v:.1074}"), negative, digits, mode)
}
/// Rounds a positive number that has at least the given number of fraction digits.
fn round_digits(exact: &str, negative: bool, digits: usize, mode: RoundingMode) -> String {
    let cut = exact.find('.').unwrap_or(0) + 1 + digits;
    let rest = &exact.as_bytes()[cut..];
    let half = rest.first().map_or(std::cmp::Ordering::Less, |c| c.cmp(&b'5').then(if rest[1..].iter().any(|c| *c != b'0') { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal }));
    let some = rest.iter().any(|c| *c != b'0');
    let up = match mode {
        RoundingMode::Up => some,
        RoundingMode::Down => false,
        RoundingMode::HalfEven => half.is_gt() || half.is_eq() && exact[..cut].trim_end_matches('.').ends_with(['1', '3', '5', '7', '9']),
        RoundingMode::Ceiling => some && !negative,
        RoundingMode::Floor => some && negative,
        RoundingMode::HalfUp => half.is_ge(),
        RoundingMode::HalfDown => half.is_gt(),
    };
    let mut out = exact.as_bytes()[..cut].to_vec();
    if up {
        let mut carry = true;
        for c in out.iter_mut().rev().filter(|c| **c != b'.') {
            if *c == b'9' {
                *c = b'0';
            } else {
                *c += 1;
                carry = false;
                break;
            }
        }
        if carry {
            out.insert(0, b'1');
        }
    }
    String::from_utf8(out).unwrap_or_default().trim_end_matches('.').to_string()
}

/// The number in a value; also of objects that contain a number like `i64` or `f64`.
pub fn value_to_f64(v: &Value) -> Option<f64> {
    macro_rules! object {
        ($($t:ty)*) => { None$(.or_else(|| v.as_object::<$t>().map(|x| *x as f64)))* };
    }
    match v {
        Value::Int(i) => Some(*i as f64),
        // shortest decimal representation, e.g. 0.1 instead of 0.10000000149
        Value::Float(f) => f.to_string().parse().ok(),
        Value::Object(_) => object!(f64 i64 u64 u32 i16 u16 i8 u8 usize isize),
        _ => None,
    }
}

/// Parses a number at the start of a text like `NumberFormat` for English: with `,` between
/// groups of digits, a decimal point and an exponent after `E`. Returns the number and the
/// length of the parsed text in bytes.
pub fn parse_number_prefix(s: &str) -> Option<(f64, usize)> {
    let b = s.as_bytes();
    let mut i = usize::from(b.first() == Some(&b'-'));
    let mut digits = String::from(&s[..i]);
    let mut count = 0;
    while let Some(c) = b.get(i) {
        match c {
            b'0'..=b'9' => {
                digits.push(*c as char);
                count += 1;
            }
            b',' if count > 0 && b.get(i + 1).is_some_and(u8::is_ascii_digit) => {}
            _ => break,
        }
        i += 1;
    }
    if b.get(i) == Some(&b'.') && (count > 0 || b.get(i + 1).is_some_and(u8::is_ascii_digit)) {
        digits.push_str(if count == 0 { "0." } else { "." });
        i += 1;
        while let Some(c) = b.get(i).filter(|c| c.is_ascii_digit()) {
            digits.push(*c as char);
            count += 1;
            i += 1;
        }
    }
    if count == 0 {
        return None;
    }
    if b.get(i) == Some(&b'E') {
        let sign = usize::from(b.get(i + 1) == Some(&b'-'));
        let n = b[i + 1 + sign..].iter().take_while(|c| c.is_ascii_digit()).count();
        if n > 0 {
            let end = i + 1 + sign + n;
            digits.push_str(&s[i..end]);
            i = end;
        }
    }
    digits.parse().ok().map(|v| (v, i))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        let f = NumberFormat::decimal();
        for (v, s) in [(1234.5678, "1,234.568"), (-0.001, "-0.001"), (1234567.0, "1,234,567"), (1e20, "100,000,000,000,000,000,000"), (0.0005, "0.001"), (0.0015, "0.002"), (f64::NAN, "NaN")] {
            assert_eq!(f.format(v), s);
        }
        assert_eq!((NumberFormat::integer().format(-0.001), NumberFormat::integer().format(2.5)), ("-0".into(), "2".into()));
        assert_eq!((NumberFormat::percent().format(0.256), NumberFormat::percent().parse("25%")), ("26%".into(), Some(0.25)));
        let c = NumberFormat::currency("$");
        assert_eq!((c.format(-5.0), c.format(1234.567), c.parse("-$12.50"), c.parse("12.50")), ("-$5.00".into(), "$1,234.57".into(), Some(-12.5), None));
        for (p, v, s) in [("000", 5.0, "005"), ("#,##0.00", 1234.5, "1,234.50"), ("#.#", 0.25, "0.2"), ("#.00", 0.25, ".25"), ("#", 0.25, "0"), ("#,###.0", 0.25, ".2"), ("#.#", 0.0, "0"), ("0.0 'x'", 1.0, "1.0 x"), ("0%", 0.5, "50%")] {
            assert_eq!(NumberFormat::pattern(p).format(v), s, "{p}");
        }
        assert_eq!(NumberFormat { max_integer_digits: 2, ..f }.format(12345.0), "45");
    }

    #[test]
    fn rounding() {
        use RoundingMode::*;
        // 2.5, -2.5, 1.1, -1.9, 9.5
        for (m, s) in [(Up, "3 -3 2 -2 10"), (Down, "2 -2 1 -1 9"), (Ceiling, "3 -2 2 -1 10"), (Floor, "2 -3 1 -2 9"), (HalfUp, "3 -3 1 -2 10"), (HalfDown, "2 -2 1 -2 9"), (HalfEven, "2 -2 1 -2 10")] {
            let f = NumberFormat { rounding: m, ..NumberFormat::integer() };
            assert_eq!([2.5, -2.5, 1.1, -1.9, 9.5].map(|v| f.format(v)).join(" "), s, "{m:?}");
        }
        assert_eq!(NumberFormat { rounding: HalfUp, max_fraction_digits: 2, ..NumberFormat::decimal() }.format(0.125), "0.13");
    }

    #[test]
    fn prefixes() {
        assert_eq!(parse_number_prefix("1,234.5x"), Some((1234.5, 7)));
        assert_eq!(parse_number_prefix("abc"), None);
        assert_eq!(value_to_f64(&Value::Float(0.1)), Some(0.1));
    }
}
