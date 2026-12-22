use flatlaf::defaults::ui_manager;
use flatlaf::swing::list::configure_default_renderer;
use flatlaf::{Component, Value};
use std::rc::Rc;

/// Look and feel shown in a [`LookAndFeelsComboBox`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookAndFeelInfo {
    pub name: String,
    pub class_name: String,
}

/// Combo box that shows look and feels and selects the current one.
#[derive(Clone, Copy)]
pub struct LookAndFeelsComboBox(pub Component);

impl std::ops::Deref for LookAndFeelsComboBox {
    type Target = Component;
    fn deref(&self) -> &Component {
        &self.0
    }
}
impl From<LookAndFeelsComboBox> for Component {
    fn from(c: LookAndFeelsComboBox) -> Component {
        c.0
    }
}
impl Default for LookAndFeelsComboBox {
    fn default() -> Self {
        Self::new()
    }
}

fn current_class_name() -> String {
    ui_manager::look_and_feel().map(|l| l.class_name()).unwrap_or_default()
}

impl LookAndFeelsComboBox {
    pub fn new() -> LookAndFeelsComboBox {
        let c = Component::combo_box([] as [&str; 0]);
        let renderer = Component::label("");
        c.set_combo_renderer(Some(Rc::new(move |list, value, state| {
            let name = match value.as_object::<LookAndFeelInfo>() {
                Some(i) => i.name.clone(),
                None => ui_manager::look_and_feel().map(|l| l.name()).unwrap_or_default(),
            };
            configure_default_renderer(renderer, list, &Value::str(&name), state);
            renderer
        })));
        let this = LookAndFeelsComboBox(c);
        let id = ui_manager::add_property_change_listener(move |name, _, _| {
            if name == "lookAndFeel" && c.is_alive() {
                this.select_current_look_and_feel();
            }
        });
        c.on_dispose(move || {
            ui_manager::remove_property_change_listener(id);
            renderer.dispose();
        });
        this
    }
    pub fn add_look_and_feel(self, name: &str, class_name: &str) {
        self.add_combo_item(Value::Object(Rc::new(LookAndFeelInfo { name: name.to_string(), class_name: class_name.to_string() })));
    }
    pub fn selected_look_and_feel(self) -> Option<String> {
        self.selected_item().as_object::<LookAndFeelInfo>().map(|i| i.class_name.clone())
    }
    pub fn set_selected_look_and_feel(self, class_name: &str) {
        let item = self.index_of_look_and_feel(class_name).and_then(|i| self.combo_item(i));
        self.set_selected_item(item.unwrap_or_default());
    }
    pub fn select_current_look_and_feel(self) {
        self.set_selected_look_and_feel(&current_class_name());
    }
    pub fn remove_look_and_feel(self, class_name: &str) {
        if let Some(i) = self.index_of_look_and_feel(class_name) {
            self.remove_combo_item(i);
        }
    }
    pub fn index_of_look_and_feel(self, class_name: &str) -> Option<usize> {
        self.combo_items().iter().position(|v| v.as_object::<LookAndFeelInfo>().is_some_and(|i| i.class_name == class_name))
    }
}
