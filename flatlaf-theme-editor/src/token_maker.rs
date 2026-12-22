//! Splits lines of FlatLaf properties files into tokens (port of `FlatThemeTokenMaker`).

use std::ops::Range;

/// Type of a token. The numbers are the same as in RSyntaxTextArea.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TokenType {
    Comment = 1,
    ReservedWord = 6,
    Function = 8,
    Boolean = 9,
    Number = 10,
    Color = 12,
    String = 13,
    /// `{variable}`
    Type = 16,
    Variable = 17,
    Property = 20,
    Whitespace = 21,
    Separator = 22,
    Operator = 23,
}

impl TokenType {
    /// Whether occurrences of tokens of this type are marked.
    pub fn is_mark_occurrences(self) -> bool {
        matches!(self, TokenType::Property | TokenType::Variable | TokenType::Color | TokenType::Function | TokenType::Type)
    }
}

/// A token. The range is relative to the beginning of the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub token_type: TokenType,
    pub range: Range<usize>,
}

/// State at the beginning of a line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineState {
    #[default]
    Key,
    /// The value of the previous line is continued.
    Value,
}

const FUNCTIONS: &[&str] = &[
    // general functions
    "if", "lazy", //
    // color functions
    "systemColor", "rgba", "hsl", "hsla", "lighten", "darken", "saturate", "desaturate", "fadein", "fadeout", "fade", "spin",
    "changeHue", "changeSaturation", "changeLightness", "changeAlpha", "mix", "tint", "shade", "contrast", "over", //
    // border functions
    "empty", "line", "matte",
];

/// `null` and color function options
const RESERVED_WORDS: &[&str] = &["null", "relative", "derived", "autoInverse", "noAutoInverse", "rgb", "lrgb", "oklab"];

fn word_type(word: &[char]) -> Option<TokenType> {
    let is = |w: &&str| w.len() == word.len() && w.chars().eq(word.iter().copied());
    if FUNCTIONS.iter().any(|w| is(&w)) {
        Some(TokenType::Function)
    } else if RESERVED_WORDS.iter().any(|w| is(&w)) {
        Some(TokenType::ReservedWord)
    } else if ["true", "false"].iter().any(|w| is(&w)) {
        Some(TokenType::Boolean)
    } else {
        None
    }
}

fn is_space(ch: char) -> bool {
    ch == ' ' || ch == '\t' || ch == '\x0c'
}

fn is_property_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '.' || ch == '_' || ch == '-'
}

struct Tokens<'a> {
    line: &'a [char],
    tokens: Vec<Token>,
}

impl Tokens<'_> {
    fn add(&mut self, range: Range<usize>, token_type: TokenType) {
        if !range.is_empty() {
            self.tokens.push(Token { token_type, range });
        }
    }

    /// End of the run of chars that starts at an index.
    fn run(&self, start: usize, f: impl Fn(char) -> bool) -> usize {
        self.line[start..].iter().position(|&c| !f(c)).map_or(self.line.len(), |i| start + i)
    }

    fn key(&mut self) -> LineState {
        let n = self.line.len();
        let mut i = 0;
        while i < n {
            let ch = self.line[i];
            if is_space(ch) {
                let end = self.run(i, is_space);
                self.add(i..end, TokenType::Whitespace);
                i = end;
            } else if ch == '#' || ch == '!' {
                self.add(i..n, TokenType::Comment);
                i = n;
            } else if ch == '=' || ch == ':' {
                self.add(i..i + 1, TokenType::Operator);
                return self.value(i + 1);
            } else {
                let end = self.run(i, |c| !is_space(c) && !matches!(c, '=' | ':' | '#' | '!'));
                self.add(i..end, if ch == '@' { TokenType::Variable } else { TokenType::Property });
                i = end;
            }
        }
        LineState::Key
    }

    fn value(&mut self, start: usize) -> LineState {
        let n = self.line.len();
        let mut i = start;
        let mut continued = false;
        while i < n {
            continued = false;
            if self.line[i] == '{' {
                let end = self.line[i..].iter().position(|&c| c == '}').map_or(n, |p| i + p + 1);
                self.add(i..end, TokenType::Type);
                i = end;
            } else {
                let end = self.run(i, |c| c != '{');
                self.value_part(i..end);
                let backslashes = self.line[i..end].iter().rev().take_while(|&&c| c == '\\').count();
                continued = end == n && backslashes % 2 == 1;
                i = end;
            }
        }
        if continued {
            LineState::Value
        } else {
            LineState::Key
        }
    }

    fn value_part(&mut self, range: Range<usize>) {
        let mut current: Option<TokenType> = None;
        let mut token_start = range.start;
        let mut parenthesis_level = 0;
        for i in range.clone() {
            let ch = self.line[i];
            let new = if ch <= ' ' {
                TokenType::Whitespace
            } else if ch == '#' || (current == Some(TokenType::Color) && ch.is_ascii_hexdigit()) {
                TokenType::Color
            } else if ch == '$' || (current == Some(TokenType::Property) && is_property_char(ch)) {
                TokenType::Property
            } else if ch == '@' || (current == Some(TokenType::Variable) && is_property_char(ch)) {
                TokenType::Variable
            } else if current != Some(TokenType::String) && (ch.is_ascii_digit() || (current == Some(TokenType::Number) && ch == '.')) {
                TokenType::Number
            } else if matches!(ch, ',' | '"' | '%') {
                TokenType::Operator
            } else if ch == '(' || ch == ')' {
                TokenType::Separator // necessary for bracket matching
            } else {
                TokenType::String
            };
            match current {
                None => current = Some(new),
                Some(c) if c != new => {
                    self.add_value(token_start..i, c, parenthesis_level);
                    current = Some(new);
                    token_start = i;
                }
                _ => {}
            }
            match ch {
                '(' => parenthesis_level += 1,
                ')' => parenthesis_level -= 1,
                _ => {}
            }
        }
        if let Some(c) = current {
            self.add_value(token_start..range.end, c, parenthesis_level);
        }
    }

    fn add_value(&mut self, mut range: Range<usize>, mut token_type: TokenType, parenthesis_level: i32) {
        if token_type == TokenType::Property && self.line[range.start] == '$' {
            // separate '$' from property token for mark occurrences to work
            self.add(range.start..range.start + 1, TokenType::Operator);
            range.start += 1;
        } else if token_type == TokenType::String {
            // check for reserved words, functions, etc
            if let Some(t) = word_type(&self.line[range.clone()]) {
                token_type = t;
            } else if parenthesis_level > 0 {
                // assume property reference if in function parameters
                token_type = TokenType::Property;
            }
        }
        self.add(range, token_type);
    }
}

/// Splits a line (without line break). Returns the tokens and the state for the next line.
pub fn tokenize_line(line: &[char], state: LineState) -> (Vec<Token>, LineState) {
    let mut t = Tokens { line, tokens: Vec::new() };
    let state = match state {
        LineState::Key => t.key(),
        LineState::Value => t.value(0),
    };
    (t.tokens, state)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares with tokens that were created by the original token maker
    /// (`type:offset:text` separated with `|`).
    fn check(name: &str, text: &str, expected: &str) {
        let mut state = LineState::Key;
        let mut offset = 0;
        let mut expected = expected.lines();
        for (i, line) in text.split('\n').enumerate() {
            let chars: Vec<char> = line.chars().collect();
            let (tokens, next) = tokenize_line(&chars, state);
            let actual: Vec<_> = tokens
                .iter()
                .map(|t| format!("{}:{}:{}", t.token_type as u8, offset + t.range.start, chars[t.range.clone()].iter().collect::<String>().replace('\t', "\\t")))
                .collect();
            // ignore empty tokens
            let expected: Vec<_> = expected.next().unwrap_or("").split('|').filter(|t| t.splitn(3, ':').nth(2).is_some_and(|text| !text.is_empty())).collect();
            assert_eq!(actual, expected, "{name}:{}: {line}", i + 1);
            state = next;
            offset += chars.len() + 1;
        }
    }

    macro_rules! check {
        ($file:expr, $tokens:literal) => {
            check($tokens, include_str!($file), include_str!(concat!("../tests/tokens/", $tokens, ".properties.tok")))
        };
    }

    #[test]
    fn edge_cases() {
        check!("../tests/tokens/edge-cases-1.properties", "edge-cases-1");
        check!("../tests/tokens/edge-cases-2.properties", "edge-cases-2");
        check!("../tests/tokens/edge-cases-3.properties", "edge-cases-3");
    }

    #[test]
    fn theme_files() {
        check!("../theme-editor-test.properties", "theme-editor-test");
        check!("../theme-editor-test-color-function-preview.properties", "theme-editor-test-color-function-preview");
        check("FlatLaf", flatlaf::laf::resources::core_properties("FlatLaf").unwrap(), include_str!("../tests/tokens/FlatLaf.properties.tok"));
    }
}
