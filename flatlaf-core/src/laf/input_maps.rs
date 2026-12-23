//! Port of `FlatInputMaps`.
//!
//! Swing builds its input maps from the Basic look and feel bindings and
//! FlatLaf then modifies them (see `FlatInputMaps.java`). This port ships the
//! final, combined bindings (generated from the upstream dumps) for the
//! default (Windows/Linux) and macOS keyboard layouts.

use std::rc::Rc;

use indexmap::IndexMap;

use crate::defaults::value::Value;
use crate::defaults::UIDefaults;
use crate::util::system_info;

pub(crate) enum InputMapData {
    /// key stroke -> action name
    Map(&'static [(&'static str, &'static str)]),
    /// alternating key stroke / action name list (`Object[]` bindings)
    List(&'static [&'static str]),
}

/// A parsed key stroke (`javax.swing.KeyStroke.getKeyStroke(String)` syntax).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyStroke {
    pub modifiers: u32,
    pub key: String,
    /// `true` for `released`, `false` for `pressed`.
    pub on_release: bool,
    /// `typed X` key strokes
    pub typed: Option<char>,
}

impl KeyStroke {
    pub const SHIFT: u32 = 1;
    pub const CTRL: u32 = 2;
    pub const META: u32 = 4;
    pub const ALT: u32 = 8;
    pub const ALT_GRAPH: u32 = 32;

    /// Parses `"shift ctrl LEFT"`, `"released SPACE"`, `"typed a"`, ...
    pub fn parse(s: &str) -> Option<KeyStroke> {
        let mut modifiers = 0;
        let mut on_release = false;
        let mut typed = false;
        let tokens: Vec<&str> = s.split_whitespace().collect();
        let (last, mods) = tokens.split_last()?;
        for t in mods {
            match *t {
                "shift" => modifiers |= Self::SHIFT,
                "ctrl" | "control" => modifiers |= Self::CTRL,
                "meta" => modifiers |= Self::META,
                "alt" => modifiers |= Self::ALT,
                "altGraph" => modifiers |= Self::ALT_GRAPH,
                "released" => on_release = true,
                "pressed" => on_release = false,
                "typed" => typed = true,
                _ => return None,
            }
        }
        if typed {
            let c = last.chars().next()?;
            return Some(KeyStroke { modifiers, key: String::new(), on_release: false, typed: Some(c) });
        }
        Some(KeyStroke { modifiers, key: (*last).to_string(), on_release, typed: None })
    }
    /// Whether this is the key stroke for a key event.
    pub fn matches(&self, e: &crate::ui::event::KeyEvent) -> bool {
        use crate::ui::event::KeyEventKind::*;
        match e.kind {
            Typed => self.typed.is_some() && self.typed == e.ch,
            kind => self.typed.is_none() && self.on_release == (kind == Released) && self.key == e.key && self.modifiers == e.modifiers,
        }
    }
}

impl std::fmt::Display for KeyStroke {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts = Vec::new();
        if self.modifiers & Self::SHIFT != 0 { parts.push("shift"); }
        if self.modifiers & Self::CTRL != 0 { parts.push("ctrl"); }
        if self.modifiers & Self::META != 0 { parts.push("meta"); }
        if self.modifiers & Self::ALT != 0 { parts.push("alt"); }
        if self.modifiers & Self::ALT_GRAPH != 0 { parts.push("altGraph"); }
        if let Some(c) = self.typed {
            parts.push("typed");
            return write!(f, "{} {}", parts.join(" "), c);
        }
        if self.on_release { parts.push("released"); }
        let key = self.key.as_str();
        parts.push(key);
        write!(f, "{}", parts.join(" "))
    }
}

/// An input map: key stroke -> action name.
pub type InputMap = IndexMap<String, String>;

pub(crate) fn init_input_maps(defaults: &mut UIDefaults) {
    let data = if system_info::is_macos() { super::input_maps_data::MAC_INPUT_MAPS } else { super::input_maps_data::DEFAULT_INPUT_MAPS };
    for (key, d) in data {
        let v = match d {
            InputMapData::Map(entries) => {
                let mut map = IndexMap::with_capacity(entries.len());
                for (k, a) in entries.iter() {
                    map.insert((*k).to_string(), (*a).to_string());
                }
                Value::StrMap(Rc::new(map))
            }
            InputMapData::List(items) => Value::List(Rc::new(items.iter().map(|s| Value::from(*s)).collect())),
        };
        defaults.put(*key, v);
    }
}

thread_local! {
    static FOR_ANCESTOR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs a function that dispatches a key event to an ancestor of the focused component.
/// Key bindings that are intended for the focused component itself are ignored.
pub(crate) fn for_ancestor<R>(ancestor: bool, f: impl FnOnce() -> R) -> R {
    let old = FOR_ANCESTOR.replace(ancestor);
    let r = f();
    FOR_ANCESTOR.set(old);
    r
}

/// Looks up the action for a key stroke in the input map stored under `key`.
pub fn lookup_action(key: &str, ks: &KeyStroke) -> Option<String> {
    if FOR_ANCESTOR.get() && key.ends_with("focusInputMap") {
        return None;
    }
    let v = crate::defaults::ui_manager::get(key);
    let s = ks.to_string();
    match v {
        Value::StrMap(m) => m.get(&s).cloned(),
        Value::List(l) => {
            let mut i = 0;
            while i + 1 < l.len() {
                if l[i].as_str() == Some(s.as_str()) {
                    return l[i + 1].as_str().map(|a| a.to_string());
                }
                i += 2;
            }
            None
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keystroke_roundtrip() {
        for s in ["shift ctrl LEFT", "released SPACE", "ctrl A", "typed a"] {
            assert_eq!(KeyStroke::parse(s).unwrap().to_string(), s);
        }
    }
}
