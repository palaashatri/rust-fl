//! Shows markers for the caret, problems and search results of the whole text (replacement for `ErrorStrip` of RSyntaxTextArea).

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::graphics::Graphics2D;
use flatlaf::ui::component::{Cursor, Kind};
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::util::color_functions::mix;
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui, Color, Component, Dimension};

use flatlaf::swing::scroll::visible_rect;
use crate::syntax_text_area::{line_height, FlatSyntaxTextArea, ParserNotice};

const WIDTH: i32 = 14;
const MARKER_HEIGHT: i32 = 5;

#[derive(Clone)]
pub struct ErrorStrip {
    pub component: Component,
    caret_marker_color: Rc<Cell<Option<Color>>>,
}

struct Marker {
    line: usize,
    offset: usize,
    color: Color,
    tooltip: Option<String>,
}

impl ErrorStrip {
    pub fn new(text_area: &FlatSyntaxTextArea) -> ErrorStrip {
        let c = Component::new(Kind::Panel);
        let caret_marker_color: Rc<Cell<Option<Color>>> = Rc::default();
        c.set_size_filter(|_, _, _| Dimension::new(scale(WIDTH), scale(WIDTH)));

        let t = text_area.component();
        let text_area_of = move || Some(t).filter(|t| t.is_alive()).and_then(FlatSyntaxTextArea::of);
        let color = caret_marker_color.clone();
        c.set_painter(move |g, c| {
            if let Some(t) = text_area_of() {
                paint(g, c, &t, color.get());
            }
        });
        let repaint = move || {
            if c.is_alive() {
                c.repaint();
            }
        };
        text_area.on_selection(move |_| repaint());
        text_area.on_text_change(move |_| repaint());
        text_area.on_marks_changed(repaint);

        // go to location of marker
        ui::add_event_handler(
            c,
            Rc::new(move |c, e| {
                let Event::Mouse(m) = e else { return false };
                let Some(t) = text_area_of() else { return false };
                let marker = markers(&t).into_iter().find(|m2| {
                    let y = y_of_line(&t, m2.line);
                    m.y >= y && m.y < y + scale(MARKER_HEIGHT)
                });
                match m.kind {
                    MouseEventKind::Moved => {
                        c.set_cursor(if marker.is_some() { Cursor::Hand } else { Cursor::Default });
                        c.set_tooltip_text(marker.and_then(|m| m.tooltip).as_deref());
                    }
                    MouseEventKind::Clicked => {
                        if let Some(marker) = marker {
                            t.select_and_possibly_center(marker.offset..marker.offset);
                            t.request_focus();
                        }
                    }
                    _ => return false,
                }
                true
            }),
        );
        ErrorStrip { component: c, caret_marker_color }
    }

    pub fn update_theme(&self) {
        self.caret_marker_color.set(ui_manager::get_color("FlatThemeEditorPane.errorstrip.caretMarkerColor"));
        self.component.repaint();
    }
}

fn markers(t: &FlatSyntaxTextArea) -> Vec<Marker> {
    let mut markers = Vec::new();
    let mut add = |ranges: Vec<Range<usize>>, color: Option<Color>, name: &str| {
        let Some(color) = color else { return };
        for r in ranges {
            let tooltip = Some(format!("{name}: {}", t.text_range(r.clone())));
            markers.push(Marker { line: t.line_of_offset(r.start), offset: r.start, color, tooltip });
        }
    };
    add(t.occurrences(), t.mark_occurrences_color(), "Occurrence of");
    add(t.mark_all_ranges(), t.mark_all_color(), "Search result");
    markers.extend(t.notices().into_iter().map(|n| Marker {
        line: t.line_of_offset(n.range.start),
        offset: n.range.start,
        color: ParserNotice::COLOR,
        tooltip: Some(n.message.to_string()),
    }));
    markers
}

/// If all lines are visible, markers are painted beside the lines.
fn y_of_line(t: &FlatSyntaxTextArea, line: usize) -> i32 {
    let height = visible_rect(t.component()).height;
    let visible_lines = (height / line_height(t.component())).max(1) as usize;
    (height as f32 * line as f32 / t.line_starts().len().max(visible_lines) as f32).round() as i32
}

fn paint(g: &mut Graphics2D, c: Component, t: &FlatSyntaxTextArea, caret_color: Option<Color>) {
    if let Some(bg) = c.background() {
        g.set_color(bg);
        g.fill_rect(0, 0, c.width(), c.height());
    }
    for m in markers(t) {
        let (x, y) = (scale(2), y_of_line(t, m.line));
        let (w, h) = (c.width() - scale(4), scale(MARKER_HEIGHT));
        g.set_color(m.color);
        g.fill_rect(x, y, w, h);
        g.set_color(mix(Color::WHITE, m.color, 0.8));
        g.fill_rect(x + 1, y + 1, w - 2, h - 2);
    }
    if let Some(color) = caret_color {
        g.set_color(color);
        g.fill_rect(0, y_of_line(t, t.line_of_offset(t.caret_position())), c.width(), 2);
    }
}
