//! Text area that supports editing FlatLaf themes (port of `FlatSyntaxTextArea`, `FlatRSyntaxTextAreaUI`,
//! `FlatOccurrenceMarker` and `FlatThemeParser`).
//!
//! The original is based on the library RSyntaxTextArea. The features of that library that are used by
//! the theme editor are implemented here on top of a normal text area: painting of tokens, highlighting of the
//! current line, of matching brackets, of occurrences and of search results.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use flatlaf::defaults::{loader, ui_manager};
use flatlaf::graphics::Graphics2D;
use flatlaf::laf::input_maps::lookup_action;
use flatlaf::swing::scroll::{self, visible_rect};
use flatlaf::swing::text::{self, TextLayout};
use flatlaf::ui::event::{modifiers, Event, KeyEventKind, MouseButton, MouseEventKind};
use flatlaf::ui::flat::text::FlatTextAreaUI;
use flatlaf::ui::styling::StyleFields;
use flatlaf::ui::timer::Timer;
use flatlaf::ui::ComponentUI;
use flatlaf::{Color, Component, Dimension, Font, Point, Rectangle, Value};

use crate::properties_support::{LineIndex, PropertiesSupport};
use crate::text_area_actions as actions;
use crate::theme_editor_overlay as overlay;
use crate::token_maker::{tokenize_line, LineState, Token, TokenType};

/// Property that is changed if the text is modified or saved.
pub const DIRTY_PROPERTY: &str = "RSTA.dirty";

const MARK_OCCURRENCES_DELAY: u64 = 1000;
const PARSER_DELAY: u64 = 1250;

/// Colors and font style of a token type.
#[derive(Clone, Default)]
pub struct TokenStyle {
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    pub italic: bool,
}

/// Problem that was found in the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParserNotice {
    pub message: &'static str,
    pub line: usize,
    pub range: Range<usize>,
}

impl ParserNotice {
    pub const COLOR: Color = Color::rgb(255, 0, 128);
}

#[derive(Default)]
struct Colors {
    current_line: Option<Color>,
    mark_all: Option<Color>,
    mark_occurrences: Option<Color>,
    matched_bracket_background: Option<Color>,
    matched_bracket_border: Option<Color>,
}

type Listener = Rc<dyn Fn()>;

pub struct TextAreaData {
    pub properties_support: Rc<PropertiesSupport>,
    lines: LineIndex,
    /// tokens of all lines
    tokens: RefCell<Option<(u64, Rc<Vec<Vec<Token>>>)>>,
    styles: RefCell<HashMap<TokenType, TokenStyle>>,
    colors: RefCell<Colors>,
    parsed_colors: RefCell<HashMap<String, Option<Color>>>,
    use_color_of_color_tokens: Cell<bool>,

    mark_all: RefCell<Vec<Range<usize>>>,
    occurrences: RefCell<Vec<Range<usize>>>,
    occurrences_timer: Timer,
    notices: RefCell<Vec<ParserNotice>>,
    parser_timer: Timer,
    /// parameters of a function that was inserted by code completion
    parameter_ranges: RefCell<Vec<Range<usize>>>,
    /// invoked if highlighted ranges or notices have changed
    marks_listeners: RefCell<Vec<Listener>>,

    overwrite: Cell<bool>,
    dirty: Cell<bool>,
    loading: Cell<bool>,
    file: RefCell<Option<PathBuf>>,
    line_separator: Cell<&'static str>,
    last_save_or_load: Cell<Option<SystemTime>>,
}

flatlaf::component_type! {
    /// A text area that supports editing FlatLaf themes.
    FlatSyntaxTextArea, TextAreaData
}

fn modification_time(file: &Path) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|m| m.modified()).ok()
}

impl FlatSyntaxTextArea {
    pub fn new() -> FlatSyntaxTextArea {
        let c = Component::text_area("", 0, 0);
        let doc = c.document().unwrap();
        doc.set_undo_enabled(true);
        c.set_prop("tabSize", 5);
        c.put_client_property("caretBlinkRate", 500);
        let t = FlatSyntaxTextArea::attach(
            c,
            TextAreaData {
                properties_support: PropertiesSupport::new(doc.clone()),
                lines: LineIndex::default(),
                tokens: RefCell::new(None),
                styles: RefCell::default(),
                colors: RefCell::default(),
                parsed_colors: RefCell::default(),
                use_color_of_color_tokens: Cell::new(false),
                mark_all: RefCell::default(),
                occurrences: RefCell::default(),
                occurrences_timer: Timer::new(),
                notices: RefCell::default(),
                parser_timer: Timer::new(),
                parameter_ranges: RefCell::default(),
                marks_listeners: RefCell::default(),
                overwrite: Cell::new(false),
                dirty: Cell::new(false),
                loading: Cell::new(false),
                file: RefCell::new(None),
                line_separator: Cell::new(if cfg!(windows) { "\r\n" } else { "\n" }),
                last_save_or_load: Cell::new(None),
            },
        );
        c.set_ui_factory(|_| Rc::new(SyntaxTextAreaUI { base: FlatTextAreaUI::new("TextArea") }));

        // keep highlighted ranges at the same text
        doc.add_listener(Rc::new(move |e| {
            let Some(t) = FlatSyntaxTextArea::of(c) else { return };
            let adjust = |o: usize, start: bool| {
                if o < e.offset || (o == e.offset && !start) {
                    o
                } else {
                    o.max(e.offset + e.removed) - e.removed + e.inserted
                }
            };
            let adjust_all = |ranges: &RefCell<Vec<Range<usize>>>| {
                for r in ranges.borrow_mut().iter_mut() {
                    *r = adjust(r.start, true)..adjust(r.end, false);
                }
                ranges.borrow_mut().retain(|r| r.start < r.end);
            };
            adjust_all(&t.data.mark_all);
            adjust_all(&t.data.occurrences);
            for n in t.data.notices.borrow_mut().iter_mut() {
                n.range = adjust(n.range.start, true)..adjust(n.range.end, false);
            }
            // text inserted at start or end of a parameter belongs to it
            for r in t.data.parameter_ranges.borrow_mut().iter_mut() {
                *r = adjust(r.start, false)..adjust(r.end, true);
            }
            if !t.data.loading.get() {
                t.set_dirty(true);
            }
            t.data.parser_timer.start(PARSER_DELAY, None, move || {
                if let Some(t) = FlatSyntaxTextArea::of(c) {
                    t.parse();
                }
            });
        }));
        c.on_selection(move |c| {
            if let Some(t) = FlatSyntaxTextArea::of(c) {
                t.data.occurrences_timer.start(MARK_OCCURRENCES_DELAY, None, move || {
                    if let Some(t) = FlatSyntaxTextArea::of(c) {
                        t.update_occurrences();
                    }
                });
            }
        });
        t
    }

    pub fn support(&self) -> &Rc<PropertiesSupport> {
        &self.data.properties_support
    }

    //---- theme ----

    /// Updates colors and font from UI defaults.
    pub fn update_theme(&self, font: &Font) {
        let color = |key: &str| ui_manager::get_color(&format!("FlatThemeEditorPane.{key}"));
        self.set_background(color("background"));
        for (prop, key) in [("caretColor", "caretColor"), ("selectionColor", "selectionBackground")] {
            self.set_prop(prop, color(key).map_or(Value::Null, Value::color));
        }
        *self.data.colors.borrow_mut() = Colors {
            current_line: color("currentLineHighlight"),
            mark_all: color("markAllHighlightColor"),
            mark_occurrences: color("markOccurrencesColor"),
            matched_bracket_background: color("matchedBracketBackground"),
            matched_bracket_border: color("matchedBracketBorderColor"),
        };

        // syntax
        let styles = [
            ("property", TokenType::Property),
            ("variable", TokenType::Variable),
            ("number", TokenType::Number),
            ("color", TokenType::Color),
            ("string", TokenType::String),
            ("function", TokenType::Function),
            ("type", TokenType::Type),
            ("reservedWord", TokenType::ReservedWord),
            ("literalBoolean", TokenType::Boolean),
            ("operator", TokenType::Operator),
            ("separator", TokenType::Separator),
            ("whitespace", TokenType::Whitespace),
            ("comment", TokenType::Comment),
        ];
        *self.data.styles.borrow_mut() = styles
            .into_iter()
            .map(|(name, t)| {
                let style = TokenStyle {
                    foreground: color(&format!("style.{name}")),
                    background: color(&format!("style.{name}.background")),
                    italic: ui_manager::get_bool(&format!("FlatThemeEditorPane.style.{name}.italic")),
                };
                (t, style)
            })
            .collect();
        self.set_font(Some(font.clone()));
        self.repaint();
    }

    pub fn is_use_color_of_color_tokens(&self) -> bool {
        self.data.use_color_of_color_tokens.get()
    }
    /// Uses the color of color tokens as background of the token.
    pub fn set_use_color_of_color_tokens(&self, v: bool) {
        self.data.use_color_of_color_tokens.set(v);
        self.repaint();
    }

    fn parse_color(&self, text: &str) -> Option<Color> {
        *self.data.parsed_colors.borrow_mut().entry(text.to_string()).or_insert_with(|| loader::parse_color(text).ok())
    }

    fn token_colors(&self, t: &Token, text: &str, current_line: bool) -> (Option<Color>, Option<Color>) {
        let styles = self.data.styles.borrow();
        let style = styles.get(&t.token_type);
        let (fg, bg) = (style.and_then(|s| s.foreground).or(self.foreground()), style.and_then(|s| s.background));
        if self.is_use_color_of_color_tokens() && t.token_type == TokenType::Color {
            if let Some(c) = self.parse_color(text) {
                if current_line {
                    return (fg, Some(c));
                }
                let luminance = (c.red().max(c.green()).max(c.blue()) + c.red().min(c.green()).min(c.blue())) / 2;
                return (Some(if luminance > 164 || c.alpha() < 96 { Color::BLACK } else { Color::WHITE }), Some(c));
            }
        }
        (fg, bg)
    }

    //---- text ----

    pub fn doc(&self) -> Rc<flatlaf::swing::document::Document> {
        self.document().unwrap()
    }
    pub fn text_range(&self, r: Range<usize>) -> String {
        self.doc().text_range(r.start, r.end)
    }
    pub fn line_starts(&self) -> Rc<Vec<usize>> {
        self.data.lines.starts(&self.doc())
    }
    pub fn line_of_offset(&self, offset: usize) -> usize {
        self.line_starts().partition_point(|s| *s <= offset) - 1
    }
    /// Range of a line without line break.
    pub fn line_range(&self, line: usize) -> Range<usize> {
        let starts = self.line_starts();
        let start = starts[line.min(starts.len() - 1)];
        start..starts.get(line + 1).map_or(self.doc().len(), |n| n - 1)
    }

    /// Replaces a range and moves the caret behind the inserted text.
    pub fn replace_range(&self, text: &str, range: Range<usize>) {
        let doc = self.doc();
        let rest = doc.len() - range.end;
        if doc.replace(range.start, range.len(), text) {
            text::move_caret(self.component, doc.len() - rest, false);
        }
    }

    /// Selects a range. If it is not visible, the text area is scrolled so that the range is in the center.
    pub fn select_and_possibly_center(&self, range: Range<usize>) {
        let c = self.component;
        text::move_caret(c, range.start, false);
        // moving the caret scrolls the view only as much as necessary
        let visible = visible_rect(c);
        let (r, r2) = (text::model_to_view(c, range.start), text::model_to_view(c, range.end));
        text::move_caret(c, range.end, true);
        if r.y < visible.y || r2.y + r2.height > visible.y + visible.height {
            let y = (r.y - (visible.height - r.height) / 2).max(0);
            let width = (r2.x - r.x).clamp(1, visible.width.max(1));
            scroll::scroll_rect_to_visible(c, Rectangle::new(r.x, y, width, visible.height));
        }
    }

    /// Tokens of all lines.
    pub fn tokens(&self) -> Rc<Vec<Vec<Token>>> {
        let doc = self.doc();
        let mut cache = self.data.tokens.borrow_mut();
        match &*cache {
            Some((version, tokens)) if *version == doc.version() => tokens.clone(),
            _ => {
                let mut state = LineState::default();
                let tokens: Rc<Vec<Vec<Token>>> = Rc::new(doc.with_chars(|text| {
                    let line = |l: &[char]| {
                        let (tokens, next) = tokenize_line(l, state);
                        state = next;
                        tokens
                    };
                    text.split(|c| *c == '\n').map(line).collect()
                }));
                *cache = Some((doc.version(), tokens.clone()));
                tokens
            }
        }
    }

    /// The token that contains the char at an offset and its range in the document.
    pub fn token_at(&self, offset: usize) -> Option<(TokenType, Range<usize>)> {
        let line = self.line_of_offset(offset);
        let start = self.line_starts()[line];
        let tokens = self.tokens();
        let t = tokens[line].iter().find(|t| t.range.contains(&(offset - start)))?;
        Some((t.token_type, start + t.range.start..start + t.range.end))
    }

    //---- highlights ----

    /// Adds a function that is invoked if highlighted ranges or notices have changed.
    pub fn on_marks_changed(&self, f: impl Fn() + 'static) {
        self.data.marks_listeners.borrow_mut().push(Rc::new(f));
    }
    fn marks_changed(&self) {
        self.repaint();
        for l in self.data.marks_listeners.borrow().clone() {
            l();
        }
    }

    /// Ranges that are highlighted by a search.
    pub fn mark_all_ranges(&self) -> Vec<Range<usize>> {
        self.data.mark_all.borrow().clone()
    }
    pub fn set_mark_all_ranges(&self, ranges: Vec<Range<usize>>) {
        if self.data.mark_all.replace(ranges.clone()) != ranges {
            self.marks_changed();
        }
    }
    pub fn mark_all_color(&self) -> Option<Color> {
        self.data.colors.borrow().mark_all
    }

    /// Ranges that are outlined while the user enters the parameters of a function.
    pub fn parameter_ranges(&self) -> Vec<Range<usize>> {
        self.data.parameter_ranges.borrow().clone()
    }
    pub fn set_parameter_ranges(&self, ranges: Vec<Range<usize>>) {
        *self.data.parameter_ranges.borrow_mut() = ranges;
        self.repaint();
    }
    /// Other places where the token at the caret is used.
    pub fn occurrences(&self) -> Vec<Range<usize>> {
        self.data.occurrences.borrow().clone()
    }
    pub fn mark_occurrences_color(&self) -> Option<Color> {
        self.data.colors.borrow().mark_occurrences
    }

    /// Marks all occurrences of the token at the caret.
    pub fn update_occurrences(&self) {
        let dot = self.caret_position();
        let valid = |t: &(TokenType, Range<usize>)| t.0.is_mark_occurrences();
        // use token before caret if caret is at end of token
        let at_line_start = self.line_starts().binary_search(&dot).is_ok();
        let token = self.token_at(dot).filter(valid).or_else(|| if at_line_start { None } else { self.token_at(dot - 1).filter(valid) });

        let mut ranges = Vec::new();
        if let Some((token_type, range)) = token {
            let starts = self.line_starts();
            let tokens = self.tokens();
            self.doc().with_chars(|text| {
                let word = &text[range];
                for (start, tokens) in starts.iter().zip(tokens.iter()) {
                    let same = |t: &&Token| t.token_type == token_type && text[start + t.range.start..start + t.range.end] == *word;
                    ranges.extend(tokens.iter().filter(same).map(|t| start + t.range.start..start + t.range.end));
                }
            });
            // mark only if token occurs more than once
            if ranges.len() < 2 {
                ranges.clear();
            }
        }
        if self.data.occurrences.replace(ranges.clone()) != ranges {
            self.marks_changed();
        }
    }

    pub fn notices(&self) -> Vec<ParserNotice> {
        self.data.notices.borrow().clone()
    }

    /// Checks the text.
    pub fn parse(&self) {
        let starts = self.line_starts();
        let mut notices = Vec::new();
        for (line, tokens) in self.tokens().iter().enumerate() {
            for t in tokens.iter().filter(|t| t.token_type == TokenType::Color) {
                let range = starts[line] + t.range.start..starts[line] + t.range.end;
                if self.parse_color(&self.text_range(range.clone())).is_none() {
                    notices.push(ParserNotice { message: "Invalid color.\n\nUse #RRGGBB, #RRGGBBAA, #RGB or #RGBA", line, range });
                }
            }
        }
        if self.data.notices.replace(notices.clone()) != notices {
            self.marks_changed();
        }
    }

    /// Offsets of the bracket at the caret and of the matching bracket.
    pub fn matching_brackets(&self) -> Option<(usize, usize)> {
        let dot = self.caret_position();
        self.doc().with_chars(|text| {
            // check char before caret first
            let is_bracket = |i: &usize| text.get(*i).is_some_and(|c| "()[]{}".contains(*c));
            let pos = dot.checked_sub(1).filter(is_bracket).or_else(|| Some(dot).filter(is_bracket))?;
            let ch = text[pos];
            let (other, forward) = match ch {
                '(' => (')', true),
                '[' => (']', true),
                '{' => ('}', true),
                ')' => ('(', false),
                ']' => ('[', false),
                _ => ('{', false),
            };
            let bracket_type = self.token_at(pos)?.0;
            let mut level = 0;
            let mut i = pos;
            loop {
                i = if forward { i + 1 } else { i.checked_sub(1)? };
                let c = *text.get(i)?;
                if (c == ch || c == other) && self.token_at(i).is_some_and(|t| t.0 == bracket_type) {
                    if c == ch {
                        level += 1;
                    } else if level == 0 {
                        return Some((pos, i));
                    } else {
                        level -= 1;
                    }
                }
            }
        })
    }

    //---- input ----

    pub fn is_overwrite_mode(&self) -> bool {
        self.data.overwrite.get()
    }
    pub fn set_overwrite_mode(&self, v: bool) {
        self.data.overwrite.set(v);
    }

    /// Performs an action by name.
    pub fn perform_action(&self, action: &str) -> bool {
        actions::perform(self, action) || text::perform_action(self.component, action)
    }

    //---- file ----

    pub fn file(&self) -> Option<PathBuf> {
        self.data.file.borrow().clone()
    }
    pub fn file_name(&self) -> String {
        self.file().and_then(|f| f.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default()
    }

    /// Whether the text was modified since it was loaded or saved.
    pub fn is_dirty(&self) -> bool {
        self.data.dirty.get()
    }
    fn set_dirty(&self, dirty: bool) {
        let old = self.data.dirty.replace(dirty);
        if old != dirty {
            self.fire_property_change(DIRTY_PROPERTY, &old.into(), &dirty.into());
        }
    }

    pub fn load(&self, file: &Path) -> io::Result<()> {
        let data = std::fs::read(file)?;
        let text = String::from_utf8_lossy(&data);
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        if let Some(i) = text.find('\n') {
            self.data.line_separator.set(if text[..i].ends_with('\r') { "\r\n" } else { "\n" });
        }
        *self.data.file.borrow_mut() = Some(file.to_path_buf());
        self.support().set_file_name(&self.file_name());

        self.data.loading.set(true);
        let doc = self.doc();
        doc.set_text(text);
        doc.discard_all_edits();
        self.data.loading.set(false);
        self.set_caret_position(0);
        self.sync_last_save_or_load_time();
        self.set_dirty(false);
        self.parse();
        Ok(())
    }

    /// Loads the file again. The changes can not be undone.
    pub fn reload(&self) -> io::Result<()> {
        match self.file() {
            Some(f) => self.load(&f),
            None => Ok(()),
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let Some(file) = self.file() else { return Ok(()) };
        let mut text = self.doc().text();
        if self.data.line_separator.get() != "\n" {
            text = text.replace('\n', self.data.line_separator.get());
        }
        std::fs::write(&file, text)?;
        self.sync_last_save_or_load_time();
        self.set_dirty(false);
        Ok(())
    }

    pub fn is_modified_outside_editor(&self) -> bool {
        self.file().is_some_and(|f| modification_time(&f) != self.data.last_save_or_load.get())
    }
    pub fn sync_last_save_or_load_time(&self) {
        self.data.last_save_or_load.set(self.file().and_then(|f| modification_time(&f)));
    }

    //---- painting ----

    fn is_current_line_highlighted(&self) -> bool {
        !self.is_use_color_of_color_tokens()
    }

    fn paint_text(&self, g: &mut Graphics2D) {
        let c = self.component;
        let (layout, o): (Rc<TextLayout>, Point) = text::view(c);
        let clip = g.clip_bounds().unwrap_or(c.local_bounds());
        let colors = self.data.colors.borrow();
        let (sel_start, sel_end) = (self.selection_start(), self.selection_end());
        let dot = self.caret_position();
        let visible = |y: i32, h: i32| y + h >= clip.y && y <= clip.y + clip.height;
        let row_of = |offset: usize| layout.rows.partition_point(|r| r.start <= offset).saturating_sub(1);

        // current line
        if let (true, Some(color), Some(r)) = (self.is_current_line_highlighted(), colors.current_line, layout.rows.get(row_of(dot))) {
            g.set_color(color);
            g.fill_rect(clip.x, o.y + r.y, clip.width, r.height);
        }

        // occurrences and search results
        for (ranges, color) in [(&self.data.occurrences, colors.mark_occurrences), (&self.data.mark_all, colors.mark_all)] {
            let Some(color) = color else { continue };
            g.set_color(color);
            for range in ranges.borrow().iter() {
                for r in &layout.rows[row_of(range.start)..=row_of(range.end)] {
                    if visible(o.y + r.y, r.height) {
                        let (x1, x2) = (r.x_of(range.start.max(r.start)) as i32, r.x_of(range.end.min(r.end)) as i32);
                        g.fill_rect(o.x + x1, o.y + r.y, x2 - x1, r.height);
                    }
                }
            }
        }

        // matching brackets
        if let Some((a, b)) = self.matching_brackets() {
            for pos in [a, b] {
                let (r, r2) = (text::model_to_view(c, pos), text::model_to_view(c, pos + 1));
                let w = r2.x - r.x;
                if let Some(color) = colors.matched_bracket_background {
                    g.set_color(color);
                    g.fill_rect(r.x, r.y, w, r.height);
                }
                if let Some(color) = colors.matched_bracket_border {
                    g.set_color(color);
                    g.draw_rect(r.x, r.y, w, r.height - 1);
                }
            }
        }

        // tokens
        let font = c.font_or_default();
        let italic = font.derive_style(Font::ITALIC);
        let selection_color = self.prop("selectionColor").as_color();
        let starts = self.line_starts();
        let tokens = self.tokens();
        let caret_line = self.line_of_offset(dot);
        let doc = self.doc();
        for (line, r) in layout.rows.iter().enumerate() {
            let y = o.y + r.y;
            if !visible(y, r.height) {
                continue;
            }
            let start = starts[line];
            let texts: Vec<String> = tokens[line].iter().map(|t| doc.text_range(start + t.range.start, start + t.range.end)).collect();
            let x_of = |i: usize| o.x as f32 + r.x_of(start + i);
            let current_line = sel_start == sel_end && line == caret_line && self.is_current_line_highlighted();
            let token_colors: Vec<_> = tokens[line].iter().zip(&texts).map(|(t, s)| self.token_colors(t, s, current_line)).collect();
            for (t, (_, bg)) in tokens[line].iter().zip(&token_colors) {
                if let Some(bg) = bg {
                    let (x1, x2) = (x_of(t.range.start) as i32, x_of(t.range.end) as i32);
                    g.set_color(*bg);
                    g.fill_rect(x1, y, x2 - x1, r.height);
                }
            }
            // selection
            let (a, b) = (sel_start.max(r.start), sel_end.min(r.end));
            if a < b {
                if let Some(color) = selection_color {
                    let (x1, x2) = (r.x_of(a) as i32, r.x_of(b) as i32);
                    g.set_color(color);
                    g.fill_rect(o.x + x1, y, x2 - x1, r.height);
                }
            }
            for ((t, text), (fg, _)) in tokens[line].iter().zip(&texts).zip(&token_colors) {
                if t.token_type == TokenType::Whitespace {
                    continue;
                }
                let style_italic = self.data.styles.borrow().get(&t.token_type).is_some_and(|s| s.italic);
                g.set_font(if style_italic { &italic } else { &font });
                g.set_color(fg.unwrap_or(Color::BLACK));
                // tabs may be used in comments and types
                let mut offset = t.range.start;
                for part in text.split('\t') {
                    if !part.is_empty() {
                        g.draw_string(part, x_of(offset).floor(), (y + r.ascent) as f32);
                    }
                    offset += part.chars().count() + 1;
                }
            }
        }

        // outline parameters
        let parameter_ranges = self.data.parameter_ranges.borrow();
        g.set_color(Color::GRAY);
        for range in parameter_ranges.iter() {
            let r = &layout.rows[row_of(range.start)];
            if range.end <= r.end && visible(o.y + r.y, r.height) {
                let (x1, x2) = (r.x_of(range.start) as i32, r.x_of(range.end) as i32);
                g.draw_rect(o.x + x1, o.y + r.y, (x2 - x1 - 1).max(0), r.height - 1);
            }
        }
        // position of the caret after the parameters are entered
        if let Some(end) = parameter_ranges.last().map(|r| r.end + 1) {
            let r = &layout.rows[row_of(end)];
            g.set_color(Color::rgb(0, 180, 0));
            g.fill_rect(o.x + r.x_of(end.min(r.end)) as i32, o.y + r.y, 1, r.height + 1);
        }

        // underline problems
        g.set_color(ParserNotice::COLOR);
        for n in self.data.notices.borrow().iter() {
            let r = &layout.rows[row_of(n.range.start)];
            let y = o.y + r.y + r.height - 3;
            if n.range.is_empty() || n.range.end > r.end || !visible(y, 1) {
                continue;
            }
            let (x1, x2) = (o.x + r.x_of(n.range.start) as i32, o.x + r.x_of(n.range.end) as i32);
            for x in x1..=x2 {
                g.fill_rect(x, y + [1, 0, -1, 0][(x - x1) as usize % 4], 1, 1);
            }
        }
    }
}

/// UI delegate that paints tokens.
struct SyntaxTextAreaUI {
    base: FlatTextAreaUI,
}

impl SyntaxTextAreaUI {
    fn handle_key(&self, t: &FlatSyntaxTextArea, e: &flatlaf::ui::event::KeyEvent) -> bool {
        match e.kind {
            KeyEventKind::Pressed => {
                let key = e.key_stroke();
                if let Some(a) = actions::action_for_key(&key) {
                    return t.perform_action(a);
                }
                // some default actions work different
                let action = lookup_action("TextArea.focusInputMap", &key);
                action.is_some_and(|a| actions::perform(t, &a))
            }
            KeyEventKind::Typed => {
                let Some(ch) = e.ch else { return false };
                if e.modifiers & (modifiers::CTRL | modifiers::ALT | modifiers::META) != 0 || ch.is_control() || !t.is_editable() || !t.is_enabled() {
                    return false;
                }
                actions::type_char(t, ch)
            }
            KeyEventKind::Released => false,
        }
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
        let Some(t) = FlatSyntaxTextArea::of(c) else { return };
        if let Some(bg) = c.background() {
            g.set_color(bg);
            g.fill_rect(0, 0, c.width(), c.height());
        }
        g.with_saved(|g| t.paint_text(g));
        text::paint_text_caret(g, c);
        g.with_saved(|g| overlay::paint(g, &t));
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
        let Some(t) = FlatSyntaxTextArea::of(c) else { return false };
        let handled = match e {
            Event::Key(k) => self.handle_key(&t, k),
            Event::Mouse(m) if m.popup_trigger => {
                actions::show_popup_menu(&t, m.x, m.y);
                true
            }
            _ => false,
        };
        if handled || self.base.handle_event(c, e) {
            if let Event::Mouse(m) = e {
                // words are different from normal text areas
                if m.kind == MouseEventKind::Pressed && m.button == MouseButton::Left && m.click_count == 2 {
                    t.set_caret_position(text::view_to_model(c, m.x, m.y));
                    t.perform_action("select-word");
                }
            }
            return true;
        }
        false
    }
    fn tooltip_text(&self, c: Component, x: i32, y: i32) -> Option<String> {
        let t = FlatSyntaxTextArea::of(c)?;
        let offset = text::view_to_model(c, x, y);
        let notice = t.data.notices.borrow().iter().find(|n| n.range.contains(&offset)).map(|n| n.message.to_string());
        notice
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

/// Height of a line of a text area.
pub fn line_height(c: Component) -> i32 {
    text::text_layout(c, 0).rows.first().map_or(1, |r| r.height.max(1))
}
