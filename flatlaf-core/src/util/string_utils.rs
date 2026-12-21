//! String utilities (port of `com.formdev.flatlaf.util.StringUtils`).

/// Returns `s` without the given trailing string (if present).
pub fn remove_trailing<'a>(s: &'a str, trailing: &str) -> &'a str {
    s.strip_suffix(trailing).unwrap_or(s)
}

/// Like `String.substring(start, end).trim()`, operating on byte indices.
pub fn substring_trimmed(s: &str, start: usize, end: usize) -> &str {
    s[start..end].trim()
}

/// Splits a string at a delimiter.
///
/// `trim`: trim each part; `exclude_empty`: drop empty parts.
pub fn split(s: &str, delim: char, trim: bool, exclude_empty: bool) -> Vec<String> {
    let mut parts = Vec::new();
    for p in s.split(delim) {
        let p = if trim { p.trim() } else { p };
        if exclude_empty && p.is_empty() {
            continue;
        }
        parts.push(p.to_string());
    }
    parts
}

/// Java `Character.isWhitespace` (approximation for ASCII + Unicode whitespace).
pub fn is_java_whitespace(c: char) -> bool {
    c.is_whitespace() && c != '\u{00a0}' && c != '\u{2007}' && c != '\u{202f}'
}

/// Java `String.trim()`: removes chars <= U+0020 from both ends.
pub fn java_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_works() {
        assert_eq!(split(" a, b ,,c", ',', true, true), vec!["a", "b", "c"]);
        assert_eq!(split("a,,b", ',', false, false), vec!["a", "", "b"]);
    }
}
