//! HTML text in labels, buttons, menu items, tool tips, etc.
//! (replaces `javax.swing.plaf.basic.BasicHTML` and `com.formdev.flatlaf.ui.FlatHTML`).
//!
//! Texts that start with `<html>` are rendered with a small HTML/CSS engine that
//! supports the commonly used part of what Swing supports: text styles, fonts,
//! colors, headings, paragraphs, lists, tables, rules, images, line wrapping, inline
//! styles and `<style>` rules.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::graphics::text::{is_complex_char, Bidi};
use crate::graphics::{FontMetrics, Graphics2D, Image};
use crate::ui::component::Component;
use crate::ui_manager;
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Rectangle};

/// Whether the text is HTML (`BasicHTML.isHTMLString()`).
pub fn is_html(s: &str) -> bool {
    s.get(..6).is_some_and(|p| p.eq_ignore_ascii_case("<html>"))
}

//---- document tree --------------------------------------------------------

#[derive(Debug)]
pub enum Node {
    Text(String),
    Element(Element),
}

#[derive(Debug, Default)]
pub struct Element {
    /// name in lower case
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Element {
    /// Value of the attribute with the given name in lower case.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

const VOID_TAGS: &[&str] = &["br", "hr", "img", "input", "meta", "link", "base", "col", "area"];
const BLOCK_TAGS: &[&str] = &[
    "html", "body", "p", "div", "center", "h1", "h2", "h3", "h4", "h5", "h6", "ul", "ol", "li", "dir", "menu", "dl", "dt", "dd", "table", "tr", "td", "th", "tbody", "thead", "tfoot", "caption",
    "blockquote", "pre", "hr", "address", "form",
];

/// Replaces characters that have a special meaning in HTML.
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Converts HTML to plain text.
pub fn to_text(html: &str) -> String {
    fn add(e: &Element, pre: bool, out: &mut String) {
        for n in &e.children {
            match n {
                Node::Text(t) if pre => out.push_str(t),
                Node::Text(t) => {
                    for (i, word) in t.split(|c: char| c.is_ascii_whitespace()).enumerate() {
                        if i > 0 && !out.is_empty() && !out.ends_with(['\n', ' ']) {
                            out.push(' ');
                        }
                        out.push_str(word);
                    }
                }
                Node::Element(c) if matches!(c.tag.as_str(), "head" | "style" | "script") => {}
                Node::Element(c) if c.tag == "br" => out.push('\n'),
                Node::Element(c) => {
                    let block = is_block(&c.tag) || matches!(c.tag.as_str(), "li" | "tr" | "pre");
                    let new_line = |out: &mut String| {
                        let len = out.trim_end_matches(' ').len();
                        out.truncate(len);
                        if block && !out.is_empty() && !out.ends_with('\n') {
                            out.push('\n');
                        }
                    };
                    if block {
                        new_line(out);
                    } else if matches!(c.tag.as_str(), "td" | "th") && !out.is_empty() && !out.ends_with('\n') {
                        out.push('\t');
                    }
                    add(c, pre || c.tag == "pre", out);
                    if block {
                        new_line(out);
                    }
                }
            }
        }
    }
    let mut out = String::new();
    add(&parse(html), false, &mut out);
    out.trim_end().to_string()
}

fn is_block(tag: &str) -> bool {
    BLOCK_TAGS.contains(&tag)
}

/// Elements that end when the given element starts, and elements that limit the search.
fn implied_end(tag: &str) -> (&'static [&'static str], &'static [&'static str]) {
    match tag {
        "li" => (&["li", "p"], &["ul", "ol", "dir", "menu"]),
        "dt" | "dd" => (&["dt", "dd", "p"], &["dl"]),
        "td" | "th" => (&["td", "th", "p"], &["tr", "table"]),
        "tr" => (&["tr", "td", "th", "p"], &["table"]),
        "tbody" | "thead" | "tfoot" => (&["tbody", "thead", "tfoot", "tr", "td", "th", "p"], &["table"]),
        t if is_block(t) => (&["p"], &["td", "th", "li", "table", "div"]),
        _ => (&[], &[]),
    }
}

pub fn parse(html: &str) -> Element {
    let mut stack = vec![Element { tag: "root".into(), ..Default::default() }];
    fn close(stack: &mut Vec<Element>, len: usize) {
        while stack.len() > len.max(1) {
            let e = stack.pop().unwrap();
            stack.last_mut().unwrap().children.push(Node::Element(e));
        }
    }
    let mut rest = html;
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            stack.last_mut().unwrap().children.push(Node::Text(unescape(rest)));
            break;
        };
        if lt > 0 {
            stack.last_mut().unwrap().children.push(Node::Text(unescape(&rest[..lt])));
            rest = &rest[lt..];
        }
        if let Some(r) = rest.strip_prefix("<!--") {
            rest = r.find("-->").map_or("", |i| &r[i + 3..]);
            continue;
        }
        let Some(first) = rest[1..].chars().next().filter(|c| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?')) else {
            // not a tag
            stack.last_mut().unwrap().children.push(Node::Text("<".into()));
            rest = &rest[1..];
            continue;
        };
        let end = tag_end(rest);
        let inner = &rest[1..end];
        rest = rest.get(end + 1..).unwrap_or("");
        match first {
            '!' | '?' => {}
            '/' => {
                let tag = inner[1..].trim().to_ascii_lowercase();
                if let Some(i) = stack.iter().rposition(|e| e.tag == tag).filter(|i| *i > 0) {
                    close(&mut stack, i);
                }
            }
            _ => {
                let mut e = parse_tag(inner);
                let (ends, limits) = implied_end(&e.tag);
                let limit = stack.iter().rposition(|s| limits.contains(&s.tag.as_str())).map_or(1, |i| i + 1);
                if let Some(i) = stack.iter().skip(limit).position(|s| ends.contains(&s.tag.as_str())) {
                    close(&mut stack, limit + i);
                }
                if e.tag == "style" || e.tag == "script" || e.tag == "title" {
                    // raw text
                    let close_tag = format!("</{}", e.tag);
                    let i = rest.to_ascii_lowercase().find(&close_tag).unwrap_or(rest.len());
                    e.children.push(Node::Text(rest[..i].to_string()));
                    rest = &rest[i..];
                    rest = rest.find('>').map_or("", |i| &rest[i + 1..]);
                    stack.last_mut().unwrap().children.push(Node::Element(e));
                } else if VOID_TAGS.contains(&e.tag.as_str()) || inner.ends_with('/') {
                    stack.last_mut().unwrap().children.push(Node::Element(e));
                } else {
                    stack.push(e);
                }
            }
        }
    }
    close(&mut stack, 1);
    stack.pop().unwrap()
}

/// Index of `>` (ignoring quoted attribute values).
fn tag_end(s: &str) -> usize {
    let mut quote = None;
    for (i, c) in s.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return i,
            _ => {}
        }
    }
    s.find('>').unwrap_or(s.len())
}

fn parse_tag(s: &str) -> Element {
    let s = s.trim().trim_end_matches('/');
    let name_end = s.find(|c: char| c.is_whitespace()).unwrap_or(s.len());
    let mut e = Element { tag: s[..name_end].to_ascii_lowercase(), ..Default::default() };
    let mut rest = s[name_end..].trim_start();
    while !rest.is_empty() {
        let i = rest.find(|c: char| c.is_whitespace() || c == '=').unwrap_or(rest.len());
        let name = rest[..i].to_ascii_lowercase();
        rest = rest[i..].trim_start();
        let mut value = String::new();
        if let Some(r) = rest.strip_prefix('=') {
            let r = r.trim_start();
            let (v, r) = match r.chars().next() {
                Some(q @ ('"' | '\'')) => r[1..].split_once(q).unwrap_or((&r[1..], "")),
                _ => r.split_at(r.find(char::is_whitespace).unwrap_or(r.len())),
            };
            value = unescape(v);
            rest = r.trim_start();
        } else if i == 0 {
            break;
        }
        e.attrs.push((name, value));
    }
    e
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let len = rest[1..].find(|c: char| !c.is_ascii_alphanumeric() && c != '#').map_or(rest.len(), |l| l + 1);
        let name = &rest[1..len];
        let c = match name.strip_prefix('#') {
            Some(n) => match n.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok(),
                None => n.parse().ok(),
            }
            .and_then(char::from_u32),
            None => entity(name),
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &rest[len..];
                rest = rest.strip_prefix(';').unwrap_or(rest);
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<char> {
    Some(match name {
        "lt" => '<',
        "gt" => '>',
        "amp" => '&',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        "copy" => '©',
        "reg" => '®',
        "trade" => '™',
        "deg" => '°',
        "plusmn" => '±',
        "times" => '×',
        "divide" => '÷',
        "middot" => '·',
        "bull" => '•',
        "hellip" => '…',
        "ndash" => '–',
        "mdash" => '—',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "laquo" => '«',
        "raquo" => '»',
        "euro" => '€',
        "pound" => '£',
        "yen" => '¥',
        "cent" => '¢',
        "sect" => '§',
        "para" => '¶',
        "larr" => '←',
        "uarr" => '↑',
        "rarr" => '→',
        "darr" => '↓',
        "harr" => '↔',
        "auml" => 'ä',
        "ouml" => 'ö',
        "uuml" => 'ü',
        "Auml" => 'Ä',
        "Ouml" => 'Ö',
        "Uuml" => 'Ü',
        "szlig" => 'ß',
        "eacute" => 'é',
        "egrave" => 'è',
        "agrave" => 'à',
        "ccedil" => 'ç',
        "ntilde" => 'ñ',
        "micro" => 'µ',
        "frac12" => '½',
        "frac14" => '¼',
        "frac34" => '¾',
        "sup2" => '²',
        "sup3" => '³',
        "infin" => '∞',
        "ne" => '≠',
        "le" => '≤',
        "ge" => '≥',
        "alpha" => 'α',
        "beta" => 'β',
        "gamma" => 'γ',
        "pi" => 'π',
        "Sigma" | "sum" => 'Σ',
        "Omega" => 'Ω',
        _ => return None,
    })
}

//---- style sheet ----------------------------------------------------------

/// `tag.class#id`
#[derive(Debug, Default, PartialEq)]
struct Simple {
    tag: Option<String>,
    class: Option<String>,
    id: Option<String>,
}

#[derive(Debug)]
struct Rule {
    /// descendant selectors; the last one matches the element
    selector: Vec<Simple>,
    specificity: usize,
    declarations: Vec<(String, String)>,
}

/// Default styles used by Swing for HTML text in components.
/// Additional style of editor panes (removed for HTML text in labels, etc).
const DOCUMENT_CSS: &str = "p { margin-top: 15 }";

const DEFAULT_CSS: &str = "
    b, strong, th { font-weight: bold }
    i, em, cite, dfn, address { font-style: italic }
    var { font-weight: bold; font-style: italic }
    u, a { text-decoration: underline }
    s, strike { text-decoration: line-through }
    big { font-size: x-large }
    small { font-size: x-small }
    code, kbd, samp { font-size: small; font-family: Monospaced }
    tt, pre { font-family: Monospaced }
    h1 { font-size: x-large } h2 { font-size: large } h3 { font-size: medium }
    h4 { font-size: small } h5 { font-size: x-small } h6 { font-size: xx-small }
    h1, h2, h3, h4, h5, h6 { font-weight: bold; margin-top: 10; margin-bottom: 10 }
    center, caption, th { text-align: center }
    tr { text-align: left }
    nobr, pre { white-space: nowrap }
    sub { vertical-align: sub } sup { vertical-align: sup }
    blockquote { margin: 5 35 5 35 }
    pre { margin-top: 5; margin-bottom: 5 }
    dir, menu { margin-top: 10; margin-bottom: 10; margin-leading: 40 }
    dl { margin-top: 10; margin-bottom: 10 }
    dd { margin-leading: 40 }
    ul { margin-top: 10; margin-bottom: 10; margin-leading: 50; list-style-type: disc }
    ol { margin-top: 10; margin-bottom: 10; margin-leading: 50; list-style-type: decimal }
    ul li ul { list-style-type: circle; margin-leading: 25 }
    ul li ul li ul { list-style-type: square; margin-leading: 25 }
";

fn parse_css(css: &str, rules: &mut Vec<Rule>) {
    let mut css = css.replace("<!--", "").replace("-->", "");
    while let Some(a) = css.find("/*") {
        let b = css[a..].find("*/").map_or(css.len(), |b| a + b + 2);
        css.replace_range(a..b, "");
    }
    let mut rest = css.as_str();
    while let Some(open) = rest.find('{') {
        let close = rest[open..].find('}').map_or(rest.len(), |c| open + c);
        let declarations = parse_declarations(&rest[open + 1..close]);
        for sel in rest[..open].split(',') {
            let selector: Vec<Simple> = sel.split_whitespace().map(parse_simple).collect();
            if selector.is_empty() {
                continue;
            }
            let specificity = selector.iter().map(|s| s.tag.is_some() as usize + s.class.is_some() as usize * 10 + s.id.is_some() as usize * 100).sum();
            rules.push(Rule { selector, specificity, declarations: declarations.clone() });
        }
        rest = rest.get(close + 1..).unwrap_or("");
    }
}

fn parse_simple(s: &str) -> Simple {
    let mut r = Simple::default();
    let mut start = 0;
    let mut kind = ' ';
    let mut put = |kind: char, v: &str| {
        let v = v.split(':').next().unwrap_or("").to_string();
        if !v.is_empty() && v != "*" {
            match kind {
                '.' => r.class = Some(v),
                '#' => r.id = Some(v),
                _ => r.tag = Some(v.to_ascii_lowercase()),
            }
        }
    };
    for (i, c) in s.char_indices().filter(|(_, c)| matches!(c, '.' | '#')) {
        put(kind, &s[start..i]);
        kind = c;
        start = i + 1;
    }
    put(kind, &s[start..]);
    r
}

fn parse_declarations(s: &str) -> Vec<(String, String)> {
    s.split(';')
        .filter_map(|d| d.split_once(':'))
        .map(|(n, v)| (n.trim().to_ascii_lowercase(), v.trim().trim_end_matches("!important").trim().to_string()))
        .filter(|(n, v)| !n.is_empty() && !v.is_empty())
        .collect()
}

impl Simple {
    fn matches(&self, e: &Element) -> bool {
        self.tag.as_ref().is_none_or(|t| *t == e.tag)
            && self.class.as_ref().is_none_or(|c| e.attr("class").is_some_and(|a| a.split_whitespace().any(|x| x == c)))
            && self.id.as_ref().is_none_or(|i| e.attr("id") == Some(i))
    }
}

//---- computed styles ------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum Align {
    /// left or right, depending on component orientation
    #[default]
    Leading,
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum VAlign {
    #[default]
    Baseline,
    Sub,
    Sup,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum ListStyle {
    None,
    #[default]
    Disc,
    Circle,
    Square,
    Decimal,
    LowerAlpha,
    UpperAlpha,
    LowerRoman,
    UpperRoman,
}

/// Inherited properties.
#[derive(Clone, Debug, PartialEq)]
struct Style {
    family: String,
    size: i32,
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    /// `None` for the foreground of the component
    color: Option<Color>,
    /// background of inline text
    background: Option<Color>,
    align: Align,
    valign: VAlign,
    nowrap: bool,
    preformatted: bool,
    list_style: ListStyle,
    /// address if the text belongs to a link
    link: Option<Rc<str>>,
    /// anchors at the start of the text
    anchors: Option<Rc<[String]>>,
}

#[derive(Clone, Copy, Debug)]
enum Length {
    Px(f32),
    Percent(f32),
}

/// Properties of blocks. Order of sides: top, right, bottom, left.
#[derive(Clone, Debug, Default)]
struct BoxStyle {
    margin: [f32; 4],
    padding: [f32; 4],
    border: [f32; 4],
    border_color: Option<Color>,
    border_solid: bool,
    background: Option<Color>,
    width: Option<Length>,
    height: Option<f32>,
}

impl BoxStyle {
    fn inset(&self, side: usize) -> f32 {
        self.margin[side] + self.border[side] + self.padding[side]
    }
}

const SIZE_KEYWORDS: [&str; 7] = ["xx-small", "x-small", "small", "medium", "large", "x-large", "xx-large"];
const SIZES: [i32; 7] = [8, 10, 12, 14, 18, 24, 36];

struct Context {
    rules: Vec<Rule>,
    /// font sizes for `<font size>` and keywords (index 3 is the normal size)
    sizes: [i32; 7],
    ltr: bool,
    /// anchors before the next text
    anchors: RefCell<Vec<String>>,
}

/// Lengths in Swing: `1px` is `1.3pt`, and points are pixels.
fn parse_length(v: &str, font_size: i32) -> Option<f32> {
    let v = v.trim();
    let i = v.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))).unwrap_or(v.len());
    let n: f32 = v[..i].parse().ok()?;
    Some(match v[i..].trim() {
        "px" => n * 1.3,
        "em" => n * font_size as f32,
        "ex" => n * font_size as f32 / 2.0,
        "in" => n * 72.0,
        "cm" => n * 28.3464,
        "mm" => n * 2.83464,
        "pc" => n * 12.0,
        _ => n,
    })
}

fn parse_size(v: &str) -> Option<Length> {
    match v.trim().strip_suffix('%') {
        Some(p) => p.trim().parse().ok().map(|p: f32| Length::Percent(p / 100.0)),
        None => parse_length(v, 0).map(Length::Px),
    }
}

/// Parses `#rrggbb`, `#rgb`, `rgb(r,g,b)` and color names.
/// Parses an HTML color: a name, or hexadecimal or `rgb()` code.
pub fn parse_color(v: &str) -> Option<Color> {
    let v = v.trim().to_ascii_lowercase();
    let hex = |h: &str| match h.len() {
        3 => u32::from_str_radix(&h.chars().flat_map(|c| [c, c]).collect::<String>(), 16).ok(),
        6 => u32::from_str_radix(h, 16).ok(),
        _ => None,
    };
    let rgb = match v.as_str() {
        "black" => 0x000000,
        "silver" => 0xc0c0c0,
        "gray" | "grey" => 0x808080,
        "white" => 0xffffff,
        "maroon" => 0x800000,
        "red" => 0xff0000,
        "purple" => 0x800080,
        "fuchsia" | "magenta" => 0xff00ff,
        "green" => 0x008000,
        "lime" => 0x00ff00,
        "olive" => 0x808000,
        "yellow" => 0xffff00,
        "navy" => 0x000080,
        "blue" => 0x0000ff,
        "teal" => 0x008080,
        "aqua" | "cyan" => 0x00ffff,
        "orange" => 0xffa500,
        _ => {
            if let Some(h) = v.strip_prefix('#') {
                hex(h)?
            } else if let Some(a) = v.strip_prefix("rgb(").and_then(|a| a.strip_suffix(')')) {
                let mut n = a.split(',').map(|p| match p.trim().strip_suffix('%') {
                    Some(p) => p.trim().parse::<f32>().map(|p| (p * 2.55).round() as u32),
                    None => p.trim().parse::<f32>().map(|p| p as u32),
                });
                let mut next = || n.next()?.ok().map(|v| v.min(255));
                next()? << 16 | next()? << 8 | next()?
            } else {
                hex(&v)?
            }
        }
    };
    Some(Color::from_rgb_u32(rgb))
}

fn parse_align(v: &str) -> Option<Align> {
    Some(match v.to_ascii_lowercase().as_str() {
        "left" => Align::Left,
        "center" | "middle" => Align::Center,
        "right" => Align::Right,
        _ => return None,
    })
}

fn parse_list_style(v: &str) -> Option<ListStyle> {
    Some(match v {
        "a" | "lower-alpha" => ListStyle::LowerAlpha,
        "A" | "upper-alpha" => ListStyle::UpperAlpha,
        "i" | "lower-roman" => ListStyle::LowerRoman,
        "I" | "upper-roman" => ListStyle::UpperRoman,
        "1" => ListStyle::Decimal,
        v => match v.to_ascii_lowercase().as_str() {
            "none" => ListStyle::None,
            "disc" => ListStyle::Disc,
            "circle" => ListStyle::Circle,
            "square" => ListStyle::Square,
            "decimal" => ListStyle::Decimal,
            _ => return None,
        },
    })
}

impl Context {
    fn font_size(&self, v: &str, parent: i32) -> Option<i32> {
        let v = v.trim().to_ascii_lowercase();
        if let Some(i) = SIZE_KEYWORDS.iter().position(|k| *k == v) {
            return Some(self.sizes[i]);
        }
        match v.as_str() {
            "larger" => return Some(self.relative_size(parent, 1)),
            "smaller" => return Some(self.relative_size(parent, -1)),
            _ => {}
        }
        if let Some(p) = v.strip_suffix('%') {
            return p.trim().parse::<f32>().ok().map(|p| (parent as f32 * p / 100.0).round() as i32);
        }
        parse_length(&v, parent).filter(|s| *s > 0.0).map(|s| s.round() as i32)
    }

    fn relative_size(&self, size: i32, diff: i32) -> i32 {
        let i = self.sizes.iter().position(|s| size <= *s).unwrap_or(6) as i32;
        self.sizes[(i + diff).clamp(0, 6) as usize]
    }

    /// Computes the styles of an element. `path` contains the ancestors.
    fn compute(&self, path: &[&Element], e: &Element, parent: &Style) -> (Style, BoxStyle) {
        let mut s = parent.clone();
        let mut b = BoxStyle::default();
        self.anchors.borrow_mut().extend(e.attr("id").into_iter().chain(e.attr("name").filter(|_| e.tag == "a")).map(Into::into));
        if is_block(&e.tag) {
            s.background = None;
        }
        if e.tag == "pre" {
            s.preformatted = true;
        }

        // attributes are weaker than style sheets, but stronger than default styles
        let default = |r: &&Rule| r.specificity >= 1000;
        let mut matching: Vec<&Rule> = self.rules.iter().filter(|r| Self::matches(r, path, e)).collect();
        matching.sort_by_key(|r| if default(r) { r.specificity - 1000 } else { r.specificity + 1000 });
        for r in matching.iter().filter(|r| default(r)) {
            for (n, v) in &r.declarations {
                self.apply(n, v, &mut s, &mut b, parent);
            }
        }
        if e.tag == "a" || e.tag == "address" {
            s.color = ui_manager::get_color("Component.linkColor").or(Some(Color::from_rgb_u32(0x0000ff)));
            s.link = e.attr("href").map(Into::into).or(s.link);
        }
        self.apply_attributes(e, &mut s, &mut b);
        for r in matching.iter().filter(|r| !default(r)) {
            for (n, v) in &r.declarations {
                self.apply(n, v, &mut s, &mut b, parent);
            }
        }
        if let Some(st) = e.attr("style") {
            for (n, v) in parse_declarations(st) {
                self.apply(&n, &v, &mut s, &mut b, parent);
            }
        }
        b.border = b.border.map(f32::floor);
        if !is_block(&e.tag) {
            // background of inline elements
            s.background = b.background.take().or(s.background);
        }
        (s, b)
    }

    fn matches(r: &Rule, path: &[&Element], e: &Element) -> bool {
        let (last, ancestors) = r.selector.split_last().unwrap();
        if !last.matches(e) {
            return false;
        }
        let mut path = path.iter().rev();
        ancestors.iter().rev().all(|a| path.any(|p| a.matches(p)))
    }

    fn apply_attributes(&self, e: &Element, s: &mut Style, b: &mut BoxStyle) {
        for (n, v) in &e.attrs {
            match (e.tag.as_str(), n.as_str()) {
                ("body", "text") | (_, "color") => s.color = parse_color(v).or(s.color),
                (_, "face") => s.family = font_family(v).unwrap_or_else(|| s.family.clone()),
                ("font", "size") => {
                    let v = v.trim();
                    if let Ok(n) = v.trim_start_matches('+').parse::<i32>() {
                        let i = if v.starts_with(['+', '-']) { 4 + n } else { n };
                        s.size = self.sizes[(i - 1).clamp(0, 6) as usize];
                    }
                }
                ("table", "align") => {}
                (_, "align") => s.align = parse_align(v).unwrap_or(s.align),
                (_, "bgcolor") => b.background = parse_color(v),
                (_, "nowrap") => s.nowrap = true,
                ("ul" | "ol" | "li", "type") => s.list_style = parse_list_style(v).unwrap_or(s.list_style),
                ("img" | "hr", _) => {}
                (t, "width") if is_block(t) => b.width = parse_size(v),
                (t, "height") if is_block(t) => b.height = parse_length(v, s.size),
                _ => {}
            }
        }
    }

    fn apply(&self, name: &str, v: &str, s: &mut Style, b: &mut BoxStyle, parent: &Style) {
        let lower = v.to_ascii_lowercase();
        let len = |v: &str| parse_length(v, parent.size);
        let sides = |v: &str| -> Option<[f32; 4]> {
            let p: Vec<f32> = v.split_whitespace().filter_map(len).collect();
            Some(match p[..] {
                [a] => [a; 4],
                [a, b] => [a, b, a, b],
                [a, b, c] => [a, b, c, b],
                [a, b, c, d] => [a, b, c, d],
                _ => return None,
            })
        };
        let side = |n: &str| ["top", "right", "bottom", "left"].iter().position(|s| *s == n);
        match name {
            "color" => s.color = parse_color(v).or(s.color),
            "background" | "background-color" => b.background = v.split_whitespace().find_map(parse_color).or(b.background),
            "font-size" => s.size = self.font_size(v, parent.size).unwrap_or(s.size),
            "font-weight" => s.bold = lower.starts_with("bold") || lower.parse::<i32>().is_ok_and(|w| w > 400),
            "font-style" => s.italic = lower == "italic" || lower == "oblique",
            "font-family" => s.family = font_family(v).unwrap_or_else(|| s.family.clone()),
            "font" => {
                // e.g. "italic bold 12pt Arial, sans-serif"
                let mut rest = v;
                loop {
                    let (word, r) = rest.trim_start().split_once(char::is_whitespace).unwrap_or((rest.trim(), ""));
                    let w = word.to_ascii_lowercase();
                    match w.as_str() {
                        "" => break,
                        "bold" => s.bold = true,
                        "italic" | "oblique" => s.italic = true,
                        "normal" => {}
                        _ => {
                            let size = w.split('/').next().unwrap_or("");
                            s.size = self.font_size(size, parent.size).unwrap_or(s.size);
                            s.family = font_family(r).unwrap_or_else(|| s.family.clone());
                            break;
                        }
                    }
                    rest = r;
                }
            }
            "text-decoration" => {
                if lower.contains("none") {
                    (s.underline, s.strike) = (false, false);
                }
                s.underline |= lower.contains("underline");
                s.strike |= lower.contains("line-through");
            }
            "text-align" => s.align = parse_align(v).unwrap_or(s.align),
            "vertical-align" => {
                s.valign = match lower.as_str() {
                    "sub" => VAlign::Sub,
                    "sup" | "super" => VAlign::Sup,
                    _ => VAlign::Baseline,
                }
            }
            "white-space" => {
                s.nowrap = lower == "nowrap" || lower == "pre";
                s.preformatted |= lower == "pre";
            }
            "list-style-type" | "list-style" => s.list_style = parse_list_style(v).unwrap_or(s.list_style),
            "width" => b.width = parse_size(v),
            "height" => b.height = len(v),
            "margin" => b.margin = sides(v).unwrap_or(b.margin),
            "margin-leading" => b.margin[if self.ltr { 3 } else { 1 }] = len(v).unwrap_or(0.0),
            "padding" => b.padding = sides(v).unwrap_or(b.padding),
            "border" | "border-width" => {
                for w in v.split_whitespace() {
                    if let Some(w) = len(w) {
                        b.border = [w; 4];
                    } else if let Some(c) = parse_color(w) {
                        b.border_color = Some(c);
                    } else if w == "solid" {
                        b.border_solid = true;
                    } else if w == "none" {
                        b.border = [0.0; 4];
                    }
                }
            }
            "border-color" => b.border_color = parse_color(v),
            "border-style" => b.border_solid = lower == "solid",
            _ => {
                let mut p = name.split('-');
                match (p.next(), p.next().and_then(side), p.next()) {
                    (Some("margin"), Some(i), None) => b.margin[i] = len(v).unwrap_or(b.margin[i]),
                    (Some("padding"), Some(i), None) => b.padding[i] = len(v).unwrap_or(b.padding[i]),
                    (Some("border"), Some(i), None | Some("width")) => {
                        for w in v.split_whitespace() {
                            if let Some(w) = len(w) {
                                b.border[i] = w;
                            } else if let Some(c) = parse_color(w) {
                                b.border_color = Some(c);
                            } else if w == "solid" {
                                b.border_solid = true;
                            }
                        }
                    }
                    (Some("border"), Some(_), Some("color")) => b.border_color = parse_color(v),
                    _ => {}
                }
            }
        }
    }
}

/// First available font family.
fn font_family(v: &str) -> Option<String> {
    v.split(',').map(|f| f.trim().trim_matches(['"', '\''])).find_map(|f| match f.to_ascii_lowercase().as_str() {
        "" => None,
        "sans-serif" | "sansserif" => Some(Font::SANS_SERIF.to_string()),
        "serif" => Some("Serif".to_string()),
        "monospace" | "monospaced" => Some("Monospaced".to_string()),
        _ => crate::fonts::family_exists(f).then(|| f.to_string()),
    })
}

//---- boxes ----------------------------------------------------------------

#[derive(Debug)]
enum Run {
    Text(String, Rc<Style>),
    Break(Rc<Style>),
    Image(Option<Image>, i32, i32, Rc<Style>),
}

#[derive(Debug)]
enum Content {
    /// lines of text
    Paragraph(Vec<Run>, Align, bool),
    /// stacked blocks
    Blocks(Vec<Block>),
    /// list with the number of the first item
    List(Vec<(Block, ListStyle, i32)>, Rc<Style>),
    Table(Table),
    Rule { size: i32, shade: bool },
}

#[derive(Debug)]
struct Block {
    b: BoxStyle,
    content: Content,
}

#[derive(Debug)]
struct Cell {
    block: Block,
    row: usize,
    column: usize,
    rows: usize,
    columns: usize,
    /// vertical alignment: 0 for top, 1 for bottom
    align: f32,
}

#[derive(Debug, Default)]
struct Table {
    cells: Vec<Cell>,
    rows: usize,
    columns: usize,
    spacing: f32,
    row_backgrounds: Vec<Option<Color>>,
    align: Align,
}

/// Collects inline content of a paragraph.
struct Inline {
    runs: Vec<Run>,
    align: Option<Align>,
    nowrap: bool,
}

struct Builder<'a> {
    ctx: &'a Context,
}

impl Builder<'_> {
    fn build<'e>(&self, e: &'e Element, path: &mut Vec<&'e Element>, s: &Style, mut b: BoxStyle) -> Block {
        let content = match e.tag.as_str() {
            "table" => {
                let border = e.attr("border").map(|b| parse_length(b, 0).unwrap_or(1.0)).unwrap_or(0.0);
                if border > 0.0 && b.border == [0.0; 4] {
                    b.border = [border; 4];
                    b.padding = b.padding.map(|p| p + 1.0);
                }
                Content::Table(self.table(e, path, s))
            }
            "ul" | "ol" | "dir" | "menu" => {
                let mut number: i32 = e.attr("start").and_then(|s| s.parse().ok()).unwrap_or(1);
                let mut items = Vec::new();
                path.push(e);
                for c in elements(e) {
                    let (cs, cb) = self.ctx.compute(path, c, s);
                    let style = if c.tag == "li" { cs.list_style } else { ListStyle::None };
                    let block = self.build(c, path, &cs, cb);
                    if let Some(n) = c.attr("value").and_then(|v| v.parse().ok()) {
                        number = n;
                    }
                    items.push((block, style, number));
                    number += (c.tag == "li") as i32;
                }
                path.pop();
                Content::List(items, Rc::new(s.clone()))
            }
            "hr" => Content::Rule {
                size: e.attr("size").and_then(|s| s.parse().ok()).unwrap_or(2),
                shade: e.attr("noshade").is_none(),
            },
            _ => {
                path.push(e);
                let blocks = self.flow(e, path, s);
                path.pop();
                Content::Blocks(blocks)
            }
        };
        Block { b, content }
    }

    /// Creates blocks and paragraphs for the content of an element.
    fn flow<'e>(&self, e: &'e Element, path: &mut Vec<&'e Element>, s: &Style) -> Vec<Block> {
        let mut blocks = Vec::new();
        let mut inline = Inline { runs: Vec::new(), align: None, nowrap: false };
        self.flow_into(e, path, s, &mut blocks, &mut inline);
        self.end_paragraph(&mut inline, &mut blocks);
        blocks
    }

    fn flow_into<'e>(&self, e: &'e Element, path: &mut Vec<&'e Element>, s: &Style, blocks: &mut Vec<Block>, inline: &mut Inline) {
        let style = Rc::new(s.clone());
        for n in &e.children {
            match n {
                Node::Text(t) => self.text(t, &style, inline),
                Node::Element(c) => match c.tag.as_str() {
                    "head" | "style" | "script" | "title" | "meta" | "link" => {}
                    "br" => {
                        inline.align.get_or_insert(s.align);
                        trim_end(&mut inline.runs);
                        inline.runs.push(Run::Break(style.clone()));
                    }
                    "img" => {
                        let image = c.attr("src").and_then(load_image);
                        let size = |a: &str| c.attr(a).and_then(|v| v.parse::<i32>().ok());
                        let (iw, ih) = image.as_ref().map_or((38, 38), |i| (i.width() as i32, i.height() as i32));
                        let (w, h) = match (size("width"), size("height")) {
                            (Some(w), Some(h)) => (w, h),
                            (Some(w), None) => (w, ih * w / iw.max(1)),
                            (None, Some(h)) => (iw * h / ih.max(1), h),
                            _ => (iw, ih),
                        };
                        inline.align.get_or_insert(s.align);
                        inline.runs.push(Run::Image(image, w, h, style.clone()));
                    }
                    tag => {
                        let (cs, cb) = self.ctx.compute(path, c, s);
                        if is_block(tag) {
                            self.end_paragraph(inline, blocks);
                            blocks.push(self.build(c, path, &cs, cb));
                        } else {
                            path.push(c);
                            self.flow_into(c, path, &cs, blocks, inline);
                            path.pop();
                        }
                    }
                },
            }
        }
    }

    /// The style with the anchors before the current text.
    fn with_anchors(&self, style: &Style) -> Option<Rc<Style>> {
        let anchors = self.ctx.anchors.take();
        (!anchors.is_empty()).then(|| Rc::new(Style { anchors: Some(anchors.into()), ..style.clone() }))
    }

    fn text(&self, t: &str, style: &Rc<Style>, inline: &mut Inline) {
        if style.preformatted {
            for (i, line) in t.replace('\r', "").split('\n').enumerate() {
                if i > 0 {
                    inline.runs.push(Run::Break(style.clone()));
                }
                if !line.is_empty() {
                    inline.runs.push(Run::Text(line.replace('\t', "        "), self.with_anchors(style).unwrap_or_else(|| style.clone())));
                }
            }
            inline.align.get_or_insert(style.align);
            inline.nowrap = true;
            return;
        }
        // collapse white space
        let mut s = String::new();
        let mut space = match inline.runs.last() {
            None | Some(Run::Break(_)) => true,
            Some(Run::Text(t, _)) => t.ends_with(' '),
            Some(Run::Image(..)) => false,
        };
        for c in t.chars() {
            let ws = matches!(c, ' ' | '\n' | '\r' | '\t');
            if !ws {
                s.push(c);
            } else if !space {
                s.push(' ');
            }
            space = ws;
        }
        if s.is_empty() {
            return;
        }
        let anchored = self.with_anchors(style);
        let style = anchored.as_ref().unwrap_or(style);
        inline.align.get_or_insert(style.align);
        inline.nowrap |= style.nowrap;
        match inline.runs.last_mut() {
            Some(Run::Text(t, st)) if st == style => t.push_str(&s),
            _ => inline.runs.push(Run::Text(s, style.clone())),
        }
    }

    fn end_paragraph(&self, inline: &mut Inline, blocks: &mut Vec<Block>) {
        let mut runs = std::mem::take(&mut inline.runs);
        let nowrap = std::mem::take(&mut inline.nowrap);
        if !nowrap {
            trim_end(&mut runs);
        }
        let align = inline.align.take().unwrap_or_default();
        if !runs.is_empty() {
            blocks.push(Block { b: BoxStyle::default(), content: Content::Paragraph(runs, align, nowrap) });
        }
    }

    fn table<'e>(&self, e: &'e Element, path: &mut Vec<&'e Element>, s: &Style) -> Table {
        let num = |e: &Element, a: &str| e.attr(a).and_then(|v| parse_length(v, 0));
        let border = e.attr("border").map(|b| parse_length(b, 0).unwrap_or(1.0)).unwrap_or(0.0);
        let padding = num(e, "cellpadding");
        let mut t = Table { spacing: num(e, "cellspacing").unwrap_or(2.0), align: e.attr("align").and_then(parse_align).unwrap_or_default(), ..Default::default() };
        // occupied cells of rows below (because of rowspan)
        let mut occupied: Vec<(usize, usize)> = Vec::new();
        path.push(e);
        let mut rows: Vec<(&'e Element, Option<&'e Element>)> = Vec::new();
        for c in elements(e) {
            match c.tag.as_str() {
                "tr" => rows.push((c, None)),
                "tbody" | "thead" | "tfoot" => rows.extend(elements(c).filter(|r| r.tag == "tr").map(|r| (r, Some(c)))),
                _ => {}
            }
        }
        for (r, group) in rows {
            path.extend(group);
            let (rs, rb) = self.ctx.compute(path, r, s);
            path.push(r);
            let row = t.rows;
            let mut column = 0;
            for c in elements(r).filter(|c| c.tag == "td" || c.tag == "th") {
                while occupied.contains(&(row, column)) {
                    column += 1;
                }
                let span = |a: &str| c.attr(a).and_then(|v| v.parse().ok()).unwrap_or(1).clamp(1, 1000);
                let (rows, columns) = (span("rowspan"), span("colspan"));
                let (cs, mut cb) = self.ctx.compute(path, c, &rs);
                for p in cb.padding.iter_mut().filter(|p| **p == 0.0) {
                    *p = padding.unwrap_or(3.0);
                }
                if border > 0.0 && cb.border == [0.0; 4] {
                    cb.border = [1.0; 4];
                }
                let valign = c.attr("valign").or(r.attr("valign")).map(|v| v.to_ascii_lowercase());
                let align = match valign.as_deref() {
                    Some("top") => 0.0,
                    Some("bottom") => 1.0,
                    _ => 0.5,
                };
                for i in 1..rows {
                    occupied.extend((0..columns).map(|j| (row + i, column + j)));
                }
                t.cells.push(Cell { block: self.build(c, path, &cs, cb), row, column, rows, columns, align });
                column += columns;
                t.columns = t.columns.max(column);
            }
            t.rows += 1;
            t.row_backgrounds.push(rb.background);
            path.truncate(path.len() - 1 - group.is_some() as usize);
        }
        path.pop();
        for c in &mut t.cells {
            c.rows = c.rows.min(t.rows - c.row);
        }
        t
    }
}

fn elements(e: &Element) -> impl Iterator<Item = &Element> {
    e.children.iter().filter_map(|n| match n {
        Node::Element(e) => Some(e),
        _ => None,
    })
}

/// Removes trailing spaces.
fn trim_end(runs: &mut Vec<Run>) {
    while let Some(Run::Text(t, _)) = runs.last_mut() {
        t.truncate(t.trim_end_matches(' ').len());
        if !t.is_empty() {
            break;
        }
        runs.pop();
    }
}

//---- images ----

thread_local! {
    static IMAGES: RefCell<HashMap<String, Image>> = RefCell::default();
    static VIEWS: RefCell<Vec<(Key, Rc<HtmlView>)>> = const { RefCell::new(Vec::new()) };
}

/// Makes an image available for `<img src="name">`.
/// Images are also loaded from PNG files (file path or `file:` URL).
pub fn register_image(name: &str, image: Image) {
    IMAGES.with(|i| i.borrow_mut().insert(name.to_string(), image));
    VIEWS.with(|v| v.borrow_mut().clear());
}

/// Returns an image that was registered with [`register_image`], or loads it from a PNG file.
pub fn load_image(src: &str) -> Option<Image> {
    IMAGES.with(|i| i.borrow().get(src).cloned()).or_else(|| Image::load_png(src.strip_prefix("file://").or_else(|| src.strip_prefix("file:")).unwrap_or(src)))
}

//---- layout ---------------------------------------------------------------

#[derive(Clone, Debug)]
enum Item {
    Text { x: i32, y: i32, width: i32, height: i32, baseline: i32, text: String, style: Rc<Style>, font: Font, rtl: Option<bool> },
    Fill(Rectangle, Color),
    /// border with width of sides; `None` color for an outset (`true`) or inset border
    Border(Rectangle, [f32; 4], Option<Color>, bool),
    Rule(Rectangle, bool),
    Marker(ListStyle, Rectangle),
    Image(Option<Image>, Rectangle),
}

/// Result of laying out a view.
#[derive(Clone, Debug, Default)]
struct Layout {
    height: i32,
    /// baseline of first line
    baseline: Option<i32>,
    items: Vec<Item>,
    /// whether the text contains chars that need shaping
    complex: bool,
}

fn style_font(s: &Style) -> Font {
    let size = if s.valign == VAlign::Baseline { s.size } else { s.size - 2 };
    Font::new(&s.family, if s.bold { Font::BOLD } else { 0 } | if s.italic { Font::ITALIC } else { 0 }, size.max(1) as f32)
}

/// Part of a line.
struct Fragment {
    /// index of run
    run: usize,
    text: String,
    width: i32,
    /// direction in bidirectional text
    rtl: Option<bool>,
}

/// Reorders a line with bidirectional text.
fn reorder_line(line: Vec<Fragment>, fms: &[FontMetrics], ltr: bool) -> Vec<Fragment> {
    let chars: Vec<char> = line.iter().flat_map(|f| if f.text.is_empty() { vec!['\u{fffc}'] } else { f.text.chars().collect() }).collect();
    let Some(bidi) = Bidi::new(&chars, Some(!ltr)) else { return line };
    let mut v = Vec::new();
    for run in bidi.visual_runs(0..chars.len()) {
        let mut parts = Vec::new();
        let mut start = 0;
        for f in &line {
            let end = start + f.text.chars().count().max(1);
            let (a, b) = (start.max(run.start), end.min(run.end));
            if a < b {
                let text: String = if f.text.is_empty() { String::new() } else { chars[a..b].iter().collect() };
                let width = if (a, b) == (start, end) { f.width } else { fms[f.run].string_width_f(&text) as i32 };
                parts.push(Fragment { run: f.run, text, width, rtl: Some(run.rtl) });
            }
            start = end;
        }
        if run.rtl {
            parts.reverse();
        }
        v.extend(parts);
    }
    v
}

/// Splits text at positions where lines may be broken.
fn words(t: &str) -> Vec<&str> {
    let mut v = Vec::new();
    let mut start = 0;
    let mut prev = '\0';
    for (i, c) in t.char_indices() {
        if i > start && ((prev == ' ' && c != ' ') || is_ideograph(c) || is_ideograph(prev)) {
            v.push(&t[start..i]);
            start = i;
        }
        prev = c;
    }
    if start < t.len() {
        v.push(&t[start..]);
    }
    v
}

fn is_ideograph(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30ff | 0x3400..=0x9fff | 0xac00..=0xd7a3 | 0xf900..=0xfaff)
}

fn break_lines(runs: &[Run], fms: &[FontMetrics], width: f32) -> Vec<Vec<Fragment>> {
    let mut lines: Vec<Vec<Fragment>> = vec![Vec::new()];
    let mut x = 0;
    for (ri, run) in runs.iter().enumerate() {
        let fm = &fms[ri];
        match run {
            Run::Break(_) => {
                lines.last_mut().unwrap().push(Fragment { run: ri, text: String::new(), width: 0, rtl: None });
                lines.push(Vec::new());
                x = 0;
            }
            Run::Image(_, w, ..) => {
                if x > 0 && (x + w) as f32 > width {
                    lines.push(Vec::new());
                    x = 0;
                }
                lines.last_mut().unwrap().push(Fragment { run: ri, text: String::new(), width: *w, rtl: None });
                x += w;
            }
            Run::Text(t, _) => {
                let w = |s: &str| fm.string_width_f(s) as i32;
                if (x + w(t)) as f32 <= width {
                    let width = w(t);
                    lines.last_mut().unwrap().push(Fragment { run: ri, text: t.clone(), width, rtl: None });
                    x += width;
                    continue;
                }
                let mut cur = String::new();
                for word in words(t) {
                    let next = format!("{cur}{word}");
                    if (x + w(&next)) as f32 <= width {
                        cur = next;
                        continue;
                    }
                    if !cur.is_empty() {
                        let width = w(&cur);
                        lines.last_mut().unwrap().push(Fragment { run: ri, text: std::mem::take(&mut cur), width, rtl: None });
                    }
                    if !lines.last().unwrap().is_empty() {
                        lines.push(Vec::new());
                        x = 0;
                    }
                    if w(word.trim_end_matches(' ')) as f32 <= width {
                        cur = word.to_string();
                        continue;
                    }
                    // break within word
                    for c in word.chars() {
                        let next = format!("{cur}{c}");
                        if !cur.is_empty() && c != ' ' && w(&next) as f32 > width {
                            let width = w(&cur);
                            lines.last_mut().unwrap().push(Fragment { run: ri, text: std::mem::take(&mut cur), width, rtl: None });
                            lines.push(Vec::new());
                        }
                        cur.push(c);
                    }
                }
                if !cur.is_empty() {
                    let width = w(&cur);
                    lines.last_mut().unwrap().push(Fragment { run: ri, text: cur, width, rtl: None });
                    x += width;
                }
            }
        }
    }
    if lines.len() > 1 && lines.last().unwrap().is_empty() {
        lines.pop();
    }
    lines
}

fn run_metrics(runs: &[Run]) -> Vec<FontMetrics> {
    runs.iter()
        .map(|r| {
            let (Run::Text(_, s) | Run::Break(s) | Run::Image(_, _, _, s)) = r;
            FontMetrics::new(&style_font(s))
        })
        .collect()
}

/// Height and ascent (distance from top to baseline).
fn run_height(r: &Run, fm: &FontMetrics, complex: bool) -> (i32, i32) {
    if complex && matches!(r, Run::Text(_, s) | Run::Break(s) if s.valign == VAlign::Baseline) {
        // glyph metrics that are not rounded
        return ((fm.ascent_f() + fm.descent_f()) as i32, fm.ascent_f() as i32);
    }
    let h = fm.height();
    match r {
        Run::Image(_, _, h, _) => (*h, *h),
        Run::Text(_, s) | Run::Break(s) => match s.valign {
            VAlign::Baseline => (h, h - fm.descent()),
            VAlign::Sup => {
                let sup = (h as f32 * 4.0 / 3.0) as i32;
                (sup, sup)
            }
            VAlign::Sub => (h, (h as f32 - (fm.descent() as f32 + fm.ascent() as f32 / 2.0)) as i32),
        },
    }
}

impl Block {
    fn is_complex(&self) -> bool {
        match &self.content {
            Content::Paragraph(runs, ..) => runs.iter().any(|r| matches!(r, Run::Text(t, _) if t.chars().any(is_complex_char))),
            Content::Blocks(b) => b.iter().any(Block::is_complex),
            Content::List(b, _) => b.iter().any(|b| b.0.is_complex()),
            Content::Table(t) => t.cells.iter().any(|c| c.block.is_complex()),
            Content::Rule { .. } => false,
        }
    }

    fn insets_width(&self) -> f32 {
        self.b.inset(1) + self.b.inset(3)
    }

    fn preferred_width(&self) -> f32 {
        let inner = match (&self.content, self.b.width) {
            (Content::Table(t), Some(Length::Px(w))) => return w.max(t.widths(false).iter().sum::<f32>()) + self.insets_width(),
            (_, Some(Length::Px(w))) => return w + self.b.margin[1] + self.b.margin[3],
            (Content::Paragraph(runs, ..), _) => {
                let fms = run_metrics(runs);
                break_lines(runs, &fms, f32::MAX).iter().map(|l| l.iter().map(|f| f.width).sum::<i32>()).max().unwrap_or(0) as f32
            }
            (Content::Blocks(b), _) => b.iter().map(Block::preferred_width).fold(0.0, f32::max),
            (Content::List(b, _), _) => b.iter().map(|b| b.0.preferred_width()).fold(0.0, f32::max),
            (Content::Table(t), _) => t.total_width(&t.widths(true)),
            (Content::Rule { .. }, _) => 1.0,
        };
        inner + self.insets_width()
    }

    fn minimum_width(&self) -> f32 {
        let inner = match &self.content {
            Content::Paragraph(_, _, true) => return self.preferred_width(),
            Content::Paragraph(runs, ..) => {
                let mut prev = 0;
                let mut width = 0;
                for (r, fm) in runs.iter().zip(run_metrics(runs)) {
                    let w = match r {
                        Run::Text(t, _) => words(t).iter().map(|w| fm.string_width(w.trim_end_matches(' '))).max().unwrap_or(0),
                        Run::Image(_, w, ..) => *w,
                        Run::Break(_) => 0,
                    };
                    // like Swing, no line break between text runs
                    width = width.max(prev + w);
                    prev = w;
                }
                width as f32
            }
            Content::Blocks(b) => b.iter().map(Block::minimum_width).fold(0.0, f32::max),
            Content::List(b, _) => b.iter().map(|b| b.0.minimum_width()).fold(0.0, f32::max),
            Content::Table(t) => t.total_width(&t.widths(false)),
            Content::Rule { .. } => 1.0,
        };
        inner + self.insets_width()
    }

    /// Adds painted items at the given location.
    fn layout(&self, x: f32, y: f32, mut width: f32, ltr: bool, out: &mut Layout) -> f32 {
        let b = &self.b;
        let (mut x, mut width0) = (x, width);
        match b.width {
            Some(Length::Px(w)) => width = width.min(w + b.margin[1] + b.margin[3]),
            Some(Length::Percent(p)) => width *= p,
            None => {}
        }
        if let Content::Table(t) = &self.content {
            // tables are not stretched
            if b.width.is_none() {
                width = width.min(self.preferred_width());
            }
            width = width.max(self.minimum_width());
            width0 = width0.max(width);
            x += match resolve(t.align, ltr) {
                Align::Right => width0 - width,
                Align::Center => (width0 - width) / 2.0,
                _ => 0.0,
            };
        }
        let start = out.items.len();
        let (ix, iy) = (x + b.inset(3), y + b.inset(0));
        let iw = (width - self.insets_width()).max(0.0);
        let mut h = match &self.content {
            Content::Paragraph(runs, align, nowrap) => layout_paragraph(runs, *align, if *nowrap { f32::MAX } else { iw }, iw, ix, iy, ltr, out),
            Content::Blocks(blocks) => {
                let mut cy = iy;
                for b in blocks {
                    cy += b.layout(ix, cy, iw, ltr, out);
                }
                cy - iy
            }
            Content::List(items, style) => {
                let mut cy = iy;
                for (b, list_style, number) in items {
                    let first = out.items.len();
                    let h = b.layout(ix, cy, iw, ltr, out);
                    layout_marker(*list_style, *number, style, first, ix as i32, cy as i32, iw as i32, ltr, out);
                    cy += h;
                }
                cy - iy
            }
            Content::Table(t) => t.layout(ix, iy, iw, ltr, out),
            Content::Rule { size, shade } => {
                out.items.push(Item::Rule(Rectangle::new(ix as i32, iy as i32 + 3, iw as i32, *size), *shade));
                (*size + 6) as f32
            }
        };
        if let Some(height) = b.height {
            h = h.max(height - b.padding[0] - b.padding[2] - b.border[0] - b.border[2]);
        }
        let total = h + b.inset(0) + b.inset(2);
        let (bx, by) = ((x + b.margin[3]) as i32, (y + b.margin[0]) as i32);
        let r = Rectangle::new(bx, by, (x + width - b.margin[1]) as i32 - bx, (y + total - b.margin[2]) as i32 - by);
        let mut background = Vec::new();
        if let Some(c) = b.background {
            background.push(Item::Fill(r, c));
        }
        if b.border.iter().any(|w| *w > 0.0) {
            let color = b.border_color.or(b.border_solid.then_some(Color::BLACK));
            background.push(Item::Border(r, b.border, color, matches!(self.content, Content::Table(_))));
        }
        out.items.splice(start..start, background);
        total
    }
}

fn resolve(a: Align, ltr: bool) -> Align {
    match a {
        Align::Leading if ltr => Align::Left,
        Align::Leading => Align::Right,
        a => a,
    }
}

#[allow(clippy::too_many_arguments)]
fn layout_paragraph(runs: &[Run], align: Align, wrap_width: f32, width: f32, x: f32, y: f32, ltr: bool, out: &mut Layout) -> f32 {
    let fms = run_metrics(runs);
    let mut cy = y as i32;
    for line in break_lines(runs, &fms, wrap_width) {
        let line = if out.complex { reorder_line(line, &fms, ltr) } else { line };
        let sizes: Vec<(i32, i32)> = line.iter().map(|f| run_height(&runs[f.run], &fms[f.run], out.complex)).collect();
        let ascent = sizes.iter().map(|s| s.1).max().unwrap_or(0);
        let descent = sizes.iter().map(|s| s.0 - s.1).max().unwrap_or(0);
        // spaces at end of wrapped lines are ignored
        let mut line_width: i32 = line.iter().map(|f| f.width).sum();
        if let Some(f) = line.last().filter(|f| f.text.ends_with(' ')) {
            line_width -= f.width - fms[f.run].string_width_f(f.text.trim_end_matches(' ')) as i32;
        }
        let mut cx = x as i32
            + match resolve(align, ltr) {
                Align::Right => (width as i32 - line_width).max(0),
                Align::Center => (width as i32 - line_width).max(0) / 2,
                _ => 0,
            };
        out.baseline.get_or_insert(cy + ascent);
        for (f, (h, a)) in line.into_iter().zip(sizes) {
            let top = cy + ascent - a;
            let fm = &fms[f.run];
            match &runs[f.run] {
                Run::Text(_, s) => out.items.push(Item::Text {
                    x: cx,
                    y: top,
                    width: f.width,
                    height: h,
                    baseline: top + fm.height() - fm.descent(),
                    text: f.text,
                    rtl: f.rtl,
                    style: s.clone(),
                    font: fm.font().clone(),
                }),
                Run::Image(i, w, h, _) => out.items.push(Item::Image(i.clone(), Rectangle::new(cx, top, *w, *h))),
                Run::Break(_) => {}
            }
            cx += f.width;
        }
        cy += ascent + descent;
    }
    (cy - y as i32) as f32
}

#[allow(clippy::too_many_arguments)]
fn layout_marker(ls: ListStyle, number: i32, style: &Rc<Style>, first: usize, x: i32, y: i32, width: i32, ltr: bool, out: &mut Layout) {
    const GAP: i32 = 5;
    // baseline of first line of the item
    let baseline = out.items[first..].iter().find_map(|i| match i {
        Item::Text { baseline, .. } => Some(*baseline),
        _ => None,
    });
    let item = match ls {
        ListStyle::None => return,
        ListStyle::Disc | ListStyle::Circle | ListStyle::Square => {
            let size = style.size / 3;
            let mx = if ltr { x - (GAP + size) } else { x + width + GAP };
            Item::Marker(ls, Rectangle::new(mx, baseline.map_or(y, |b| (b - 1 - size).max(y)), size, size))
        }
        _ => {
            let n = format_number(number, ls);
            let text = if ltr { format!("{n}.") } else { format!(".{n}") };
            let font = style_font(style);
            let fm = FontMetrics::new(&font);
            let w = fm.string_width(&text);
            let mx = if ltr { x - (w + GAP) } else { x + width + GAP };
            Item::Text { x: mx, y, width: w, height: fm.height(), baseline: baseline.unwrap_or(0).max(y + fm.ascent()), text, style: style.clone(), font, rtl: None }
        }
    };
    out.items.push(item);
}

fn format_number(n: i32, style: ListStyle) -> String {
    let alpha = |mut n: i32| {
        let mut s = Vec::new();
        while n > 0 {
            n -= 1;
            s.push((b'a' + (n % 26) as u8) as char);
            n /= 26;
        }
        s.iter().rev().collect::<String>()
    };
    let roman = |mut n: i32| {
        let mut s = String::new();
        for (v, r) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
            while n >= v {
                s.push_str(r);
                n -= v;
            }
        }
        s
    };
    match style {
        ListStyle::LowerAlpha => alpha(n),
        ListStyle::UpperAlpha => alpha(n).to_uppercase(),
        ListStyle::LowerRoman => roman(n),
        ListStyle::UpperRoman => roman(n).to_uppercase(),
        _ => n.to_string(),
    }
}

impl Table {
    /// Preferred or minimum widths of columns.
    fn widths(&self, preferred: bool) -> Vec<f32> {
        let mut w = vec![0f32; self.columns];
        let width = |c: &Cell| if preferred { c.block.preferred_width().max(c.block.minimum_width()) } else { c.block.minimum_width() };
        for c in self.cells.iter().filter(|c| c.columns == 1) {
            w[c.column] = w[c.column].max(width(c));
        }
        w.iter_mut().for_each(|w| *w = w.ceil());
        for c in self.cells.iter().filter(|c| c.columns > 1) {
            let cols = &mut w[c.column..c.column + c.columns];
            let missing = width(c) - cols.iter().sum::<f32>() - self.spacing * (c.columns - 1) as f32;
            if missing > 0.0 {
                let n = cols.len() as f32;
                cols.iter_mut().for_each(|w| *w += (missing / n).ceil());
            }
        }
        w
    }

    fn total_width(&self, widths: &[f32]) -> f32 {
        widths.iter().sum::<f32>() + self.spacing * (self.columns + 1) as f32
    }

    fn layout(&self, x: f32, y: f32, width: f32, ltr: bool, out: &mut Layout) -> f32 {
        if self.columns == 0 {
            return 0.0;
        }
        let mut w = self.widths(true);
        let extra = width - self.total_width(&w);
        if extra > 0.0 {
            // columns with percentage widths first
            let total: f32 = w.iter().sum::<f32>().max(1.0);
            w.iter_mut().for_each(|w| *w += extra * *w / total);
        } else if extra < 0.0 {
            let min = self.widths(false);
            let shrink: f32 = w.iter().zip(&min).map(|(w, m)| w - m).sum();
            if shrink > 0.0 {
                let f = (-extra / shrink).min(1.0);
                w.iter_mut().zip(&min).for_each(|(w, m)| *w -= (*w - m) * f);
            }
        }
        let mut xs = vec![x + self.spacing];
        for w in &w {
            xs.push((xs.last().unwrap() + w).floor() + self.spacing);
        }
        let cell_rect = |c: &Cell| {
            let (x1, x2) = (xs[c.column], xs[c.column + c.columns] - self.spacing);
            // mirror
            (if ltr { x1 } else { 2.0 * x + width - x2 }, x2 - x1)
        };

        // heights of rows
        let cell_heights: Vec<f32> = self.cells.iter().map(|c| c.block.layout(0.0, 0.0, cell_rect(c).1, ltr, &mut Layout { complex: out.complex, ..Default::default() })).collect();
        let mut h = vec![0f32; self.rows];
        for (c, ch) in self.cells.iter().zip(&cell_heights).filter(|(c, _)| c.rows == 1) {
            h[c.row] = h[c.row].max(*ch);
        }
        for (c, ch) in self.cells.iter().zip(&cell_heights).filter(|(c, _)| c.rows > 1) {
            let rows = &mut h[c.row..c.row + c.rows];
            let missing = ch - rows.iter().sum::<f32>() - self.spacing * (c.rows - 1) as f32;
            if missing > 0.0 {
                *rows.last_mut().unwrap() += missing;
            }
        }
        let mut ys = vec![y + self.spacing];
        for h in &h {
            ys.push(ys.last().unwrap() + h + self.spacing);
        }
        for (r, bg) in self.row_backgrounds.iter().enumerate() {
            if let Some(bg) = bg {
                out.items.push(Item::Fill(Rectangle::new(x as i32, ys[r] as i32, width as i32, h[r] as i32), *bg));
            }
        }
        for (c, ch) in self.cells.iter().zip(cell_heights) {
            let (cx, cw) = cell_rect(c);
            let height = ys[c.row + c.rows] - self.spacing - ys[c.row];
            // background and border fill the cell; only content is aligned
            let start = out.items.len();
            c.block.layout(cx, ys[c.row], cw, ltr, out);
            let dy = ((height - ch) * c.align) as i32;
            for (n, i) in out.items[start..].iter_mut().enumerate() {
                match i {
                    Item::Fill(r, _) | Item::Border(r, ..) if n < 2 && r.y == ys[c.row] as i32 && r.width == cw as i32 => r.height = height as i32,
                    i => i.translate(0, dy),
                }
            }
        }
        ys[self.rows] - y
    }
}

impl Item {
    fn translate(&mut self, dx: i32, dy: i32) {
        match self {
            Item::Text { x, y, baseline, .. } => {
                *x += dx;
                *y += dy;
                *baseline += dy;
            }
            Item::Fill(r, _) | Item::Border(r, ..) | Item::Rule(r, _) | Item::Image(_, r) | Item::Marker(_, r) => {
                r.x += dx;
                r.y += dy;
            }
        }
    }
}

//---- class HtmlView -------------------------------------------------------

#[derive(Clone, PartialEq)]
struct Key {
    text: String,
    font: Font,
    /// scale factor of the screen
    scale: f32,
    link: Option<Color>,
    document: bool,
}

/// Parsed HTML text that can be laid out and painted (`javax.swing.text.View`).
pub struct HtmlView {
    root: Block,
    ltr: bool,
    complex: bool,
    /// size without line wrapping
    pub width: i32,
    pub height: i32,
    /// width of the longest word
    pub minimum_width: i32,
    layout: RefCell<(i32, Rc<Layout>)>,
}

impl HtmlView {
    /// Parses HTML text. `font` is the font of the component.
    pub fn new(html: &str, font: &Font, ltr: bool) -> HtmlView {
        HtmlView::with_css(html, font, ltr, "")
    }

    fn with_css(html: &str, font: &Font, ltr: bool, css: &str) -> HtmlView {
        let doc = parse(html);
        let mut styles = String::new();
        let mut keywords = false;
        collect_styles(&doc, &mut styles, &mut keywords);
        keywords |= SIZE_KEYWORDS.iter().any(|k| styles.contains(k));
        let mut rules = Vec::new();
        parse_css(DEFAULT_CSS, &mut rules);
        parse_css(css, &mut rules);
        for r in &mut rules {
            r.specificity += 1000;
        }
        parse_css(&styles, &mut rules);
        // font sizes relative to component font (FlatHTML.updateRendererCSSFontBaseSize())
        let size = font.size();
        let sizes = if keywords { SIZES.map(|s| (size * s / SIZES[3]).max(4)) } else { SIZES };
        let ctx = Context { rules, sizes, ltr, anchors: RefCell::default() };
        let style = Style {
            family: font.family().to_string(),
            size,
            bold: font.is_bold(),
            italic: font.is_italic(),
            underline: false,
            strike: false,
            color: None,
            background: None,
            align: Align::Leading,
            valign: VAlign::Baseline,
            nowrap: false,
            preformatted: false,
            list_style: ListStyle::Disc,
            link: None,
            anchors: None,
        };
        let root = Builder { ctx: &ctx }.build(&doc, &mut Vec::new(), &style, BoxStyle::default());
        let width = root.preferred_width().ceil() as i32;
        let minimum_width = (root.minimum_width().ceil() as i32).min(width);
        let mut v = HtmlView { complex: root.is_complex(), root, ltr, width, height: 0, minimum_width, layout: RefCell::default() };
        v.height = v.layout(width).height;
        v
    }

    /// Returns the (cached) view for a text; `None` if the text is not HTML.
    /// Like in Swing, HTML text is always laid out from left to right.
    pub fn get(text: &str, font: &Font) -> Option<Rc<HtmlView>> {
        is_html(text).then(|| HtmlView::of(text, font))
    }

    /// Returns the (cached) view for HTML text, which does not need to start with `<html>`.
    pub fn of(text: &str, font: &Font) -> Rc<HtmlView> {
        HtmlView::cached(text, font, false)
    }

    /// Same as [`HtmlView::of`] for the text of an editor pane.
    pub fn of_document(text: &str, font: &Font) -> Rc<HtmlView> {
        HtmlView::cached(text, font, true)
    }

    fn cached(text: &str, font: &Font, document: bool) -> Rc<HtmlView> {
        let key = Key { text: text.to_string(), font: font.clone(), scale: crate::graphics::device_scale(), link: ui_manager::get_color("Component.linkColor"), document };
        let cached = VIEWS.with(|v| {
            let mut v = v.borrow_mut();
            // move to end
            let i = v.iter().position(|(k, _)| *k == key)?;
            let e = v.remove(i);
            v.push(e.clone());
            Some(e.1)
        });
        if let Some(view) = cached {
            return view;
        }
        let view = Rc::new(HtmlView::with_css(text, font, true, if document { DOCUMENT_CSS } else { "" }));
        VIEWS.with(|v| {
            let mut v = v.borrow_mut();
            if v.len() >= 200 {
                v.drain(..100);
            }
            v.push((key, view.clone()));
        });
        view
    }

    /// Returns the view for the text of a component.
    pub fn for_component(c: Component, text: &str) -> Option<Rc<HtmlView>> {
        is_html(text).then(|| c.font()).flatten().and_then(|f| HtmlView::get(text, &f))
    }

    /// Paints the text with the current color if it is HTML; returns `false` if it is not.
    pub fn paint_text(g: &mut Graphics2D, c: Component, text: &str, font: &Font, r: Rectangle) -> bool {
        let Some(v) = HtmlView::get(text, font) else { return false };
        v.paint(g, r, g.color(), c.is_enabled());
        true
    }

    /// Minimum size of a component with the given preferred size: HTML text may be wrapped.
    pub fn minimum_size(c: Component, preferred: Option<Dimension>) -> Option<Dimension> {
        let mut d = preferred?;
        if let Some(v) = HtmlView::for_component(c, &c.text()) {
            d.width -= v.width - v.minimum_width;
        }
        Some(d)
    }

    fn layout(&self, width: i32) -> Rc<Layout> {
        {
            let l = self.layout.borrow();
            if l.0 == width && l.1.height > 0 {
                return l.1.clone();
            }
        }
        let mut l = Layout { complex: self.complex, ..Default::default() };
        l.height = self.root.layout(0.0, 0.0, width as f32, self.ltr, &mut l).ceil() as i32;
        let l = Rc::new(l);
        *self.layout.borrow_mut() = (width, l.clone());
        l
    }

    /// Height if lines are wrapped at the given width.
    pub fn height_for_width(&self, width: i32) -> i32 {
        self.layout(width).height
    }

    /// Baseline of the first line; -1 if there is no text.
    pub fn baseline(&self) -> i32 {
        self.layout(self.width).baseline.unwrap_or(-1)
    }

    /// Address of the link at a location if the text is laid out with the given width.
    pub fn link_at(&self, width: i32, px: i32, py: i32) -> Option<String> {
        self.layout(width).items.iter().find_map(|i| match i {
            Item::Text { x, y, width, height, style, .. } if (*x..x + width).contains(&px) && (*y..y + height).contains(&py) => style.link.as_ref().map(|l| l.to_string()),
            _ => None,
        })
    }

    /// Y location of an element with an `id`, or of `<a name="…">`, if the text is laid out with the given width.
    pub fn anchor_y(&self, width: i32, name: &str) -> Option<i32> {
        self.layout(width).items.iter().find_map(|i| match i {
            Item::Text { y, style, .. } => style.anchors.as_ref().filter(|a| a.iter().any(|a| a == name)).map(|_| *y),
            _ => None,
        })
    }

    /// Paints the text. `foreground` is used for text without own color.
    pub fn paint(&self, g: &mut Graphics2D, r: Rectangle, foreground: Color, enabled: bool) {
        let layout = self.layout(r.width);
        let disabled = if enabled { None } else { ui_manager::get_color("textInactiveText") };
        let color = |s: &Style| disabled.or(s.color).unwrap_or(foreground);
        g.with_saved(|g| {
            g.translate_i(r.x, r.y);
            for i in &layout.items {
                match i {
                    Item::Text { x, y, width, height, baseline, text, style, font, rtl } => {
                        if let Some(bg) = style.background {
                            g.set_color(bg);
                            g.fill_rect(*x, *y, *width, *height);
                        }
                        g.set_color(color(style));
                        g.set_font(font);
                        g.draw_string_directed(text, *x as f32, *baseline as f32, *rtl);
                        let fm = FontMetrics::new(font);
                        // not below trailing spaces at end of line
                        if style.underline {
                            g.fill_rect(*x, baseline + 1, *width, 1);
                        }
                        if style.strike {
                            g.fill_rect(*x, baseline - (fm.ascent() as f32 * 0.3) as i32, *width, 1);
                        }
                    }
                    Item::Fill(r, c) => {
                        g.set_color(*c);
                        g.fill_rect(r.x, r.y, r.width, r.height);
                    }
                    Item::Border(r, w, c, outset) => paint_border(g, *r, w, *c, *outset),
                    Item::Rule(r, shade) => {
                        let (dark, light) = if *shade { (Color::from_rgb_u32(0x404040), Color::WHITE) } else { (Color::BLACK, Color::BLACK) };
                        g.set_color(dark);
                        g.fill_rect(r.x, r.y, r.width, 1);
                        g.fill_rect(r.x, r.y, 1, r.height);
                        g.set_color(light);
                        g.fill_rect(r.x + 1, r.y + r.height - 1, r.width - 1, 1);
                        g.fill_rect(r.x + r.width - 1, r.y + 1, 1, r.height - 1);
                        if !*shade {
                            g.fill_rect(r.x, r.y, r.width, r.height);
                        }
                    }
                    Item::Marker(ls, r) => {
                        g.set_color(disabled.unwrap_or(foreground));
                        let (x, y, size) = (r.x as f32, r.y as f32, r.width as f32);
                        match ls {
                            ListStyle::Square => g.draw_rect(r.x, r.y, r.width, r.height),
                            ListStyle::Circle => g.draw_oval(x, y, size, size),
                            _ => g.fill_oval(x, y, size, size),
                        }
                    }
                    Item::Image(Some(i), r) => g.draw_image_scaled(i, r.x as f32, r.y as f32, r.width as f32, r.height as f32),
                    Item::Image(None, r) => {
                        // placeholder for missing image
                        g.set_color(Color::from_rgb_u32(0x808080));
                        g.draw_rect(r.x, r.y, r.width - 1, r.height - 1);
                    }
                }
            }
        });
    }
}

fn collect_styles(e: &Element, css: &mut String, keywords: &mut bool) {
    *keywords |= matches!(e.tag.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "big" | "small" | "code" | "kbd" | "samp");
    *keywords |= e.attr("style").is_some_and(|s| SIZE_KEYWORDS.iter().any(|k| s.contains(k)));
    for n in &e.children {
        match n {
            Node::Element(c) => collect_styles(c, css, keywords),
            Node::Text(t) if e.tag == "style" => css.push_str(t),
            _ => {}
        }
    }
}

fn paint_border(g: &mut Graphics2D, r: Rectangle, w: &[f32; 4], c: Option<Color>, outset: bool) {
    let light = Color::from_rgb_u32(0xb2b2b2);
    let (tl, br) = match c {
        Some(c) => (c, c),
        None if outset => (light, Color::BLACK),
        None => (Color::BLACK, light),
    };
    let w = w.map(|w| w as i32);
    g.set_color(tl);
    g.fill_rect(r.x, r.y, r.width, w[0]);
    g.fill_rect(r.x, r.y, w[3], r.height);
    g.set_color(br);
    g.fill_rect(r.x, r.y + r.height - w[2], r.width, w[2]);
    g.fill_rect(r.x + r.width - w[1], r.y, w[1], r.height);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dump(html: &str, width: i32) -> Vec<String> {
        let v = HtmlView::new(html, &Font::new(Font::SANS_SERIF, 0, 12.0), true);
        let l = v.layout(if width > 0 { width } else { v.width });
        l.items
            .iter()
            .map(|i| match i {
                Item::Text { text, style, .. } => format!("{text}{}{}{}", if style.bold { "|b" } else { "" }, if style.italic { "|i" } else { "" }, if style.underline { "|u" } else { "" }),
                Item::Marker(s, ..) => format!("{s:?}"),
                o => format!("{o:?}"),
            })
            .collect()
    }

    #[test]
    fn inline() {
        assert_eq!(dump("<html>a <b>bold  <i>x</i></b>\n c&amp;d &lt; &#65;&unknown;", 0), ["a ", "bold |b", "x|b|i", " c&d < A&unknown;"]);
        assert_eq!(dump("<html>one<br> two<p>three<div>four</div>five", 0), ["one", "two", "three", "four", "five"]);
        assert_eq!(dump("<HTML><a href='x>y'>link</a> 1 < 2", 0), ["link|u", " 1 < 2"]);
    }

    #[test]
    fn style_rules() {
        let v = HtmlView::new(
            "<html><head><style>p { color: red } .x { color: #00f; font-size: 20pt } ul .y { font-weight: bold }</style></head><body><p>a<p class=x>b<ul><li><span class='y'>c</span></ul><span class=y>d</span><font color=green size=5>e",
            &Font::new(Font::SANS_SERIF, 0, 12.0),
            true,
        );
        let l = v.layout(v.width);
        let s: Vec<_> = l
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text { text, style, .. } => Some((text.as_str(), style.color.map(|c| c.rgb_u32()), style.size, style.bold)),
                _ => None,
            })
            .collect();
        assert_eq!(s, [("a", Some(0xff0000), 12, false), ("b", Some(0x0000ff), 20, false), ("c", None, 12, true), ("d", None, 12, false), ("e", Some(0x008000), 18, false)]);
    }

    #[test]
    fn lists_and_tables() {
        assert_eq!(dump("<html><ul><li>a<li>b<ul><li>c</ul></ul><ol start=3 type=I><li>x<li>y</ol>", 0), ["a", "Disc", "b", "c", "Circle", "Disc", "x", "III.", "y", "IV."]);
        let t = "<html><table><tr><td rowspan=2>a<td>b<tr><td>c<tr><td colspan=2>d</table>";
        assert_eq!(dump(t, 0), ["a", "b", "c", "d"]);
        assert_eq!(format_number(28, ListStyle::LowerAlpha), "ab");
        assert_eq!(format_number(1994, ListStyle::UpperRoman), "MCMXCIV");
    }

    #[test]
    fn wrapping() {
        let v = HtmlView::new("<html>some words that are wrapped", &Font::new(Font::SANS_SERIF, 0, 12.0), true);
        let line = v.height;
        assert_eq!(v.height_for_width(v.width), line);
        assert_eq!(v.height_for_width(v.width - 1), line * 2);
        assert_eq!(v.height_for_width(1), "somewordsthatarewrapped".len() as i32 * line);
    }
}
