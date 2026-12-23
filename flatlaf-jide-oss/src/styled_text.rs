//! Creates [`StyledLabel`]s from texts with annotations (`StyledLabelBuilder`), and tool tips with styled text.

use std::collections::HashMap;
use std::rc::Rc;

use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::list::{self, CellState, ListCellRenderer};
use flatlaf::swing::tree::{self, TreeCellRenderer, TreeCellState};
use flatlaf::{ui_manager, Color, Component, Font, Value};

use crate::{StyleRange, StyledLabel};

/// Builds [`StyledLabel`]s.
///
/// The text of a label can contain styled parts in the form `{text:styles}`, with these styles separated by commas:
///
/// | style | description |
/// |---|---|
/// | `p`, `b`, `i`, `bi` | plain, bold, italic, bold and italic (also `plain`, `bold`, `italic`, `bolditalic`) |
/// | `s`, `ds` | strike through, double strike through (also `strike`, `doublestrike`) |
/// | `u`, `d`, `w` | underlined, dotted, waved line (also `underlined`, `dotted`, `waved`) |
/// | `sp`, `sb` | superscript and subscript (also `superscript`, `subscript`) |
/// | `f:color`, `b:color` | text color and background, e.g. `f:red`, `f:#f00`, `b:#00ff00`, `f:(255,0,0)` |
/// | `u:color` | color of the line, also for `s`, `ds`, `d` and `w` |
/// | a [registered](StyledLabelBuilder::register) name | |
///
/// Special characters can be escaped with `\`.
///
/// ```
/// let l = flatlaf_jide_oss::StyledLabelBuilder::create_styled_label("{Bold:b} and {red:f:red}");
/// assert_eq!(l.text(), "Bold and red");
/// ```
#[derive(Clone, Debug, Default)]
pub struct StyledLabelBuilder {
    styles: HashMap<String, StyleRange>,
    text: String,
    ranges: Vec<StyleRange>,
}

const COLORS: &[(&str, Color)] = &[
    ("black", Color::BLACK),
    ("blue", Color::BLUE),
    ("cyan", Color::CYAN),
    ("darkGray", Color::DARK_GRAY),
    ("gray", Color::GRAY),
    ("green", Color::GREEN),
    ("lightGray", Color::LIGHT_GRAY),
    ("magenta", Color::MAGENTA),
    ("orange", Color::ORANGE),
    ("pink", Color::PINK),
    ("red", Color::RED),
    ("white", Color::WHITE),
    ("yellow", Color::YELLOW),
];

fn parse_color(s: &str) -> Option<Color> {
    let s = s.trim();
    if let Some((_, c)) = COLORS.iter().find(|c| c.0.eq_ignore_ascii_case(s)) {
        return Some(*c);
    }
    if let Some(hex) = s.strip_prefix('#').or_else(|| s.strip_prefix("0x")) {
        let v = u32::from_str_radix(hex, 16).ok()?;
        return match hex.len() {
            3 => Some(Color::rgb((v >> 8 & 15) as u8 * 17, (v >> 4 & 15) as u8 * 17, (v & 15) as u8 * 17)),
            6 => Some(Color::from_rgb_u32(v)),
            _ => None,
        };
    }
    let rgb: Vec<u8> = s.strip_prefix('(')?.strip_suffix(')')?.split(',').map(|n| n.trim().parse()).collect::<Result<_, _>>().ok()?;
    match rgb[..] {
        [r, g, b] => Some(Color::rgb(r, g, b)),
        _ => None,
    }
}

/// Splits at a character that is not escaped and not in parentheses.
fn split(s: &str, separator: char) -> Vec<String> {
    let mut parts = vec![String::new()];
    let (mut escaped, mut depth) = (false, 0);
    for c in s.chars() {
        if c == separator && !escaped && depth == 0 {
            parts.push(String::new());
            continue;
        }
        match c {
            '(' if !escaped => depth += 1,
            ')' if !escaped => depth -= 1,
            _ => {}
        }
        escaped = c == '\\' && !escaped;
        parts.last_mut().expect("never empty").push(c);
    }
    parts
}

fn unescape(s: &str) -> String {
    let mut r = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        r.push(if c == '\\' { chars.next().unwrap_or('\\') } else { c });
    }
    r
}

impl StyledLabelBuilder {
    pub fn new() -> StyledLabelBuilder {
        StyledLabelBuilder::default()
    }
    /// Removes the text, but not the registered styles.
    pub fn clear(&mut self) {
        self.text.clear();
        self.ranges.clear();
    }
    /// Registers a style with a name. Start and length of the style are not used.
    pub fn register(&mut self, name: &str, style: StyleRange) -> &mut Self {
        self.styles.insert(name.to_string(), style);
        self
    }
    /// Registers a style from a text like `"b,f:red"`.
    pub fn register_format(&mut self, name: &str, format: &str) -> &mut Self {
        let style = self.parse_styles(format);
        self.register(name, style)
    }
    /// Adds text without style.
    pub fn add(&mut self, text: &str) -> &mut Self {
        self.text += text;
        self
    }
    /// Adds text with a style. Start and length of the style are not used.
    pub fn add_styled(&mut self, text: &str, style: StyleRange) -> &mut Self {
        let (start, length) = (self.text.chars().count(), text.chars().count());
        self.ranges.push(StyleRange { start, length: Some(length), ..style });
        self.text += text;
        self
    }
    /// Adds text with a style like `"b,f:red"`, or the name of a registered style.
    pub fn add_format(&mut self, text: &str, format: &str) -> &mut Self {
        let style = self.parse_styles(format);
        self.add_styled(text, style)
    }
    /// Adds text that contains styled parts in the form `{text:styles}`.
    pub fn add_annotated(&mut self, text: &str) -> &mut Self {
        let mut rest = text;
        while let Some(open) = find_unescaped(rest, '{') {
            let after = &rest[open + 1..];
            // the text is unchanged if the end is missing
            let Some(close) = find_unescaped(after, '}') else { break };
            self.add(&unescape(&rest[..open]));
            let part = &after[..close];
            match find_unescaped(part, ':') {
                Some(colon) => {
                    let (text, styles) = (unescape(&part[..colon]), &part[colon + 1..]);
                    self.add_format(&text, styles);
                }
                None => {
                    self.add(&format!("{{{}}}", unescape(part)));
                }
            }
            rest = &after[close + 1..];
        }
        self.add(&unescape(rest))
    }
    fn parse_styles(&self, format: &str) -> StyleRange {
        let mut r = StyleRange::default();
        for s in split(format, ',') {
            let s = s.trim();
            if let Some(style) = self.styles.get(s) {
                r = combine(r, style);
                continue;
            }
            let (name, color) = match s.split_once(':') {
                Some((name, color)) => (name.trim(), Some(color)),
                None => (s, None),
            };
            let color = color.and_then(parse_color);
            let line = match name {
                "f" | "foreground" => {
                    r.font_color = color;
                    continue;
                }
                "b" | "background" if s.contains(':') => {
                    r.background_color = color;
                    continue;
                }
                "p" | "plain" => {
                    r.font_style = Font::PLAIN;
                    continue;
                }
                "b" | "bold" => {
                    r.font_style = Font::BOLD;
                    continue;
                }
                "i" | "italic" => {
                    r.font_style = Font::ITALIC;
                    continue;
                }
                "bi" | "bolditalic" => {
                    r.font_style = Font::BOLD | Font::ITALIC;
                    continue;
                }
                "s" | "strike" => StyleRange::STRIKE_THROUGH,
                "ds" | "doublestrike" => StyleRange::DOUBLE_STRIKE_THROUGH,
                "u" | "underlined" => StyleRange::UNDERLINED,
                "w" | "waved" => StyleRange::WAVED,
                "d" | "dotted" => StyleRange::DOTTED,
                "sp" | "superscript" => StyleRange::SUPERSCRIPT,
                "sb" | "subscript" => StyleRange::SUBSCRIPT,
                _ => {
                    // only a color
                    r.font_color = parse_color(s).or(r.font_color);
                    continue;
                }
            };
            r.additional_style |= line;
            r.line_color = color.or(r.line_color);
        }
        r
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn style_ranges(&self) -> &[StyleRange] {
        &self.ranges
    }
    /// Sets text and styles of a label.
    pub fn configure(&self, label: &StyledLabel) {
        label.set_text(&self.text);
        label.set_style_ranges(self.ranges.clone());
    }
    pub fn create_label(&self) -> StyledLabel {
        let l = StyledLabel::new("");
        self.configure(&l);
        l
    }
    /// Creates a label from a text with annotations.
    pub fn create_styled_label(text: &str) -> StyledLabel {
        let mut b = StyledLabelBuilder::new();
        b.add_annotated(text);
        b.create_label()
    }
    /// Sets a text with annotations to a label.
    pub fn set_styled_text(label: &StyledLabel, text: &str) {
        let mut b = StyledLabelBuilder::new();
        b.add_annotated(text);
        b.configure(label);
    }
    /// Escapes a text, so that it can be used as part of a text with annotations.
    pub fn escape(text: &str) -> String {
        text.chars().flat_map(|c| if matches!(c, '{' | '\\') { vec!['\\', c] } else { vec![c] }).collect()
    }
    /// Names of colors that can be used in styles.
    pub fn color_names() -> impl Iterator<Item = &'static str> {
        COLORS.iter().map(|c| c.0)
    }
}

fn combine(a: StyleRange, b: &StyleRange) -> StyleRange {
    StyleRange {
        font_style: a.font_style | b.font_style,
        font_color: b.font_color.or(a.font_color),
        background_color: b.background_color.or(a.background_color),
        additional_style: a.additional_style | b.additional_style,
        line_color: b.line_color.or(a.line_color),
        font_shrink_ratio: b.font_shrink_ratio.or(a.font_shrink_ratio),
        ..a
    }
}

fn find_unescaped(s: &str, c: char) -> Option<usize> {
    let mut escaped = false;
    for (i, x) in s.char_indices() {
        if x == c && !escaped {
            return Some(i);
        }
        escaped = x == '\\' && !escaped;
    }
    None
}

/// Creates a tool tip component with a text that contains [annotations](StyledLabelBuilder) (`StyledToolTip`).
/// Show it with [`popup::show`](flatlaf::ui::popup::show).
pub fn styled_tool_tip(text: &str) -> Component {
    let l = StyledLabelBuilder::create_styled_label(text);
    l.set_foreground(ui_manager::get_color("ToolTip.foreground"));
    l.set_font(ui_manager::get_font("ToolTip.font"));
    let tip = Component::panel(BorderLayout::new(0, 0));
    tip.set_background(ui_manager::get_color("ToolTip.background"));
    tip.set_border(ui_manager::get_border("ToolTip.border"));
    tip.add(l.component());
    tip
}

/// Creates a renderer for the cells of a list or combo box that shows styled texts (`StyledListCellRenderer`).
/// The function changes text, styles and icon of the label, which already has the text and the colors of the cell.
pub fn styled_list_renderer(customize: impl Fn(&StyledLabel, Component, &Value, CellState) + 'static) -> ListCellRenderer {
    let label = StyledLabel::new("");
    Rc::new(move |list, value, st| {
        label.clear_style_ranges();
        list::configure_default_renderer(label.component(), list, value, st);
        customize(&label, list, value, st);
        label.component()
    })
}
/// Creates a renderer for the nodes of a tree that shows styled texts (`StyledTreeCellRenderer`).
/// The function changes text, styles and icon of the label, which already has the text, icon and colors of the node.
pub fn styled_tree_renderer(customize: impl Fn(&StyledLabel, Component, &Value, TreeCellState) + 'static) -> TreeCellRenderer {
    let label = StyledLabel::new("");
    Rc::new(move |t, value, st| {
        let r = tree::configure_default_renderer(t, value, st);
        label.clear_style_ranges();
        label.set_text(&r.text());
        label.set_icon(r.icon());
        label.set_font(r.font());
        label.set_foreground(r.foreground());
        label.set_background(r.background());
        label.set_opaque(r.is_opaque());
        label.set_border(r.border());
        label.set_enabled(r.is_enabled());
        label.set_left_to_right(r.is_left_to_right());
        customize(&label, t, value, st);
        label.component()
    })
}
