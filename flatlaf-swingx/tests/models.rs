//! Compares models with those of SwingX for Java (`data/java_models.txt`).

use std::cell::RefCell;
use std::rc::Rc;

use chrono::NaiveDateTime;
use flatlaf_swingx::calendar_utils as cu;
use flatlaf_swingx::{DateSelectionEvent, DateSelectionKind, DateSelectionModel, SelectionMode, Weekday};

fn date(s: &str) -> NaiveDateTime {
    let s = if s.len() < 11 { format!("{s} 00:00") } else { s.to_string() };
    NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M").unwrap()
}

fn java(prefix: &str) -> Vec<&'static str> {
    include_str!("data/java_models.txt").lines().filter(|l| l.starts_with(prefix)).collect()
}

fn event_name(e: DateSelectionEvent) -> &'static str {
    use DateSelectionEvent::*;
    match e {
        DatesAdded => "DATES_ADDED",
        DatesRemoved => "DATES_REMOVED",
        DatesSet => "DATES_SET",
        SelectionCleared => "SELECTION_CLEARED",
        UnselectedDatesChanged => "UNSELECTED_DATES_CHANGED",
        LowerBoundChanged => "LOWER_BOUND_CHANGED",
        UpperBoundChanged => "UPPER_BOUND_CHANGED",
        AdjustingStarted => "ADJUSTING_STARTED",
        AdjustingStopped => "ADJUSTING_STOPPED",
        CalendarChanged => "CALENDAR_CHANGED",
    }
}

#[test]
fn date_selection_models() {
    let mut count = 0;
    for (kind, class) in [(DateSelectionKind::Time, "DefaultDateSelectionModel"), (DateSelectionKind::Day, "DaySelectionModel"), (DateSelectionKind::SingleDay, "SingleDaySelectionModel")] {
        for (mode, name) in [(SelectionMode::Single, "SINGLE_SELECTION"), (SelectionMode::SingleInterval, "SINGLE_INTERVAL_SELECTION"), (SelectionMode::MultipleInterval, "MULTIPLE_INTERVAL_SELECTION")] {
            let m = DateSelectionModel::new(kind);
            m.set_selection_mode(mode);
            let events = Rc::new(RefCell::new(Vec::new()));
            let e2 = events.clone();
            m.add_listener(move |m, e| e2.borrow_mut().push(format!("{}{}", event_name(e), if m.is_adjusting() { "*" } else { "" })));
            // line: model CLASS MODE [op, date, date] -> selection [events]
            for line in java(&format!("model {class} {name} [")) {
                let (_, rest) = line.split_once(" [").unwrap();
                let (op, _) = rest.split_once("] -> ").unwrap();
                let [op, a, b] = op.split(", ").collect::<Vec<_>>().try_into().unwrap();
                match op {
                    "set" => m.set_interval(date(a), date(b)),
                    "add" => m.add_interval(date(a), date(b)),
                    "remove" => m.remove_interval(date(a), date(b)),
                    "clear" => m.clear_selection(),
                    "lower" => m.set_lower_bound(Some(date(a))),
                    "upper" => m.set_upper_bound(Some(date(a))),
                    "unsel" => m.set_unselectable_dates([date(a)]),
                    "adj" | "unadj" => m.set_adjusting(op == "adj"),
                    _ => panic!("{op}"),
                }
                let sel: String = m.selection().iter().map(|d| d.format("%Y-%m-%d %H:%M,").to_string()).collect();
                let actual = format!("model {class} {name} [{op}, {a}, {b}] -> {sel} [{}]", events.take().join(", "));
                assert_eq!(actual, line);
                count += 1;
            }
        }
    }
    assert_eq!(count, 9 * 19);
}

#[test]
fn unselectable_dates() {
    let m = DateSelectionModel::new(DateSelectionKind::Day);
    m.set_selection_mode(SelectionMode::MultipleInterval);
    m.set_interval(date("2024-03-05"), date("2024-03-07"));
    m.set_unselectable_dates([date("2024-03-05 08:00")]);
    assert_eq!(m.selection().len(), 2);
    assert!(m.is_unselectable(date("2024-03-05 09:00")));
    assert!(m.is_selected(date("2024-03-06 11:00")));
    m.set_upper_bound(Some(date("2024-03-10 12:00")));
    assert!(!m.is_unselectable(date("2024-03-10 13:00")) && m.is_unselectable(date("2024-03-11")));

    let m = DateSelectionModel::new(DateSelectionKind::Time);
    m.set_interval(date("2024-03-05"), date("2024-03-05"));
    m.set_unselectable_dates([date("2024-03-05 08:00")]);
    assert!(!m.is_empty() && m.is_unselectable(date("2024-03-05 08:00")) && !m.is_unselectable(date("2024-03-05 09:00")));
}

#[test]
fn calendar_utils() {
    let x = date("2024-05-15 10:30");
    let f = |d: NaiveDateTime| d.format("%Y-%m-%d %H:%M:%S%.3f").to_string();
    for (actual, expected) in [
        (cu::end_of_day(x), "2024-05-15 23:59:59.999"),
        (cu::start_of_day(x), "2024-05-15 00:00:00.000"),
        (cu::start_of_week(x, Weekday::Sun), "2024-05-12 00:00:00.000"),
        (cu::end_of_week(x, Weekday::Sun), "2024-05-18 23:59:59.999"),
        (cu::start_of_decade(x), "2020-01-01 00:00:00.000"),
        (cu::start_of_year(x), "2024-01-01 00:00:00.000"),
        (cu::start_of_month(x), "2024-05-01 00:00:00.000"),
        (cu::end_of_month(x), "2024-05-31 23:59:59.999"),
        (cu::add_decades(x, 2), "2044-05-15 10:30:00.000"),
        (cu::set_decade(cu::add_decades(x, 2), 1980), "1984-05-15 10:30:00.000"),
        (cu::previous_day(x, Weekday::Sun), "2024-05-12 00:00:00.000"),
        (cu::next_day(x, Weekday::Sun), "2024-05-19 00:00:00.000"),
        (cu::add_months(x, -1), "2024-04-15 10:30:00.000"),
    ] {
        assert_eq!(f(actual), expected);
    }
    assert!(cu::is_end_of_month(cu::end_of_month(x)) && !cu::is_start_of_day(x));
    assert_eq!((cu::days_diff(x, cu::add_days(x, 3)), cu::days_diff(cu::add_days(x, 3), x)), (3, 3));
    assert_eq!(cu::start_of_dst(&chrono::Utc, 2024), None);

    let span = |a, b| cu::DateSpan::new(cu::add_days(x, a), cu::add_days(x, b));
    let s = span(100, 200).unwrap();
    assert!(s.contains(s.start()) && s.contains(s.end()) && !s.contains(cu::add_days(x, 201)));
    assert!(s.intersects(span(200, 300).unwrap()) && !s.intersects(span(201, 300).unwrap()));
    assert_eq!(s.union(span(300, 400).unwrap()), span(100, 400).unwrap());
    assert_eq!(span(5, 4), None);
}
