//! Calendar (port of `FlatMonthViewUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Weekday};
use flatlaf::component_type;
use flatlaf::ui::set_ui_class;
use flatlaf::defaults::value::UIColor;
use flatlaf::graphics::Graphics2D;
use flatlaf::icons::Icon;
use flatlaf::style_fields;
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind};
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::styling::{StyleFields, StyleResult};
use flatlaf::ui::{install_opaque, ComponentUI, Kind};
use flatlaf::util::font::Font;
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension, Rectangle, Value};

use crate::calendar::*;
use crate::date_selection::{DateSelectionEvent, DateSelectionKind, DateSelectionModel};
use crate::util::UiProps;

/// Space between months.
const CALENDAR_SPACING: i32 = 10;
const DAYS_IN_WEEK: i32 = 7;
const WEEKS_IN_MONTH: i32 = 6;

/// Which days may be selected in a [`JXMonthView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionMode {
    #[default]
    Single,
    SingleInterval,
    MultipleInterval,
}

style_fields! {
    struct Props {
        "monthStringBackground" month_string_background: Option<UIColor> = None,
        "monthStringForeground" month_string_foreground: Option<UIColor> = None,
        "daysOfTheWeekForeground" days_of_the_week_foreground: Option<UIColor> = None,
        "weekOfTheYearForeground" week_of_the_year_foreground: Option<UIColor> = None,
        "unselectableDayForeground" unselectable_day_foreground: Option<UIColor> = None,
        "selectionBackground" selection_background: Option<UIColor> = None,
        "selectionForeground" selection_foreground: Option<UIColor> = None,
        "flaggedDayForeground" flagged_day_foreground: Option<UIColor> = None,
        "leadingDayForeground" leading_day_foreground: Option<UIColor> = None,
        "trailingDayForeground" trailing_day_foreground: Option<UIColor> = None,
        "todayBackground" today_background: Option<UIColor> = None,
        "boxPaddingX" box_padding_x: i32 = 3,
        "boxPaddingY" box_padding_y: i32 = 3,
        "traversable" traversable: bool = false,
        "zoomable" zoomable: bool = false,
        "showingLeadingDays" showing_leading_days: bool = false,
        "showingTrailingDays" showing_trailing_days: bool = false,
        "showingWeekNumber" showing_week_number: bool = false,
        "preferredColumnCount" preferred_column_count: i32 = 1,
        "preferredRowCount" preferred_row_count: i32 = 1,
    }
}

struct Data {
    props: UiProps<Props>,
    /// first day of the first displayed month
    first_displayed: Cell<NaiveDate>,
    today: Cell<NaiveDate>,
    model: RefCell<(Rc<DateSelectionModel>, u64)>,
    /// selection before it was adjusted with mouse or keyboard
    old_selection: RefCell<Option<BTreeSet<NaiveDateTime>>>,
    anchor: Cell<Option<NaiveDate>>,
    lead: Cell<Option<NaiveDate>>,
    flagged: RefCell<BTreeSet<NaiveDate>>,
    day_names: RefCell<Option<[String; 7]>>,
    zoom: RefCell<Vec<Rc<dyn Fn(&JXMonthView)>>>,
    day_foregrounds: RefCell<Vec<(Weekday, Color)>>,
    commit: RefCell<Vec<Rc<dyn Fn(&JXMonthView, bool)>>>,
}

component_type! {
    /// Shows one or more months and allows selecting days (`JXMonthView`).
    ///
    /// Fires [selection listeners](Component::on_selection) if the selection has changed.
    JXMonthView, Data
}

impl JXMonthView {
    /// Creates a month view that shows the current month.
    pub fn new() -> JXMonthView {
        let c = Component::new_raw(Kind::Custom("MonthViewUI"));
        let today = today();
        let m = JXMonthView::attach(
            c,
            Data {
                props: UiProps::new(
                    Props::new(),
                    &[
                        ("monthStringBackground", "JXMonthView.monthStringBackground"),
                        ("monthStringForeground", "JXMonthView.monthStringForeground"),
                        ("daysOfTheWeekForeground", "JXMonthView.daysOfTheWeekForeground"),
                        ("weekOfTheYearForeground", "JXMonthView.weekOfTheYearForeground"),
                        ("unselectableDayForeground", "JXMonthView.unselectableDayForeground"),
                        ("selectionBackground", "JXMonthView.selectedBackground"),
                        ("selectionForeground", "JXMonthView.selectedForeground"),
                        ("flaggedDayForeground", "JXMonthView.flaggedDayForeground"),
                        ("leadingDayForeground", "JXMonthView.leadingDayForeground"),
                        ("trailingDayForeground", "JXMonthView.trailingDayForeground"),
                        ("boxPaddingX", "JXMonthView.boxPaddingX"),
                        ("boxPaddingY", "JXMonthView.boxPaddingY"),
                    ],
                ),
                first_displayed: Cell::new(first_of_month(today)),
                today: Cell::new(today),
                model: RefCell::new((Rc::new(DateSelectionModel::new(DateSelectionKind::Day)), 0)),
                old_selection: RefCell::default(),
                anchor: Cell::default(),
                lead: Cell::default(),
                flagged: RefCell::default(),
                day_names: RefCell::default(),
                zoom: RefCell::default(),
                day_foregrounds: RefCell::default(),
                commit: RefCell::default(),
            },
        );
        m.set_selection_model(m.selection_model());
        c.set_focusable(true);
        set_ui_class(c, "MonthViewUI", |_| Rc::new(FlatMonthViewUI::new()));
        m
    }

    fn p(&self) -> &Props {
        &self.data.props.fields
    }
    fn changed(&self) {
        self.component.revalidate();
        self.component.repaint();
    }
    fn set(&self, name: &str, v: impl Into<Value>) {
        self.data.props.set(name, v);
        self.changed();
    }

    //---- displayed days ----

    /// First day of the first displayed month.
    pub fn first_displayed_day(&self) -> NaiveDate {
        self.data.first_displayed.get()
    }
    /// Shows the month of the given day.
    pub fn set_first_displayed_day(&self, d: NaiveDate) {
        let old = self.data.first_displayed.replace(first_of_month(d));
        if old != self.data.first_displayed.get() {
            self.component.repaint();
        }
    }
    /// Last day of the last displayed month.
    pub fn last_displayed_day(&self) -> NaiveDate {
        add_months(self.first_displayed_day(), self.metrics().months(self.component)) - Duration::days(1)
    }
    /// Scrolls so that the given day is visible.
    pub fn ensure_date_visible(&self, d: NaiveDate) {
        if d < self.first_displayed_day() {
            self.set_first_displayed_day(d);
        } else if d > self.last_displayed_day() {
            self.set_first_displayed_day(add_months(first_of_month(d), 1 - self.metrics().months(self.component)));
        }
    }
    /// Shows the previous (`-1`) or next (`1`) month.
    pub fn scroll_months(&self, n: i32) {
        let first = add_months(self.first_displayed_day(), n);
        // do not show months that can not be selected
        if n < 0 && self.lower_bound().is_some_and(|b| first < first_of_month(b)) || n > 0 && self.upper_bound().is_some_and(|b| first > b) {
            return;
        }
        self.set_first_displayed_day(first);
    }
    pub fn today(&self) -> NaiveDate {
        self.data.today.get()
    }
    pub fn set_today(&self, d: NaiveDate) {
        self.data.today.set(d);
        self.component.repaint();
    }
    pub fn first_day_of_week(&self) -> Weekday {
        self.selection_model().first_day_of_week()
    }
    pub fn set_first_day_of_week(&self, d: Weekday) {
        self.selection_model().set_first_day_of_week(d);
    }
    /// Minimal number of days in the first week of a year; used for the week number.
    pub fn set_minimal_days_in_first_week(&self, n: u32) {
        self.selection_model().set_minimal_days_in_first_week(n);
    }

    //---- options ----

    /// Whether there are buttons to show the previous and the next month.
    pub fn is_traversable(&self) -> bool {
        self.p().traversable.get()
    }
    pub fn set_traversable(&self, v: bool) {
        self.set("traversable", v);
    }
    /// Whether the title of a traversable month view is a link. Use [`on_zoom`](Self::on_zoom) to do something if it is clicked.
    pub fn is_zoomable(&self) -> bool {
        self.p().zoomable.get()
    }
    pub fn set_zoomable(&self, v: bool) {
        self.set("zoomable", v);
    }
    /// Adds a listener that is invoked if the title of a zoomable month view was clicked.
    pub fn on_zoom(&self, f: impl Fn(&JXMonthView) + 'static) {
        self.data.zoom.borrow_mut().push(Rc::new(f));
    }
    fn is_title_link(&self) -> bool {
        self.is_zoomable() && self.is_traversable()
    }
    /// Texts for the days of the week, starting with Sunday.
    pub fn days_of_the_week(&self) -> [String; 7] {
        let own = self.data.day_names.borrow().clone();
        own.unwrap_or_else(|| {
            let mut day = Weekday::Sun;
            std::array::from_fn(|_| {
                let name = short_weekday(day).to_string();
                day = day.succ();
                name
            })
        })
    }
    /// `None` uses the default texts.
    pub fn set_days_of_the_week(&self, names: Option<[&str; 7]>) {
        *self.data.day_names.borrow_mut() = names.map(|n| n.map(Into::into));
        self.changed();
    }
    /// Shows days of the previous month in the first week.
    pub fn set_showing_leading_days(&self, v: bool) {
        self.set("showingLeadingDays", v);
    }
    /// Shows days of the next month in the last weeks.
    pub fn set_showing_trailing_days(&self, v: bool) {
        self.set("showingTrailingDays", v);
    }
    pub fn set_showing_week_number(&self, v: bool) {
        self.set("showingWeekNumber", v);
    }
    pub fn set_box_padding_x(&self, v: i32) {
        self.set("boxPaddingX", v);
    }
    pub fn set_box_padding_y(&self, v: i32) {
        self.set("boxPaddingY", v);
    }
    pub fn set_preferred_column_count(&self, v: i32) {
        self.set("preferredColumnCount", v);
    }
    pub fn set_preferred_row_count(&self, v: i32) {
        self.set("preferredRowCount", v);
    }
    /// Color of the border around the current day.
    pub fn set_today_background(&self, c: Option<Color>) {
        self.set("todayBackground", c.map(Value::color).unwrap_or(Value::Null));
    }
    pub fn set_month_string_background(&self, c: Color) {
        self.set("monthStringBackground", Value::color(c));
    }
    pub fn set_month_string_foreground(&self, c: Color) {
        self.set("monthStringForeground", Value::color(c));
    }
    pub fn set_days_of_the_week_foreground(&self, c: Color) {
        self.set("daysOfTheWeekForeground", Value::color(c));
    }
    pub fn set_selection_background(&self, c: Color) {
        self.set("selectionBackground", Value::color(c));
    }
    pub fn set_selection_foreground(&self, c: Color) {
        self.set("selectionForeground", Value::color(c));
    }
    pub fn set_flagged_day_foreground(&self, c: Color) {
        self.set("flaggedDayForeground", Value::color(c));
    }
    /// Sets the foreground of a day of the week.
    pub fn set_day_foreground(&self, day: Weekday, c: Color) {
        let mut v = self.data.day_foregrounds.borrow_mut();
        v.retain(|(d, _)| *d != day);
        v.push((day, c));
        drop(v);
        self.component.repaint();
    }

    //---- flagged and unselectable days ----

    pub fn is_flagged_date(&self, d: NaiveDate) -> bool {
        self.data.flagged.borrow().contains(&d)
    }
    pub fn set_flagged_dates(&self, dates: impl IntoIterator<Item = NaiveDate>) {
        *self.data.flagged.borrow_mut() = dates.into_iter().collect();
        self.component.repaint();
    }
    pub fn flagged_dates(&self) -> BTreeSet<NaiveDate> {
        self.data.flagged.borrow().clone()
    }
    pub fn add_flagged_dates(&self, dates: impl IntoIterator<Item = NaiveDate>) {
        self.data.flagged.borrow_mut().extend(dates);
        self.component.repaint();
    }
    pub fn remove_flagged_dates(&self, dates: impl IntoIterator<Item = NaiveDate>) {
        let mut f = self.data.flagged.borrow_mut();
        dates.into_iter().for_each(|d| {
            f.remove(&d);
        });
        drop(f);
        self.component.repaint();
    }
    pub fn is_unselectable_date(&self, d: NaiveDate) -> bool {
        self.selection_model().is_unselectable(d.into())
    }
    pub fn set_unselectable_dates(&self, dates: impl IntoIterator<Item = NaiveDate>) {
        self.selection_model().set_unselectable_dates(dates.into_iter().map(NaiveDateTime::from));
    }
    /// First day that can be selected.
    pub fn set_lower_bound(&self, d: Option<NaiveDate>) {
        self.selection_model().set_lower_bound(d.map(NaiveDateTime::from));
    }
    pub fn lower_bound(&self) -> Option<NaiveDate> {
        self.selection_model().lower_bound().map(|d| d.date())
    }
    /// Last day that can be selected.
    pub fn set_upper_bound(&self, d: Option<NaiveDate>) {
        self.selection_model().set_upper_bound(d.map(NaiveDateTime::from));
    }
    pub fn upper_bound(&self) -> Option<NaiveDate> {
        self.selection_model().upper_bound().map(|d| d.date())
    }

    //---- selection ----

    pub fn selection_model(&self) -> Rc<DateSelectionModel> {
        self.data.model.borrow().0.clone()
    }
    pub fn set_selection_model(&self, m: Rc<DateSelectionModel>) {
        let c = self.component;
        let id = m.add_listener(move |_, e| {
            if !c.is_alive() {
                return;
            }
            if matches!(e, DateSelectionEvent::DatesAdded | DateSelectionEvent::DatesRemoved | DateSelectionEvent::DatesSet | DateSelectionEvent::SelectionCleared) {
                c.fire(ListenerKind::Selection);
            }
            c.repaint();
        });
        let (old, old_id) = self.data.model.replace((m.clone(), id));
        if !Rc::ptr_eq(&old, &m) {
            old.remove_listener(old_id);
        }
        c.repaint();
    }
    pub fn selection_mode(&self) -> SelectionMode {
        self.selection_model().selection_mode()
    }
    pub fn set_selection_mode(&self, m: SelectionMode) {
        if self.selection_mode() != m {
            self.set_anchor(None, None);
            self.selection_model().set_selection_mode(m);
        }
    }
    pub fn selection(&self) -> BTreeSet<NaiveDate> {
        self.selection_model().selection().into_iter().map(|d| d.date()).collect()
    }
    /// The first selected day.
    pub fn selection_date(&self) -> Option<NaiveDate> {
        self.selection_model().first().map(|d| d.date())
    }
    pub fn set_selection_date(&self, d: Option<NaiveDate>) {
        match d {
            Some(d) => self.set_selection_interval(d, d),
            None => self.clear_selection(),
        }
    }
    pub fn clear_selection(&self) {
        self.set_anchor(None, None);
        self.selection_model().clear_selection();
    }
    fn set_anchor(&self, anchor: Option<NaiveDate>, lead: Option<NaiveDate>) {
        self.data.anchor.set(anchor);
        self.data.lead.set(lead);
    }
    pub fn set_selection_interval(&self, a: NaiveDate, b: NaiveDate) {
        self.set_anchor(Some(a), Some(b));
        self.selection_model().set_interval(a.min(b).into(), a.max(b).into());
        self.component.repaint();
    }
    /// Adds an interval to the selection if multiple intervals may be selected.
    pub fn add_selection_interval(&self, a: NaiveDate, b: NaiveDate) {
        self.set_anchor(Some(a), Some(b));
        self.selection_model().add_interval(a.min(b).into(), a.max(b).into());
        self.component.repaint();
    }
    pub fn remove_selection_interval(&self, a: NaiveDate, b: NaiveDate) {
        self.selection_model().remove_interval(a.min(b).into(), a.max(b).into());
    }

    /// Adds a listener that is invoked when the user commits (`true`) or cancels (`false`)
    /// a selection.
    pub fn on_commit(&self, f: impl Fn(&JXMonthView, bool) + 'static) {
        self.data.commit.borrow_mut().push(Rc::new(f));
    }
    /// Accepts the selection (key `ENTER` or releasing the mouse).
    pub fn commit_selection(&self) {
        *self.data.old_selection.borrow_mut() = None;
        self.selection_model().set_adjusting(false);
        self.fire_commit(true);
    }
    /// Restores the selection that was committed last (key `ESCAPE`).
    pub fn cancel_selection(&self) {
        let old = self.data.old_selection.borrow_mut().take();
        if let Some(s) = old {
            self.selection_model().restore(s);
        }
        self.selection_model().set_adjusting(false);
        self.fire_commit(false);
    }
    fn fire_commit(&self, commit: bool) {
        for l in self.data.commit.borrow().clone() {
            l(self, commit);
        }
    }
    fn start_adjusting(&self) {
        let mut old = self.data.old_selection.borrow_mut();
        if old.is_none() {
            *old = Some(self.selection_model().selection());
            self.selection_model().set_adjusting(true);
        }
    }

    fn metrics(&self) -> Metrics {
        Metrics::new(self)
    }

    /// The day at a location.
    pub fn day_at(&self, x: i32, y: i32) -> Option<NaiveDate> {
        let m = self.metrics();
        for i in 0..m.months(self.component) {
            let month = add_months(self.first_displayed_day(), i);
            let b = m.month_bounds(self.component, i);
            for (row, col, day) in self.days_of_month(month) {
                if m.cell(self, b, row + 1, col).contains(x, y) {
                    return Some(day);
                }
            }
        }
        None
    }
    /// Visible days of a month with row and column.
    fn days_of_month(&self, month: NaiveDate) -> Vec<(i32, i32, NaiveDate)> {
        let start = start_of_week(month, self.first_day_of_week());
        (0..WEEKS_IN_MONTH * DAYS_IN_WEEK)
            .map(|i| (i / DAYS_IN_WEEK, i % DAYS_IN_WEEK, start + Duration::days(i as i64)))
            .filter(|(_, _, d)| {
                (d.year(), d.month()) == (month.year(), month.month()) || if *d < month { self.p().showing_leading_days.get() } else { self.p().showing_trailing_days.get() }
            })
            .collect()
    }
}

impl Default for JXMonthView {
    fn default() -> Self {
        JXMonthView::new()
    }
}

/// Sizes of the parts of a month.
struct Metrics {
    box_width: i32,
    box_height: i32,
    title_height: i32,
    month: Dimension,
    week_number: bool,
}

impl Metrics {
    fn new(v: &JXMonthView) -> Metrics {
        let font = v.component.font_or_default();
        let bold = font.derive_style(Font::BOLD);
        let (fm, bold_fm) = (flatlaf::graphics::FontMetrics::new(&font), flatlaf::graphics::FontMetrics::new(&bold));
        let (px, py) = (scale(v.p().box_padding_x.get()), scale(v.p().box_padding_y.get()));
        let traversable = v.is_traversable();

        let mut w = v.days_of_the_week().iter().map(|d| bold_fm.string_width(d)).max().unwrap_or(0);
        w = w.max((1..=31).map(|d| fm.string_width(&d.to_string())).max().unwrap_or(0));
        // the month name must fit too
        let title = MONTHS.iter().map(|m| bold_fm.string_width(&format!("{m} 0000"))).max().unwrap_or(0) + if traversable { scale(2 * 24) } else { 0 };
        let box_width = (w + px * 2).max((title + DAYS_IN_WEEK - 1) / DAYS_IN_WEEK);
        let box_height = fm.height().max(bold_fm.height()) + py * 2;
        let title_height = bold_fm.height() + if traversable { py * 4 } else { py * 2 };
        let week_number = v.p().showing_week_number.get();
        let columns = DAYS_IN_WEEK + week_number as i32;
        Metrics { box_width, box_height, title_height, month: Dimension::new(columns * box_width, title_height + (WEEKS_IN_MONTH + 1) * box_height), week_number }
    }
    fn size(&self, columns: i32, rows: i32) -> Dimension {
        let sp = scale(CALENDAR_SPACING);
        Dimension::new((self.month.width + sp) * columns - sp, (self.month.height + sp) * rows - sp)
    }
    /// Columns and rows that fit into the component.
    fn grid(&self, c: Component) -> (i32, i32) {
        let i = c.insets();
        let sp = scale(CALENDAR_SPACING);
        (((c.width() - i.width() + sp) / (self.month.width + sp)).max(1), ((c.height() - i.height() + sp) / (self.month.height + sp)).max(1))
    }
    fn months(&self, c: Component) -> i32 {
        let (columns, rows) = self.grid(c);
        columns * rows
    }
    fn month_bounds(&self, c: Component, index: i32) -> Rectangle {
        let (columns, rows) = self.grid(c);
        let i = c.insets();
        let s = self.size(columns, rows);
        let x0 = i.left + (c.width() - i.width() - s.width) / 2;
        let y0 = i.top + (c.height() - i.height() - s.height) / 2;
        let (row, mut col) = (index / columns, index % columns);
        if !c.is_left_to_right() {
            col = columns - 1 - col;
        }
        let sp = scale(CALENDAR_SPACING);
        Rectangle::new(x0 + col * (self.month.width + sp), y0 + row * (self.month.height + sp), self.month.width, self.month.height)
    }
    /// Bounds of a cell; row 0 contains the days of the week, column -1 the week numbers.
    fn cell(&self, v: &JXMonthView, month: Rectangle, row: i32, col: i32) -> Rectangle {
        let mut c = col + self.week_number as i32;
        if !v.component.is_left_to_right() {
            c = DAYS_IN_WEEK + self.week_number as i32 - 1 - c;
        }
        Rectangle::new(month.x + c * self.box_width, month.y + self.title_height + row * self.box_height, self.box_width, self.box_height)
    }
    /// Bounds of the text in the title.
    fn title_bounds(&self, v: &JXMonthView, month: Rectangle, first: NaiveDate) -> Rectangle {
        let bold = v.component.font_or_default().derive_style(Font::BOLD);
        let fm = flatlaf::graphics::FontMetrics::new(&bold);
        let w = fm.string_width(&format!("{} {}", MONTHS[first.month0() as usize], first.year()));
        Rectangle::new(month.x + (month.width - w) / 2, month.y + (self.title_height - fm.height()) / 2, w, fm.height())
    }
    /// Bounds of the button for the previous (`false`) or next month (`true`).
    fn arrow(&self, c: Component, month: Rectangle, next: bool) -> Rectangle {
        let (s, gap) = (scale(20), scale(4));
        let left = next != c.is_left_to_right();
        Rectangle::new(if left { month.x + gap } else { month.x + month.width - gap - s }, month.y + (self.title_height - s) / 2, s, s)
    }
}

style_fields! {
    pub struct FlatMonthViewUIStyle {
        "todayColor" today_color: Option<UIColor> = ui_manager::get_ui_color("JXMonthView.todayColor"),
    }
}

/// Delegate for month views.
pub struct FlatMonthViewUI {
    pub s: FlatMonthViewUIStyle,
    month_down_icon: Option<Rc<dyn Icon>>,
    month_up_icon: Option<Rc<dyn Icon>>,
    dragging: Cell<bool>,
}

impl FlatMonthViewUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatMonthViewUI {
        FlatMonthViewUI {
            s: FlatMonthViewUIStyle::new(),
            month_down_icon: ui_manager::get_icon("JXMonthView.monthDownFileName"),
            month_up_icon: ui_manager::get_icon("JXMonthView.monthUpFileName"),
            dragging: Cell::new(false),
        }
    }

    fn paint_month(&self, g: &mut Graphics2D, v: &JXMonthView, m: &Metrics, b: Rectangle, month: NaiveDate) {
        let c = v.component;
        let p = v.p();
        let enabled = c.is_enabled();
        let disabled_foreground = ui_manager::get_color("Label.disabledForeground");
        let font = c.font_or_default();
        let bold = font.derive_style(Font::BOLD);
        let (px, py) = (scale(p.box_padding_x.get()), scale(p.box_padding_y.get()));

        let text = |g: &mut Graphics2D, r: Rectangle, s: &str, font: &Font, color: Option<Color>, centered: bool| {
            let fm = g.font_metrics(font);
            let w = fm.string_width(s);
            let x = if centered {
                r.x + r.width / 2 - w / 2
            } else {
                r.x + r.width - px - w
            };
            // rounded like in label layout
            let y = r.y + py + (r.height - py * 2) / 2 - fm.height() / 2;
            g.set_font(font);
            if let Some(col) = if enabled { color } else { disabled_foreground } {
                g.set_color(col);
            }
            fuu::draw_string(Some(c), g, s, x, y + fm.ascent());
            Rectangle::new(x, y, w, fm.height())
        };

        // title
        let title = Rectangle::new(b.x, b.y, b.width, m.title_height);
        if let Some(bg) = p.month_string_background.color() {
            g.set_color(bg);
            g.fill_rect(title.x, title.y, title.width, title.height);
        }
        let link = if v.is_title_link() { ui_manager::get_color("Hyperlink.linkColor") } else { None };
        text(g, title, &format!("{} {}", MONTHS[month.month0() as usize], month.year()), &bold, link.or_else(|| p.month_string_foreground.color()), true);
        if v.is_traversable() {
            let ltr = c.is_left_to_right();
            for (icon, next) in [(&self.month_down_icon, !ltr), (&self.month_up_icon, ltr)] {
                if let Some(i) = icon {
                    let r = m.arrow(c, b, next);
                    i.paint_icon(Some(c), g, r.x, r.y);
                }
            }
        }

        // days of the week
        let first = v.first_day_of_week();
        let mut day = first;
        let names = v.days_of_the_week();
        for col in 0..DAYS_IN_WEEK {
            text(g, m.cell(v, b, 0, col), &names[day.num_days_from_sunday() as usize], &bold, p.days_of_the_week_foreground.color(), true);
            day = day.succ();
        }

        // week numbers
        if m.week_number {
            let last = add_months(month, 1) - Duration::days(1);
            let mut d = start_of_week(month, first);
            let mut row = 1;
            while d <= last {
                text(g, m.cell(v, b, row, -1), &week_of_year(d, first, v.selection_model().minimal_days_in_first_week()).to_string(), &font, p.week_of_the_year_foreground.color(), false);
                d += Duration::days(7);
                row += 1;
            }
        }

        // days
        let selection = v.selection();
        for (row, col, d) in v.days_of_month(month) {
            let r = m.cell(v, b, row + 1, col);
            let in_month = d.month() == month.month();
            let selected = in_month && selection.contains(&d);
            let flagged = v.is_flagged_date(d);
            let day_fg = v.data.day_foregrounds.borrow().iter().find(|(w, _)| *w == d.weekday()).map(|(_, c)| *c);
            let fg = if !in_month {
                if d < month { p.leading_day_foreground.color() } else { p.trailing_day_foreground.color() }
            } else if flagged {
                p.flagged_day_foreground.color()
            } else {
                day_fg
            };
            let fg = fg.or(if selected { p.selection_foreground.color() } else { None }).or_else(|| c.foreground()).or(ui_manager::get_color("Label.foreground"));
            if selected {
                if let Some(bg) = p.selection_background.color() {
                    g.set_color(bg);
                    g.fill_rect(r.x, r.y, r.width, r.height);
                }
            }
            if in_month && d == v.today() {
                if let Some(line) = p.today_background.color().or(self.s.today_color.color()) {
                    let old = fuu::set_rendering_hints(g);
                    g.set_color(line);
                    let lw = flatlaf::util::ui_scale::scale_f(1.0);
                    fuu::paint_outline(g, r.x as f32, r.y as f32, r.width as f32, r.height as f32, lw, 0.0);
                    fuu::reset_rendering_hints(g, old);
                }
            }
            let t = text(g, r, &d.day().to_string(), &font, fg, false);
            if v.is_unselectable_date(d) && in_month {
                if let Some(col) = p.unselectable_day_foreground.color() {
                    let old = fuu::set_rendering_hints(g);
                    g.set_color(col);
                    let (x1, y1, x2, y2) = (t.x as f32, t.y as f32, (t.x + t.width) as f32, (t.y + t.height) as f32);
                    let lw = flatlaf::util::ui_scale::scale_f(1.0);
                    let points = |p: [f32; 8]| fuu::create_path(&p.map(f64::from));
                    g.fill(&points([x1, y1, x1 + 2.0 * lw, y1, x2 + lw, y2, x2 - lw, y2]));
                    g.fill(&points([x2 - 2.0 * lw, y1, x2, y1, x1 + lw, y2, x1 - lw, y2]));
                    fuu::reset_rendering_hints(g, old);
                }
            }
        }
    }

    fn handle_mouse(&self, v: &JXMonthView, e: &MouseEvent) -> bool {
        let c = v.component;
        if !c.is_enabled() {
            return true;
        }
        match e.kind {
            MouseEventKind::Pressed if e.is_left() => {
                c.request_focus();
                if v.is_traversable() {
                    let m = v.metrics();
                    for i in 0..m.months(c) {
                        let b = m.month_bounds(c, i);
                        for next in [false, true] {
                            let r = m.arrow(c, b, next);
                            if r.contains(e.x, e.y) {
                                v.scroll_months(if next { 1 } else { -1 });
                                return true;
                            }
                        }
                        if v.is_title_link() && m.title_bounds(v, b, add_months(v.first_displayed_day(), i)).contains(e.x, e.y) {
                            let listeners = v.data.zoom.borrow().clone();
                            listeners.iter().for_each(|l| l(v));
                            return true;
                        }
                    }
                }
                let Some(d) = v.day_at(e.x, e.y).filter(|d| !v.is_unselectable_date(*d)) else { return true };
                v.start_adjusting();
                self.dragging.set(true);
                let multiple = v.selection_mode() == SelectionMode::MultipleInterval;
                match v.data.anchor.get() {
                    Some(a) if e.is_shift_down() && v.selection_mode() != SelectionMode::Single => v.set_selection_interval(a, d),
                    _ if multiple && e.is_control_down() => v.add_selection_interval(d, d),
                    _ => v.set_selection_interval(d, d),
                }
            }
            MouseEventKind::Dragged if self.dragging.get() => {
                if let Some(d) = v.day_at(e.x, e.y) {
                    let a = match v.selection_mode() {
                        SelectionMode::Single => d,
                        _ => v.data.anchor.get().unwrap_or(d),
                    };
                    v.set_selection_interval(a, d);
                }
            }
            MouseEventKind::Released if self.dragging.replace(false) => v.commit_selection(),
            _ => {}
        }
        true
    }

    fn handle_key(&self, v: &JXMonthView, e: &KeyEvent) -> bool {
        if e.kind != KeyEventKind::Pressed || !v.component.is_enabled() {
            return false;
        }
        let ks = e.key_stroke();
        let shift = ks.modifiers == flatlaf::ui::event::modifiers::SHIFT;
        if ks.modifiers != 0 && !shift {
            return false;
        }
        let forward = if v.component.is_left_to_right() { 1 } else { -1 };
        let days = match e.key.as_str() {
            "ENTER" if !shift => {
                v.commit_selection();
                return true;
            }
            "ESCAPE" if !shift => {
                v.cancel_selection();
                // allow closing a popup or dialog that contains the month view
                return false;
            }
            "LEFT" | "KP_LEFT" => -forward,
            "RIGHT" | "KP_RIGHT" => forward,
            "UP" | "KP_UP" => -7,
            "DOWN" | "KP_DOWN" => 7,
            _ => return false,
        };
        v.start_adjusting();
        let Some(start) = v.data.lead.get().or(v.selection_date()) else {
            // select today if nothing is selected
            v.set_selection_date(Some(v.today()));
            v.ensure_date_visible(v.today());
            return true;
        };
        // skip unselectable days
        let step = Duration::days(days as i64);
        let mut d = start + step;
        let mut n = 0;
        while v.is_unselectable_date(d) {
            d += step;
            n += 1;
            if n > 366 {
                return true;
            }
        }
        if shift && v.selection_mode() != SelectionMode::Single {
            v.set_selection_interval(v.data.anchor.get().unwrap_or(start), d);
        } else {
            v.set_selection_interval(d, d);
        }
        v.ensure_date_visible(d);
        true
    }
}

impl ComponentUI for FlatMonthViewUI {
    fn install_ui(&self, c: Component) {
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("JXMonthView.background"), true);
        }
        if c.font_prop().is_replaceable() {
            c.set_font_ex(ui_manager::get_font("JXMonthView.font"), true);
        }
        install_opaque(c, true);
        if let Some(v) = JXMonthView::of(c) {
            v.data.props.install();
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            if let Some(bg) = c.background() {
                g.set_color(bg);
                g.fill_rect(0, 0, c.width(), c.height());
            }
        }
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(v) = JXMonthView::of(c) else { return };
        let m = v.metrics();
        for i in 0..m.months(c) {
            let b = m.month_bounds(c, i);
            if g.hit_clip(b.x, b.y, b.width, b.height) {
                self.paint_month(g, &v, &m, b, add_months(v.first_displayed_day(), i));
            }
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let v = JXMonthView::of(c)?;
        let p = v.p();
        Some(fuu::add_insets_dim(v.metrics().size(p.preferred_column_count.get().max(1), p.preferred_row_count.get().max(1)), c.insets()))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn is_mouse_interested(&self, _c: Component) -> bool {
        true
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        let Some(v) = JXMonthView::of(c) else { return false };
        match e {
            Event::Mouse(e) => self.handle_mouse(&v, e),
            Event::Key(e) => self.handle_key(&v, e),
            _ => false,
        }
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("JXMonthView".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        match JXMonthView::of(c) {
            Some(v) => {
                let r = flatlaf::ui::styling::apply_to_fields_or_component(&[&self.s, v.p()], c, key, value);
                v.changed();
                r
            }
            None => flatlaf::ui::styling::unknown(key),
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
