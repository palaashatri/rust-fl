//! Calculations with date and time (`CalendarUtils`, `DateUtils` and `DateSpan`).

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Offset, TimeZone, Weekday};

use crate::calendar;

fn at_start(d: NaiveDate) -> NaiveDateTime {
    d.and_time(NaiveTime::MIN)
}
/// Last millisecond before a date.
fn before(d: NaiveDateTime) -> NaiveDateTime {
    d - Duration::milliseconds(1)
}
fn first_of_year(year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or_default()
}

pub fn start_of_day(d: NaiveDateTime) -> NaiveDateTime {
    at_start(d.date())
}
/// Last millisecond of the day.
pub fn end_of_day(d: NaiveDateTime) -> NaiveDateTime {
    before(start_of_day(d) + Duration::days(1))
}
pub fn start_of_week(d: NaiveDateTime, first: Weekday) -> NaiveDateTime {
    at_start(calendar::start_of_week(d.date(), first))
}
pub fn end_of_week(d: NaiveDateTime, first: Weekday) -> NaiveDateTime {
    before(start_of_week(d, first) + Duration::days(7))
}
pub fn start_of_month(d: NaiveDateTime) -> NaiveDateTime {
    at_start(calendar::first_of_month(d.date()))
}
pub fn end_of_month(d: NaiveDateTime) -> NaiveDateTime {
    before(add_months(start_of_month(d), 1))
}
pub fn start_of_year(d: NaiveDateTime) -> NaiveDateTime {
    at_start(first_of_year(d.year()))
}
pub fn start_of_decade(d: NaiveDateTime) -> NaiveDateTime {
    at_start(first_of_year(decade(d)))
}
pub fn is_start_of_day(d: NaiveDateTime) -> bool {
    d == start_of_day(d)
}
pub fn is_end_of_day(d: NaiveDateTime) -> bool {
    d == end_of_day(d)
}
pub fn is_start_of_week(d: NaiveDateTime, first: Weekday) -> bool {
    d == start_of_week(d, first)
}
pub fn is_end_of_week(d: NaiveDateTime, first: Weekday) -> bool {
    d == end_of_week(d, first)
}
pub fn is_start_of_month(d: NaiveDateTime) -> bool {
    d == start_of_month(d)
}
pub fn is_end_of_month(d: NaiveDateTime) -> bool {
    d == end_of_month(d)
}
pub fn is_start_of_year(d: NaiveDateTime) -> bool {
    d == start_of_year(d)
}
pub fn is_start_of_decade(d: NaiveDateTime) -> bool {
    d == start_of_decade(d)
}

/// First year of the decade, e.g. 2020.
pub fn decade(d: NaiveDateTime) -> i32 {
    d.year() - year_in_decade(d)
}
pub fn year_in_decade(d: NaiveDateTime) -> i32 {
    d.year().rem_euclid(10)
}
pub fn add_decades(d: NaiveDateTime, n: i32) -> NaiveDateTime {
    add_months(d, 120 * n)
}
/// Moves the date to another decade; `decade` is the first year of the decade.
pub fn set_decade(d: NaiveDateTime, decade: i32) -> NaiveDateTime {
    add_months(d, 12 * (decade - decade.rem_euclid(10) - self::decade(d)))
}
/// The day is reduced if the month is too short.
pub fn add_months(d: NaiveDateTime, n: i32) -> NaiveDateTime {
    calendar::add_months(d.date(), n).and_time(d.time())
}
pub fn add_days(d: NaiveDateTime, n: i64) -> NaiveDateTime {
    d + Duration::days(n)
}
/// Start of the first day before `d`, or of the same week, that has the given day of the week.
pub fn previous_day(d: NaiveDateTime, day: Weekday) -> NaiveDateTime {
    start_of_week(d, day)
}
/// Start of the next day that has the given day of the week.
pub fn next_day(d: NaiveDateTime, day: Weekday) -> NaiveDateTime {
    start_of_week(d, day) + Duration::days(7)
}
/// Number of days between two dates, not counting incomplete days.
pub fn days_diff(a: NaiveDateTime, b: NaiveDateTime) -> i64 {
    (a - b).num_days().abs()
}

/// First instant of a year at which the clock is set forward.
pub fn start_of_dst<T: TimeZone>(tz: &T, year: i32) -> Option<NaiveDateTime> {
    offset_change(tz, year, |before, after| after > before)
}
/// First instant of a year at which the clock is set back.
pub fn end_of_dst<T: TimeZone>(tz: &T, year: i32) -> Option<NaiveDateTime> {
    offset_change(tz, year, |before, after| after < before)
}
/// Returns the time in UTC.
fn offset_change<T: TimeZone>(tz: &T, year: i32, f: impl Fn(i32, i32) -> bool) -> Option<NaiveDateTime> {
    let offset = |d: NaiveDateTime| tz.offset_from_utc_datetime(&d).fix().local_minus_utc();
    let first = at_start(first_of_year(year));
    let day = (0..366).map(|i| first + Duration::days(i)).find(|d| d.year() == year && f(offset(*d), offset(*d + Duration::days(1))))?;
    (1..=24 * 60).map(|i| day + Duration::minutes(i)).find(|d| offset(*d) != offset(day))
}

/// An interval of dates; start and end are included (`DateSpan`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DateSpan {
    start: NaiveDateTime,
    end: NaiveDateTime,
}

impl DateSpan {
    /// Returns `None` if the end is before the start.
    pub fn new(start: NaiveDateTime, end: NaiveDateTime) -> Option<DateSpan> {
        (start <= end).then_some(DateSpan { start, end })
    }
    pub fn start(&self) -> NaiveDateTime {
        self.start
    }
    pub fn end(&self) -> NaiveDateTime {
        self.end
    }
    pub fn contains(&self, d: NaiveDateTime) -> bool {
        self.start <= d && d <= self.end
    }
    pub fn contains_span(&self, s: DateSpan) -> bool {
        self.contains(s.start) && self.contains(s.end)
    }
    pub fn intersects(&self, s: DateSpan) -> bool {
        self.start <= s.end && s.start <= self.end
    }
    /// The smallest span that contains both spans.
    pub fn union(&self, s: DateSpan) -> DateSpan {
        DateSpan { start: self.start.min(s.start), end: self.end.max(s.end) }
    }
}
