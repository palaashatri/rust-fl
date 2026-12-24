//! Utilities (`com.jidesoft.utils`).

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::Hash;

use chrono::{Datelike, Duration, NaiveDateTime, Timelike, Weekday};
use flatlaf::util::date_format::{add_months, parse_date_time, week_of_year};
use flatlaf::{Color, Insets};

use crate::range::{NumericRange, TimeRange};

//---- texts ----

/// First character in upper case and the others in lower case.
pub fn to_camel_case(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c.flat_map(char::to_lowercase)).collect())
}
/// Joins texts like `[1, 2]`. The result is empty without brackets if there are no items.
pub fn string_list<T: ToString>(open: &str, close: &str, separator: &str, items: &[T]) -> String {
    format!("{open}{}{close}", items.iter().map(T::to_string).collect::<Vec<_>>().join(separator))
}
pub fn count_char(c: char, s: &str) -> usize {
    s.chars().filter(|x| *x == c).count()
}
/// Replaces line breaks by `<br>`; other characters are not changed.
pub fn format_html_sub_string(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\n', "<br>")
}

/// Characters that have a special meaning in search texts (`WildcardSupport`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WildcardSupport {
    pub zero_or_one: char,
    pub zero_or_more: char,
    pub one_or_more: char,
}
impl Default for WildcardSupport {
    /// `?`, `*` and `+`
    fn default() -> WildcardSupport {
        WildcardSupport { zero_or_one: '?', zero_or_more: '*', one_or_more: '+' }
    }
}
impl WildcardSupport {
    /// Converts to a regular expression. Although its name is different, `?` matches exactly one character.
    pub fn convert(&self, s: &str) -> String {
        let mut out = String::new();
        for c in s.chars() {
            if c == self.zero_or_one {
                out.push('.');
            } else if c == self.zero_or_more {
                out.push_str(".*");
            } else if c == self.one_or_more {
                out.push_str("..*");
            } else {
                if "\\.[](){}^$|?*+#&-~".contains(c) {
                    out.push('\\');
                }
                out.push(c);
            }
        }
        out
    }
}

//---- Base64 ----

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encodes bytes as Base64 text (`Base64.encodeBytes()`), optionally with a line break after 76 chars.
pub fn base64_encode(bytes: &[u8], break_lines: bool) -> String {
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for (i, c) in bytes.chunks(3).enumerate() {
        if break_lines && i > 0 && i % 19 == 0 {
            out.push('\n');
        }
        let n = c.iter().fold(0, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - c.len()));
        out.extend((0..4).map(|i| if i > c.len() { '=' } else { BASE64[(n >> (18 - 6 * i)) as usize & 63] as char }));
    }
    out
}
/// Compresses bytes with gzip before encoding them. [`base64_decode`] also decompresses them.
pub fn base64_encode_gzip(bytes: &[u8], break_lines: bool) -> std::io::Result<String> {
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut e, bytes)?;
    Ok(base64_encode(&e.finish()?, break_lines))
}
/// Decodes Base64 text up to the first `=`. White space is ignored, and so are chars at the end that are no
/// complete group of four. If the bytes are compressed with gzip, then they are decompressed.
/// Returns `None` if the text contains other chars.
pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut n, mut count, mut padding) = (0u32, 0, 0);
    for b in s.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let v = if b == b'=' { padding += 1; 0 } else { BASE64.iter().position(|c| *c == b)? as u32 };
        n = n << 6 | v;
        count += 1;
        if count == 4 {
            out.extend(&n.to_be_bytes()[1..4 - padding.min(2)]);
            if padding > 0 {
                break;
            }
            (n, count) = (0, 0);
        }
    }
    if out.starts_with(&[0x1f, 0x8b]) {
        let mut d = Vec::new();
        if std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&out[..]), &mut d).is_ok() {
            return Some(d);
        }
    }
    Some(out)
}

//---- numbers ----

/// Insets with fractions (`Insets2D`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets2D {
    pub top: f64,
    pub left: f64,
    pub bottom: f64,
    pub right: f64,
}
impl Insets2D {
    pub const fn new(top: f64, left: f64, bottom: f64, right: f64) -> Insets2D {
        Insets2D { top, left, bottom, right }
    }
}
impl From<Insets> for Insets2D {
    fn from(i: Insets) -> Insets2D {
        Insets2D::new(i.top.into(), i.left.into(), i.bottom.into(), i.right.into())
    }
}

pub fn sum(v: &[f64]) -> f64 {
    v.iter().sum()
}
/// `None` if there are no values.
pub fn mean(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| sum(v) / v.len() as f64)
}
/// Variance of all values, or that of a sample of values.
pub fn variance(v: &[f64], sample: bool) -> Option<f64> {
    let m = mean(v)?;
    let n = v.len() - usize::from(sample && v.len() > 1);
    Some(v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n as f64)
}
/// Standard deviation of all values, or that of a sample of values.
pub fn standard_deviation(v: &[f64], sample: bool) -> Option<f64> {
    variance(v, sample).map(f64::sqrt)
}
pub fn numeric_range(v: &[f64]) -> Option<NumericRange> {
    v.iter().map(|x| NumericRange { min: *x, max: *x }).reduce(|a, b| a.union(&b))
}

//---- colors ----

/// Changes the brightness of a color: 0 is black, 0.5 the color itself and 1 white.
pub fn derived_color(c: Color, ratio: f32) -> Color {
    let [h, s, l] = rgb_to_hsl(c);
    let ratio = ratio.clamp(0.0, 1.0);
    let l = if ratio < 0.5 { l * 2.0 * ratio } else { l + (1.0 - l) * 2.0 * (ratio - 0.5) };
    hsl_to_rgb([h, s, l])
}
/// Hue, saturation and lightness from 0 to 1.
pub fn rgb_to_hsl(c: Color) -> [f32; 3] {
    let [r, g, b] = [c.r, c.g, c.b].map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) / 2.0, max - min);
    if d == 0.0 {
        return [0.0, 0.0, l];
    }
    let s = d / if l > 0.5 { 2.0 - max - min } else { max + min };
    let h = if max == r { (g - b) / d } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    [(h / 6.0).rem_euclid(1.0), s, l]
}
pub fn hsl_to_rgb([h, s, l]: [f32; 3]) -> Color {
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let value = |t: f32| {
        let t = t.rem_euclid(1.0);
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v * 255.0).round() as u8
    };
    Color::rgb(value(h + 1.0 / 3.0), value(h), value(h - 1.0 / 3.0))
}
/// Difference of two colors in HSL: degrees of the hue (-180 to 180), and percent of the possible
/// change of saturation and lightness (-100 to 100).
pub fn color_difference(from: [f32; 3], to: [f32; 3]) -> [i32; 3] {
    let hue = ((to[0] - from[0]) * 360.0 + 180.0).rem_euclid(360.0) - 180.0;
    let percent = |a: f32, b: f32| {
        let possible = if b > a { 1.0 - a } else { a };
        if possible == 0.0 { 0.0 } else { (b - a) / possible * 100.0 }
    };
    [hue as i32, percent(from[1], to[1]) as i32, percent(from[2], to[2]) as i32]
}
/// Changes a color by a difference that was calculated with [`color_difference`].
pub fn apply_color_difference(c: [f32; 3], difference: [i32; 3]) -> [f32; 3] {
    let percent = |v: f32, d: i32| if d > 0 { v + (1.0 - v) * d as f32 / 100.0 } else { v * (1.0 + d as f32 / 100.0) };
    [(c[0] + difference[0] as f32 / 360.0).rem_euclid(1.0), percent(c[1], difference[1]), percent(c[2], difference[2])]
}
pub fn to_grayscale(c: Color) -> Color {
    // luminance in linear color space, like ColorSpace.CS_GRAY
    let linear = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    let y = 0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b);
    let v = if y <= 0.0031308 { y * 12.92 } else { 1.055 * y.powf(1.0 / 2.4) - 0.055 };
    let v = (v * 255.0).round() as u8;
    Color::rgba(v, v, v, c.a)
}

//---- date and time ----

/// Part of a date and time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateField {
    Year,
    Quarter,
    Month,
    /// Week that starts with Sunday.
    Week,
    Day,
    Hour,
    Minute,
    Second,
    Millisecond,
}

fn now() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}
/// Number that is greater by 1 for the next year, quarter, month etc.
fn index(d: NaiveDateTime, f: DateField) -> i64 {
    let months = d.year() as i64 * 12 + d.month0() as i64;
    let t = d.and_utc();
    match f {
        DateField::Year => d.year() as i64,
        DateField::Quarter => months.div_euclid(3),
        DateField::Month => months,
        // 1970-01-04 was a Sunday
        DateField::Week => (t.timestamp().div_euclid(86400) - 3).div_euclid(7),
        DateField::Day => t.timestamp().div_euclid(86400),
        DateField::Hour => t.timestamp().div_euclid(3600),
        DateField::Minute => t.timestamp().div_euclid(60),
        DateField::Second => t.timestamp(),
        DateField::Millisecond => t.timestamp_millis(),
    }
}
/// Whether two dates are e.g. in the same month of the same year.
pub fn is_same(a: NaiveDateTime, b: NaiveDateTime, f: DateField) -> bool {
    index(a, f) == index(b, f)
}
/// Whether a field has the same value, e.g. March of any year (`TimeUtils.isSameMonth()` etc.).
pub fn is_same_in_field(a: NaiveDateTime, b: NaiveDateTime, f: DateField) -> bool {
    let value = |d: NaiveDateTime| match f {
        DateField::Year => d.year() as u32,
        DateField::Quarter => d.month0() / 3,
        DateField::Month => d.month(),
        DateField::Week => week_of_year(d.date(), Weekday::Sun, 1),
        DateField::Day => d.day(),
        DateField::Hour => d.hour(),
        DateField::Minute => d.minute(),
        DateField::Second => d.second(),
        DateField::Millisecond => d.nanosecond() / 1_000_000,
    };
    value(a) == value(b)
}
/// Whether a date is in the current day, week etc. (`isToday()`, `isThisWeek()`).
pub fn is_current(d: NaiveDateTime, f: DateField) -> bool {
    is_same(d, now(), f)
}
/// Whether a date is in the previous day, week etc. (`isYesterday()`, `isLastWeek()`).
pub fn is_previous(d: NaiveDateTime, f: DateField) -> bool {
    index(d, f) == index(now(), f) - 1
}
/// Whether a date is in the next day, week etc. (`isTomorrow()`, `isNextWeek()`).
pub fn is_next(d: NaiveDateTime, f: DateField) -> bool {
    index(d, f) == index(now(), f) + 1
}
/// The most significant field that is different.
pub fn most_significant_difference(a: NaiveDateTime, b: NaiveDateTime) -> Option<DateField> {
    use DateField::*;
    [Year, Month, Week, Day, Hour, Minute, Second, Millisecond].into_iter().find(|f| !is_same(a, b, *f))
}
/// Adds days.
pub fn adjust_date(d: NaiveDateTime, days: i64) -> NaiveDateTime {
    d.checked_add_signed(Duration::days(days)).unwrap_or(d)
}
/// Adds months; the day is changed if the month has less days.
pub fn adjust_month(d: NaiveDateTime, months: i32) -> NaiveDateTime {
    add_months(d.date(), months).and_time(d.time())
}
/// Range from the first to the last date.
pub fn range_of_dates(v: &[NaiveDateTime]) -> Option<TimeRange> {
    Some(TimeRange { min: *v.iter().min()?, max: *v.iter().max()? })
}
/// Absolute difference in weeks, days, hours, minutes or seconds, or in years with 364 days.
pub fn difference(a: NaiveDateTime, b: NaiveDateTime, f: DateField) -> f64 {
    let ms = (a - b).num_milliseconds().unsigned_abs() as f64;
    let day = 86_400_000.0;
    ms / match f {
        DateField::Year => 364.0 * day,
        DateField::Quarter => 91.0 * day,
        DateField::Month => 28.0 * day,
        DateField::Week => 7.0 * day,
        DateField::Day => day,
        DateField::Hour => 3_600_000.0,
        DateField::Minute => 60_000.0,
        DateField::Second => 1000.0,
        DateField::Millisecond => 1.0,
    }
}
/// Parses a time like `14-Nov-2023 10:20:30`.
pub fn create_time(s: &str) -> Option<NaiveDateTime> {
    parse_date_time("dd-MMM-yyyy HH:mm:ss", s)
}

//---- lists ----

/// A list that finds the index of items fast (`CachedArrayList` and `CachedVector`).
/// The indices are calculated when they are needed the first time after a change.
#[derive(Clone, Debug)]
pub struct CachedList<T> {
    items: Vec<T>,
    cache: RefCell<Option<HashMap<T, usize>>>,
}
impl<T> Default for CachedList<T> {
    fn default() -> CachedList<T> {
        CachedList { items: Vec::new(), cache: RefCell::new(None) }
    }
}
impl<T: Clone + Eq + Hash> CachedList<T> {
    pub fn new(items: Vec<T>) -> CachedList<T> {
        CachedList { items, cache: RefCell::new(None) }
    }
    /// Index of the first equal item.
    pub fn index_of(&self, item: &T) -> Option<usize> {
        let mut cache = self.cache.borrow_mut();
        let map = cache.get_or_insert_with(|| self.items.iter().enumerate().rev().map(|(i, t)| (t.clone(), i)).collect());
        map.get(item).copied()
    }
    /// The items for changes.
    pub fn items_mut(&mut self) -> &mut Vec<T> {
        *self.cache.get_mut() = None;
        &mut self.items
    }
    pub fn push(&mut self, item: T) {
        if let Some(c) = self.cache.get_mut() {
            c.entry(item.clone()).or_insert(self.items.len());
        }
        self.items.push(item);
    }
}
impl<T> std::ops::Deref for CachedList<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.items
    }
}

/// A list that is always sorted (`SortedList`).
pub struct SortedList<T> {
    items: Vec<T>,
    comparator: Box<dyn Fn(&T, &T) -> Ordering>,
}
impl<T> SortedList<T> {
    pub fn new(mut items: Vec<T>, comparator: impl Fn(&T, &T) -> Ordering + 'static) -> SortedList<T> {
        items.sort_by(&comparator);
        SortedList { items, comparator: Box::new(comparator) }
    }
    /// Adds an item behind equal ones and returns its index.
    pub fn insert(&mut self, item: T) -> usize {
        let i = self.items.partition_point(|x| (self.comparator)(x, &item).is_le());
        self.items.insert(i, item);
        i
    }
    pub fn remove(&mut self, index: usize) -> T {
        self.items.remove(index)
    }
    /// Index of an equal item.
    pub fn index_of(&self, item: &T) -> Option<usize> {
        let i = self.items.partition_point(|x| (self.comparator)(x, item).is_lt());
        self.items.get(i).filter(|x| (self.comparator)(x, item).is_eq()).map(|_| i)
    }
}
impl<T> std::ops::Deref for SortedList<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.items
    }
}
