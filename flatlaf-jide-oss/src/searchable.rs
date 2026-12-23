//! Searching in components while typing (`Searchable` and its subclasses).
//!
//! [`install_searchable`] makes lists, tables, trees, combo boxes and text components searchable. If
//! the user types a character, a popup with the search text is shown and the first match is selected.
//! `UP` and `DOWN` go to the previous and next match, `HOME` and `END` to the first and last one, and
//! `CTRL` adds the match to the selection. In text components, `CTRL+F` starts searching.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::swing::constants::{BOTTOM, CENTER, LEFT, RIGHT, TOP};
use flatlaf::swing::layout::{FlowAlign, FlowLayout};
use flatlaf::swing::{scroll, text};
use flatlaf::ui::border::{CompoundBorder, EmptyBorder, LineBorder};
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::modifiers::{ALT, CTRL, META, SHIFT};
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind};
use flatlaf::ui::popup::{self, Popup};
use flatlaf::ui::timer::Timer;
use flatlaf::{ui_manager, Color, Component, Insets, Point, Value};
use regex::{Regex, RegexBuilder};

use crate::converter;
use crate::utils::WildcardSupport;

/// A place where the search text was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Match {
    /// Index of the element, or location in the text.
    pub index: usize,
    /// Number of characters.
    pub length: usize,
}

/// The current location in a component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub index: usize,
    /// Whether the next match may be at the same index.
    pub before: bool,
}

/// Access to the elements of a component. Implement it to search in other components.
pub trait SearchTarget {
    fn component(&self) -> Component;
    fn element_count(&self) -> usize;
    fn element(&self, index: usize) -> Value;
    /// Selected element or location of the caret.
    fn current(&self) -> Option<Position>;
    /// Selects a match, or adds it to the selection.
    fn select(&self, m: Match, add: bool);
    /// The matches if not the elements are searched, but a text.
    fn find_all(&self, _pattern: &Regex) -> Option<Vec<Match>> {
        None
    }
    /// Marks matches in a text with a color.
    fn highlight(&self, _matches: &[Match], _color: Color) {}
    /// Whether a key starts searching. The default are letters, digits and wildcards.
    fn is_activate_key(&self, k: &KeyEvent) -> bool {
        k.kind == KeyEventKind::Typed && k.modifiers & (CTRL | ALT | META) == 0 && k.ch.is_some_and(|c| c.is_alphanumeric() || c == '*' || c == '?')
    }
    /// Invoked when searching starts or ends.
    fn set_searching(&self, _v: bool) {}
}

/// Options of a [`Searchable`].
#[derive(Clone)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    /// Whether to continue at the other end if there are no more matches for `UP` and `DOWN`.
    pub repeats: bool,
    /// Characters with a special meaning; `None` disables them.
    pub wildcards: Option<WildcardSupport>,
    /// Whether elements must start with the search text.
    pub from_start: bool,
    pub whole_words: bool,
    /// Whether to search backwards while typing.
    pub reverse_order: bool,
    /// Text of the popup before the search text; `None` uses the default.
    pub search_label: Option<String>,
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    /// Color of the search text if nothing was found.
    pub mismatch_foreground: Color,
    /// Color for marking matches in texts.
    pub highlight_color: Color,
    /// `TOP`, `BOTTOM`, `LEFT`, `RIGHT` or `CENTER`
    pub popup_location: i32,
    /// The popup is shown relative to this component; the default is the scroll pane.
    pub popup_relative_to: Option<Component>,
    /// Milliseconds after the last key until the search starts.
    pub searching_delay: u64,
    /// Milliseconds after the last key until the popup is hidden; 0 never hides it.
    pub popup_timeout: u64,
    /// Whether to show the number of matches in the popup.
    pub count_match: bool,
    /// Whether to hide the popup if the component loses the focus or its elements are changed.
    pub hide_popup_on_event: bool,
    /// Whether to react to changed elements.
    pub process_model_changes: bool,
    /// Whether the popup of a combo box is shown while searching.
    pub show_combo_box_popup: bool,
}
impl Default for SearchOptions {
    fn default() -> SearchOptions {
        SearchOptions {
            case_sensitive: false,
            repeats: false,
            wildcards: Some(WildcardSupport::default()),
            from_start: true,
            whole_words: false,
            reverse_order: false,
            search_label: None,
            foreground: None,
            background: None,
            mismatch_foreground: Color::rgb(255, 0, 0),
            highlight_color: Color::rgb(204, 204, 255),
            popup_location: TOP,
            popup_relative_to: None,
            searching_delay: 0,
            popup_timeout: 0,
            count_match: false,
            hide_popup_on_event: true,
            process_model_changes: true,
            show_combo_box_popup: true,
        }
    }
}

/// Events of a [`Searchable`].
#[derive(Clone, Debug, PartialEq)]
pub enum SearchableEvent {
    /// The popup was shown.
    Start,
    /// The popup was hidden.
    End,
    Change { text: String, old_text: String },
    Match { text: String, found: Match, value: Value },
    NoMatch { text: String },
    /// The elements of the component were changed.
    ModelChange,
}

type Converter = Rc<dyn Fn(&Value) -> String>;
type Listener = Rc<dyn Fn(&Searchable, &SearchableEvent)>;

struct SearchPopup {
    popup: Popup,
    text: Component,
    status: Component,
}

struct Inner {
    target: Box<dyn SearchTarget>,
    options: RefCell<SearchOptions>,
    converter: RefCell<Option<Converter>>,
    listeners: RefCell<Vec<Listener>>,
    /// Search text while the popup is visible.
    text: RefCell<Option<String>>,
    popup: RefCell<Option<SearchPopup>>,
    popup_enabled: Cell<bool>,
    installed: Cell<bool>,
    /// > 0 while the component is changed by the search
    busy: Cell<bool>,
    search_timer: Timer,
    hide_timer: Timer,
}

/// Searches in a component. It is installed until [`Searchable::uninstall`] is invoked.
#[derive(Clone)]
pub struct Searchable(Rc<Inner>);

const CLIENT_PROPERTY: &str = "Searchable";

impl Searchable {
    pub fn new(target: impl SearchTarget + 'static) -> Searchable {
        let c = target.component();
        let s = Searchable(Rc::new(Inner {
            target: Box::new(target),
            options: RefCell::default(),
            converter: RefCell::default(),
            listeners: RefCell::default(),
            text: RefCell::default(),
            popup: RefCell::default(),
            popup_enabled: Cell::new(true),
            installed: Cell::new(true),
            busy: Cell::new(false),
            search_timer: Timer::new(),
            hide_timer: Timer::new(),
        }));
        if let Some(old) = Searchable::of(c) {
            old.uninstall();
        }
        c.put_client_property(CLIENT_PROPERTY, Value::Object(Rc::new(s.clone())));
        let s2 = s.clone();
        flatlaf::ui::add_event_handler(c, Rc::new(move |_, e| s2.0.installed.get() && s2.handle_event(e)));
        let s2 = s.clone();
        c.add_property_listener(Rc::new(move |_, name, _, _| {
            if name == "model" && s2.0.installed.get() {
                s2.model_changed();
            }
        }));
        if c.kind().is_text_component() {
            let s2 = s.clone();
            c.on_text_change(move |_| {
                if s2.0.installed.get() {
                    s2.0.target.highlight(&[], Color::BLACK);
                    s2.model_changed();
                }
            });
        }
        s
    }
    /// The installed searchable of a component.
    pub fn of(c: Component) -> Option<Searchable> {
        c.client_property(CLIENT_PROPERTY).as_object::<Searchable>().cloned()
    }
    pub fn uninstall(&self) {
        self.hide_popup();
        self.0.target.highlight(&[], Color::BLACK);
        self.0.installed.set(false);
        self.component().put_client_property(CLIENT_PROPERTY, Value::Null);
    }
    pub fn component(&self) -> Component {
        self.0.target.component()
    }
    pub fn options(&self) -> SearchOptions {
        self.0.options.borrow().clone()
    }
    pub fn set_options(&self, f: impl FnOnce(&mut SearchOptions)) {
        f(&mut self.0.options.borrow_mut());
    }
    /// Sets a function that converts elements to texts. The default are the converters of
    /// [`crate::converter`].
    pub fn set_converter(&self, f: Option<Converter>) {
        *self.0.converter.borrow_mut() = f;
    }
    pub fn add_listener(&self, l: impl Fn(&Searchable, &SearchableEvent) + 'static) {
        self.0.listeners.borrow_mut().push(Rc::new(l));
    }
    fn fire(&self, e: SearchableEvent) {
        let l = self.0.listeners.borrow().clone();
        l.iter().for_each(|l| l(self, &e));
    }

    //---- searching ----

    /// Text of an element.
    pub fn element_text(&self, index: usize) -> String {
        let v = self.0.target.element(index);
        let f = self.0.converter.borrow().clone();
        f.map_or_else(|| converter::to_string(&v), |f| f(&v))
    }
    /// Texts of all elements.
    pub fn element_texts(&self) -> Vec<String> {
        (0..self.0.target.element_count()).map(|i| self.element_text(i)).collect()
    }
    fn pattern(&self, text: &str) -> Option<Regex> {
        let o = self.0.options.borrow();
        let mut p = o.wildcards.map_or_else(|| regex::escape(text), |w| w.convert(text));
        if o.whole_words {
            p = format!(r"\b(?:{p})\b");
        }
        RegexBuilder::new(&p).case_insensitive(!o.case_sensitive).dot_matches_new_line(false).build().ok()
    }
    /// All matches in the order of the component.
    pub fn find_all(&self, text: &str) -> Vec<Match> {
        let Some(p) = self.pattern(text) else { return Vec::new() };
        if let Some(m) = self.0.target.find_all(&p) {
            return if text.is_empty() { Vec::new() } else { m };
        }
        let from_start = self.0.options.borrow().from_start;
        let matches = |i: usize| {
            let s = self.element_text(i);
            let m = p.find(&s).filter(|m| !from_start || m.start() == 0)?;
            Some(Match { index: i, length: m.as_str().chars().count() })
        };
        (0..self.0.target.element_count()).filter_map(matches).collect()
    }
    pub fn find_first(&self, text: &str) -> Option<Match> {
        let m = self.find_all(text);
        if self.0.options.borrow().reverse_order { m.last() } else { m.first() }.copied()
    }
    pub fn find_last(&self, text: &str) -> Option<Match> {
        self.find_all(text).last().copied()
    }
    /// Index of the first element that is equal to the text.
    pub fn find_first_exactly(&self, text: &str) -> Option<usize> {
        let case_sensitive = self.0.options.borrow().case_sensitive;
        (0..self.0.target.element_count()).find(|i| {
            let t = self.element_text(*i);
            t == text || !case_sensitive && t.to_lowercase() == text.to_lowercase()
        })
    }
    /// Finds the match after the selected element or caret.
    pub fn find_next(&self, text: &str) -> Option<Match> {
        let all = self.find_all(text);
        let after = |m: &&Match| self.0.target.current().is_none_or(|p| m.index > p.index || p.before && m.index == p.index);
        all.iter().find(after).or(all.first().filter(|_| self.0.options.borrow().repeats)).copied()
    }
    /// Finds the match before the selected element or caret.
    pub fn find_previous(&self, text: &str) -> Option<Match> {
        let all = self.find_all(text);
        let before = |m: &&Match| self.0.target.current().is_some_and(|p| m.index < p.index);
        all.iter().rfind(before).or(all.last().filter(|_| self.0.options.borrow().repeats)).copied()
    }
    /// Finds the match at or after the selected element or caret, or otherwise the first one.
    pub fn find_from_cursor(&self, text: &str) -> Option<Match> {
        let all = self.find_all(text);
        let i = self.0.target.current().map_or(0, |p| p.index);
        if self.0.options.borrow().reverse_order {
            return all.iter().rfind(|m| m.index <= i).or(all.last()).copied();
        }
        all.iter().find(|m| m.index >= i).or(all.first()).copied()
    }
    /// Selects a match.
    pub fn select(&self, m: Match, add: bool) {
        self.0.busy.set(true);
        self.0.target.select(m, add);
        self.0.busy.set(false);
    }
    /// Selects all matches, or marks them in a text.
    pub fn select_all(&self, text: &str) {
        let all = self.find_all(text);
        for (i, m) in all.iter().enumerate() {
            self.select(*m, i > 0);
        }
        self.highlight(&all);
    }
    /// Marks matches in a text.
    pub fn highlight(&self, matches: &[Match]) {
        let color = self.0.options.borrow().highlight_color;
        self.0.target.highlight(matches, color);
    }
    /// Index of the selected element, or location of the caret.
    pub fn current_index(&self) -> Option<usize> {
        self.0.target.current().map(|p| p.index)
    }
    fn value_of(&self, m: Match) -> Value {
        self.0.target.element(m.index)
    }

    //---- popup ----

    /// The text that the user has typed into the popup.
    pub fn searching_text(&self) -> String {
        self.0.text.borrow().clone().unwrap_or_default()
    }
    pub fn is_popup_visible(&self) -> bool {
        self.0.text.borrow().is_some()
    }
    /// Whether typing shows the popup. It is disabled if a [`crate::SearchableBar`] is used.
    pub fn set_popup_enabled(&self, v: bool) {
        self.0.popup_enabled.set(v);
        if !v {
            self.hide_popup();
        }
    }
    /// Shows the popup and searches the text.
    pub fn show_popup(&self, text: &str) {
        if self.is_popup_visible() {
            return self.set_searching_text(text);
        }
        *self.0.text.borrow_mut() = Some(String::new());
        self.create_popup();
        self.fire(SearchableEvent::Start);
        if self.0.options.borrow().show_combo_box_popup {
            self.0.target.set_searching(true);
        }
        self.set_searching_text(text);
    }
    pub fn hide_popup(&self) {
        self.0.search_timer.stop();
        self.0.hide_timer.stop();
        let popup = self.0.popup.borrow_mut().take();
        if let Some(p) = popup {
            p.popup.hide();
        }
        if self.0.text.borrow_mut().take().is_some() {
            self.fire(SearchableEvent::End);
            self.0.target.set_searching(false);
        }
    }
    fn create_popup(&self) {
        let c = self.component();
        if c.window().is_none() {
            return;
        }
        let o = self.0.options.borrow();
        let fg = o.foreground.or_else(|| ui_manager::get_color("ToolTip.foreground"));
        let bg = o.background.or_else(|| ui_manager::get_color("ToolTip.background"));
        let label = |s: &str, fg| {
            let l = Component::label(s);
            l.set_foreground(fg);
            l
        };
        let p = Component::panel(FlowLayout::new(FlowAlign::Leading, 0, 0));
        p.set_background(bg);
        let line = ui_manager::get_color("controlShadow").or_else(|| ui_manager::get_color("Component.borderColor")).unwrap_or(Color::rgb(128, 128, 128));
        p.set_border(Some(Rc::new(CompoundBorder::new(Some(Rc::new(LineBorder::new(line, 1))), Some(Rc::new(EmptyBorder::new(Insets::new(0, 6, 1, 8))))))));
        let (text, status) = (label("", fg), label("", Some(o.mismatch_foreground)));
        let gap = |l: Component| l.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 2, 0, 0)))));
        gap(text);
        gap(status);
        p.add(label(o.search_label.as_deref().unwrap_or("Search for:"), fg));
        p.add(text);
        p.add(status);
        drop(o);
        let l = self.popup_location(p);
        let popup = popup::show(Some(c), p, l.x, l.y);
        *self.0.popup.borrow_mut() = Some(SearchPopup { popup, text, status });
    }
    /// Location of the popup in the window.
    fn popup_location(&self, contents: Component) -> Point {
        let o = self.0.options.borrow();
        let c = self.component();
        let relative = o.popup_relative_to.unwrap_or_else(|| c.ancestor_of_kind(Kind::ScrollPane).unwrap_or(c));
        let (d, p) = (contents.preferred_size(), popup::to_window(relative, Point::new(0, 0)));
        let (x, y) = match o.popup_location {
            BOTTOM => (0, relative.height()),
            LEFT => (-d.width, 0),
            RIGHT => (relative.width(), 0),
            CENTER => ((relative.width() - d.width) / 2, (relative.height() - d.height) / 2),
            _ => (0, -d.height),
        };
        // keep it within the window
        let (w, h) = c.window().map_or((i32::MAX, i32::MAX), |w| (w.width(), w.height()));
        Point::new((p.x + x).min(w - d.width).max(0), (p.y + y).min(h - d.height).max(0))
    }
    /// Changes the text of the popup and searches it.
    fn set_searching_text(&self, text: &str) {
        let old = self.0.text.borrow_mut().replace(text.to_string()).unwrap_or_default();
        self.update_popup(None, 0);
        self.fire(SearchableEvent::Change { text: text.into(), old_text: old });
        let delay = self.0.options.borrow().searching_delay;
        if delay > 0 {
            let s = self.clone();
            self.0.search_timer.start(delay, None, move || s.search_from_cursor());
        } else {
            self.search_from_cursor();
        }
    }
    fn search_from_cursor(&self) {
        let text = self.searching_text();
        if text.is_empty() {
            self.0.target.highlight(&[], Color::BLACK);
            return self.update_popup(None, 0);
        }
        let m = self.find_from_cursor(&text);
        self.found(m, false);
    }
    /// Shows the result of a search.
    fn found(&self, m: Option<Match>, add: bool) {
        let text = self.searching_text();
        match m {
            Some(m) => {
                self.select(m, add);
                self.highlight(&[m]);
                let count = if self.0.options.borrow().count_match { self.find_all(&text).len() } else { 0 };
                self.update_popup(Some(true), count);
                self.fire(SearchableEvent::Match { text, found: m, value: self.value_of(m) });
            }
            None => {
                self.update_popup(Some(false), 0);
                self.fire(SearchableEvent::NoMatch { text });
            }
        }
    }
    fn update_popup(&self, found: Option<bool>, count: usize) {
        self.restart_hide_timer();
        let popup = self.0.popup.borrow();
        let Some(p) = popup.as_ref() else { return };
        let o = self.0.options.borrow();
        let fg = o.foreground.or_else(|| ui_manager::get_color("ToolTip.foreground"));
        p.text.set_text(&self.searching_text());
        p.text.set_foreground(if found == Some(false) { Some(o.mismatch_foreground) } else { fg });
        p.status.set_foreground(if found == Some(false) { Some(o.mismatch_foreground) } else { fg });
        let count = if count > 0 { format!("({count})") } else { String::new() };
        p.status.set_text(if found == Some(false) { "(no match)" } else { &count });
        drop(o);
        p.popup.pack();
        let l = self.popup_location(p.popup.contents());
        p.popup.set_location(l.x, l.y);
    }
    fn restart_hide_timer(&self) {
        let timeout = self.0.options.borrow().popup_timeout;
        if timeout > 0 {
            let s = self.clone();
            self.0.hide_timer.start(timeout, None, move || s.hide_popup());
        }
    }
    fn model_changed(&self) {
        if self.0.busy.get() || !self.0.options.borrow().process_model_changes {
            return;
        }
        if self.0.options.borrow().hide_popup_on_event {
            self.hide_popup();
        }
        self.fire(SearchableEvent::ModelChange);
    }

    //---- keys ----

    fn handle_event(&self, e: &Event) -> bool {
        match e {
            Event::Focus(f) if !f.gained && !f.temporary && self.0.options.borrow().hide_popup_on_event => {
                self.hide_popup();
                false
            }
            Event::Mouse(m) if m.kind == flatlaf::ui::event::MouseEventKind::Pressed => {
                self.hide_popup();
                false
            }
            Event::Key(k) if self.0.popup_enabled.get() => self.handle_key(k),
            _ => false,
        }
    }
    /// Processes a key of the component. Returns whether it was used.
    pub fn handle_key(&self, k: &KeyEvent) -> bool {
        if !self.is_popup_visible() {
            if !self.component().is_enabled() || !self.0.target.is_activate_key(k) {
                return false;
            }
            self.show_popup(&k.ch.filter(|c| k.kind == KeyEventKind::Typed && !c.is_control()).map(String::from).unwrap_or_default());
            return true;
        }
        let text = self.searching_text();
        if k.kind == KeyEventKind::Typed {
            let Some(c) = k.ch.filter(|c| !c.is_control() && k.modifiers & (CTRL | META) == 0) else { return false };
            self.set_searching_text(&format!("{text}{c}"));
            return true;
        }
        if k.kind == KeyEventKind::Released {
            return false;
        }
        let ctrl = k.modifiers & (CTRL | META) != 0;
        let go = |m: Option<Match>| {
            // stay at the current match if there is no other one
            self.found(m.or_else(|| self.find_from_cursor(&text)), ctrl);
            true
        };
        match k.key.as_str() {
            "DOWN" => go(self.find_next(&text)),
            "UP" => go(self.find_previous(&text)),
            "HOME" => go(self.find_all(&text).first().copied()),
            "END" => go(self.find_last(&text)),
            "A" if ctrl => {
                self.select_all(&text);
                true
            }
            "BACK_SPACE" => {
                if !text.is_empty() {
                    let mut t = text.clone();
                    t.pop();
                    self.set_searching_text(&t);
                }
                true
            }
            "ENTER" | "TAB" => {
                self.hide_popup();
                false
            }
            "ESCAPE" | "LEFT" | "RIGHT" | "PAGE_UP" | "PAGE_DOWN" => {
                self.hide_popup();
                true
            }
            // the character is added when it is typed
            "SPACE" => true,
            _ => k.modifiers & !SHIFT == 0 && k.key.len() == 1,
        }
    }
}

//---- lists ----

struct ListTarget(Component);
impl SearchTarget for ListTarget {
    fn component(&self) -> Component {
        self.0
    }
    fn element_count(&self) -> usize {
        self.0.list_len()
    }
    fn element(&self, index: usize) -> Value {
        self.0.list_item(index).unwrap_or_default()
    }
    fn current(&self) -> Option<Position> {
        let s = self.0.list_selection();
        s.lead().filter(|i| s.is_selected(*i)).or(s.min()).map(|index| Position { index, before: false })
    }
    fn select(&self, m: Match, add: bool) {
        let s = self.0.list_selection();
        if add { s.add_interval(m.index, m.index) } else { s.set_interval(m.index, m.index) }
        self.0.ensure_index_is_visible(m.index);
    }
}

//---- combo boxes ----

struct ComboBoxTarget(Component);
impl SearchTarget for ComboBoxTarget {
    fn component(&self) -> Component {
        self.0
    }
    fn element_count(&self) -> usize {
        self.0.combo_len()
    }
    fn element(&self, index: usize) -> Value {
        self.0.combo_item(index).unwrap_or_default()
    }
    fn current(&self) -> Option<Position> {
        self.0.selected_index().map(|index| Position { index, before: false })
    }
    fn select(&self, m: Match, _: bool) {
        self.0.set_selected_index(Some(m.index));
    }
    /// Shows the items of the combo box.
    fn set_searching(&self, v: bool) {
        if v && self.0.is_showing() {
            self.0.set_combo_popup_visible(true);
        }
    }
}

//---- trees ----

struct TreeTarget {
    tree: Component,
    recursive: Rc<Cell<bool>>,
}
impl TreeTarget {
    fn nodes(&self) -> Vec<usize> {
        let t = self.tree;
        if !self.recursive.get() {
            return t.tree_rows().iter().map(|r| r.node).collect();
        }
        let m = t.tree_model();
        let mut nodes = Vec::new();
        let mut stack: Vec<usize> = m.root().into_iter().collect();
        while let Some(n) = stack.pop() {
            nodes.push(n);
            stack.extend((0..m.child_count(n)).rev().filter_map(|i| m.child(n, i)));
        }
        if !t.prop_bool("rootVisible") {
            nodes.remove(0);
        }
        nodes
    }
}
impl SearchTarget for TreeTarget {
    fn component(&self) -> Component {
        self.tree
    }
    fn element_count(&self) -> usize {
        self.nodes().len()
    }
    fn element(&self, index: usize) -> Value {
        self.nodes().get(index).map(|n| self.tree.tree_model().value(*n)).unwrap_or_default()
    }
    fn current(&self) -> Option<Position> {
        let t = self.tree;
        let n = t.lead_row().and_then(|r| t.node_of_row(r)).filter(|n| t.is_node_selected(*n)).or(t.selected_node())?;
        self.nodes().iter().position(|x| *x == n).map(|index| Position { index, before: false })
    }
    fn select(&self, m: Match, add: bool) {
        let Some(n) = self.nodes().get(m.index).copied() else { return };
        let model = self.tree.tree_model();
        let mut parents: Vec<usize> = std::iter::successors(model.parent(n), |p| model.parent(*p)).collect();
        parents.reverse();
        parents.into_iter().filter(|p| !self.tree.is_node_expanded(*p)).for_each(|p| self.tree.expand_node(p));
        if add { self.tree.add_selected_node(n) } else { self.tree.set_selected_nodes(&[n]) }
        self.tree.scroll_node_to_visible(n);
    }
}

//---- tables ----

struct TableTarget {
    table: Component,
    /// Columns that are searched; empty for all.
    columns: Rc<RefCell<Vec<usize>>>,
}
impl TableTarget {
    fn view_columns(&self) -> Vec<usize> {
        let (t, columns) = (self.table, self.columns.borrow());
        (0..t.column_count()).filter(|c| columns.is_empty() || columns.contains(&t.convert_column_to_model(*c))).collect()
    }
    fn cell(&self, index: usize) -> Option<(usize, usize)> {
        let c = self.view_columns();
        (!c.is_empty()).then(|| (index / c.len(), c[index % c.len()]))
    }
}
impl SearchTarget for TableTarget {
    fn component(&self) -> Component {
        self.table
    }
    fn element_count(&self) -> usize {
        self.table.row_count() * self.view_columns().len()
    }
    fn element(&self, index: usize) -> Value {
        self.cell(index).map_or(Value::Null, |(r, c)| self.table.cell_value(r, c))
    }
    fn current(&self) -> Option<Position> {
        let (rows, columns) = (self.table.row_selection(), self.table.column_selection());
        let row = rows.lead().filter(|r| rows.is_selected(*r)).or(rows.min())?;
        let c = self.view_columns();
        let column = columns.lead().and_then(|l| c.iter().position(|c| *c == l)).unwrap_or(0);
        Some(Position { index: row * c.len() + column, before: false })
    }
    fn select(&self, m: Match, add: bool) {
        let Some((row, column)) = self.cell(m.index) else { return };
        for (s, i) in [(self.table.row_selection(), row), (self.table.column_selection(), column)] {
            if add { s.add_interval(i, i) } else { s.set_interval(i, i) }
        }
        scroll::scroll_rect_to_visible(self.table, flatlaf::swing::table::cell_rect(self.table, row, column, true));
    }
    fn is_activate_key(&self, k: &KeyEvent) -> bool {
        // typing starts editing
        let editable = self.current().and_then(|p| self.cell(p.index)).is_some_and(|(r, c)| self.table.is_cell_editable(r, c));
        !self.table.is_table_editing() && !editable && ListTarget(self.table).is_activate_key(k)
    }
}

//---- texts ----

struct TextTarget(Component);
impl SearchTarget for TextTarget {
    fn component(&self) -> Component {
        self.0
    }
    fn element_count(&self) -> usize {
        1
    }
    fn element(&self, _: usize) -> Value {
        Value::str(&self.0.text())
    }
    fn current(&self) -> Option<Position> {
        let (a, b) = (self.0.selection_start(), self.0.selection_end());
        Some(Position { index: a, before: a == b })
    }
    fn select(&self, m: Match, _: bool) {
        self.0.select(m.index, m.index + m.length);
        text::scroll_caret_to_visible(self.0);
    }
    fn find_all(&self, p: &Regex) -> Option<Vec<Match>> {
        let text = self.0.document()?.text();
        let (mut bytes, mut chars) = (0, 0);
        let matches = p.find_iter(&text).filter(|m| !m.is_empty()).map(|m| {
            chars += text[bytes..m.start()].chars().count();
            bytes = m.start();
            Match { index: chars, length: m.as_str().chars().count() }
        });
        Some(matches.collect())
    }
    fn highlight(&self, matches: &[Match], color: Color) {
        self.0.set_text_highlights(CLIENT_PROPERTY, matches.iter().map(|m| (m.index, m.index + m.length, color)).collect());
    }
    fn is_activate_key(&self, k: &KeyEvent) -> bool {
        let shortcut = if flatlaf::util::system_info::is_macos() { META } else { CTRL };
        k.kind == KeyEventKind::Pressed && k.key == "F" && k.modifiers == shortcut
    }
}

/// Searchable of a tree (`TreeSearchable`).
#[derive(Clone)]
pub struct TreeSearchable {
    searchable: Searchable,
    recursive: Rc<Cell<bool>>,
}
impl TreeSearchable {
    pub fn new(tree: Component) -> TreeSearchable {
        let recursive = Rc::new(Cell::new(false));
        TreeSearchable { searchable: Searchable::new(TreeTarget { tree, recursive: recursive.clone() }), recursive }
    }
    /// Whether nodes are also found if their parent is collapsed.
    pub fn is_recursive(&self) -> bool {
        self.recursive.get()
    }
    pub fn set_recursive(&self, v: bool) {
        self.recursive.set(v);
    }
}
impl std::ops::Deref for TreeSearchable {
    type Target = Searchable;
    fn deref(&self) -> &Searchable {
        &self.searchable
    }
}

/// Searchable of a table (`TableSearchable`).
#[derive(Clone)]
pub struct TableSearchable {
    searchable: Searchable,
    columns: Rc<RefCell<Vec<usize>>>,
}
impl TableSearchable {
    /// Searches in the first column.
    pub fn new(table: Component) -> TableSearchable {
        let columns = Rc::new(RefCell::new(vec![0]));
        TableSearchable { searchable: Searchable::new(TableTarget { table, columns: columns.clone() }), columns }
    }
    /// Sets the columns of the model that are searched; an empty list searches all columns.
    pub fn set_search_columns(&self, columns: &[usize]) {
        *self.columns.borrow_mut() = columns.to_vec();
    }
    /// Searches in one column, or in all columns.
    pub fn set_main_column(&self, column: Option<usize>) {
        self.set_search_columns(column.as_slice());
    }
    /// The column that is searched, or `None` if all columns are searched.
    pub fn main_column(&self) -> Option<usize> {
        self.columns.borrow().first().copied()
    }
    pub fn search_columns(&self) -> Vec<usize> {
        self.columns.borrow().clone()
    }
}
impl std::ops::Deref for TableSearchable {
    type Target = Searchable;
    fn deref(&self) -> &Searchable {
        &self.searchable
    }
}

/// Makes a list, table, tree, combo box or text component searchable (`SearchableUtils.installSearchable()`).
/// Returns `None` for other components.
pub fn install_searchable(c: Component) -> Option<Searchable> {
    match c.kind() {
        Kind::List => Some(Searchable::new(ListTarget(c))),
        Kind::ComboBox => Some(Searchable::new(ComboBoxTarget(c))),
        Kind::Tree => Some(TreeSearchable::new(c).searchable),
        Kind::Table => Some(TableSearchable::new(c).searchable),
        k if k.is_text_component() => {
            let s = Searchable::new(TextTarget(c));
            s.set_options(|o| o.from_start = false);
            Some(s)
        }
        _ => None,
    }
}
/// Removes the searchable of a component.
pub fn uninstall_searchable(c: Component) {
    if let Some(s) = Searchable::of(c) {
        s.uninstall();
    }
}
