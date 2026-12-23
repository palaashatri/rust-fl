//! Line numbers (replacement for `Gutter` of RSyntaxTextArea).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::graphics::{FontMetrics, Graphics2D};
use flatlaf::swing::text;
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui, Color, Component, Dimension, Font};

use crate::syntax_text_area::FlatSyntaxTextArea;

const MIN_DIGITS: usize = 2;

#[derive(Default)]
struct GutterStyle {
    background: Option<Color>,
    border_color: Option<Color>,
    line_number_color: Option<Color>,
    font: Option<Font>,
}

/// Shows line numbers. Used as row header of a scroll pane.
#[derive(Clone)]
pub struct Gutter {
    pub component: Component,
    style: Rc<RefCell<GutterStyle>>,
}

fn width(font: &Font, line_count: usize) -> i32 {
    let digits = line_count.to_string().len().max(MIN_DIGITS) as i32;
    digits * FontMetrics::new(font).char_width('0') + scale(8)
}

impl Gutter {
    pub fn new(text_area: &FlatSyntaxTextArea) -> Gutter {
        let c = Component::new(Kind::Panel);
        let style: Rc<RefCell<GutterStyle>> = Rc::default();
        let t = text_area.component();
        let s = style.clone();
        c.set_size_filter(move |_, _, d| match (&s.borrow().font, FlatSyntaxTextArea::of(t).filter(|t| t.is_alive())) {
            (Some(font), Some(t)) => Dimension::new(width(font, t.line_starts().len()), t.preferred_size().height),
            _ => d,
        });
        let s = style.clone();
        c.set_painter(move |g, c| {
            if let Some(t) = Some(t).filter(|t| t.is_alive()).and_then(FlatSyntaxTextArea::of) {
                paint(g, c, &t, &s.borrow());
            }
        });

        // update size if number of lines has changed
        let line_count = Cell::new(0);
        text_area.on_text_change(move |t| {
            let count = t.document().map_or(0, |d| d.line_count());
            if line_count.replace(count) != count && c.is_alive() {
                c.revalidate();
                c.repaint();
            }
        });

        // select lines
        let anchor = Cell::new(0);
        ui::add_event_handler(
            c,
            Rc::new(move |_, e| {
                let Event::Mouse(m) = e else { return false };
                let Some(t) = FlatSyntaxTextArea::of(t).filter(|_| m.is_left()) else { return false };
                let line = t.line_of_offset(text::view_to_model(t.component(), 0, m.y));
                match m.kind {
                    MouseEventKind::Pressed => {
                        anchor.set(line);
                        t.request_focus();
                        t.set_caret_position(t.line_range(line).start);
                    }
                    MouseEventKind::Dragged => {
                        let (first, last) = (anchor.get().min(line), anchor.get().max(line));
                        let (start, end) = (t.line_range(first).start, t.line_range(last).end);
                        if line < anchor.get() {
                            t.select(end, start);
                        } else {
                            t.select(start, end);
                        }
                    }
                    _ => return false,
                }
                true
            }),
        );
        Gutter { component: c, style }
    }

    pub fn update_theme(&self, font: &Font) {
        let color = |key: &str| ui_manager::get_color(&format!("FlatThemeEditorPane.gutter.{key}"));
        *self.style.borrow_mut() = GutterStyle {
            background: color("background"),
            border_color: color("borderColor"),
            line_number_color: color("lineNumberColor"),
            font: Some(font.clone()),
        };
        self.component.revalidate();
        self.component.repaint();
    }
}

fn paint(g: &mut Graphics2D, c: Component, t: &FlatSyntaxTextArea, style: &GutterStyle) {
    let (w, h) = (c.width(), c.height());
    if let Some(bg) = style.background {
        g.set_color(bg);
        g.fill_rect(0, 0, w, h);
    }
    if let Some(color) = style.border_color {
        g.set_color(color);
        g.fill_rect(w - 1, 0, 1, h);
    }

    let Some(font) = &style.font else { return };
    let clip = g.clip_bounds().unwrap_or(c.local_bounds());
    let fm = FontMetrics::new(font);
    g.set_font(font);
    g.set_color(style.line_number_color.unwrap_or(Color::GRAY));
    let (layout, o) = text::view(t.component());
    for (i, r) in layout.rows.iter().enumerate() {
        let y = o.y + r.y;
        if y + r.height >= clip.y && y <= clip.y + clip.height {
            let s = (i + 1).to_string();
            g.draw_string_i(&s, w - 1 - scale(4) - fm.string_width(&s), y + r.ascent);
        }
    }
}
