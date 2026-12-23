//! Combo box with additional features (`JXComboBox`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::combo::INDEX_NONE;
use flatlaf::swing::list::{self, CellState, ListCellRenderer};
use flatlaf::swing::renderer;
use flatlaf::{Component, Value};

use crate::highlighter::{ComponentAdapter, Highlighter, Highlighters};
use crate::renderer::{list_context, ComponentProvider, LabelProvider, StringValue};
use crate::table::format_value;

struct Data {
    highlighters: Highlighters,
    highlight_current: Cell<bool>,
    provider: RefCell<Option<Rc<dyn ComponentProvider>>>,
    renderer: RefCell<Option<ListCellRenderer>>,
}

component_type! {
    /// A combo box (`JXComboBox`) with highlighters and converters for the texts of items.
    JXComboBox, Data
}

impl JXComboBox {
    pub fn new<T: Into<Value>>(items: impl IntoIterator<Item = T>) -> JXComboBox {
        let c = Component::combo_box(items);
        let b = JXComboBox::attach(c, Data { highlighters: Highlighters::default(), highlight_current: Cell::new(true), provider: RefCell::default(), renderer: RefCell::default() });
        let label = renderer::new_default_renderer();
        label.set_name(Some("List.cellRenderer"));
        c.set_combo_renderer(Some(Rc::new(move |list, value, st| {
            let Some(b) = JXComboBox::of(c) else { return label };
            b.data.highlighters.reset();
            let custom = b.data.renderer.borrow().clone();
            let provider = b.data.provider.borrow().clone();
            let r = match (provider, custom) {
                (Some(p), _) => p.component(&list_context(list, value, st)),
                (_, Some(f)) => f(list, value, st),
                _ => {
                    list::configure_default_renderer(label, list, value, st);
                    if value.as_icon().is_none() {
                        label.set_text(&format_value(value));
                    }
                    label
                }
            };
            if st.index != INDEX_NONE || b.data.highlight_current.get() {
                b.data.highlighters.apply(r, &b.adapter(value, st));
            }
            r
        })));
        c.on_dispose(move || label.dispose());
        b
    }
    /// The current value is not in a row; the adapter then contains the index of the selected item.
    fn adapter(&self, value: &Value, st: CellState) -> ComponentAdapter {
        let row = if st.index == INDEX_NONE { self.component.selected_index().unwrap_or(0) } else { st.index };
        ComponentAdapter {
            component: self.component,
            row,
            column: 0,
            selected: st.selected,
            focused: st.focused,
            editable: false,
            hierarchical: false,
            leaf: true,
            expanded: false,
            depth: 0,
            rollover: None,
            value: value.clone(),
        }
    }
    fn changed(&self) {
        self.component.revalidate();
        self.component.repaint();
    }

    /// Sets the renderer that is modified by the highlighters; `None` uses the default renderer.
    pub fn set_renderer(&self, r: Option<ListCellRenderer>) {
        *self.data.provider.borrow_mut() = None;
        *self.data.renderer.borrow_mut() = r;
        self.changed();
    }
    /// Uses a provider for the renderer components and the texts of items.
    pub fn set_provider(&self, p: Option<Rc<dyn ComponentProvider>>) {
        *self.data.provider.borrow_mut() = p;
        self.changed();
    }
    /// Shows texts created by a function.
    pub fn set_string_value(&self, s: StringValue) {
        self.set_provider(Some(Rc::new(LabelProvider::new(s))));
    }
    /// Text of an item.
    pub fn string_at(&self, i: usize) -> String {
        let v = self.component.combo_item(i).unwrap_or(Value::Null);
        match self.data.provider.borrow().as_ref() {
            Some(p) => p.string(&v),
            None => format_value(&v),
        }
    }

    pub fn set_highlighters(&self, highlighters: Vec<Highlighter>) {
        *self.data.highlighters.list.borrow_mut() = highlighters;
        self.component.repaint();
    }
    pub fn add_highlighter(&self, h: Highlighter) {
        self.data.highlighters.list.borrow_mut().push(h);
        self.component.repaint();
    }
    pub fn highlighters(&self) -> Vec<Highlighter> {
        self.data.highlighters.list.borrow().clone()
    }
    /// Whether the current value is also highlighted, and not only the items in the popup.
    pub fn is_highlight_current_value(&self) -> bool {
        self.data.highlight_current.get()
    }
    pub fn set_highlight_current_value(&self, v: bool) {
        self.data.highlight_current.set(v);
        self.component.repaint();
    }
}
