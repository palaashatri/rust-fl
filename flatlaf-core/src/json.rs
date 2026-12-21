//! Minimal JSON parser (port of `com.formdev.flatlaf.json`).
//!
//! Like the Java version, all scalar values (strings, numbers, booleans, null)
//! are returned as strings; objects preserve key order.

use indexmap::IndexMap;
use std::fmt;

/// A parsed JSON value.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    /// A string, number, boolean (`"true"`/`"false"`) or null (`"null"`).
    Str(String),
    Array(Vec<Json>),
    Object(IndexMap<String, Json>),
}

impl Json {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_object(&self) -> Option<&IndexMap<String, Json>> {
        match self {
            Json::Object(m) => Some(m),
            _ => None,
        }
    }
    pub fn as_array(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Array(a) => Some(a),
            _ => None,
        }
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        self.as_object().and_then(|m| m.get(key))
    }
}

/// A JSON parse error with location.
#[derive(Clone, Debug, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}:{}", self.message, self.line, self.column)
    }
}

impl std::error::Error for ParseError {}

/// Parses a JSON document.
pub fn parse(text: &str) -> Result<Json, ParseError> {
    let mut p = Parser { chars: text.chars().collect(), pos: 0, line: 1, line_offset: 0 };
    p.skip_ws()?;
    let v = p.read_value()?;
    p.skip_ws()?;
    if p.pos < p.chars.len() {
        return Err(p.error("Unexpected character"));
    }
    Ok(v)
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    line_offset: usize,
}

impl Parser {
    fn error(&self, msg: &str) -> ParseError {
        ParseError { message: msg.to_string(), line: self.line, column: self.pos - self.line_offset, offset: self.pos }
    }
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn next(&mut self) -> Option<char> {
        let c = self.chars.get(self.pos).copied();
        if let Some(ch) = c {
            self.pos += 1;
            if ch == '\n' {
                self.line += 1;
                self.line_offset = self.pos;
            }
        }
        c
    }
    fn skip_ws(&mut self) -> Result<(), ParseError> {
        loop {
            match self.peek() {
                Some(' ' | '\t' | '\n' | '\r') => {
                    self.next();
                }
                // comments are tolerated (some IntelliJ theme files contain them)
                Some('/') if self.chars.get(self.pos + 1) == Some(&'/') => {
                    while let Some(c) = self.next() {
                        if c == '\n' {
                            break;
                        }
                    }
                }
                Some('/') if self.chars.get(self.pos + 1) == Some(&'*') => {
                    self.next();
                    self.next();
                    loop {
                        match self.next() {
                            None => return Err(self.error("Unterminated comment")),
                            Some('*') if self.peek() == Some('/') => {
                                self.next();
                                break;
                            }
                            _ => {}
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }
    fn expect(&mut self, c: char) -> Result<(), ParseError> {
        if self.peek() == Some(c) {
            self.next();
            Ok(())
        } else {
            Err(self.error(&format!("Expected '{}'", c)))
        }
    }
    fn read_value(&mut self) -> Result<Json, ParseError> {
        match self.peek() {
            Some('n') => self.read_literal("null"),
            Some('t') => self.read_literal("true"),
            Some('f') => self.read_literal("false"),
            Some('"') => Ok(Json::Str(self.read_string()?)),
            Some('[') => self.read_array(),
            Some('{') => self.read_object(),
            Some('-' | '0'..='9') => self.read_number(),
            _ => Err(self.error("Expected value")),
        }
    }
    fn read_literal(&mut self, lit: &str) -> Result<Json, ParseError> {
        for c in lit.chars() {
            if self.next() != Some(c) {
                return Err(self.error(&format!("Expected '{}'", c)));
            }
        }
        Ok(Json::Str(lit.to_string()))
    }
    fn read_array(&mut self) -> Result<Json, ParseError> {
        self.next();
        let mut arr = Vec::new();
        self.skip_ws()?;
        if self.peek() == Some(']') {
            self.next();
            return Ok(Json::Array(arr));
        }
        loop {
            self.skip_ws()?;
            arr.push(self.read_value()?);
            self.skip_ws()?;
            match self.next() {
                Some(',') => {
                    // tolerate trailing comma
                    self.skip_ws()?;
                    if self.peek() == Some(']') {
                        self.next();
                        return Ok(Json::Array(arr));
                    }
                }
                Some(']') => return Ok(Json::Array(arr)),
                _ => return Err(self.error("Expected ',' or ']'")),
            }
        }
    }
    fn read_object(&mut self) -> Result<Json, ParseError> {
        self.next();
        let mut map = IndexMap::new();
        self.skip_ws()?;
        if self.peek() == Some('}') {
            self.next();
            return Ok(Json::Object(map));
        }
        loop {
            self.skip_ws()?;
            if self.peek() != Some('"') {
                return Err(self.error("Expected name"));
            }
            let name = self.read_string()?;
            self.skip_ws()?;
            self.expect(':')?;
            self.skip_ws()?;
            let v = self.read_value()?;
            // like Java LinkedHashMap.put: replaces value, keeps original position
            map.insert(name, v);
            self.skip_ws()?;
            match self.next() {
                Some(',') => {
                    self.skip_ws()?;
                    if self.peek() == Some('}') {
                        self.next();
                        return Ok(Json::Object(map));
                    }
                }
                Some('}') => return Ok(Json::Object(map)),
                _ => return Err(self.error("Expected ',' or '}'")),
            }
        }
    }
    fn read_string(&mut self) -> Result<String, ParseError> {
        self.next(); // opening quote
        let mut s = String::new();
        loop {
            match self.next() {
                None => return Err(self.error("Unexpected end of input")),
                Some('"') => return Ok(s),
                Some('\\') => match self.next() {
                    Some('"') => s.push('"'),
                    Some('/') => s.push('/'),
                    Some('\\') => s.push('\\'),
                    Some('b') => s.push('\u{8}'),
                    Some('f') => s.push('\u{c}'),
                    Some('n') => s.push('\n'),
                    Some('r') => s.push('\r'),
                    Some('t') => s.push('\t'),
                    Some('u') => {
                        let mut code = 0u32;
                        for _ in 0..4 {
                            let c = self.next().ok_or_else(|| self.error("Expected hexadecimal digit"))?;
                            code = code * 16 + c.to_digit(16).ok_or_else(|| self.error("Expected hexadecimal digit"))?;
                        }
                        // handle surrogate pairs
                        if (0xd800..0xdc00).contains(&code) && self.peek() == Some('\\') && self.chars.get(self.pos + 1) == Some(&'u') {
                            self.next();
                            self.next();
                            let mut low = 0u32;
                            for _ in 0..4 {
                                let c = self.next().ok_or_else(|| self.error("Expected hexadecimal digit"))?;
                                low = low * 16 + c.to_digit(16).ok_or_else(|| self.error("Expected hexadecimal digit"))?;
                            }
                            code = 0x10000 + ((code - 0xd800) << 10) + (low - 0xdc00);
                        }
                        s.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    _ => return Err(self.error("Expected valid escape sequence")),
                },
                Some(c) if (c as u32) < 0x20 => return Err(self.error("Expected valid string character")),
                Some(c) => s.push(c),
            }
        }
    }
    fn read_number(&mut self) -> Result<Json, ParseError> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.next();
        }
        let mut digits = 0;
        while matches!(self.peek(), Some('0'..='9')) {
            self.next();
            digits += 1;
        }
        if digits == 0 {
            return Err(self.error("Expected digit"));
        }
        if self.peek() == Some('.') {
            self.next();
            while matches!(self.peek(), Some('0'..='9')) {
                self.next();
            }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.next();
            if matches!(self.peek(), Some('+' | '-')) {
                self.next();
            }
            while matches!(self.peek(), Some('0'..='9')) {
                self.next();
            }
        }
        Ok(Json::Str(self.chars[start..self.pos].iter().collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_basic() {
        let j = parse(r#"{ "name": "x", "dark": true, "n": 1.5, "arr": [1, null], "o": {"a": "b"} }"#).unwrap();
        assert_eq!(j.get("name").unwrap().as_str(), Some("x"));
        assert_eq!(j.get("dark").unwrap().as_str(), Some("true"));
        assert_eq!(j.get("n").unwrap().as_str(), Some("1.5"));
        assert_eq!(j.get("arr").unwrap().as_array().unwrap().len(), 2);
        assert_eq!(j.get("o").unwrap().get("a").unwrap().as_str(), Some("b"));
    }
}
