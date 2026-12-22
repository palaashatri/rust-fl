//! Reads the UI defaults dumps created by the upstream `UIDefaultsDump` tool
//! and compares them with the UI defaults computed by the Rust port.

use std::collections::BTreeMap;

use flatlaf::ui_manager as uim;
use flatlaf::{UIDefaults, Value};

/// One dump entry: text of the value and the indented lines below it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub value: String,
    pub items: Vec<String>,
}

pub type Dump = BTreeMap<String, Entry>;

/// Parses a full dump.
pub fn parse(text: &str) -> Dump {
    let mut dump = Dump::new();
    let mut cur: Option<String> = None;
    for line in text.lines() {
        if line.starts_with("#-------- Contrast Ratios") {
            break;
        }
        if let Some(item) = line.strip_prefix("    ") {
            if let Some(e) = cur.as_ref().and_then(|k| dump.get_mut(k)) {
                e.items.push(item.to_string());
            }
        } else if let Some((k, v)) = split_entry(line) {
            dump.insert(k.clone(), Entry { value: v, items: vec![] });
            cur = Some(k);
        }
    }
    dump
}

fn split_entry(line: &str) -> Option<(String, String)> {
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let (k, v) = line.split_once(' ')?;
    if ["Class", "ID", "Name", "Java", "Rust", "OS"].contains(&k) {
        return None;
    }
    Some((k.to_string(), v.trim().to_string()))
}

/// Applies a "diff" dump (lines start with `-` or `+`) to a base dump.
pub fn apply_diff(base: &Dump, diff: &str) -> Dump {
    let mut dump = base.clone();
    let mut cur: Option<String> = None;
    for line in diff.lines() {
        // contrast ratio changes at end of diff
        if line.contains("Contrast Ratios") || line.contains(" contrast ratio:") {
            break;
        }
        let Some((sign, rest)) = line.split_once(' ') else { continue };
        if sign.is_empty() {
            // unchanged item line of a changed array (e.g. "      [0] ...")
            if let Some(e) = cur.as_ref().and_then(|k| dump.get_mut(k)) {
                e.items.push(rest.trim().to_string());
            }
            continue;
        }
        if let Some(item) = rest.strip_prefix("    ") {
            if sign == "+" {
                if let Some(e) = cur.as_ref().and_then(|k| dump.get_mut(k)) {
                    e.items.push(item.to_string());
                }
            }
            continue;
        }
        let Some((k, v)) = split_entry(rest) else { continue };
        match sign {
            "-" => {
                dump.remove(&k);
                cur = None;
            }
            "+" => {
                dump.insert(k.clone(), Entry { value: v, items: vec![] });
                cur = Some(k);
            }
            _ => {}
        }
    }
    dump
}

/// Result of a comparison.
#[derive(Default, Debug)]
pub struct Report {
    pub compared: usize,
    /// value differs or key is missing
    pub errors: Vec<String>,
    /// keys whose value is a Java class that is not registered in the Rust port
    pub unported: Vec<String>,
    /// keys that have no meaning outside of Swing (documented reason)
    pub skipped: Vec<String>,
}

/// Java implementation details without counterpart in Rust.
fn skip_reason(key: &str, value: &str) -> Option<&'static str> {
    if key == "AATextInfoPropertyKey" || key == "Text-specific" || key == "List.cellRenderer" {
        return Some("internal Swing object");
    }
    if value.contains("sun.swing.ImageIconUIResource") || value.contains("ImageIconUIResource") {
        return Some("image of Basic LaF");
    }
    None
}

/// Compares the current UI manager state with a dump.
pub fn compare(dump: &Dump, defaults: &UIDefaults) -> Report {
    let mut r = Report::default();
    for (key, e) in dump {
        if let Some(reason) = skip_reason(key, &e.value) {
            r.skipped.push(format!("{key}: {reason}"));
            continue;
        }
        let mut v = e.value.as_str();
        let (mut lazy, mut active) = (false, false);
        if let Some(x) = v.strip_prefix("[lazy] ") {
            lazy = true;
            v = x;
        } else if let Some(x) = v.strip_prefix("[active] ") {
            active = true;
            v = x;
        }
        let raw = defaults.get_raw(key);
        let missing = raw.is_none();

        // borders and icons
        if let Some(class) = class_name(v) {
            let insets_or_size: Vec<i32> = v.split_whitespace().next().unwrap_or("").split(',').filter_map(|s| s.parse().ok()).collect();
            if !flatlaf::registry::is_registered(class) {
                r.unported.push(format!("{key}: {class}"));
                continue;
            }
            r.compared += 1;
            match uim::get(key) {
                Value::Border(b) => {
                    let c = flatlaf::ui::Component::new_raw(match class {
                        "com.formdev.flatlaf.ui.FlatScrollPaneBorder" => flatlaf::ui::Kind::ScrollPane,
                        _ => flatlaf::ui::Kind::Panel,
                    });
                    let i = b.border_insets(c);
                    if insets_or_size != [i.top, i.left, i.bottom, i.right] {
                        r.errors.push(format!("{key}: expected {v}, got insets {i}"));
                    }
                }
                Value::Icon(i) => {
                    if insets_or_size != [i.icon_width(), i.icon_height()] {
                        r.errors.push(format!("{key}: expected {v}, got {}x{}", i.icon_width(), i.icon_height()));
                    }
                }
                o => r.errors.push(format!("{key}: expected {v}, got {o:?}")),
            }
            continue;
        }

        r.compared += 1;
        if missing {
            r.errors.push(format!("{key}: missing, expected {}", e.value));
            continue;
        }
        let raw = raw.unwrap();
        if active != matches!(raw, Value::Active(_)) {
            r.errors.push(format!("{key}: expected {}, got {raw:?}", e.value));
            continue;
        }
        if lazy && !matches!(raw, Value::Lazy(_)) {
            // laziness is not observable, only the value matters
        }
        let actual = uim::get(key);
        if !matches(v, &e.items, &actual) {
            r.errors.push(format!("{key}: expected {} {:?}, got {actual:?}", e.value, e.items));
        }
    }
    r
}

/// Java class name of border and icon values.
fn class_name(v: &str) -> Option<&str> {
    let mut it = v.split_whitespace();
    let first = it.next()?;
    let n = first.split(',').count();
    if !first.starts_with(|c: char| c.is_ascii_digit() || c == '-') || !first.split(',').all(|s| s.parse::<i32>().is_ok()) {
        return None;
    }
    let mut second = it.next()?;
    if n == 4 && (second == "false" || second == "true") {
        second = it.next()?;
    }
    if second.ends_with("InsetsUIResource") || second.ends_with("DimensionUIResource") || second.starts_with("java.awt.") {
        return None;
    }
    second.contains('.').then_some(second)
}

fn matches(v: &str, items: &[String], actual: &Value) -> bool {
    let first = v.split_whitespace().next().unwrap_or("");
    match actual {
        Value::Color(c) => {
            let mut hex = format!("#{:02x}{:02x}{:02x}", c.color.r, c.color.g, c.color.b);
            if c.color.a != 255 {
                hex.push_str(&format!("{:02x}", c.color.a));
            }
            // "resolved color / static color" if derived from another color
            let first = v.split_once(" / ").map_or(first, |(_, s)| s.split_whitespace().next().unwrap_or(""));
            if first != hex {
                return false;
            }
            // derived color functions
            let expected = v.split_once("DerivedColor [UI]").map(|(_, f)| f.split_whitespace().collect::<Vec<_>>().join(" "));
            let funcs = c.functions.as_ref().map(|f| f.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" "));
            expected.unwrap_or_default() == funcs.unwrap_or_default()
        }
        Value::Int(i) => first.parse::<i32>() == Ok(*i) && v == first,
        Value::Float(f) => first.contains('.') && first.parse::<f32>().map(|x| (x - f).abs() < 1e-5).unwrap_or(false),
        // the dump contains fields of simple line borders
        Value::Border(b) => match v.strip_prefix("line: ") {
            Some(l) => {
                let f: Vec<_> = l.split_whitespace().collect();
                format!("{b:?}") == format!("LineBorder {{ color: {}, thickness: {} }}", f[0], f[6])
            }
            None => false,
        },
        Value::Bool(b) => v == b.to_string(),
        Value::Char(c) => v == format!("'{c}'") || v == format!("'\\u{:04x}'", *c as u32),
        Value::GrayFilter(_) => v.contains("com.formdev.flatlaf.util.GrayFilter"),
        Value::Str(s) | Value::Class(s) => v == s.trim(),
        Value::Insets(i) => first == format!("{},{},{},{}", i.top, i.left, i.bottom, i.right),
        Value::Dimension(d) => first == format!("{},{}", d.width, d.height),
        Value::Font(f) => {
            if let Some(base) = v.strip_prefix('$') {
                // font is equal to another font
                let key = base.split_whitespace().next().unwrap_or("");
                return uim::get_font(key).as_ref() == Some(f);
            }
            let s = v.split("    ").next().unwrap_or("").trim();
            s.eq_ignore_ascii_case(&format!("{} {} {}", f.family(), f.style_name(), f.size()))
        }
        Value::List(l) => {
            let a: Vec<String> = l.iter().map(|x| format!("{x:?}")).collect();
            let e: Vec<&str> = items.iter().map(|x| x.split_once("] ").map(|(_, s)| s.trim()).unwrap_or(x)).collect();
            v.starts_with("length=") && a == e
        }
        _ => false,
    }
}
