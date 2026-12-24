//! Text components (`JTextComponent`, `JTextField`, `JTextArea`, ... and the
//! behavior of `BasicTextUI`, `DefaultCaret`, `FlatCaret` and `DefaultEditorKit`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::clipboard;
use super::constants::*;
use super::html::HtmlView;
use super::document::{Align, CharStyle, Document, DocumentEvent, ListMarker, ParagraphKind, ParagraphStyle};
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::text::{is_complex_char, Bidi};
use crate::graphics::{FontMetrics, Graphics2D};
use crate::laf::client_properties::*;
use crate::laf::input_maps::lookup_action;
use crate::style_fields;
use crate::ui::component::{Component, Cursor, Kind, ListenerKind};
use crate::ui::event::{Event, FocusEvent, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use crate::ui::flat_ui_utils as fuu;
use crate::ui::timer::Timer;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets, Point, Rectangle};
use crate::util::ui_scale::{scale, scale_f};

style_fields! {
    /// Properties of text components.
    pub struct TextProps {
        "editable" editable: bool = true,
        "dragEnabled" drag_enabled: bool = false,
        "columns" columns: i32 = 0,
        "rows" rows: i32 = 0,
        "horizontalAlignment" horizontal_alignment: i32 = LEADING,
        "lineWrap" line_wrap: bool = false,
        "wrapStyleWord" wrap_style_word: bool = false,
        "tabSize" tab_size: i32 = 8,
        "margin" margin: Option<Insets> = None,
        "caretColor" caret_color: Option<crate::defaults::value::UIColor> = None,
        "selectionColor" selection_color: Option<crate::defaults::value::UIColor> = None,
        "selectedTextColor" selected_text_color: Option<crate::defaults::value::UIColor> = None,
        "disabledTextColor" disabled_text_color: Option<crate::defaults::value::UIColor> = None,
        "echoChar" echo_char: i32 = 0,
        "focusAccelerator" focus_accelerator: i32 = 0,
        "contentType" content_type: Option<String> = None,
    }
}

/// Converts between values and text of formatted text fields (`JFormattedTextField.AbstractFormatter`).
pub trait Formatter {
    fn string_to_value(&self, s: &str) -> Option<Value>;
    fn value_to_string(&self, v: &Value) -> String;
    /// Whether the text may be typed (e.g. only digits).
    fn accepts(&self, _text: &str) -> bool {
        true
    }
    /// Whether the user may change the text to this text.
    fn accepts_change(&self, _text: &str) -> bool {
        true
    }
    /// Whether typed characters replace existing characters (`DefaultFormatter.setOverwriteMode()`).
    fn is_overwrite_mode(&self) -> bool {
        false
    }
    /// Whether the value is set after each edit if the text is valid (`DefaultFormatter.setCommitsOnValidEdit()`).
    fn commits_on_valid_edit(&self) -> bool {
        false
    }
}

/// Formatter that accepts any text.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultFormatter;

impl Formatter for DefaultFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        Some(Value::str(s))
    }
    fn value_to_string(&self, v: &Value) -> String {
        crate::swing::renderer::value_text(v)
    }
}

/// What a formatted text field does when it loses the focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FocusLostBehavior {
    Commit,
    #[default]
    CommitOrRevert,
    Revert,
    Persist,
}

/// Part of a line with the same font, for [`LineStyler`].
#[derive(Clone)]
pub struct StyledRun {
    /// number of chars
    pub len: usize,
    pub font: Font,
    /// used if the text is painted by [`paint_text`]
    pub style: Option<Rc<CharStyle>>,
}

/// Determines fonts and visibility of the lines of a text area, e.g. for syntax highlighting and code folding.
/// The metrics are the same for all lines.
pub trait LineStyler {
    /// Must be changed if the text has to be laid out again although neither the text nor the font of the component was changed.
    fn version(&self) -> u64;
    /// Height and ascent of lines.
    fn line_metrics(&self) -> (i32, i32);
    /// Distance of tab stops.
    fn tab_width(&self) -> f32;
    /// Whether a line is not shown. The first line is always shown.
    fn is_line_hidden(&self, _line: usize) -> bool {
        false
    }
    /// Fonts of a line. The positions of its chars are not measured again as long as this returns the same `Rc`,
    /// which must be a different one if the text of the line was changed.
    fn runs(&self, line: usize, text: &[char]) -> Rc<[StyledRun]>;
    /// Changes the location that the caret is moved to; `None` to not move it.
    fn filter_dot(&self, dot: usize, _old: usize) -> Option<usize> {
        Some(dot)
    }
}

/// Char positions of the runs of a line.
struct MeasuredLine {
    /// keeps the address used as key
    runs: Rc<[StyledRun]>,
    positions: Vec<f32>,
    rtl: Option<Bidi>,
    ltr: bool,
    tab_width: f32,
    scale: f32,
}

/// Model of text components: document, caret and view state.
pub struct TextState {
    doc: RefCell<Rc<Document>>,
    doc_listener: Cell<u64>,
    dot: Cell<usize>,
    mark: Cell<usize>,
    caret_visible: Cell<bool>,
    selection_visible: Cell<bool>,
    /// key, whether only the outline is painted, and ranges
    highlights: RefCell<Vec<(String, bool, Vec<(usize, usize, crate::Color)>)>>,
    blink_on: Cell<bool>,
    blink_timer: Timer,
    magic_x: Cell<Option<i32>>,
    /// horizontal scroll offset of text fields
    scroll_x: Cell<i32>,
    layout: RefCell<Option<(LayoutKey, Rc<TextLayout>)>>,
    styler: RefCell<Option<Rc<dyn LineStyler>>>,
    measured: RefCell<HashMap<*const StyledRun, MeasuredLine>>,
    // FlatCaret
    was_focused: Cell<bool>,
    was_focus_temporary_lost: Cell<bool>,
    mouse_pressed: Cell<bool>,
    word_selection: Cell<bool>,
    line_selection: Cell<bool>,
    drag_selection: Cell<(usize, usize)>,
    /// offset where text would be dropped
    drop: Cell<Option<usize>>,
    /// Style for text typed next (`StyledEditorKit.getInputAttributes()`).
    input_style: RefCell<Option<CharStyle>>,
    /// text of an input method that is not yet committed
    composed: RefCell<Option<Composed>>,
    /// whether the document is changed by the input method
    composing: Cell<bool>,
    // JFormattedTextField
    formatter: RefCell<Option<Rc<dyn Formatter>>>,
    value: RefCell<Value>,
    edited: Cell<bool>,
    pub focus_lost_behavior: Cell<FocusLostBehavior>,
}

/// Text in the document that an input method has not yet committed.
#[derive(Clone, Debug, PartialEq)]
struct Composed {
    start: usize,
    end: usize,
    /// part that is currently converted
    active: std::ops::Range<usize>,
}

#[derive(Clone, PartialEq)]
struct LayoutKey {
    version: u64,
    styler_version: u64,
    width: i32,
    font: Font,
    /// scale factor of the screen
    scale: f32,
    wrap: Wrap,
    tab_size: i32,
    echo: i32,
    ltr: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wrap {
    None,
    Char,
    Word,
    /// paragraphs of styled documents
    Styled,
}

/// Part of a row with the same style.
pub struct Span {
    pub start: usize,
    pub end: usize,
    /// x position of each char boundary, relative to row; descending for right-to-left text
    pub positions: Vec<f32>,
    pub font: Font,
    pub style: Option<Rc<CharStyle>>,
    /// whether the text runs from right to left
    pub rtl: bool,
}

impl Span {
    /// Left and right x position of a part of the text, relative to row.
    pub fn x_range(&self, start: usize, end: usize) -> (f32, f32) {
        let (a, b) = (self.positions[start - self.start], self.positions[end - self.start]);
        (a.min(b), a.max(b))
    }
}

/// A visual row of text.
pub struct Row {
    /// index of the line (paragraph)
    pub line: usize,
    pub start: usize,
    /// end offset without line break
    pub end: usize,
    pub x: f32,
    pub y: i32,
    pub width: f32,
    pub height: i32,
    pub ascent: i32,
    /// parts of the row in visual order
    pub spans: Vec<Span>,
    /// base direction if the row contains bidirectional text (`true` for right-to-left)
    pub bidi: Option<bool>,
    /// whether this is the last row of a line (paragraph)
    pub last: bool,
}

/// Laid out text.
pub struct TextLayout {
    pub rows: Vec<Row>,
    pub width: f32,
    pub height: i32,
}

impl Row {
    /// Left and right side of a char.
    pub fn char_range(&self, offset: usize) -> (f32, f32) {
        let mut r = None;
        self.for_each_range(offset, offset + 1, |x1, x2| r = r.or(Some((x1, x2))));
        r.unwrap_or((self.x, self.x))
    }
    /// Invokes a function with the left and right side of each part of a range. There are several parts if the row contains right-to-left text.
    pub fn for_each_range(&self, start: usize, end: usize, mut f: impl FnMut(f32, f32)) {
        let mut last: Option<(f32, f32)> = None;
        for sp in self.spans.iter().filter(|sp| sp.start < end && sp.end > start) {
            let (x1, x2) = sp.x_range(start.max(sp.start), end.min(sp.end));
            match &mut last {
                Some(l) if (l.1 - self.x - x1).abs() < 0.01 => l.1 = self.x + x2,
                _ => {
                    if let Some((a, b)) = last.replace((self.x + x1, self.x + x2)) {
                        f(a, b);
                    }
                }
            }
        }
        if let Some((a, b)) = last {
            f(a, b);
        }
    }
    /// x position of an offset
    pub fn x_of(&self, offset: usize) -> f32 {
        if let Some(rtl) = self.bidi {
            let span = self.spans.iter().find(|s| (s.start..s.end).contains(&offset));
            return self.x + span.map_or(if rtl { 0.0 } else { self.width }, |s| s.positions[offset - s.start]);
        }
        for s in &self.spans {
            if offset < s.end || (offset == s.end && offset == self.end) {
                return self.x + s.positions[offset.saturating_sub(s.start).min(s.positions.len() - 1)];
            }
        }
        self.x + self.spans.last().and_then(|s| s.positions.last().copied()).unwrap_or(0.0)
    }
    /// Offset at a x position.
    pub fn offset_at(&self, x: f32) -> usize {
        let x = x - self.x;
        if let Some(rtl) = self.bidi {
            for s in &self.spans {
                for i in s.start..s.end {
                    let (x1, x2) = s.x_range(i, i + 1);
                    if x >= x1 && x < x2 {
                        return if (x < (x1 + x2) / 2.0) != s.rtl { i } else { i + 1 };
                    }
                }
            }
            return if (x < 0.0) != rtl { self.start } else { self.end };
        }
        for s in &self.spans {
            for i in 0..s.end - s.start {
                if x < (s.positions[i] + s.positions[i + 1]) / 2.0 {
                    return s.start + i;
                }
            }
        }
        self.end
    }
}

/// Reorders the spans of a row, which starts at `row` in the line that starts at `line`.
fn reorder_spans(spans: Vec<Span>, bidi: &Bidi, line: usize, row: std::ops::Range<usize>) -> Vec<Span> {
    let mut v = Vec::new();
    let mut x = 0.0;
    for run in bidi.visual_runs(row.start - line..row.end - line) {
        let (start, end) = (line + run.start, line + run.end);
        let mut parts: Vec<&Span> = spans.iter().filter(|s| s.start < end && s.end > start).collect();
        if run.rtl {
            parts.reverse();
        }
        for s in parts {
            let (a, b) = (s.start.max(start), s.end.min(end));
            let p = &s.positions[a - s.start..=b - s.start];
            let (first, last) = (p[0], p[p.len() - 1]);
            let positions = p.iter().map(|p| if run.rtl { x + last - p } else { x + p - first }).collect();
            v.push(Span { start: a, end: b, positions, font: s.font.clone(), style: s.style.clone(), rtl: run.rtl });
            x += last - first;
        }
    }
    v
}

/// Appends char positions of `chars`, expanding tabs.
fn measure(fm: &FontMetrics, chars: &[char], x0: f32, tab_width: f32, out: &mut Vec<f32>) {
    let mut x = x0;
    out.push(x);
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\t' {
            x = ((x / tab_width).floor() + 1.0) * tab_width;
            out.push(x);
            i += 1;
            continue;
        }
        let e = chars[i..].iter().position(|c| *c == '\t').map(|p| p + i).unwrap_or(chars.len());
        let s: String = chars[i..e].iter().collect();
        for p in &fm.char_positions(&s)[1..] {
            out.push(x + p);
        }
        x = *out.last().unwrap();
        i = e;
    }
}

/// `WrappedPlainView.calculateBreakPosition()`; positions are the char boundaries of the line.
/// White space at which text may be wrapped (like `Character.isWhitespace()`, no-break spaces are excluded).
fn is_break_space(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}')
}

/// Width of the longest word (including white space after it, except the last one) of text that is not wrapped.
fn longest_word_width(l: &TextLayout, chars: &[char]) -> f32 {
    let mut max = 0f32;
    for r in &l.rows {
        let mut widths = vec![0f32; r.end - r.start];
        for s in &r.spans {
            for i in s.start..s.end {
                widths[i - r.start] = (s.positions[i + 1 - s.start] - s.positions[i - s.start]).abs();
            }
        }
        let mut width = 0f32;
        for (i, w) in widths.into_iter().enumerate() {
            let c = chars[r.start + i];
            if !is_break_space(c) && i > 0 && is_break_space(chars[r.start + i - 1]) {
                width = 0.0;
            }
            width += w;
            if !is_break_space(c) || chars.get(r.start + i + 1).is_some_and(|c| *c != '\n' && is_break_space(*c)) {
                max = max.max(width);
            }
        }
    }
    max
}

fn break_position(chars: &[char], pos: &[f32], from: usize, width: f32, word: bool) -> usize {
    let n = chars.len();
    let x0 = pos[from];
    let mut i = from;
    while i < n && pos[i + 1] - x0 <= width {
        i += 1;
    }
    if i >= n {
        return n;
    }
    if word {
        for k in (from..=i).rev() {
            if is_break_space(chars[k]) {
                return k + 1;
            }
        }
    }
    i.max(from + 1)
}

fn layout_text(c: Component, doc: &Document, key: &LayoutKey) -> TextLayout {
    if key.wrap == Wrap::Styled {
        return layout_styled(c, doc, key);
    }
    let fm = FontMetrics::new(&key.font);
    // complex text uses glyph metrics that are not rounded
    let (h, a) = if key.ltr && !doc.with_chars(|t| t.iter().any(|c| is_complex_char(*c))) { (fm.height(), fm.ascent()) } else { ((fm.ascent_f() + fm.descent_f()) as i32, fm.ascent_f() as i32) };
    let tab = (key.tab_size.max(1) * fm.char_width('m')) as f32;
    let wrap_width = if key.wrap == Wrap::None { f32::MAX } else { key.width as f32 };
    let echo = char::from_u32(key.echo as u32).filter(|c| *c != '\0');
    let mut rows = Vec::new();
    let mut y = 0;
    let mut max_w = 0f32;
    doc.with_chars(|text| {
        let mut start = 0;
        let mut line_index = 0;
        loop {
            let end = text[start..].iter().position(|c| *c == '\n').map(|p| p + start).unwrap_or(text.len());
            let line = &text[start..end];
            let mut pos = Vec::with_capacity(line.len() + 1);
            match echo {
                Some(e) => {
                    let w = fm.char_width(e) as f32;
                    pos.extend((0..=line.len()).map(|i| i as f32 * w));
                }
                None => measure(&fm, line, 0.0, tab, &mut pos),
            }
            let bidi = if echo.is_none() { Bidi::new(line, Some(!key.ltr)) } else { None };
            let mut from = 0;
            loop {
                let to = if wrap_width == f32::MAX { line.len() } else { break_position(line, &pos, from, wrap_width, key.wrap == Wrap::Word) };
                let x0 = pos[from];
                let positions: Vec<f32> = pos[from..=to].iter().map(|p| p - x0).collect();
                let w = *positions.last().unwrap();
                max_w = max_w.max(w);
                let mut spans = vec![Span { start: start + from, end: start + to, positions, font: key.font.clone(), style: None, rtl: false }];
                if let Some(b) = &bidi {
                    spans = reorder_spans(spans, b, start, start + from..start + to);
                }
                rows.push(Row {
                    line: line_index,
                    start: start + from,
                    end: start + to,
                    x: 0.0,
                    y,
                    width: w,
                    height: h,
                    ascent: a,
                    spans,
                    bidi: bidi.as_ref().map(|b| b.is_base_rtl()),
                    last: to >= line.len(),
                });
                y += h;
                from = to;
                if from >= line.len() {
                    break;
                }
            }
            if end >= text.len() {
                break;
            }
            start = end + 1;
            line_index += 1;
        }
    });
    TextLayout { rows, width: max_w, height: y }
}

/// Lays out lines with fonts from a styler.
fn layout_lines(styler: &dyn LineStyler, doc: &Document, key: &LayoutKey, measured: &RefCell<HashMap<*const StyledRun, MeasuredLine>>) -> TextLayout {
    let (h, a) = styler.line_metrics();
    let tab_width = styler.tab_width().max(1.0);
    let wrap_width = if key.wrap == Wrap::None { f32::MAX } else { key.width as f32 };
    let mut old = measured.take();
    let mut new = HashMap::with_capacity(old.len());
    let mut rows = Vec::new();
    let mut y = 0;
    let mut max_w = 0f32;
    doc.with_chars(|text| {
        let mut start = 0;
        for (line, chars) in text.split(|c| *c == '\n').enumerate() {
            let line_start = start;
            start += chars.len() + 1;
            if line > 0 && styler.is_line_hidden(line) {
                continue;
            }
            let runs = styler.runs(line, chars);
            let valid = |m: &MeasuredLine| m.positions.len() == chars.len() + 1 && m.ltr == key.ltr && m.tab_width == tab_width && m.scale == key.scale;
            let m = old.remove(&runs.as_ptr()).filter(|m| !m.runs.is_empty() && valid(m)).unwrap_or_else(|| {
                let mut positions = Vec::with_capacity(chars.len() + 1);
                positions.push(0.0);
                let mut from = 0;
                for run in runs.iter() {
                    let to = (from + run.len).min(chars.len());
                    let x = positions.pop().unwrap();
                    measure(&FontMetrics::new(&run.font), &chars[from..to], x, tab_width, &mut positions);
                    from = to;
                }
                if from < chars.len() {
                    let x = positions.pop().unwrap();
                    measure(&FontMetrics::new(&key.font), &chars[from..], x, tab_width, &mut positions);
                }
                MeasuredLine { runs: runs.clone(), positions, rtl: Bidi::new(chars, Some(!key.ltr)), ltr: key.ltr, tab_width, scale: key.scale }
            });
            let pos = &m.positions;
            let mut from = 0;
            loop {
                let to = if wrap_width == f32::MAX { chars.len() } else { break_position(chars, pos, from, wrap_width, key.wrap == Wrap::Word) };
                let x0 = pos[from];
                let width = pos[to] - x0;
                max_w = max_w.max(width);
                let mut spans = Vec::new();
                let mut run_start = 0;
                let rest = StyledRun { len: usize::MAX, font: key.font.clone(), style: None };
                for run in m.runs.iter().chain([&rest]) {
                    let (sa, sb) = (run_start.max(from), run_start.saturating_add(run.len).min(to));
                    if sa < sb || (spans.is_empty() && run_start >= to) {
                        let sb = sb.max(sa.min(to));
                        let sa = sa.min(sb);
                        spans.push(Span {
                            start: line_start + sa,
                            end: line_start + sb,
                            positions: pos[sa..=sb].iter().map(|p| p - x0).collect(),
                            font: run.font.clone(),
                            style: run.style.clone(),
                            rtl: false,
                        });
                    }
                    run_start = run_start.saturating_add(run.len);
                    if run_start >= to && !spans.is_empty() {
                        break;
                    }
                }
                if let Some(b) = &m.rtl {
                    spans = reorder_spans(spans, b, line_start, line_start + from..line_start + to);
                }
                rows.push(Row {
                    line,
                    start: line_start + from,
                    end: line_start + to,
                    x: 0.0,
                    y,
                    width,
                    height: h,
                    ascent: a,
                    spans,
                    bidi: m.rtl.as_ref().map(|b| b.is_base_rtl()),
                    last: to >= chars.len(),
                });
                y += h;
                from = to;
                if from >= chars.len() {
                    break;
                }
            }
            if !m.runs.is_empty() {
                new.insert(m.runs.as_ptr(), m);
            }
        }
    });
    *measured.borrow_mut() = new;
    TextLayout { rows, width: max_w, height: y }
}

struct Piece {
    start: usize,
    end: usize,
    style: Rc<CharStyle>,
    font: Font,
    fm: FontMetrics,
    size: Option<Dimension>,
}

/// Height above and below the baseline (`GlyphView.getPreferredSpan()` and `getAlignment()`).
fn span_extent(fm: &FontMetrics, st: &CharStyle) -> (i32, i32) {
    let (h, d, a) = (fm.height(), fm.descent(), fm.ascent());
    if st.superscript {
        (h + h / 3, 0)
    } else if st.subscript {
        (h - (d + a / 2), d + a / 2)
    } else {
        (h - d, d)
    }
}

fn layout_styled(_c: Component, doc: &Document, key: &LayoutKey) -> TextLayout {
    let mut rows: Vec<Row> = Vec::new();
    let mut y = 0f32;
    let mut max_w = 0f32;
    let mut start = 0;
    let mut line = 0;
    let base_fm = FontMetrics::new(&key.font);
    loop {
        let end = doc.line_at(start).1;
        let ps: ParagraphStyle = doc.paragraph_style(start);
        let special = (ps.kind != ParagraphKind::Normal).then(|| {
            let font = ps.kind.font(&key.font);
            (FontMetrics::new(&font), font)
        });
        let (base_fm, base_font) = special.as_ref().map_or((&base_fm, &key.font), |(m, f)| (m, f));
        let pieces: Vec<Piece> = doc
            .style_runs(start, end)
            .into_iter()
            .map(|(a, b, st)| {
                let font = st.font(base_font);
                let size = match (&st.icon, st.component) {
                    (Some(i), _) => Some(Dimension::new(i.icon_width(), i.icon_height())),
                    (_, Some(c)) => Some(c.preferred_size()),
                    _ => None,
                };
                Piece { start: a, end: b, fm: FontMetrics::new(&font), font, style: Rc::new(st), size }
            })
            .collect();
        // char positions of whole paragraph
        let chars: Vec<char> = doc.with_chars(|t| t[start..end].to_vec());
        let mut pos = vec![0f32];
        for p in &pieces {
            let x = *pos.last().unwrap();
            match p.size {
                Some(d) => pos.extend((1..=p.end - p.start).map(|i| x + d.width as f32 * i as f32)),
                None => {
                    let mut v = Vec::new();
                    measure(&p.fm, &chars[p.start - start..p.end - start], x, 72.0, &mut v);
                    pos.extend(&v[1..]);
                }
            }
        }
        let bidi = Bidi::new(&chars, Some(!key.ltr));
        y += ps.space_above;
        let mut from = 0;
        let mut first = true;
        loop {
            let indent = ps.left_indent + if first { ps.first_line_indent } else { 0.0 };
            let avail = if key.width == i32::MAX { f32::MAX } else { (key.width as f32 - indent - ps.right_indent).max(1.0) };
            let to = if avail == f32::MAX { chars.len() } else { break_position(&chars, &pos, from, avail, true) };
            let (a, b) = (start + from, start + to);
            let x0 = pos[from];
            let (mut asc, mut desc) = (0, 0);
            let mut spans = Vec::new();
            for p in &pieces {
                let (sa, sb) = (p.start.max(a), p.end.min(b));
                if sa >= sb {
                    continue;
                }
                match p.size {
                    Some(d) => asc = asc.max(d.height),
                    None => {
                        let (a, d) = span_extent(&p.fm, &p.style);
                        asc = asc.max(a);
                        desc = desc.max(d);
                    }
                }
                spans.push(Span {
                    start: sa,
                    end: sb,
                    positions: pos[sa - start..=sb - start].iter().map(|p| p - x0).collect(),
                    font: p.font.clone(),
                    style: Some(p.style.clone()),
                    rtl: false,
                });
            }
            if let Some(bi) = &bidi {
                spans = reorder_spans(spans, bi, start, a..b);
            }
            if asc + desc == 0 {
                asc = base_fm.height() - base_fm.descent();
                desc = base_fm.descent();
            }
            // trailing white space does not count for alignment
            let mut vis = to;
            while vis > from && chars[vis - 1].is_whitespace() {
                vis -= 1;
            }
            let w = pos[to] - x0;
            let vis_w = pos[vis] - x0;
            let x = indent
                + if avail == f32::MAX {
                    0.0
                } else {
                    match ps.align {
                        Align::Left => 0.0,
                        Align::Center => (avail - vis_w) / 2.0,
                        Align::Right => avail - vis_w,
                    }
                };
            max_w = max_w.max(indent + w + ps.right_indent);
            rows.push(Row { line, start: a, end: b, x, y: y as i32, width: w, height: asc + desc, ascent: asc, spans, bidi: bidi.as_ref().map(|b| b.is_base_rtl()), last: to >= chars.len() });
            y += (asc + desc) as f32;
            from = to;
            first = false;
            if from >= chars.len() {
                break;
            }
        }
        y += ps.space_below;
        if end >= doc.len() {
            break;
        }
        start = end + 1;
        line += 1;
    }
    TextLayout { rows, width: max_w, height: y.ceil() as i32 }
}

//---- words ----

#[derive(PartialEq, Clone, Copy)]
enum CharClass {
    Word,
    Space,
    Newline,
    Other,
}

fn class(c: char) -> CharClass {
    if c == '\n' {
        CharClass::Newline
    } else if c.is_whitespace() {
        CharClass::Space
    } else if c.is_alphanumeric() || c == '_' {
        CharClass::Word
    } else {
        CharClass::Other
    }
}

/// Start and end of the word at the offset (like `java.text.BreakIterator`).
pub fn word_at(t: &[char], offset: usize) -> (usize, usize) {
    if t.is_empty() {
        return (0, 0);
    }
    if offset >= t.len() && t.last() == Some(&'\n') {
        return (t.len(), t.len());
    }
    let o = offset.min(t.len() - 1);
    let same = |i: usize| -> bool {
        let cl = class(t[o]);
        if class(t[i]) == cl {
            return cl != CharClass::Other && cl != CharClass::Newline || i == o;
        }
        // letters and digits joined by ' or .
        cl == CharClass::Word && (t[i] == '\'' || t[i] == '.') && i > 0 && i + 1 < t.len() && class(t[i - 1]) == CharClass::Word && class(t[i + 1]) == CharClass::Word
    };
    let mut s = o;
    // a line separator belongs to the spaces before it
    if class(t[o]) == CharClass::Newline && o > 0 && class(t[o - 1]) == CharClass::Space {
        return (word_at(t, o - 1).0, o + 1);
    }
    while s > 0 && same(s - 1) {
        s -= 1;
    }
    let mut e = o + 1;
    while e < t.len() && same(e) {
        e += 1;
    }
    if class(t[o]) == CharClass::Space && t.get(e) == Some(&'\n') {
        e += 1;
    }
    (s, e)
}

/// Start and end of the paragraph (without line separator) at the offset.
fn paragraph_at(t: &[char], offset: usize) -> (usize, usize) {
    let o = offset.min(t.len());
    let newline = |c: &char| *c == '\n';
    (t[..o].iter().rposition(newline).map_or(0, |i| i + 1), t[o..].iter().position(newline).map_or(t.len(), |i| o + i))
}
fn is_blank(c: char) -> bool {
    matches!(class(c), CharClass::Space | CharClass::Newline)
}

/// Start of the next word (`DefaultEditorKit.nextWordAction`). At the last word of a paragraph, this is the end
/// of the paragraph; at the end of a paragraph, this is the first word in one of the following paragraphs.
pub fn next_word(t: &[char], offset: usize) -> usize {
    let (_, end) = paragraph_at(t, offset);
    let (mut o, limit) = if offset < end { (word_at(t, offset).1.min(end), end) } else { (offset.min(t.len()), t.len()) };
    while o < limit && is_blank(t[o]) {
        o += 1;
    }
    o
}

/// Start of the previous word (`DefaultEditorKit.previousWordAction`). At the first word of a paragraph,
/// this is the end of the previous paragraph that contains a word.
pub fn previous_word(t: &[char], offset: usize) -> usize {
    let last_word = |a: usize, b: usize| t[a..b].iter().rposition(|c| !is_blank(*c)).map(|i| a + i);
    let o = offset.min(t.len());
    let (mut start, _) = paragraph_at(t, o);
    if let Some(i) = last_word(start, o) {
        return word_at(t, i).0;
    }
    while start > 0 {
        let end = start - 1;
        start = paragraph_at(t, end).0;
        if last_word(start, end).is_some() {
            return end;
        }
    }
    0
}

/// Range that is removed by `DefaultEditorKit.deletePrevWordAction`.
fn previous_word_range(t: &[char], offset: usize) -> (usize, usize) {
    let (start, _) = paragraph_at(t, offset);
    (if offset == start { offset.saturating_sub(1) } else { previous_word(t, offset).max(start) }, offset)
}
/// Range that is removed by `DefaultEditorKit.deleteNextWordAction`.
fn next_word_range(t: &[char], offset: usize) -> (usize, usize) {
    (offset, if offset == paragraph_at(t, offset).1 { (offset + 1).min(t.len()) } else { next_word(t, offset) })
}

/// Default caret width.
pub fn caret_width(c: Component) -> i32 {
    c.client_property("caretWidth").as_int().unwrap_or_else(|| ui_manager::get_int_or("Caret.width", 1)).max(1)
}

impl TextState {
    fn new(c: Component, doc: Rc<Document>) -> Rc<TextState> {
        let s = Rc::new(TextState {
            doc: RefCell::new(doc),
            doc_listener: Cell::new(0),
            dot: Cell::new(0),
            mark: Cell::new(0),
            caret_visible: Cell::new(false),
            selection_visible: Cell::new(false),
            highlights: RefCell::default(),
            blink_on: Cell::new(true),
            blink_timer: Timer::new(),
            magic_x: Cell::new(None),
            scroll_x: Cell::new(0),
            layout: RefCell::new(None),
            styler: RefCell::new(None),
            measured: RefCell::default(),
            was_focused: Cell::new(false),
            was_focus_temporary_lost: Cell::new(false),
            mouse_pressed: Cell::new(false),
            word_selection: Cell::new(false),
            line_selection: Cell::new(false),
            drag_selection: Cell::new((0, 0)),
            drop: Cell::new(None),
            input_style: RefCell::default(),
            composed: RefCell::default(),
            composing: Cell::new(false),
            formatter: RefCell::new(None),
            value: RefCell::new(Value::Null),
            edited: Cell::new(false),
            focus_lost_behavior: Cell::new(FocusLostBehavior::default()),
        });
        s.listen(c);
        s
    }
    fn listen(&self, c: Component) {
        let id = self.doc.borrow().add_listener(Rc::new(move |e| {
            if c.is_alive() {
                document_changed(c, e);
            }
        }));
        self.doc_listener.set(id);
    }
}

/// Creates the model of a text component.
pub(crate) fn init(c: Component) {
    let doc = match c.kind() {
        Kind::TextPane => Document::styled(),
        _ => Document::plain(""),
    };
    if c.kind().is_text_field() {
        doc.set_single_line(true);
    }
    c.set_model(TextState::new(c, Rc::new(doc)));
    c.set_cursor(Cursor::Text);
}

fn state(c: Component) -> Option<Rc<TextState>> {
    c.model::<TextState>()
}

fn document_changed(c: Component, e: &DocumentEvent) {
    let Some(s) = state(c) else { return };
    if !s.composing.get() {
        // the application has changed the text
        s.composed.take();
    }
    let adjust = |o: usize| {
        if o < e.offset {
            o
        } else {
            // positions in removed text and at the offset move behind the inserted text
            o.max(e.offset + e.removed) - e.removed + e.inserted
        }
    };
    let old = (s.dot.get(), s.mark.get());
    let (dot, mark) = (adjust(old.0), adjust(old.1));
    s.dot.set(dot);
    s.mark.set(mark);
    s.magic_x.set(None);
    s.edited.set(true);
    c.fire_property_change("text", &Value::Null, &Value::Null);
    c.revalidate();
    c.repaint();
    scroll_caret_to_visible(c);
    if e.removed > 0 || e.inserted > 0 {
        c.fire(ListenerKind::Change);
    }
    if old != (dot, mark) && c.is_alive() {
        c.fire(ListenerKind::Selection);
    }
}

fn wrap_mode(c: Component) -> Wrap {
    match c.kind() {
        Kind::TextPane => Wrap::Styled,
        Kind::EditorPane => {
            if c.document().is_some_and(|d| d.is_styled()) {
                Wrap::Styled
            } else {
                Wrap::Char
            }
        }
        Kind::TextArea if c.prop_bool("lineWrap") => {
            if c.prop_bool("wrapStyleWord") {
                Wrap::Word
            } else {
                Wrap::Char
            }
        }
        _ => Wrap::None,
    }
}

/// Bounds of the text without insets (`BasicTextUI.getVisibleEditorRect()`).
pub fn editor_rect(c: Component) -> Rectangle {
    if let Some(r) = c.ui().and_then(|ui| ui.text_editor_rect(c)) {
        return r;
    }
    basic_editor_rect(c)
}
pub fn basic_editor_rect(c: Component) -> Rectangle {
    let i = c.insets();
    Rectangle::new(i.left, i.top, (c.width() - i.width() - caret_width(c)).max(0), (c.height() - i.height()).max(0))
}

/// Lays out the text for the given width (cached).
pub fn text_layout(c: Component, width: i32) -> Rc<TextLayout> {
    let Some(s) = state(c) else { return Rc::new(TextLayout { rows: Vec::new(), width: 0.0, height: 0 }) };
    let doc = s.doc.borrow().clone();
    let wrap = wrap_mode(c);
    let styler = s.styler.borrow().clone();
    let key = LayoutKey {
        version: doc.version(),
        styler_version: styler.as_ref().map_or(0, |s| s.version()),
        width: if wrap == Wrap::None { 0 } else { width },
        font: c.font_or_default(),
        scale: crate::graphics::device_scale(),
        wrap,
        tab_size: c.prop_int("tabSize"),
        echo: if c.kind() == Kind::PasswordField { c.prop_int("echoChar") } else { 0 },
        ltr: c.is_left_to_right(),
    };
    if let Some((k, l)) = &*s.layout.borrow() {
        if *k == key {
            return l.clone();
        }
    }
    let l = Rc::new(match styler {
        Some(st) if wrap != Wrap::Styled => layout_lines(&*st, &doc, &key, &s.measured),
        _ => layout_text(c, &doc, &key),
    });
    *s.layout.borrow_mut() = Some((key, l.clone()));
    l
}

/// Layout and position of the text in the component.
pub fn view(c: Component) -> (Rc<TextLayout>, Point) {
    let r = editor_rect(c);
    let l = text_layout(c, r.width);
    if !c.kind().is_text_field() {
        return (l, Point::new(r.x, r.y));
    }
    // FieldView.adjustAllocation()
    let y = r.y + (r.height - l.height) / 2;
    let w = l.width as i32;
    let x = if w < r.width {
        let slop = r.width - 1 - w;
        let ltr = c.is_left_to_right();
        match c.prop_int("horizontalAlignment") {
            CENTER => r.x + slop / 2,
            RIGHT => r.x + slop,
            LEADING if !ltr => r.x + slop,
            TRAILING if ltr => r.x + slop,
            _ => r.x,
        }
    } else {
        let max = w.max(r.width);
        let ext = max.min(r.width - 1);
        let v = state(c).map(|s| s.scroll_x.get()).unwrap_or(0);
        r.x - v.min(max - ext).max(0)
    };
    (l, Point::new(x, y))
}

/// Index of the row that contains an offset; for offsets in hidden lines, the row before them.
pub fn row_index(l: &TextLayout, offset: usize) -> usize {
    let i = l.rows.partition_point(|r| r.start <= offset);
    i.saturating_sub(1)
}

/// Location of an offset (`modelToView()`), with width 0.
pub fn model_to_view(c: Component, offset: usize) -> Rectangle {
    let (l, o) = view(c);
    let Some(r) = l.rows.get(row_index(&l, offset)) else { return Rectangle::new(o.x, o.y, 0, 0) };
    Rectangle::new(o.x + r.x_of(offset) as i32, o.y + r.y, 0, r.height)
}

/// Offset at a location (`viewToModel()`).
pub fn view_to_model(c: Component, x: i32, y: i32) -> usize {
    let (l, o) = view(c);
    let y = y - o.y;
    if l.rows.is_empty() {
        return 0;
    }
    if c.kind().is_text_field() {
        return l.rows[0].offset_at((x - o.x) as f32);
    }
    if y < 0 {
        return if l.rows.len() == 1 || y >= -l.rows[0].height { l.rows[0].offset_at((x - o.x) as f32) } else { 0 };
    }
    let i = l.rows.partition_point(|r| r.y <= y).saturating_sub(1);
    let r = &l.rows[i];
    if i == l.rows.len() - 1 && y >= r.y + r.height {
        return if l.rows.len() == 1 { r.offset_at((x - o.x) as f32) } else { r.end };
    }
    let off = r.offset_at((x - o.x) as f32);
    // end of a wrapped row belongs to next row
    if off == r.end && !r.last && r.end > r.start {
        r.end - 1
    } else {
        off
    }
}

/// Initial width of text that is wrapped at characters or words.
const WRAP_CHAR_WIDTH: i32 = 100;

/// Preferred size of the text plus insets (`BasicTextUI.getPreferredSize()`).
pub fn basic_preferred_size(c: Component) -> Dimension {
    if let Some(v) = html_view(c) {
        return html_preferred_size(c, &v);
    }
    let i = c.insets();
    let wrap = wrap_mode(c);
    let (w, h) = (c.width(), c.height());
    let caret_margin = caret_width(c);
    let sized = w > i.width() + caret_margin && h > i.height();
    let vw = w - i.width() - caret_margin;
    let l = text_layout(c, if sized { vw } else { i32::MAX });
    let mut tw = l.width.ceil() as i32;
    if matches!(wrap, Wrap::Char | Wrap::Word) {
        tw = if sized { vw } else { WRAP_CHAR_WIDTH };
    }
    Dimension::new(tw + i.width() + caret_margin, l.height + i.height())
}

/// Minimum size (`BasicTextUI.getMinimumSize()`).
pub fn basic_minimum_size(c: Component) -> Dimension {
    if let Some(v) = html_view(c) {
        return Dimension::new(v.minimum_width + c.insets().width(), html_preferred_size(c, &v).height);
    }
    let d = basic_preferred_size(c);
    if c.kind().is_text_field() {
        if c.is_left_to_right() {
            return Dimension::new(c.insets().width() + caret_width(c), d.height);
        }
    } else if wrap_mode(c) == Wrap::Styled {
        let l = text_layout(c, i32::MAX);
        let w = c.document().map_or(0.0, |doc| doc.with_chars(|chars| longest_word_width(&l, chars))).ceil() as i32;
        return Dimension::new(w + c.insets().width() + caret_width(c), d.height);
    }
    d
}

/// Applies the number of columns and rows to the preferred size.
pub fn columns_rows_size(c: Component, d: Dimension) -> Dimension {
    let (cols, rows) = (c.prop_int("columns"), c.prop_int("rows"));
    let i = c.insets();
    let fm = c.font_metrics();
    let mut d = d;
    if cols > 0 {
        let w = cols * fm.char_width('m') + i.width();
        d.width = if c.kind().is_text_field() { w } else { d.width.max(w) };
    }
    if rows > 0 && c.kind() == Kind::TextArea {
        d.height = d.height.max(rows * fm.height() + i.height());
    }
    d
}

/// Baseline of the first row.
pub fn baseline(c: Component, w: i32, h: i32) -> i32 {
    if matches!(c.kind(), Kind::EditorPane | Kind::TextPane) {
        return -1;
    }
    let i = c.insets();
    let l = text_layout(c, (w - i.width()).max(1));
    let Some(r) = l.rows.first() else { return -1 };
    if c.kind().is_text_field() {
        let eh = h - i.height();
        i.top + (eh - l.height) / 2 + r.ascent
    } else {
        i.top + r.ascent
    }
}

//---- HTML ----

/// View of editor and text panes whose property `contentType` is `text/html`.
/// Such panes display HTML text, but do not support selecting and editing it.
pub fn html_view(c: Component) -> Option<Rc<HtmlView>> {
    if !matches!(c.kind(), Kind::EditorPane | Kind::TextPane) || !c.prop_str("contentType").is_some_and(|t| t.starts_with("text/html")) {
        return None;
    }
    c.font().map(|f| HtmlView::of_document(&c.text(), &f))
}

/// Preferred size of HTML text, which depends on the width of the component.
fn html_preferred_size(c: Component, v: &HtmlView) -> Dimension {
    let i = c.insets();
    let w = c.width() - i.width();
    if w > 0 && w < v.width {
        let w = w.max(v.minimum_width);
        return Dimension::new(w + i.width(), v.height_for_width(w) + i.height());
    }
    Dimension::new(v.width + i.width(), v.height + i.height())
}

//---- painting ----

/// Paints a border around a part of the text in a row, or a line if it is empty.
pub fn paint_outline(g: &mut Graphics2D, r: &Row, o: Point, from: usize, to: usize, color: crate::Color) {
    if from > r.end || to < r.start || from == r.end && from > r.start && !r.last && from != to {
        return;
    }
    let (a, b) = (from.max(r.start), to.min(r.end));
    g.set_color(color);
    if a == b {
        let x = o.x + r.x_of(a) as i32;
        return g.fill_rect(x, o.y + r.y, 1, r.height);
    }
    r.for_each_range(a, b, |x1, x2| g.draw_rect(o.x + x1 as i32, o.y + r.y, x2 as i32 - x1 as i32 - 1, r.height - 1));
}

/// Paints selection, text and caret (`BasicTextUI.paintSafely()`).
pub fn paint_text(g: &mut Graphics2D, c: Component) {
    let Some(s) = state(c) else { return };
    let Some(p) = c.props::<TextProps>() else { return };
    if let Some(v) = html_view(c) {
        let i = c.insets();
        let r = Rectangle::new(i.left, i.top, c.width() - i.width(), c.height() - i.height());
        let fg = if c.is_enabled() { c.foreground() } else { p.disabled_text_color.color() };
        return v.paint(g, r, fg.unwrap_or(crate::Color::BLACK), c.is_enabled());
    }
    let er = editor_rect(c);
    if er.width <= 0 || er.height <= 0 {
        return;
    }
    g.save();
    // text fields clip to the editor bounds
    let (l, o) = view(c);
    if c.kind().is_text_field() {
        g.clip_rect_i(er.x, er.y, er.width, er.height);
    }
    let clip = g.clip_bounds();
    let enabled = c.is_enabled();
    let fg = if enabled { c.foreground() } else { p.disabled_text_color.color().or(c.foreground()) };
    let sel_visible = s.selection_visible.get();
    let (ss, se) = if sel_visible { (s.dot.get().min(s.mark.get()), s.dot.get().max(s.mark.get())) } else { (0, 0) };
    let sel_fg = if enabled { p.selected_text_color.color().or(fg) } else { fg };
    let sel_bg = p.selection_color.color();
    let echo = if c.kind() == Kind::PasswordField { char::from_u32(p.echo_char.get() as u32).filter(|c| *c != '\0') } else { None };
    let doc = s.doc.borrow().clone();
    let highlights = c.all_text_highlights();

    for r in &l.rows {
        let ry = o.y + r.y;
        if let Some(cb) = clip {
            if ry + r.height < cb.y || ry > cb.y + cb.height {
                continue;
            }
        }
        // backgrounds of styled text
        for sp in &r.spans {
            if let Some(bg) = sp.style.as_ref().and_then(|s| s.background) {
                let (x1, x2) = sp.x_range(sp.start, sp.end);
                let (x1, x2) = (o.x as f32 + r.x + x1, o.x as f32 + r.x + x2);
                g.set_color(bg);
                let (a, d) = span_extent(&FontMetrics::new(&sp.font), sp.style.as_ref().unwrap());
                g.fill_rect(x1 as i32, ry + r.ascent - a, (x2 - x1).ceil() as i32, a + d);
            }
        }
        // highlights and selection
        for (from, to, color, outline) in highlights.iter().copied().chain(sel_bg.map(|c| (ss, se, c, false))) {
            if outline {
                paint_outline(g, r, o, from, to, color);
                continue;
            }
            let (a, b) = (from.max(r.start), to.min(r.end));
            if from < to && a <= b && from <= r.end && to > r.start {
                g.set_color(color);
                if r.bidi.is_some() {
                    for sp in &r.spans {
                        if sp.start < b && sp.end > a {
                            let (x1, x2) = sp.x_range(sp.start.max(a), sp.end.min(b));
                            let (x1, x2) = ((r.x + x1) as i32, (r.x + x2) as i32);
                            g.fill_rect(o.x + x1, ry, x2 - x1, r.height);
                        }
                    }
                } else {
                    let (x1, x2) = (r.x_of(a) as i32, r.x_of(b) as i32);
                    g.fill_rect(o.x + x1, ry, (x2 - x1).max(1), r.height);
                }
            }
        }
        if doc.is_styled() && (r.start == 0 || doc.char_at(r.start - 1) == Some('\n')) {
            paint_paragraph_decoration(g, &doc, r, Rectangle::new(o.x, ry, er.width, r.height), fg);
        }
        // text
        for sp in &r.spans {
            paint_span(g, c, &doc, r, sp, o, ry, echo, (ss, se), fg, sel_fg);
        }
        if let (Some(composed), Some(fg)) = (&*s.composed.borrow(), fg) {
            g.set_color(fg);
            underline(g, r, composed.start..composed.end, o, ry, 1);
            underline(g, r, composed.active.clone(), o, ry, 2);
        }
    }
    g.restore();
    paint_caret(g, c, &s, &p);
}

/// Paints the marker of a list item, or a rule.
fn paint_paragraph_decoration(g: &mut Graphics2D, doc: &Document, r: &Row, bounds: Rectangle, fg: Option<crate::util::color::Color>) {
    let ps = doc.paragraph_style(r.start);
    if ps.kind == ParagraphKind::Rule && r.start == r.end {
        g.set_color(crate::defaults::ui_manager::get_color("Separator.foreground").or(fg).unwrap_or(crate::Color::GRAY));
        let left = ps.left_indent as i32;
        g.fill_rect(bounds.x + left, bounds.y + bounds.height / 2, bounds.width - left - ps.right_indent as i32, scale(1));
    }
    let (Some(marker), Some(fg)) = (ps.marker, fg) else { return };
    g.set_color(fg);
    let x = bounds.x as f32 + ps.left_indent;
    let font = r.spans.first().map(|s| s.font.clone()).unwrap_or_else(|| g.font().clone());
    let fm = FontMetrics::new(&font);
    let baseline = bounds.y + r.ascent;
    match marker {
        ListMarker::Bullet => {
            let d = (fm.ascent_f() * 0.4).round();
            g.fill(&crate::graphics::Shape::ellipse(x - d - scale_f(6.0), baseline as f32 - fm.ascent_f() * 0.35 - d / 2.0, d, d));
        }
        ListMarker::Number => {
            // items before this one
            let mut n = 1;
            let mut start = r.start;
            while start > 0 {
                start = doc.line_at(start - 1).0;
                let p = doc.paragraph_style(start);
                if p.left_indent < ps.left_indent || p.left_indent == ps.left_indent && p.marker != Some(marker) {
                    break;
                }
                n += i32::from(p.left_indent == ps.left_indent);
            }
            let s = format!("{n}.");
            g.set_font(&font);
            g.draw_string(&s, x - fm.string_width(&s) as f32 - scale_f(5.0), baseline as f32);
        }
    }
}

/// Paints a line below a part of the text.
fn underline(g: &mut Graphics2D, r: &Row, range: std::ops::Range<usize>, o: Point, ry: i32, thickness: i32) {
    for sp in &r.spans {
        let (a, b) = (range.start.max(sp.start), range.end.min(sp.end));
        if a < b {
            let (x1, x2) = sp.x_range(a, b);
            let (x1, x2) = ((o.x as f32 + r.x + x1) as i32, (o.x as f32 + r.x + x2) as i32);
            g.fill_rect(x1, ry + r.ascent + 1, x2 - x1, thickness);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_span(g: &mut Graphics2D, c: Component, doc: &Document, r: &Row, sp: &Span, o: Point, ry: i32, echo: Option<char>, sel: (usize, usize), fg: Option<crate::util::color::Color>, sel_fg: Option<crate::util::color::Color>) {
    if sp.start >= sp.end {
        return;
    }
    let base_x = o.x as f32 + r.x;
    let mut by = ry + r.ascent;
    let st = sp.style.as_deref();
    if let Some(st) = st {
        if let Some(i) = &st.icon {
            for k in 0..sp.end - sp.start {
                i.paint_icon(Some(c), g, (base_x + sp.x_range(sp.start + k, sp.start + k + 1).0) as i32, by - i.icon_height());
            }
            return;
        }
        if let Some(cc) = st.component {
            // embedded components are children of the text pane
            let d = cc.preferred_size();
            cc.set_bounds(Rectangle::new((base_x + sp.x_range(sp.start, sp.end).0) as i32, by - d.height, d.width, d.height));
            return;
        }
        if st.superscript {
            let fm = FontMetrics::new(&sp.font);
            by -= fm.height() / 3 + fm.descent();
        } else if st.subscript {
            by += FontMetrics::new(&sp.font).ascent() / 2;
        }
    }
    let text_fg = st.and_then(|s| s.foreground).filter(|_| c.is_enabled()).or(fg);
    g.set_font(&sp.font);
    // split at selection
    let (ss, se) = sel;
    let mut cuts = vec![sp.start];
    for x in [ss, se] {
        if ss < se && x > sp.start && x < sp.end {
            cuts.push(x);
        }
    }
    cuts.push(sp.end);
    for w in cuts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let selected = ss < se && a >= ss && b <= se;
        let Some(color) = (if selected { sel_fg } else { text_fg }) else { continue };
        g.set_color(color);
        if let Some(e) = echo {
            let es = e.to_string();
            for i in a..b {
                g.draw_string(&es, base_x + sp.positions[i - sp.start], by as f32);
            }
            continue;
        }
        // split at tabs
        let chars: Vec<char> = doc.with_chars(|t| t[a..b.min(t.len())].to_vec());
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '\t' {
                i += 1;
                continue;
            }
            let e = chars[i..].iter().position(|c| *c == '\t').map(|p| p + i).unwrap_or(chars.len());
            let direction = r.bidi.map(|_| sp.rtl);
            if (a > sp.start || b < sp.end) && chars[i..e].iter().any(|c| is_complex_char(*c)) {
                // do not break ligatures at the selection
                let all: Vec<char> = doc.with_chars(|t| t[sp.start..sp.end].to_vec());
                let k = a + i - sp.start;
                let from = all[..k].iter().rposition(|c| *c == '\t').map_or(0, |p| p + 1);
                let to = all[k..].iter().position(|c| *c == '\t').map_or(all.len(), |p| p + k);
                let s: String = all[from..to].iter().collect();
                let (x1, x2) = sp.x_range(a + i, a + e);
                g.save();
                g.clip_rect((base_x + x1).floor(), ry as f32, (base_x + x2).floor() - (base_x + x1).floor(), r.height as f32);
                g.draw_string_directed(&s, (base_x + sp.x_range(sp.start + from, sp.start + to).0).floor(), by as f32, direction);
                g.restore();
            } else {
                let s: String = chars[i..e].iter().collect();
                g.draw_string_directed(&s, (base_x + sp.x_range(a + i, a + e).0).floor(), by as f32, direction);
            }
            i = e;
        }
        if let Some(st) = st {
            let (x1, x2) = sp.x_range(a, b);
            let (x1, x2) = ((base_x + x1) as i32, (base_x + x2) as i32);
            if st.underline {
                g.draw_line(x1, by + 1, x2 - 1, by + 1);
            }
            if st.strike_through {
                let y = by - (FontMetrics::new(&sp.font).ascent_f() * 0.3) as i32;
                g.draw_line(x1, y, x2 - 1, y);
            }
        }
    }
}

/// Location to paint the caret at: the caret position, or the position where text would be dropped.
/// Returns `None` if the caret is not visible or if it is currently in the hidden phase of blinking (except if `always` is set).
pub fn painted_caret_offset(c: Component, always: bool) -> Option<usize> {
    let s = state(c)?;
    s.drop.get().or_else(|| (always || (s.caret_visible.get() && s.blink_on.get())).then(|| s.dot.get()))
}

/// Paints the caret (if it is visible).
pub fn paint_text_caret(g: &mut Graphics2D, c: Component) {
    if let (Some(s), Some(p)) = (state(c), c.props::<TextProps>()) {
        paint_caret(g, c, &s, &p);
    }
}

fn paint_caret(g: &mut Graphics2D, c: Component, s: &TextState, p: &TextProps) {
    if s.drop.get().is_none() && (!s.caret_visible.get() || !s.blink_on.get()) {
        return;
    }
    let r = model_to_view(c, s.drop.get().unwrap_or(s.dot.get()));
    let w = caret_width(c);
    if let Some(color) = p.caret_color.color().or(c.foreground()) {
        g.set_color(color);
        g.fill_rect(r.x - (w >> 1), r.y, w, r.height);
    }
}

//---- caret ----

/// Shows the caret at a location where text would be dropped.
pub(crate) fn set_drop_offset(c: Component, offset: Option<usize>) {
    if let Some(s) = state(c) {
        if s.drop.replace(offset) != offset {
            c.repaint();
        }
    }
}

/// Scrolls so that the caret is visible.
pub fn scroll_caret_to_visible(c: Component) {
    let Some(s) = state(c) else { return };
    if c.width() <= 0 {
        return;
    }
    let r = model_to_view(c, s.dot.get());
    if c.kind().is_text_field() {
        // JTextField.scrollRectToVisible()
        let er = editor_rect(c);
        let w = text_layout(c, er.width).width as i32;
        let max = w.max(er.width);
        let ext = max.min(er.width - 1).max(0);
        let v = s.scroll_x.get().min(max - ext).max(0);
        let x = r.x + v - er.x;
        let right = x + caret_width(c);
        if x < v {
            s.scroll_x.set(x.max(0));
        } else if right > v + ext {
            s.scroll_x.set((right - ext).max(0));
        } else {
            s.scroll_x.set(v);
        }
    }
    super::scroll::scroll_rect_to_visible(c, Rectangle::new(r.x, r.y, caret_width(c), r.height));
}

fn restart_blink(c: Component, s: &TextState) {
    s.blink_on.set(true);
    s.blink_timer.stop();
    let rate = c.client_property("caretBlinkRate").as_int().unwrap_or_else(|| ui_manager::get_int(&format!("{}.caretBlinkRate", c.kind().defaults_prefix())));
    if s.caret_visible.get() && rate > 0 {
        s.blink_timer.start(rate as u64, Some(rate as u64), move || {
            if let Some(s) = c.is_alive().then(|| state(c)).flatten() {
                s.blink_on.set(!s.blink_on.get());
                c.repaint();
            }
        });
    }
}

/// Moves the caret; `extend` keeps the mark.
pub fn move_caret(c: Component, dot: usize, extend: bool) {
    let Some(s) = state(c) else { return };
    let mut dot = dot.min(s.doc.borrow().len());
    let old = (s.dot.get(), s.mark.get());
    if let Some(styler) = s.styler.borrow().clone().filter(|_| !extend) {
        match styler.filter_dot(dot, old.0) {
            Some(d) => dot = d,
            None => return,
        }
    }
    s.dot.set(dot);
    if !extend {
        s.mark.set(dot);
    }
    s.magic_x.set(None);
    s.input_style.take();
    if s.caret_visible.get() {
        restart_blink(c, &s);
    }
    scroll_caret_to_visible(c);
    if old != (s.dot.get(), s.mark.get()) {
        c.repaint();
        c.fire(ListenerKind::Selection);
    }
}

fn select_all_policy(c: Component) -> String {
    let get = |c: Component| c.client_property_str(SELECT_ALL_ON_FOCUS_POLICY);
    caret_client_property(c, get).or_else(|| if c.kind().is_text_field() { ui_manager::get_string("TextComponent.selectAllOnFocusPolicy") } else { None }).unwrap_or_default()
}
fn select_all_on_mouse_click(c: Component) -> bool {
    caret_client_property(c, |c| c.client_property(SELECT_ALL_ON_MOUSE_CLICK).as_bool()).unwrap_or_else(|| c.kind().is_text_field() && ui_manager::get_bool("TextComponent.selectAllOnMouseClick"))
}
/// Client property of the component or of the combo box or spinner that contains it.
fn caret_client_property<T>(c: Component, f: impl Fn(Component) -> Option<T>) -> Option<T> {
    f(c).or_else(|| {
        let p = c.parent()?;
        match p.kind() {
            Kind::ComboBox | Kind::Spinner => f(p),
            _ => p.parent().filter(|p| p.kind() == Kind::Spinner).and_then(f),
        }
    })
}

fn focus_gained(c: Component, s: &TextState) {
    if !s.was_focus_temporary_lost.get() && (!s.mouse_pressed.get() || select_all_on_mouse_click(c)) {
        select_all_on_focus_gained(c, s);
    }
    s.was_focus_temporary_lost.set(false);
    s.was_focused.set(true);
    if c.is_enabled() {
        if c.prop_bool("editable") {
            c.set_caret_visible(true);
        }
        s.selection_visible.set(true);
    }
    c.repaint();
}

fn select_all_on_focus_gained(c: Component, s: &TextState) {
    if !c.is_enabled() || !c.prop_bool("editable") || fuu::is_cell_editor(Some(c)) {
        return;
    }
    let policy = select_all_policy(c);
    let once = policy == SELECT_ALL_ON_FOCUS_POLICY_ONCE;
    if !once && policy != SELECT_ALL_ON_FOCUS_POLICY_ALWAYS {
        return;
    }
    if once && !s.mouse_pressed.get() && s.was_focused.get() && c.kind() != Kind::FormattedTextField {
        return;
    }
    c.select(0, usize::MAX);
}

fn focus_lost(c: Component, s: &TextState, e: &FocusEvent) {
    commit_composed_text(c);
    s.was_focus_temporary_lost.set(e.temporary);
    c.set_caret_visible(false);
    // DefaultCaret keeps selection visible if focus is lost temporarily or if component does not own the selection
    s.selection_visible.set(e.temporary);
    if c.kind() == Kind::FormattedTextField && !e.temporary && s.edited.get() {
        match s.focus_lost_behavior.get() {
            FocusLostBehavior::Commit => {
                c.commit_edit();
            }
            FocusLostBehavior::CommitOrRevert => {
                if !c.commit_edit() {
                    c.revert_edit();
                }
            }
            FocusLostBehavior::Revert => c.revert_edit(),
            FocusLostBehavior::Persist => {}
        }
    }
    c.repaint();
}

impl Component {
    /// Creates a text field with text and number of columns.
    pub fn text_field(text: &str, columns: i32) -> Component {
        let c = Component::new(Kind::TextField);
        c.set_document_text(text);
        c.set_prop("columns", columns);
        c
    }
    pub fn password_field(text: &str, columns: i32) -> Component {
        let c = Component::new(Kind::PasswordField);
        c.set_document_text(text);
        c.set_prop("columns", columns);
        c
    }
    pub fn text_area(text: &str, rows: i32, columns: i32) -> Component {
        let c = Component::new(Kind::TextArea);
        c.set_document_text(text);
        c.set_prop("columns", columns);
        c.set_prop("rows", rows);
        c
    }
    /// Creates a formatted text field with a formatter and initial value.
    pub fn formatted_text_field(f: Rc<dyn Formatter>, value: impl Into<Value>) -> Component {
        let c = Component::new(Kind::FormattedTextField);
        c.set_formatter(Some(f));
        c.set_field_value(value.into());
        c
    }

    pub fn document(self) -> Option<Rc<Document>> {
        state(self).map(|s| s.doc.borrow().clone())
    }
    /// Adds a listener that is invoked if the text has changed (`DocumentListener`).
    pub fn on_text_change(self, f: impl Fn(Component) + 'static) {
        if let Some(d) = self.document() {
            d.add_listener(Rc::new(move |_| f(self)));
        }
    }
    pub fn set_document(self, doc: Rc<Document>) {
        let Some(s) = state(self) else { return };
        let old = s.doc.replace(doc);
        old.remove_listener(s.doc_listener.get());
        s.listen(self);
        *s.layout.borrow_mut() = None;
        s.dot.set(0);
        s.mark.set(0);
        self.fire_property_change("document", &Value::Null, &Value::Null);
        self.revalidate();
        self.repaint();
    }
    /// Sets fonts and visibility of the lines of a text area.
    pub fn set_line_styler(self, styler: Option<Rc<dyn LineStyler>>) {
        if let Some(s) = state(self) {
            *s.styler.borrow_mut() = styler;
            *s.layout.borrow_mut() = None;
            s.measured.take();
            self.revalidate();
            self.repaint();
        }
    }
    /// Text of a text component.
    pub(crate) fn document_text(self) -> Option<String> {
        self.document().map(|d| d.text())
    }
    pub(crate) fn set_document_text(self, text: &str) {
        if let Some(d) = self.document() {
            d.set_text(text);
        }
    }
    pub fn is_editable(self) -> bool {
        self.prop_bool("editable")
    }
    pub fn set_editable(self, v: bool) {
        self.set_prop("editable", v);
    }

    pub fn caret_position(self) -> usize {
        state(self).map(|s| s.dot.get()).unwrap_or(0)
    }
    pub fn caret_mark(self) -> usize {
        state(self).map(|s| s.mark.get()).unwrap_or(0)
    }
    /// `JTextComponent.setCaretPosition()`
    pub fn set_caret_position(self, pos: usize) {
        move_caret(self, pos, false);
        self.caret_moved_by_application();
    }
    /// `JTextComponent.moveCaretPosition()`
    pub fn move_caret_position(self, pos: usize) {
        move_caret(self, pos, true);
        self.caret_moved_by_application();
    }
    fn caret_moved_by_application(self) {
        // do not select all text on first focus if application has set the caret
        if let Some(s) = state(self) {
            if select_all_policy(self) == SELECT_ALL_ON_FOCUS_POLICY_ONCE {
                s.was_focused.set(true);
            }
        }
    }
    /// Sets the mark and moves the caret.
    pub fn select(self, mark: usize, dot: usize) {
        move_caret(self, mark, false);
        move_caret(self, dot, true);
        self.caret_moved_by_application();
    }
    pub fn select_all(self) {
        self.select(0, usize::MAX);
    }
    pub fn selection_start(self) -> usize {
        self.caret_position().min(self.caret_mark())
    }
    pub fn selection_end(self) -> usize {
        self.caret_position().max(self.caret_mark())
    }
    pub fn selected_text(self) -> Option<String> {
        let (a, b) = (self.selection_start(), self.selection_end());
        (a < b).then(|| self.document().map(|d| d.text_range(a, b)).unwrap_or_default())
    }
    pub fn replace_selection(self, text: &str) {
        let Some(d) = self.document() else { return };
        let (a, b) = (self.selection_start(), self.selection_end());
        let rest = d.len() - b;
        // text panes use the style set with one of the `font-…` actions or the style of the first replaced character
        let style = if self.kind() != Kind::TextPane {
            None
        } else {
            state(self).and_then(|s| s.input_style.borrow().clone()).or_else(|| (a < b).then(|| CharStyle { icon: None, component: None, ..d.character_style(a) }))
        };
        if d.replace(a, b - a, text) {
            let end = d.len() - rest;
            if let Some(st) = style.filter(|_| a < end) {
                d.set_character_style(a, end - a, |x| *x = st.clone());
            }
            move_caret(self, end, false);
        }
    }
    /// Shows/hides the blinking caret (`Caret.setVisible()`).
    pub fn set_caret_visible(self, v: bool) {
        if let Some(s) = state(self) {
            s.caret_visible.set(v);
            if v {
                restart_blink(self, &s);
            } else {
                s.blink_timer.stop();
            }
            self.repaint();
        }
    }
    /// Sets the backgrounds of parts of the text (`Highlighter.addHighlight()`): start, end and color.
    /// Highlights with other keys are not changed. The locations do not follow changes of the text.
    pub fn set_text_highlights(self, key: &str, highlights: Vec<(usize, usize, crate::Color)>) {
        self.put_text_highlights(key, false, highlights);
    }
    /// Same as [`Component::set_text_highlights`], but only paints borders around the parts. Empty parts are painted as lines.
    pub fn set_text_outlines(self, key: &str, highlights: Vec<(usize, usize, crate::Color)>) {
        self.put_text_highlights(key, true, highlights);
    }
    fn put_text_highlights(self, key: &str, outline: bool, highlights: Vec<(usize, usize, crate::Color)>) {
        if let Some(s) = state(self) {
            let mut h = s.highlights.borrow_mut();
            h.retain(|h| h.0 != key);
            if !highlights.is_empty() {
                h.push((key.into(), outline, highlights));
            }
        }
        self.repaint();
    }
    pub fn text_highlights(self, key: &str) -> Vec<(usize, usize, crate::Color)> {
        state(self).and_then(|s| s.highlights.borrow().iter().find(|h| h.0 == key).map(|h| h.2.clone())).unwrap_or_default()
    }
    /// Start, end and color of the highlights with all keys, and whether only the outline is painted.
    pub fn all_text_highlights(self) -> Vec<(usize, usize, crate::Color, bool)> {
        state(self).map(|s| s.highlights.borrow().iter().flat_map(|h| h.2.iter().map(|r| (r.0, r.1, r.2, h.1))).collect()).unwrap_or_default()
    }
    /// Shows/hides the selection (`Caret.setSelectionVisible()`).
    pub fn set_selection_visible(self, v: bool) {
        if let Some(s) = state(self) {
            s.selection_visible.set(v);
            self.repaint();
        }
    }
    pub fn copy(self) {
        if self.kind() == Kind::PasswordField && !self.client_property_bool("JPasswordField.cutCopyAllowed", false) {
            return;
        }
        if let Some(t) = self.selected_text() {
            clipboard::set_text(&t);
        }
    }
    pub fn cut(self) {
        if self.is_editable() && self.is_enabled() && (self.kind() != Kind::PasswordField || self.client_property_bool("JPasswordField.cutCopyAllowed", false)) {
            self.copy();
            self.replace_selection("");
        }
    }
    pub fn paste(self) {
        if self.is_editable() && self.is_enabled() {
            if let Some(t) = clipboard::get_text() {
                self.replace_selection(&t);
            }
        }
    }

    //---- JFormattedTextField ----

    pub fn set_formatter(self, f: Option<Rc<dyn Formatter>>) {
        let Some(s) = state(self) else { return };
        *s.formatter.borrow_mut() = f.clone();
        if let Some(d) = self.document() {
            d.set_filter(f.map(|f| -> super::document::DocumentFilter { 
                Rc::new(move |d, offset, removed, t| {
                    let ok = f.accepts(t) && {
                        let old = d.text();
                        let new: String = old.chars().take(offset).chain(t.chars()).chain(old.chars().skip(offset + removed)).collect();
                        f.accepts_change(&new)
                    };
                    ok.then(|| t.to_string())
                })
            }));
        }
    }
    pub fn field_value(self) -> Value {
        state(self).map(|s| s.value.borrow().clone()).unwrap_or(Value::Null)
    }
    /// `JFormattedTextField.setValue()`
    pub fn set_field_value(self, v: Value) {
        let Some(s) = state(self) else { return };
        let old = s.value.replace(v.clone());
        let text = match &*s.formatter.borrow() {
            Some(f) => f.value_to_string(&v),
            None => v.as_str().map(|s| s.to_string()).unwrap_or_default(),
        };
        if self.document_text().as_deref() != Some(&text) {
            let d = self.document().unwrap();
            // formatted text is not filtered
            let f = s.formatter.borrow().clone();
            d.set_filter(None);
            d.set_text(&text);
            self.set_formatter(f);
        }
        s.edited.set(false);
        if old != v {
            self.fire_property_change("value", &old, &v);
        }
    }
    /// Parses the text and sets the value; returns `false` if invalid.
    pub fn commit_edit(self) -> bool {
        let Some(s) = state(self) else { return false };
        let text = self.document_text().unwrap_or_default();
        let f = s.formatter.borrow().clone();
        match f {
            Some(f) => match f.string_to_value(&text) {
                Some(v) => {
                    self.set_field_value(v);
                    true
                }
                None => false,
            },
            None => {
                self.set_field_value(Value::str(&text));
                true
            }
        }
    }
    /// Restores the text of the current value.
    pub fn revert_edit(self) {
        let v = self.field_value();
        self.set_field_value(v);
    }
    /// Whether the current text can be converted to a value.
    pub fn is_edit_valid(self) -> bool {
        let Some(s) = state(self) else { return true };
        let f = s.formatter.borrow().clone();
        f.map(|f| f.string_to_value(&self.document_text().unwrap_or_default()).is_some()).unwrap_or(true)
    }
}

//---- actions ----

/// Moves the caret to the left or right in bidirectional text.
fn visual_move(c: Component, dot: usize, right: bool, extend: bool) -> bool {
    let l = view(c).0;
    let Some(r) = l.rows.get(row_index(&l, dot)) else { return false };
    let Some(rtl) = r.bidi else { return false };
    let x0 = r.x_of(dot);
    let end = if r.last { r.end } else { r.end.saturating_sub(1) };
    let xs = (r.start..=end).map(|i| (i, r.x_of(i)));
    let next = if right { xs.filter(|p| p.1 > x0).min_by(|a, b| a.1.total_cmp(&b.1)) } else { xs.filter(|p| p.1 < x0).max_by(|a, b| a.1.total_cmp(&b.1)) };
    let pos = match next {
        Some((i, _)) => i,
        // previous/next row
        None if right != rtl => (end + 1).min(c.document().map_or(0, |d| d.len())),
        None => r.start.saturating_sub(1),
    };
    move_caret(c, pos, extend);
    true
}

fn vertical_move(c: Component, s: &TextState, delta_y: Option<i32>, down: bool, extend: bool) {
    let r = model_to_view(c, s.dot.get());
    let mx = s.magic_x.get().unwrap_or(r.x);
    let l = view(c).0;
    let i = row_index(&l, s.dot.get());
    let pos = match delta_y {
        None => {
            // next/previous row
            let n = if down { i + 1 } else { i.wrapping_sub(1) };
            match l.rows.get(n) {
                Some(row) => {
                    let o = view(c).1;
                    let off = row.offset_at((mx - o.x) as f32);
                    if off == row.end && !row.last && row.end > row.start {
                        off - 1
                    } else {
                        off
                    }
                }
                None => s.dot.get(),
            }
        }
        Some(_) if c.kind() == Kind::PasswordField => return,
        Some(_) if c.kind().is_text_field() => if down { s.doc.borrow().len() } else { 0 },
        Some(d) => view_to_model(c, mx, r.y + r.height / 2 + if down { d } else { -d }),
    };
    if delta_y.is_some() && pos == s.dot.get() {
        return;
    }
    move_caret(c, pos, extend);
    s.magic_x.set(Some(mx));
}

/// Moves the caret up or down, but keeps the horizontal location.
pub fn move_caret_vertically(c: Component, delta_y: i32, extend: bool) {
    if let Some(s) = state(c) {
        vertical_move(c, &s, Some(delta_y.abs()), delta_y > 0, extend);
    }
}

/// Performs an editor action (names as in `DefaultEditorKit`); returns `false` if unknown.
pub fn perform_action(c: Component, action: &str) -> bool {
    perform_action_with_command(c, action, "")
}

/// Changes the style of the selected characters, or of the text that is typed next if nothing is selected.
fn change_style(c: Component, s: &TextState, f: impl Fn(&mut CharStyle, &CharStyle)) {
    let d = s.doc.borrow().clone();
    let (a, b) = (c.selection_start(), c.selection_end());
    // style that is toggled
    let old = s.input_style.borrow().clone().unwrap_or_else(|| d.character_style(if a == b { a.saturating_sub(1) } else { a }));
    if a == b {
        let mut st = old.clone();
        f(&mut st, &old);
        *s.input_style.borrow_mut() = Some(st);
    } else {
        d.set_character_style(a, b - a, |x| f(x, &old));
    }
}

/// Performs a font or alignment action of text panes (`StyledEditorKit`).
fn perform_style_action(c: Component, s: &TextState, action: &str, command: &str) -> bool {
    let value = |default: &str| if command.is_empty() { default.to_string() } else { command.to_string() };
    match action {
        "font-bold" => change_style(c, s, |x, old| x.bold = Some(!old.bold.unwrap_or(false))),
        "font-italic" => change_style(c, s, |x, old| x.italic = Some(!old.italic.unwrap_or(false))),
        "font-underline" => change_style(c, s, |x, old| x.underline = !old.underline),
        "left-justify" | "center-justify" | "right-justify" => {
            let align = match action {
                "left-justify" => Align::Left,
                "center-justify" => Align::Center,
                _ => Align::Right,
            };
            let (a, b) = (c.selection_start(), c.selection_end());
            s.doc.borrow().clone().set_paragraph_style(a, b - a, |p| p.align = align);
        }
        _ => {
            if let Some(size) = action.strip_prefix("font-size-") {
                let Some(size) = value(size).parse::<f32>().ok().filter(|v| *v > 0.0) else {
                    crate::laf::provide_error_feedback(Some(c));
                    return true;
                };
                change_style(c, s, |x, _| x.size = Some(size));
            } else if let Some(family) = action.strip_prefix("font-family-") {
                let family = value(family);
                change_style(c, s, |x, _| x.family = Some(family.clone()));
            } else {
                return false;
            }
        }
    }
    true
}

/// Performs an action of a text component. `command` is the action command, which is the text for the actions
/// `default-typed` and `insert-content`. For the actions `font-size-…` and `font-family-…`, it replaces the
/// value from the name of the action if it is not empty.
pub fn perform_action_with_command(c: Component, action: &str, command: &str) -> bool {
    let Some(s) = state(c) else { return false };
    let doc = s.doc.borrow().clone();
    let len = doc.len();
    let dot = s.dot.get();
    let has_selection = dot != s.mark.get();
    let editable = c.is_editable() && c.is_enabled();
    let password = c.kind() == Kind::PasswordField;
    let row = |o: usize| {
        let l = view(c).0;
        let r = &l.rows[row_index(&l, o)];
        // caret can not be placed at end of a wrapped row
        (r.start, if r.last || r.end == r.start { r.end } else { r.end - 1 })
    };
    let del = |a: usize, b: usize| {
        if editable && a < b {
            doc.remove(a, b - a);
            move_caret(c, a, false);
        }
    };
    let (name, extend) = match action.strip_prefix("selection-") {
        Some(n) => (n, true),
        None => (action.strip_prefix("caret-").unwrap_or(action), false),
    };
    match name {
        "backward" | "forward" if visual_move(c, dot, name == "forward", extend) => {}
        "backward" => move_caret(c, dot.saturating_sub(1), extend),
        "forward" => move_caret(c, (dot + 1).min(len), extend),
        "up" | "down" => vertical_move(c, &s, None, name == "down", extend),
        "page-up" | "page-down" => vertical_move(c, &s, Some(super::scroll::visible_rect(c).height.max(1)), name == "page-down", extend),
        "page-left" | "page-right" => {
            let r = super::scroll::visible_rect(c);
            let pos = if name == "page-left" { view_to_model(c, (r.x - r.width).max(0), r.y) } else { view_to_model(c, r.right() + r.width - 1, r.bottom() - 1).min(len.saturating_sub(1)) };
            move_caret(c, pos, extend);
        }
        "begin" => move_caret(c, 0, extend),
        "end" => move_caret(c, len, extend),
        "begin-line" => move_caret(c, row(dot).0, extend),
        "end-line" => move_caret(c, row(dot).1, extend),
        "begin-line-and-up" => move_caret(c, if dot > 0 && dot == row(dot).0 { row(dot - 1).0 } else { row(dot).0 }, extend),
        "end-line-and-down" => move_caret(c, if dot < len && dot == row(dot).1 { row(dot + 1).1 } else { row(dot).1 }, extend),
        "begin-paragraph" => move_caret(c, doc.line_at(dot).0, extend),
        "end-paragraph" => move_caret(c, (doc.line_at(dot).1 + 1).min(len), extend),
        "begin-word" => move_caret(c, doc.with_chars(|t| word_at(t, dot).0), extend),
        "end-word" => move_caret(c, doc.with_chars(|t| word_at(t, dot).1), extend),
        "previous-word" => move_caret(c, if password { 0 } else { doc.with_chars(|t| previous_word(t, dot)) }, extend),
        "next-word" if dot == len => {}
        "next-word" => move_caret(c, if password { len } else { doc.with_chars(|t| next_word(t, dot)) }, extend),
        "select-all" => c.select(0, len),
        "unselect" => move_caret(c, dot, false),
        "select-word" if !password => {
            let (a, b) = doc.with_chars(|t| word_at(t, dot));
            c.select(a, b);
        }
        "select-word" | "select-line" => {
            let (a, b) = row(dot);
            c.select(a, b);
        }
        "select-paragraph" => {
            let (a, b) = doc.line_at(dot);
            c.select(a, (b + 1).min(len));
        }
        "copy-to-clipboard" | "copy" => c.copy(),
        "cut-to-clipboard" | "cut" => c.cut(),
        "paste-from-clipboard" | "paste" => c.paste(),
        "delete-previous" | "delete-next" | "delete-to-begin-line" | "delete-to-end-line" if has_selection => {
            del(c.selection_start(), c.selection_end());
        }
        "delete-previous" => del(dot.saturating_sub(1), dot),
        "delete-next" => del(dot, (dot + 1).min(len)),
        "delete-previous-word" | "delete-next-word" => {
            // keeps the selection
            let start = c.selection_start();
            let (a, b) = match name {
                "delete-previous-word" if password => (0, start),
                "delete-previous-word" => doc.with_chars(|t| previous_word_range(t, start)),
                _ if password => (start, len),
                _ => doc.with_chars(|t| next_word_range(t, start)),
            };
            if editable && a < b {
                doc.remove(a, b - a);
            }
        }
        "delete-to-begin-line" => del(row(dot).0, dot),
        "delete-to-end-line" => del(dot, row(dot).1),
        "insert-break" | "insert-tab" => {
            if !editable {
                return false;
            }
            c.replace_selection(if name == "insert-break" { "\n" } else { "\t" });
        }
        "toggle-componentOrientation" => c.set_left_to_right(!c.is_left_to_right()),
        "notify-field-accept" => {
            if c.kind() == Kind::FormattedTextField && s.edited.get() {
                c.commit_edit();
            }
            // not consumed without listeners to let the default button receive the key
            if !c.with(|d| d.listeners.iter().any(|l| l.0 == ListenerKind::Action)) {
                return false;
            }
            c.fire(ListenerKind::Action);
        }
        "reset-field-edit" => {
            if !s.edited.get() {
                return false;
            }
            c.revert_edit();
        }
        "default-typed" | "insert-content" => {
            if !editable {
                crate::laf::provide_error_feedback(Some(c));
            } else if !command.is_empty() && !(name == "default-typed" && command.starts_with(char::is_control)) {
                c.replace_selection(command);
            }
        }
        "set-read-only" | "set-writable" => c.set_editable(name == "set-writable"),
        "beep" => crate::laf::provide_error_feedback(Some(c)),
        "requestFocus" => {
            c.request_focus();
        }
        "dump-model" => eprint!("{}", doc.dump()),
        "undo" | "redo" => {
            if let Some(p) = if name == "undo" { doc.undo() } else { doc.redo() } {
                move_caret(c, p, false);
            }
        }
        _ => return c.kind() == Kind::TextPane && perform_style_action(c, &s, action, command),
    }
    true
}

//---- events ----

/// Default event handling of text components.
pub fn handle_event(c: Component, e: &Event) -> bool {
    let Some(s) = state(c) else { return false };
    match e {
        Event::Key(_) | Event::Mouse(_) if html_view(c).is_some() => false,
        Event::Mouse(m) => handle_mouse(c, &s, m),
        Event::Key(k) => handle_key(c, k),
        Event::Focus(f) => {
            if f.gained {
                focus_gained(c, &s);
            } else {
                focus_lost(c, &s, f);
            }
            false
        }
        _ => false,
    }
}

/// Selects the character that is replaced by a typed character in overwrite mode.
/// Returns `true` if the caret was moved over the typed character, which is already in the text.
fn overwrite(c: Component, ch: char) -> bool {
    let f = state(c).and_then(|s| s.formatter.borrow().clone());
    if f.is_none_or(|f| !f.is_overwrite_mode()) || c.selection_start() < c.selection_end() {
        return false;
    }
    let text: Vec<char> = c.document_text().unwrap_or_default().chars().collect();
    let mut pos = c.caret_position();
    if text.get(pos) == Some(&ch) {
        move_caret(c, pos + 1, false);
        return true;
    }
    // skip separators
    while ch.is_alphanumeric() && text.get(pos).is_some_and(|c| !c.is_alphanumeric()) {
        pos += 1;
    }
    if pos < text.len() {
        c.select(pos, pos + 1);
    }
    false
}

fn handle_key(c: Component, k: &KeyEvent) -> bool {
    let consumed = process_key(c, k);
    if consumed && c.is_alive() && c.kind() == Kind::FormattedTextField {
        let s = state(c).filter(|s| s.edited.get() && s.formatter.borrow().as_ref().is_some_and(|f| f.commits_on_valid_edit()));
        if s.is_some() && c.is_edit_valid() {
            let caret = c.caret_position();
            c.commit_edit();
            move_caret(c, caret.min(c.document().map_or(0, |d| d.len())), false);
        }
    }
    consumed
}
fn process_key(c: Component, k: &KeyEvent) -> bool {
    match k.kind {
        KeyEventKind::Pressed => {
            let map = format!("{}.focusInputMap", c.kind().defaults_prefix());
            match lookup_action(&map, &k.key_stroke()) {
                Some(a) => perform_action(c, &a),
                None => false,
            }
        }
        KeyEventKind::Typed => {
            use crate::ui::event::modifiers::*;
            let Some(ch) = k.ch else { return false };
            // DefaultKeyTypedAction
            let ctrl_alt = k.modifiers & (CTRL | ALT);
            if (ctrl_alt != 0 && ctrl_alt != CTRL | ALT) || k.modifiers & META != 0 || ch.is_control() {
                return false;
            }
            if !c.is_editable() || !c.is_enabled() {
                return false;
            }
            if !overwrite(c, ch) {
                c.replace_selection(&ch.to_string());
            }
            true
        }
        KeyEventKind::Released => false,
    }
}

//---- input methods ----

/// Shows text of an input method that is not yet committed (e.g. Pinyin before it is converted to Chinese).
///
/// As in Swing, the text is in the document, but it is underlined and is replaced when this function is invoked again.
/// The input method has to remove it (with an empty text) before it commits the final text, which is
/// inserted like typed text. `cursor` is the caret, or the part of the text that is currently converted (in characters).
pub fn set_composed_text(c: Component, text: &str, cursor: Option<(usize, usize)>) {
    let Some(s) = state(c) else { return };
    let old = s.composed.borrow().clone();
    if (old.is_none() && text.is_empty()) || !c.is_editable() || !c.is_enabled() || html_view(c).is_some() {
        return;
    }
    let doc = s.doc.borrow().clone();
    let input_style = s.input_style.borrow().clone();
    let (start, end) = match old {
        Some(old) => (old.start, old.end),
        None => {
            if c.selection_start() < c.selection_end() {
                c.replace_selection("");
            }
            (c.caret_position(), c.caret_position())
        }
    };

    let old_len = doc.len();
    s.composing.set(true);
    let mut replaced = false;
    // for listeners
    let new_end = start + text.chars().count();
    *s.composed.borrow_mut() = (start < new_end).then_some(Composed { start, end: new_end, active: new_end..new_end });
    doc.without_undo(|| replaced = doc.replace(start, end - start, text));
    s.composing.set(false);
    if !replaced {
        // rejected by a filter
        s.composed.take();
        if start < end {
            doc.without_undo(|| {
                doc.remove(start, end - start);
            });
        }
        return;
    }

    // the text may have been changed by a filter
    let len = (doc.len() + (end - start)).saturating_sub(old_len);
    let range = |(a, b): (usize, usize)| start + a.min(len)..start + b.min(len);
    let active = range(cursor.unwrap_or((len, len)));
    let end = start + len;
    *s.composed.borrow_mut() = (len > 0).then(|| Composed { start, end, active: active.clone() });
    move_caret(c, active.end, false);
    *s.input_style.borrow_mut() = input_style;
    c.repaint();
}

/// Text of an input method that is not yet committed.
pub fn composed_text(c: Component) -> Option<String> {
    let s = state(c)?;
    let composed = s.composed.borrow().clone()?;
    let text = s.doc.borrow().text_range(composed.start, composed.end);
    Some(text)
}

/// Keeps the text of the input method, e.g. if the component loses the focus (`InputContext.endComposition()`).
pub fn commit_composed_text(c: Component) {
    if let Some(text) = composed_text(c) {
        set_composed_text(c, "", None);
        c.replace_selection(&text);
    }
}

fn handle_mouse(c: Component, s: &TextState, m: &MouseEvent) -> bool {
    match m.kind {
        MouseEventKind::Pressed => {
            if !c.is_enabled() {
                return true;
            }
            s.mouse_pressed.set(true);
            if m.button == MouseButton::Left {
                let pos = view_to_model(c, m.x, m.y);
                match m.click_count {
                    2 | 3 => {
                        perform_action(c, if m.click_count == 2 { "select-word" } else { "select-line" });
                        s.word_selection.set(m.click_count == 2);
                        s.line_selection.set(m.click_count == 3);
                        s.drag_selection.set((c.selection_start(), c.selection_end()));
                    }
                    _ => move_caret(c, pos, m.is_shift_down()),
                }
            }
            if c.is_focusable() && !c.has_focus() {
                c.request_focus();
            }
            true
        }
        MouseEventKind::Dragged if m.is_left() => {
            if !c.is_enabled() || !s.mouse_pressed.get() {
                return true;
            }
            let pos = view_to_model(c, m.x, m.y);
            if s.word_selection.get() || s.line_selection.get() {
                let (a, b) = s.drag_selection.get();
                let doc = s.doc.borrow().clone();
                let word = s.word_selection.get() && c.kind() != Kind::PasswordField;
                let range = |o: usize| {
                    if word {
                        doc.with_chars(|t| word_at(t, o))
                    } else {
                        let l = view(c).0;
                        let r = &l.rows[row_index(&l, o)];
                        (r.start, r.end)
                    }
                };
                if pos > b {
                    c.select(a, range(pos).1);
                } else if pos < a {
                    c.select(b, range(pos).0);
                } else {
                    c.select(a, b);
                }
            } else {
                move_caret(c, pos, true);
            }
            true
        }
        MouseEventKind::Released => {
            s.mouse_pressed.set(false);
            s.word_selection.set(false);
            s.line_selection.set(false);
            true
        }
        _ => false,
    }
}

/// `Scrollable.getScrollableTracksViewportWidth()`
pub fn scrollable_tracks_width(c: Component, viewport_width: i32) -> bool {
    if matches!(c.kind(), Kind::TextPane | Kind::EditorPane) {
        // JEditorPane does not get smaller than its minimum width
        // (minimum width of plain text depends on current width; always use the initial one here)
        let min = if html_view(c).is_none() && wrap_mode(c) == Wrap::Char { WRAP_CHAR_WIDTH + c.insets().width() + caret_width(c) } else { c.minimum_size().width };
        return viewport_width >= min;
    }
    wrap_mode(c) != Wrap::None || viewport_width > c.preferred_size().width
}

/// `Scrollable` implementation of multi-line text components.
pub struct TextScrollable;

impl super::scroll::Scrollable for TextScrollable {
    fn preferred_viewport_size(&self, c: Component) -> Dimension {
        let mut d = c.preferred_size();
        if c.kind() == Kind::TextArea {
            // JTextArea.getPreferredScrollableViewportSize()
            let (cols, rows) = (c.prop_int("columns"), c.prop_int("rows"));
            let i = c.insets();
            let fm = c.font_metrics();
            if cols > 0 {
                d.width = cols * fm.char_width('m') + i.width();
            }
            if rows > 0 {
                d.height = rows * fm.height() + i.height();
            }
        }
        d
    }
    fn unit_increment(&self, c: Component, visible: Rectangle, orientation: i32, _direction: i32) -> i32 {
        let v = orientation == VERTICAL;
        if c.kind() != Kind::TextArea {
            return (if v { visible.height } else { visible.width }) / 10;
        }
        let fm = c.font_metrics();
        if v {
            fm.height()
        } else {
            fm.char_width('m')
        }
    }
    fn tracks_width(&self, c: Component, viewport: Dimension) -> bool {
        scrollable_tracks_width(c, viewport.width)
    }
    fn tracks_height(&self, c: Component, viewport: Dimension) -> bool {
        viewport.height > c.preferred_size().height
    }
}
