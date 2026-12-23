//! Models for selecting dates (`org.jdesktop.swingx.calendar.DateSelectionModel` and implementations).

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use chrono::{Duration, NaiveDateTime, Weekday};

use crate::calendar_utils::{end_of_day, start_of_day};
use crate::month_view::SelectionMode;

/// What has changed in a [`DateSelectionModel`] (`DateSelectionEvent.EventType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateSelectionEvent {
    DatesAdded,
    DatesRemoved,
    DatesSet,
    SelectionCleared,
    UnselectedDatesChanged,
    LowerBoundChanged,
    UpperBoundChanged,
    AdjustingStarted,
    AdjustingStopped,
    CalendarChanged,
}

/// How a [`DateSelectionModel`] treats the time of dates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateSelectionKind {
    /// The time is relevant (`DefaultDateSelectionModel`).
    Time,
    /// All dates are set to the start of the day (`DaySelectionModel`).
    Day,
    /// At most one date is selected, which keeps its time.
    /// Dates of the same day are treated as equal (`SingleDaySelectionModel`).
    SingleDay,
}

type Listener = Rc<dyn Fn(&DateSelectionModel, DateSelectionEvent)>;

/// Selected dates, bounds, and dates that can not be selected.
pub struct DateSelectionModel {
    kind: DateSelectionKind,
    mode: Cell<SelectionMode>,
    selection: RefCell<BTreeSet<NaiveDateTime>>,
    unselectable: RefCell<BTreeSet<NaiveDateTime>>,
    lower: Cell<Option<NaiveDateTime>>,
    upper: Cell<Option<NaiveDateTime>>,
    adjusting: Cell<bool>,
    first_day_of_week: Cell<Weekday>,
    minimal_days: Cell<u32>,
    listeners: RefCell<Vec<(u64, Listener)>>,
    next_id: Cell<u64>,
}

impl DateSelectionModel {
    pub fn new(kind: DateSelectionKind) -> DateSelectionModel {
        DateSelectionModel {
            kind,
            mode: Cell::new(SelectionMode::Single),
            selection: RefCell::default(),
            unselectable: RefCell::default(),
            lower: Cell::new(None),
            upper: Cell::new(None),
            adjusting: Cell::new(false),
            first_day_of_week: Cell::new(Weekday::Sun),
            minimal_days: Cell::new(1),
            listeners: RefCell::default(),
            next_id: Cell::new(0),
        }
    }
    pub fn kind(&self) -> DateSelectionKind {
        self.kind
    }

    //---- listeners ----

    /// Adds a listener and returns an ID for [`remove_listener`](Self::remove_listener).
    pub fn add_listener(&self, f: impl Fn(&DateSelectionModel, DateSelectionEvent) + 'static) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.listeners.borrow_mut().push((id, Rc::new(f)));
        id
    }
    pub fn remove_listener(&self, id: u64) {
        self.listeners.borrow_mut().retain(|l| l.0 != id);
    }
    fn fire(&self, e: DateSelectionEvent) {
        let listeners = self.listeners.borrow().clone();
        listeners.iter().for_each(|l| (l.1)(self, e));
    }

    //---- properties ----

    pub fn selection_mode(&self) -> SelectionMode {
        self.mode.get()
    }
    /// Sets the mode and clears the selection. Ignored by [`DateSelectionKind::SingleDay`].
    pub fn set_selection_mode(&self, mode: SelectionMode) {
        if self.kind != DateSelectionKind::SingleDay {
            self.mode.set(mode);
            self.clear_selection();
        }
    }
    pub fn first_day_of_week(&self) -> Weekday {
        self.first_day_of_week.get()
    }
    pub fn set_first_day_of_week(&self, d: Weekday) {
        if self.first_day_of_week.replace(d) != d {
            self.fire(DateSelectionEvent::CalendarChanged);
        }
    }
    /// Minimal number of days in the first week of a year.
    pub fn minimal_days_in_first_week(&self) -> u32 {
        self.minimal_days.get()
    }
    pub fn set_minimal_days_in_first_week(&self, n: u32) {
        if self.minimal_days.replace(n) != n {
            self.fire(DateSelectionEvent::CalendarChanged);
        }
    }
    /// Whether the selection is currently modified, e.g. with the mouse.
    pub fn is_adjusting(&self) -> bool {
        self.adjusting.get()
    }
    pub fn set_adjusting(&self, adjusting: bool) {
        if self.adjusting.replace(adjusting) != adjusting {
            self.fire(if adjusting { DateSelectionEvent::AdjustingStarted } else { DateSelectionEvent::AdjustingStopped });
        }
    }
    /// The date as it is stored in the model.
    pub fn normalized(&self, d: NaiveDateTime) -> NaiveDateTime {
        if self.kind == DateSelectionKind::Day { start_of_day(d) } else { d }
    }

    //---- bounds ----

    pub fn lower_bound(&self) -> Option<NaiveDateTime> {
        self.lower.get()
    }
    /// Sets the first date that can be selected. Earlier dates are removed from the selection.
    pub fn set_lower_bound(&self, d: Option<NaiveDateTime>) {
        let d = d.map(|d| self.normalized(d));
        if self.lower.replace(d) != d {
            self.remove_where(|x, m| m.is_below(x));
            self.fire(DateSelectionEvent::LowerBoundChanged);
        }
    }
    pub fn upper_bound(&self) -> Option<NaiveDateTime> {
        self.upper.get()
    }
    /// Sets the last date that can be selected. Later dates are removed from the selection.
    pub fn set_upper_bound(&self, d: Option<NaiveDateTime>) {
        let d = d.map(|d| self.normalized(d));
        if self.upper.replace(d) != d {
            // like in Java, `Day` also removes the bound itself
            self.remove_where(|x, m| m.is_above(x) || m.kind == DateSelectionKind::Day && Some(x) == d);
            self.fire(DateSelectionEvent::UpperBoundChanged);
        }
    }
    fn is_below(&self, d: NaiveDateTime) -> bool {
        self.lower.get().is_some_and(|b| if self.kind == DateSelectionKind::Time { d < b } else { d < start_of_day(b) })
    }
    fn is_above(&self, d: NaiveDateTime) -> bool {
        self.upper.get().is_some_and(|b| if self.kind == DateSelectionKind::Time { d > b } else { d > end_of_day(b) })
    }
    pub fn unselectable_dates(&self) -> BTreeSet<NaiveDateTime> {
        self.unselectable.borrow().clone()
    }
    /// Sets dates that can not be selected, and removes them from the selection.
    pub fn set_unselectable_dates(&self, dates: impl IntoIterator<Item = NaiveDateTime>) {
        let dates: BTreeSet<_> = dates.into_iter().map(|d| if self.kind == DateSelectionKind::Time { d } else { start_of_day(d) }).collect();
        if *self.unselectable.borrow() == dates {
            return;
        }
        *self.unselectable.borrow_mut() = dates;
        self.remove_where(|x, m| m.is_blocked(x));
        self.fire(DateSelectionEvent::UnselectedDatesChanged);
    }
    fn is_blocked(&self, d: NaiveDateTime) -> bool {
        self.unselectable.borrow().contains(&if self.kind == DateSelectionKind::Time { d } else { start_of_day(d) })
    }
    /// Whether a date is out of bounds or one of the unselectable dates.
    pub fn is_unselectable(&self, d: NaiveDateTime) -> bool {
        let d = self.normalized(d);
        self.is_below(d) || self.is_above(d) || self.is_blocked(d)
    }

    //---- selection ----

    /// The selected dates in ascending order.
    pub fn selection(&self) -> BTreeSet<NaiveDateTime> {
        self.selection.borrow().clone()
    }
    pub fn is_empty(&self) -> bool {
        self.selection.borrow().is_empty()
    }
    pub fn first(&self) -> Option<NaiveDateTime> {
        self.selection.borrow().first().copied()
    }
    pub fn last(&self) -> Option<NaiveDateTime> {
        self.selection.borrow().last().copied()
    }
    pub fn is_selected(&self, d: NaiveDateTime) -> bool {
        match self.kind {
            DateSelectionKind::SingleDay => self.first().is_some_and(|x| x.date() == d.date()),
            _ => self.selection.borrow().contains(&self.normalized(d)),
        }
    }
    pub fn clear_selection(&self) {
        if !self.is_empty() {
            self.selection.borrow_mut().clear();
            self.fire(DateSelectionEvent::SelectionCleared);
        }
    }
    /// Selects the dates of an interval. In [`SelectionMode::Single`], selects only the start.
    pub fn set_interval(&self, start: NaiveDateTime, end: NaiveDateTime) {
        if self.kind == DateSelectionKind::SingleDay {
            return self.set_single(start);
        }
        let new = self.selectable_in(start, end);
        if *self.selection.borrow() == new {
            return;
        }
        // like in Java, no event is sent if nothing can be selected
        let changed = !new.is_empty();
        *self.selection.borrow_mut() = new;
        if changed {
            self.fire(DateSelectionEvent::DatesSet);
        }
    }
    /// Adds the dates of an interval. The old selection is kept only in [`SelectionMode::MultipleInterval`].
    pub fn add_interval(&self, start: NaiveDateTime, end: NaiveDateTime) {
        if self.kind == DateSelectionKind::SingleDay {
            return self.set_single(start);
        }
        let new = self.selectable_in(start, end);
        if start > end || new.is_empty() {
            return;
        }
        if self.mode.get() == SelectionMode::MultipleInterval {
            self.selection.borrow_mut().extend(new);
        } else {
            *self.selection.borrow_mut() = new;
        }
        self.fire(DateSelectionEvent::DatesAdded);
    }
    pub fn remove_interval(&self, start: NaiveDateTime, end: NaiveDateTime) {
        let (start, end) = match self.kind {
            DateSelectionKind::Time => (start, end),
            _ => (start_of_day(start), end_of_day(end)),
        };
        self.remove_where(|x, _| start <= x && x <= end);
    }
    /// Restores a selection that was returned by [`selection`](Self::selection).
    pub(crate) fn restore(&self, selection: BTreeSet<NaiveDateTime>) {
        if *self.selection.borrow() != selection {
            *self.selection.borrow_mut() = selection;
            self.fire(DateSelectionEvent::DatesSet);
        }
    }
    fn set_single(&self, d: NaiveDateTime) {
        if !self.is_unselectable(d) && !self.is_selected(d) {
            *self.selection.borrow_mut() = BTreeSet::from([d]);
            self.fire(DateSelectionEvent::DatesSet);
        }
    }
    fn selectable_in(&self, start: NaiveDateTime, end: NaiveDateTime) -> BTreeSet<NaiveDateTime> {
        let start = self.normalized(start);
        let end = if self.mode.get() == SelectionMode::Single { start } else { self.normalized(end) };
        std::iter::successors(Some(start), |d| d.checked_add_signed(Duration::days(1))).take_while(|d| *d <= end).filter(|d| !self.is_unselectable(*d)).collect()
    }
    fn remove_where(&self, f: impl Fn(NaiveDateTime, &DateSelectionModel) -> bool) {
        let new: BTreeSet<_> = self.selection.borrow().iter().copied().filter(|d| !f(*d, self)).collect();
        if new.len() != self.selection.borrow().len() {
            *self.selection.borrow_mut() = new;
            self.fire(DateSelectionEvent::DatesRemoved);
        }
    }
}
