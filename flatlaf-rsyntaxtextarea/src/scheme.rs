//! Colors and fonts of the token types (`SyntaxScheme` and `Style`).

use flatlaf::{Color, Font};

use crate::text_area::default_font;
use crate::token::{self as t, TokenType};
use crate::xml;

/// Colors and font of a token type.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    /// `None` for the foreground of the text area
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    pub underline: bool,
    /// `None` for the font of the text area
    pub font: Option<Font>,
}

impl Default for Style {
    fn default() -> Style {
        Style::new(Color::BLACK)
    }
}

impl Style {
    pub fn new(foreground: Color) -> Style {
        Style { foreground: Some(foreground), background: None, underline: false, font: None }
    }
    pub fn with_font(foreground: Color, font: &Font) -> Style {
        Style { font: Some(font.clone()), ..Style::new(foreground) }
    }
}

/// Styles of all token types.
#[derive(Clone, Debug, PartialEq)]
pub struct SyntaxScheme {
    styles: Vec<Style>,
}

const VERSION: &str = "*ver1";

impl Default for SyntaxScheme {
    fn default() -> SyntaxScheme {
        SyntaxScheme::new(&default_font())
    }
}

impl SyntaxScheme {
    /// Default colors; keywords are bold and comments italic.
    pub fn new(base_font: &Font) -> SyntaxScheme {
        SyntaxScheme::with_font_styles(base_font, true)
    }

    /// Default colors.
    pub fn with_font_styles(base_font: &Font, font_styles: bool) -> SyntaxScheme {
        let c = Color::rgb;
        let (comment_font, keyword_font) =
            if font_styles { (base_font.derive_style(Font::ITALIC), base_font.derive_style(Font::BOLD)) } else { (base_font.clone(), base_font.clone()) };
        let comment = |color| Style::with_font(color, &comment_font);
        let keyword = |color| Style::with_font(color, &keyword_font);
        let (number, string, data_type) = (c(100, 0, 200), c(220, 0, 156), c(0, 128, 128));
        let (function, preprocessor, error) = (c(173, 128, 0), c(128, 128, 128), c(148, 148, 0));

        let mut styles = vec![Style::default(); t::COUNT];
        let mut set = |types: &[TokenType], style: Style| types.iter().for_each(|k| styles[*k as usize] = style.clone());
        set(&[t::COMMENT_EOL, t::COMMENT_MULTILINE], comment(c(0, 128, 0)));
        set(&[t::COMMENT_DOCUMENTATION], comment(c(164, 0, 0)));
        set(&[t::COMMENT_KEYWORD], comment(c(255, 152, 0)));
        set(&[t::COMMENT_MARKUP], comment(Color::GRAY));
        set(&[t::RESERVED_WORD, t::RESERVED_WORD_2], keyword(Color::BLUE));
        set(&[t::FUNCTION, t::MARKUP_DTD], Style::new(function));
        set(&[t::LITERAL_BOOLEAN, t::LITERAL_NUMBER_DECIMAL_INT, t::LITERAL_NUMBER_FLOAT, t::LITERAL_NUMBER_HEXADECIMAL], Style::new(number));
        set(&[t::LITERAL_STRING_DOUBLE_QUOTE, t::LITERAL_CHAR, t::LITERAL_BACKQUOTE, t::MARKUP_TAG_ATTRIBUTE_VALUE], Style::new(string));
        set(&[t::DATA_TYPE], keyword(data_type));
        set(&[t::VARIABLE], Style::new(c(255, 153, 0)));
        set(&[t::REGEX], Style::new(c(0, 128, 164)));
        set(&[t::ANNOTATION, t::WHITESPACE], Style::new(Color::GRAY));
        set(&[t::IDENTIFIER], Style { foreground: None, ..Style::default() });
        set(&[t::SEPARATOR, t::MARKUP_TAG_DELIMITER], Style::new(Color::RED));
        set(&[t::OPERATOR], Style::new(c(128, 64, 64)));
        set(&[t::PREPROCESSOR, t::MARKUP_PROCESSING_INSTRUCTION], Style::new(preprocessor));
        set(&[t::MARKUP_TAG_NAME], Style::new(Color::BLUE));
        set(&[t::MARKUP_TAG_ATTRIBUTE], Style::new(c(63, 127, 127)));
        set(&[t::MARKUP_COMMENT], comment(c(0, 96, 0)));
        set(&[t::MARKUP_CDATA], Style::new(c(0xcc, 0x66, 0)));
        set(&[t::MARKUP_CDATA_DELIMITER], Style::new(c(0, 0x80, 0x80)));
        set(&[t::MARKUP_ENTITY_REFERENCE], Style::new(data_type));
        set(&[t::ERROR_IDENTIFIER, t::ERROR_NUMBER_FORMAT, t::ERROR_STRING_DOUBLE, t::ERROR_CHAR], Style::new(error));
        SyntaxScheme { styles }
    }

    /// Uses family and size of another font for the styles that had those of the old font.
    pub(crate) fn change_base_font(&mut self, old: &Font, new: &Font) {
        for f in self.styles.iter_mut().filter_map(|s| s.font.as_mut()) {
            if f.family() == old.family() && f.size() == old.size() {
                *f = Font::new(new.family(), f.style(), new.size() as f32);
            }
        }
    }

    pub fn style(&self, token_type: TokenType) -> &Style {
        self.styles.get(token_type as usize).unwrap_or(&self.styles[0])
    }
    pub fn style_mut(&mut self, token_type: TokenType) -> &mut Style {
        &mut self.styles[token_type as usize]
    }
    pub fn set_style(&mut self, token_type: TokenType, style: Style) {
        self.styles[token_type as usize] = style;
    }
    pub fn styles(&self) -> &[Style] {
        &self.styles
    }

    /// Parses a string that was created by [`SyntaxScheme::to_comma_separated_string`]. Returns default styles if the string is invalid.
    pub fn from_comma_separated_string(s: &str) -> SyntaxScheme {
        SyntaxScheme::parse(s).unwrap_or_default()
    }
    fn parse(s: &str) -> Option<SyntaxScheme> {
        let parts: Vec<&str> = s.split(',').collect();
        if parts[0] != VERSION || parts.len() != t::COUNT * 7 + 1 {
            return None;
        }
        let color = |s: &str| if s == "-" { Some(None) } else { parse_color(s).map(Some) };
        let mut styles = Vec::with_capacity(t::COUNT);
        for (i, p) in parts[1..].chunks(7).enumerate() {
            if p[0].parse() != Ok(i) || !matches!(p[3], "t" | "f") {
                return None;
            }
            let font = match p[4] {
                "-" => None,
                family => Some(Font::new(family, p[5].parse().ok()?, p[6].parse().ok()?)),
            };
            styles.push(Style { foreground: color(p[1])?, background: color(p[2])?, underline: p[3] == "t", font });
        }
        Some(SyntaxScheme { styles })
    }
    /// All styles in one line, e.g. for preferences.
    pub fn to_comma_separated_string(&self) -> String {
        let color = |c: Option<Color>| c.map_or("-".into(), |c| format!("${:06x}", c.rgb_u32() & 0xffffff));
        let mut r = VERSION.to_string();
        for (i, s) in self.styles.iter().enumerate() {
            r += &format!(",{i},{},{},{},", color(s.foreground), color(s.background), if s.underline { "t" } else { "f" });
            r += &s.font.as_ref().map_or("-,,".into(), |f| format!("{},{},{}", f.family(), f.style(), f.size()));
        }
        r
    }

    /// Loads elements `<style token="RESERVED_WORD" fg="…" bg="…" bold="true" italic="true" underline="true"/>`; other styles have defaults.
    pub fn from_xml(base_font: Option<&Font>, text: &str) -> Result<SyntaxScheme, String> {
        let base_font = base_font.cloned().unwrap_or_else(default_font);
        let mut scheme = SyntaxScheme::new(&base_font);
        let doc = xml::parse(text)?;
        for e in doc.descendants().filter(|n| n.has_tag_name("style")) {
            let Some(token_type) = e.attribute("token").and_then(t::type_by_name) else { continue };
            let style = scheme.style_mut(token_type);
            if let Some(c) = e.attribute("fg") {
                style.foreground = Some(parse_color(c).ok_or_else(|| format!("invalid color '{c}'"))?);
            }
            if let Some(c) = e.attribute("bg") {
                style.background = Some(parse_color(c).ok_or_else(|| format!("invalid color '{c}'"))?);
            }
            if let Some(font_style) = xml::font_style(&e) {
                style.font = Some(base_font.derive_style(font_style));
            }
            if let Some(u) = e.attribute("underline") {
                style.underline = xml::is_true(Some(u));
            }
        }
        Ok(scheme)
    }
}

/// `$rrggbb`, `#rrggbb` or a decimal number
fn parse_color(s: &str) -> Option<Color> {
    let v = match s.strip_prefix(['$', '#']) {
        Some(hex) => i64::from_str_radix(hex, 16).ok()?,
        None => s.parse().ok()?,
    };
    Some(Color::from_rgb_u32(v as u32 & 0xffffff))
}
