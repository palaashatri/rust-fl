//! List with a check box for each item.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::list::{self, ListCellRenderer};
use flatlaf::swing::renderer::value_text;
use flatlaf::swing::selection::SelectionModel;
use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
use flatlaf::{Component, Insets, Value};

use crate::check_box_tree::{check_box_width, CheckBoxRenderer};
use crate::TristateState;

/// If a list contains this item, then its check box checks or unchecks all items.
pub const ALL_ENTRY: &str = "(All)";

type Listener = Rc<dyn Fn(&CheckBoxList)>;

pub(crate) struct Data {
    checked: SelectionModel,
    click_in_check_box_only: Cell<bool>,
    check_box_enabled: Cell<bool>,
    #[allow(clippy::type_complexity)]
    item_enabled: RefCell<Option<Rc<dyn Fn(usize) -> bool>>>,
    listeners: RefCell<Vec<Listener>>,
}

component_type! {
    /// A list (`CheckBoxList`) with a check box for each item. Checked items are independent
    /// of the selected items.
    CheckBoxList, Data
}

impl CheckBoxList {
    pub fn new<T: Into<Value>>(items: impl IntoIterator<Item = T>) -> CheckBoxList {
        let c = Component::list(items);
        let l = CheckBoxList::attach(
            c,
            Data {
                checked: SelectionModel::new(),
                click_in_check_box_only: Cell::new(true),
                check_box_enabled: Cell::new(true),
                item_enabled: RefCell::new(None),
                listeners: RefCell::default(),
            },
        );
        l.set_actual_renderer(None);
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| CheckBoxList::of(c).is_some_and(|l| l.handle_event(e))));
        l
    }
    /// Sets the renderer that is shown right to the check box; `None` for the default renderer.
    pub fn set_actual_renderer(&self, actual: Option<ListCellRenderer>) {
        self.component.set_list_renderer(Some(check_box_renderer(actual)));
    }

    //---- items ----

    /// Replaces all items. No item is checked.
    pub fn set_items<T: Into<Value>>(&self, items: impl IntoIterator<Item = T>) {
        self.data.checked.clear();
        self.component.set_list_items(items.into_iter().map(Into::into).collect());
    }
    /// Inserts an item; other items stay checked.
    pub fn insert_item(&self, index: usize, value: impl Into<Value>) {
        self.data.checked.insert_rows(index, 1);
        self.data.checked.remove_interval(index, index);
        self.component.insert_list_item(index, value);
    }
    pub fn remove_item(&self, index: usize) {
        self.data.checked.remove_rows(index, 1);
        self.component.remove_list_item(index);
    }

    //---- checked items ----

    fn all_index(&self) -> Option<usize> {
        self.component.list_items().iter().position(|v| value_text(v) == ALL_ENTRY)
    }
    pub fn is_checked(&self, index: usize) -> bool {
        self.data.checked.is_selected(index)
    }
    /// Indices of checked items, without [`ALL_ENTRY`].
    pub fn checked_indices(&self) -> Vec<usize> {
        let all = self.all_index();
        self.data.checked.indices().into_iter().filter(|i| Some(*i) != all).collect()
    }
    /// Checked items, without [`ALL_ENTRY`].
    pub fn checked_values(&self) -> Vec<Value> {
        self.checked_indices().into_iter().filter_map(|i| self.component.list_item(i)).collect()
    }
    pub fn set_checked_indices(&self, indices: &[usize]) {
        self.data.checked.clear();
        for i in indices.iter().filter(|i| **i < self.component.list_len()) {
            self.data.checked.add_interval(*i, *i);
        }
        self.changed();
    }
    pub fn select_all(&self) {
        self.set_checked_indices(&(0..self.component.list_len()).collect::<Vec<_>>());
    }
    pub fn select_none(&self) {
        self.set_checked_indices(&[]);
    }
    pub fn set_checked(&self, index: usize, checked: bool) {
        let n = self.component.list_len();
        if index >= n {
            return;
        }
        if Some(index) == self.all_index() {
            return if checked { self.select_all() } else { self.select_none() };
        }
        if checked {
            self.data.checked.add_interval(index, index);
        } else {
            self.data.checked.remove_interval(index, index);
        }
        self.changed();
    }
    /// Adds a function that is invoked after items have been checked or unchecked.
    pub fn on_check(&self, f: impl Fn(&CheckBoxList) + 'static) {
        self.data.listeners.borrow_mut().push(Rc::new(f));
    }
    fn changed(&self) {
        if let Some(all) = self.all_index() {
            if self.checked_indices().len() + 1 == self.component.list_len() {
                self.data.checked.add_interval(all, all);
            } else {
                self.data.checked.remove_interval(all, all);
            }
        }
        self.component.repaint();
        let listeners = self.data.listeners.borrow().clone();
        listeners.iter().for_each(|l| l(self));
    }

    //---- options ----

    /// If disabled, a click on the text also toggles the check box.
    pub fn set_click_in_check_box_only(&self, v: bool) {
        self.data.click_in_check_box_only.set(v);
    }
    pub fn is_click_in_check_box_only(&self) -> bool {
        self.data.click_in_check_box_only.get()
    }
    /// Whether the user can change check boxes.
    pub fn set_check_box_enabled(&self, enabled: bool) {
        self.data.check_box_enabled.set(enabled);
        self.component.repaint();
    }
    pub fn is_check_box_enabled(&self) -> bool {
        self.data.check_box_enabled.get()
    }
    /// Enables or disables check boxes of individual items (`CheckBoxList.isCheckBoxEnabled(int)`).
    pub fn set_item_check_box_enabled(&self, f: Option<Rc<dyn Fn(usize) -> bool>>) {
        *self.data.item_enabled.borrow_mut() = f;
        self.component.repaint();
    }
    fn is_enabled_at(&self, index: usize) -> bool {
        self.data.check_box_enabled.get() && self.data.item_enabled.borrow().as_ref().is_none_or(|f| f(index))
    }

    fn handle_event(&self, e: &Event) -> bool {
        let c = self.component;
        if !c.is_enabled() {
            return false;
        }
        match e {
            Event::Mouse(m) if m.kind == MouseEventKind::Pressed && m.is_left() => {
                let Some(i) = list::index_at(c, m.point()).filter(|i| self.is_enabled_at(*i)) else { return false };
                let only = self.data.click_in_check_box_only.get();
                if only {
                    let Some(b) = list::cell_bounds(c, i) else { return false };
                    let x = if c.is_left_to_right() { m.x - b.x } else { b.right() - 1 - m.x };
                    if x >= check_box_width() {
                        return false;
                    }
                }
                self.set_checked(i, !self.is_checked(i));
                // select item if clicked on text
                only
            }
            Event::Key(k) if k.kind == KeyEventKind::Pressed && Some(k.key_stroke()) == KeyStroke::parse("SPACE") => {
                let v: Vec<_> = c.list_selection().indices().into_iter().filter(|i| self.is_enabled_at(*i)).collect();
                v.iter().for_each(|i| self.set_checked(*i, !self.is_checked(*i)));
                !v.is_empty()
            }
            _ => false,
        }
    }
}

fn check_box_renderer(actual: Option<ListCellRenderer>) -> ListCellRenderer {
    let r = CheckBoxRenderer::new();
    r.check_box.set_prop("margin", Insets::new(0, 2, 0, 2));
    let label = Component::label("");
    if actual.is_none() {
        r.set_content(label);
    }
    Rc::new(move |c, value, st| {
        let panel = r.shared.attach(c);
        // colors and border of a normal cell
        list::configure_default_renderer(panel, c, value, st);
        let l = CheckBoxList::of(c);
        let b = &r.check_box;
        b.set_enabled(c.is_enabled() && l.as_ref().is_none_or(|l| l.is_enabled_at(st.index)));
        b.set_state(if l.is_some_and(|l| l.is_checked(st.index)) { TristateState::Selected } else { TristateState::Unselected });
        match &actual {
            Some(f) => {
                let x = f(c, value, st);
                x.set_border(None);
                r.set_content(x);
            }
            None => {
                list::configure_default_renderer(label, c, value, st);
                label.set_border(None);
                label.set_opaque(false);
            }
        }
        panel.set_left_to_right_tree(c.is_left_to_right());
        panel.invalidate();
        panel
    })
}
