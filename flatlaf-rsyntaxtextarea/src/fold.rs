//! Code folding (`FoldManager`, `Fold` and the fold parsers).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::{Rc, Weak};

use flatlaf::{Component, Value};

use crate::syntax::{Position, TokenLine, TokenRef};
use crate::text_area::{RSyntaxTextArea, FOLDS_UPDATED_PROPERTY};
use crate::token as t;
use crate::token_maker::*;

/// Kind of a fold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FoldType {
    Code,
    Comment,
    Imports,
    /// for own fold parsers
    Custom(i32),
}

struct FoldData {
    fold_type: FoldType,
    area: Component,
    start: Position,
    end: RefCell<Option<Position>>,
    parent: RefCell<Weak<FoldData>>,
    children: RefCell<Vec<Fold>>,
    collapsed: Cell<bool>,
    child_collapsed_line_count: Cell<usize>,
}

/// A foldable region. The first line of it is always visible.
#[derive(Clone)]
pub struct Fold(Rc<FoldData>);

impl PartialEq for Fold {
    fn eq(&self, other: &Fold) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for Fold {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[Fold: startOffs={}, endOffs={}, collapsed={}]", self.start_offset(), self.end_offset(), self.is_collapsed())
    }
}

impl Fold {
    pub fn new(fold_type: FoldType, area: &RSyntaxTextArea, start_offset: usize) -> Fold {
        Fold(Rc::new(FoldData {
            fold_type,
            area: area.component(),
            start: area.create_position(start_offset),
            end: RefCell::default(),
            parent: RefCell::default(),
            children: RefCell::default(),
            collapsed: Cell::new(false),
            child_collapsed_line_count: Cell::new(0),
        }))
    }
    pub fn create_child(&self, fold_type: FoldType, start_offset: usize) -> Fold {
        let child = Fold::new(fold_type, &self.area(), start_offset);
        *child.0.parent.borrow_mut() = Rc::downgrade(&self.0);
        self.0.children.borrow_mut().push(child.clone());
        child
    }
    fn area(&self) -> RSyntaxTextArea {
        RSyntaxTextArea::of(self.0.area).unwrap()
    }
    pub fn fold_type(&self) -> FoldType {
        self.0.fold_type
    }
    pub fn start_offset(&self) -> usize {
        self.0.start.offset()
    }
    /// `usize::MAX` if the end is not known.
    pub fn end_offset(&self) -> usize {
        self.0.end.borrow().as_ref().map_or(usize::MAX, |p| p.offset())
    }
    pub fn set_end_offset(&self, offset: usize) {
        *self.0.end.borrow_mut() = Some(self.area().create_position(offset));
    }
    pub fn start_line(&self) -> usize {
        self.area().line_of_offset(self.start_offset())
    }
    pub fn end_line(&self) -> usize {
        self.area().line_of_offset(self.end_offset())
    }
    /// Number of lines that are hidden if the fold is collapsed.
    pub fn line_count(&self) -> usize {
        self.end_line().saturating_sub(self.start_line())
    }
    pub fn is_on_single_line(&self) -> bool {
        self.start_line() == self.end_line()
    }
    /// Whether a line would be hidden if the fold is collapsed.
    pub fn contains_line(&self, line: usize) -> bool {
        line > self.start_line() && line <= self.end_line()
    }
    pub fn contains_or_starts_on_line(&self, line: usize) -> bool {
        line >= self.start_line() && line <= self.end_line()
    }
    pub fn contains_offset(&self, offset: usize) -> bool {
        offset > self.start_offset() && self.area().line_of_offset(offset) <= self.end_line()
    }
    pub fn parent(&self) -> Option<Fold> {
        self.0.parent.borrow().upgrade().map(Fold)
    }
    pub fn children(&self) -> Vec<Fold> {
        self.0.children.borrow().clone()
    }
    pub fn child_count(&self) -> usize {
        self.0.children.borrow().len()
    }
    pub fn last_child(&self) -> Option<Fold> {
        self.0.children.borrow().last().cloned()
    }
    /// Removes this fold, which must be the last child, from its parent.
    pub fn remove_from_parent(&self) -> bool {
        let Some(parent) = self.parent() else { return false };
        parent.0.children.borrow_mut().pop();
        *self.0.parent.borrow_mut() = Weak::new();
        true
    }
    pub fn is_collapsed(&self) -> bool {
        self.0.collapsed.get()
    }
    /// Number of currently hidden lines, also those of child folds.
    pub fn collapsed_line_count(&self) -> usize {
        if self.is_collapsed() { self.line_count() } else { self.0.child_collapsed_line_count.get() }
    }
    pub fn set_collapsed(&self, collapsed: bool) {
        if collapsed == self.is_collapsed() {
            return;
        }
        let lines = self.line_count() as isize - self.0.child_collapsed_line_count.get() as isize;
        self.0.collapsed.set(collapsed);
        if let Some(p) = self.parent() {
            p.update_child_collapsed_line_count(if collapsed { lines } else { -lines });
        }
        let area = self.area();
        area.fold_toggled();
        if collapsed && [area.selection_start(), area.selection_end()].iter().any(|o| self.contains_line(area.line_of_offset(*o))) {
            area.set_caret_position(area.line_range(self.start_line()).end);
        }
    }
    pub fn toggle_collapsed(&self) {
        self.set_collapsed(!self.is_collapsed());
    }
    fn update_child_collapsed_line_count(&self, lines: isize) {
        let c = &self.0.child_collapsed_line_count;
        c.set(c.get().saturating_add_signed(lines));
        if let Some(p) = self.parent().filter(|_| !self.is_collapsed()) {
            p.update_child_collapsed_line_count(lines);
        }
    }
    fn deepest_containing(&self, offset: usize, open: bool) -> Fold {
        match self.children().iter().find(|f| f.contains_offset(offset)) {
            Some(f) if !(open && f.is_collapsed()) => f.deepest_containing(offset, open),
            _ => self.clone(),
        }
    }
}

/// State of the folds of a text area.
#[derive(Default)]
pub(crate) struct FoldState {
    enabled: Cell<bool>,
    parser: RefCell<Option<Rc<dyn FoldParser>>>,
    folds: RefCell<Rc<[Fold]>>,
    any_collapsed: Cell<bool>,
    /// hidden lines and the versions of document and folds that they are valid for
    hidden: RefCell<((u64, u64), Vec<Range<usize>>)>,
}

impl FoldState {
    pub fn enabled(&self) -> bool {
        self.enabled.get()
    }
}

/// Knows the folds of a text area.
#[derive(Clone)]
pub struct FoldManager {
    area: RSyntaxTextArea,
}

impl FoldManager {
    pub(crate) fn new(area: &RSyntaxTextArea) -> FoldManager {
        FoldManager { area: area.clone() }
    }
    fn state(&self) -> &FoldState {
        self.area.fold_state()
    }
    pub(crate) fn update_parser(&self) {
        *self.state().parser.borrow_mut() = fold_parser(&self.area.syntax_editing_style());
        self.reparse();
    }
    pub(crate) fn set_enabled(&self, enabled: bool) {
        self.state().enabled.set(enabled);
        if !enabled {
            self.set_folds(Vec::new());
        }
        self.area.fire_property_change(FOLDS_UPDATED_PROPERTY, &Value::Null, &Value::Null);
    }
    pub fn is_code_folding_enabled(&self) -> bool {
        self.state().enabled.get()
    }
    pub fn is_code_folding_supported_and_enabled(&self) -> bool {
        self.is_code_folding_enabled() && self.state().parser.borrow().is_some()
    }
    pub fn folds(&self) -> Rc<[Fold]> {
        self.state().folds.borrow().clone()
    }
    pub fn fold_count(&self) -> usize {
        self.state().folds.borrow().len()
    }
    /// Sets the folds, sorted by their offset. They are replaced if the text is parsed the next time.
    pub fn set_folds(&self, folds: Vec<Fold>) {
        *self.state().folds.borrow_mut() = folds.into();
        self.toggled();
        self.area.folds_changed();
    }
    pub fn clear(&self) {
        self.set_folds(Vec::new());
    }
    /// A fold was collapsed or expanded.
    pub(crate) fn toggled(&self) {
        fn any(folds: &[Fold]) -> bool {
            folds.iter().any(|f| f.is_collapsed() || any(&f.0.children.borrow()))
        }
        self.state().any_collapsed.set(any(&self.folds()));
    }
    /// Searches for folds now, which usually is done a short time after the text was changed.
    pub fn reparse(&self) {
        let parser = self.state().parser.borrow().clone();
        match parser.filter(|_| self.is_code_folding_enabled()) {
            Some(p) => {
                let new = p.folds(&self.area);
                let old = self.folds();
                keep_states(&new, &old);
                self.set_folds(new);
                self.area.fire_property_change(FOLDS_UPDATED_PROPERTY, &Value::Null, &Value::Null);
            }
            None if self.fold_count() > 0 => self.clear(),
            None => {}
        }
    }
    pub(crate) fn text_changed(&self, offset: usize, removed: usize, inserted: usize) {
        if !self.state().any_collapsed.get() {
            return;
        }
        let line = self.area.line_of_offset(offset);
        if removed > 0 || self.area.line_of_offset(offset + inserted) != line {
            if let Some(f) = self.fold_for_line(line).filter(|f| f.is_collapsed()) {
                f.set_collapsed(false);
            }
        }
    }

    /// Expands all folds that hide a location.
    pub fn ensure_offset_not_in_closed_fold(&self, offset: usize) -> bool {
        let mut opened = false;
        let mut fold = self.deepest_fold_containing(offset);
        while let Some(f) = fold {
            opened |= f.is_collapsed();
            f.set_collapsed(false);
            fold = f.parent();
        }
        opened
    }
    pub fn deepest_fold_containing(&self, offset: usize) -> Option<Fold> {
        self.folds().iter().find(|f| f.contains_offset(offset)).map(|f| f.deepest_containing(offset, false))
    }
    /// The innermost fold that contains a location and is not collapsed.
    pub fn deepest_open_fold_containing(&self, offset: usize) -> Option<Fold> {
        self.folds().iter().find(|f| f.contains_offset(offset)).filter(|f| !f.is_collapsed()).map(|f| f.deepest_containing(offset, true))
    }
    /// The fold that starts at a line.
    pub fn fold_for_line(&self, line: usize) -> Option<Fold> {
        fn find(folds: &[Fold], line: usize) -> Option<Fold> {
            let i = folds.partition_point(|f| f.start_line() < line);
            if let Some(f) = folds.get(i).filter(|f| f.start_line() == line) {
                return Some(f.clone());
            }
            let f = folds.get(i.checked_sub(1)?).filter(|f| line < f.end_line())?;
            find(&f.children(), line)
        }
        find(&self.folds(), line)
    }
    pub fn is_fold_start_line(&self, line: usize) -> bool {
        self.fold_for_line(line).is_some()
    }
    pub fn hidden_line_count(&self) -> usize {
        self.folds().iter().map(|f| f.collapsed_line_count()).sum()
    }
    /// Number of hidden lines above a line.
    pub fn hidden_line_count_above(&self, line: usize) -> usize {
        self.with_hidden(|h| h.iter().map(|r| r.end.min(line).saturating_sub(r.start)).sum())
    }
    pub fn last_visible_line(&self) -> usize {
        (0..self.area.line_count()).rev().find(|l| !self.is_line_hidden(*l)).unwrap_or(0)
    }
    pub fn visible_line_above(&self, line: usize) -> Option<usize> {
        (0..line).rev().find(|l| !self.is_line_hidden(*l))
    }
    pub fn visible_line_below(&self, line: usize) -> Option<usize> {
        (line + 1..self.area.line_count()).find(|l| !self.is_line_hidden(*l))
    }
    pub fn is_line_hidden(&self, line: usize) -> bool {
        self.state().any_collapsed.get()
            && self.with_hidden(|h| {
                let i = h.partition_point(|r| r.end <= line);
                h.get(i).is_some_and(|r| r.contains(&line))
            })
    }
    fn with_hidden<R>(&self, f: impl FnOnce(&[Range<usize>]) -> R) -> R {
        let versions = (self.area.doc().version(), self.area.fold_version());
        if self.state().hidden.borrow().0 != versions {
            fn collect(folds: &[Fold], result: &mut Vec<Range<usize>>) {
                for f in folds {
                    if f.is_collapsed() {
                        let r = f.start_line() + 1..f.end_line() + 1;
                        match result.last_mut() {
                            Some(l) if r.start <= l.end => l.end = l.end.max(r.end),
                            _ if r.is_empty() => {}
                            _ => result.push(r),
                        }
                    } else {
                        collect(&f.children(), result);
                    }
                }
            }
            let mut ranges = Vec::new();
            collect(&self.folds(), &mut ranges);
            *self.state().hidden.borrow_mut() = (versions, ranges);
        }
        f(&self.state().hidden.borrow().1)
    }
    /// Collapses all folds with one of some types.
    pub fn collapse_types(&self, types: &[FoldType]) {
        self.collapse_if(&|f| types.contains(&f.fold_type()));
    }
    /// Collapses all folds that fulfill a condition (`FoldCollapser`).
    pub fn collapse_if(&self, condition: &dyn Fn(&Fold) -> bool) {
        fn collapse(folds: &[Fold], condition: &dyn Fn(&Fold) -> bool) {
            for f in folds {
                if condition(f) {
                    f.set_collapsed(true);
                }
                collapse(&f.children(), condition);
            }
        }
        collapse(&self.folds(), condition);
    }
    pub fn expand_all(&self) {
        fn expand(folds: &[Fold]) {
            for f in folds {
                f.set_collapsed(false);
                expand(&f.children());
            }
        }
        expand(&self.folds());
    }
}

/// Collapses new folds if there was a collapsed one at the same location.
fn keep_states(new: &[Fold], old: &[Fold]) {
    fn find(folds: &[Fold], offset: usize) -> Option<Fold> {
        let i = folds.partition_point(|f| f.start_offset() < offset);
        if let Some(f) = folds.get(i).filter(|f| f.start_offset() == offset) {
            return Some(f.clone());
        }
        find(&folds.get(i.checked_sub(1)?).filter(|f| f.contains_offset(offset))?.children(), offset)
    }
    for f in new {
        if find(old, f.start_offset()).is_some_and(|o| o.is_collapsed()) {
            f.set_collapsed(true);
        }
        keep_states(&f.children(), old);
    }
}

/// Finds the folds of a text.
pub trait FoldParser {
    /// Folds sorted by their offset.
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold>;
}

thread_local! {
    static PARSERS: RefCell<HashMap<String, Option<Rc<dyn FoldParser>>>> = RefCell::default();
}

/// Sets the fold parser for a syntax style; `None` for no folding.
pub fn set_fold_parser(style: &str, parser: Option<Rc<dyn FoldParser>>) {
    PARSERS.with_borrow_mut(|p| p.insert(style.into(), parser));
}

/// The fold parser for a syntax style.
pub fn fold_parser(style: &str) -> Option<Rc<dyn FoldParser>> {
    if let Some(p) = PARSERS.with_borrow(|p| p.get(style).cloned()) {
        return p;
    }
    Some(match style {
        SYNTAX_STYLE_ACTIONSCRIPT | SYNTAX_STYLE_C | SYNTAX_STYLE_CPLUSPLUS | SYNTAX_STYLE_CSHARP | SYNTAX_STYLE_CSS | SYNTAX_STYLE_D | SYNTAX_STYLE_DART
        | SYNTAX_STYLE_GO | SYNTAX_STYLE_GROOVY | SYNTAX_STYLE_JAVASCRIPT | SYNTAX_STYLE_LESS | SYNTAX_STYLE_PERL | SYNTAX_STYLE_PROTO | SYNTAX_STYLE_RUST
        | SYNTAX_STYLE_SCALA | SYNTAX_STYLE_TYPESCRIPT => Rc::new(CurlyFoldParser::default()),
        SYNTAX_STYLE_JAVA | SYNTAX_STYLE_KOTLIN => Rc::new(CurlyFoldParser { imports: true, ..Default::default() }),
        SYNTAX_STYLE_CLOJURE | SYNTAX_STYLE_LISP => Rc::new(CurlyFoldParser { brackets: ('(', ')'), ..Default::default() }),
        SYNTAX_STYLE_ASSEMBLER_6502 | SYNTAX_STYLE_ASSEMBLER_X86 => Rc::new(LinesWithContentFoldParser),
        SYNTAX_STYLE_HTACCESS | SYNTAX_STYLE_MXML | SYNTAX_STYLE_XML => Rc::new(XmlFoldParser),
        SYNTAX_STYLE_HTML => Rc::new(HtmlFoldParser::Html),
        SYNTAX_STYLE_JSP => Rc::new(HtmlFoldParser::Jsp),
        SYNTAX_STYLE_PHP => Rc::new(HtmlFoldParser::Php),
        SYNTAX_STYLE_JSON | SYNTAX_STYLE_JSON_WITH_COMMENTS => Rc::new(JsonFoldParser),
        SYNTAX_STYLE_LATEX => Rc::new(LatexFoldParser),
        SYNTAX_STYLE_NSIS => Rc::new(NsisFoldParser),
        SYNTAX_STYLE_PYTHON => Rc::new(PythonFoldParser),
        SYNTAX_STYLE_YAML => Rc::new(YamlFoldParser),
        _ => return None,
    })
}

/// Collects nested folds.
struct Folds<'a> {
    area: &'a RSyntaxTextArea,
    top: Vec<Fold>,
    current: Option<Fold>,
}

impl<'a> Folds<'a> {
    fn new(area: &'a RSyntaxTextArea) -> Folds<'a> {
        Folds { area, top: Vec::new(), current: None }
    }
    fn create(&mut self, fold_type: FoldType, start: usize) -> Fold {
        match &self.current {
            Some(f) => f.create_child(fold_type, start),
            None => {
                let f = Fold::new(fold_type, self.area, start);
                self.top.push(f.clone());
                f
            }
        }
    }
    fn open(&mut self, fold_type: FoldType, start: usize) {
        self.current = Some(self.create(fold_type, start));
    }
    /// Closes the current fold and returns it if it has several lines; others are removed.
    fn close(&mut self, end: usize) -> Option<Fold> {
        let f = self.current.take()?;
        f.set_end_offset(end);
        self.current = f.parent();
        if f.is_on_single_line() {
            self.remove(&f);
            return None;
        }
        Some(f)
    }
    fn remove(&mut self, f: &Fold) {
        if !f.remove_from_parent() {
            self.top.pop();
        }
    }
    /// Adds a fold without children.
    fn add(&mut self, fold_type: FoldType, start: usize, end: usize) {
        self.create(fold_type, start).set_end_offset(end);
    }
    fn lines(&self) -> impl Iterator<Item = TokenLine> + 'a {
        let area = self.area;
        (0..area.line_count()).map(|l| area.token_line(l))
    }
}

/// Folds blocks in curly braces and multi-line comments `/* … */`.
pub struct CurlyFoldParser {
    pub comments: bool,
    /// Whether to fold several statements `import …;`.
    pub imports: bool,
    pub brackets: (char, char),
}

impl Default for CurlyFoldParser {
    fn default() -> CurlyFoldParser {
        CurlyFoldParser { comments: true, imports: false, brackets: ('{', '}') }
    }
}

struct Imports {
    first_line: usize,
    last_line: usize,
    start: usize,
    end: usize,
}

impl FoldParser for CurlyFoldParser {
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold> {
        let mut folds = Folds::new(area);
        let mut comment_start = None;
        let mut imports: Option<Imports> = None;
        // the last closed fold, which is continued by "} else {"
        let mut last: Option<(Fold, usize)> = None;
        let end_imports = |imports: &mut Option<Imports>, folds: &mut Folds| {
            if let Some(i) = imports.take().filter(|i| i.last_line > i.first_line) {
                folds.add(FoldType::Imports, i.start, i.end);
            }
        };
        for line in folds.lines() {
            for k in line.iter() {
                if self.comments && k.is_comment() {
                    end_imports(&mut imports, &mut folds);
                    parse_comment(&k, k.token_type != t::COMMENT_EOL, "*/", &mut comment_start, &mut folds);
                } else if k.is_char_of(t::SEPARATOR, self.brackets.0) {
                    end_imports(&mut imports, &mut folds);
                    match last.take() {
                        Some((f, l)) if l == line.line => folds.current = Some(f),
                        old => {
                            last = old;
                            folds.open(FoldType::Code, k.offset());
                        }
                    }
                } else if k.is_char_of(t::SEPARATOR, self.brackets.1) {
                    if let Some(f) = folds.close(k.offset()) {
                        last = Some((f, line.line));
                    }
                } else if self.imports && k.is(t::RESERVED_WORD, "import") {
                    let i = imports.get_or_insert(Imports { first_line: line.line, last_line: 0, start: k.offset(), end: k.offset() });
                    i.last_line = line.line;
                } else if let Some(i) = imports.as_mut().filter(|_| k.is_char_of(t::IDENTIFIER, ';')) {
                    i.end = k.offset();
                }
            }
        }
        folds.top
    }
}

/// Folds a comment with several lines.
fn parse_comment(k: &TokenRef, multi_line: bool, end: &str, start: &mut Option<usize>, folds: &mut Folds) {
    match *start {
        Some(s) if k.ends_with(end) => {
            folds.add(FoldType::Comment, s, k.end_offset() - 1);
            *start = None;
        }
        None if multi_line && !k.ends_with(end) => *start = Some(k.offset()),
        _ => {}
    }
}

/// Folds blocks of lines that are separated by blank ones.
pub struct LinesWithContentFoldParser;

impl FoldParser for LinesWithContentFoldParser {
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold> {
        let mut folds = Folds::new(area);
        for line in folds.lines() {
            if !line.is_blank() {
                if folds.current.is_none() {
                    folds.open(FoldType::Code, line.start);
                }
            } else if folds.current.is_some() {
                folds.close(line.start - 1);
            }
        }
        folds.top
    }
}

/// Folds XML elements and comments.
pub struct XmlFoldParser;

impl FoldParser for XmlFoldParser {
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold> {
        let mut folds = Folds::new(area);
        let mut comment_start = None;
        for line in folds.lines() {
            for k in line.iter() {
                if k.is_comment() {
                    parse_comment(&k, k.token_type == t::MARKUP_COMMENT, "-->", &mut comment_start, &mut folds);
                } else if k.is_char_of(t::MARKUP_TAG_DELIMITER, '<') {
                    folds.open(FoldType::Code, k.offset());
                } else if k.is(t::MARKUP_TAG_DELIMITER, "/>") {
                    if let Some(f) = folds.current.take() {
                        folds.current = f.parent();
                        folds.remove(&f);
                    }
                } else if k.is(t::MARKUP_TAG_DELIMITER, "</") {
                    folds.close(k.offset());
                }
            }
        }
        folds.top
    }
}

/// Folds some HTML elements and code of other languages.
#[derive(Clone, Copy, PartialEq)]
pub enum HtmlFoldParser {
    Html,
    Php,
    Jsp,
}

const FOLDABLE_TAGS: [&str; 17] =
    ["body", "canvas", "div", "form", "head", "html", "ol", "pre", "script", "span", "style", "table", "tfoot", "thead", "tr", "td", "ul"];

impl FoldParser for HtmlFoldParser {
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold> {
        let foldable = |k: &TokenRef| FOLDABLE_TAGS.contains(&k.lexeme().to_lowercase().as_str());
        let language = match self {
            HtmlFoldParser::Html => None,
            HtmlFoldParser::Php => Some(("<?", "?>")),
            HtmlFoldParser::Jsp => Some(("<%", "%>")),
        };
        let mut folds = Folds::new(area);
        let mut tags: Vec<String> = Vec::new();
        let mut in_sub_language = false;
        let mut comment_end = None;
        let line_count = area.line_count();
        let mut line = if line_count > 0 { area.token_line(0) } else { return Vec::new() };
        let mut i = 0;
        loop {
            let Some(k) = line.get(i) else {
                if line.line + 1 >= line_count {
                    break;
                }
                line = area.token_line(line.line + 1);
                i = 0;
                continue;
            };
            i += 1;
            if let Some((start, end)) = language.filter(|_| k.token_type == t::SEPARATOR) {
                if k.starts_with(start) {
                    folds.open(FoldType::Code, k.offset());
                    in_sub_language = true;
                } else if k.starts_with(end) && folds.current.is_some() {
                    folds.close(k.end_offset() - 1);
                    in_sub_language = false;
                    continue;
                }
            }
            if in_sub_language {
                continue;
            }
            if k.token_type == t::COMMENT_MULTILINE {
                let starts = |start: &str, end: &'static str| (k.starts_with(start) && !k.ends_with(end)).then_some(end);
                if let Some(end) = comment_end {
                    if k.ends_with(end) {
                        folds.close(k.end_offset() - 1);
                        comment_end = None;
                    }
                } else if let Some(end) = starts("<!--", "-->").or_else(|| starts("<%--", "--%>").filter(|_| *self == HtmlFoldParser::Jsp)) {
                    folds.open(FoldType::Comment, k.offset());
                    comment_end = Some(end);
                }
            } else if k.is_char_of(t::MARKUP_TAG_DELIMITER, '<') {
                let Some(name) = k.next().filter(|n| foldable(n)) else { continue };
                // the end of the tag may be in another line
                let (start, name) = (k.offset(), name.lexeme());
                let mut n = i + 1;
                loop {
                    match (n..line.tokens.tokens.len()).find(|n| line.get(*n).unwrap().token_type == t::MARKUP_TAG_DELIMITER) {
                        Some(close) => {
                            if line.get(close).unwrap().is_char('>') {
                                folds.open(FoldType::Code, start);
                                tags.push(name);
                            }
                            i = close + 1;
                            break;
                        }
                        None if line.line + 1 >= line_count => return folds.top,
                        None => {
                            line = area.token_line(line.line + 1);
                            n = 0;
                        }
                    }
                }
            } else if k.is(t::MARKUP_TAG_DELIMITER, "</") && folds.current.is_some() {
                if let Some(name) = k.next().filter(|n| foldable(n)) {
                    if tags.last().is_some_and(|t| t.to_lowercase() == name.lexeme().to_lowercase()) {
                        tags.pop();
                        folds.close(k.offset());
                        i += 1;
                    }
                }
            }
        }
        folds.top
    }
}

/// Folds objects and arrays.
pub struct JsonFoldParser;

impl FoldParser for JsonFoldParser {
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold> {
        let mut folds = Folds::new(area);
        let mut blocks = Vec::new();
        for line in folds.lines() {
            for k in line.iter().filter(|k| k.token_type == t::SEPARATOR && k.len() == 1) {
                match k.text()[0] {
                    c @ ('{' | '[') => {
                        folds.open(FoldType::Code, k.offset());
                        blocks.push(if c == '{' { '}' } else { ']' });
                    }
                    c if blocks.last() == Some(&c) => {
                        blocks.pop();
                        folds.close(k.offset());
                    }
                    _ => {}
                }
            }
        }
        folds.top
    }
}

/// Folds `\begin{…}` … `\end{…}`.
pub struct LatexFoldParser;

impl FoldParser for LatexFoldParser {
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold> {
        let mut folds = Folds::new(area);
        let mut names = Vec::new();
        for line in folds.lines() {
            for k in line.iter() {
                let name = || k.next().filter(|n| n.is_left_curly())?.next().filter(|n| n.token_type == t::RESERVED_WORD).map(|n| n.lexeme());
                if k.is(t::RESERVED_WORD, "\\begin") {
                    if let Some(name) = name() {
                        folds.open(FoldType::Code, k.offset());
                        names.push(name);
                    }
                } else if k.is(t::RESERVED_WORD, "\\end") && folds.current.is_some() && !names.is_empty() && name().as_ref() == names.last() {
                    names.pop();
                    folds.close(k.offset());
                }
            }
        }
        folds.top
    }
}

/// Folds sections, functions and comments of NSIS files.
pub struct NsisFoldParser;

impl FoldParser for NsisFoldParser {
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold> {
        let mut folds = Folds::new(area);
        let mut comment_start = None;
        let mut ends = Vec::new();
        for line in folds.lines() {
            for k in line.iter() {
                if k.is_comment() {
                    parse_comment(&k, k.token_type != t::COMMENT_EOL, "*/", &mut comment_start, &mut folds);
                } else if k.is(t::RESERVED_WORD, "Section") || k.is(t::RESERVED_WORD, "Function") {
                    folds.open(FoldType::Code, k.offset());
                    ends.push(k.lexeme() + "End");
                } else if ends.last().is_some_and(|e| k.is(t::RESERVED_WORD, e)) && folds.current.is_some() {
                    ends.pop();
                    folds.close(k.offset());
                }
            }
        }
        folds.top
    }
}

/// Folds indented lines.
pub struct PythonFoldParser;

impl FoldParser for PythonFoldParser {
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold> {
        let mut folds = Folds::new(area);
        let tab_size = area.tab_size();
        let line_count = area.line_count();
        let mut start_indents: Vec<usize> = Vec::new();
        let mut next_start = 0;
        let mut current = 0;
        let mut l = 0;
        while l < line_count {
            let mut line = area.token_line(l);
            let number = l;
            l += 1;
            let Some(indent) = python_indent(&line, tab_size) else { continue };
            if indent == current {
                next_start = line.start + indent;
            } else if indent > current {
                while l < line_count && line.last_important().is_some_and(|k| k.is_char('\\')) {
                    line = area.token_line(l);
                    l += 1;
                }
                folds.open(FoldType::Code, next_start);
                start_indents.push(current);
                next_start = line.start + indent;
            } else {
                next_start = line.start + indent;
                let previous = (0..number).rev().map(|l| area.token_line(l)).find(|l| l.last_important().is_some());
                let end = previous.and_then(|l| l.first().map(|k| k.end_offset() - 1)).unwrap_or(0);
                let mut found = false;
                while start_indents.last().is_some_and(|i| *i >= indent) {
                    let Some(f) = folds.current.take() else { break };
                    f.set_end_offset(end);
                    folds.current = f.parent();
                    start_indents.pop();
                    found = true;
                }
                if let Some(f) = folds.current.clone().filter(|_| !found) {
                    folds.remove(&f);
                }
            }
            current = indent;
        }
        folds.top
    }
}

/// Number of chars at the beginning of a line; `None` for lines without code.
fn python_indent(line: &TokenLine, tab_size: usize) -> Option<usize> {
    if matches!(line.first()?.token_type, t::LITERAL_STRING_DOUBLE_QUOTE | t::LITERAL_CHAR) {
        return None;
    }
    let k = line.iter().find(|k| !k.is_whitespace())?;
    (k.token_type != t::COMMENT_EOL).then(|| indent_width(&line.text[..k.range.start], tab_size))
}

/// Width of white space in chars.
pub(crate) fn indent_width(text: &[char], tab_size: usize) -> usize {
    let tab_size = tab_size.max(1);
    text.iter().fold(0, |w, c| if *c == '\t' { (w + tab_size) / tab_size * tab_size } else { w + 1 })
}

/// Folds indented lines.
pub struct YamlFoldParser;

impl FoldParser for YamlFoldParser {
    fn folds(&self, area: &RSyntaxTextArea) -> Vec<Fold> {
        let mut folds = Folds::new(area);
        let mut indents: Vec<usize> = Vec::new();
        let mut last_offset = 0;
        for line in folds.lines() {
            let Some(last) = line.last() else { continue };
            let first = line.iter().find(|k| !k.text().iter().all(|c| *c <= ' '));
            let mut indent = first.map_or(line.text.len(), |k| k.range.start);
            if first.is_some_and(|k| k.is_char('-')) {
                indent += 1;
            }
            while indents.last().is_some_and(|i| *i >= indent) && folds.current.is_some() {
                folds.close(last_offset);
                indents.pop();
            }
            let rest = first.filter(|k| !k.is_char('-') || k.next().is_some());
            last_offset = if rest.is_some() { last.offset() } else { line.start };
            folds.open(FoldType::Code, line.start);
            indents.push(indent);
        }
        folds.top
    }
}
