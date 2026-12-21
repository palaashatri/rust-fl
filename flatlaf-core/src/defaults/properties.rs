//! Ordered properties map with a loader compatible with `java.util.Properties.load()`.

use indexmap::IndexMap;

/// An insertion-ordered string map, like `java.util.Properties`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Properties {
    map: IndexMap<String, String>,
}

impl Properties {
    pub fn new() -> Properties {
        Properties::default()
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(|s| s.as_str())
    }
    pub fn contains_key(&self, key: &str) -> bool {
        self.map.contains_key(key)
    }
    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<String>) -> Option<String> {
        self.map.insert(key.into(), value.into())
    }
    pub fn remove(&mut self, key: &str) -> Option<String> {
        self.map.shift_remove(key)
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    pub fn iter(&self) -> impl Iterator<Item = (&String, &String)> {
        self.map.iter()
    }
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.map.keys()
    }
    pub fn retain(&mut self, f: impl FnMut(&String, &mut String) -> bool) {
        self.map.retain(f)
    }

    /// Loads properties from text and inserts them through `put`.
    pub fn load_with(text: &str, mut put: impl FnMut(String, String)) {
        for (k, v) in parse_properties(text) {
            put(k, v);
        }
    }

    /// Loads properties from text (no key filtering).
    pub fn load(&mut self, text: &str) {
        for (k, v) in parse_properties(text) {
            self.map.insert(k, v);
        }
    }

    /// Parses a properties file into a new map.
    pub fn parse(text: &str) -> Properties {
        let mut p = Properties::new();
        p.load(text);
        p
    }
}

impl FromIterator<(String, String)> for Properties {
    fn from_iter<T: IntoIterator<Item = (String, String)>>(iter: T) -> Self {
        Properties { map: iter.into_iter().collect() }
    }
}

/// Parses properties file content into key/value pairs (in file order),
/// following the `java.util.Properties.load(Reader)` grammar.
pub fn parse_properties(text: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut logical = String::new();
    let mut in_continuation = false;

    // split into natural lines (\n, \r, \r\n)
    let mut lines: Vec<&str> = Vec::new();
    let bytes = text.as_bytes();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\n' || bytes[i] == b'\r' {
            lines.push(&text[start..i]);
            if bytes[i] == b'\r' && i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 1;
            }
            start = i + 1;
        }
        i += 1;
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }

    for line in lines {
        let trimmed = line.trim_start_matches([' ', '\t', '\u{c}']);
        if !in_continuation {
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
                continue;
            }
        }
        // count trailing backslashes
        let backslashes = trimmed.chars().rev().take_while(|&c| c == '\\').count();
        if backslashes % 2 == 1 {
            logical.push_str(&trimmed[..trimmed.len() - 1]);
            in_continuation = true;
            continue;
        }
        logical.push_str(trimmed);
        in_continuation = false;
        result.push(split_key_value(&logical));
        logical.clear();
    }
    if in_continuation && !logical.is_empty() {
        result.push(split_key_value(&logical));
    }
    result
}

fn split_key_value(line: &str) -> (String, String) {
    let chars: Vec<char> = line.chars().collect();
    let mut key_len = 0;
    let mut value_start = chars.len();
    let mut has_sep = false;
    let mut preceding_backslash = false;
    while key_len < chars.len() {
        let c = chars[key_len];
        if (c == '=' || c == ':') && !preceding_backslash {
            value_start = key_len + 1;
            has_sep = true;
            break;
        } else if (c == ' ' || c == '\t' || c == '\u{c}') && !preceding_backslash {
            value_start = key_len + 1;
            break;
        }
        if c == '\\' {
            preceding_backslash = !preceding_backslash;
        } else {
            preceding_backslash = false;
        }
        key_len += 1;
    }
    while value_start < chars.len() {
        let c = chars[value_start];
        if c != ' ' && c != '\t' && c != '\u{c}' {
            if !has_sep && (c == '=' || c == ':') {
                has_sep = true;
            } else {
                break;
            }
        }
        value_start += 1;
    }
    let key: String = chars[..key_len].iter().collect();
    let value: String = chars[value_start.min(chars.len())..].iter().collect();
    (unescape(&key), unescape(&value))
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('f') => out.push('\u{c}'),
            Some('u') => {
                let mut code = 0u32;
                for _ in 0..4 {
                    if let Some(d) = it.next().and_then(|c| c.to_digit(16)) {
                        code = code * 16 + d;
                    }
                }
                out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
            }
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_java_properties() {
        let p = parse_properties("# comment\n a = b \nkey:value\nx y\ncont = a \\\n\tb; \\\n  c\n\\u0041=\\u0042\nempty=\n");
        assert_eq!(
            p,
            vec![
                ("a".into(), "b ".into()),
                ("key".into(), "value".into()),
                ("x".into(), "y".into()),
                ("cont".into(), "a b; c".into()),
                ("A".into(), "B".into()),
                ("empty".into(), "".into()),
            ]
        );
    }

    #[test]
    fn escaped_key_chars() {
        let p = parse_properties("a\\=b=c\n[style]Button.x = y");
        assert_eq!(p[0], ("a=b".into(), "c".into()));
        assert_eq!(p[1], ("[style]Button.x".into(), "y".into()));
    }
}
