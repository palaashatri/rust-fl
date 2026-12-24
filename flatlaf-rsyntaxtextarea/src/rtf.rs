//! Writes and reads text in Rich Text Format (`RtfGenerator` and `RtfToText`).

use std::fmt::Write;
use std::ops::Range;

use flatlaf::{Color, Font};

use crate::text_area::{default_font, RSyntaxTextArea};

const DEFAULT_FONT_SIZE: i32 = 12;

/// Creates RTF text.
pub struct RtfGenerator {
    background: Color,
    families: Vec<String>,
    colors: Vec<Color>,
    document: String,
    last_was_control_word: bool,
    font: usize,
    foreground: usize,
    bold: bool,
    italic: bool,
    /// in half points
    font_size: i32,
}

/// Index of an item, which is added if it is not in the list.
fn index_of<T: PartialEq>(list: &mut Vec<T>, item: T) -> usize {
    list.iter().position(|i| *i == item).unwrap_or_else(|| {
        list.push(item);
        list.len() - 1
    })
}

impl RtfGenerator {
    pub fn new(background: Color) -> RtfGenerator {
        RtfGenerator {
            background,
            families: Vec::new(),
            colors: Vec::new(),
            document: String::new(),
            last_was_control_word: false,
            font: 0,
            foreground: 0,
            bold: false,
            italic: false,
            font_size: DEFAULT_FONT_SIZE,
        }
    }
    fn control(&mut self, word: std::fmt::Arguments) {
        let _ = write!(self.document, "\\{word}");
        self.last_was_control_word = true;
    }
    pub fn append_new_line(&mut self) {
        self.document.push_str("\\line\n");
        self.last_was_control_word = false;
    }
    /// Appends text. Without foreground, the default color is used.
    pub fn append(&mut self, text: &str, font: Option<&Font>, foreground: Option<Color>, background: Option<Color>, underline: bool) {
        let index = font.map_or(0, |f| index_of(&mut self.families, f.family().to_string()) + 1);
        if index != self.font {
            self.font = index;
            self.control(format_args!("f{index}"));
        }
        // half points; the size of the font is in pixels, assuming 96 dpi
        let size = font.map_or(DEFAULT_FONT_SIZE, |f| (f.size2d() * 2.0 * 72.0 / 96.0 + 0.5) as i32);
        if size != self.font_size {
            self.font_size = size;
            self.control(format_args!("fs{size}"));
        }
        let bold = font.is_some_and(|f| f.is_bold());
        if bold != self.bold {
            self.bold = bold;
            self.control(format_args!("b{}", if bold { "" } else { "0" }));
        }
        let italic = font.is_some_and(|f| f.is_italic());
        if italic != self.italic {
            self.italic = italic;
            self.control(format_args!("i{}", if italic { "" } else { "0" }));
        }
        if underline {
            self.control(format_args!("ul"));
        }
        let index = foreground.map_or(0, |c| index_of(&mut self.colors, c) + 1);
        if index != self.foreground {
            self.foreground = index;
            self.control(format_args!("cf{index}"));
        }
        if let Some(c) = background {
            let index = index_of(&mut self.colors, c) + 1;
            self.control(format_args!("highlight{index}"));
        }
        if self.last_was_control_word {
            self.document.push(' ');
            self.last_was_control_word = false;
        }
        self.escape(text);
        if background.is_some() {
            self.control(format_args!("highlight0"));
        }
        if underline {
            self.control(format_args!("ul0"));
        }
    }
    fn escape(&mut self, text: &str) {
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\t' => {
                    self.document.push_str("\\tab");
                    if chars.peek() != Some(&'\t') {
                        self.document.push(' ');
                    }
                }
                '\\' | '{' | '}' => {
                    self.document.push('\\');
                    self.document.push(c);
                }
                c if c.is_ascii() => self.document.push(c),
                c => {
                    for unit in c.encode_utf16(&mut [0; 2]) {
                        let _ = write!(self.document, "\\u{unit} ");
                    }
                }
            }
        }
    }
    /// The whole document.
    pub fn rtf(&self) -> String {
        let mut colors = self.colors.clone();
        let background = index_of(&mut colors, self.background) + 1;
        let default = Some(default_font().family().to_string()).filter(|f| f != Font::MONOSPACED).unwrap_or("Courier".into());
        let mut r = format!("{{\\rtf1\\ansi\\ansicpg1252\\deff0\\deflang1033\\viewkind4\\uc\\pard\\f0\\fs20{{\\fonttbl{{\\f0\\fnil\\fcharset0 {default};}}");
        for (i, f) in self.families.iter().enumerate() {
            let _ = write!(r, "{{\\f{}\\fnil\\fcharset0 {};}}", i + 1, if f == Font::MONOSPACED { &default } else { f });
        }
        r.push_str("}\n{\\colortbl ;");
        for c in colors {
            let rgb = c.rgb_u32();
            let _ = write!(r, "\\red{}\\green{}\\blue{};", rgb >> 16 & 255, rgb >> 8 & 255, rgb & 255);
        }
        let _ = write!(r, "}}\n\\cb{background} {}{}}}", self.document, if self.document.is_empty() { "" } else { "\\line" });
        r
    }
}

/// A part of the text with colors and fonts.
pub fn text_as_rtf(area: &RSyntaxTextArea, range: Range<usize>) -> String {
    let mut gen = RtfGenerator::new(area.background().unwrap_or(Color::WHITE));
    let first = area.line_of_offset(range.start);
    for l in first..=area.line_of_offset(range.end) {
        if l > first {
            gen.append_new_line();
        }
        for k in area.token_line(l).iter().filter(|k| k.offset() < range.end && k.end_offset() > range.start) {
            let (from, to) = (range.start.max(k.offset()) - k.offset(), range.end.min(k.end_offset()) - k.offset());
            let text: String = k.text()[from..to].iter().collect();
            let font = area.font_for_token_type(k.token_type);
            // spaces are written with the previous color because it is not visible
            let foreground = if k.is_whitespace() { gen.current_foreground() } else { Some(area.foreground_for_token(&k)) };
            gen.append(&text, Some(&font), foreground, area.background_for_token(&k), area.is_token_underlined(&k));
        }
    }
    gen.rtf()
}

impl RtfGenerator {
    fn current_foreground(&self) -> Option<Color> {
        self.foreground.checked_sub(1).map(|i| self.colors[i])
    }
}

/// The plain text of an RTF document. Only the parts that [`RtfGenerator`] writes are supported.
pub fn plain_text(rtf: &str) -> Result<String, String> {
    let mut chars = rtf.chars();
    if chars.next() != Some('{') {
        return Err("invalid RTF text".into());
    }
    let mut out: Vec<u16> = Vec::new();
    let mut word: Option<String> = None;
    let mut blocks = 0;
    let push = |out: &mut Vec<u16>, c: char| out.extend_from_slice(c.encode_utf16(&mut [0; 2]));
    let end_word = |out: &mut Vec<u16>, word: &mut Option<String>| match word.take().as_deref() {
        Some("par" | "line") => push(out, '\n'),
        Some("tab") => push(out, '\t'),
        Some(w) => {
            if let Some(unit) = w.strip_prefix('u').and_then(|n| n.parse().ok()) {
                out.push(unit);
            }
        }
        None => {}
    };
    for c in chars {
        let escaped = matches!(c, '{' | '}' | '\\') && word.as_deref() == Some("");
        match c {
            _ if escaped => {
                push(&mut out, c);
                word = None;
            }
            '{' => blocks += 1,
            '}' => blocks -= 1,
            _ if blocks != 0 => {}
            '\\' => {
                end_word(&mut out, &mut word);
                word = Some(String::new());
            }
            ' ' if word.is_none() => push(&mut out, ' '),
            ' ' | '\r' | '\n' => end_word(&mut out, &mut word),
            _ => match &mut word {
                Some(w) => w.push(c),
                None => push(&mut out, c),
            },
        }
    }
    Ok(String::from_utf16_lossy(&out))
}
