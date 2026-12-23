//! The text area (`RTextArea` and `RSyntaxTextArea`).

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use flatlaf::graphics::{FontMetrics, Image};
use flatlaf::swing::document::{Document, DocumentEvent};
use flatlaf::swing::text::{self, LineStyler, StyledRun};
use flatlaf::ui::event::modifiers;
use flatlaf::ui::timer::Timer;
use flatlaf::ui::component::Cursor;
use flatlaf::ui::event::{MouseEvent, MouseEventKind};
use flatlaf::{fonts, Color, Component, Font, Point, Rectangle, Value};

use crate::actions::ActionState;
use crate::fold::{FoldManager, FoldState};
use crate::gutter::Gutter;
use crate::occurrences;
use crate::painting::SyntaxTextAreaUI;
use crate::parser::ParserState;
use crate::scheme::SyntaxScheme;
use crate::syntax::{Position, Positions, TokenLine, TokenRef, Tokens};
use crate::token::{self as t, TokenType};
use crate::tips::Tips;
use crate::token_maker::{token_maker, TokenMaker, SYNTAX_STYLE_NONE};

/// Is fired if the folds were updated.
pub const FOLDS_UPDATED_PROPERTY: &str = "FoldsUpdated";
pub const MARK_ALL_COLOR_PROPERTY: &str = "RTA.markAllColor";
pub const MARK_ALL_OCCURRENCES_CHANGED_PROPERTY: &str = "RTA.markAllOccurrencesChanged";
pub const MARKED_OCCURRENCES_CHANGED_PROPERTY: &str = "RSTA.markedOccurrencesChanged";
pub const PARSER_NOTICES_PROPERTY: &str = "RSTA.parserNotices";
pub const SYNTAX_SCHEME_PROPERTY: &str = "RSTA.syntaxScheme";
pub const SYNTAX_STYLE_PROPERTY: &str = "RSTA.syntaxStyle";
pub const TAB_LINE_COLOR_PROPERTY: &str = "RSTA.tabLineColor";
pub const CURRENT_LINE_HIGHLIGHT_COLOR_PROPERTY: &str = "RTA.currentLineHighlightColor";
pub const BACKGROUND_IMAGE_PROPERTY: &str = "background.image";

/// Defines `bool` options with getter, setter, name of the property and default value.
macro_rules! options {
    ($($(#[$m:meta])* $name:ident, $setter:ident, $constant:ident = $property:literal, $default:literal, $effect:ident;)*) => {
        $(pub const $constant: &str = $property;)*
        struct Options { $($name: Cell<bool>,)* }
        impl Default for Options {
            fn default() -> Options {
                Options { $($name: Cell::new($default),)* }
            }
        }
        impl RSyntaxTextArea {
            $(
                $(#[$m])*
                pub fn $name(&self) -> bool {
                    self.data.options.$name.get()
                }
                pub fn $setter(&self, v: bool) {
                    if self.data.options.$name.replace(v) != v {
                        self.$effect();
                        self.fire_property_change($constant, &(!v).into(), &v.into());
                    }
                }
            )*
        }
    };
}

options! {
    /// Whether the matching bracket "grows" and "shrinks" shortly.
    is_bracket_matching_animated, set_bracket_matching_animated, ANIMATE_BRACKET_MATCHING_PROPERTY = "RSTA.animateBracketMatching", true, nop;
    /// Whether a new line is indented like the previous one.
    is_auto_indent_enabled, set_auto_indent_enabled, AUTO_INDENT_PROPERTY = "RSTA.autoIndent", true, nop;
    /// Whether the bracket that belongs to the one at the caret is highlighted.
    is_bracket_matching_enabled, set_bracket_matching_enabled, BRACKET_MATCHING_PROPERTY = "RSTA.bracketMatching", true, bracket_option_changed;
    /// Whether white space of lines without other text is removed if Enter is pressed.
    is_clear_whitespace_lines_enabled, set_clear_whitespace_lines_enabled, CLEAR_WHITESPACE_LINES_PROPERTY = "RSTA.clearWhitespaceLines", true, nop;
    /// Whether `}` is added if Enter is pressed after `{`.
    is_closing_curly_braces, set_closing_curly_braces, CLOSE_CURLY_BRACES_PROPERTY = "RSTA.closeCurlyBraces", true, nop;
    /// Whether the closing tag is completed if `</` was typed.
    is_closing_markup_tags, set_closing_markup_tags, CLOSE_MARKUP_TAGS_PROPERTY = "RSTA.closeMarkupTags", true, nop;
    /// Whether the end of lines is shown.
    are_eol_markers_visible, set_eol_markers_visible, EOL_VISIBLE_PROPERTY = "RSTA.eolMarkersVisible", false, relayout;
    /// Whether tooltips of problems get a window, which can be focused, if F2 is pressed.
    is_using_focusable_tips, set_using_focusable_tips, FOCUSABLE_TIPS_PROPERTY = "RSTA.focusableTips", true, nop;
    /// Whether other languages (e.g. CSS in HTML) have a background color.
    is_highlighting_secondary_languages, set_highlighting_secondary_languages, HIGHLIGHT_SECONDARY_LANGUAGES_PROPERTY = "RSTA.highlightSecondaryLanguages", true, repaint_all;
    /// Whether links can be clicked while Ctrl (macOS: Command) is pressed.
    are_hyperlinks_enabled, set_hyperlinks_enabled, HYPERLINKS_ENABLED_PROPERTY = "RSTA.hyperlinksEnabled", true, repaint_all;
    /// Whether typing a bracket or quote inserts also the closing one or encloses the selection.
    is_inserting_paired_chars, set_inserting_paired_chars, INSERT_PAIRED_CHARS_PROPERTY = "RSTA.insertPairedChars", true, nop;
    /// Whether other occurrences of the token at the caret are highlighted.
    is_marking_occurrences, set_marking_occurrences, MARK_OCCURRENCES_PROPERTY = "RSTA.markOccurrences", false, mark_occurrences_option_changed;
    /// Whether also the bracket at the caret is highlighted.
    is_painting_matched_bracket_pair, set_painting_matched_bracket_pair, PAINT_MATCHED_BRACKET_PAIR_PROPERTY = "RSTA.paintMatchedBracketPair", false, bracket_option_changed;
    /// Whether lines at the tab positions of the indentation are shown.
    is_painting_tab_lines, set_painting_tab_lines, TAB_LINES_PROPERTY = "RSTA.tabLines", false, repaint_all;
    /// Whether selected text has the color "selectedTextColor".
    is_using_selected_text_color, set_using_selected_text_color, USE_SELECTED_TEXT_COLOR_PROPERTY = "RSTA.useSelectedTextColor", false, repaint_all;
    /// Whether spaces and tabs are visible.
    is_whitespace_visible, set_whitespace_visible, VISIBLE_WHITESPACE_PROPERTY = "RSTA.visibleWhitespace", false, repaint_all;
    is_current_line_highlighted, set_current_line_highlighted, HIGHLIGHT_CURRENT_LINE_PROPERTY = "RTA.currentLineHighlight", true, repaint_all;
    /// Whether the color of the current line changes to the background color at the right side.
    is_current_line_highlight_faded, set_current_line_highlight_faded, CURRENT_LINE_HIGHLIGHT_FADE_PROPERTY = "RTA.currentLineHighlightFade", false, repaint_all;
    has_rounded_selection_edges, set_rounded_selection_edges, ROUNDED_SELECTION_PROPERTY = "RTA.roundedSelection", false, repaint_all;
    /// Whether searching for the next or previous occurrence of the selected text marks all occurrences.
    is_marking_all_on_occurrence_searches, set_marking_all_on_occurrence_searches, MARK_ALL_ON_OCCURRENCE_SEARCHES_PROPERTY = "RTA.markAllOnOccurrenceSearches", true, nop;
    /// Whether a line at the right margin is shown.
    is_margin_line_enabled, set_margin_line_enabled, MARGIN_LINE_PROPERTY = "RTA.marginLine", false, repaint_all;
    /// Whether tabs are replaced by spaces if they are typed or pasted.
    are_tabs_emulated, set_tabs_emulated, TABS_EMULATED_PROPERTY = "RTA.tabsEmulated", false, nop;
    /// Whether to show the line of the matching bracket in a popup window if it is above the visible area.
    is_showing_matched_bracket_popup, set_showing_matched_bracket_popup, MATCHED_BRACKET_POPUP_PROPERTY = "RSTA.matchedBracketPopup", true, nop;
    /// Whether occurrences have a border.
    is_painting_mark_occurrences_border, set_painting_mark_occurrences_border, MARK_OCCURRENCES_BORDER_PROPERTY = "RSTA.markOccurrencesBorder", false, repaint_all;
}

/// Defines colors with getter, setter, optional property and default value.
macro_rules! colors {
    ($($(#[$m:meta])* $name:ident, $setter:ident, $property:expr, $default:expr;)*) => {
        struct Colors { $($name: Cell<Color>,)* }
        impl Default for Colors {
            fn default() -> Colors {
                Colors { $($name: Cell::new($default),)* }
            }
        }
        impl RSyntaxTextArea {
            $(
                $(#[$m])*
                pub fn $name(&self) -> Color {
                    self.data.colors.$name.get()
                }
                pub fn $setter(&self, v: Color) {
                    let old = self.data.colors.$name.replace(v);
                    if old != v {
                        self.repaint();
                        if let Some(name) = $property {
                            let name: &str = name;
                            self.fire_property_change(name, &old.into(), &v.into());
                        }
                    }
                }
            )*
        }
    };
}

colors! {
    current_line_highlight_color, set_current_line_highlight_color, Some(CURRENT_LINE_HIGHLIGHT_COLOR_PROPERTY), Color::rgb(255, 255, 170);
    margin_line_color, set_margin_line_color, None, Color::rgb(255, 224, 224);
    mark_all_highlight_color, set_mark_all_highlight_color, Some(MARK_ALL_COLOR_PROPERTY), Color::rgb(0xff, 0xc8, 0);
    mark_occurrences_color, set_mark_occurrences_color, None, Color::rgb(224, 224, 224);
    matched_bracket_border_color, set_matched_bracket_border_color, None, Color::rgb(0, 0, 128);
    hyperlink_foreground, set_hyperlink_foreground, None, Color::BLUE;
    tab_line_color, set_tab_line_color, Some(TAB_LINE_COLOR_PROPERTY), Color::GRAY;
}

/// What happens to the text after the caret if a char is typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextMode {
    Insert,
    Overwrite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaretStyle {
    VerticalLine,
    Underline,
    Block,
    BlockBorder,
    ThickVerticalLine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HyperlinkEventKind {
    Entered,
    Exited,
    Activated,
}

/// Is sent if the mouse is moved over a link while Ctrl (macOS: Command) is pressed, or if a link is clicked.
#[derive(Clone, Debug, PartialEq)]
pub struct HyperlinkEvent {
    pub kind: HyperlinkEventKind,
    /// The address, or another description for links of a [`LinkGenerator`].
    pub url: Option<String>,
}

/// A location in the text that is a link although its token is not an address.
#[derive(Clone)]
pub struct GeneratedLink {
    /// Offset of the token.
    pub source_offset: usize,
    /// Is run if the link is clicked. It may handle the click or return an event for the listeners.
    pub execute: Rc<dyn Fn(&RSyntaxTextArea) -> Option<HyperlinkEvent>>,
}

/// Makes links of parts of the text, e.g. to jump to the declaration of a variable.
pub type LinkGenerator = Rc<dyn Fn(&RSyntaxTextArea, usize) -> Option<GeneratedLink>>;
pub type HyperlinkListener = Rc<dyn Fn(&RSyntaxTextArea, &HyperlinkEvent)>;
/// Gets the first and last line of the active range, or `None` if there is none.
pub type ActiveLineRangeListener = Rc<dyn Fn(Option<(usize, usize)>)>;
pub type ToolTipSupplier = Rc<dyn Fn(&RSyntaxTextArea, Point) -> Option<String>>;

/// A highlighted line. Is removed by [`RSyntaxTextArea::remove_line_highlight`].
#[derive(Clone)]
pub struct LineHighlight(Rc<(Position, Color)>);

impl LineHighlight {
    pub fn offset(&self) -> usize {
        self.0.0.offset()
    }
    pub fn color(&self) -> Color {
        self.0.1
    }
}

/// The brackets that are highlighted.
#[derive(Default)]
pub(crate) struct Brackets {
    /// offsets of the bracket at the caret and of the matching one
    pub offsets: Cell<Option<(usize, usize)>>,
    /// Number of pixels that the rectangle is enlarged currently.
    pub growth: Cell<i32>,
    pulse: Cell<u32>,
}

#[derive(Default)]
pub(crate) struct Links {
    scanning: Cell<bool>,
    pub hovered_offset: Cell<Option<usize>>,
    pub generated: RefCell<Option<GeneratedLink>>,
}

pub struct TextAreaData {
    options: Options,
    colors: Colors,
    matched_bracket_background: Cell<Option<Color>>,
    secondary_language_backgrounds: Cell<[Option<Color>; 3]>,
    background_image: RefCell<Option<Image>>,
    margin_line_position: Cell<i32>,
    right_hand_side_correction: Cell<i32>,
    text_mode: Cell<TextMode>,
    caret_styles: Cell<[CaretStyle; 2]>,
    style: RefCell<String>,
    scheme: RefCell<Rc<SyntaxScheme>>,
    line_metrics: Cell<(i32, i32)>,
    tokens: RefCell<Tokens>,
    positions: Positions,
    version: Cell<u64>,
    document_listeners: Cell<(u64, u64)>,
    folds: FoldState,
    parsers: ParserState,
    brackets: Brackets,
    bracket_timer: Timer,
    links: Links,
    link_mask: Cell<u32>,
    link_generator: RefCell<Option<LinkGenerator>>,
    hyperlink_listeners: RefCell<Vec<HyperlinkListener>>,
    line_range_listeners: RefCell<Vec<ActiveLineRangeListener>>,
    tool_tip_supplier: RefCell<Option<ToolTipSupplier>>,
    occurrences: RefCell<Vec<(Position, Position)>>,
    occurrences_timer: Timer,
    occurrences_delay: Cell<u64>,
    mark_all: RefCell<Vec<(Position, Position)>>,
    line_highlights: RefCell<Vec<LineHighlight>>,
    actions: ActionState,
    tips: Tips,
    gutter: Cell<Option<Component>>,
}

flatlaf::component_type! {
    /// A text area with syntax highlighting, code folding and many other features of source code editors.
    RSyntaxTextArea, TextAreaData
}

/// `Consolas` or another font with fixed width.
pub fn default_font() -> Font {
    let (families, size): (&[&str], f32) = if cfg!(target_os = "macos") { (&["Menlo", "Monaco"], 12.0) } else { (&["Consolas"], 13.0) };
    match families.iter().find(|f| fonts::family_exists(f)) {
        Some(f) => Font::new(f, Font::PLAIN, size),
        None => Font::new(Font::MONOSPACED, Font::PLAIN, 13.0),
    }
}

/// Fonts and visible lines for the layout of the text.
struct Styler(Component);

impl LineStyler for Styler {
    fn version(&self) -> u64 {
        RSyntaxTextArea::of(self.0).map_or(0, |a| a.data.version.get())
    }
    fn line_metrics(&self) -> (i32, i32) {
        RSyntaxTextArea::of(self.0).map_or((1, 1), |a| a.data.line_metrics.get())
    }
    fn tab_width(&self) -> f32 {
        let Some(a) = RSyntaxTextArea::of(self.0) else { return 1.0 };
        (FontMetrics::new(&a.font_or_default()).char_width(' ') * a.tab_size() as i32) as f32
    }
    fn is_line_hidden(&self, line: usize) -> bool {
        RSyntaxTextArea::of(self.0).is_some_and(|a| a.fold_manager().is_line_hidden(line))
    }
    fn runs(&self, line: usize, _text: &[char]) -> Rc<[StyledRun]> {
        let Some(a) = RSyntaxTextArea::of(self.0) else { return Rc::new([]) };
        let mut tokens = a.data.tokens.borrow_mut();
        if let Some(r) = tokens.runs(line) {
            return r;
        }
        let runs: Rc<[StyledRun]> = tokens.tokens(line).tokens.iter().map(|k| StyledRun { len: k.len(), font: a.font_for_token_type(k.token_type), style: None }).collect();
        tokens.set_runs(line, runs.clone());
        runs
    }
    /// Skips hidden lines.
    fn filter_dot(&self, dot: usize, old: usize) -> Option<usize> {
        let Some(a) = RSyntaxTextArea::of(self.0) else { return Some(dot) };
        let folds = a.fold_manager();
        let line = a.line_of_offset(dot);
        if !folds.is_line_hidden(line) || dot == old {
            return Some(dot);
        }
        if dot > old {
            let below = folds.visible_line_below(line);
            if below.is_none() {
                flatlaf::laf::provide_error_feedback(Some(self.0));
            }
            return below.map(|l| a.line_range(l).start);
        }
        Some(folds.visible_line_above(line).map_or(dot, |l| a.line_range(l).end))
    }
}

impl Default for RSyntaxTextArea {
    fn default() -> RSyntaxTextArea {
        RSyntaxTextArea::new("", 0, 0)
    }
}

impl RSyntaxTextArea {
    pub fn new(text: &str, rows: i32, columns: i32) -> RSyntaxTextArea {
        let c = Component::text_area("", rows, columns);
        c.set_font(Some(default_font()));
        c.set_background(Some(Color::WHITE));
        c.set_foreground(Some(Color::BLACK));
        c.set_prop("caretColor", Color::rgb(255, 51, 51));
        c.set_prop("selectionColor", Color::rgb(200, 200, 255));
        c.set_prop("tabSize", 5);
        c.set_prop("wrapStyleWord", true);
        c.put_client_property("caretBlinkRate", 500);
        let command = if cfg!(target_os = "macos") { modifiers::META } else { modifiers::CTRL };
        let a = RSyntaxTextArea::attach(
            c,
            TextAreaData {
                options: Options::default(),
                colors: Colors::default(),
                matched_bracket_background: Cell::new(Some(Color::rgb(234, 234, 255))),
                secondary_language_backgrounds: Cell::new([0xfff0cc, 0xdafeda, 0xffe0f0].map(|c| Some(Color::from_rgb_u32(c)))),
                background_image: RefCell::default(),
                margin_line_position: Cell::new(80),
                right_hand_side_correction: Cell::new(0),
                text_mode: Cell::new(TextMode::Insert),
                caret_styles: Cell::new([CaretStyle::ThickVerticalLine, CaretStyle::Block]),
                style: RefCell::new(SYNTAX_STYLE_NONE.into()),
                scheme: RefCell::new(Rc::new(SyntaxScheme::new(&default_font()))),
                line_metrics: Cell::new((1, 1)),
                tokens: RefCell::new(Tokens::new(token_maker(SYNTAX_STYLE_NONE), &[])),
                positions: Positions::default(),
                version: Cell::new(1),
                document_listeners: Cell::default(),
                folds: FoldState::default(),
                parsers: ParserState::default(),
                brackets: Brackets::default(),
                bracket_timer: Timer::new(),
                links: Links::default(),
                link_mask: Cell::new(command),
                link_generator: RefCell::default(),
                hyperlink_listeners: RefCell::default(),
                line_range_listeners: RefCell::default(),
                tool_tip_supplier: RefCell::default(),
                occurrences: RefCell::default(),
                occurrences_timer: Timer::new(),
                occurrences_delay: Cell::new(1000),
                mark_all: RefCell::default(),
                line_highlights: RefCell::default(),
                actions: ActionState::default(),
                tips: Tips::default(),
                gutter: Cell::new(None),
            },
        );
        a.update_line_metrics();
        a.listen_to_document();
        c.set_line_styler(Some(Rc::new(Styler(c))));
        c.set_ui_factory(|_| Rc::new(SyntaxTextAreaUI::new()));
        c.on_selection(|c| {
            if let Some(a) = RSyntaxTextArea::of(c) {
                a.caret_moved();
            }
        });
        c.add_property_listener(Rc::new(|c, name, old, _| {
            if let Some(a) = RSyntaxTextArea::of(c).filter(|_| name == "font") {
                a.font_changed(old.as_font());
            }
        }));
        c.set_size_filter(|c, _, mut d| {
            if let Some(a) = RSyntaxTextArea::of(c) {
                d.width += a.right_hand_side_correction();
                if a.are_eol_markers_visible() {
                    d.width += FontMetrics::new(&c.font_or_default()).char_width('\u{b6}');
                }
            }
            d
        });
        if !text.is_empty() {
            a.set_text(text);
        }
        a
    }

    //---- document ----

    pub fn doc(&self) -> Rc<Document> {
        self.component.document().unwrap()
    }
    /// Replaces the document. Folds, highlights and all undoable edits are removed.
    pub fn set_document(&self, doc: Rc<Document>) {
        let (first, last) = self.data.document_listeners.get();
        self.doc().remove_listener(first);
        self.doc().remove_listener(last);
        self.clear_marked_occurrences();
        self.clear_mark_all_highlights();
        self.remove_all_line_highlights();
        self.fold_manager().clear();
        let maker = self.token_maker();
        *self.data.tokens.borrow_mut() = doc.with_chars(|chars| Tokens::new(maker, chars));
        self.relayout();
        self.component.set_document(doc);
        self.listen_to_document();
        self.fold_manager().reparse();
        self.restart_parsing();
    }
    fn listen_to_document(&self) {
        let c = self.component;
        let doc = self.doc();
        doc.set_undo_enabled(true);
        doc.discard_all_edits();
        let listener = move |f: fn(&RSyntaxTextArea, &DocumentEvent)| {
            Rc::new(move |e: &DocumentEvent| {
                if let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() {
                    f(&a, e);
                }
            })
        };
        // tokens are needed by the listener of the component, which lays out the text
        let first = doc.add_first_listener(listener(|a, e| {
            a.data.positions.changed(e.offset, e.removed, e.inserted);
            a.doc().with_chars(|chars| a.data.tokens.borrow_mut().changed(chars, e.offset, e.removed, e.inserted));
        }));
        let last = doc.add_listener(listener(|a, e| {
            a.fold_manager().text_changed(e.offset, e.removed, e.inserted);
            a.restart_parsing();
        }));
        self.data.document_listeners.set((first, last));
    }
    /// The whole text.
    pub fn text(&self) -> String {
        self.doc().text()
    }
    /// Sets the whole text. This can be undone.
    pub fn set_text(&self, text: &str) {
        self.doc().set_text(text);
        self.set_caret_position(self.doc().len());
    }
    /// A location that moves with the text.
    pub fn create_position(&self, offset: usize) -> Position {
        self.data.positions.create(offset)
    }
    pub fn line_count(&self) -> usize {
        self.data.tokens.borrow().line_count()
    }
    pub fn line_of_offset(&self, offset: usize) -> usize {
        self.data.tokens.borrow().line_of(offset)
    }
    /// Offsets of a line without the line break.
    pub fn line_range(&self, line: usize) -> Range<usize> {
        self.data.tokens.borrow().line_range(line)
    }
    pub fn line_text(&self, line: usize) -> Vec<char> {
        let r = self.line_range(line);
        self.doc().with_chars(|chars| chars[r].to_vec())
    }
    pub fn caret_line_number(&self) -> usize {
        self.line_of_offset(self.caret_position())
    }
    pub fn caret_offset_from_line_start(&self) -> usize {
        self.caret_position() - self.line_range(self.caret_line_number()).start
    }
    /// Replaces a part of the text.
    pub fn replace_range(&self, text: &str, range: Range<usize>) {
        self.doc().replace(range.start, range.len(), text);
    }
    pub fn insert(&self, text: &str, offset: usize) {
        self.replace_range(text, offset..offset);
    }
    pub fn append(&self, text: &str) {
        self.insert(text, self.doc().len());
    }
    /// Replaces all tabs by as many spaces as the tab size.
    pub fn convert_tabs_to_spaces(&self) {
        self.convert("\t", &" ".repeat(self.tab_size()));
    }
    /// Replaces spaces by tabs.
    pub fn convert_spaces_to_tabs(&self) {
        self.convert(&" ".repeat(self.tab_size().max(1)), "\t");
    }
    fn convert(&self, from: &str, to: &str) {
        let caret = self.caret_position();
        self.doc().set_text(&self.text().replace(from, to));
        self.set_caret_position(caret.min(self.doc().len()));
    }

    //---- undo ----

    pub fn undo_last_action(&self) {
        if let Some(caret) = self.doc().undo() {
            self.set_caret_position(caret);
        }
        self.clear_marked_occurrences();
    }
    pub fn redo_last_action(&self) {
        if let Some(caret) = self.doc().redo() {
            self.set_caret_position(caret);
        }
        self.clear_marked_occurrences();
    }
    pub fn can_undo(&self) -> bool {
        self.doc().can_undo()
    }
    pub fn can_redo(&self) -> bool {
        self.doc().can_redo()
    }
    pub fn discard_all_edits(&self) {
        self.doc().discard_all_edits();
    }

    //---- syntax ----

    /// One of the constants `SYNTAX_STYLE_…` or the name of an own style.
    pub fn syntax_editing_style(&self) -> String {
        self.data.style.borrow().clone()
    }
    pub fn set_syntax_editing_style(&self, style: &str) {
        let old = self.data.style.replace(style.into());
        if old == style {
            return;
        }
        self.refresh_tokens();
        self.fold_manager().update_parser();
        self.clear_marked_occurrences();
        self.update_brackets();
        self.fire_property_change(SYNTAX_STYLE_PROPERTY, &old.into(), &style.into());
        self.set_active_line_range(None);
        self.restart_parsing();
    }
    /// Splits the whole text into tokens again, e.g. after an option of the token maker was changed.
    pub fn refresh_tokens(&self) {
        let maker = token_maker(&self.syntax_editing_style());
        *self.data.tokens.borrow_mut() = self.doc().with_chars(|chars| Tokens::new(maker, chars));
        self.relayout();
    }
    pub fn token_maker(&self) -> Rc<dyn TokenMaker> {
        self.data.tokens.borrow().maker()
    }
    /// Text and tokens of a line.
    pub fn token_line(&self, line: usize) -> TokenLine {
        let tokens = self.data.tokens.borrow();
        let r = tokens.line_range(line);
        TokenLine { line, start: r.start, tokens: tokens.tokens(line), text: self.doc().with_chars(|chars| chars[r].to_vec()) }
    }
    /// Type of the token at a location, or `NULL` at the end of a line.
    pub fn token_type_at(&self, offset: usize) -> TokenType {
        self.token_line(self.line_of_offset(offset)).token_at(offset).map_or(t::NULL, |k| k.token_type)
    }
    /// Whether a new line after this line is indented.
    pub fn should_indent_next_line(&self, line: usize) -> bool {
        self.is_auto_indent_enabled() && {
            let l = self.token_line(line);
            self.token_maker().should_indent_next_line_after(&l.text, l.last_important().map(|k| (*k).clone()).as_ref())
        }
    }
    pub fn syntax_scheme(&self) -> Rc<SyntaxScheme> {
        self.data.scheme.borrow().clone()
    }
    pub fn set_syntax_scheme(&self, scheme: SyntaxScheme) {
        *self.data.scheme.borrow_mut() = Rc::new(scheme);
        self.scheme_changed();
    }
    pub fn restore_default_syntax_scheme(&self) {
        self.set_syntax_scheme(SyntaxScheme::new(&self.font_or_default()));
    }
    fn scheme_changed(&self) {
        self.data.tokens.borrow_mut().clear_runs();
        self.update_line_metrics();
        self.relayout();
        self.fire_property_change(SYNTAX_SCHEME_PROPERTY, &Value::Null, &Value::Null);
    }
    fn font_changed(&self, old: Option<&Font>) {
        if let Some(old) = old {
            let mut scheme = (*self.syntax_scheme()).clone();
            scheme.change_base_font(old, &self.font_or_default());
            *self.data.scheme.borrow_mut() = Rc::new(scheme);
        }
        self.scheme_changed();
    }
    fn update_line_metrics(&self) {
        let scheme = self.syntax_scheme();
        let base = self.font_or_default();
        let fonts = scheme.styles().iter().filter_map(|s| s.font.as_ref()).chain([&base]);
        let m = fonts.map(FontMetrics::new).fold((1, 1), |m, f| (m.0.max(f.height()), m.1.max(f.ascent())));
        self.data.line_metrics.set(m);
    }
    /// Height of a line.
    pub fn line_height(&self) -> i32 {
        self.data.line_metrics.get().0
    }
    pub fn max_ascent(&self) -> i32 {
        self.data.line_metrics.get().1
    }
    pub fn font_for_token_type(&self, token_type: TokenType) -> Font {
        self.data.scheme.borrow().style(token_type).font.clone().unwrap_or_else(|| self.font_or_default())
    }
    pub fn foreground_for_token_type(&self, token_type: TokenType) -> Color {
        self.data.scheme.borrow().style(token_type).foreground.or(self.foreground()).unwrap_or(Color::BLACK)
    }
    pub fn foreground_for_token(&self, k: &TokenRef) -> Color {
        if self.is_link(k) && self.data.links.hovered_offset.get() == Some(k.offset()) {
            return self.hyperlink_foreground();
        }
        self.foreground_for_token_type(k.token_type)
    }
    pub fn background_for_token(&self, k: &TokenRef) -> Option<Color> {
        let secondary = k.language_index.checked_sub(1).filter(|_| self.is_highlighting_secondary_languages());
        secondary.and_then(|i| self.data.secondary_language_backgrounds.get().get(i).copied().flatten()).or_else(|| self.data.scheme.borrow().style(k.token_type).background)
    }
    pub fn is_token_underlined(&self, k: &TokenRef) -> bool {
        self.is_link(k) || self.data.scheme.borrow().style(k.token_type).underline
    }
    fn is_link(&self, k: &TokenRef) -> bool {
        self.are_hyperlinks_enabled() && (k.hyperlink || self.data.links.generated.borrow().as_ref().is_some_and(|l| l.source_offset == k.offset()))
    }

    //---- options ----

    fn nop(&self) {}
    fn repaint_all(&self) {
        self.repaint();
    }
    fn relayout(&self) {
        self.data.version.set(self.data.version.get() + 1);
        self.revalidate();
        self.repaint();
    }
    pub fn tab_size(&self) -> usize {
        self.prop("tabSize").as_int().unwrap_or(5).max(0) as usize
    }
    pub fn set_tab_size(&self, size: usize) {
        self.set_prop("tabSize", size as i32);
        self.relayout();
    }
    pub fn is_line_wrap(&self) -> bool {
        self.prop_bool("lineWrap")
    }
    /// Whether long lines are continued in the next row.
    pub fn set_line_wrap(&self, wrap: bool) {
        self.set_prop("lineWrap", wrap);
        self.relayout();
    }
    pub fn matched_bracket_background(&self) -> Option<Color> {
        self.data.matched_bracket_background.get()
    }
    pub fn set_matched_bracket_background(&self, color: Option<Color>) {
        self.data.matched_bracket_background.set(color);
        self.repaint();
    }
    /// Background of the second to fourth language of a text, e.g. PHP, JavaScript and CSS in HTML.
    pub fn secondary_language_background(&self, index: usize) -> Option<Color> {
        self.data.secondary_language_backgrounds.get()[index]
    }
    pub fn set_secondary_language_background(&self, index: usize, color: Option<Color>) {
        let mut colors = self.data.secondary_language_backgrounds.get();
        colors[index] = color;
        self.data.secondary_language_backgrounds.set(colors);
        self.repaint();
    }
    pub fn background_image(&self) -> Option<Image> {
        self.data.background_image.borrow().clone()
    }
    /// Sets an image that fills the visible area.
    pub fn set_background_image(&self, image: Option<Image>) {
        *self.data.background_image.borrow_mut() = image;
        self.repaint();
        self.fire_property_change(BACKGROUND_IMAGE_PROPERTY, &Value::Null, &Value::Null);
    }
    /// Location of the margin line in widths of the letter "m".
    pub fn margin_line_position(&self) -> i32 {
        self.data.margin_line_position.get()
    }
    pub fn set_margin_line_position(&self, chars: i32) {
        self.data.margin_line_position.set(chars);
        self.repaint();
    }
    /// Additional width of the text area.
    pub fn right_hand_side_correction(&self) -> i32 {
        self.data.right_hand_side_correction.get()
    }
    pub fn set_right_hand_side_correction(&self, width: i32) {
        self.data.right_hand_side_correction.set(width.max(0));
        self.relayout();
    }
    pub fn text_mode(&self) -> TextMode {
        self.data.text_mode.get()
    }
    pub fn set_text_mode(&self, mode: TextMode) {
        self.data.text_mode.set(mode);
        self.repaint();
    }
    pub fn caret_style(&self, mode: TextMode) -> CaretStyle {
        self.data.caret_styles.get()[mode as usize]
    }
    pub fn set_caret_style(&self, mode: TextMode, style: CaretStyle) {
        let mut styles = self.data.caret_styles.get();
        styles[mode as usize] = style;
        self.data.caret_styles.set(styles);
        self.repaint();
    }

    //---- folding ----

    pub(crate) fn fold_state(&self) -> &FoldState {
        &self.data.folds
    }
    pub(crate) fn fold_version(&self) -> u64 {
        self.data.version.get()
    }
    pub fn fold_manager(&self) -> FoldManager {
        FoldManager::new(self)
    }
    pub(crate) fn fold_toggled(&self) {
        self.fold_manager().toggled();
        self.data.brackets.offsets.set(None);
        self.folds_changed();
    }
    pub(crate) fn folds_changed(&self) {
        self.relayout();
        self.repaint_gutter();
    }
    pub fn is_code_folding_enabled(&self) -> bool {
        self.data.folds.enabled()
    }
    /// Enables code folding if it is supported for the syntax style. The folds are available after the delay of the parsers.
    pub fn set_code_folding_enabled(&self, enabled: bool) {
        if enabled != self.is_code_folding_enabled() {
            self.fold_manager().set_enabled(enabled);
            self.restart_parsing();
            self.fire_property_change(CODE_FOLDING_PROPERTY, &(!enabled).into(), &enabled.into());
        }
    }
    /// Location of the end of the last visible line.
    pub fn last_visible_offset(&self) -> usize {
        self.line_range(self.fold_manager().last_visible_line()).end
    }

    //---- coordinates ----

    pub fn view_to_model(&self, x: i32, y: i32) -> usize {
        text::view_to_model(self.component, x, y)
    }
    /// Bounds of the char at a location.
    pub fn char_rect(&self, offset: usize) -> Rectangle {
        let (l, o) = text::view(self.component);
        let r = &l.rows[text::row_index(&l, offset)];
        let offset = offset.clamp(r.start, r.end);
        let (x1, x2) = if offset < r.end { r.char_range(offset) } else { (r.x_of(offset), r.x_of(offset) + self.space_width() as f32) };
        Rectangle::new(o.x + x1 as i32, o.y + r.y, (x2 as i32 - x1 as i32).max(1), r.height)
    }
    pub(crate) fn space_width(&self) -> i32 {
        FontMetrics::new(&self.font_or_default()).char_width(' ')
    }
    /// Location of a line; `None` if it is hidden in a fold.
    pub fn y_for_line(&self, line: usize) -> Option<i32> {
        if self.fold_manager().is_line_hidden(line) || line >= self.line_count() {
            return None;
        }
        let (l, o) = text::view(self.component);
        Some(o.y + l.rows[l.rows.partition_point(|r| r.line < line).min(l.rows.len() - 1)].y)
    }
    pub fn y_for_line_containing(&self, offset: usize) -> Option<i32> {
        self.y_for_line(self.line_of_offset(offset))
    }

    //---- highlights ----

    /// Colors the background of a line.
    pub fn add_line_highlight(&self, line: usize, color: Color) -> LineHighlight {
        let h = LineHighlight(Rc::new((self.create_position(self.line_range(line).start), color)));
        self.data.line_highlights.borrow_mut().push(h.clone());
        self.repaint();
        h
    }
    pub fn remove_line_highlight(&self, highlight: &LineHighlight) {
        self.data.line_highlights.borrow_mut().retain(|h| !Rc::ptr_eq(&h.0, &highlight.0));
        self.repaint();
    }
    pub fn remove_all_line_highlights(&self) {
        self.data.line_highlights.borrow_mut().clear();
        self.repaint();
    }
    pub fn line_highlights(&self) -> Vec<LineHighlight> {
        self.data.line_highlights.borrow().clone()
    }
    fn positions(&self, ranges: Vec<Range<usize>>) -> Vec<(Position, Position)> {
        ranges.into_iter().map(|r| (self.create_position(r.start), self.create_position(r.end))).collect()
    }
    /// Highlights parts of the text, usually found by a search. They are added to those that are already marked.
    pub fn mark_all(&self, ranges: Vec<Range<usize>>) {
        let positions = self.positions(ranges);
        self.data.mark_all.borrow_mut().extend(positions);
        self.repaint();
        self.fire_property_change(MARK_ALL_OCCURRENCES_CHANGED_PROPERTY, &Value::Null, &Value::Null);
    }
    pub fn clear_mark_all_highlights(&self) {
        if !self.data.mark_all.take().is_empty() {
            self.repaint();
        }
    }
    pub fn mark_all_highlight_ranges(&self) -> Vec<Range<usize>> {
        self.data.mark_all.borrow().iter().map(|(a, b)| a.offset()..b.offset()).collect()
    }
    pub fn marked_occurrences(&self) -> Vec<Range<usize>> {
        self.data.occurrences.borrow().iter().map(|(a, b)| a.offset()..b.offset()).collect()
    }
    pub(crate) fn clear_marked_occurrences(&self) {
        if !self.data.occurrences.take().is_empty() {
            self.repaint();
        }
    }
    /// Delay in milliseconds after which occurrences are marked.
    pub fn mark_occurrences_delay(&self) -> u64 {
        self.data.occurrences_delay.get()
    }
    pub fn set_mark_occurrences_delay(&self, delay: u64) {
        self.data.occurrences_delay.set(delay);
    }
    fn mark_occurrences_option_changed(&self) {
        self.data.occurrences_timer.stop();
        self.clear_marked_occurrences();
        self.start_marking_occurrences();
    }
    fn start_marking_occurrences(&self) {
        let c = self.component;
        if self.is_marking_occurrences() {
            self.data.occurrences_timer.start(self.mark_occurrences_delay(), None, move || {
                if let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() {
                    a.mark_occurrences_now();
                }
            });
        }
    }
    /// Marks occurrences of the token at the caret without delay.
    pub fn mark_occurrences_now(&self) {
        self.data.occurrences_timer.stop();
        if self.selection_start() < self.selection_end() {
            return;
        }
        self.clear_marked_occurrences();
        if let Some(ranges) = occurrences::find(self) {
            *self.data.occurrences.borrow_mut() = self.positions(ranges);
            self.repaint();
            self.fire_property_change(MARKED_OCCURRENCES_CHANGED_PROPERTY, &Value::Null, &Value::Null);
        }
    }

    //---- caret and brackets ----

    fn caret_moved(&self) {
        self.close_tip();
        self.start_marking_occurrences();
        self.update_brackets();
        self.repaint_gutter();
    }
    pub(crate) fn brackets(&self) -> &Brackets {
        &self.data.brackets
    }
    fn bracket_option_changed(&self) {
        self.update_brackets();
        self.repaint();
    }
    fn update_brackets(&self) {
        let new = if self.is_bracket_matching_enabled() { self.matching_brackets() } else { None };
        if self.data.brackets.offsets.replace(new) == new {
            return;
        }
        self.repaint();
        self.data.bracket_timer.stop();
        self.data.brackets.growth.set(0);
        if new.is_some() && self.is_bracket_matching_animated() {
            self.data.brackets.growth.set(-3);
            self.data.brackets.pulse.set(0);
            let c = self.component;
            self.data.bracket_timer.start(20, Some(20), move || {
                let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() else { return };
                let b = &a.data.brackets;
                let pulse = b.pulse.get();
                b.growth.set(b.growth.get() + if pulse < 5 { 1 } else if pulse < 7 { -1 } else { 0 });
                b.pulse.set(pulse + 1);
                if pulse >= 7 {
                    a.data.bracket_timer.stop();
                }
                a.repaint();
            });
        }
        self.show_matched_bracket_popup(new.map(|b| b.1));
    }
    /// Locations of the bracket before or after the caret and of the matching one.
    pub fn matching_brackets(&self) -> Option<(usize, usize)> {
        const BRACKETS: &str = "{[(}])";
        let index = |c: char| BRACKETS.chars().position(|b| b == c);
        let doc = self.doc();
        let caret = self.caret_position();
        let before = caret.checked_sub(1).filter(|p| doc.char_at(*p).is_some_and(|c| index(c).is_some()));
        let pos = before.or(Some(caret))?;
        let bracket = doc.char_at(pos)?;
        let i = index(bracket)?;
        let forward = i < 3;
        let other = BRACKETS.chars().nth(if forward { i + 3 } else { i - 3 })?;
        let first = self.line_of_offset(pos);
        let line = self.token_line(first);
        let language = line.token_at(pos).filter(|k| k.token_type == t::SEPARATOR)?.language_index;

        // brackets of a line that are not in comments and strings
        let find = |line: &TokenLine| -> Vec<(usize, char)> {
            let has = |c: &char| *c == bracket || *c == other;
            let separator = |o: usize| line.token_at(o).is_some_and(|k| k.token_type == t::SEPARATOR && k.language_index == language);
            line.text.iter().enumerate().filter(|(_, c)| has(c)).map(|(i, c)| (line.start + i, *c)).filter(|(o, _)| separator(*o)).collect()
        };
        let mut depth = 0;
        let mut matches = |c: char| {
            if c == bracket {
                depth += 1;
                return false;
            }
            depth -= 1;
            depth < 0
        };
        if forward {
            for l in first..self.line_count() {
                if let Some((o, _)) = find(&self.token_line(l)).into_iter().filter(|(o, _)| *o > pos).find(|(_, c)| matches(*c)) {
                    return (!self.fold_manager().is_line_hidden(l)).then_some((pos, o));
                }
            }
        } else {
            for l in (0..=first).rev() {
                if let Some((o, _)) = find(&self.token_line(l)).into_iter().rev().filter(|(o, _)| *o < pos).find(|(_, c)| matches(*c)) {
                    return Some((pos, o));
                }
            }
        }
        None
    }

    //---- actions, tips and gutter ----

    /// Type of the token that continues in the next line, e.g. a comment; an internal type of the language.
    pub(crate) fn end_type_of_line(&self, line: usize) -> TokenType {
        self.data.tokens.borrow().tokens(line).end_type
    }

    pub(crate) fn action_state(&self) -> &ActionState {
        &self.data.actions
    }
    pub(crate) fn tips(&self) -> &Tips {
        &self.data.tips
    }
    /// The gutter of the scroll pane that contains this text area.
    pub fn gutter(&self) -> Option<Gutter> {
        self.data.gutter.get().filter(|g| g.is_alive()).and_then(Gutter::of)
    }
    pub(crate) fn set_gutter(&self, gutter: Option<Component>) {
        self.data.gutter.set(gutter);
    }
    pub(crate) fn repaint_gutter(&self) {
        if let Some(g) = self.gutter() {
            g.text_area_changed();
        }
    }

    //---- parsers ----

    pub(crate) fn parser_state(&self) -> &ParserState {
        &self.data.parsers
    }

    //---- active lines ----

    pub fn add_active_line_range_listener(&self, l: ActiveLineRangeListener) {
        self.data.line_range_listeners.borrow_mut().push(l);
    }
    /// Informs listeners (e.g. the gutter) about the lines that an action would work on.
    pub fn set_active_line_range(&self, range: Option<(usize, usize)>) {
        let listeners = self.data.line_range_listeners.borrow().clone();
        listeners.iter().for_each(|l| l(range));
    }

    //---- hyperlinks ----

    pub(crate) fn links(&self) -> &Links {
        &self.data.links
    }
    pub fn add_hyperlink_listener(&self, l: HyperlinkListener) {
        self.data.hyperlink_listeners.borrow_mut().push(l);
    }
    pub fn remove_hyperlink_listener(&self, l: &HyperlinkListener) {
        self.data.hyperlink_listeners.borrow_mut().retain(|o| !Rc::ptr_eq(o, l));
    }
    pub fn link_generator(&self) -> Option<LinkGenerator> {
        self.data.link_generator.borrow().clone()
    }
    pub fn set_link_generator(&self, g: Option<LinkGenerator>) {
        *self.data.link_generator.borrow_mut() = g;
    }
    /// Sets the modifier keys (see [`modifiers`]) that have to be pressed to click links.
    pub fn set_link_scanning_mask(&self, mask: u32) {
        let mask = mask & (modifiers::CTRL | modifiers::META | modifiers::ALT | modifiers::SHIFT);
        assert!(mask != 0, "no modifier key");
        self.data.link_mask.set(mask);
    }
    fn fire_hyperlink(&self, kind: HyperlinkEventKind) {
        let links = &self.data.links;
        let generated = links.generated.borrow().clone();
        let event = match (kind, generated) {
            (HyperlinkEventKind::Exited, _) => Some(HyperlinkEvent { kind, url: None }),
            (HyperlinkEventKind::Activated, Some(g)) => {
                links.generated.take();
                (g.execute)(self)
            }
            _ => links.hovered_offset.get().and_then(|o| {
                let line = self.token_line(self.line_of_offset(o));
                let url = line.token_at(o)?.lexeme();
                Some(HyperlinkEvent { kind, url: Some(if url.starts_with("www.") { format!("http://{url}") } else { url }) })
            }),
        };
        if let Some(e) = event {
            let listeners = self.data.hyperlink_listeners.borrow().clone();
            listeners.iter().for_each(|l| l(self, &e));
        }
    }
    fn stop_scanning_for_links(&self) {
        let links = &self.data.links;
        if links.scanning.replace(false) {
            links.generated.take();
            let was_over_link = links.hovered_offset.take().is_some();
            self.repaint();
            if was_over_link {
                self.set_cursor(Cursor::Text);
                self.fire_hyperlink(HyperlinkEventKind::Exited);
            }
        }
    }
    /// Highlights the link under the mouse and handles clicks.
    pub(crate) fn handle_link_mouse_event(&self, m: &MouseEvent) {
        let links = &self.data.links;
        match m.kind {
            MouseEventKind::Clicked if self.are_hyperlinks_enabled() && links.scanning.get() && links.hovered_offset.get().is_some() => {
                self.fire_hyperlink(HyperlinkEventKind::Activated);
                self.stop_scanning_for_links();
            }
            MouseEventKind::Moved if self.are_hyperlinks_enabled() => {
                let mask = self.data.link_mask.get();
                let insets = self.insets();
                if m.modifiers & mask != mask || m.x <= insets.left || m.y < insets.top {
                    return self.stop_scanning_for_links();
                }
                links.scanning.set(true);
                let offset = self.view_to_model(m.x, m.y);
                let line = self.token_line(self.line_of_offset(offset));
                let token = line.token_at(offset);
                let mut generated = None;
                let hovered = token.and_then(|k| {
                    if !k.hyperlink {
                        generated = self.link_generator().and_then(|g| g(self, offset));
                    }
                    (k.hyperlink || generated.is_some()).then(|| k.offset())
                });
                *links.generated.borrow_mut() = generated;
                let old = links.hovered_offset.replace(hovered);
                if old != hovered {
                    self.repaint();
                    self.set_cursor(if hovered.is_some() { Cursor::Hand } else { Cursor::Text });
                    if old.is_some() != hovered.is_some() {
                        self.fire_hyperlink(if hovered.is_some() { HyperlinkEventKind::Entered } else { HyperlinkEventKind::Exited });
                    }
                }
            }
            MouseEventKind::Exited => self.stop_scanning_for_links(),
            _ => {}
        }
    }

    //---- tooltips ----

    pub fn tool_tip_supplier(&self) -> Option<ToolTipSupplier> {
        self.data.tool_tip_supplier.borrow().clone()
    }
    /// Sets a function that returns the tooltip for a location without a notice of a parser.
    pub fn set_tool_tip_supplier(&self, s: Option<ToolTipSupplier>) {
        *self.data.tool_tip_supplier.borrow_mut() = s;
    }
}

/// Is fired if code folding was enabled or disabled.
pub const CODE_FOLDING_PROPERTY: &str = "RSTA.codeFolding";
