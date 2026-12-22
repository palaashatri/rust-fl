//! Parses the content of a text area in FlatLaf properties syntax (port of `FlatThemePropertiesSupport`).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use flatlaf::defaults::loader::{self, PrefixFilter, ValueType};
use flatlaf::defaults::properties::Properties;
use flatlaf::swing::document::Document;
use flatlaf::Value;

/// Offsets where the lines of a document start.
#[derive(Default)]
pub struct LineIndex {
    cache: RefCell<Option<(u64, Rc<Vec<usize>>)>>,
}

impl LineIndex {
    pub fn starts(&self, doc: &Document) -> Rc<Vec<usize>> {
        let mut cache = self.cache.borrow_mut();
        match &*cache {
            Some((version, starts)) if *version == doc.version() => starts.clone(),
            _ => {
                let starts: Rc<Vec<usize>> = Rc::new(doc.with_chars(|t| std::iter::once(0).chain(t.iter().enumerate().filter(|(_, c)| **c == '\n').map(|(i, _)| i + 1)).collect()));
                *cache = Some((doc.version(), starts.clone()));
                starts
            }
        }
    }
}

/// Provides properties of base themes.
pub trait BasePropertyProvider {
    fn property(&self, key: &str, base_theme: &str) -> Option<String>;
    fn add_all_keys(&self, all_keys: &mut HashSet<String>, base_theme: &str);
}

/// Incremented if the cache of any editor was invalidated.
fn global_invalidation_counter() -> &'static std::thread::LocalKey<Cell<u64>> {
    thread_local!(static COUNTER: Cell<u64> = const { Cell::new(0) });
    &COUNTER
}

#[derive(Default)]
struct Caches {
    properties: Option<Rc<Properties>>,
    /// parsed values by line; `None` if a value could not be parsed
    values_by_line: HashMap<usize, Option<Value>>,
    values_by_key: HashMap<String, Option<Value>>,
    all_keys: Option<Rc<HashSet<String>>>,
    base_theme: Option<String>,
}

pub struct PropertiesSupport {
    document: Rc<Document>,
    lines: LineIndex,
    file_name: RefCell<String>,
    base: RefCell<Option<Rc<dyn BasePropertyProvider>>>,
    caches: RefCell<Caches>,
    last_dark: Cell<bool>,
    invalidation_counter: Cell<u64>,
}

type ParseResult<T> = Result<T, String>;

impl PropertiesSupport {
    pub fn new(document: Rc<Document>) -> Rc<PropertiesSupport> {
        let s = Rc::new(PropertiesSupport {
            document: document.clone(),
            lines: LineIndex::default(),
            file_name: RefCell::default(),
            base: RefCell::new(None),
            caches: RefCell::default(),
            last_dark: Cell::new(false),
            invalidation_counter: Cell::new(0),
        });
        let weak = Rc::downgrade(&s);
        document.add_listener(Rc::new(move |_| {
            if let Some(s) = weak.upgrade() {
                s.clear_cache();
            }
        }));
        s
    }

    /// Name that is used in messages.
    pub fn set_file_name(&self, name: &str) {
        *self.file_name.borrow_mut() = name.to_string();
    }
    pub fn set_base_property_provider(&self, base: Rc<dyn BasePropertyProvider>) {
        *self.base.borrow_mut() = Some(base);
    }

    fn resolve_value(&self, value: &str) -> ParseResult<String> {
        loader::resolve_value(value, &|key| self.property_or_wildcard(key))
    }

    /// Resolves and parses a value.
    pub fn try_parse_value(&self, key: &str, value: &str) -> ParseResult<Value> {
        let value = self.resolve_value(value)?;
        loader::parse_value_full(key, &value, None, &mut ValueType::Unknown, &|v| self.resolve_value(v))
    }

    pub fn parsed_value(&self, key: &str, value: &str) -> Option<Value> {
        self.try_parse_value(key, value).map_err(|e| println!("{}: {e}", self.file_name.borrow())).ok()
    }

    pub fn parsed_value_at_line(&self, line: usize) -> Option<Value> {
        self.auto_clear_cache();
        if let Some(v) = self.caches.borrow().values_by_line.get(&line) {
            return v.clone();
        }
        let (key, value) = self.key_value_at_line(line)?;
        let value = self.parsed_value(&key, &value);
        self.caches.borrow_mut().values_by_line.insert(line, value.clone());
        value
    }

    fn key_value_at_line(&self, line: usize) -> Option<(String, String)> {
        // get text at line
        let starts = self.lines.starts(&self.document);
        let start = *starts.get(line)?;
        let end = starts.get(line + 1).copied().unwrap_or(self.document.len());
        let text = self.document.text_range(start, end);
        let mut text = text.as_str();

        // remove trailing backslash from multi-line properties usually used for styles
        if let Some(t) = text.strip_suffix("\\\n") {
            text = t.trim();
        }
        // remove trailing semicolon from styles
        if let Some(t) = text.strip_suffix(';') {
            text = t.trim();
        }
        // remove key starting with "[style]" so that first property name
        // in CSS styled value is used as key to detect value type
        if text.starts_with("[style]") {
            if let Some(i) = text.find('=') {
                text = &text[i + 1..];
            }
        }

        // parse line
        let properties = Properties::parse(text);
        let first = properties.iter().next().map(|(k, v)| (k.clone(), v.clone()));
        first
    }

    pub fn parsed_property(&self, key: &str) -> Option<Value> {
        if let Some(v) = self.caches.borrow().values_by_key.get(key) {
            return v.clone();
        }
        let value = self.property_or_wildcard(key)?;
        let value = self.parsed_value(key, &value);
        self.caches.borrow_mut().values_by_key.insert(key.to_string(), value.clone());
        value
    }

    fn property_or_wildcard(&self, key: &str) -> Option<String> {
        self.property(key).or_else(|| {
            if !is_key_allowed_for_wildcard(key) {
                return None;
            }
            let dot = key.rfind('.')?;
            self.property(&format!("*{}", &key[dot..]))
        })
    }

    pub fn property(&self, key: &str) -> Option<String> {
        // look in current text area
        if let Some(v) = self.properties().get(key) {
            return Some(v.to_string());
        }
        // look in base properties files
        let base = self.base.borrow().clone()?;
        base.property(key, &self.base_theme())
    }

    pub fn properties(&self) -> Rc<Properties> {
        if let Some(p) = &self.caches.borrow().properties {
            return p.clone();
        }
        let text = self.document.text();
        let load = || {
            let mut p = Properties::new();
            PrefixFilter::new(self.last_dark.get()).load(&mut p, &text);
            let p = Rc::new(p);
            self.caches.borrow_mut().properties = Some(p.clone());
            p
        };
        let properties = load();

        // re-load if dark has changed (base_theme() invokes properties())
        let dark = is_dark(&self.base_theme());
        if self.last_dark.replace(dark) != dark {
            return load();
        }
        properties
    }

    pub fn all_keys(&self) -> Rc<HashSet<String>> {
        self.auto_clear_cache();
        if let Some(k) = &self.caches.borrow().all_keys {
            return k.clone();
        }
        let mut keys: HashSet<String> = self.properties().keys().cloned().collect();

        // look in base properties files
        if let Some(base) = self.base.borrow().clone() {
            base.add_all_keys(&mut keys, &self.base_theme());
        }
        let keys = Rc::new(keys);
        self.caches.borrow_mut().all_keys = Some(keys.clone());
        keys
    }

    fn base_theme(&self) -> String {
        if let Some(t) = &self.caches.borrow().base_theme {
            return t.clone();
        }
        let theme = self.properties().get("@baseTheme").unwrap_or("light").to_string();
        self.caches.borrow_mut().base_theme = Some(theme.clone());
        theme
    }

    fn clear_cache(&self) {
        *self.caches.borrow_mut() = Caches::default();

        // increase global cache invalidation counter to allow auto-clear caches
        let counter = global_invalidation_counter();
        counter.set(counter.get() + 1);
        self.invalidation_counter.set(counter.get());
    }

    /// Clear caches that may depend on other editors if cache of another editor was invalidated.
    fn auto_clear_cache(&self) {
        let counter = global_invalidation_counter().get();
        if self.invalidation_counter.replace(counter) == counter {
            return;
        }
        let mut c = self.caches.borrow_mut();
        c.values_by_line.clear();
        c.values_by_key.clear();
        c.all_keys = None;
    }
}

pub fn is_dark(base_theme: &str) -> bool {
    matches!(base_theme, "dark" | "darcula" | "macdark")
}

fn wildcard_keys() -> Rc<HashSet<String>> {
    thread_local!(static KEYS: Rc<HashSet<String>> = Rc::new(flatlaf::laf::keys_allowed_for_wildcard().into_iter().collect()));
    KEYS.with(Rc::clone)
}

fn is_key_allowed_for_wildcard(key: &str) -> bool {
    wildcard_keys().contains(key)
}

/// All keys to which the value of a wildcard key (e.g. `*.background`) is applied.
pub fn keys_for_wildcard(key: &str) -> Vec<String> {
    let Some(suffix) = key.strip_prefix('*').filter(|s| s.starts_with('.')) else { return Vec::new() };
    let mut keys: Vec<_> = wildcard_keys().iter().filter(|k| k.ends_with(suffix)).cloned().collect();
    keys.sort();
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use flatlaf::Color;

    fn support(text: &str) -> Rc<PropertiesSupport> {
        PropertiesSupport::new(Rc::new(Document::plain(text)))
    }
    fn color(v: Option<Value>) -> Option<Color> {
        v.and_then(|v| v.as_color())
    }

    #[test]
    fn values_at_lines() {
        let s = support("@var = #f00\n# comment\nButton.background = lighten(@var,50%)\nx = $Button.background\n[style]Button.y = \\\n  background: #0f0; \\\n  foreground: @missing\n");
        assert_eq!(color(s.parsed_value_at_line(0)), Some(Color::from_rgb_u32(0xff0000)));
        assert!(s.parsed_value_at_line(1).is_none());
        assert_eq!(color(s.parsed_value_at_line(2)), Some(Color::from_rgb_u32(0xffffff)));
        assert_eq!(color(s.parsed_value_at_line(3)), Some(Color::from_rgb_u32(0xffffff)));
        assert!(s.parsed_value_at_line(4).is_none_or(|v| !matches!(v, Value::Color(_))));
        assert_eq!(color(s.parsed_value_at_line(5)), Some(Color::from_rgb_u32(0x00ff00)));
        assert!(s.parsed_value_at_line(6).is_none());
        assert!(s.parsed_value_at_line(99).is_none());

        // caches are cleared on changes
        s.document.replace(8, 3, "00f");
        assert_eq!(color(s.parsed_value_at_line(0)), Some(Color::from_rgb_u32(0x0000ff)));
    }

    #[test]
    fn dark_prefix_depends_on_base_theme() {
        let s = support("@baseTheme = dark\n[dark]a = 1\n[light]a = 2\n");
        assert_eq!(s.property("a").as_deref(), Some("1"));
        s.document.replace(13, 4, "light");
        assert_eq!(s.property("a").as_deref(), Some("2"));
    }

    #[test]
    fn wildcards() {
        let s = support("*.background = #123\n");
        assert_eq!(color(s.parsed_property("Button.background")), Some(Color::from_rgb_u32(0x112233)));
        assert!(s.parsed_property("MyComponent.background").is_none());
        let keys = keys_for_wildcard("*.disabledText");
        assert!(keys.contains(&"Button.disabledText".to_string()) && keys.contains(&"CheckBox.disabledText".to_string()));
        assert!(keys_for_wildcard("Button.background").is_empty());
    }
}
