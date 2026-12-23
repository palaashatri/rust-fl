//! Converts text of a text area to HTML (`HtmlUtil`).

use std::fmt::Write;
use std::ops::Range;

use flatlaf::Color;

use crate::syntax::TokenRef;
use crate::text_area::RSyntaxTextArea;

/// `#rrggbb`
pub fn hex_string(c: Color) -> String {
    format!("#{:06x}", c.rgb_u32() & 0xffffff)
}

/// Escapes text. Line breaks are replaced by the given string.
pub fn escape(s: &str, new_line: &str, in_pre_block: bool) -> String {
    let mut out = String::new();
    let mut last_was_space = false;
    for c in s.chars() {
        let space = matches!(c, ' ' | '\t');
        match c {
            ' ' if last_was_space && !in_pre_block => out.push_str("&nbsp;"),
            '\t' => out.push_str(if in_pre_block { "    " } else { "&nbsp;&nbsp;&nbsp;&nbsp;" }),
            '\n' => out.push_str(new_line),
            _ => push_escaped(&mut out, c),
        }
        last_was_space = space;
    }
    out
}

fn push_escaped(out: &mut String, c: char) {
    match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '\'' => out.push_str("&#39;"),
        '"' => out.push_str("&#34;"),
        '/' => out.push_str("&#47;"),
        _ => out.push(c),
    }
}

/// Appends a line for a tooltip or a popup window.
pub(crate) fn append_line(out: &mut String, area: &RSyntaxTextArea, line: usize) {
    for k in area.token_line(line).iter() {
        append_token(out, area, &k);
    }
}

fn append_token(out: &mut String, area: &RSyntaxTextArea, k: &TokenRef) {
    let font = area.font_for_token_type(k.token_type);
    let scheme = area.syntax_scheme();
    let style = scheme.style(k.token_type);
    let tags = [(font.is_bold(), "b"), (font.is_italic(), "em"), (style.underline || k.hyperlink, "u")];
    for (_, tag) in tags.iter().filter(|t| t.0) {
        let _ = write!(out, "<{tag}>");
    }
    let _ = write!(out, "<font face=\"{}\"", font.family());
    if !k.is_whitespace() {
        let _ = write!(out, " color=\"{}\"", style.foreground.map_or("black".into(), hex_string));
    }
    out.push('>');
    let mut last_was_space = false;
    for c in k.text() {
        match c {
            ' ' if last_was_space => out.push_str("&nbsp;"),
            '\t' => out.push_str(&"&nbsp;".repeat(area.tab_size())),
            _ => push_escaped(out, *c),
        }
        last_was_space = *c == ' ';
    }
    out.push_str("</font>");
    for (_, tag) in tags.iter().rev().filter(|t| t.0) {
        let _ = write!(out, "</{tag}>");
    }
}

/// A part of the text with colors and fonts as `<pre>` element.
pub fn text_as_html(area: &RSyntaxTextArea, range: Range<usize>) -> String {
    let mut out = format!("<pre style=\"font-family: '{}', courier;", area.font_or_default().family());
    if let Some(bg) = area.background() {
        let _ = write!(out, " background: {}", hex_string(bg));
    }
    out.push_str("\">");
    for l in area.line_of_offset(range.start)..=area.line_of_offset(range.end) {
        let line = area.token_line(l);
        if l > area.line_of_offset(range.start) {
            out.push_str("<br>");
        }
        for k in line.iter().filter(|k| k.offset() < range.end && k.end_offset() > range.start) {
            let font = area.font_for_token_type(k.token_type);
            let (from, to) = (range.start.max(k.offset()) - k.offset(), range.end.min(k.end_offset()) - k.offset());
            let text: String = k.text()[from..to].iter().collect();
            let bold = if font.is_bold() { "font-weight: bold;" } else { "" };
            let italic = if font.is_italic() { "font-style: italic;" } else { "" };
            let _ = write!(out, "<span style=\"{bold}{italic}color: {};\">{}</span>", hex_string(area.foreground_for_token(&k)), escape(&text, "\n", true));
        }
    }
    out.push_str("</pre>");
    out
}
