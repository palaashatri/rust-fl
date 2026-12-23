//! Ranges of numbers, times, texts and categories (`com.jidesoft.range`).

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::fmt;
use std::rc::Rc;

use chrono::{Duration, NaiveDateTime};
use flatlaf::ui::timer::Timer;
use flatlaf::util::date_format::format_date_time;

/// The range between two values; both are part of the range.
pub trait Range {
    type Item;
    fn lower(&self) -> Self::Item;
    fn upper(&self) -> Self::Item;
    /// Changes the bounds. If only one is given, then the range is moved so that its size does not change.
    fn adjust(&mut self, lower: Option<Self::Item>, upper: Option<Self::Item>);
    /// Lower bound as number, e.g. for the axis of a chart.
    fn minimum(&self) -> f64;
    fn maximum(&self) -> f64;
    fn size(&self) -> f64 {
        self.maximum() - self.minimum()
    }
    fn contains(&self, v: &Self::Item) -> bool;
}

fn between(a: f64, b: f64, position: f64) -> f64 {
    a + (b - a) * position
}

macro_rules! numeric_range {
    ($(#[$doc:meta])* $name:ident, $t:ty, $zero:expr, $one:expr, $round:expr) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
        pub struct $name {
            pub min: $t,
            pub max: $t,
        }
        impl $name {
            /// The bounds may be in any order.
            pub fn new(a: $t, b: $t) -> $name {
                if b < a { $name { min: b, max: a } } else { $name { min: a, max: b } }
            }
            /// The range at a position (0 - 1) between this range and another one.
            pub fn intermediate(&self, target: &$name, position: f64) -> $name {
                let at = |a: $t, b: $t| $round(between(a as f64, b as f64, position)) as $t;
                $name { min: at(self.min, target.min), max: at(self.max, target.max) }
            }
            /// The smallest range that contains both ranges.
            pub fn union(&self, other: &$name) -> $name {
                $name { min: self.min.min(other.min), max: self.max.max(other.max) }
            }
        }
        impl Default for $name {
            /// From 0 to 1.
            fn default() -> $name {
                $name { min: $zero, max: $one }
            }
        }
        impl Range for $name {
            type Item = $t;
            fn lower(&self) -> $t {
                self.min
            }
            fn upper(&self) -> $t {
                self.max
            }
            fn adjust(&mut self, lower: Option<$t>, upper: Option<$t>) {
                let size = self.max - self.min;
                match (lower, upper) {
                    (Some(a), Some(b)) => (self.min, self.max) = (a, b),
                    (Some(a), None) => (self.min, self.max) = (a, a + size),
                    (None, Some(b)) => (self.min, self.max) = (b - size, b),
                    (None, None) => {}
                }
            }
            fn minimum(&self) -> f64 {
                self.min as f64
            }
            fn maximum(&self) -> f64 {
                self.max as f64
            }
            fn contains(&self, v: &$t) -> bool {
                *v >= self.min && *v <= self.max
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "{} - {}", self.min, self.max)
            }
        }
    };
}
numeric_range!(
    /// Range of numbers with double precision.
    NumericRange, f64, 0.0, 1.0, |v: f64| v
);
numeric_range!(
    /// Range of 32 bit integers.
    IntegerRange, i32, 0, 1, f64::round
);
numeric_range!(
    /// Range of 64 bit integers.
    LongRange, i64, 0, 1, f64::round
);

impl NumericRange {
    /// Changes the size by a factor and keeps the center.
    pub fn stretch(&self, factor: f64) -> NumericRange {
        self.stretch_both(factor, factor)
    }
    /// Changes the distances of both bounds to the center.
    pub fn stretch_both(&self, lower: f64, upper: f64) -> NumericRange {
        let (center, half) = ((self.min + self.max) / 2.0, self.size() / 2.0);
        NumericRange { min: center - half * lower, max: center + half * upper }
    }
}

/// Range of `false` and `true`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BooleanRange {
    pub lower: bool,
    pub upper: bool,
}
impl Range for BooleanRange {
    type Item = bool;
    fn lower(&self) -> bool {
        self.lower
    }
    fn upper(&self) -> bool {
        self.upper
    }
    fn adjust(&mut self, lower: Option<bool>, upper: Option<bool>) {
        self.lower = lower.unwrap_or(self.lower);
        self.upper = upper.unwrap_or(self.upper);
    }
    fn minimum(&self) -> f64 {
        self.lower as i32 as f64
    }
    fn maximum(&self) -> f64 {
        self.upper as i32 as f64
    }
    fn contains(&self, v: &bool) -> bool {
        *v == self.lower || *v == self.upper
    }
}

/// Range of texts in the order of their characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringRange {
    pub lower: String,
    pub upper: String,
}
impl Range for StringRange {
    type Item = String;
    fn lower(&self) -> String {
        self.lower.clone()
    }
    fn upper(&self) -> String {
        self.upper.clone()
    }
    fn adjust(&mut self, lower: Option<String>, upper: Option<String>) {
        lower.into_iter().for_each(|v| self.lower = v);
        upper.into_iter().for_each(|v| self.upper = v);
    }
    /// Texts have no numbers; this is always 0.
    fn minimum(&self) -> f64 {
        0.0
    }
    /// The difference of the first characters that are different.
    fn maximum(&self) -> f64 {
        let first = self.lower.chars().zip(self.upper.chars()).find(|(a, b)| a != b);
        first.map_or(self.upper.chars().count() as f64 - self.lower.chars().count() as f64, |(a, b)| b as u32 as f64 - a as u32 as f64)
    }
    fn contains(&self, v: &String) -> bool {
        *v >= self.lower && *v <= self.upper
    }
}

/// Range of dates and times; its numbers are milliseconds since 1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeRange {
    pub min: NaiveDateTime,
    pub max: NaiveDateTime,
}
impl TimeRange {
    /// The bounds may be in any order.
    pub fn new(a: NaiveDateTime, b: NaiveDateTime) -> TimeRange {
        TimeRange { min: a.min(b), max: a.max(b) }
    }
    /// The current day.
    pub fn today() -> TimeRange {
        let start = flatlaf::util::date_format::today().and_time(chrono::NaiveTime::MIN);
        TimeRange { min: start, max: start + Duration::days(1) }
    }
    pub fn union(&self, other: &TimeRange) -> TimeRange {
        TimeRange { min: self.min.min(other.min), max: self.max.max(other.max) }
    }
    /// The range at a position (0 - 1) between this range and another one.
    pub fn intermediate(&self, target: &TimeRange, position: f64) -> TimeRange {
        let at = |a: NaiveDateTime, b: NaiveDateTime| a + Duration::milliseconds(((b - a).num_milliseconds() as f64 * position).round() as i64);
        TimeRange { min: at(self.min, target.min), max: at(self.max, target.max) }
    }
}
impl Range for TimeRange {
    type Item = NaiveDateTime;
    fn lower(&self) -> NaiveDateTime {
        self.min
    }
    fn upper(&self) -> NaiveDateTime {
        self.max
    }
    fn adjust(&mut self, lower: Option<NaiveDateTime>, upper: Option<NaiveDateTime>) {
        let size = self.max - self.min;
        match (lower, upper) {
            (Some(a), Some(b)) => (self.min, self.max) = (a, b),
            (Some(a), None) => (self.min, self.max) = (a, a + size),
            (None, Some(b)) => (self.min, self.max) = (b - size, b),
            (None, None) => {}
        }
    }
    fn minimum(&self) -> f64 {
        self.min.and_utc().timestamp_millis() as f64
    }
    fn maximum(&self) -> f64 {
        self.max.and_utc().timestamp_millis() as f64
    }
    fn contains(&self, v: &NaiveDateTime) -> bool {
        (self.min..=self.max).contains(v)
    }
}
impl fmt::Display for TimeRange {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = |d| format_date_time("MMM d, yyyy, h:mm:ss a", d);
        write!(f, "{} - {}", text(self.min), text(self.max))
    }
}

/// Range from the smallest to the largest of some values, with the sums and numbers of positive
/// and negative values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AggregatedRange {
    pub count: usize,
    pub positive_sum: f64,
    pub positive_count: usize,
    pub negative_sum: f64,
    pub negative_count: usize,
    bounds: Option<NumericRange>,
}
impl AggregatedRange {
    pub fn new(values: impl IntoIterator<Item = f64>) -> AggregatedRange {
        let mut r = AggregatedRange::default();
        for v in values {
            r.count += 1;
            // like in JIDE, 0 counts as positive
            if v >= 0.0 {
                r.positive_sum += v;
                r.positive_count += 1;
            } else {
                r.negative_sum += v;
                r.negative_count += 1;
            }
            let v = NumericRange { min: v, max: v };
            r.bounds = Some(r.bounds.map_or(v, |b| b.union(&v)));
        }
        r
    }
}
impl Range for AggregatedRange {
    type Item = f64;
    fn lower(&self) -> f64 {
        self.bounds.map_or(0.0, |b| b.min)
    }
    fn upper(&self) -> f64 {
        self.bounds.map_or(0.0, |b| b.max)
    }
    /// Does nothing, because the range depends on the values.
    fn adjust(&mut self, _: Option<f64>, _: Option<f64>) {}
    fn minimum(&self) -> f64 {
        self.lower()
    }
    fn maximum(&self) -> f64 {
        self.upper()
    }
    fn contains(&self, v: &f64) -> bool {
        self.bounds.is_some_and(|b| b.contains(v))
    }
}

/// Several ranges of numbers. Values between the ranges are not part of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CombinedNumericRange {
    pub ranges: Vec<NumericRange>,
}
impl CombinedNumericRange {
    pub fn new(ranges: impl IntoIterator<Item = NumericRange>) -> CombinedNumericRange {
        CombinedNumericRange { ranges: ranges.into_iter().collect() }
    }
    /// The range that contains all ranges.
    pub fn bounds(&self) -> Option<NumericRange> {
        self.ranges.iter().copied().reduce(|a, b| a.union(&b))
    }
    /// The range that contains all ranges with additional margins at both sides, relative to its size.
    pub fn range(&self, lower_margin: f64, upper_margin: f64) -> Option<NumericRange> {
        self.bounds().map(|b| NumericRange { min: b.min - b.size() * lower_margin, max: b.max + b.size() * upper_margin })
    }
}
impl Range for CombinedNumericRange {
    type Item = f64;
    fn lower(&self) -> f64 {
        self.bounds().map_or(0.0, |b| b.min)
    }
    fn upper(&self) -> f64 {
        self.bounds().map_or(0.0, |b| b.max)
    }
    /// Replaces the ranges by a single one.
    fn adjust(&mut self, lower: Option<f64>, upper: Option<f64>) {
        let mut b = self.bounds().unwrap_or_default();
        b.adjust(lower, upper);
        self.ranges = vec![b];
    }
    fn minimum(&self) -> f64 {
        self.lower()
    }
    fn maximum(&self) -> f64 {
        self.upper()
    }
    fn contains(&self, v: &f64) -> bool {
        self.ranges.iter().any(|r| r.contains(v))
    }
}

/// A value of a [`CategoryRange`] with an optional name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Category<T> {
    pub name: Option<String>,
    pub value: T,
}
impl<T> Category<T> {
    pub fn new(value: T) -> Category<T> {
        Category { name: None, value }
    }
    pub fn with_name(name: &str, value: T) -> Category<T> {
        Category { name: Some(name.into()), value }
    }
}

type CategoryComparator<T> = Rc<dyn Fn(&T, &T) -> Ordering>;

/// Range of values without natural numbers, e.g. for the axis of a bar chart. The values have the
/// positions 1, 2 etc., with a margin of 1 at both sides.
pub struct CategoryRange<T> {
    categories: Vec<Category<T>>,
    comparator: Option<CategoryComparator<T>>,
    minimum: Option<f64>,
    maximum: Option<f64>,
}
impl<T: Clone + PartialEq> CategoryRange<T> {
    pub fn new(values: impl IntoIterator<Item = T>) -> CategoryRange<T> {
        CategoryRange { categories: values.into_iter().map(Category::new).collect(), comparator: None, minimum: None, maximum: None }
    }
    pub fn add(&mut self, c: Category<T>) {
        self.categories.push(c);
        self.sort();
    }
    fn sort(&mut self) {
        if let Some(f) = &self.comparator {
            self.categories.sort_by(|a, b| f(&a.value, &b.value));
        }
    }
    /// Sorts the values now and when others are added; `None` stops sorting.
    pub fn set_comparator(&mut self, f: Option<CategoryComparator<T>>) {
        self.comparator = f;
        self.sort();
    }
    pub fn is_sorted(&self) -> bool {
        self.comparator.is_some()
    }
    pub fn categories(&self) -> &[Category<T>] {
        &self.categories
    }
    pub fn values(&self) -> Vec<T> {
        self.categories.iter().map(|c| c.value.clone()).collect()
    }
    /// Category at a position, which starts at 1.
    pub fn category(&self, position: usize) -> Option<&Category<T>> {
        self.categories.get(position.checked_sub(1)?)
    }
    /// Position of a value, which starts at 1.
    pub fn position(&self, v: &T) -> Option<usize> {
        self.categories.iter().position(|c| c.value == *v).map(|i| i + 1)
    }
    pub fn set_minimum(&mut self, v: f64) {
        self.minimum = Some(v);
    }
    pub fn set_maximum(&mut self, v: f64) {
        self.maximum = Some(v);
    }
    /// Uses the default minimum and maximum again.
    pub fn reset(&mut self) {
        (self.minimum, self.maximum) = (None, None);
    }
}
impl<T: Clone + PartialEq> Range for CategoryRange<T> {
    type Item = Option<T>;
    fn lower(&self) -> Option<T> {
        self.categories.first().map(|c| c.value.clone())
    }
    fn upper(&self) -> Option<T> {
        self.categories.last().map(|c| c.value.clone())
    }
    /// Shows only the values between two values.
    fn adjust(&mut self, lower: Option<Option<T>>, upper: Option<Option<T>>) {
        if let Some(p) = lower.flatten().and_then(|v| self.position(&v)) {
            self.minimum = Some(p as f64 - 1.0);
        }
        if let Some(p) = upper.flatten().and_then(|v| self.position(&v)) {
            self.maximum = Some(p as f64 + 1.0);
        }
    }
    fn minimum(&self) -> f64 {
        self.minimum.unwrap_or(0.0)
    }
    fn maximum(&self) -> f64 {
        self.maximum.unwrap_or(self.categories.len() as f64 + 1.0)
    }
    fn contains(&self, v: &Option<T>) -> bool {
        v.as_ref().is_some_and(|v| self.position(v).is_some())
    }
}

/// Changes ranges in small steps to other ranges, for animations (`RangeMorpher`).
pub struct RangeMorpher {
    steps: u32,
    delay: u64,
    timer: Rc<Timer>,
    morphing: Rc<Cell<bool>>,
}
impl Default for RangeMorpher {
    /// 10 steps in 400 milliseconds.
    fn default() -> RangeMorpher {
        RangeMorpher::new(10, 40)
    }
}
impl RangeMorpher {
    /// Creates a morpher with the number of steps and the milliseconds between them.
    pub fn new(steps: u32, delay: u64) -> RangeMorpher {
        RangeMorpher { steps: steps.max(1), delay, timer: Rc::new(Timer::new()), morphing: Rc::default() }
    }
    pub fn is_morphing(&self) -> bool {
        self.morphing.get()
    }
    /// Starts to invoke a function with the ranges of each step. The last invocation has the target
    /// ranges and `true`. A previous animation is stopped.
    pub fn morph(&self, from: Vec<NumericRange>, to: Vec<NumericRange>, on_step: impl FnMut(&[NumericRange], bool) + 'static) {
        self.morphing.set(true);
        let (step, steps, timer, morphing) = (Cell::new(0), self.steps, Rc::downgrade(&self.timer), self.morphing.clone());
        let on_step = RefCell::new(on_step);
        self.timer.start(self.delay, Some(self.delay), move || {
            step.set(step.get() + 1);
            let last = step.get() >= steps;
            let ranges: Vec<NumericRange> = from.iter().zip(&to).map(|(a, b)| if last { *b } else { a.intermediate(b, step.get() as f64 / steps as f64) }).collect();
            if last {
                timer.upgrade().into_iter().for_each(|t| t.stop());
                morphing.set(false);
            }
            on_step.borrow_mut()(&ranges, last);
        });
    }
}
impl Drop for RangeMorpher {
    fn drop(&mut self) {
        self.timer.stop();
    }
}
