//! Date calculations, and formats like in `java.text.SimpleDateFormat` (US English).

use chrono::{Datelike, Duration, Months, NaiveDate, Weekday};

pub(crate) const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub(crate) const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

pub(crate) fn short_weekday(d: Weekday) -> &'static str {
    &WEEKDAYS[d.num_days_from_monday() as usize][..3]
}
pub(crate) fn first_of_month(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}
pub(crate) fn add_months(d: NaiveDate, n: i32) -> NaiveDate {
    let m = Months::new(n.unsigned_abs());
    if n >= 0 { d.checked_add_months(m) } else { d.checked_sub_months(m) }.unwrap_or(d)
}
/// First day of the week that contains the given day.
pub(crate) fn start_of_week(d: NaiveDate, first: Weekday) -> NaiveDate {
    let n = (d.weekday().num_days_from_monday() + 7 - first.num_days_from_monday()) % 7;
    d - Duration::days(n as i64)
}
/// Number of the week in the year (`Calendar.WEEK_OF_YEAR`).
pub(crate) fn week_of_year(d: NaiveDate, first: Weekday, minimal_days: u32) -> u32 {
    let start = start_of_week(d, first);
    // the week belongs to the year in which it has at least `minimal_days` days
    let year = (start + Duration::days(7 - minimal_days.clamp(1, 7) as i64)).year();
    let first_week = |y: i32| NaiveDate::from_ymd_opt(y, 1, minimal_days.clamp(1, 7)).map(|x| start_of_week(x, first));
    first_week(year).map_or(0, |s| (start - s).num_days().div_euclid(7) as u32 + 1)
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
    let mut s = String::new();
    for (c, n, text) in tokens(pattern) {
        match c {
            '\0' => s.push_str(&text),
            'y' if n == 2 => s.push_str(&format!("{:02}", d.year().rem_euclid(100))),
            'y' => s.push_str(&format!("{:0n$}", d.year())),
            'M' | 'L' => match n {
                1 | 2 => s.push_str(&format!("{:0n$}", d.month())),
                3 => s.push_str(&MONTHS[d.month0() as usize][..3]),
                _ => s.push_str(MONTHS[d.month0() as usize]),
            },
            'd' => s.push_str(&format!("{:0n$}", d.day())),
            'D' => s.push_str(&format!("{:0n$}", d.ordinal())),
            'E' if n < 4 => s.push_str(short_weekday(d.weekday())),
            'E' => s.push_str(WEEKDAYS[d.weekday().num_days_from_monday() as usize]),
            'w' => s.push_str(&format!("{:0n$}", week_of_year(d, Weekday::Sun, 1))),
            _ => {}
        }
    }
    s
}

/// Parses a date. The year defaults to 1970, month and day default to 1.
pub fn parse_date(pattern: &str, s: &str) -> Option<NaiveDate> {
    let mut rest = s.trim();
    let (mut year, mut month, mut day) = (1970, 1, 1);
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
            let i = names.iter().position(|n| n.to_lowercase() == word || n[..3].to_lowercase() == word)?;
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
            _ => return None,
        }
    }
    // lenient like SimpleDateFormat: e.g. day 32 is in the next month
    let first = NaiveDate::from_ymd_opt(year, 1, 1)?;
    add_months(first, month - 1).checked_add_signed(Duration::days(day as i64 - 1))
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
    fn weeks() {
        assert_eq!(week_of_year(d(2024, 2, 29), Weekday::Sun, 1), 9);
        assert_eq!(week_of_year(d(2024, 12, 31), Weekday::Sun, 1), 1);
        assert_eq!(week_of_year(d(2023, 1, 1), Weekday::Mon, 4), 52);
        assert_eq!(week_of_year(d(2020, 12, 31), Weekday::Mon, 4), 53);
        assert_eq!(add_months(d(2024, 1, 31), 1), d(2024, 2, 29));
    }
}
