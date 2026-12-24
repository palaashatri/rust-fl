//! Comparators for texts, numbers, dates and other values (`com.jidesoft.comparator`).
//!
//! [`compare`] uses the comparator that is registered for the type of the values.

use std::cmp::Ordering;
use std::rc::Rc;

use bigdecimal::BigDecimal;
use flatlaf::swing::renderer::value_text;
use flatlaf::util::number_format::value_to_f64;
use flatlaf::Value;

use crate::context::{value_to_date, AnyNumber, AnyValue, Context, Registry, TypeKey};

/// Compares two values. `Value::Null` is less than all others.
pub type Comparator = Rc<dyn Fn(&Value, &Value) -> Ordering>;

/// Context for comparing the absolute values of numbers.
pub const ABSOLUTE_VALUE: &str = "AbsoluteValue";
/// Context for comparing texts with numbers, see [`compare_alphanum`].
pub const ALPHANUM: &str = "Alphanum";
pub const ALPHANUM_IGNORE_CASE: &str = "Alphanum_Ignorecase";
/// Context for comparing the characters of texts.
pub const IGNORE_LOCALE: &str = "IgnoreLocale";
pub const IGNORE_LOCALE_IGNORE_CASE: &str = "IgnoreLocale_Ignorecase";
/// Context for comparing texts like in a dictionary, but without case.
pub const SECONDARY: &str = "Secondary";
/// Context for comparing texts like in a dictionary, but without case and accents.
pub const IGNORE_CASE: &str = "Ignorecase";

/// Compares texts with numbers by the numbers, so that `a2` is before `a10`
/// (`AlphanumComparator`). Longer numbers are greater, even if they start with zeros.
pub fn compare_alphanum(a: &str, b: &str, case_sensitive: bool) -> Ordering {
    fn chunk(s: &str) -> (&str, &str) {
        let digit = s.starts_with(|c: char| c.is_ascii_digit());
        s.split_at(s.find(|c: char| c.is_ascii_digit() != digit).unwrap_or(s.len()))
    }
    let (mut a, mut b) = (a, b);
    while !a.is_empty() && !b.is_empty() {
        let (x, y);
        (x, a) = chunk(a);
        (y, b) = chunk(b);
        let digits = x.as_bytes()[0].is_ascii_digit() && y.as_bytes()[0].is_ascii_digit();
        let o = if digits { x.len().cmp(&y.len()).then(x.cmp(y)) } else { compare_chars(x, y, case_sensitive) };
        if o.is_ne() {
            return o;
        }
    }
    a.len().cmp(&b.len())
}
/// Compares the characters of texts (`CharSequenceComparator`).
pub fn compare_chars(a: &str, b: &str, case_sensitive: bool) -> Ordering {
    if case_sensitive { a.cmp(b) } else { a.to_lowercase().cmp(&b.to_lowercase()) }
}

/// Which differences between texts are important (`java.text.Collator`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Strength {
    /// Different letters.
    Primary,
    /// Also accents.
    Secondary,
    /// Also upper and lower case.
    Tertiary,
}

/// The letters without accent and a number for the accent.
fn base_letters(c: char) -> (&'static str, u8) {
    const ACCENTS: [(&str, &str); 30] = [
        ("àáâãäåāăą", "a"), ("ç", "c"), ("ćĉċč", "c"), ("ďđ", "d"), ("ð", "d"), ("èéêëēĕėęě", "e"), ("ĝğġģ", "g"), ("ĥħ", "h"), ("ìíîïĩīĭįı", "i"), ("ĵ", "j"),
        ("ķ", "k"), ("ĺļľŀł", "l"), ("ñńņňŉŋ", "n"), ("òóôõöøōŏő", "o"), ("ŕŗř", "r"), ("śŝşšș", "s"), ("ţťŧț", "t"), ("ùúûüũūŭůűų", "u"), ("ŵ", "w"), ("ýÿŷ", "y"),
        ("źżž", "z"), ("ß", "ss"), ("æ", "ae"), ("œ", "oe"), ("þ", "th"), ("ª", "a"), ("º", "o"), ("²", "2"), ("³", "3"), ("¹", "1"),
    ];
    ACCENTS.iter().find_map(|(list, base)| Some((*base, list.chars().position(|x| x == c)? as u8 + 1))).unwrap_or(("", 0))
}

/// Compares texts like in a dictionary: `a` < `A` < `ä` < `b`.
pub fn collate(a: &str, b: &str, strength: Strength) -> Ordering {
    let keys = |s: &str| {
        let (mut primary, mut secondary) = (String::new(), Vec::new());
        for c in s.chars().flat_map(char::to_lowercase) {
            let (base, accent) = base_letters(c);
            if accent == 0 { primary.push(c) } else { primary.push_str(base) }
            secondary.push(accent);
        }
        (primary, secondary)
    };
    let ((p, s), (q, t)) = (keys(a), keys(b));
    let mut o = p.cmp(&q);
    if strength >= Strength::Secondary {
        o = o.then(s.cmp(&t));
    }
    if strength >= Strength::Tertiary {
        // lower case letters are first
        o = o.then_with(|| a.chars().map(char::is_uppercase).cmp(b.chars().map(char::is_uppercase)));
    }
    o
}

/// Creates a comparator for values of one kind; others are less than all of this kind.
fn by<T>(get: impl Fn(&Value) -> Option<T> + 'static, cmp: impl Fn(&T, &T) -> Ordering + 'static) -> Comparator {
    Rc::new(move |a, b| match (get(a), get(b)) {
        (Some(a), Some(b)) => cmp(&a, &b),
        (a, b) => a.is_some().cmp(&b.is_some()),
    })
}
fn text_of(v: &Value) -> Option<String> {
    (!v.is_null()).then(|| value_text(v))
}
/// Compares the texts of values with a function like [`str::cmp`].
pub fn text_comparator(cmp: impl Fn(&str, &str) -> Ordering + 'static) -> Comparator {
    by(text_of, move |a, b| cmp(a, b))
}
pub fn number_comparator(absolute: bool) -> Comparator {
    by(move |v| value_to_f64(v).map(|v| if absolute { v.abs() } else { v }), |a, b| a.total_cmp(b))
}
/// `false` is less than `true`.
pub fn boolean_comparator() -> Comparator {
    by(Value::as_bool, bool::cmp)
}
pub fn date_comparator() -> Comparator {
    by(value_to_date, Ord::cmp)
}
/// Compares files by path, with numbers in names in their natural order (`AlphanumFileComparator`).
pub fn compare_files(a: &std::path::Path, b: &std::path::Path, case_sensitive: bool) -> Ordering {
    let name = |p: &std::path::Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    compare_alphanum(&name(a), &name(b), case_sensitive)
}
/// Compares objects of one type in values.
pub fn object_comparator<T: Ord + 'static>() -> Comparator {
    Rc::new(|a, b| a.as_object::<T>().cmp(&b.as_object::<T>()))
}
/// An object with a priority. Objects without a priority are treated as if they had priority 0.
pub trait Prioritized {
    fn priority(&self) -> i32;
}
/// Compares objects of one type by priority, low values first (`PrioritizedObjectComparator`).
/// Other values have priority 0.
pub fn prioritized_comparator<T: Prioritized + 'static>() -> Comparator {
    let priority = |v: &Value| v.as_object::<T>().map_or(0, |o| o.priority());
    Rc::new(move |a, b| priority(a).cmp(&priority(b)))
}
/// Compares numbers, dates and booleans by value and everything else by text (`DefaultComparator`).
pub fn compare_default(a: &Value, b: &Value) -> Ordering {
    if let (Some(a), Some(b)) = (value_to_f64(a), value_to_f64(b)) {
        return a.total_cmp(&b);
    }
    match (a, b) {
        (Value::Null, b) => false.cmp(&!b.is_null()),
        (_, Value::Null) => Ordering::Greater,
        (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
        _ => match (value_to_date(a), value_to_date(b)) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => value_text(a).cmp(&value_text(b)),
        },
    }
}

thread_local! {
    static REGISTRY: Rc<Registry<Comparator>> = Rc::default();
}

/// The registered comparators (`ObjectComparatorManager`). The default ones are registered at the first use.
pub fn registry() -> Rc<Registry<Comparator>> {
    let r = REGISTRY.with(Rc::clone);
    if r.begin_init() {
        register_defaults(&r);
    }
    r
}

/// Registers the default comparators.
pub fn register_defaults(r: &Registry<Comparator>) {
    r.register(TypeKey::of::<AnyValue>(), Rc::new(compare_default), "");
    r.register(TypeKey::of::<bool>(), boolean_comparator(), "");
    r.register(TypeKey::of::<AnyNumber>(), number_comparator(false), "");
    r.register(TypeKey::of::<AnyNumber>(), number_comparator(true), ABSOLUTE_VALUE);
    r.register(TypeKey::of::<BigDecimal>(), object_comparator::<BigDecimal>(), "");
    r.register(TypeKey::of::<BigDecimal>(), Rc::new(|a, b| {
        let abs = |v: &Value| v.as_object::<BigDecimal>().map(BigDecimal::abs);
        abs(a).cmp(&abs(b))
    }), ABSOLUTE_VALUE);
    for k in [TypeKey::of::<chrono::NaiveDateTime>(), TypeKey::of::<chrono::NaiveDate>(), TypeKey::of::<flatlaf::swing::spinner::DateTime>()] {
        r.register(k, date_comparator(), "");
    }
    let text = |context: &str, f: fn(&str, &str) -> Ordering| r.register(TypeKey::of::<String>(), text_comparator(f), context);
    text("", |a, b| collate(a, b, Strength::Tertiary));
    text(SECONDARY, |a, b| collate(a, b, Strength::Secondary));
    text(IGNORE_CASE, |a, b| collate(a, b, Strength::Primary));
    text(IGNORE_LOCALE, |a, b| compare_chars(a, b, true));
    text(IGNORE_LOCALE_IGNORE_CASE, |a, b| compare_chars(a, b, false));
    text(ALPHANUM, |a, b| compare_alphanum(a, b, true));
    text(ALPHANUM_IGNORE_CASE, |a, b| compare_alphanum(a, b, false));
    let path: Comparator = by(|v| v.as_object::<std::path::PathBuf>().cloned(), |a, b| a.cmp(b));
    r.register(TypeKey::of::<std::path::PathBuf>(), path, "");
}

/// Compares values with the comparator that is registered for their type.
pub fn compare(a: &Value, b: &Value) -> Ordering {
    compare_in(a, b, &Context::default())
}
/// Compares values with the comparator that is registered for their type and the context.
pub fn compare_in(a: &Value, b: &Value, context: &Context) -> Ordering {
    if a.is_null() || b.is_null() {
        return (!a.is_null()).cmp(&!b.is_null());
    }
    let (k, l) = (TypeKey::of_value(a), TypeKey::of_value(b));
    let key = if k == l {
        k
    } else if k.is_number() && l.is_number() {
        TypeKey::of::<AnyNumber>()
    } else {
        TypeKey::of::<AnyValue>()
    };
    registry().get(key, context).map_or(Ordering::Equal, |c| c(a, b))
}
