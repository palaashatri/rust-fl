//! UI defaults: values, the defaults table, the properties loader and the UI manager.

pub(crate) mod basic_defaults;
pub mod loader;
pub mod properties;
pub mod ui_manager;
pub mod value;

pub use properties::Properties;
pub use value::{ActiveFont, ActiveValue, InstanceParams, LazyValue, UIColor, Value};

use indexmap::IndexMap;

/// A table of UI default values (port of `javax.swing.UIDefaults`).
///
/// Lazy and active values are stored unresolved; they are resolved by
/// [`ui_manager`] when accessed through the UI manager.
#[derive(Clone, Default)]
pub struct UIDefaults {
    map: IndexMap<String, Value>,
}

impl UIDefaults {
    pub fn new() -> UIDefaults {
        UIDefaults { map: IndexMap::with_capacity(1500) }
    }

    /// Puts a value. Putting [`Value::Null`] removes the key (like Swing).
    pub fn put(&mut self, key: impl Into<String>, value: impl Into<Value>) {
        let key = key.into();
        let value = value.into();
        if value.is_null() {
            // Swing removes keys with null value, but keeps track of "null lazy values".
            // We keep the key with Null to preserve the key set for wildcard processing
            // only when the key is new; otherwise remove it.
            self.map.shift_remove(&key);
        } else {
            self.map.insert(key, value);
        }
    }

    /// Puts a value that may be null and keeps the key (used for basic defaults
    /// that are lazy values returning null).
    pub(crate) fn put_raw(&mut self, key: impl Into<String>, value: Value) {
        self.map.insert(key.into(), value);
    }

    /// Returns the raw (unresolved) value.
    pub fn get_raw(&self, key: &str) -> Option<&Value> {
        self.map.get(key)
    }

    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.map.shift_remove(key)
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.map.contains_key(key)
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.map.keys()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.map.iter()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Sorted list of keys.
    pub fn sorted_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.map.keys().cloned().collect();
        keys.sort();
        keys
    }

    /// Replaces the value of `key` if it is still `old` (used to cache resolved lazy values).
    pub(crate) fn replace_if(&mut self, key: &str, old: &Value, new: Value) {
        if let Some(v) = self.map.get_mut(key) {
            if v == old {
                *v = new;
            }
        }
    }
}
