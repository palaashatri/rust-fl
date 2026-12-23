//! Tokens and their types (`Token` and `TokenTypes`).

use std::ops::Range;

/// Type of a token. Negative values are only used internally at the end of lines.
pub type TokenType = i32;

macro_rules! types {
    ($($(#[$m:meta])* $name:ident = $value:literal,)*) => {
        $($(#[$m])* pub const $name: TokenType = $value;)*
        /// Names of the token types.
        pub const NAMES: &[&str] = &[$(stringify!($name)),*];
    };
}

types! {
    /// Not a token: the end of a line that has no influence on the next line.
    NULL = 0,
    COMMENT_EOL = 1,
    COMMENT_MULTILINE = 2,
    COMMENT_DOCUMENTATION = 3,
    COMMENT_KEYWORD = 4,
    COMMENT_MARKUP = 5,
    RESERVED_WORD = 6,
    RESERVED_WORD_2 = 7,
    FUNCTION = 8,
    LITERAL_BOOLEAN = 9,
    LITERAL_NUMBER_DECIMAL_INT = 10,
    LITERAL_NUMBER_FLOAT = 11,
    LITERAL_NUMBER_HEXADECIMAL = 12,
    LITERAL_STRING_DOUBLE_QUOTE = 13,
    LITERAL_CHAR = 14,
    LITERAL_BACKQUOTE = 15,
    DATA_TYPE = 16,
    VARIABLE = 17,
    REGEX = 18,
    ANNOTATION = 19,
    IDENTIFIER = 20,
    WHITESPACE = 21,
    /// Brackets of all kinds must have this type to be matched.
    SEPARATOR = 22,
    OPERATOR = 23,
    PREPROCESSOR = 24,
    MARKUP_TAG_DELIMITER = 25,
    MARKUP_TAG_NAME = 26,
    MARKUP_TAG_ATTRIBUTE = 27,
    MARKUP_TAG_ATTRIBUTE_VALUE = 28,
    MARKUP_COMMENT = 29,
    MARKUP_DTD = 30,
    MARKUP_PROCESSING_INSTRUCTION = 31,
    MARKUP_CDATA_DELIMITER = 32,
    MARKUP_CDATA = 33,
    MARKUP_ENTITY_REFERENCE = 34,
    ERROR_IDENTIFIER = 35,
    ERROR_NUMBER_FORMAT = 36,
    ERROR_STRING_DOUBLE = 37,
    ERROR_CHAR = 38,
}

/// Number of token types.
pub const COUNT: usize = 39;

/// Whether tokens of a type are comments.
pub fn is_comment(t: TokenType) -> bool {
    (COMMENT_EOL..=COMMENT_MARKUP).contains(&t) || t == MARKUP_COMMENT
}
pub fn is_comment_or_whitespace(t: TokenType) -> bool {
    is_comment(t) || t == WHITESPACE
}

/// A token. The range contains char indices, relative to the beginning of the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub token_type: TokenType,
    pub range: Range<usize>,
    pub hyperlink: bool,
    /// The language within files that contain several ones, e.g. JavaScript in HTML; zero for the main language.
    pub language_index: usize,
}

impl Token {
    pub fn new(token_type: TokenType, range: Range<usize>) -> Token {
        Token { token_type, range, hyperlink: false, language_index: 0 }
    }
    pub fn len(&self) -> usize {
        self.range.len()
    }
    pub fn is_empty(&self) -> bool {
        self.range.is_empty()
    }
    pub fn is_comment(&self) -> bool {
        is_comment(self.token_type)
    }
    pub fn is_whitespace(&self) -> bool {
        self.token_type == WHITESPACE
    }
}

/// Tokens of a line, and the type to start the next line with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineTokens {
    pub tokens: Vec<Token>,
    pub end_type: TokenType,
}

/// Token type for a name like `RESERVED_WORD`.
pub fn type_by_name(name: &str) -> Option<TokenType> {
    NAMES.iter().position(|n| *n == name).map(|i| i as TokenType)
}
