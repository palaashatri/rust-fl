//! Paints the text area (`RSyntaxTextAreaUI`, `SyntaxView`, `TokenPainter` and highlight painters).

use std::any::Any;
use std::ops::Range;

use flatlaf::graphics::{FontMetrics, Graphics2D, Paint};
use flatlaf::swing::scroll;
use flatlaf::swing::text::{self, Row};
use flatlaf::ui::flat::text::FlatTextAreaUI;
use flatlaf::ui::styling::StyleFields;
use flatlaf::ui::{ComponentUI, Event};
use flatlaf::{Color, Component, Dimension, Point, Rectangle, Value};

use crate::syntax::{TokenLine, TokenRef};
use crate::text_area::{CaretStyle, RSyntaxTextArea};
use crate::token as t;

pub struct SyntaxTextAreaUI {
    base: FlatTextAreaUI,
}

impl SyntaxTextAreaUI {
    pub fn new() -> SyntaxTextAreaUI {
        SyntaxTextAreaUI { base: FlatTextAreaUI::new("TextArea") }
    }
}

impl ComponentUI for SyntaxTextAreaUI {
    fn install_ui(&self, c: Component) {
        self.base.install_ui(c);
    }
    fn uninstall_ui(&self, c: Component) {
        self.base.uninstall_ui(c);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        if let Some(a) = RSyntaxTextArea::of(c) {
            paint_background(g, &a);
            g.with_saved(|g| paint_text(g, &a));
            g.with_saved(|g| paint_caret(g, &a));
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.base.minimum_size(c)
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        self.base.maximum_size(c)
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        self.base.baseline(c, w, h)
    }
    fn property_change(&self, c: Component, name: &str, old: &Value, new: &Value) {
        self.base.property_change(c, name, old, new);
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        RSyntaxTextArea::of(c).is_some_and(|a| a.handle_event(e, &|e| self.base.handle_event(c, e)))
    }
    fn tooltip_text(&self, c: Component, x: i32, y: i32) -> Option<String> {
        RSyntaxTextArea::of(c)?.tool_tip_at(Point::new(x, y))
    }
    fn style_type(&self, c: Component) -> Option<String> {
        self.base.style_type(c)
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        self.base.style_fields()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Paints everything that is behind the text.
fn paint_background(g: &mut Graphics2D, a: &RSyntaxTextArea) {
    let visible = scroll::visible_rect(a.component());
    if let Some(bg) = a.background() {
        g.set_color(bg);
        g.fill_rect(0, 0, a.width(), a.height());
    }
    if let Some(image) = a.background_image() {
        g.draw_image_scaled(&image, visible.x as f32, visible.y as f32, visible.width as f32, visible.height as f32);
    }
    let height = a.line_height();
    for h in a.line_highlights() {
        if let Some(y) = a.y_for_line_containing(h.offset()) {
            g.set_color(h.color());
            g.fill_rect(0, y, a.width(), height);
        }
    }
    if a.is_current_line_highlighted() && a.selection_start() == a.selection_end() {
        let color = a.current_line_highlight_color();
        if a.is_current_line_highlight_faded() {
            let color2 = a.background().unwrap_or(Color::WHITE);
            let (x1, x2) = (visible.x as f32, (visible.x + visible.width) as f32);
            g.set_paint(Paint::Gradient { x1, y1: 0.0, color1: color, x2, y2: 0.0, color2 });
        } else {
            g.set_color(color);
        }
        g.fill_rect(visible.x, text::model_to_view(a.component(), a.caret_position()).y, visible.width, height);
    }
    if a.is_margin_line_enabled() {
        g.set_color(a.margin_line_color());
        let x = a.insets().left + a.margin_line_position() * FontMetrics::new(&a.font_or_default()).char_width('m');
        g.fill_rect(x, visible.y, 1, visible.height);
    }
    if let Some((dot, other)) = a.brackets().offsets.get() {
        paint_bracket(g, a, other);
        if a.is_painting_matched_bracket_pair() {
            paint_bracket(g, a, dot);
        }
    }
}

fn paint_bracket(g: &mut Graphics2D, a: &RSyntaxTextArea, offset: usize) {
    let (r, d) = (a.char_rect(offset), a.brackets().growth.get());
    let r = Rectangle::new(r.x - d, r.y - d, r.width + 2 * d, r.height + 2 * d - 1);
    if r.width <= 0 || r.height <= 0 {
        return;
    }
    let (bg, border) = (a.matched_bracket_background(), a.matched_bracket_border_color());
    if a.is_bracket_matching_animated() {
        let (x, y, w, h) = (r.x as f32, r.y as f32, r.width as f32, r.height as f32);
        if let Some(bg) = bg {
            g.set_color(bg);
            g.fill_round_rect(x, y, w, h, 5.0, 5.0);
        }
        g.set_color(border);
        g.draw_round_rect(x, y, w, h, 5.0, 5.0);
    } else {
        if let Some(bg) = bg {
            g.set_color(bg);
            g.fill_rect(r.x, r.y, r.width, r.height);
        }
        g.set_color(border);
        g.draw_rect(r.x, r.y, r.width, r.height);
    }
}

fn paint_text(g: &mut Graphics2D, a: &RSyntaxTextArea) {
    let (l, o) = text::view(a.component());
    let clip = g.clip_bounds().unwrap_or(Rectangle::new(0, 0, a.width(), a.height()));
    let first = l.rows.partition_point(|r| o.y + r.y + r.height < clip.y);
    let selection = a.selection_start()..a.selection_end();
    let caret_row = text::row_index(&l, a.caret_position());
    let (occurrences, mark_all, other) = (a.marked_occurrences(), a.mark_all_highlight_ranges(), a.all_text_highlights());
    let mut line: Option<TokenLine> = None;
    for (i, r) in l.rows.iter().enumerate().skip(first).take_while(|(_, r)| o.y + r.y < clip.y + clip.height) {
        if line.as_ref().is_none_or(|l| l.line != r.line) {
            line = Some(a.token_line(r.line));
        }
        let tokens = line.as_ref().unwrap();
        // highlights
        for h in &occurrences {
            let color = a.mark_occurrences_color();
            for_each_highlight(r, o, h, |r| {
                g.set_color(color);
                g.fill_rect(r.x, r.y, r.width, r.height);
                if a.is_painting_mark_occurrences_border() {
                    g.set_color(color.darker());
                    g.draw_rect(r.x, r.y, r.width - 1, r.height - 1);
                }
            });
        }
        g.set_color(a.mark_all_highlight_color());
        for h in &mark_all {
            for_each_highlight(r, o, h, |r| g.fill_rect(r.x, r.y, r.width, r.height));
        }
        for &(start, end, color, outline) in &other {
            if outline {
                text::paint_outline(g, r, o, start, end, color);
            } else {
                g.set_color(color);
                for_each_highlight(r, o, &(start..end), |r| g.fill_rect(r.x, r.y, r.width, r.height));
            }
        }
        if let Some(color) = a.prop("selectionColor").as_color() {
            g.set_color(color);
            let rounded = a.has_rounded_selection_edges();
            for_each_highlight(r, o, &selection, |r| {
                if rounded && r.width > 1 {
                    g.fill_round_rect(r.x as f32, r.y as f32, r.width as f32, r.height as f32, 8.0, 8.0);
                } else {
                    g.fill_rect(r.x, r.y, r.width, r.height);
                }
            });
        }
        // text
        let selected_line = !selection.is_empty() && tokens.start < selection.end && tokens.end() >= selection.start;
        let row = RowPainter { a, r, x: o.x as f32 + r.x, y: o.y + r.y, paint_backgrounds: selected_line || !a.is_current_line_highlighted() || i != caret_row };
        row.paint(g, tokens, &selection);
        // problems
        for n in a.parser_state().notices.borrow().iter().filter(|n| n.notice.show_in_editor) {
            if let Some((start, end)) = n.range(a) {
                g.set_color(n.notice.color());
                for_each_highlight(r, o, &(start..end), |r| paint_squiggle(g, r));
            }
        }
        // line below collapsed folds
        if r.last && a.fold_manager().fold_for_line(r.line).is_some_and(|f| f.is_collapsed()) {
            g.set_color(a.gutter().map_or(Color::GRAY, |g| g.fold_indicator_foreground()));
            g.fill_rect(o.x, o.y + r.y + r.height - 1, a.width() - o.x, 1);
        }
    }
}

/// Invokes a function for each rectangle that is covered by a range of the text in a row.
fn for_each_highlight(r: &Row, o: Point, range: &Range<usize>, mut f: impl FnMut(Rectangle)) {
    if range.is_empty() || range.start > r.end || range.end <= r.start || range.start == r.end && r.start != r.end {
        return;
    }
    let (start, end) = (range.start.max(r.start), range.end.min(r.end));
    if start == end {
        return f(Rectangle::new(o.x + r.x_of(start) as i32, o.y + r.y, 1, r.height));
    }
    r.for_each_range(start, end, |x1, x2| f(Rectangle::new(o.x + x1 as i32, o.y + r.y, x2 as i32 - x1 as i32, r.height)));
}

fn paint_squiggle(g: &mut Graphics2D, r: Rectangle) {
    const AMOUNT: i32 = 2;
    let (mut x, mut y, mut delta) = (r.x, r.y + r.height - AMOUNT, -AMOUNT);
    while x < r.x + r.width {
        g.draw_line(x, y, x + AMOUNT, y + delta);
        y += delta;
        delta = -delta;
        x += AMOUNT;
    }
}

/// Paints the text of a row.
struct RowPainter<'a> {
    a: &'a RSyntaxTextArea,
    r: &'a Row,
    x: f32,
    y: i32,
    paint_backgrounds: bool,
}

impl RowPainter<'_> {
    fn paint(&self, g: &mut Graphics2D, tokens: &TokenLine, selection: &Range<usize>) {
        let r = self.r;
        for k in tokens.iter().filter(|k| k.offset() < r.end && k.end_offset() > r.start) {
            let (start, end) = (k.offset().max(r.start), k.end_offset().min(r.end));
            let mut from = start;
            while from < end {
                let selected = selection.contains(&from);
                let cut = if selected { selection.end } else if from < selection.start { selection.start } else { end };
                let to = if selection.is_empty() { end } else { cut.min(end) };
                self.paint_token(g, &k, from..to, selected);
                from = to;
            }
            if self.a.is_token_underlined(&k) {
                g.set_color(self.a.foreground_for_token(&k));
                let y = self.y + r.ascent + 1;
                r.for_each_range(start, end, |x1, x2| {
                    let o = self.x - r.x;
                    g.draw_line((o + x1) as i32, y, (o + x2) as i32, y);
                });
            }
            if start == r.start && self.a.is_painting_tab_lines() {
                self.paint_tab_lines(g, &k, start, end);
            }
        }
        if r.last && self.a.are_eol_markers_visible() {
            g.set_color(self.a.foreground_for_token_type(t::WHITESPACE));
            g.set_font(&self.a.font_for_token_type(t::WHITESPACE));
            g.draw_string("\u{b6}", (self.x + r.width).floor(), (self.y + r.ascent) as f32);
        }
    }

    /// Paints a part of a token.
    fn paint_token(&self, g: &mut Graphics2D, k: &TokenRef, range: Range<usize>, selected: bool) {
        let (a, r) = (self.a, self.r);
        let font = a.font_for_token_type(k.token_type);
        let fm = FontMetrics::new(&font);
        let baseline = self.y + r.ascent;
        if let Some(bg) = a.background_for_token(k).filter(|_| !selected && self.paint_backgrounds) {
            g.set_color(bg);
            let o = self.x - r.x;
            r.for_each_range(range.start, range.end, |x1, x2| g.fill_rect((o + x1) as i32, baseline - fm.ascent(), (x2 - x1) as i32, fm.height()));
            if let Some((_, b)) = a.brackets().offsets.get().filter(|b| k.len() == 1 && b.1 == k.offset()) {
                paint_bracket(g, a, b);
            }
        }
        let selected_color = a.prop("selectedTextColor").as_color().filter(|_| selected && a.is_using_selected_text_color());
        let color = selected_color.unwrap_or_else(|| a.foreground_for_token(k));
        g.set_color(color);
        g.set_font(&font);
        let whitespace_visible = a.is_whitespace_visible();
        for sp in r.spans.iter().filter(|sp| sp.start < range.end && sp.end > range.start) {
            let (mut from, end) = (range.start.max(sp.start), range.end.min(sp.end));
            let char_at = |o: usize| k.text()[o - k.offset()];
            let is_space = |c: char| c == '\t' || whitespace_visible && c == ' ';
            while from < end {
                let c = char_at(from);
                if is_space(c) {
                    let (x1, x2) = sp.x_range(from, from + 1);
                    if whitespace_visible {
                        paint_whitespace(g, c, self.x + x1, self.x + x2, baseline - fm.ascent(), fm.height());
                    }
                    from += 1;
                    continue;
                }
                let to = (from..end).find(|o| is_space(char_at(*o))).unwrap_or(end);
                let s: String = (from..to).map(char_at).collect();
                g.draw_string_directed(&s, (self.x + sp.x_range(from, to).0).floor(), baseline as f32, r.bidi.map(|_| sp.rtl));
                from = to;
            }
        }
    }

    /// Paints dotted lines at the tab positions of the indentation.
    fn paint_tab_lines(&self, g: &mut Graphics2D, k: &TokenRef, start: usize, end: usize) {
        let (a, r) = (self.a, self.r);
        let mut end = end;
        if k.token_type != t::WHITESPACE {
            let count = k.text().iter().take_while(|c| matches!(c, ' ' | '\t')).count();
            if count < 2 {
                return;
            }
            end = start + count.min(end - start);
        }
        let fm = FontMetrics::new(&a.font_for_token_type(k.token_type));
        let tab_width = fm.char_width(' ') * a.tab_size() as i32;
        let mut y = self.y + r.ascent - fm.ascent();
        y += y & 1;
        let x0 = self.x as i32;
        let end_x = (self.x + r.x_of(end) - r.x) as i32 + i32::from(k.next().is_none());
        if tab_width <= 0 {
            return;
        }
        g.set_color(a.tab_line_color());
        for x in (x0 + tab_width..end_x).step_by(tab_width as usize) {
            for y in (y..y + a.line_height()).step_by(2) {
                g.fill_rect(x, y, 1, 1);
            }
        }
    }
}

/// Paints a dot for a space and an arrow for a tab.
fn paint_whitespace(g: &mut Graphics2D, c: char, x1: f32, x2: f32, y: i32, height: i32) {
    if c == ' ' {
        return g.fill_rect(((x1 + x2) / 2.0) as i32, (y as f32 + height as f32 / 2.0) as i32, 1, 1);
    }
    let (x1, x2, quarter) = (x1 as i32, x2 as i32, height / 2 / 2);
    let y = y + height / 2;
    g.draw_line(x1, y, x2, y);
    g.draw_line(x2, y, x2 - 4, y - quarter);
    g.draw_line(x2, y, x2 - 4, y + quarter);
}

fn paint_caret(g: &mut Graphics2D, a: &RSyntaxTextArea) {
    let c = a.component();
    let Some(offset) = text::painted_caret_offset(c, false) else { return };
    let Some(color) = a.prop("caretColor").as_color().or(a.foreground()) else { return };
    let (p, r) = (text::model_to_view(c, offset), a.char_rect(offset));
    let (x, height) = (p.x, r.height - 2);
    g.set_color(color);
    match a.caret_style(a.text_mode()) {
        CaretStyle::VerticalLine => g.fill_rect(x, r.y + 1, 1, height + 1),
        CaretStyle::ThickVerticalLine => g.fill_rect(x, r.y + 1, 2, height + 1),
        CaretStyle::BlockBorder => g.draw_rect(r.x, r.y, r.width - 1, height),
        CaretStyle::Underline => g.fill_rect(r.x, r.y + height, r.width, 1),
        CaretStyle::Block => {
            g.fill_rect(r.x, r.y, r.width, height);
            // the Java version inverts the colors of the char
            let line = a.token_line(a.line_of_offset(offset));
            if let Some(k) = line.token_at(offset) {
                let bg = a.background().unwrap_or(Color::WHITE);
                let invert = |f: u32| Color::from_rgb_u32((f ^ color.rgb_u32() ^ bg.rgb_u32()) & 0xffffff);
                g.set_color(invert(a.foreground_for_token(&k).rgb_u32()));
                g.set_font(&a.font_for_token_type(k.token_type));
                g.clip_rect_i(r.x, r.y, r.width, height);
                let s = k.text()[offset - k.offset()].to_string();
                if s != "\t" {
                    g.draw_string(&s, r.x as f32, (r.y + a.max_ascent()) as f32);
                }
            }
        }
    }
}
