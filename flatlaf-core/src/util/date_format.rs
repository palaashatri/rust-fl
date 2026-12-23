//! Date calculations, and formats for dates and times like in `java.text.SimpleDateFormat` (US English).

use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};

/// Names of the months.
pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/// Names of the days of a week, starting with Monday.
pub const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

pub fn short_weekday(d: Weekday) -> &'static str {
    &WEEKDAYS[d.num_days_from_monday() as usize][..3]
}
pub fn first_of_month(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}
pub fn add_months(d: NaiveDate, n: i32) -> NaiveDate {
    let m = Months::new(n.unsigned_abs());
    if n >= 0 { d.checked_add_months(m) } else { d.checked_sub_months(m) }.unwrap_or(d)
}
/// First day of the week that contains the given day.
pub fn start_of_week(d: NaiveDate, first: Weekday) -> NaiveDate {
    let n = (d.weekday().num_days_from_monday() + 7 - first.num_days_from_monday()) % 7;
    d - Duration::days(n as i64)
}
/// Number of the week in the year (`Calendar.WEEK_OF_YEAR`).
pub fn week_of_year(d: NaiveDate, first: Weekday, minimal_days: u32) -> u32 {
    let start = start_of_week(d, first);
    // the week belongs to the year in which it has at least `minimal_days` days
    let year = (start + Duration::days(7 - minimal_days.clamp(1, 7) as i64)).year();
    let first_week = |y: i32| NaiveDate::from_ymd_opt(y, 1, minimal_days.clamp(1, 7)).map(|x| start_of_week(x, first));
    first_week(year).map_or(0, |s| (start - s).num_days().div_euclid(7) as u32 + 1)
}

/// Number of the week in the month (`Calendar.WEEK_OF_MONTH`); the first week starts at the first day.
pub fn week_of_month(d: NaiveDate, first: Weekday) -> u32 {
    (start_of_week(d, first) - start_of_week(first_of_month(d), first)).num_days() as u32 / 7 + 1
}

/// Splits a pattern into letters with count, and literal text.
fn tokens(pattern: &str) -> Vec<(char, usize, String)> {
    let mut v: Vec<(char, usize, String)> = Vec::new();
    let mut it = pattern.chars().peekable();
    let literal = |v: &mut Vec<(char, usize, String)>, c: char| match v.last_mut() {
        Some(('\0', _, s)) => s.push(c),
        _ => v.push(('\0', 0, c.to_string())),
    };
    while let Some(c) = it.next() {
        if c == '\'' {
            if it.peek() == Some(&'\'') {
                it.next();
                literal(&mut v, '\'');
                continue;
            }
            while let Some(c) = it.next() {
                if c == '\'' {
                    if it.peek() != Some(&'\'') {
                        break;
                    }
                    it.next();
                }
                literal(&mut v, c);
            }
        } else if c.is_ascii_alphabetic() {
            let mut n = 1;
            while it.peek() == Some(&c) {
                it.next();
                n += 1;
            }
            v.push((c, n, String::new()));
        } else {
            literal(&mut v, c);
        }
    }
    v
}

/// Formats a date with a pattern that may contain `y`, `M`, `d`, `E`, `D` and `w`.
pub fn format_date(pattern: &str, d: NaiveDate) -> String {
    format_date_time(pattern, d.and_time(NaiveTime::MIN))
}

/// Formats a date and time with a pattern. In addition to the letters of [`format_date`], it may
/// contain `H`, `k`, `h`, `K`, `m`, `s`, `S`, `a` and `F` (day of week in month) and `W` (week of month).
pub fn format_date_time(pattern: &str, d: NaiveDateTime) -> String {
    tokens(pattern).into_iter().map(|(c, n, text)| format_token(c, n, &text, d)).collect()
}

/// Pattern letters and ranges (in characters) of the fields in a formatted date.
pub fn date_fields(pattern: &str, d: NaiveDateTime) -> Vec<(char, std::ops::Range<usize>)> {
    let mut pos = 0;
    let fields = tokens(pattern).into_iter().map(|(c, n, text)| {
        let start = pos;
        pos += format_token(c, n, &text, d).chars().count();
        (c, start..pos)
    });
    fields.filter(|f| f.0 != '\0').collect()
}

fn format_token(c: char, n: usize, text: &str, d: NaiveDateTime) -> String {
    let h12 = d.hour12().1;
    let number = match c {
        '\0' => return text.to_string(),
        'y' if n == 2 => d.year().rem_euclid(100),
        'y' => d.year(),
        'M' | 'L' if n == 3 => return MONTHS[d.month0() as usize][..3].to_string(),
        'M' | 'L' if n > 3 => return MONTHS[d.month0() as usize].to_string(),
        'E' if n < 4 => return short_weekday(d.weekday()).to_string(),
        'E' => return WEEKDAYS[d.weekday().num_days_from_monday() as usize].to_string(),
        'a' => return if d.hour() < 12 { "AM" } else { "PM" }.to_string(),
        'M' | 'L' => d.month() as i32,
        'd' => d.day() as i32,
        'D' => d.ordinal() as i32,
        'F' => d.day0() as i32 / 7 + 1,
        'w' => week_of_year(d.date(), Weekday::Sun, 1) as i32,
        'W' => week_of_month(d.date(), Weekday::Sun) as i32,
        'H' => d.hour() as i32,
        'k' => (d.hour() as i32 + 23) % 24 + 1,
        'h' => h12 as i32,
        'K' => (h12 % 12) as i32,
        'm' => d.minute() as i32,
        's' => d.second() as i32,
        'S' => (d.nanosecond() / 1_000_000 % 1000) as i32,
        _ => return String::new(),
    };
    format!("{number:0n$}")
}

/// Parses a date. The year defaults to 1970, month and day default to 1.
pub fn parse_date(pattern: &str, s: &str) -> Option<NaiveDate> {
    Some(parse_date_time(pattern, s)?.date())
}

/// Parses a date and time. Text after it is ignored.
pub fn parse_date_time(pattern: &str, s: &str) -> Option<NaiveDateTime> {
    parse(pattern, s, true)
}
/// Parses a date and time; returns `None` if a field is too large, e.g. for February 30.
pub fn parse_date_time_strict(pattern: &str, s: &str) -> Option<NaiveDateTime> {
    parse(pattern, s, false)
}
fn parse(pattern: &str, s: &str, lenient: bool) -> Option<NaiveDateTime> {
    let mut rest = s.trim();
    let (mut year, mut month, mut day) = (1970, 1, 1);
    let (mut hour, mut minute, mut second, mut millis, mut pm) = (0, 0, 0, 0, None);
    let tokens = tokens(pattern);
    for (i, (c, n, text)) in tokens.iter().enumerate() {
        let number = |rest: &mut &str| -> Option<(i32, usize)> {
            let mut len = rest.chars().take_while(|c| c.is_ascii_digit()).count();
            // fields without separator have a fixed length
            if tokens.get(i + 1).is_some_and(|t| t.0 != '\0') {
                len = len.min(*n);
            }
            let v = rest.get(..len)?.parse().ok()?;
            *rest = &rest[len..];
            Some((v, len))
        };
        let name = |rest: &mut &str, names: &[&str]| -> Option<usize> {
            let len = rest.chars().take_while(|c| c.is_alphabetic()).map(char::len_utf8).sum::<usize>();
            let word = rest[..len].to_lowercase();
            let i = names.iter().position(|n| n.to_lowercase() == word || n.get(..3).is_some_and(|n| n.to_lowercase() == word))?;
            *rest = &rest[len..];
            Some(i)
        };
        match c {
            '\0' => {
                for t in text.chars() {
                    if t.is_whitespace() {
                        rest = rest.trim_start();
                    } else {
                        rest = rest.strip_prefix(t)?;
                    }
                }
            }
            'y' => {
                let (v, len) = number(&mut rest)?;
                year = if *n <= 2 && len == 2 {
                    // two digit years are within 80 years before and 20 years after today
                    let now = today().year();
                    let y = now - now.rem_euclid(100) + v;
                    if y > now + 20 { y - 100 } else if y <= now - 80 { y + 100 } else { y }
                } else {
                    v
                };
            }
            'M' | 'L' if *n > 2 => month = name(&mut rest, &MONTHS)? as i32 + 1,
            'M' | 'L' => month = number(&mut rest)?.0,
            'd' => day = number(&mut rest)?.0,
            'E' => {
                name(&mut rest, &WEEKDAYS)?;
            }
            'H' => hour = number(&mut rest)?.0,
            'k' | 'h' | 'K' => {
                hour = number(&mut rest)?.0;
                if !lenient && !match c {
                    'k' => 1..=24,
                    'h' => 1..=12,
                    _ => 0..=11,
                }
                .contains(&hour)
                {
                    return None;
                }
                if hour == if *c == 'k' { 24 } else { 12 } {
                    hour = 0;
                }
            }
            'm' => minute = number(&mut rest)?.0,
            's' => second = number(&mut rest)?.0,
            'S' => millis = number(&mut rest)?.0,
            'a' => pm = Some(name(&mut rest, &["AM", "PM"])? == 1),
            _ => return None,
        }
    }
    if pm == Some(true) {
        hour += 12;
    }
    if !lenient {
        let time = NaiveTime::from_hms_opt(hour as u32, minute as u32, second as u32)?;
        return Some(NaiveDate::from_ymd_opt(year, u32::try_from(month).ok()?, u32::try_from(day).ok()?)?.and_time(time) + Duration::milliseconds(millis as i64));
    }
    // lenient like SimpleDateFormat: e.g. day 32 is in the next month
    let first = NaiveDate::from_ymd_opt(year, 1, 1)?;
    let time = Duration::hours(hour as i64) + Duration::minutes(minute as i64) + Duration::seconds(second as i64) + Duration::milliseconds(millis as i64);
    add_months(first, month - 1).and_time(NaiveTime::MIN).checked_add_signed(Duration::days(day as i64 - 1) + time)
}

/// The current date in the local time zone.
pub fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn format_and_parse() {
        let x = d(2024, 3, 5);
        for (p, s) in [("EEE MM/dd/yyyy", "Tue 03/05/2024"), ("yyyy-MM-dd", "2024-03-05"), ("d. MMMM yyyy", "5. March 2024"), ("yyyyMMdd", "20240305"), ("'It''s' EEEE, MMM d y", "It's Tuesday, Mar 5 2024"), ("MM/dd/yy", "03/05/24")] {
            assert_eq!(format_date(p, x), s);
            assert_eq!(parse_date(p, s), Some(x), "{p}");
        }
        assert_eq!(parse_date("MM/dd/yyyy", "2/31/2024"), Some(d(2024, 3, 2)));
        assert_eq!(parse_date("MM/dd/yyyy", "abc"), None);
        assert_eq!(parse_date("MM/dd", "3/5"), Some(d(1970, 3, 5)));
    }

    #[test]
    fn times() {
        let x = d(2023, 11, 14).and_hms_milli_opt(22, 13, 20, 123).unwrap();
        for (p, s) in [("yyyy-MM-dd HH:mm:ss.SSS", "2023-11-14 22:13:20.123"), ("h:mm:ss a, S", "10:13:20 PM, 123"), ("K k F W", "10 22 2 3")] {
            assert_eq!(format_date_time(p, x), s);
        }
        assert_eq!(parse_date_time("yyyy-MM-dd HH:mm:ss.SSS", "2023-11-14 22:13:20.123"), Some(x));
        assert_eq!(parse_date_time("MMM d, yyyy, h:mm a", "Nov 14, 2023, 12:05 am"), d(2023, 11, 14).and_hms_opt(0, 5, 0));
        assert_eq!(parse_date_time("H:mm", "abc"), None);
        assert_eq!(format_date_time("h a k", d(2023, 1, 1).and_hms_opt(0, 0, 0).unwrap()), "12 AM 24");
    }

    #[test]
    fn weeks() {
        assert_eq!(week_of_year(d(2024, 2, 29), Weekday::Sun, 1), 9);
        assert_eq!(week_of_year(d(2024, 12, 31), Weekday::Sun, 1), 1);
        assert_eq!(week_of_year(d(2023, 1, 1), Weekday::Mon, 4), 52);
        assert_eq!(week_of_year(d(2020, 12, 31), Weekday::Mon, 4), 53);
        assert_eq!(add_months(d(2024, 1, 31), 1), d(2024, 2, 29));
    }
}
