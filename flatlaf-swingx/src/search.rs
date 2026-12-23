//! Searching in components (`org.jdesktop.swingx.search`).

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use flatlaf::swing::renderer::value_text;
use flatlaf::swing::{list, table, tree};
use flatlaf::ui::Kind;
use flatlaf::{Color, Component};
use regex::Regex;

use crate::highlighter::{predicate, Highlighter};
use crate::{JXList, JXTable, JXTree};

/// Which part of a text must match (`PatternModel.MATCH_RULE_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchRule {
    Contains,
    Equals,
    StartsWith,
    EndsWith,
}

impl MatchRule {
    pub const ALL: [MatchRule; 4] = [MatchRule::Contains, MatchRule::Equals, MatchRule::StartsWith, MatchRule::EndsWith];
}

/// Creates regular expressions from the raw text (`PatternModel.RegexCreator`).
pub type RegexCreator = Rc<dyn Fn(&str, MatchRule) -> String>;

/// The property of a [`PatternModel`] that has changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternProperty {
    Pattern,
    RawText,
    Empty,
    CaseSensitive,
    Wrapping,
    Backwards,
    Incremental,
    FoundIndex,
    MatchRule,
    RegexCreator,
}

type PatternListener = Rc<dyn Fn(&PatternModel, PatternProperty)>;

/// What to search and how (`PatternModel`).
pub struct PatternModel {
    raw_text: RefCell<String>,
    pattern: RefCell<Option<Regex>>,
    creator: RefCell<RegexCreator>,
    rule: Cell<MatchRule>,
    case_sensitive: Cell<bool>,
    wrapping: Cell<bool>,
    backwards: Cell<bool>,
    incremental: Cell<bool>,
    found_index: Cell<Option<usize>>,
    listeners: RefCell<Vec<(u64, PatternListener)>>,
    next_id: Cell<u64>,
}

impl Default for PatternModel {
    fn default() -> PatternModel {
        PatternModel {
            raw_text: RefCell::default(),
            pattern: RefCell::default(),
            creator: RefCell::new(PatternModel::literal()),
            rule: Cell::new(MatchRule::Contains),
            case_sensitive: Cell::new(false),
            wrapping: Cell::new(false),
            backwards: Cell::new(false),
            incremental: Cell::new(false),
            found_index: Cell::new(None),
            listeners: RefCell::default(),
            next_id: Cell::new(0),
        }
    }
}

impl PatternModel {
    pub fn new() -> PatternModel {
        PatternModel::default()
    }
    /// The raw text is searched as it is.
    pub fn literal() -> RegexCreator {
        Rc::new(|s, rule| {
            let s = regex::escape(s);
            match rule {
                MatchRule::Contains => s,
                MatchRule::Equals => format!("^{s}$"),
                MatchRule::StartsWith => format!("^{s}"),
                MatchRule::EndsWith => format!("{s}$"),
            }
        })
    }
    /// The raw text is a regular expression. The rule is ignored.
    pub fn regular_expression() -> RegexCreator {
        Rc::new(|s, _| s.to_string())
    }

    /// Adds a listener and returns an ID for [`remove_listener`](Self::remove_listener).
    pub fn add_listener(&self, f: impl Fn(&PatternModel, PatternProperty) + 'static) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.listeners.borrow_mut().push((id, Rc::new(f)));
        id
    }
    pub fn remove_listener(&self, id: u64) {
        self.listeners.borrow_mut().retain(|l| l.0 != id);
    }
    fn fire(&self, p: PatternProperty) {
        let listeners = self.listeners.borrow().clone();
        listeners.iter().for_each(|l| (l.1)(self, p));
    }
    fn set_flag(&self, flag: &Cell<bool>, v: bool, p: PatternProperty) -> bool {
        let changed = flag.replace(v) != v;
        if changed {
            if p == PatternProperty::CaseSensitive {
                self.update_pattern();
            }
            self.fire(p);
        }
        changed
    }
    /// Uses no pattern if the regular expression is invalid.
    fn update_pattern(&self) -> bool {
        let s = self.raw_text.borrow().clone();
        let new = (!s.is_empty()).then(|| {
            let creator = self.creator.borrow().clone();
            let s = creator(&s, self.rule.get());
            Regex::new(&if self.case_sensitive.get() { s } else { format!("(?i){s}") })
        });
        let valid = !matches!(new, Some(Err(_)));
        let new = new.and_then(Result::ok);
        let changed = self.pattern.borrow().as_ref().map(Regex::as_str) != new.as_ref().map(Regex::as_str);
        *self.pattern.borrow_mut() = new;
        if changed {
            self.fire(PatternProperty::Pattern);
        }
        valid
    }

    /// The pattern; `None` if the text is empty or not a valid regular expression.
    pub fn pattern(&self) -> Option<Regex> {
        self.pattern.borrow().clone()
    }
    pub fn raw_text(&self) -> String {
        self.raw_text.borrow().clone()
    }
    /// Returns `false` if the text is not a valid regular expression.
    pub fn set_raw_text(&self, s: &str) -> bool {
        let old = self.raw_text.replace(s.to_string());
        if old == s {
            return true;
        }
        let valid = self.update_pattern();
        self.fire(PatternProperty::RawText);
        if old.is_empty() != s.is_empty() {
            self.fire(PatternProperty::Empty);
        }
        valid
    }
    pub fn is_empty(&self) -> bool {
        self.raw_text.borrow().is_empty()
    }
    pub fn match_rule(&self) -> MatchRule {
        self.rule.get()
    }
    pub fn set_match_rule(&self, r: MatchRule) {
        if self.rule.replace(r) != r {
            self.update_pattern();
            self.fire(PatternProperty::MatchRule);
        }
    }
    pub fn set_regex_creator(&self, f: RegexCreator) {
        *self.creator.borrow_mut() = f;
        self.update_pattern();
        self.fire(PatternProperty::RegexCreator);
    }
    pub fn is_case_sensitive(&self) -> bool {
        self.case_sensitive.get()
    }
    pub fn set_case_sensitive(&self, v: bool) {
        self.set_flag(&self.case_sensitive, v, PatternProperty::CaseSensitive);
    }
    /// Whether the search continues at the other end.
    pub fn is_wrapping(&self) -> bool {
        self.wrapping.get()
    }
    pub fn set_wrapping(&self, v: bool) {
        self.set_flag(&self.wrapping, v, PatternProperty::Wrapping);
    }
    pub fn is_backwards(&self) -> bool {
        self.backwards.get()
    }
    pub fn set_backwards(&self, v: bool) {
        self.set_flag(&self.backwards, v, PatternProperty::Backwards);
    }
    /// Whether to search while typing.
    pub fn is_incremental(&self) -> bool {
        self.incremental.get()
    }
    pub fn set_incremental(&self, v: bool) {
        self.set_flag(&self.incremental, v, PatternProperty::Incremental);
    }
    pub fn found_index(&self) -> Option<usize> {
        self.found_index.get()
    }
    pub fn set_found_index(&self, i: Option<usize>) {
        if self.found_index.replace(i) != i {
            self.fire(PatternProperty::FoundIndex);
        }
    }

    /// Searches from the last found index. Returns whether something was found;
    /// if not, the found index is reset.
    pub fn find(&self, s: &dyn Searchable, backwards: bool) -> bool {
        let p = self.pattern();
        let mut found = s.search(p.as_ref(), self.found_index(), backwards);
        if found.is_none() && self.is_wrapping() && self.found_index().is_some() {
            found = s.search(p.as_ref(), None, backwards);
        }
        self.set_found_index(found);
        found.is_some()
    }
}

/// Something that can be searched (`Searchable`).
pub trait Searchable {
    /// Searches from the given index, or from the start (from the end if searching backwards).
    /// Shows and returns the found index.
    ///
    /// Searching again from an index that was just found continues after the match.
    /// The index is a row in tables, lists and trees, and an offset in texts.
    fn search(&self, pattern: Option<&Regex>, start: Option<usize>, backwards: bool) -> Option<usize>;
    /// The component that is searched.
    fn target(&self) -> Component;
}

/// Searches in the cells of a table, list or tree.
pub struct CellSearchable {
    c: Component,
    /// row, column and pattern of the last match
    last: RefCell<Option<(usize, usize, String)>>,
    mark: Cell<bool>,
}

impl CellSearchable {
    pub fn new(c: Component) -> CellSearchable {
        CellSearchable { c, last: RefCell::default(), mark: Cell::new(false) }
    }
    /// Whether the match is highlighted instead of selected (`AbstractSearchable.MATCH_HIGHLIGHTER`).
    pub fn set_match_highlighter_enabled(&self, enabled: bool) {
        self.mark.set(enabled);
        if !enabled {
            self.highlight(None);
        }
    }
    fn size(&self) -> (usize, usize) {
        match self.c.kind() {
            Kind::Table => (self.c.row_count(), self.c.column_count()),
            Kind::Tree => (self.c.tree_rows().len(), 1),
            _ => (self.c.list_len(), 1),
        }
    }
    fn text(&self, row: usize, column: usize) -> String {
        let c = self.c;
        match c.kind() {
            Kind::Table => JXTable::of(c).map_or_else(|| value_text(&c.cell_value(row, column)), |t| t.string_at(row, column)),
            Kind::Tree => JXTree::of(c).map_or_else(|| c.node_of_row(row).map(|n| value_text(&c.tree_model().value(n))).unwrap_or_default(), |t| t.string_at(row)),
            _ => JXList::of(c).map_or_else(|| c.list_item(row).map(|v| value_text(&v)).unwrap_or_default(), |l| l.string_at(row)),
        }
    }
    fn highlight(&self, cell: Option<(usize, usize)>) {
        let h = cell.map(|(row, column)| {
            let yellow = Some(Color::rgb(0xff, 0xff, 0));
            Highlighter::colors(predicate::cell(row, column), yellow, None, yellow, None)
        });
        if let Some(t) = JXTable::of(self.c) {
            t.set_match_highlighter(h);
        } else if let Some(t) = JXTree::of(self.c) {
            t.set_match_highlighter(h);
        } else if let Some(l) = JXList::of(self.c) {
            l.set_match_highlighter(h);
        }
    }
    fn show(&self, row: usize, column: usize) {
        let c = self.c;
        if self.mark.get() {
            self.highlight(Some((row, column)));
        }
        match c.kind() {
            Kind::Table => {
                if !self.mark.get() {
                    c.column_selection().set_interval(column, column);
                    c.row_selection().set_interval(row, row);
                }
                flatlaf::swing::scroll::scroll_rect_to_visible(c, table::cell_rect(c, row, column, true));
            }
            Kind::Tree => {
                if !self.mark.get() {
                    c.set_selected_rows(row, row);
                }
                if let Some(r) = tree::row_bounds(c, row) {
                    flatlaf::swing::scroll::scroll_rect_to_visible(c, r);
                }
            }
            _ => {
                if !self.mark.get() {
                    c.set_selected_index(Some(row));
                }
                if let Some(r) = list::cell_bounds(c, row) {
                    flatlaf::swing::scroll::scroll_rect_to_visible(c, r);
                }
            }
        }
    }
    fn find(&self, p: &Regex, start: Option<usize>, backwards: bool) -> Option<(usize, usize)> {
        let (rows, columns) = self.size();
        if columns == 0 || start.is_some_and(|s| s >= rows) {
            return None;
        }
        let cells = rows * columns;
        // position of the first cell (counted row by row) that is searched
        let last = self.last.borrow().as_ref().filter(|l| Some(l.0) == start && l.2 == p.as_str()).map(|l| l.0 * columns + l.1);
        let matches = |i: &usize| p.is_match(&self.text(i / columns, i % columns));
        let found = if backwards {
            let end = last.unwrap_or_else(|| start.map_or(cells, |s| (s + 1) * columns));
            (0..end).rev().find(matches)
        } else {
            let first = last.map_or(start.unwrap_or(0) * columns, |l| l + 1);
            (first..cells).find(matches)
        };
        found.map(|i| (i / columns, i % columns))
    }
}

impl Searchable for CellSearchable {
    fn search(&self, pattern: Option<&Regex>, start: Option<usize>, backwards: bool) -> Option<usize> {
        let found = pattern.filter(|p| !p.as_str().is_empty()).and_then(|p| Some((self.find(p, start, backwards)?, p)));
        *self.last.borrow_mut() = found.map(|((row, column), p)| (row, column, p.as_str().to_string()));
        match found {
            Some(((row, column), _)) => self.show(row, column),
            None if self.mark.get() => self.highlight(None),
            None => {}
        }
        found.map(|f| f.0 .0)
    }
    fn target(&self) -> Component {
        self.c
    }
}

/// Searches in the document of a text component (`JXEditorPane.DocumentSearchable`).
/// Indices are character offsets. The match is selected.
pub struct TextSearchable {
    c: Component,
    /// start and end of the last match
    last: Cell<Option<(usize, usize)>>,
}

impl TextSearchable {
    pub fn new(c: Component) -> TextSearchable {
        TextSearchable { c, last: Cell::new(None) }
    }
}

impl Searchable for TextSearchable {
    fn search(&self, pattern: Option<&Regex>, start: Option<usize>, backwards: bool) -> Option<usize> {
        let text = self.c.text();
        let chars = |byte: usize| text[..byte].chars().count();
        let found = pattern.filter(|p| !p.as_str().is_empty()).and_then(|p| {
            let mut all = p.find_iter(&text).filter(|m| !m.is_empty()).map(|m| (chars(m.start()), chars(m.end())));
            let again = self.last.get().filter(|l| Some(l.0) == start);
            if backwards {
                let end = start.unwrap_or(usize::MAX);
                all.take_while(|m| if again.is_some() { m.0 < end } else { m.0 <= end }).last()
            } else {
                let first = again.map(|l| l.1).or(start).unwrap_or(0);
                all.find(|m| m.0 >= first)
            }
        });
        self.last.set(found);
        if let Some((a, b)) = found {
            self.c.select(a, b);
        }
        found.map(|f| f.0)
    }
    fn target(&self) -> Component {
        self.c
    }
}

/// Texts that were searched, the newest first (`RecentSearches`).
pub struct RecentSearches {
    texts: RefCell<Vec<String>>,
    max: Cell<usize>,
    listeners: RefCell<Vec<Rc<dyn Fn(&RecentSearches)>>>,
    file: Option<PathBuf>,
}

impl RecentSearches {
    pub fn new(texts: Vec<String>) -> RecentSearches {
        RecentSearches { texts: RefCell::new(texts), max: Cell::new(5), listeners: RefCell::default(), file: None }
    }
    /// Loads the texts from a text file, one per line. Changes are stored in the file.
    pub fn with_file(file: &Path) -> RecentSearches {
        let texts = std::fs::read_to_string(file).unwrap_or_default();
        RecentSearches { file: Some(file.into()), ..RecentSearches::new(texts.lines().filter(|l| !l.is_empty()).map(Into::into).collect()) }
    }
    fn save(&self) -> std::io::Result<()> {
        let Some(f) = &self.file else { return Ok(()) };
        if let Some(d) = f.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(f, self.texts.borrow().iter().map(|t| format!("{}\n", t.replace('\n', " "))).collect::<String>())
    }
    pub fn texts(&self) -> Vec<String> {
        self.texts.borrow().clone()
    }
    pub fn len(&self) -> usize {
        self.texts.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Adds a text or moves it to the first place. Blank texts are ignored.
    pub fn put(&self, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        let mut t = self.texts.borrow_mut();
        t.retain(|s| s != text);
        t.insert(0, text.to_string());
        t.truncate(self.max.get());
        drop(t);
        self.fire();
    }
    pub fn clear(&self) {
        if !self.texts.take().is_empty() {
            self.fire();
        }
    }
    pub fn max(&self) -> usize {
        self.max.get()
    }
    pub fn set_max(&self, max: usize) {
        self.max.set(max);
        self.texts.borrow_mut().truncate(max);
    }
    /// Adds a listener that is invoked after a change, e.g. to store the texts.
    pub fn on_change(&self, f: impl Fn(&RecentSearches) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(f));
    }
    fn fire(&self) {
        // searching must also work if the file can not be written
        let _ = self.save();
        let l = self.listeners.borrow().clone();
        l.iter().for_each(|f| f(self));
    }
}
