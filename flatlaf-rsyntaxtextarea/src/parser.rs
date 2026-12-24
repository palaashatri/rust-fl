//! Parsers that find problems in the text (`Parser`, `ParserNotice`, `ParserManager`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::ui::timer::Timer;
use flatlaf::{Color, Value};
use regex::Regex;

use crate::syntax::Position;
use crate::text_area::{HyperlinkEvent, RSyntaxTextArea, PARSER_NOTICES_PROPERTY};
use crate::token_maker::SYNTAX_STYLE_NONE;
use crate::xml;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error,
    Warning,
    Info,
}

/// A message about a line or a part of the text.
#[derive(Clone, Debug, PartialEq)]
pub struct ParserNotice {
    pub level: Level,
    pub message: String,
    /// Index of the line; the first one is 0.
    pub line: usize,
    /// Offset and length if known.
    pub range: Option<(usize, usize)>,
    /// Whether the text is underlined.
    pub show_in_editor: bool,
    /// Color of the underline; `None` for a color that depends on the level.
    pub color: Option<Color>,
    /// `None` to show the message in the tooltip.
    pub tool_tip_text: Option<String>,
    /// Whether this is a note of the author, e.g. "TODO", and not a problem.
    pub is_task: bool,
}

impl ParserNotice {
    /// An error in a line.
    pub fn new(message: &str, line: usize) -> ParserNotice {
        ParserNotice { level: Level::Error, message: message.into(), line, range: None, show_in_editor: true, color: None, tool_tip_text: None, is_task: false }
    }
    /// An error in a part of a line.
    pub fn with_range(message: &str, line: usize, offset: usize, len: usize) -> ParserNotice {
        ParserNotice { range: Some((offset, len)), ..ParserNotice::new(message, line) }
    }
    pub fn color(&self) -> Color {
        self.color.unwrap_or(match self.level {
            Level::Error => Color::rgb(255, 0, 128),
            Level::Warning => Color::rgb(244, 200, 45),
            Level::Info => Color::GRAY,
        })
    }
    pub fn tool_tip_text(&self) -> &str {
        self.tool_tip_text.as_deref().unwrap_or(&self.message)
    }
}

/// Is run a short time after the text was changed.
pub trait Parser {
    /// Problems in the text; they replace those of the previous run.
    fn parse(&self, area: &RSyntaxTextArea) -> Vec<ParserNotice>;
    /// If this returns `false`, notices of this parser are removed.
    fn is_enabled(&self) -> bool {
        true
    }
    /// Is invoked if a link in the tooltip of a notice was clicked.
    fn link_clicked(&self, _area: &RSyntaxTextArea, _event: &HyperlinkEvent) {}
}

pub(crate) struct Notice {
    pub notice: ParserNotice,
    pub parser: Rc<dyn Parser>,
    positions: Option<(Position, Position)>,
}

impl Notice {
    /// Current location in the text.
    pub fn range(&self, area: &RSyntaxTextArea) -> Option<(usize, usize)> {
        match &self.positions {
            Some((a, b)) => Some((a.offset(), b.offset())),
            None => (self.notice.line < area.line_count()).then(|| {
                let r = area.line_range(self.notice.line);
                (r.start, r.end)
            }),
        }
    }
}

pub(crate) struct ParserState {
    parsers: RefCell<Vec<Rc<dyn Parser>>>,
    pub notices: RefCell<Vec<Notice>>,
    timer: Timer,
    delay: Cell<u64>,
}

impl Default for ParserState {
    fn default() -> ParserState {
        ParserState { parsers: RefCell::default(), notices: RefCell::default(), timer: Timer::new(), delay: Cell::new(1250) }
    }
}

impl RSyntaxTextArea {
    /// Adds a parser, which is run for the first time after the delay.
    pub fn add_parser(&self, parser: Rc<dyn Parser>) {
        let s = self.parser_state();
        if s.parsers.borrow().iter().any(|p| Rc::ptr_eq(p, &parser)) {
            return;
        }
        s.parsers.borrow_mut().push(parser);
        self.restart_parsing();
    }
    pub fn remove_parser(&self, parser: &Rc<dyn Parser>) -> bool {
        let s = self.parser_state();
        let count = s.parsers.borrow().len();
        s.parsers.borrow_mut().retain(|p| !Rc::ptr_eq(p, parser));
        s.notices.borrow_mut().retain(|n| !Rc::ptr_eq(&n.parser, parser));
        let removed = s.parsers.borrow().len() < count;
        if removed {
            self.notices_changed();
        }
        removed
    }
    pub fn clear_parsers(&self) {
        let s = self.parser_state();
        s.timer.stop();
        s.parsers.borrow_mut().clear();
        s.notices.borrow_mut().clear();
        self.notices_changed();
    }
    pub fn parsers(&self) -> Vec<Rc<dyn Parser>> {
        self.parser_state().parsers.borrow().clone()
    }
    pub fn parser_notices(&self) -> Vec<ParserNotice> {
        self.parser_state().notices.borrow().iter().map(|n| n.notice.clone()).collect()
    }
    /// Delay in milliseconds after which the parsers are run.
    pub fn parser_delay(&self) -> u64 {
        self.parser_state().delay.get()
    }
    pub fn set_parser_delay(&self, delay: u64) {
        self.parser_state().delay.set(delay);
        if self.parser_state().timer.is_running() {
            self.restart_parsing();
        }
    }
    pub(crate) fn restart_parsing(&self) {
        let s = self.parser_state();
        if self.is_code_folding_enabled() || !s.parsers.borrow().is_empty() {
            let c = self.component();
            s.timer.start(s.delay.get(), None, move || {
                if let Some(area) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() {
                    area.run_parsers();
                }
            });
        }
    }
    /// Searches for folds and runs all parsers now.
    pub fn run_parsers(&self) {
        self.parser_state().timer.stop();
        if self.is_code_folding_enabled() {
            self.fold_manager().reparse();
        }
        for p in self.parsers() {
            self.run_parser(&p);
        }
        self.notices_changed();
    }
    /// Runs a parser now.
    pub fn force_reparsing(&self, parser: &Rc<dyn Parser>) -> bool {
        let found = self.parsers().iter().any(|p| Rc::ptr_eq(p, parser));
        if found {
            self.run_parser(parser);
            self.notices_changed();
        }
        found
    }
    fn run_parser(&self, parser: &Rc<dyn Parser>) {
        let new = if parser.is_enabled() { parser.parse(self) } else { Vec::new() };
        let len = self.doc().len();
        let mut notices = self.parser_state().notices.borrow_mut();
        notices.retain(|n| !Rc::ptr_eq(&n.parser, parser));
        notices.extend(new.into_iter().map(|notice| Notice {
            positions: notice.range.map(|(o, l)| (self.create_position(o.min(len)), self.create_position((o + l).min(len)))),
            notice,
            parser: parser.clone(),
        }));
    }
    fn notices_changed(&self) {
        self.repaint();
        self.fire_property_change(PARSER_NOTICES_PROPERTY, &Value::Null, &Value::Null);
    }
    /// The notice at a location of the component and its parser.
    pub(crate) fn notice_at(&self, x: i32, y: i32) -> Option<(ParserNotice, Rc<dyn Parser>)> {
        let offset = self.view_to_model(x, y);
        let notices = self.parser_state().notices.borrow();
        let n = notices.iter().find(|n| {
            let Some((start, end)) = n.range(self) else { return false };
            let contains = offset >= start && if n.notice.range.is_some() { offset < end } else { offset <= end };
            contains && {
                let (r1, r2) = (self.char_rect(start), self.char_rect(end.max(start + 1) - 1));
                r1.y != r2.y || (x >= r1.x && x < r2.x + r2.width && y >= r1.y - 1 && y <= r1.y + r1.height)
            }
        })?;
        Some((n.notice.clone(), n.parser.clone()))
    }
}

/// Finds comments that contain "TODO", "FIXME" or "HACK".
pub struct TaskTagParser {
    pattern: RefCell<Option<Regex>>,
}

impl Default for TaskTagParser {
    fn default() -> TaskTagParser {
        TaskTagParser { pattern: RefCell::new(Regex::new("TODO|FIXME|HACK").ok()) }
    }
}

impl TaskTagParser {
    pub fn new() -> TaskTagParser {
        TaskTagParser::default()
    }
    pub fn task_pattern(&self) -> Option<String> {
        self.pattern.borrow().as_ref().map(|p| p.as_str().into())
    }
    /// Sets a regular expression; an empty one finds nothing.
    pub fn set_task_pattern(&self, pattern: &str) -> Result<(), regex::Error> {
        *self.pattern.borrow_mut() = if pattern.is_empty() { None } else { Some(Regex::new(pattern)?) };
        Ok(())
    }
}

impl Parser for TaskTagParser {
    fn parse(&self, area: &RSyntaxTextArea) -> Vec<ParserNotice> {
        let pattern = self.pattern.borrow();
        let Some(pattern) = pattern.as_ref().filter(|_| area.syntax_editing_style() != SYNTAX_STYLE_NONE) else { return Vec::new() };
        let mut notices = Vec::new();
        for line in (0..area.line_count()).map(|l| area.token_line(l)) {
            for k in line.iter().filter(|k| k.is_comment()) {
                let text = k.lexeme();
                if let Some(m) = pattern.find(&text) {
                    let (offset, task) = (k.offset() + text[..m.start()].chars().count(), &text[m.start()..]);
                    notices.push(ParserNotice {
                        level: Level::Info,
                        show_in_editor: false,
                        color: Some(Color::rgb(48, 150, 252)),
                        is_task: true,
                        ..ParserNotice::with_range(task, line.line, offset, task.chars().count())
                    });
                    break;
                }
            }
        }
        notices
    }
}

/// Reports the first syntax error of an XML document.
pub struct XmlParser;

impl Parser for XmlParser {
    fn parse(&self, area: &RSyntaxTextArea) -> Vec<ParserNotice> {
        let text = area.text();
        if text.is_empty() {
            return Vec::new();
        }
        match xml::parse_with_position(&text) {
            Ok(_) => Vec::new(),
            Err((message, line)) => vec![ParserNotice::new(&message, line.min(area.line_count() - 1))],
        }
    }
}
