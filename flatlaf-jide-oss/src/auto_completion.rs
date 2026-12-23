//! Completes the text of text components and combo boxes while typing (`AutoCompletion`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::ui::component::Kind;
use flatlaf::{Component, Value};

use crate::converter;
use crate::searchable::Searchable;

type Items = Rc<dyn Fn() -> Vec<String>>;

struct Inner {
    editor: Component,
    combo: Option<Component>,
    items: RefCell<Items>,
    on_select: RefCell<Option<Rc<dyn Fn(usize)>>>,
    /// item that was entered last
    current: Cell<Option<usize>>,
    strict: Cell<bool>,
    strict_completion: Cell<bool>,
    installed: Cell<bool>,
    busy: Cell<bool>,
}

/// If the entered text is the start of an item, then the rest of the item is added and selected.
#[derive(Clone)]
pub struct AutoCompletion(Rc<Inner>);

const CLIENT_PROPERTY: &str = "AutoCompletion";

fn texts(items: &[Value]) -> Vec<String> {
    items.iter().map(converter::to_string).collect()
}

impl AutoCompletion {
    /// Completes the items of an editable combo box.
    pub fn for_combo_box(combo: Component) -> Option<AutoCompletion> {
        let editor = combo.combo_editor().filter(|e| e.kind().is_text_component())?;
        let a = AutoCompletion::create(editor, Some(combo), Rc::new(move || texts(&combo.combo_items())));
        a.0.current.set(combo.selected_index());
        combo.put_client_property(CLIENT_PROPERTY, Value::Object(Rc::new(a.clone())));
        let i = Rc::downgrade(&a.0);
        combo.on_action(move |c| {
            if let Some(i) = i.upgrade().filter(|i| !i.busy.get()) {
                i.current.set(c.selected_index());
            }
        });
        Some(a)
    }
    /// Completes the given items in a text component.
    pub fn for_items<T: Into<Value>>(text: Component, items: impl IntoIterator<Item = T>) -> AutoCompletion {
        let items = texts(&items.into_iter().map(Into::into).collect::<Vec<_>>());
        AutoCompletion::create(text, None, Rc::new(move || items.clone()))
    }
    /// Completes the elements of a list, tree etc. in a text component. The element is selected.
    pub fn for_searchable(text: Component, searchable: &Searchable) -> AutoCompletion {
        let s = searchable.clone();
        let a = AutoCompletion::create(text, None, Rc::new(move || s.element_texts()));
        let s = searchable.clone();
        *a.0.on_select.borrow_mut() = Some(Rc::new(move |i| s.select(crate::Match { index: i, length: 0 }, false)));
        a
    }
    fn create(editor: Component, combo: Option<Component>, items: Items) -> AutoCompletion {
        let a = AutoCompletion(Rc::new(Inner {
            editor,
            combo,
            items: RefCell::new(items),
            on_select: RefCell::default(),
            current: Cell::new(None),
            strict: Cell::new(true),
            strict_completion: Cell::new(true),
            installed: Cell::new(true),
            busy: Cell::new(false),
        }));
        editor.put_client_property(CLIENT_PROPERTY, Value::Object(Rc::new(a.clone())));
        if let Some(d) = editor.document() {
            let i = Rc::downgrade(&a.0);
            d.set_filter(Some(Rc::new(move |d, offset, removed, text| {
                let Some(a) = i.upgrade().filter(|i| i.installed.get() && !i.busy.get()).map(AutoCompletion) else { return Some(text.into()) };
                let old: Vec<char> = d.with_chars(|t| t.to_vec());
                let new: String = old[..offset].iter().copied().chain(text.chars()).chain(old[offset + removed..].iter().copied()).collect();
                a.changed(&new, offset + text.chars().count(), text)
            })));
        }
        a
    }
    /// The completion of a text component or combo box.
    pub fn of(c: Component) -> Option<AutoCompletion> {
        c.client_property(CLIENT_PROPERTY).as_object::<AutoCompletion>().cloned()
    }
    pub fn uninstall(&self) {
        self.0.installed.set(false);
        for c in std::iter::once(self.0.editor).chain(self.0.combo) {
            c.put_client_property(CLIENT_PROPERTY, Value::Null);
        }
    }
    /// The text component.
    pub fn editor(&self) -> Component {
        self.0.editor
    }
    /// Whether only the texts of items can be entered.
    pub fn is_strict(&self) -> bool {
        self.0.strict.get()
    }
    pub fn set_strict(&self, v: bool) {
        self.0.strict.set(v);
    }
    /// Whether characters are changed to the case of the item. Otherwise they are kept as entered.
    pub fn is_strict_completion(&self) -> bool {
        self.0.strict_completion.get()
    }
    pub fn set_strict_completion(&self, v: bool) {
        self.0.strict_completion.set(v);
    }

    /// Replaces the text and selects everything after `caret`.
    fn set_text(&self, text: &str, caret: usize) {
        let i = &self.0;
        let busy = i.busy.replace(true);
        if let Some(d) = i.editor.document() {
            d.replace(0, d.len(), text);
            i.editor.select(d.len(), caret.min(d.len()));
        }
        i.busy.set(busy);
    }
    /// Returns the text to insert, or `None` if the change was already done or is not allowed.
    fn changed(&self, new: &str, caret: usize, inserted: &str) -> Option<String> {
        let i = &self.0;
        if inserted.is_empty() {
            return Some(String::new());
        }
        let items = i.items.borrow().clone()();
        let lower = new.to_lowercase();
        let start = i.current.get().filter(|s| *s < items.len()).unwrap_or(0);
        let starts = |n: &usize| items[*n].to_lowercase().starts_with(&lower);
        // prefer the current item, then the next ones
        match (start..items.len()).chain(0..start).find(starts) {
            Some(n) => {
                i.busy.set(true);
                i.current.set(Some(n));
                let select = i.on_select.borrow().clone();
                select.into_iter().for_each(|f| f(n));
                if let Some(c) = i.combo.filter(|c| c.selected_index() != Some(n)) {
                    c.set_selected_index(Some(n));
                }
                i.busy.set(false);
                let text = if i.strict_completion.get() { items[n].clone() } else { new.chars().chain(items[n].chars().skip(new.chars().count())).collect() };
                self.set_text(&text, caret);
                None
            }
            None if i.strict.get() => {
                if let Some(d) = i.editor.document() {
                    let text = i.current.get().and_then(|c| items.get(c)).cloned().unwrap_or_else(|| d.text());
                    self.set_text(&text, i.editor.selection_start());
                }
                None
            }
            None => Some(inserted.into()),
        }
    }
}

pub(crate) struct Data {
    completion: AutoCompletion,
}

component_type! {
    /// An editable combo box that completes its items while typing (`AutoCompletionComboBox`).
    AutoCompletionComboBox, Data
}

impl AutoCompletionComboBox {
    pub fn new<T: Into<Value>>(items: impl IntoIterator<Item = T>) -> AutoCompletionComboBox {
        let c = Component::combo_box(items);
        debug_assert!(c.kind() == Kind::ComboBox);
        c.set_prop("editable", true);
        let completion = AutoCompletion::for_combo_box(c).expect("editor of combo box");
        AutoCompletionComboBox::attach(c, Data { completion })
    }
    pub fn auto_completion(&self) -> &AutoCompletion {
        &self.data.completion
    }
}
