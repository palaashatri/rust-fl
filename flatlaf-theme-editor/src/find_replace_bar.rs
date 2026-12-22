//! Find and replace bar (port of `FlatFindReplaceBar`).

use std::cell::{Cell, RefCell};

use crate::prelude::*;
use crate::search::{self, SearchContext, SearchResult};
use crate::syntax_text_area::FlatSyntaxTextArea;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub find_label: Component,
    pub find_field: Component,
    pub find_tool_bar: Component,
    pub find_previous_button: Component,
    pub find_next_button: Component,
    pub match_case_toggle_button: Component,
    pub match_whole_word_toggle_button: Component,
    pub regex_toggle_button: Component,
    pub matches_label: Component,
    pub close_tool_bar: Component,
    pub close_button: Component,
    pub replace_label: Component,
    pub replace_field: Component,
    pub tool_bar1: Component,
    pub replace_button: Component,
    pub replace_all_button: Component,
    pub replace_matches_label: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let find_label = Component::label("");
        let find_field = *FlatTextField::new("", 0);
        let find_tool_bar = Component::tool_bar(HORIZONTAL);
        let find_previous_button = Component::button("");
        let find_next_button = Component::button("");
        let match_case_toggle_button = Component::toggle_button("");
        let match_whole_word_toggle_button = Component::toggle_button("");
        let regex_toggle_button = Component::toggle_button("");
        let matches_label = Component::label("");
        let close_tool_bar = Component::tool_bar(HORIZONTAL);
        let close_button = Component::button("");
        let replace_label = Component::label("");
        let replace_field = *FlatTextField::new("", 0);
        let tool_bar1 = Component::tool_bar(HORIZONTAL);
        let replace_button = Component::button("");
        let replace_all_button = Component::button("");
        let replace_matches_label = Component::label("");
        this.set_layout(Some(MigLayout::new(
            "insets 3 6 3 3,hidemode 3",
            "[fill][fill]0[fill][grow,fill][fill]",
            "[]3[]",
        )));
        find_label.set_text("Find:");
        find_label.set_mnemonic('F');
        find_label.set_label_for(Some(find_field));
        this.add_to(find_label, "cell 0 0");
        find_field.set_prop("columns", 16);
        find_field.put_client_property(SELECT_ALL_ON_FOCUS_POLICY, "always");
        find_field.put_client_property(TEXT_FIELD_SHOW_CLEAR_BUTTON, true);
        this.add_to(find_field, "cell 1 0");
        find_tool_bar.set_floatable(false);
        find_tool_bar.set_border(empty_border());
        find_previous_button.set_tooltip_text(Some("Previous Occurrence"));
        find_previous_button.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/findAndShowPrevMatches.svg"));
        find_tool_bar.add(find_previous_button);
        find_next_button.set_tooltip_text(Some("Next Occurrence"));
        find_next_button.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/findAndShowNextMatches.svg"));
        find_tool_bar.add(find_next_button);
        find_tool_bar.add_separator();
        match_case_toggle_button.set_tooltip_text(Some("Match Case"));
        match_case_toggle_button.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/matchCase.svg"));
        find_tool_bar.add(match_case_toggle_button);
        match_whole_word_toggle_button.set_tooltip_text(Some("Match Whole Word"));
        match_whole_word_toggle_button.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/words.svg"));
        find_tool_bar.add(match_whole_word_toggle_button);
        regex_toggle_button.set_tooltip_text(Some("Regex"));
        regex_toggle_button.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/regex.svg"));
        find_tool_bar.add(regex_toggle_button);
        this.add_to(find_tool_bar, "cell 2 0");
        matches_label.set_enabled(false);
        this.add_to(matches_label, "cell 3 0");
        close_tool_bar.set_floatable(false);
        close_tool_bar.set_border(empty_border());
        close_button.set_tooltip_text(Some("Close"));
        close_button.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/close.svg"));
        close_tool_bar.add(close_button);
        this.add_to(close_tool_bar, "cell 4 0");
        replace_label.set_text("Replace:");
        replace_label.set_mnemonic('R');
        replace_label.set_label_for(Some(replace_field));
        this.add_to(replace_label, "cell 0 1");
        replace_field.set_prop("columns", 16);
        replace_field.put_client_property(SELECT_ALL_ON_FOCUS_POLICY, "always");
        replace_field.put_client_property(TEXT_FIELD_SHOW_CLEAR_BUTTON, true);
        this.add_to(replace_field, "cell 1 1");
        tool_bar1.set_floatable(false);
        tool_bar1.set_border(empty_border());
        replace_button.set_text("Replace");
        replace_button.set_mnemonic('E');
        tool_bar1.add(replace_button);
        replace_all_button.set_text("Replace All");
        replace_all_button.set_mnemonic('A');
        tool_bar1.add(replace_all_button);
        this.add_to(tool_bar1, "cell 2 1");
        replace_matches_label.set_enabled(false);
        this.add_to(replace_matches_label, "cell 3 1");
        Form {
            this,
            find_label,
            find_field,
            find_tool_bar,
            find_previous_button,
            find_next_button,
            match_case_toggle_button,
            match_whole_word_toggle_button,
            regex_toggle_button,
            matches_label,
            close_tool_bar,
            close_button,
            replace_label,
            replace_field,
            tool_bar1,
            replace_button,
            replace_all_button,
            replace_matches_label,
        }
    }
}

pub struct FlatFindReplaceBar {
    form: Form,
    text_area: Component,
    context: RefCell<Rc<RefCell<SearchContext>>>,
    in_set_context: Cell<bool>,
    mark_all_pending: Cell<bool>,
    on_closed: RefCell<Option<Rc<dyn Fn()>>>,
}

impl Deref for FlatFindReplaceBar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatFindReplaceBar {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [find_field] => find);
        connect!(self, on_action, [find_previous_button] => find_previous);
        connect!(self, on_action, [find_next_button] => find_next);
        connect!(self, on_action, [match_case_toggle_button] => match_case_changed);
        connect!(self, on_action, [match_whole_word_toggle_button] => match_whole_word_changed);
        connect!(self, on_action, [regex_toggle_button] => regex_changed);
        connect!(self, on_action, [close_button] => close);
        connect!(self, on_action, [replace_button] => replace);
        connect!(self, on_action, [replace_all_button] => replace_all);
    }
}

impl FlatFindReplaceBar {
    pub fn new(text_area: &FlatSyntaxTextArea) -> Rc<FlatFindReplaceBar> {
        let t = Rc::new(FlatFindReplaceBar {
            form: Form::new(Component::panel(BorderLayout::new(0, 0))),
            text_area: text_area.component(),
            context: RefCell::default(),
            in_set_context: Cell::new(false),
            mark_all_pending: Cell::new(false),
            on_closed: RefCell::new(None),
        });
        t.connect();
        t.update_border();
        let c = t.this;
        let t2 = Rc::downgrade(&t);
        on_laf_change(c, move || {
            if let Some(t) = t2.upgrade() {
                t.update_border();
            }
        });
        let t2 = t.clone();
        t.find_field.on_text_change(move |_| t2.mark_all());

        // find previous/next with UP/DOWN keys; focus editor with F12 key
        for (key, f) in [("UP", Self::find_previous as fn(&Self)), ("DOWN", Self::find_next), ("ESCAPE", Self::close)] {
            let t2 = t.clone();
            register_key(c, key, move || f(&t2));
        }
        for (key, action) in [("PAGE_UP", "page-up"), ("PAGE_DOWN", "page-down")] {
            let t2 = t.clone();
            register_key(c, key, move || t2.with_text_area(|a| {
                a.perform_action(action);
            }));
        }

        t.set_search_context(Rc::new(RefCell::new(SearchContext { search_wrap: true, ..SearchContext::default() })));
        t
    }

    /// Sets the function that is invoked if the user has closed the bar.
    pub fn on_closed(&self, f: impl Fn() + 'static) {
        *self.on_closed.borrow_mut() = Some(Rc::new(f));
    }

    fn with_text_area(&self, f: impl FnOnce(&FlatSyntaxTextArea)) {
        if let Some(t) = Some(self.text_area).filter(|c| c.is_alive()).and_then(FlatSyntaxTextArea::of) {
            f(&t);
        }
    }

    fn update_border(&self) {
        let color = ui_manager::get_color("Component.borderColor").unwrap_or(Color::GRAY);
        self.this.set_border(Some(Rc::new(FlatMatteBorder::new(Insets::new(1, 0, 0, 0), color))));
    }

    /// The search context. It may be shared with other bars.
    pub fn search_context(&self) -> Rc<RefCell<SearchContext>> {
        self.context.borrow().clone()
    }
    pub fn set_search_context(&self, context: Rc<RefCell<SearchContext>>) {
        *self.context.borrow_mut() = context.clone();
        let c = context.borrow().clone();
        self.in_set_context.set(true);
        self.find_field.set_text(&c.search_for);
        self.replace_field.set_text(&c.replace_with);
        self.match_case_toggle_button.set_selected(c.match_case);
        self.match_whole_word_toggle_button.set_selected(c.whole_word);
        self.regex_toggle_button.set_selected(c.regular_expression);
        self.in_set_context.set(false);
    }

    pub fn activate(self: &Rc<Self>, find_editor_selection: bool) {
        // use selected text of editor for searching
        if find_editor_selection {
            self.with_text_area(|t| match t.selected_text().filter(|s| !s.contains('\n')) {
                Some(s) => self.find_field.set_text(&s),
                None => self.find_field.select_all(),
            });
        }

        // if showing bar, highlight matches in editor
        self.mark_all();

        self.find_field.request_focus();
    }

    /// Hides the bar. Clears all highlighted matches in editor and focuses it.
    pub fn hide(&self) {
        self.this.set_visible(false);
        self.with_text_area(|t| {
            search::mark_all(t, &SearchContext::default());
            t.request_focus();
        });
    }

    fn update_context(&self, f: impl FnOnce(&mut SearchContext)) -> SearchContext {
        let context = self.search_context();
        let mut c = context.borrow_mut();
        f(&mut c);
        c.clone()
    }

    fn find_next(&self) {
        self.update_context(|c| c.search_forward = true);
        self.find();
    }
    fn find_previous(&self) {
        self.update_context(|c| c.search_forward = false);
        self.find();
    }
    fn find(&self) {
        self.find_or_mark_all(true);
    }

    pub fn mark_all(self: &Rc<Self>) {
        // do mark all only once
        if self.in_set_context.get() || self.mark_all_pending.replace(true) {
            return;
        }
        let t = self.clone();
        invoke_later(move || {
            t.mark_all_pending.set(false);
            if t.this.is_alive() && t.this.is_visible() {
                t.find_or_mark_all(false);
            }
        });
    }

    fn find_or_mark_all(&self, find: bool) {
        // update search context
        let search_for = self.find_field.text();
        let context = self.update_context(|c| c.search_for = search_for.clone());

        self.with_text_area(|t| {
            let result = if find { search::find(t, &context) } else { search::mark_all(t, &context) };

            // select (and scroll to) match near caret
            if !find {
                let ranges = t.mark_all_ranges();
                let start = t.selection_start();
                if let Some(r) = ranges.iter().find(|r| r.end >= start).or(ranges.first()) {
                    t.select_and_possibly_center(r.clone());
                }
            }

            // update matches info label
            self.update_matches_label(result, false);
        });

        // enabled/disable
        self.find_previous_button.set_enabled(!search_for.is_empty());
        self.find_next_button.set_enabled(!search_for.is_empty());
    }

    fn match_case_changed(self: &Rc<Self>) {
        self.update_context(|c| c.match_case = self.match_case_toggle_button.is_selected());
        self.mark_all();
    }
    fn match_whole_word_changed(self: &Rc<Self>) {
        self.update_context(|c| c.whole_word = self.match_whole_word_toggle_button.is_selected());
        self.mark_all();
    }
    fn regex_changed(self: &Rc<Self>) {
        self.update_context(|c| c.regular_expression = self.regex_toggle_button.is_selected());
        self.mark_all();
    }

    fn replace(&self) {
        self.replace_with(search::replace);
    }
    fn replace_all(&self) {
        self.replace_with(search::replace_all);
    }
    fn replace_with(&self, f: fn(&FlatSyntaxTextArea, &SearchContext) -> SearchResult) {
        // update search context
        let context = self.update_context(|c| {
            c.search_for = self.find_field.text();
            c.replace_with = self.replace_field.text();
        });
        // replace and update matches info labels
        self.with_text_area(|t| self.update_matches_label(f(t, &context), true));
    }

    fn update_matches_label(&self, result: SearchResult, replace: bool) {
        self.matches_label.set_text(&format!("{} matches", result.marked_count));
        self.replace_matches_label.set_text(&if replace { format!("{} matches replaced", result.count) } else { String::new() });
        self.find_field.put_client_property(OUTLINE, if result.marked_count > 0 { Value::Null } else { Value::str("error") });
    }

    fn close(&self) {
        self.hide();
        let f = self.on_closed.borrow().clone();
        if let Some(f) = f {
            f();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn find_and_replace() {
        let a = FlatSyntaxTextArea::new();
        a.set_text("one two\ntwo one");
        a.select(4, 7);
        let b = FlatFindReplaceBar::new(&a);
        let run = || {
            for _ in 0..3 {
                flatlaf::ui::timer::run_due(Instant::now());
            }
        };
        b.activate(true);
        run();
        assert_eq!((b.find_field.text().as_str(), b.matches_label.text().as_str()), ("two", "2 matches"));
        assert_eq!(a.mark_all_ranges().len(), 2);
        assert_eq!(a.selection_start(), 4);
        b.find_next_button.do_click();
        assert_eq!(a.selection_start(), 8);

        b.find_field.set_text("xyz");
        run();
        assert_eq!(b.find_field.client_property_str(OUTLINE).as_deref(), Some("error"));
        b.find_field.set_text("ONE");
        b.replace_field.set_text("1");
        run();
        assert_eq!(b.matches_label.text(), "2 matches");
        b.match_case_toggle_button.do_click();
        run();
        assert_eq!(b.matches_label.text(), "0 matches");
        b.match_case_toggle_button.do_click();
        b.replace_all_button.do_click();
        assert_eq!(a.doc().text(), "1 two\ntwo 1");
        assert_eq!(b.replace_matches_label.text(), "2 matches replaced");

        // context can be shared with other bars
        let b2 = FlatFindReplaceBar::new(&a);
        b2.set_search_context(b.search_context());
        assert_eq!((b2.find_field.text().as_str(), b2.replace_field.text().as_str()), ("ONE", "1"));

        let closed = Rc::new(Cell::new(false));
        let c = closed.clone();
        b.on_closed(move || c.set(true));
        b.close_button.do_click();
        assert!(closed.get() && !b.this.is_visible() && a.mark_all_ranges().is_empty());
    }
}
