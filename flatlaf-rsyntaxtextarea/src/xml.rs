//! Helper functions for XML files.

use flatlaf::Font;
use roxmltree::{Document, Node, ParsingOptions};

pub fn parse(text: &str) -> Result<Document<'_>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    Document::parse_with_options(text, ParsingOptions { allow_dtd: true, ..Default::default() }).map_err(|e| e.to_string())
}

/// `Boolean.parseBoolean`
pub fn is_true(s: Option<&str>) -> bool {
    s.is_some_and(|s| s.eq_ignore_ascii_case("true"))
}

/// Font style from the attributes `bold` and `italic`; `None` if there is none of them.
pub fn font_style(e: &Node) -> Option<i32> {
    let (bold, italic) = (e.attribute("bold"), e.attribute("italic"));
    let style = |s, style| if is_true(s) { style } else { Font::PLAIN };
    (bold.is_some() || italic.is_some()).then(|| style(bold, Font::BOLD) | style(italic, Font::ITALIC))
}

pub fn escape(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => r += "&amp;",
            '<' => r += "&lt;",
            '>' => r += "&gt;",
            '"' => r += "&quot;",
            c => r.push(c),
        }
    }
    r
}

/// Parses a document; errors have an index of a line.
pub fn parse_with_position(text: &str) -> Result<(), (String, usize)> {
    Document::parse_with_options(text, ParsingOptions { allow_dtd: true, ..Default::default() }).map(|_| ()).map_err(|e| (e.to_string(), (e.pos().row as usize).max(1) - 1))
}
