//! Generated from `CSSTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const CSS_PROPERTY: i32 = 1;
const CSS_VALUE: i32 = 2;
const CSS_STRING: i32 = 3;
const CSS_CHAR_LITERAL: i32 = 4;
const CSS_C_STYLE_COMMENT: i32 = 5;
const LESS_EOL_COMMENT: i32 = 6;
const INTERNAL_CSS_PROPERTY: i32 = -1;
const INTERNAL_CSS_VALUE: i32 = -2;
const INTERNAL_CSS_STRING: i32 = -(1<<11);
const INTERNAL_CSS_CHAR: i32 = -(2<<11);
const INTERNAL_CSS_MLC: i32 = -(3<<11);

#[derive(Default)]
pub(crate) struct Vars {
    pub css_prev_state: i32,
    pub highlighting_less: bool,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?:(((?:\*)|(?:\.)|(?:((?:((?:([A-Za-z]))|[_]))|[\-])))((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|(?:\.)|(?:([0-9])))*))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(:((?:root)|(?:nth\-child)|(?:nth\-last\-child)|(?:nth\-of\-type)|(?:nth\-last\-of\-type)|(?:first\-child)|(?:last\-child)|(?:first\-of\-type)|(?:last\-of\-type)|(?:only\-child)|(?:only\-of\-type)|(?:empty)|(?:link)|(?:visited)|(?:active)|(?:hover)|(?:focus)|(?:target)|(?:lang)|(?:enabled)|(?:disabled)|(?:checked)|(?::first\-line)|(?::first\-letter)|(?::before)|(?::after)|(?:not))))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#":"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(@(charset|import|namespace|media|document|page|font\-face|keyframes|viewport)))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(@((?:((?:((?:([A-Za-z]))|[_]))|[\-])))((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|(?:\.)|(?:([0-9])))*))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([\-]?(?:([0-9]))+([0-9\.]+)?(pt|pc|in|mm|cm|em|ex|px|ms|s|%)?))|(?:((?:\#)[0-9a-fA-F]+))))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\#)(?:(((?:\*)|(?:\.)|(?:((?:((?:([A-Za-z]))|[_]))|[\-])))((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|(?:\.)|(?:([0-9])))*))))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\{"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[,]"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"'"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\}"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[\+>\~\^\$\|=]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;\(\)\[\]]))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t]+))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:/\*)))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\n"#, action: 16, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([\*]?(?:((?:((?:([A-Za-z]))|[_]))|[\-]))((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|(?:([0-9])))*(:[w]+)?))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(@((?:((?:((?:([A-Za-z]))|[_]))|[\-])))((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|(?:\.)|(?:([0-9])))*))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:((?:(((?:\*)|(?:\.)|(?:((?:((?:([A-Za-z]))|[_]))|[\-])))((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|(?:\.)|(?:([0-9])))*))(?:(:((?:root)|(?:nth\-child)|(?:nth\-last\-child)|(?:nth\-of\-type)|(?:nth\-last\-of\-type)|(?:first\-child)|(?:last\-child)|(?:first\-of\-type)|(?:last\-of\-type)|(?:only\-child)|(?:only\-of\-type)|(?:empty)|(?:link)|(?:visited)|(?:active)|(?:hover)|(?:focus)|(?:target)|(?:lang)|(?:enabled)|(?:disabled)|(?:checked)|(?::first\-line)|(?::first\-letter)|(?::before)|(?::after)|(?:not))))*))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:((?:\&)(?:(((?:\*)|(?:\.)|(?:((?:((?:([A-Za-z]))|[_]))|[\-])))((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|(?:\.)|(?:([0-9])))*))))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\{"#, action: 12, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\}"#, action: 20, kind: Kind::Normal },
        Rule { states: &[1], regex: r#":"#, action: 21, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([ \t]+))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:((?:/\*)))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(?://))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n]"#, action: 7, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(?://))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:((?:((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|[\\/]))*))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"!important"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:((?:((?:((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|[\\/]))*))\())"#, action: 25, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:((?:([\-]?(?:([0-9]))+([0-9\.]+)?(pt|pc|in|mm|cm|em|ex|px|ms|s|%)?))|(?:((?:\#)[0-9a-fA-F]+))))"#, action: 26, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(@((?:((?:((?:([A-Za-z]))|[_]))|[\-])))((?:((?:((?:([A-Za-z]))|[_]))|[\-]))|(?:\.)|(?:([0-9])))*))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"""#, action: 8, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"'"#, action: 9, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\)"#, action: 12, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[;]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[,\.]"#, action: 7, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\}"#, action: 20, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([ \t]+))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:((?:/\*)))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n]"#, action: 7, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 28, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n\\"]+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\\[^\n]?"#, action: 29, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"""#, action: 30, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 31, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^\n\\']+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\\[^\n]?"#, action: 29, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"'"#, action: 32, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 33, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^hwf\n\*]+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|[_]))|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:([0-9])))))?))"#, action: 34, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[hwf]"#, action: 29, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:((?:\*/)))"#, action: 35, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\*"#, action: 29, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 36, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^hwf\n]+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|[_]))|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:([0-9])))))?))"#, action: 37, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[hwf]"#, action: 29, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\n"#, action: 38, kind: Kind::Normal },
    ],
    eof: &[(0, 16), (1, 23), (2, 28), (3, 31), (4, 33), (5, 36), (6, 38)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.css_prev_state = YYINITIAL;
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = CSS_STRING;
        }
        t::LITERAL_CHAR => {
            state = CSS_CHAR_LITERAL;
        }
        t::COMMENT_MULTILINE => {
            state = CSS_C_STYLE_COMMENT;
        }
        INTERNAL_CSS_PROPERTY => {
            state = CSS_PROPERTY;
        }
        INTERNAL_CSS_VALUE => {
            state = CSS_VALUE;
        }
        _ => {
            if initial_token_type < -1024 {
                let mut main: i32 = -(-initial_token_type & !0xff);
                match main {
                    INTERNAL_CSS_CHAR => {
                        state = CSS_CHAR_LITERAL;
                    }
                    INTERNAL_CSS_MLC => {
                        state = CSS_C_STYLE_COMMENT;
                    }
                    _ => {
                        state = CSS_STRING;
                    }
                }
                v.css_prev_state = -initial_token_type & 0xff;
            } else {
                state = YYINITIAL;
            }
        }
    }
    l.start = 0;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::DATA_TYPE);
            false
        }
        1 => {
            l.add(t::RESERVED_WORD);
            false
        }
        2 => {
            l.add(t::REGEX);
            false
        }
        3 => {
            l.add((if v.highlighting_less { t::VARIABLE } else { t::REGEX }));
            false
        }
        4 => {
            l.add((if v.highlighting_less { t::LITERAL_NUMBER_DECIMAL_INT } else { t::IDENTIFIER }));
            false
        }
        5 => {
            l.add((if v.highlighting_less { t::ANNOTATION } else { t::VARIABLE }));
            false
        }
        6 => {
            l.add(t::SEPARATOR);
            l.state = CSS_PROPERTY;
            false
        }
        7 => {
            l.add(t::IDENTIFIER);
            false
        }
        8 => {
            l.start = l.marked - 1;
            v.css_prev_state = l.state;
            l.state = CSS_STRING;
            false
        }
        9 => {
            l.start = l.marked - 1;
            v.css_prev_state = l.state;
            l.state = CSS_CHAR_LITERAL;
            false
        }
        10 => {
            l.add((if v.highlighting_less { t::SEPARATOR } else { t::IDENTIFIER }));
            false
        }
        11 => {
            l.add(t::OPERATOR);
            false
        }
        12 => {
            l.add(t::SEPARATOR);
            false
        }
        13 => {
            l.add(t::WHITESPACE);
            false
        }
        14 => {
            l.start = l.marked - 2;
            v.css_prev_state = l.state;
            l.state = CSS_C_STYLE_COMMENT;
            false
        }
        15 => {
            if v.highlighting_less {
                l.start = l.marked - 2;
                l.state = LESS_EOL_COMMENT;
            } else {
                let mut temp: i32 = (l.start_read + 2);
                l.add_range(l.start_read, (l.start_read + 1), t::IDENTIFIER);
                l.start_read = temp;
            }
            false
        }
        16 => {
            l.add_null_token();
            true
        }
        17 => {
            l.add((if v.highlighting_less { t::VARIABLE } else { t::IDENTIFIER }));
            false
        }
        18 => {
            l.add((if v.highlighting_less { t::RESERVED_WORD } else { t::IDENTIFIER }));
            false
        }
        19 => {
            if v.highlighting_less {
                l.add(t::RESERVED_WORD);
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        20 => {
            l.add(t::SEPARATOR);
            l.state = YYINITIAL;
            false
        }
        21 => {
            l.add(t::OPERATOR);
            l.state = CSS_VALUE;
            false
        }
        22 => {
            if v.highlighting_less {
                v.css_prev_state = l.state;
                l.start = l.marked - 2;
                l.state = LESS_EOL_COMMENT;
            } else {
                let mut temp: i32 = (l.start_read + 2);
                l.add_range(l.start_read, (l.start_read + 1), t::IDENTIFIER);
                l.start_read = temp;
            }
            false
        }
        23 => {
            l.add_end(INTERNAL_CSS_PROPERTY);
            true
        }
        24 => {
            l.add(t::PREPROCESSOR);
            false
        }
        25 => {
            let mut temp: i32 = (l.marked - 2);
            l.add_range(l.start_read, temp, t::FUNCTION);
            l.add_range((l.marked - 1), (l.marked - 1), t::SEPARATOR);
            l.current = l.marked;
            l.start_read = l.current;
            false
        }
        26 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        27 => {
            l.add(t::OPERATOR);
            l.state = CSS_PROPERTY;
            false
        }
        28 => {
            l.add_end(INTERNAL_CSS_VALUE);
            true
        }
        29 => {
            false
        }
        30 => {
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            l.state = v.css_prev_state;
            false
        }
        31 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_end((INTERNAL_CSS_STRING - v.css_prev_state));
            true
        }
        32 => {
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            l.state = v.css_prev_state;
            false
        }
        33 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            l.add_end((INTERNAL_CSS_CHAR - v.css_prev_state));
            true
        }
        34 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        35 => {
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            l.state = v.css_prev_state;
            false
        }
        36 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_end((INTERNAL_CSS_MLC - v.css_prev_state));
            true
        }
        37 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        38 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            match v.css_prev_state {
                CSS_PROPERTY => {
                    l.add_end(INTERNAL_CSS_PROPERTY);
                }
                CSS_VALUE => {
                    l.add_end(INTERNAL_CSS_VALUE);
                }
                _ => {
                    l.add_null_token();
                }
            }
            true
        }
        _ => true,
    }
}

/// Public type for an internal one.
pub(crate) fn standard_type(token_type: i32) -> i32 {
    match token_type {
        INTERNAL_CSS_STRING | INTERNAL_CSS_CHAR => t::LITERAL_STRING_DOUBLE_QUOTE,
        INTERNAL_CSS_MLC => t::COMMENT_MULTILINE,
        _ => token_type,
    }
}
