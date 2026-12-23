//! Models for combo boxes (`org.jdesktop.swingx.combobox`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::{Component, Value};

/// A list with a selected element (`ListComboBoxModel` and `EnumComboBoxModel`).
/// The first element is selected initially.
pub struct ListComboBoxModel<T> {
    items: RefCell<Vec<T>>,
    selected: RefCell<Option<T>>,
    combos: RefCell<Vec<Component>>,
    busy: Cell<bool>,
}

impl<T: Clone + PartialEq + ToString + 'static> ListComboBoxModel<T> {
    pub fn new(items: Vec<T>) -> Rc<ListComboBoxModel<T>> {
        Rc::new(ListComboBoxModel { selected: RefCell::new(items.first().cloned()), items: RefCell::new(items), combos: RefCell::default(), busy: Cell::new(false) })
    }
    pub fn len(&self) -> usize {
        self.items.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn item(&self, i: usize) -> Option<T> {
        self.items.borrow().get(i).cloned()
    }
    pub fn selected_item(&self) -> Option<T> {
        self.selected.borrow().clone()
    }
    /// The item does not have to be in the list.
    pub fn set_selected_item(&self, item: Option<T>) {
        *self.selected.borrow_mut() = item;
        self.update();
    }
    /// Selects the element with the given text. Returns `false` if there is none.
    pub fn set_selected_name(&self, name: &str) -> bool {
        let item = self.items.borrow().iter().find(|x| x.to_string() == name).cloned();
        let found = item.is_some();
        if found {
            self.set_selected_item(item);
        }
        found
    }
    /// Replaces the items and keeps the selected one.
    pub fn set_items(&self, items: Vec<T>) {
        *self.items.borrow_mut() = items;
        for c in self.alive() {
            self.busy.set(true);
            c.set_combo_items(self.values());
            self.busy.set(false);
        }
        self.update();
    }
    fn values(&self) -> Vec<Value> {
        self.items.borrow().iter().map(|x| Value::str(&x.to_string())).collect()
    }
    fn alive(&self) -> Vec<Component> {
        let mut c = self.combos.borrow_mut();
        c.retain(|c| c.is_alive());
        c.clone()
    }
    fn update(&self) {
        let sel = self.selected_item();
        let index = self.items.borrow().iter().position(|x| Some(x) == sel.as_ref());
        self.busy.set(true);
        for c in self.alive() {
            match (index, &sel) {
                (None, Some(x)) => c.set_selected_item(Value::str(&x.to_string())),
                _ => c.set_selected_index(index),
            }
        }
        self.busy.set(false);
    }
    /// Creates a combo box that uses this model.
    pub fn combo_box(self: &Rc<Self>) -> Component {
        let c = Component::combo_box(self.values());
        self.combos.borrow_mut().push(c);
        self.update();
        let m = self.clone();
        c.on_action(move |c| {
            if !m.busy.get() {
                if let Some(x) = c.selected_index().and_then(|i| m.item(i)) {
                    m.set_selected_item(Some(x));
                }
            }
        });
        c
    }
}

/// Shows the keys of a map (`MapComboBoxModel`).
pub struct MapComboBoxModel<K, V> {
    pub keys: Rc<ListComboBoxModel<K>>,
    values: Vec<(K, V)>,
}

impl<K: Clone + PartialEq + ToString + 'static, V: Clone> MapComboBoxModel<K, V> {
    pub fn new(map: impl IntoIterator<Item = (K, V)>) -> MapComboBoxModel<K, V> {
        let values: Vec<(K, V)> = map.into_iter().collect();
        MapComboBoxModel { keys: ListComboBoxModel::new(values.iter().map(|x| x.0.clone()).collect()), values }
    }
    pub fn value(&self, key: &K) -> Option<V> {
        self.values.iter().find(|x| x.0 == *key).map(|x| x.1.clone())
    }
    pub fn value_at(&self, i: usize) -> Option<V> {
        self.keys.item(i).and_then(|k| self.value(&k))
    }
    /// Value of the selected key.
    pub fn selected_value(&self) -> Option<V> {
        self.keys.selected_item().and_then(|k| self.value(&k))
    }
}
