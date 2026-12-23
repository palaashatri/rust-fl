//! Helpers shared by the components of this crate.

use std::cell::RefCell;
use std::collections::HashSet;

use flatlaf::graphics::Graphics2D;
use flatlaf::ui::styling::StyleFields;
use flatlaf::{ui_manager, Value};

/// Properties that are initialized from UI defaults unless the application has set them.
pub(crate) struct UiProps<T> {
    pub fields: T,
    /// property name and key of the UI default
    keys: &'static [(&'static str, &'static str)],
    set: RefCell<HashSet<String>>,
}

impl<T: StyleFields> UiProps<T> {
    pub fn new(fields: T, keys: &'static [(&'static str, &'static str)]) -> UiProps<T> {
        let p = UiProps { fields, keys, set: RefCell::default() };
        p.install();
        p
    }
    /// Takes over the values from the current UI defaults.
    pub fn install(&self) {
        for (name, key) in self.keys {
            if !self.set.borrow().contains(*name) {
                let v = ui_manager::get(key);
                if !v.is_null() {
                    let _ = self.fields.apply(name, &v);
                }
            }
        }
    }
    /// Sets a property that is not replaced when switching the look and feel.
    pub fn set(&self, name: &str, v: impl Into<Value>) {
        self.set.borrow_mut().insert(name.to_string());
        if let Err(e) = self.fields.apply(name, &v.into()) {
            debug_assert!(false, "{e}");
        }
    }
}

/// Paints a dotted rectangle (`BasicGraphicsUtils.drawDashedRect()`).
pub(crate) fn draw_dotted_rect(g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32) {
    for i in (0..w).step_by(2) {
        g.fill_rect(x + i, y, 1, 1);
        g.fill_rect(x + i, y + h - 1, 1, 1);
    }
    for i in (0..h).step_by(2) {
        g.fill_rect(x, y + i, 1, 1);
        g.fill_rect(x + w - 1, y + i, 1, 1);
    }
}
