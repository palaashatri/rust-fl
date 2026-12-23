//! Tool bar for searching in a component (`SearchableBar`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{Shape, Stroke};
use flatlaf::icons::{FlatIcon, Icon};
use flatlaf::laf::client_properties as cp;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::constants::HORIZONTAL;
use flatlaf::swing::renderer::value_text;
use flatlaf::ui::border::EmptyBorder;
use flatlaf::ui::event::{Event, KeyEventKind};
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::{ui_manager, Color, Component, Insets, Value};

use crate::searchable::{Match, Searchable};

/// Which buttons of a [`SearchableBar`] are visible (`SearchableBar.SHOW_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleButtons {
    pub close: bool,
    pub navigation: bool,
    pub highlights: bool,
    pub match_case: bool,
    pub whole_words: bool,
    pub repeats: bool,
    pub status: bool,
}
impl Default for VisibleButtons {
    /// All except of `repeats`.
    fn default() -> VisibleButtons {
        VisibleButtons { close: true, navigation: true, highlights: true, match_case: true, whole_words: true, repeats: false, status: true }
    }
}

pub(crate) struct Data {
    searchable: Searchable,
    label: Component,
    /// text field, or combo box if a history is used
    field: Cell<Component>,
    field_index: usize,
    close: Component,
    next: Component,
    previous: Component,
    highlights: Component,
    match_case: Component,
    whole_words: Component,
    repeats: Component,
    status: Component,
    visible: Cell<VisibleButtons>,
    compact: Cell<bool>,
    show_match_count: Cell<bool>,
    max_history: Cell<usize>,
    history: RefCell<Vec<String>>,
    mismatch_background: Cell<Color>,
    on_close: RefCell<Option<Rc<dyn Fn()>>>,
    busy: Cell<bool>,
}

component_type! {
    /// A tool bar to search in a component (`SearchableBar`): text field, buttons for the next and
    /// previous match, for marking all matches, and options.
    ///
    /// Keys of the text field: `DOWN` and `ENTER` go to the next match, `UP` to the previous one, and
    /// `ESCAPE` closes the bar.
    SearchableBar, Data
}

fn icon(name: &'static str) -> Option<Rc<dyn Icon>> {
    let color = ui_manager::get_color("Actions.Grey");
    let disabled = ui_manager::get_color("Label.disabledForeground");
    Some(Rc::new(FlatIcon::new(name, 16, 16, color, move |c, g| {
        let is_enabled = c.is_none_or(|c| c.is_enabled());
        if let Some(d) = disabled.filter(|_| !is_enabled) {
            g.set_color(d);
        }
        g.set_stroke(Stroke::new(1.0));
        let down = name == "FindNext";
        match name {
            "FindNext" | "FindPrevious" => {
                g.draw(&Shape::ellipse(1.5, 1.5, 13.0, 13.0));
                let (a, b) = if down { (6.5, 11.0) } else { (9.5, 5.0) };
                g.fill(&fuu::create_path(&[4.5, a, 11.5, a, 8.0, b]));
            }
            "Highlight" => {
                g.draw(&Shape::rect(1.5, 2.5, 13.0, 11.0));
                for (x, y, w) in [(4.0, 5.0, 3.0), (8.0, 5.0, 4.0), (4.0, 8.0, 5.0), (10.0, 8.0, 2.0), (4.0, 11.0, 2.0), (7.0, 11.0, 5.0)] {
                    g.fill(&Shape::rect(x, y - 0.5, w, 1.0));
                }
            }
            "Close" => {
                g.set_stroke(Stroke::new(1.5));
                g.draw_line_f(4.0, 4.0, 12.0, 12.0);
                g.draw_line_f(12.0, 4.0, 4.0, 12.0);
            }
            // the phrase was not found, or the search has reached the end
            _ => {
                let key = if name == "NotFound" { "Actions.Red" } else { "Actions.Blue" };
                g.set_color(ui_manager::get_color(key).unwrap_or(Color::rgb(128, 128, 128)));
                g.fill(&Shape::ellipse(1.0, 1.0, 14.0, 14.0));
                g.set_color(Color::WHITE);
                g.fill(&Shape::rect(7.0, 4.0, 2.0, 5.0));
                g.fill(&Shape::rect(7.0, 10.0, 2.0, 2.0));
            }
        }
    })))
}

impl SearchableBar {
    pub fn new(searchable: &Searchable) -> SearchableBar {
        SearchableBar::with_text(searchable, "", false)
    }
    /// Creates a bar with an initial text. A compact bar shows only the icons of the buttons.
    pub fn with_text(searchable: &Searchable, text: &str, compact: bool) -> SearchableBar {
        let c = Component::tool_bar(HORIZONTAL);
        c.set_floatable(false);
        let options = searchable.options();
        let button = |b: Component, mnemonic: Option<char>, name: Option<&'static str>, tip: Option<&str>| {
            if let Some(m) = mnemonic {
                b.set_mnemonic(m);
            }
            if let Some(n) = name {
                b.set_icon(icon(n));
            }
            b.set_tooltip_text(tip);
            b.set_focusable(false);
            b
        };
        let label = Component::label("Find: ");
        let field = Component::text_field(text, 13);
        label.set_label_for(Some(field));
        let close = button(Component::button(""), None, Some("Close"), Some("Close"));
        let next = button(Component::button("Find Next"), Some('N'), Some("FindNext"), Some("Find the next occurrence of the phrase"));
        let previous = button(Component::button("Find Previous"), Some('P'), Some("FindPrevious"), Some("Find the previous occurrence of the phrase"));
        let highlights = button(Component::toggle_button("Highlight"), Some('H'), Some("Highlight"), Some("Highlights all occurrences of the phrase"));
        let check = |text: &str, m: char, selected| {
            let b = button(Component::check_box(text), Some(m), None, None);
            b.set_selected(selected);
            b
        };
        let match_case = check("Match Case", 'M', options.case_sensitive);
        let whole_words = check("Whole Words", 'W', options.whole_words);
        let repeats = check("Repeats", 'R', options.repeats);
        let status = Component::label("");
        status.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 12, 0, 6)))));
        for x in [close, label, field, next, previous, highlights, match_case, whole_words, repeats, status] {
            c.add(x);
        }
        let b = SearchableBar::attach(
            c,
            Data {
                searchable: searchable.clone(),
                label,
                field: Cell::new(field),
                field_index: 2,
                close,
                next,
                previous,
                highlights,
                match_case,
                whole_words,
                repeats,
                status,
                visible: Cell::default(),
                compact: Cell::new(!compact),
                show_match_count: Cell::new(false),
                max_history: Cell::new(0),
                history: RefCell::default(),
                mismatch_background: Cell::new(Color::rgb(255, 85, 85)),
                on_close: RefCell::default(),
                busy: Cell::new(false),
            },
        );
        searchable.set_popup_enabled(false);
        b.set_compact(compact);
        b.set_visible_buttons(VisibleButtons::default());
        b.install_field(field);
        let on = |x: Component, f: fn(&SearchableBar, bool)| {
            let b = b.clone();
            x.on_action(move |x| f(&b, x.is_selected()));
        };
        on(close, |b, _| b.close());
        on(next, |b, _| b.find_next());
        on(previous, |b, _| b.find_previous());
        on(highlights, |b, _| b.update_highlights());
        on(match_case, |b, v| b.option_changed(|o| o.case_sensitive = v));
        on(whole_words, |b, v| b.option_changed(|o| o.whole_words = v));
        on(repeats, |b, v| b.option_changed(|o| o.repeats = v));
        b.update_buttons();
        b
    }
    fn install_field(&self, field: Component) {
        let editor = field.combo_editor_or_self();
        let b = self.clone();
        editor.on_text_change(move |_| {
            if !b.data.busy.get() {
                b.text_changed();
            }
        });
        let b = self.clone();
        flatlaf::ui::add_event_handler(
            editor,
            Rc::new(move |_, e| match e {
                Event::Key(k) if k.kind == KeyEventKind::Pressed && k.modifiers == 0 => match k.key.as_str() {
                    "DOWN" | "ENTER" => {
                        b.find_next();
                        true
                    }
                    "UP" => {
                        b.find_previous();
                        true
                    }
                    "ESCAPE" => {
                        b.close();
                        true
                    }
                    _ => false,
                },
                _ => false,
            }),
        );
    }

    pub fn searchable(&self) -> &Searchable {
        &self.data.searchable
    }
    fn editor(&self) -> Component {
        self.data.field.get().combo_editor_or_self()
    }
    /// The text field, or the combo box if a history is used.
    pub fn search_field(&self) -> Component {
        self.data.field.get()
    }
    pub fn focus_search_field(&self) {
        self.editor().request_focus();
        self.editor().select_all();
    }
    pub fn searching_text(&self) -> String {
        self.editor().text()
    }
    pub fn set_searching_text(&self, s: &str) {
        self.editor().set_text(s);
    }
    pub fn status_text(&self) -> String {
        self.data.status.text()
    }
    /// Whether all matches are marked or selected.
    pub fn is_highlight_all(&self) -> bool {
        self.data.highlights.is_selected()
    }
    pub fn set_highlight_all(&self, v: bool) {
        self.data.highlights.set_selected(v);
        self.update_highlights();
    }
    /// Whether the number of matches is shown.
    pub fn is_show_match_count(&self) -> bool {
        self.data.show_match_count.get()
    }
    pub fn set_show_match_count(&self, v: bool) {
        self.data.show_match_count.set(v);
        self.text_changed();
    }
    /// Background of the text field if nothing was found.
    pub fn set_mismatch_background(&self, c: Color) {
        self.data.mismatch_background.set(c);
    }
    pub fn mismatch_background(&self) -> Color {
        self.data.mismatch_background.get()
    }
    pub fn visible_buttons(&self) -> VisibleButtons {
        self.data.visible.get()
    }
    pub fn set_visible_buttons(&self, v: VisibleButtons) {
        let d = &self.data;
        d.visible.set(v);
        for (c, visible) in [
            (d.close, v.close),
            (d.next, v.navigation),
            (d.previous, v.navigation),
            (d.highlights, v.highlights),
            (d.match_case, v.match_case),
            // only useful for texts
            (d.whole_words, v.whole_words && d.searchable.component().kind().is_text_component()),
            (d.repeats, v.repeats),
            (d.status, v.status),
        ] {
            c.set_visible(visible);
        }
    }
    /// Whether the buttons show only icons.
    pub fn is_compact(&self) -> bool {
        self.data.compact.get()
    }
    pub fn set_compact(&self, compact: bool) {
        if self.data.compact.replace(compact) == compact {
            return;
        }
        let d = &self.data;
        d.label.set_visible(!compact);
        for (b, text) in [(d.next, "Find Next"), (d.previous, "Find Previous"), (d.highlights, "Highlight")] {
            b.set_text(if compact { "" } else { text });
        }
    }
    /// Invoked by the close button and the key `ESCAPE`. The default is to remove the bar from its container.
    pub fn on_close(&self, f: Option<Rc<dyn Fn()>>) {
        *self.data.on_close.borrow_mut() = f;
    }
    fn close(&self) {
        let c = self.component;
        self.data.searchable.highlight(&[]);
        let f = self.data.on_close.borrow().clone();
        match f {
            Some(f) => f(),
            None => {
                if let Some(p) = c.parent() {
                    p.remove(c);
                    p.revalidate();
                    p.repaint();
                }
            }
        }
        self.data.searchable.component().request_focus();
    }

    //---- history ----

    /// Number of previous search texts that can be selected in a combo box; 0 shows a text field.
    pub fn set_max_history_length(&self, n: usize) {
        let had_history = self.data.max_history.replace(n) > 0;
        if had_history == (n > 0) {
            return;
        }
        let old = self.data.field.get();
        let text = self.searching_text();
        let new = if n > 0 {
            let c = Component::combo_box(Vec::<Value>::new());
            c.set_prop("editable", true);
            c.set_prototype_display_value(Some(Value::str("mmmmmmmmmmm")));
            c
        } else {
            Component::text_field("", 13)
        };
        self.data.busy.set(true);
        self.component.remove(old);
        self.component.insert(new, self.data.field_index, None);
        old.dispose();
        self.data.field.set(new);
        self.data.label.set_label_for(Some(new));
        self.install_field(new);
        if n > 0 {
            self.set_search_history(&self.search_history());
            let b = self.clone();
            new.on_action(move |c| {
                if !b.data.busy.get() {
                    b.set_searching_text(&value_text(&c.selected_item()));
                }
            });
        }
        self.set_searching_text(&text);
        self.data.busy.set(false);
        self.component.revalidate();
    }
    pub fn max_history_length(&self) -> usize {
        self.data.max_history.get()
    }
    /// The previous search texts; the last one is first.
    pub fn search_history(&self) -> Vec<String> {
        self.data.history.borrow().clone()
    }
    pub fn set_search_history(&self, history: &[String]) {
        *self.data.history.borrow_mut() = history.to_vec();
        if self.data.max_history.get() > 0 {
            let text = self.searching_text();
            let busy = self.data.busy.replace(true);
            self.data.field.get().set_combo_items(history.iter().map(|s| Value::str(s)).collect());
            self.set_searching_text(&text);
            self.data.busy.set(busy);
        }
    }
    fn add_to_history(&self, text: &str) {
        let max = self.data.max_history.get();
        let mut h = self.search_history();
        if max == 0 || h.first().is_some_and(|s| s == text) {
            return;
        }
        h.retain(|s| s != text);
        h.insert(0, text.into());
        h.truncate(max);
        self.set_search_history(&h);
    }

    //---- searching ----

    fn option_changed(&self, f: impl FnOnce(&mut crate::SearchOptions)) {
        self.data.searchable.set_options(f);
        self.text_changed();
    }
    fn update_buttons(&self) {
        let has_text = !self.searching_text().is_empty();
        for b in [self.data.next, self.data.previous, self.data.highlights] {
            b.set_enabled(has_text);
        }
    }
    fn text_changed(&self) {
        self.update_buttons();
        let text = self.searching_text();
        if text.is_empty() {
            self.data.searchable.highlight(&[]);
            return self.show_result(true, "", None);
        }
        let m = self.data.searchable.find_from_cursor(&text);
        self.show_match(&text, m, "");
    }
    pub fn find_next(&self) {
        self.go(true);
    }
    pub fn find_previous(&self) {
        self.go(false);
    }
    fn go(&self, next: bool) {
        let text = self.searching_text();
        if text.is_empty() {
            return;
        }
        self.add_to_history(&text);
        let s = &self.data.searchable;
        let before = s.current_index();
        let m = if next { s.find_next(&text) } else { s.find_previous(&text) };
        // continued at the other end
        let wrapped = m.zip(before).is_some_and(|(m, b)| if next { m.index <= b } else { m.index >= b });
        let message = match (next, m.is_some()) {
            (true, false) => "Reached bottom of the page",
            (false, false) => "Reached top of the page",
            (true, true) if wrapped => "Reached bottom of the page, continued from top",
            (false, true) if wrapped => "Reached top of the page, continued from bottom",
            _ => "",
        };
        let m = m.or_else(|| s.find_from_cursor(&text));
        self.show_match(&text, m, message);
    }
    fn show_match(&self, text: &str, m: Option<Match>, message: &str) {
        let s = &self.data.searchable;
        let Some(m) = m else {
            s.highlight(&[]);
            return self.show_result(false, "Phrase not found", Some("NotFound"));
        };
        s.select(m, false);
        self.update_highlights();
        let count = if self.data.show_match_count.get() { format!("{} Match(es)", s.find_all(text).len()) } else { String::new() };
        let message = [count.as_str(), message].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(", ");
        self.show_result(true, &message, (!message.is_empty() && !message.ends_with(')')).then_some("Reached"));
    }
    fn update_highlights(&self) {
        let s = &self.data.searchable;
        let text = self.searching_text();
        if text.is_empty() {
            return s.highlight(&[]);
        }
        let current = s.current_index();
        let all = s.find_all(&text);
        if s.component().kind().is_text_component() {
            let v = self.is_highlight_all();
            let marked: Vec<Match> = all.into_iter().filter(|m| v || Some(m.index) == current).collect();
            s.highlight(&marked);
        } else if self.is_highlight_all() {
            all.iter().filter(|m| Some(m.index) != current).for_each(|m| s.select(*m, true));
            // the current match is still the last selected one
            all.iter().filter(|m| Some(m.index) == current).for_each(|m| s.select(*m, true));
        } else if let Some(m) = all.into_iter().find(|m| Some(m.index) == current) {
            s.select(m, false);
        }
    }
    fn show_result(&self, found: bool, message: &str, status_icon: Option<&'static str>) {
        self.data.status.set_text(message);
        self.data.status.set_icon(status_icon.and_then(icon));
        let e = self.editor();
        if found {
            e.set_background_ex(ui_manager::get_color("TextField.background"), true);
        } else {
            e.set_background(Some(self.data.mismatch_background.get()));
        }
        e.put_client_property(cp::OUTLINE, if found { Value::Null } else { Value::str(cp::OUTLINE_ERROR) });
        e.repaint();
    }

    /// Creates a bar when a key is pressed in the component. The function shows the bar if the second
    /// parameter is `true`, or otherwise removes it (`SearchableBar.install()`).
    pub fn install(searchable: &Searchable, key: &str, show: impl Fn(&SearchableBar, bool) + 'static) -> SearchableBar {
        let b = SearchableBar::new(searchable);
        let show = Rc::new(show);
        let (f, b2) = (show.clone(), b.clone());
        b.on_close(Some(Rc::new(move || f(&b2, false))));
        let (key, b2) = (KeyStroke::parse(key), b.clone());
        flatlaf::ui::add_event_handler(
            searchable.component(),
            Rc::new(move |_, e| match e {
                Event::Key(k) if Some(k.key_stroke()) == key => {
                    show(&b2, true);
                    b2.focus_search_field();
                    true
                }
                _ => false,
            }),
        );
        b
    }
}

trait EditorOrSelf {
    fn combo_editor_or_self(self) -> Component;
}
impl EditorOrSelf for Component {
    fn combo_editor_or_self(self) -> Component {
        if self.kind().is_text_component() { self } else { self.combo_editor().unwrap_or(self) }
    }
}
