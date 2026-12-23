//! Automatic completion of texts (`org.jdesktop.swingx.autocomplete`).
//!
//! If the text entered by the user is the start of an item, then the rest of the item is
//! inserted and selected. In strict mode only texts of items can be entered.

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::swing::renderer::value_text;
use flatlaf::ui::event::{Event, KeyEventKind};
use flatlaf::{Component, Value};

/// Returns the texts for an item that can be entered. The first one is shown (`ObjectToStringConverter`).
pub type Converter = Rc<dyn Fn(&Value) -> Vec<String>>;

fn default_converter() -> Converter {
    Rc::new(|v| if v.is_null() { Vec::new() } else { vec![value_text(v)] })
}

/// Access to the items (`AbstractAutoCompleteAdaptor`).
pub trait Adaptor {
    fn items(&self) -> Vec<Value>;
    fn selected_index(&self) -> Option<usize>;
    fn set_selected_index(&self, i: Option<usize>);
}

struct ItemList {
    items: Vec<Value>,
    selected: Cell<Option<usize>>,
}
impl Adaptor for ItemList {
    fn items(&self) -> Vec<Value> {
        self.items.clone()
    }
    fn selected_index(&self) -> Option<usize> {
        self.selected.get()
    }
    fn set_selected_index(&self, i: Option<usize>) {
        self.selected.set(i);
    }
}

struct ListAdaptor(Component);
impl Adaptor for ListAdaptor {
    fn items(&self) -> Vec<Value> {
        self.0.list_items()
    }
    fn selected_index(&self) -> Option<usize> {
        self.0.selected_index()
    }
    fn set_selected_index(&self, i: Option<usize>) {
        self.0.set_selected_index(i);
        i.into_iter().for_each(|i| self.0.ensure_index_is_visible(i));
    }
}

struct ComboBoxAdaptor(Component);
impl Adaptor for ComboBoxAdaptor {
    fn items(&self) -> Vec<Value> {
        self.0.combo_items()
    }
    fn selected_index(&self) -> Option<usize> {
        self.0.selected_index()
    }
    fn set_selected_index(&self, i: Option<usize>) {
        if i.is_some() {
            self.0.set_selected_index(i);
        }
    }
}

/// Completes the text of a text field with one of the items.
pub fn decorate_text(field: Component, items: Vec<Value>, strict: bool, converter: Option<Converter>) {
    decorate(field, Rc::new(ItemList { items, selected: Cell::new(None) }), strict, converter);
}
/// Completes the text of a text field with the items of a list. The matching item is selected,
/// and the text of the item selected by the user is shown in the field.
pub fn decorate_list(list: Component, field: Component, converter: Option<Converter>) {
    let c = decorate(field, Rc::new(ListAdaptor(list)), true, converter);
    let c2 = c.clone();
    list.on_selection(move |l| {
        if !c2.busy.get() {
            if let Some(v) = l.selected_index().and_then(|i| l.list_item(i)) {
                c2.set_text(&c2.preferred(&v), 0);
            }
        }
    });
}
/// Completes the text of a combo box. A combo box that is not editable becomes editable,
/// but only its items can be entered.
pub fn decorate_combo_box(combo: Component, converter: Option<Converter>) {
    let strict = !combo.prop_bool("editable");
    combo.set_prop("editable", true);
    if let Some(e) = combo.combo_editor() {
        decorate(e, Rc::new(ComboBoxAdaptor(combo)), strict, converter);
    }
}

struct Completion {
    field: Component,
    adaptor: Rc<dyn Adaptor>,
    converter: Converter,
    strict: bool,
    busy: Cell<bool>,
}

/// Enables completion for a text component.
fn decorate(field: Component, adaptor: Rc<dyn Adaptor>, strict: bool, converter: Option<Converter>) -> Rc<Completion> {
    let c = Rc::new(Completion { field, adaptor, converter: converter.unwrap_or_else(default_converter), strict, busy: Cell::new(false) });
    if let Some(d) = field.document() {
        let c = c.clone();
        d.set_filter(Some(Rc::new(move |d, offset, removed, text| {
            if c.busy.get() {
                return Some(text.to_string());
            }
            let old: Vec<char> = d.with_chars(|t| t.to_vec());
            let new: String = old[..offset].iter().copied().chain(text.chars()).chain(old[offset + removed..].iter().copied()).collect();
            c.changed(new, offset + text.chars().count(), offset, removed, text)
        })));
    }
    let c2 = c.clone();
    flatlaf::ui::add_event_handler(
        field,
        Rc::new(move |f, e| {
            let Event::Key(k) = e else { return false };
            // the native key repeat sends pressed events
            if k.kind != KeyEventKind::Pressed || k.modifiers != 0 {
                return false;
            }
            match k.key.as_str() {
                // the completed text before the caret is given back
                "BACK_SPACE" if c2.strict || f.selection_start() != f.selection_end() => {
                    f.move_caret_position(f.caret_position().saturating_sub(1));
                    true
                }
                "DELETE" => c2.strict,
                _ => false,
            }
        }),
    );
    c
}

impl Completion {
    fn preferred(&self, v: &Value) -> String {
        (self.converter)(v).into_iter().next().unwrap_or_default()
    }
    /// Index of the best item for an entered text.
    fn lookup(&self, text: &str) -> Option<usize> {
        let items: Vec<Vec<String>> = self.adaptor.items().iter().map(|v| (self.converter)(v)).collect();
        let lower = text.to_lowercase();
        let find = |f: &dyn Fn(&str) -> bool| items.iter().position(|s| s.iter().any(|s| f(s)));
        let starts = |s: &str| s.to_lowercase().starts_with(&lower);
        find(&|s| s == text)
            .or_else(|| find(&|s| s.to_lowercase() == lower))
            .or_else(|| self.adaptor.selected_index().filter(|i| self.strict && items.get(*i).is_some_and(|s| s.iter().any(|s| starts(s)))))
            .or_else(|| find(&|s| s.starts_with(text)))
            .or_else(|| find(&starts))
    }
    /// Replaces the text and selects everything after `start`. The caret is at `start`.
    fn set_text(&self, text: &str, start: usize) {
        self.busy.set(true);
        if let Some(d) = self.field.document() {
            d.replace(0, d.len(), text);
            self.field.select(d.len(), start.min(d.len()));
        }
        self.busy.set(false);
    }
    fn select_item(&self, i: Option<usize>) {
        self.busy.set(true);
        self.adaptor.set_selected_index(i);
        self.busy.set(false);
    }
    /// Invoked before the text is changed. Returns the text to insert.
    fn changed(&self, new: String, caret: usize, offset: usize, removed: usize, inserted: &str) -> Option<String> {
        if inserted.is_empty() {
            // nothing is completed if text is removed
            if self.strict && removed > 0 {
                return None;
            }
            self.select_item(self.lookup_exact(&new));
            return Some(String::new());
        }
        match self.lookup(&new) {
            Some(i) => {
                let text = self.adaptor.items().get(i).map(|v| {
                    // keep the variant that was entered
                    let texts = (self.converter)(v);
                    let lower = new.to_lowercase();
                    texts.iter().find(|s| s.to_lowercase().starts_with(&lower)).or(texts.first()).cloned().unwrap_or_default()
                })?;
                self.select_item(Some(i));
                self.set_text(&text, caret);
                None
            }
            None if self.strict => {
                if let Some(d) = self.field.document() {
                    self.field.select(d.len(), offset.min(d.len()));
                }
                None
            }
            None => {
                self.select_item(None);
                Some(inserted.to_string())
            }
        }
    }
    fn lookup_exact(&self, text: &str) -> Option<usize> {
        self.adaptor.items().iter().position(|v| (self.converter)(v).iter().any(|s| s == text))
    }
}
