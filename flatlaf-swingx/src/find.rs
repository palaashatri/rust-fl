//! Components to search in other components (`JXFindBar`, `JXFindPanel`, `JXSearchPanel` and `SearchFactory`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::layout::{BorderLayout, FlowAlign, FlowLayout};
use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::swing::window;
use flatlaf::ui::event::{Event, modifiers::{CTRL, META}, KeyEventKind};
use flatlaf::{ui_manager, Color, Component, Value};
use regex::Regex;

use crate::dialog::{set_execute_action, JXDialog};
use crate::search::{CellSearchable, MatchRule, PatternModel, PatternProperty, Searchable};
use crate::strings::text;

/// Columns of search fields.
const FIELD_WIDTH: i32 = 15;

/// Search field that is bound to a model.
fn search_field(m: &Rc<PatternModel>) -> Component {
    let field = Component::text_field("", FIELD_WIDTH);
    let model = m.clone();
    field.on_text_change(move |f| {
        model.set_raw_text(&f.text());
    });
    m.add_listener(move |m, p| {
        if p == PatternProperty::RawText && field.is_alive() && field.text() != m.raw_text() {
            field.set_text(&m.raw_text());
        }
    });
    field
}

/// Check box that is bound to a property of a model.
fn check_box(m: &Rc<PatternModel>, key: &str, property: PatternProperty, get: fn(&PatternModel) -> bool, set: fn(&PatternModel, bool)) -> Component {
    let c = Component::check_box(&text(key));
    c.set_selected(get(m));
    let model = m.clone();
    c.on_action(move |c| set(&model, c.is_selected()));
    m.add_listener(move |m, p| {
        if p == property && c.is_alive() {
            c.set_selected(get(m));
        }
    });
    c
}
fn case_check_box(m: &Rc<PatternModel>) -> Component {
    check_box(m, "Search.matchCase", PatternProperty::CaseSensitive, PatternModel::is_case_sensitive, PatternModel::set_case_sensitive)
}

//---- find panel and bar ----

struct FindData {
    model: Rc<PatternModel>,
    searchable: RefCell<Option<Rc<dyn Searchable>>>,
    field: Component,
    bar: bool,
    not_found_colors: Cell<Option<(Color, Color)>>,
    on_cancel: RefCell<Option<Rc<dyn Fn()>>>,
    on_not_found: RefCell<Option<Rc<dyn Fn(&str)>>>,
}

component_type! {
    /// A panel with a search field and options, usually shown in a dialog (`JXFindPanel`),
    /// or a bar with a search field and buttons that searches while typing (`JXFindBar`).
    JXFindPanel, FindData
}

/// Keys: `ENTER` searches the next match, `ESCAPE` closes the bar.
pub type JXFindBar = JXFindPanel;

impl JXFindPanel {
    pub fn new(s: Option<Rc<dyn Searchable>>) -> JXFindPanel {
        let model = Rc::new(PatternModel::new());
        let field = search_field(&model);
        let label = Component::label(&format!("{}:  ", text("Search.searchFieldLabel")));
        label.set_label_for(Some(field));
        let c = Component::panel(MigLayout::new("insets 0, gap 0, hidemode 3", "[][grow,fill]", "[]"));
        c.add_with(label, "aligny top");
        c.add_with(field, "wrap");
        for b in [
            case_check_box(&model),
            check_box(&model, "Search.wrapSearch", PatternProperty::Wrapping, PatternModel::is_wrapping, PatternModel::set_wrapping),
            check_box(&model, "Search.backwardsSearch", PatternProperty::Backwards, PatternModel::is_backwards, PatternModel::set_backwards),
        ] {
            c.add_with(b, "skip, gapleft 12, growx 0, wrap");
        }
        let p = JXFindPanel::init(c, model, field, false);
        c.set_name(Some(&text("Search.searchTitle")));
        let this = p.clone();
        set_execute_action(c, &text("Search.match"), move || this.find());
        let update = move |m: &PatternModel| crate::dialog::set_execute_enabled(c, !m.is_empty());
        update(&p.data.model);
        p.data.model.add_listener(move |m, k| {
            if k == PatternProperty::Empty && c.is_alive() {
                update(m);
            }
        });
        p.set_searchable(s);
        p
    }
    /// Creates a bar (`JXFindBar`).
    pub fn new_bar(s: Option<Rc<dyn Searchable>>) -> JXFindBar {
        let model = Rc::new(PatternModel::new());
        model.set_incremental(true);
        model.set_wrapping(true);
        let field = search_field(&model);
        let c = Component::panel(FlowLayout::new(FlowAlign::Leading, 5, 5));
        let label = Component::label(&format!("{}:", text("Search.searchFieldLabel")));
        label.set_label_for(Some(field));
        c.add(label);
        c.add(field);
        let p = JXFindPanel::init(c, model, field, true);
        p.data.not_found_colors.set(Some((Color::rgb(0xff, 0x66, 0x66), Color::rgb(255, 255, 255))));
        let mut buttons = Vec::new();
        for (key, backwards) in [("Search.findNext", false), ("Search.findPrevious", true)] {
            let b = Component::button(&text(key));
            b.set_enabled(false);
            let this = p.clone();
            b.on_action(move |_| this.find_direction(backwards));
            c.add(b);
            buttons.push(b);
        }
        p.data.model.add_listener(move |m, k| {
            if k == PatternProperty::Empty {
                buttons.iter().filter(|b| b.is_alive()).for_each(|b| b.set_enabled(!m.is_empty()));
            }
        });
        p.set_searchable(s);
        p
    }
    fn init(c: Component, model: Rc<PatternModel>, field: Component, bar: bool) -> JXFindPanel {
        let p = JXFindPanel::attach(
            c,
            FindData { model, searchable: RefCell::default(), field, bar, not_found_colors: Cell::new(None), on_cancel: RefCell::default(), on_not_found: RefCell::default() },
        );
        let this = p.clone();
        p.data.model.add_listener(move |m, k| {
            if k == PatternProperty::Pattern && m.is_incremental() && c.is_alive() {
                this.find();
            }
        });
        let this = p.clone();
        flatlaf::ui::add_event_handler(
            field,
            Rc::new(move |_, e| match e {
                Event::Key(k) if k.kind == KeyEventKind::Pressed && k.modifiers == 0 => match k.key.as_str() {
                    "ENTER" if this.data.bar => {
                        this.find();
                        true
                    }
                    "ESCAPE" => this.cancel(),
                    _ => false,
                },
                _ => false,
            }),
        );
        p
    }

    pub fn pattern_model(&self) -> &Rc<PatternModel> {
        &self.data.model
    }
    pub fn search_field(&self) -> Component {
        self.data.field
    }
    pub fn searchable(&self) -> Option<Rc<dyn Searchable>> {
        self.data.searchable.borrow().clone()
    }
    /// Sets what is searched. The search starts at the beginning.
    pub fn set_searchable(&self, s: Option<Rc<dyn Searchable>>) {
        *self.data.searchable.borrow_mut() = s;
        self.data.model.set_found_index(None);
    }
    /// Invoked with the search text if nothing was found, in addition to the message or colors.
    pub fn on_not_found(&self, f: impl Fn(&str) + 'static) {
        *self.data.on_not_found.borrow_mut() = Some(Rc::new(f));
    }
    /// Invoked if the user presses the key `ESCAPE`.
    pub fn on_cancel(&self, f: impl Fn() + 'static) {
        *self.data.on_cancel.borrow_mut() = Some(Rc::new(f));
    }
    fn cancel(&self) -> bool {
        let f = self.data.on_cancel.borrow().clone();
        f.map(|f| f()).is_some()
    }

    /// Searches in the current direction (`match()`).
    pub fn find(&self) {
        let Some(s) = self.searchable() else { return };
        let m = &self.data.model;
        let found = m.find(&*s, m.is_backwards()) || m.is_empty();
        self.show_found(found);
    }
    fn find_direction(&self, backwards: bool) {
        self.data.model.set_backwards(backwards);
        self.find();
    }
    pub fn find_next(&self) {
        self.find_direction(false);
    }
    pub fn find_previous(&self) {
        self.find_direction(true);
    }
    fn show_found(&self, found: bool) {
        let field = self.data.field;
        if let Some((bg, fg)) = self.data.not_found_colors.get() {
            if found {
                field.set_background_ex(ui_manager::get_color("TextField.background"), true);
                field.set_foreground_ex(ui_manager::get_color("TextField.foreground"), true);
            } else {
                field.set_background(Some(bg));
                field.set_foreground(Some(fg));
            }
        }
        if !found {
            let raw = self.data.model.raw_text();
            if let Some(f) = self.data.on_not_found.borrow().clone() {
                f(&raw);
            }
            if !self.data.bar && self.component.window().is_some() {
                let owner = self.searchable().map(|s| s.target());
                flatlaf::swing::option_pane::show_message_dialog(self.component.window().or(owner), &*text("Search.notFound"), Some(&text("Search.searchTitle")), flatlaf::swing::option_pane::INFORMATION_MESSAGE);
            }
        }
    }
}

//---- search panel ----

type Matcher = Rc<dyn Fn(Option<&Regex>)>;

struct SearchData {
    model: Rc<PatternModel>,
    label: Component,
    matchers: RefCell<Vec<Matcher>>,
}

component_type! {
    /// A panel to enter a filter: match rule, text and case sensitivity (`JXSearchPanel`).
    JXSearchPanel, SearchData
}

impl JXSearchPanel {
    #[allow(clippy::new_without_default)]
    pub fn new() -> JXSearchPanel {
        let model = Rc::new(PatternModel::new());
        model.set_incremental(true);
        let field = search_field(&model);
        let label = Component::label(&text("Search.searchFieldLabel"));
        let rules: Vec<Value> = ["contains", "equals", "startsWith", "endsWith"].iter().map(|k| Value::str(&text(&format!("Search.{k}")))).collect();
        let combo = Component::combo_box(rules);
        let m = model.clone();
        combo.on_action(move |c| {
            if let Some(i) = c.selected_index() {
                m.set_match_rule(MatchRule::ALL[i]);
            }
        });
        let c = Component::panel(FlowLayout::new(FlowAlign::Leading, 5, 5));
        for x in [label, combo, field, case_check_box(&model)] {
            c.add(x);
        }
        let p = JXSearchPanel::attach(c, SearchData { model, label, matchers: RefCell::default() });
        let this = p.clone();
        p.data.model.add_listener(move |m, k| {
            if k == PatternProperty::Pattern && m.is_incremental() {
                this.notify();
            }
        });
        field.on_action({
            let this = p.clone();
            move |_| this.notify()
        });
        p
    }
    pub fn pattern_model(&self) -> &Rc<PatternModel> {
        &self.data.model
    }
    pub fn pattern(&self) -> Option<Regex> {
        self.data.model.pattern()
    }
    /// Label before the match rule, e.g. the name of the column that is filtered.
    pub fn field_name(&self) -> String {
        self.data.label.text()
    }
    pub fn set_field_name(&self, name: &str) {
        self.data.label.set_text(name);
    }
    /// Adds a function that gets the pattern if it was changed (`addPatternMatcher()`).
    pub fn on_match(&self, f: impl Fn(Option<&Regex>) + 'static) {
        self.data.matchers.borrow_mut().push(Rc::new(f));
    }
    fn notify(&self) {
        let p = self.pattern();
        let list = self.data.matchers.borrow().clone();
        list.iter().for_each(|f| f(p.as_ref()));
    }
}

//---- showing find components ----

thread_local! {
    static USE_BAR: Cell<bool> = const { Cell::new(false) };
    static DIALOG: RefCell<Option<(JXDialog, JXFindPanel)>> = const { RefCell::new(None) };
    static BAR: RefCell<Option<(JXFindBar, Component)>> = const { RefCell::new(None) };
}

/// Whether to show a find bar instead of a dialog (`SearchFactory.setUseFindBar()`).
pub fn set_use_find_bar(v: bool) {
    USE_BAR.with(|b| b.set(v));
}
pub fn is_use_find_bar() -> bool {
    USE_BAR.with(|b| b.get())
}

/// Shows the find dialog or bar, depending on [`set_use_find_bar`] (`SearchFactory.showFindInput()`).
pub fn show_find_input(s: Rc<dyn Searchable>) {
    if is_use_find_bar() {
        show_find_bar(s);
    } else {
        show_find_dialog(s);
    }
}
/// Shows a dialog that does not block the window. It is reused for other components.
pub fn show_find_dialog(s: Rc<dyn Searchable>) {
    let target = s.target();
    let owner = target.window();
    let old = DIALOG.with(|d| d.borrow_mut().take()).filter(|(d, _)| d.window().is_alive() && window::owner(d.window()) == owner);
    let (d, p) = old.unwrap_or_else(|| {
        let p = JXFindPanel::new(None);
        let d = JXDialog::new(owner, p.component());
        let w = d.window();
        p.on_cancel(move || window::close(w));
        window::pack(w);
        window::set_location_relative_to(w, owner);
        (d, p)
    });
    p.set_searchable(Some(s));
    window::show(d.window());
    p.search_field().select_all();
    p.search_field().request_focus();
    DIALOG.with(|x| *x.borrow_mut() = Some((d, p)));
}
/// Shows a bar at the bottom of the window. It is removed with key `ESCAPE`.
pub fn show_find_bar(s: Rc<dyn Searchable>) {
    close_find_bar();
    let target = s.target();
    let Some(w) = target.window() else { return };
    let bar = JXFindPanel::new_bar(Some(s));
    let content = window::content_pane(w);
    let wrapper = Component::panel(BorderLayout::new(0, 0));
    window::set_content_pane(w, wrapper);
    wrapper.add_with(content, "Center");
    wrapper.add_with(bar.component(), "South");
    bar.on_cancel(move || {
        close_find_bar();
        if target.is_alive() {
            target.request_focus();
        }
    });
    w.validate();
    bar.search_field().request_focus();
    BAR.with(|b| *b.borrow_mut() = Some((bar, wrapper)));
}
pub fn close_find_bar() {
    let Some((bar, wrapper)) = BAR.with(|b| b.borrow_mut().take()) else { return };
    if !wrapper.is_alive() {
        return;
    }
    if let (Some(w), Some(content)) = (wrapper.window(), wrapper.child(0)) {
        wrapper.remove(content);
        window::set_content_pane(w, content);
        w.validate();
        w.repaint();
    }
    flatlaf::ui::timer::invoke_later(move || {
        if bar.component().is_alive() {
            bar.component().dispose();
        }
        if wrapper.is_alive() {
            wrapper.dispose();
        }
    });
}

/// Key `ctrl F` (`meta F` on macOS) shows the find dialog or bar.
pub(crate) fn install(c: Component) {
    let s: Rc<dyn Searchable> = Rc::new(CellSearchable::new(c));
    install_searchable(c, s);
}
/// Shows the find dialog or bar for key `ctrl F` (`meta F` on macOS).
pub fn install_searchable(c: Component, s: Rc<dyn Searchable>) {
    flatlaf::ui::add_event_handler(
        c,
        Rc::new(move |_, e| {
            let Event::Key(k) = e else { return false };
            let find = k.kind == KeyEventKind::Pressed && k.key == "F" && k.modifiers == if cfg!(target_os = "macos") { META } else { CTRL };
            if find {
                show_find_input(s.clone());
            }
            find
        }),
    );
}
