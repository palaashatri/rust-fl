//! Named resources (replaces Java class loader resources).
//!
//! Icons are referenced by name, e.g. `"com/myapp/icons/copy.svg"`. An application registers
//! its icons (usually included into the executable) once at startup:
//!
//! ```
//! flatlaf_extras::resources::register("icons/dot.svg", b"<svg xmlns='http://www.w3.org/2000/svg' width='16' height='16'/>");
//! assert!(flatlaf_extras::resources::get("icons/dot.svg").is_some());
//! ```

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

type Data = Arc<Cow<'static, [u8]>>;

static RESOURCES: RwLock<Option<HashMap<String, Data>>> = RwLock::new(None);
static FOLDERS: RwLock<Vec<PathBuf>> = RwLock::new(Vec::new());

fn normalize(name: &str) -> &str {
    name.trim_start_matches('/')
}

/// Registers a resource under the given name.
pub fn register(name: &str, data: impl Into<Cow<'static, [u8]>>) {
    let mut map = RESOURCES.write().unwrap_or_else(|e| e.into_inner());
    map.get_or_insert_with(HashMap::new).insert(normalize(name).to_string(), Arc::new(data.into()));
}

/// Registers several resources, see [`register`].
pub fn register_all<'a>(resources: impl IntoIterator<Item = (&'a str, &'static [u8])>) {
    for (name, data) in resources {
        register(name, data);
    }
}

/// Registers a folder that is searched for resources that are not registered by name.
pub fn register_folder(folder: impl Into<PathBuf>) {
    FOLDERS.write().unwrap_or_else(|e| e.into_inner()).push(folder.into());
}

/// Returns the data of a resource.
pub fn get(name: &str) -> Option<Arc<Cow<'static, [u8]>>> {
    let name = normalize(name);
    if let Some(d) = RESOURCES.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(name)) {
        return Some(d.clone());
    }
    let folders = FOLDERS.read().unwrap_or_else(|e| e.into_inner());
    folders.iter().find_map(|f| std::fs::read(f.join(name)).ok()).map(|d| Arc::new(Cow::Owned(d)))
}

/// Whether a resource exists.
pub fn exists(name: &str) -> bool {
    get(name).is_some()
}
