//! Groupers calculate the group of values, e.g. the month of a date (`com.jidesoft.grouper`).

use std::rc::Rc;

use chrono::{Datelike, NaiveDate, NaiveDateTime, Weekday};
use flatlaf::util::date_format::{week_of_month, week_of_year};
use flatlaf::Value;

use crate::context::{value_to_date, AnyValue, Context, Registry, TypeKey};
use crate::converter::{quarter, MONTH_NAME, QUARTER_NAME, YEAR_NAME};

/// Calculates the group of values.
pub trait ObjectGrouper {
    fn name(&self) -> String;
    /// Group of a value; `Value::Null` if it has none.
    fn group(&self, v: &Value) -> Value;
    /// Context for converting the groups to texts.
    fn converter_context(&self) -> Option<Context> {
        None
    }
    /// Context for comparing groups.
    fn comparator_context(&self) -> Option<Context> {
        None
    }
}

/// Each value is its own group.
#[derive(Default)]
pub struct DefaultGrouper {
    pub name: String,
}
impl ObjectGrouper for DefaultGrouper {
    fn name(&self) -> String {
        self.name.clone()
    }
    fn group(&self, v: &Value) -> Value {
        v.clone()
    }
}

/// Groups dates by a part of the date (`DateYearGrouper`, `DateMonthGrouper` etc.).
/// Weeks start with Sunday.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateGrouper {
    Year,
    /// 0 - 3
    Quarter,
    /// 0 - 11
    Month,
    WeekOfYear,
    WeekOfMonth,
    DayOfYear,
    DayOfMonth,
    /// 1 (Sunday) - 7
    DayOfWeek,
    /// Whether it is e.g. the first or second Monday of the month.
    DayOfWeekInMonth,
}

impl DateGrouper {
    pub const ALL: [DateGrouper; 9] = [
        DateGrouper::Year,
        DateGrouper::Quarter,
        DateGrouper::Month,
        DateGrouper::WeekOfYear,
        DateGrouper::WeekOfMonth,
        DateGrouper::DayOfYear,
        DateGrouper::DayOfMonth,
        DateGrouper::DayOfWeek,
        DateGrouper::DayOfWeekInMonth,
    ];
    /// The context for which the grouper is registered.
    pub fn context(self) -> Context {
        Context::new(&format!("Date{self:?}"))
    }
    pub fn group_of(self, d: NaiveDateTime) -> i32 {
        match self {
            DateGrouper::Year => d.year(),
            DateGrouper::Quarter => quarter(d),
            DateGrouper::Month => d.month0() as i32,
            DateGrouper::WeekOfYear => week_of_year(d.date(), Weekday::Sun, 1) as i32,
            DateGrouper::WeekOfMonth => week_of_month(d.date(), Weekday::Sun) as i32,
            DateGrouper::DayOfYear => d.ordinal() as i32,
            DateGrouper::DayOfMonth => d.day() as i32,
            DateGrouper::DayOfWeek => d.weekday().number_from_sunday() as i32,
            DateGrouper::DayOfWeekInMonth => d.day0() as i32 / 7 + 1,
        }
    }
    /// All possible groups; empty for years.
    pub fn available_groups(self) -> Vec<i32> {
        match self {
            DateGrouper::Year => vec![],
            DateGrouper::Quarter => (0..4).collect(),
            DateGrouper::Month => (0..12).collect(),
            DateGrouper::WeekOfYear => (1..=53).collect(),
            DateGrouper::WeekOfMonth => (1..=6).collect(),
            DateGrouper::DayOfYear => (1..=366).collect(),
            DateGrouper::DayOfMonth => (1..=31).collect(),
            DateGrouper::DayOfWeek => (1..=7).collect(),
            DateGrouper::DayOfWeekInMonth => (1..=5).collect(),
        }
    }
}
impl ObjectGrouper for DateGrouper {
    fn name(&self) -> String {
        match self {
            DateGrouper::Year => "Year",
            DateGrouper::Quarter => "Quarter",
            DateGrouper::Month => "Month",
            DateGrouper::WeekOfYear => "Week of Year",
            DateGrouper::WeekOfMonth => "Week of Month",
            DateGrouper::DayOfYear => "Day of Year",
            DateGrouper::DayOfMonth => "Day of Month",
            DateGrouper::DayOfWeek => "Day of Week",
            DateGrouper::DayOfWeekInMonth => "Day of Week in Month",
        }
        .into()
    }
    fn group(&self, v: &Value) -> Value {
        value_to_date(v).map_or(Value::Null, |d| Value::Int(self.group_of(d)))
    }
    fn converter_context(&self) -> Option<Context> {
        match self {
            DateGrouper::Year => Some(YEAR_NAME.into()),
            DateGrouper::Quarter => Some(QUARTER_NAME.into()),
            DateGrouper::Month => Some(MONTH_NAME.into()),
            _ => None,
        }
    }
}

thread_local! {
    static REGISTRY: Rc<Registry<Rc<dyn ObjectGrouper>>> = Rc::default();
}

/// The registered groupers (`ObjectGrouperManager`). Those for dates are registered at the first use.
pub fn registry() -> Rc<Registry<Rc<dyn ObjectGrouper>>> {
    let r = REGISTRY.with(Rc::clone);
    if r.begin_init() {
        register_defaults(&r);
    }
    r
}

/// Registers the default groupers.
pub fn register_defaults(r: &Registry<Rc<dyn ObjectGrouper>>) {
    r.register(TypeKey::of::<AnyValue>(), Rc::new(DefaultGrouper::default()), "");
    for k in [TypeKey::of::<NaiveDateTime>(), TypeKey::of::<NaiveDate>(), TypeKey::of::<flatlaf::swing::spinner::DateTime>()] {
        for g in DateGrouper::ALL {
            r.register(k, Rc::new(g), g.context());
        }
    }
}

/// Group of a value with the grouper that is registered for its type and the context.
pub fn group_value(v: &Value, context: &Context) -> Value {
    registry().get(TypeKey::of_value(v), context).map_or(Value::Null, |g| g.group(v))
}
