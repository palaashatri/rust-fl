//! Popups with hints for the text that is entered into a text component (`com.jidesoft.hints`).

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf, MAIN_SEPARATOR};
use std::rc::Rc;

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::{input, list, text};
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
use flatlaf::ui::popup::{self, Popup};
use flatlaf::ui::timer::Timer;
use flatlaf::{ui_manager, Component, Dimension, Point, Value};

use crate::converter;

/// Provides the hints for a text.
pub trait HintProvider {
    /// The hints for the text before the caret. No popup is shown if there are none.
    fn hints(&self, context: &str) -> Vec<Value>;
    /// Text that replaces the text before the caret if the user selects a hint.
    fn accept(&self, _context: &str, hint: &Value) -> String {
        converter::to_string(hint)
    }
}

/// Hints from a list of texts that start with the entered text (`ListDataIntelliHints`).
pub struct ListDataHints {
    pub items: RefCell<Vec<Value>>,
    pub case_sensitive: Cell<bool>,
}
impl ListDataHints {
    pub fn new<T: Into<Value>>(items: impl IntoIterator<Item = T>) -> ListDataHints {
        ListDataHints { items: RefCell::new(items.into_iter().map(Into::into).collect()), case_sensitive: Cell::new(false) }
    }
}
impl HintProvider for ListDataHints {
    fn hints(&self, context: &str) -> Vec<Value> {
        let lower = context.to_lowercase();
        let found: Vec<Value> = self
            .items
            .borrow()
            .iter()
            .filter(|v| {
                let t = converter::to_string(v);
                if self.case_sensitive.get() { t.starts_with(context) } else { t.to_lowercase().starts_with(&lower) }
            })
            .cloned()
            .collect();
        // nothing to complete
        if matches!(&found[..], [v] if converter::to_string(v) == context) { Vec::new() } else { found }
    }
}

/// Hints with the files and folders that start with the entered path (`FileIntelliHints`).
#[derive(Default)]
pub struct FileHints {
    pub folder_only: Cell<bool>,
    /// Whether the popup shows the whole path or only the name.
    pub show_full_path: Cell<bool>,
    #[allow(clippy::type_complexity)]
    pub filter: RefCell<Option<Rc<dyn Fn(&Path) -> bool>>>,
}
impl FileHints {
    fn split(context: &str) -> Option<(&str, &str)> {
        let i = context.rfind(['/', MAIN_SEPARATOR])? + 1;
        Some(context.split_at(i))
    }
}
impl HintProvider for FileHints {
    fn hints(&self, context: &str) -> Vec<Value> {
        let Some((dir, name)) = FileHints::split(context) else { return Vec::new() };
        let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
        let name = name.to_lowercase();
        let filter = self.filter.borrow().clone();
        let mut files: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase().starts_with(&name)))
            .filter(|p| !self.folder_only.get() || p.is_dir())
            .filter(|p| filter.as_ref().is_none_or(|f| f(p)))
            .collect();
        files.sort_by(|a, b| crate::comparator::compare_files(a, b, false));
        let text = |p: PathBuf| if self.show_full_path.get() { p.display().to_string() } else { p.file_name().unwrap_or_default().to_string_lossy().into_owned() };
        files.into_iter().map(|p| Value::from(text(p))).collect()
    }
    fn accept(&self, context: &str, hint: &Value) -> String {
        let hint = converter::to_string(hint);
        match FileHints::split(context) {
            Some((dir, _)) if !self.show_full_path.get() => format!("{dir}{hint}"),
            _ => hint,
        }
    }
}

struct Inner {
    text: Component,
    provider: Rc<dyn HintProvider>,
    list: Component,
    contents: Component,
    popup: RefCell<Option<Popup>>,
    enabled: Cell<bool>,
    auto_popup: Cell<bool>,
    follow_caret: Cell<bool>,
    delay: Cell<u64>,
    keys: RefCell<Vec<KeyStroke>>,
    timer: Timer,
    listener: Cell<u64>,
    busy: Cell<bool>,
}

/// Shows hints for a text component in a popup while typing.
///
/// `DOWN` (or `CTRL+SPACE` if the text has several lines) shows the hints. `UP`, `DOWN`, `PAGE_UP` and
/// `PAGE_DOWN` select a hint, `ENTER` or a click inserts it, and `ESCAPE` hides the popup.
#[derive(Clone)]
pub struct IntelliHints(Rc<Inner>);

const CLIENT_PROPERTY: &str = "INTELLI_HINTS";

impl IntelliHints {
    pub fn new(text: Component, provider: impl HintProvider + 'static) -> IntelliHints {
        IntelliHints::with_provider(text, Rc::new(provider))
    }
    pub fn with_provider(text: Component, provider: Rc<dyn HintProvider>) -> IntelliHints {
        let multiline = !text.kind().is_text_field();
        let list = Component::list(Vec::<Value>::new());
        list.set_focusable(false);
        list.set_prop("visibleRowCount", 10);
        let scroll_pane = Component::scroll_pane(list);
        scroll_pane.set_border(None);
        let contents = Component::panel(BorderLayout::new(0, 0));
        contents.set_border(ui_manager::get_border("PopupMenu.border"));
        contents.add_to(scroll_pane, "Center");
        let h = IntelliHints(Rc::new(Inner {
            text,
            provider,
            list,
            contents,
            popup: RefCell::default(),
            enabled: Cell::new(true),
            auto_popup: Cell::new(true),
            follow_caret: Cell::new(multiline),
            delay: Cell::new(200),
            keys: RefCell::new(KeyStroke::parse(if multiline { "ctrl SPACE" } else { "DOWN" }).into_iter().collect()),
            timer: Timer::new(),
            listener: Cell::new(0),
            busy: Cell::new(false),
        }));
        text.put_client_property(CLIENT_PROPERTY, Value::Object(Rc::new(h.clone())));
        let h2 = h.clone();
        text.on_text_change(move |_| h2.text_changed());
        let h2 = h.clone();
        flatlaf::ui::add_event_handler(text, Rc::new(move |_, e| h2.handle_event(e)));
        let h2 = h.clone();
        flatlaf::ui::add_event_handler(
            list,
            Rc::new(move |l, e| {
                let Event::Mouse(m) = e else { return false };
                match (m.kind, list::index_at(l, m.point())) {
                    (MouseEventKind::Moved | MouseEventKind::Pressed, i @ Some(_)) => l.set_selected_index(i),
                    (MouseEventKind::Released, Some(_)) if m.is_left() => h2.accept_selected(),
                    _ => {}
                }
                true
            }),
        );
        let h2 = h.clone();
        text.on_dispose(move || h2.hide_hints());
        h
    }
    /// The hints of a text component.
    pub fn of(text: Component) -> Option<IntelliHints> {
        text.client_property(CLIENT_PROPERTY).as_object::<IntelliHints>().cloned()
    }
    pub fn text_component(&self) -> Component {
        self.0.text
    }
    /// The list with the hints, e.g. to set a renderer.
    pub fn list(&self) -> Component {
        self.0.list
    }
    /// The panel in the popup. The list is in the center; other components can be added.
    pub fn popup_contents(&self) -> Component {
        self.0.contents
    }
    pub fn set_hints_enabled(&self, v: bool) {
        self.0.enabled.set(v);
        if !v {
            self.hide_hints();
        }
    }
    /// Whether to show the popup while typing, or only if the user presses a key.
    pub fn is_auto_popup(&self) -> bool {
        self.0.auto_popup.get()
    }
    pub fn set_auto_popup(&self, v: bool) {
        self.0.auto_popup.set(v);
    }
    /// Whether the popup is shown at the caret or below the text field.
    pub fn is_follow_caret(&self) -> bool {
        self.0.follow_caret.get()
    }
    pub fn set_follow_caret(&self, v: bool) {
        self.0.follow_caret.set(v);
    }
    /// Milliseconds after the last key until the popup is shown.
    pub fn show_hints_delay(&self) -> u64 {
        self.0.delay.get()
    }
    pub fn set_show_hints_delay(&self, ms: u64) {
        self.0.delay.set(ms);
    }
    pub fn show_hints_keys(&self) -> Vec<KeyStroke> {
        self.0.keys.borrow().clone()
    }
    /// Sets the keys that show the popup.
    pub fn set_show_hints_keys(&self, keys: Vec<KeyStroke>) {
        *self.0.keys.borrow_mut() = keys;
    }

    /// The text of the line before the caret.
    pub fn context(&self) -> String {
        let t = self.0.text;
        let Some(d) = t.document() else { return String::new() };
        let caret = t.caret_position();
        let (start, _) = if t.kind().is_text_field() { (0, 0) } else { d.line_at(caret) };
        d.text_range(start.min(caret), caret)
    }
    pub fn is_hints_popup_visible(&self) -> bool {
        self.0.popup.borrow().is_some()
    }
    pub fn selected_hint(&self) -> Option<Value> {
        self.0.list.selected_index().and_then(|i| self.0.list.list_item(i))
    }
    /// Updates the hints and shows the popup if there are some.
    pub fn show_hints(&self) {
        self.0.timer.stop();
        let hints = self.0.provider.hints(&self.context());
        if hints.is_empty() || !self.0.enabled.get() || self.0.text.window().is_none() {
            return self.hide_hints();
        }
        let l = self.0.list;
        l.set_list_items(hints);
        if !self.0.text.kind().is_text_field() {
            l.set_selected_index(Some(0));
        }
        self.hide_popup();
        self.show_popup();
    }
    fn show_popup(&self) {
        let i = &self.0;
        let t = i.text;
        i.list.set_prop("visibleRowCount", i.list.list_len().min(10) as i32);
        let caret = text::model_to_view(t, t.caret_position());
        let (p, line) = if i.follow_caret.get() { (Point::new(caret.x, caret.y + caret.height), caret.height) } else { (Point::new(0, t.height()), t.height()) };
        i.contents.set_preferred_size(None);
        i.contents.invalidate_tree();
        let mut d = i.contents.preferred_size();
        if !i.follow_caret.get() {
            d.width = d.width.max(t.width());
        }
        i.contents.set_preferred_size(Some(Dimension::new(d.width, d.height)));
        let mut p = popup::to_window(t, p);
        // show it above the line if there is not enough space below
        if let Some(w) = t.window().filter(|w| p.y + d.height > w.height() && p.y - line - d.height >= 0) {
            debug_assert!(w.kind() != Kind::Panel);
            p.y -= line + d.height;
        }
        *i.popup.borrow_mut() = Some(popup::show(Some(t), i.contents, p.x, p.y));
        // hide the popup if the user clicks somewhere else
        let h = self.clone();
        i.listener.set(input::add_event_listener(move |w, e| {
            if let Event::Mouse(m) = e {
                let contents = h.0.contents;
                if m.kind == MouseEventKind::Pressed && !input::mouse_target(w, m.point()).is_some_and(|c| c == contents || contents.is_ancestor_of(c)) {
                    h.hide_hints();
                }
            }
            false
        }));
    }
    fn hide_popup(&self) {
        let popup = self.0.popup.borrow_mut().take();
        if let Some(p) = popup {
            p.hide();
            input::remove_event_listener(self.0.listener.take());
        }
    }
    pub fn hide_hints(&self) {
        self.0.timer.stop();
        self.hide_popup();
    }
    /// Replaces the text before the caret by a hint.
    pub fn accept_hint(&self, hint: &Value) {
        let t = self.0.text;
        let context = self.context();
        let new = self.0.provider.accept(&context, hint);
        self.0.busy.set(true);
        t.select(t.caret_position() - context.chars().count(), t.caret_position());
        t.replace_selection(&new);
        self.0.busy.set(false);
    }
    fn accept_selected(&self) {
        let hint = self.selected_hint();
        self.hide_hints();
        hint.iter().for_each(|h| self.accept_hint(h));
    }
    fn text_changed(&self) {
        let i = &self.0;
        if i.busy.get() || !i.enabled.get() || !i.text.has_focus() || !(i.auto_popup.get() || self.is_hints_popup_visible()) {
            return;
        }
        let h = self.clone();
        // the caret is moved after the text was changed
        i.timer.start(if self.is_hints_popup_visible() { 0 } else { i.delay.get() }, None, move || h.show_hints());
    }
    fn handle_event(&self, e: &Event) -> bool {
        let k = match e {
            Event::Focus(f) if !f.gained && !f.temporary => {
                self.hide_hints();
                return false;
            }
            Event::Key(k) if k.kind == KeyEventKind::Pressed => k,
            _ => return false,
        };
        if !self.is_hints_popup_visible() {
            let show = self.0.enabled.get() && self.0.keys.borrow().contains(&k.key_stroke());
            if show {
                self.show_hints();
            }
            return show && self.is_hints_popup_visible();
        }
        if k.modifiers != 0 {
            return false;
        }
        let l = self.0.list;
        let action = match k.key.as_str() {
            "DOWN" if self.selected_hint().is_none() => {
                l.set_selected_index(Some(0));
                return true;
            }
            "DOWN" => "selectNextRow",
            "UP" => "selectPreviousRow",
            "PAGE_DOWN" => "scrollDown",
            "PAGE_UP" => "scrollUp",
            "ESCAPE" => {
                self.hide_hints();
                return true;
            }
            "ENTER" if self.selected_hint().is_some() => {
                self.accept_selected();
                return true;
            }
            "ENTER" | "TAB" => {
                self.hide_hints();
                return false;
            }
            _ => return false,
        };
        list::perform_action(l, action);
        true
    }
}
