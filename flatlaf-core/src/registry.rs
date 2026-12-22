//! Class registry: replaces Java reflection for instantiating classes that are
//! specified by name in properties files (e.g. `com.formdev.flatlaf.icons.FlatCheckBoxIcon`).
//!
//! Factories are registered by full Java class name. Lookups fall back to the simple
//! class name (part after the last `.`), so add-ons may register `MyIcon` and use
//! `com.example.MyIcon` in properties files.

use crate::defaults::value::{InstanceParams, Value};
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets};
use std::collections::HashMap;
use std::sync::{Once, RwLock};

/// Factory that creates a value from instance parameters. Returns `None` if
/// the parameters are not supported.
pub type Factory = fn(&InstanceParams) -> Option<Value>;

static REGISTRY: RwLock<Option<HashMap<String, Factory>>> = RwLock::new(None);
static INIT: Once = Once::new();

pub(crate) fn ensure_init() {
    INIT.call_once(|| {
        crate::icons::register_classes();
        crate::ui::register_classes();
        register("java.awt.Font", |p| Some(Font::new(p.string(0)?, p.int(1)?, p.int(2)? as f32).into()));
        register("java.awt.Insets", |p| Some(Insets::new(p.int(0)?, p.int(1)?, p.int(2)?, p.int(3)?).into()));
        register("java.awt.Dimension", |p| Some(Dimension::new(p.int(0)?, p.int(1)?).into()));
    });
}

/// Registers a factory for a class name.
pub fn register(class_name: &str, factory: Factory) {
    REGISTRY.write().unwrap().get_or_insert_with(HashMap::new).insert(class_name.to_string(), factory);
}

/// Returns whether a class is registered.
pub fn is_registered(class_name: &str) -> bool {
    lookup(class_name).is_some()
}

fn lookup(class_name: &str) -> Option<Factory> {
    ensure_init();
    let reg = REGISTRY.read().unwrap();
    let reg = reg.as_ref()?;
    if let Some(f) = reg.get(class_name) {
        return Some(*f);
    }
    let simple = class_name.rsplit('.').next().unwrap_or(class_name);
    reg.get(simple).copied()
}

/// Creates an instance (like `parseInstance()` lazy value in `UIDefaultsLoader`).
pub fn create_instance(params: &InstanceParams) -> Value {
    match lookup(&params.class_name) {
        Some(f) => match f(params) {
            Some(v) => v,
            None => {
                crate::util::logging::severe(&format!(
                    "FlatLaf: Failed to instantiate '{}': no constructor found for parameters '{}'.",
                    params.class_name,
                    params.params.join(",")
                ));
                Value::Null
            }
        },
        None => {
            crate::util::logging::severe(&format!("FlatLaf: Failed to instantiate '{}'.", params.class_name));
            Value::Null
        }
    }
}
