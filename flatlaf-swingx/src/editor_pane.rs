//! Text editor for plain text and HTML (`JXEditorPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::document::{Document, ListMarker, ParagraphKind, ParagraphStyle};
use flatlaf::swing::renderer;
use flatlaf::swing::text;
use flatlaf::ui::event::{Event, KeyEventKind};
use flatlaf::ui::Kind;
use flatlaf::{Component, Value};

use crate::action::Targetable;
use crate::find;
use crate::html_document::{from_html, set_kind, set_list_item, to_html};
use crate::search::{Searchable, TextSearchable};
use crate::strings::text as localized;

struct Data {
    html: Cell<bool>,
    searchable: RefCell<Rc<dyn Searchable>>,
    selector: Cell<Option<Component>>,
    /// whether the selector is updated for the paragraph at the caret
    updating: Cell<bool>,
}

component_type! {
    /// An editor (`JXEditorPane`) with undo, search and commands for formatting HTML.
    ///
    /// See [`commands`](JXEditorPane::commands) for the commands, which can also be executed
    /// by actions, because the editor is [`Targetable`]. Tables are not supported: their cells
    /// become text that is separated with tabs.
    JXEditorPane, Data
}

const HTML: &str = "text/html";
const PLAIN: &str = "text/plain";
const TAGS: [&str; 8] = ["p", "h1", "h2", "h3", "h4", "h5", "h6", "pre"];

const COMMANDS: &[&str] = &[
    "beep", "caret-backward", "caret-begin", "caret-begin-line", "caret-begin-line-and-up", "caret-begin-paragraph", "caret-begin-word", "caret-down", "caret-end", "caret-end-line", "caret-end-line-and-down",
    "caret-end-paragraph", "caret-end-word", "caret-forward", "caret-next-word", "caret-previous-word", "caret-up", "copy", "copy-to-clipboard", "cut", "cut-to-clipboard", "default-typed", "delete-next",
    "delete-next-word", "delete-previous", "delete-previous-word", "dump-model", "find", "insert-break", "insert-content", "insert-tab", "page-down", "page-up", "paste", "paste-from-clipboard", "redo",
    "requestFocus", "select-all", "select-line", "select-paragraph", "select-word", "selection-backward", "selection-begin", "selection-begin-line", "selection-begin-paragraph", "selection-begin-word",
    "selection-down", "selection-end", "selection-end-line", "selection-end-paragraph", "selection-end-word", "selection-forward", "selection-next-word", "selection-page-down", "selection-page-left",
    "selection-page-right", "selection-page-up", "selection-previous-word", "selection-up", "set-read-only", "set-writable", "toggle-componentOrientation", "undo", "unselect",
];
const HTML_COMMANDS: &[&str] = &[
    "InsertHR", "InsertOrderedList", "InsertOrderedListItem", "InsertPre", "InsertUnorderedList", "InsertUnorderedListItem", "center-justify", "font-bold", "font-family-Monospaced",
    "font-family-SansSerif", "font-family-Serif", "font-italic", "font-size-10", "font-size-12", "font-size-14", "font-size-16", "font-size-18", "font-size-24", "font-size-36", "font-size-48",
    "font-size-8", "font-underline", "left-justify", "right-justify",
];

fn kind_of(tag: &str) -> Option<ParagraphKind> {
    match TAGS.iter().position(|t| *t == tag)? {
        0 => Some(ParagraphKind::Normal),
        7 => Some(ParagraphKind::Preformatted),
        n => Some(ParagraphKind::Heading(n as u8)),
    }
}
fn tag_of(kind: ParagraphKind) -> &'static str {
    match kind {
        ParagraphKind::Heading(n) => TAGS[n.clamp(1, 6) as usize],
        ParagraphKind::Preformatted => "pre",
        _ => "p",
    }
}

impl JXEditorPane {
    /// The content type is `text/html` or `text/plain`.
    pub fn new(content_type: &str, text: &str) -> JXEditorPane {
        let c = Component::new(Kind::TextPane);
        let searchable: Rc<dyn Searchable> = Rc::new(TextSearchable::new(c));
        let p = JXEditorPane::attach(c, Data { html: Cell::new(content_type.eq_ignore_ascii_case(HTML)), searchable: RefCell::new(searchable), selector: Cell::default(), updating: Cell::default() });
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| JXEditorPane::of(c).is_some_and(|p| p.handle_key(e))));
        c.on_selection(|c| {
            if let Some(p) = JXEditorPane::of(c) {
                p.update_selector();
            }
        });
        p.set_text(text);
        p
    }
    fn handle_key(&self, e: &Event) -> bool {
        let Event::Key(k) = e else { return false };
        if k.kind != KeyEventKind::Pressed {
            return false;
        }
        let menu = if cfg!(target_os = "macos") { flatlaf::ui::event::modifiers::META } else { flatlaf::ui::event::modifiers::CTRL };
        match (k.key.as_str(), k.modifiers) {
            ("F", m) if m == menu => self.do_command("find"),
            ("ENTER", 0) if self.component.is_editable() => self.insert_break(),
            _ => false,
        }
    }

    pub fn content_type(&self) -> &'static str {
        if self.data.html.get() { HTML } else { PLAIN }
    }
    /// Changes the type and removes the text.
    pub fn set_content_type(&self, content_type: &str) {
        self.data.html.set(content_type.eq_ignore_ascii_case(HTML));
        self.set_text("");
    }
    /// HTML or plain text, depending on the content type.
    pub fn text(&self) -> String {
        if self.data.html.get() { to_html(&self.document()) } else { self.component.text() }
    }
    /// Replaces the text. This can not be undone.
    pub fn set_text(&self, text: &str) {
        let d = if self.data.html.get() {
            from_html(text)
        } else {
            let d = Document::styled();
            d.set_text(text);
            d
        };
        d.set_undo_enabled(true);
        self.component.set_document(Rc::new(d));
        self.component.set_caret_position(0);
        self.update_selector();
    }
    fn document(&self) -> Rc<Document> {
        self.component.document().expect("text component")
    }
    pub fn searchable(&self) -> Rc<dyn Searchable> {
        self.data.searchable.borrow().clone()
    }
    /// Sets the object that searches in the text for the command `find`.
    pub fn set_searchable(&self, s: Rc<dyn Searchable>) {
        *self.data.searchable.borrow_mut() = s;
    }

    //---- commands ----

    /// Names of the supported commands. Commands for formatting are available only for HTML.
    pub fn commands(&self) -> Vec<&'static str> {
        let mut v = COMMANDS.to_vec();
        if self.data.html.get() {
            v.extend_from_slice(HTML_COMMANDS);
            v.sort_unstable();
        }
        v
    }
    pub fn has_command(&self, command: &str) -> bool {
        COMMANDS.contains(&command) || self.data.html.get() && HTML_COMMANDS.contains(&command)
    }
    /// Executes a command; returns `false` for unknown ones.
    pub fn do_command(&self, command: &str) -> bool {
        if !self.has_command(command) {
            return false;
        }
        if command == "find" {
            find::show_find_input(self.searchable());
            return true;
        }
        if HTML_COMMANDS.contains(&command) && !(self.component.is_editable() && self.component.is_enabled()) {
            flatlaf::laf::provide_error_feedback(Some(self.component));
            return true;
        }
        match command {
            "InsertHR" => self.insert_paragraph(|p| *p = ParagraphStyle { kind: ParagraphKind::Rule, ..Default::default() }),
            "InsertPre" => self.insert_paragraph(|p| {
                *p = ParagraphStyle::default();
                set_kind(p, ParagraphKind::Preformatted);
            }),
            "InsertOrderedList" | "InsertOrderedListItem" => self.insert_paragraph(|p| set_list_item(p, ListMarker::Number)),
            "InsertUnorderedList" | "InsertUnorderedListItem" => self.insert_paragraph(|p| set_list_item(p, ListMarker::Bullet)),
            "insert-break" if self.component.is_editable() && self.insert_break() => {}
            _ => {
                text::perform_action(self.component, command);
            }
        }
        self.update_selector();
        true
    }
    /// Splits the paragraph at the start of the selection and adds an empty one between the parts.
    fn insert_paragraph(&self, f: impl Fn(&mut ParagraphStyle)) {
        let (c, d) = (self.component, self.document());
        let at = c.selection_start();
        let mut position = at;
        d.as_one_edit(|| {
            let (start, end) = d.line_at(at);
            // an empty paragraph is replaced
            if start < end {
                if at < end || at == start {
                    d.insert(at, "\n");
                }
                if at > start {
                    d.insert(at, "\n");
                    position += 1;
                }
            }
            d.set_paragraph_style(position, 0, &f);
            if d.paragraph_style(position).kind == ParagraphKind::Rule {
                // continue behind the rule
                if position == d.len() {
                    d.insert(position, "\n");
                }
                position += 1;
            }
        });
        c.set_caret_position(position);
    }
    /// Handles the Enter key in preformatted text, headings and lists.
    fn insert_break(&self) -> bool {
        let (c, d) = (self.component, self.document());
        let a = c.selection_start();
        let (start, end) = d.line_at(a);
        let p = d.paragraph_style(start);
        let at_end = c.selection_end() == end;
        match p.kind {
            ParagraphKind::Preformatted => d.as_one_edit(|| {
                c.replace_selection("\n");
                // lines belong to the same paragraph
                d.set_paragraph_style(start, 0, |p| p.space_below = 0.0);
                d.set_paragraph_style(a + 1, 0, |p| p.space_above = 0.0);
            }),
            // text follows after a heading
            ParagraphKind::Heading(_) if at_end => d.as_one_edit(|| {
                c.replace_selection("\n");
                d.set_paragraph_style(a + 1, 0, |p| set_kind(p, ParagraphKind::Normal));
            }),
            // an empty item ends the list
            _ if p.marker.is_some() && start == end => d.set_paragraph_style(start, 0, |p| *p = ParagraphStyle { align: p.align, ..Default::default() }),
            _ => return false,
        }
        self.update_selector();
        true
    }

    /// Changes the selected paragraphs to `p`, `h1` to `h6` or `pre`.
    pub fn apply_tag(&self, tag: &str) {
        if let Some(kind) = kind_of(tag).filter(|_| self.data.html.get()) {
            let (a, b) = (self.component.selection_start(), self.component.selection_end());
            self.document().set_paragraph_style(a, b - a, |p| {
                p.marker = None;
                p.left_indent = 0.0;
                set_kind(p, kind);
            });
            self.update_selector();
        }
    }
    /// Tag of the paragraph that contains the caret.
    pub fn paragraph_tag(&self) -> &'static str {
        let d = self.document();
        tag_of(d.paragraph_style(d.line_at(self.component.caret_position()).0).kind)
    }
    /// A combo box that shows and changes the kind of the paragraph at the caret.
    pub fn paragraph_selector(&self) -> Component {
        if let Some(s) = self.data.selector.get().filter(|s| s.is_alive()) {
            return s;
        }
        let s = Component::combo_box(TAGS);
        s.set_prop("maximumRowCount", TAGS.len() as i32);
        let label = renderer::new_default_renderer();
        s.set_combo_renderer(Some(Rc::new(move |list, value, st| {
            flatlaf::swing::list::configure_default_renderer(label, list, value, st);
            label.set_text(&localized(&format!("EditorPane.{}", value.as_str().unwrap_or("p"))));
            label
        })));
        s.on_dispose(move || label.dispose());
        let c = self.component;
        s.on_action(move |s| {
            let Some(p) = JXEditorPane::of(c).filter(|p| !p.data.updating.get()) else { return };
            if let Some(tag) = s.selected_item().as_str() {
                p.apply_tag(tag);
                c.request_focus();
            }
        });
        self.data.selector.set(Some(s));
        self.update_selector();
        s
    }
    fn update_selector(&self) {
        if let Some(s) = self.data.selector.get().filter(|s| s.is_alive()) {
            self.data.updating.set(true);
            s.set_selected_item(self.paragraph_tag());
            self.data.updating.set(false);
        }
    }
}

impl Targetable for JXEditorPane {
    fn do_command(&self, command: &str, _value: &Value) -> bool {
        self.component.is_alive() && JXEditorPane::do_command(self, command)
    }
    fn has_command(&self, command: &str) -> bool {
        JXEditorPane::has_command(self, command)
    }
    fn commands(&self) -> Vec<String> {
        JXEditorPane::commands(self).into_iter().map(Into::into).collect()
    }
}
