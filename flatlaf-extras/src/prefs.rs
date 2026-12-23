//! Stores preferences of the current user (small replacement for `java.util.prefs.Preferences`).
//!
//! Each node is a properties file in the configuration directory of the user:
//! `$XDG_CONFIG_HOME` or `~/.config` on Linux, `~/Library/Preferences` on macOS and
//! `%APPDATA%` on Windows. The system property `flatlaf.prefs.dir` specifies another directory.
//!
//! ```no_run
//! let prefs = flatlaf_extras::prefs::Preferences::user_node("my-application");
//! prefs.put_int("width", 800);
//! assert_eq!(prefs.get_int("width", 0), 800);
//! ```

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use flatlaf::defaults::properties::Properties;
use flatlaf::laf::system_properties;
use flatlaf::util::{logging, system_info};

struct Node {
    file: Option<PathBuf>,
    values: RefCell<BTreeMap<String, String>>,
}

/// A set of preferences. Changes are written to disk immediately.
#[derive(Clone)]
pub struct Preferences(Rc<Node>);

thread_local! {
    static NODES: RefCell<BTreeMap<String, Preferences>> = const { RefCell::new(BTreeMap::new()) };
}

fn directory() -> Option<PathBuf> {
    if let Some(d) = system_properties::get("flatlaf.prefs.dir") {
        return Some(d.into());
    }
    let env = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    if system_info::is_windows() {
        env("APPDATA")
    } else if system_info::is_macos() {
        env("HOME").map(|h| h.join("Library/Preferences"))
    } else {
        env("XDG_CONFIG_HOME").or_else(|| env("HOME").map(|h| h.join(".config")))
    }
}

/// Escapes a key or value for a properties file.
fn escape(s: &str, key: bool) -> String {
    let mut r = String::new();
    for (i, c) in s.chars().enumerate() {
        match c {
            '\n' => r.push_str("\\n"),
            '\r' => r.push_str("\\r"),
            '\t' => r.push_str("\\t"),
            '\\' => r.push_str("\\\\"),
            ' ' if key || i == 0 => r.push_str("\\ "),
            '=' | ':' | '#' | '!' if key => {
                r.push('\\');
                r.push(c);
            }
            _ => r.push(c),
        }
    }
    r
}

impl Preferences {
    /// Preferences with the given name. The name may contain slashes.
    pub fn user_node(name: &str) -> Preferences {
        if let Some(p) = NODES.with(|n| n.borrow().get(name).cloned()) {
            return p;
        }
        let file = directory().map(|d| d.join(format!("{}.properties", name.trim_matches('/').replace('/', "-"))));
        let text = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
        let values = Properties::parse(&text).iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        let p = Preferences(Rc::new(Node { file, values: RefCell::new(values) }));
        NODES.with(|n| n.borrow_mut().insert(name.to_string(), p.clone()));
        p
    }

    /// Preferences that are not stored.
    pub fn in_memory() -> Preferences {
        Preferences(Rc::new(Node { file: None, values: RefCell::default() }))
    }

    fn save(&self) {
        let Some(file) = &self.0.file else { return };
        let text: String = self.0.values.borrow().iter().map(|(k, v)| format!("{}={}\n", escape(k, true), escape(v, false))).collect();
        let result = file.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(file, text));
        if let Err(e) = result {
            logging::severe(&format!("Failed to write preferences '{}': {e}", file.display()));
        }
    }

    pub fn keys(&self) -> Vec<String> {
        self.0.values.borrow().keys().cloned().collect()
    }
    pub fn get(&self, key: &str) -> Option<String> {
        self.0.values.borrow().get(key).cloned()
    }
    pub fn get_or(&self, key: &str, default: &str) -> String {
        self.get(key).unwrap_or_else(|| default.to_string())
    }
    fn parse<T: std::str::FromStr>(&self, key: &str, default: T) -> T {
        self.get(key).and_then(|v| v.parse().ok()).unwrap_or(default)
    }
    pub fn get_int(&self, key: &str, default: i32) -> i32 {
        self.parse(key, default)
    }
    pub fn get_float(&self, key: &str, default: f32) -> f32 {
        self.parse(key, default)
    }
    pub fn get_bool(&self, key: &str, default: bool) -> bool {
        self.parse(key, default)
    }

    pub fn put(&self, key: &str, value: &str) {
        let old = self.0.values.borrow_mut().insert(key.to_string(), value.to_string());
        if old.as_deref() != Some(value) {
            self.save();
        }
    }
    pub fn put_int(&self, key: &str, value: i32) {
        self.put(key, &value.to_string());
    }
    pub fn put_float(&self, key: &str, value: f32) {
        self.put(key, &value.to_string());
    }
    pub fn put_bool(&self, key: &str, value: bool) {
        self.put(key, &value.to_string());
    }
    /// Stores the value or removes the key if the value is the default value.
    pub fn put_or_remove(&self, key: &str, value: &str, default: &str) {
        if value == default {
            self.remove(key);
        } else {
            self.put(key, value);
        }
    }
    pub fn remove(&self, key: &str) {
        let old = self.0.values.borrow_mut().remove(key);
        if old.is_some() {
            self.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_and_read() {
        let dir = std::env::temp_dir().join(format!("flatlaf-prefs-{}", std::process::id()));
        system_properties::set("flatlaf.prefs.dir", dir.to_str().unwrap());
        let p = Preferences::user_node("/test/node");
        p.put("a b", " x=\\y\n");
        p.put_int("n", 5);
        p.put_bool("b", true);
        p.remove("b");
        NODES.with(|n| n.borrow_mut().clear());
        let p = Preferences::user_node("/test/node");
        assert_eq!(p.get("a b").as_deref(), Some(" x=\\y\n"));
        assert_eq!((p.get_int("n", 0), p.get_bool("b", false)), (5, false));
        assert_eq!(p.keys().len(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
