//! Shows markers for problems, marked words and the caret beside a text area (`ErrorStrip`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::graphics::Graphics2D;
use flatlaf::swing::scroll;
use flatlaf::ui;
use flatlaf::ui::component::{Cursor, Kind};
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::util::ui_scale::scale;
use flatlaf::{Color, Component, Dimension, Rectangle};

use crate::messages::{message, message_with};
use crate::parser::{Level, ParserNotice};
use crate::search::select_and_possibly_center;
use crate::text_area::{RSyntaxTextArea, MARKED_OCCURRENCES_CHANGED_PROPERTY, MARK_ALL_OCCURRENCES_CHANGED_PROPERTY, MARK_OCCURRENCES_PROPERTY, PARSER_NOTICES_PROPERTY};

const WIDTH: i32 = 14;
const MARKER_HEIGHT: i32 = 5;

type ToolTipProvider = Rc<dyn Fn(&[ParserNotice]) -> String>;

/// Notices of one line.
#[derive(Clone)]
struct Marker {
    line: usize,
    notices: Vec<ParserNotice>,
    has_occurrence: bool,
}

pub struct ErrorStripData {
    text_area: Component,
    showing_marked_occurrences: Cell<bool>,
    showing_mark_all: Cell<bool>,
    following_caret: Cell<bool>,
    caret_marker_color: Cell<Option<Color>>,
    level_threshold: Cell<Level>,
    tool_tip_provider: RefCell<ToolTipProvider>,
    markers: RefCell<Option<Rc<[Marker]>>>,
}

flatlaf::component_type! {
    /// A narrow component that shows markers for problems, marked words and the caret of the whole text.
    /// Add it beside the scroll pane of the text area.
    ErrorStrip, ErrorStripData
}

/// Messages of all notices.
pub fn default_tool_tip(notices: &[ParserNotice]) -> String {
    match notices {
        [n] => n.message.clone(),
        _ => {
            let list: String = notices.iter().map(|n| format!("&nbsp;&nbsp;&nbsp;- {}<br>", n.message)).collect();
            format!("<html>{}<br>{list}", message("MultipleMarkers"))
        }
    }
}

impl ErrorStrip {
    pub fn new(area: &RSyntaxTextArea) -> ErrorStrip {
        let c = Component::new(Kind::Panel);
        let strip = ErrorStrip::attach(
            c,
            ErrorStripData {
                text_area: area.component(),
                showing_marked_occurrences: Cell::new(true),
                showing_mark_all: Cell::new(true),
                following_caret: Cell::new(true),
                caret_marker_color: Cell::new(None),
                level_threshold: Cell::new(Level::Warning),
                tool_tip_provider: RefCell::new(Rc::new(default_tool_tip)),
                markers: RefCell::default(),
            },
        );
        c.set_size_filter(|c, _, d| match ErrorStrip::of(c).and_then(|s| s.text_area()) {
            Some(a) => Dimension::new(scale(WIDTH), a.preferred_size().height),
            None => d,
        });
        c.set_painter(|g, c| {
            if let Some(s) = ErrorStrip::of(c) {
                s.paint_strip(g);
            }
        });
        c.set_tooltip_provider(|c, p| ErrorStrip::of(c)?.tool_tip_at(p.y));
        ui::add_event_handler(
            c,
            Rc::new(|c, e| {
                let (Event::Mouse(m), Some(s)) = (e, ErrorStrip::of(c)) else { return false };
                match m.kind {
                    MouseEventKind::Moved => c.set_cursor(if s.marker_at(m.y).is_some() { Cursor::Hand } else { Cursor::Default }),
                    MouseEventKind::Clicked if m.is_left() => s.go_to(m.y),
                    _ => return false,
                }
                true
            }),
        );
        let changed = move |c2: bool| {
            if let Some(s) = c.is_alive().then(|| ErrorStrip::of(c)).flatten() {
                if c2 {
                    s.data.markers.take();
                }
                s.repaint();
            }
        };
        area.on_selection(move |_| changed(false));
        area.on_text_change(move |_| changed(true));
        area.add_property_listener(Rc::new(move |_, name, _, _| {
            if [PARSER_NOTICES_PROPERTY, MARK_OCCURRENCES_PROPERTY, MARKED_OCCURRENCES_CHANGED_PROPERTY, MARK_ALL_OCCURRENCES_CHANGED_PROPERTY].contains(&name) {
                changed(true);
            }
        }));
        strip
    }
    fn text_area(&self) -> Option<RSyntaxTextArea> {
        Some(self.data.text_area).filter(|a| a.is_alive()).and_then(RSyntaxTextArea::of)
    }

    pub fn is_showing_marked_occurrences(&self) -> bool {
        self.data.showing_marked_occurrences.get()
    }
    pub fn set_showing_marked_occurrences(&self, show: bool) {
        self.data.showing_marked_occurrences.set(show);
        self.refresh();
    }
    /// Whether search results are shown.
    pub fn is_showing_mark_all(&self) -> bool {
        self.data.showing_mark_all.get()
    }
    pub fn set_showing_mark_all(&self, show: bool) {
        self.data.showing_mark_all.set(show);
        self.refresh();
    }
    pub fn is_following_caret(&self) -> bool {
        self.data.following_caret.get()
    }
    pub fn set_following_caret(&self, follow: bool) {
        self.data.following_caret.set(follow);
        self.repaint();
    }
    /// The default is black, or the color of the caret for dark themes.
    pub fn caret_marker_color(&self) -> Color {
        self.data.caret_marker_color.get().unwrap_or_else(|| {
            let foreground = self.foreground().unwrap_or(Color::BLACK);
            let is_light = foreground.red() > 0xa0 && foreground.green() > 0xa0 && foreground.blue() > 0xa0;
            self.text_area().filter(|_| is_light).and_then(|a| a.prop("caretColor").as_color()).unwrap_or(Color::BLACK)
        })
    }
    pub fn set_caret_marker_color(&self, color: Option<Color>) {
        self.data.caret_marker_color.set(color);
        self.repaint();
    }
    /// Notices are shown if they are at least as bad. The default is [`Level::Warning`].
    pub fn level_threshold(&self) -> Level {
        self.data.level_threshold.get()
    }
    pub fn set_level_threshold(&self, level: Level) {
        self.data.level_threshold.set(level);
        self.refresh();
    }
    /// Sets a function for the tooltips of markers. The default is [`default_tool_tip`].
    pub fn set_marker_tool_tip_provider(&self, f: impl Fn(&[ParserNotice]) -> String + 'static) {
        *self.data.tool_tip_provider.borrow_mut() = Rc::new(f);
    }

    fn refresh(&self) {
        self.data.markers.take();
        self.repaint();
    }
    fn markers(&self) -> Rc<[Marker]> {
        if let Some(m) = &*self.data.markers.borrow() {
            return m.clone();
        }
        let mut markers: Vec<Marker> = Vec::new();
        if let Some(a) = self.text_area() {
            let mut add = |notice: ParserNotice, is_occurrence: bool| {
                let line = notice.line;
                let i = markers.iter().position(|m| m.line == line).unwrap_or_else(|| {
                    markers.push(Marker { line, notices: Vec::new(), has_occurrence: false });
                    markers.len() - 1
                });
                let m = &mut markers[i];
                if !(is_occurrence && m.has_occurrence) {
                    m.notices.push(notice);
                    m.has_occurrence |= is_occurrence;
                }
            };
            for n in a.parser_notices() {
                if n.level <= self.level_threshold() || n.is_task {
                    add(n, false);
                }
            }
            let mut add_ranges = |ranges: Vec<std::ops::Range<usize>>, color: Color| {
                for r in ranges {
                    let text = message_with("OccurrenceOf", &a.doc().text_range(r.start, r.end));
                    let notice = ParserNotice::with_range(&text, a.line_of_offset(r.start), r.start, r.len());
                    add(ParserNotice { level: Level::Info, color: Some(color), ..notice }, true);
                }
            };
            if self.is_showing_marked_occurrences() && a.is_marking_occurrences() {
                add_ranges(a.marked_occurrences(), a.mark_occurrences_color());
            }
            if self.is_showing_mark_all() {
                add_ranges(a.mark_all_highlight_ranges(), a.mark_all_highlight_color());
            }
        }
        let markers: Rc<[Marker]> = markers.into();
        *self.data.markers.borrow_mut() = Some(markers.clone());
        markers
    }

    /// Height of the visible text and the number of lines that this component represents.
    fn heights(&self, a: &RSyntaxTextArea) -> (i32, usize) {
        let height = scroll::visible_rect(a.component()).height;
        (height, a.line_count().max((height / a.line_height().max(1)) as usize).max(1))
    }
    fn line_to_y(&self, a: &RSyntaxTextArea, line: usize) -> i32 {
        let (height, lines) = self.heights(a);
        ((height - 1) as f32 * line as f32 / lines as f32).round() as i32
    }
    fn y_to_line(&self, a: &RSyntaxTextArea, y: i32) -> Option<usize> {
        let (height, lines) = self.heights(a);
        (0..height).contains(&y).then(|| ((lines - 1) as f32 * y as f32 / height as f32).round() as usize)
    }
    fn marker_bounds(&self, a: &RSyntaxTextArea, m: &Marker) -> Rectangle {
        Rectangle::new(scale(2), self.line_to_y(a, m.line), self.width() - scale(4), scale(MARKER_HEIGHT))
    }
    fn marker_at(&self, y: i32) -> Option<Marker> {
        let a = self.text_area()?;
        self.markers().iter().find(|m| (0..scale(MARKER_HEIGHT)).contains(&(y - self.line_to_y(&a, m.line)))).cloned()
    }
    fn tool_tip_at(&self, y: i32) -> Option<String> {
        match self.marker_at(y) {
            Some(m) => {
                let provider = self.data.tool_tip_provider.borrow().clone();
                Some(provider(&m.notices))
            }
            None => self.y_to_line(&self.text_area()?, y).map(|l| message_with("Line", &(l + 1).to_string())),
        }
    }
    /// Selects the text of a marker or goes to the line at a location.
    fn go_to(&self, y: i32) {
        let Some(a) = self.text_area() else { return };
        if let Some(m) = self.marker_at(y) {
            // the location is only up to date for the notices of the last run of the parser
            let len = a.doc().len();
            match m.notices[0].range {
                Some((offset, l)) => select_and_possibly_center(&a, offset.min(len)..(offset + l).min(len), true),
                None => {
                    let offset = a.line_range(m.line.min(a.line_count() - 1)).start;
                    a.fold_manager().ensure_offset_not_in_closed_fold(offset);
                    a.set_caret_position(offset);
                }
            }
        } else if let Some(line) = self.y_to_line(&a, y).filter(|l| *l < a.line_count()) {
            let offset = a.line_range(line).start;
            a.set_caret_position(offset);
            select_and_possibly_center(&a, offset..offset, false);
        }
    }

    fn paint_strip(&self, g: &mut Graphics2D) {
        if let Some(bg) = self.background().filter(|_| self.is_opaque()) {
            g.set_color(bg);
            g.fill_rect(0, 0, self.width(), self.height());
        }
        let Some(a) = self.text_area() else { return };
        for m in self.markers().iter() {
            let r = self.marker_bounds(&a, m);
            let border = m.notices.iter().min_by_key(|n| n.level).map_or(Color::DARK_GRAY, |n| n.color());
            let brighter = |i: i32| (i + ((255 - i) as f32 * 0.8) as i32) as u8;
            g.set_color(border);
            g.fill_rect(r.x, r.y, r.width, r.height);
            g.set_color(Color::rgb(brighter(border.red()), brighter(border.green()), brighter(border.blue())));
            g.fill_rect(r.x + 1, r.y + 1, r.width - 2, r.height - 2);
        }
        if self.is_following_caret() {
            g.set_color(self.caret_marker_color());
            g.fill_rect(0, self.line_to_y(&a, a.caret_line_number()), self.width(), 2);
        }
    }
}
