//! Generated from `XMLTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const COMMENT: i32 = 1;
const PI: i32 = 2;
const DTD: i32 = 3;
const INTAG: i32 = 4;
const INATTR_DOUBLE: i32 = 5;
const INATTR_SINGLE: i32 = 6;
const CDATA: i32 = 7;
const INTERNAL_ATTR_DOUBLE: i32 = -1;
const INTERNAL_ATTR_SINGLE: i32 = -2;
const INTERNAL_INTAG: i32 = -3;
const INTERNAL_DTD: i32 = -4;
const INTERNAL_DTD_INTERNAL: i32 = -5;
const INTERNAL_IN_XML_COMMENT: i32 = -(1<<11);

#[derive(Default)]
pub(crate) struct Vars {
    pub complete_close_tags: bool,
    pub in_internal_dtd: bool,
    pub prev_state: i32,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"<!\-\-"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:<!\[CDATA\[)))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<!"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<\?"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<(?:((?:([:A-Z_a-z]))(?:((?:([:A-Z_a-z]))|[\-\.0-9]))*))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:</)(?:((?:([:A-Z_a-z]))(?:((?:([:A-Z_a-z]))|[\-\.0-9]))*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"</"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([^ \t\n<\&]+))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\&][^; \t]*[;]?))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 10, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\-]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:([A-Za-z_0-9\-\.\~]))|[%]))*))(?:([/\$A-Za-z0-9])))?))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-\->"#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-"#, action: 11, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([\n]))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\?]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([\n]))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\?>"#, action: 16, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\?"#, action: 11, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n\[\]<>]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"<!\-\-"#, action: 17, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"<"#, action: 11, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\["#, action: 18, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\]"#, action: 19, kind: Kind::Normal },
        Rule { states: &[3], regex: r#">"#, action: 20, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:([\n]))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([^ \t\n"'=/>]+))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([ \t\x0c]))+"#, action: 10, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"="#, action: 23, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"/"#, action: 24, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"/>"#, action: 25, kind: Kind::Normal },
        Rule { states: &[4], regex: r#">"#, action: 25, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"["]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[']"#, action: 27, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^"]*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"["]"#, action: 29, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^']*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[']"#, action: 29, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[^\]]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"(?:((?:\]\]>)))"#, action: 32, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"\]"#, action: 11, kind: Kind::Normal },
    ],
    eof: &[(0, 7), (1, 14), (2, 15), (3, 21), (4, 28), (5, 30), (6, 31), (7, 33)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.prev_state = YYINITIAL;
    v.in_internal_dtd = false;
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        t::MARKUP_COMMENT => {
            state = COMMENT;
        }
        INTERNAL_DTD => {
            state = DTD;
        }
        INTERNAL_DTD_INTERNAL => {
            state = DTD;
            v.in_internal_dtd = true;
        }
        INTERNAL_ATTR_DOUBLE => {
            state = INATTR_DOUBLE;
        }
        INTERNAL_ATTR_SINGLE => {
            state = INATTR_SINGLE;
        }
        t::MARKUP_PROCESSING_INSTRUCTION => {
            state = PI;
        }
        INTERNAL_INTAG => {
            state = INTAG;
        }
        t::MARKUP_CDATA => {
            state = CDATA;
        }
        _ => {
            if initial_token_type < -1024 {
                let mut main: i32 = -(-initial_token_type & !0xff);
                match main {
                    _ => {
                        state = COMMENT;
                    }
                }
                v.prev_state = -initial_token_type & 0xff;
            } else {
                state = t::NULL;
            }
        }
    }
    l.start = 0;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.start = l.start_read;
            v.prev_state = l.state;
            l.state = COMMENT;
            false
        }
        1 => {
            l.add(t::MARKUP_CDATA_DELIMITER);
            l.start = l.marked;
            l.state = CDATA;
            false
        }
        2 => {
            l.start = l.marked - 2;
            v.in_internal_dtd = false;
            l.state = DTD;
            false
        }
        3 => {
            l.start = l.marked - 2;
            l.state = PI;
            false
        }
        4 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, l.start_read, t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - (count - 1)), (l.marked - 1), t::MARKUP_TAG_NAME);
            l.state = INTAG;
            false
        }
        5 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - (count - 2)), (l.marked - 1), t::MARKUP_TAG_NAME);
            l.state = INTAG;
            false
        }
        6 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = INTAG;
            false
        }
        7 => {
            l.add_null_token();
            true
        }
        8 => {
            l.add(t::IDENTIFIER);
            false
        }
        9 => {
            l.add(t::MARKUP_ENTITY_REFERENCE);
            false
        }
        10 => {
            l.add(t::WHITESPACE);
            false
        }
        11 => {
            false
        }
        12 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            l.add_hyperlink(temp, (l.marked - 1), t::MARKUP_COMMENT);
            l.start = l.marked;
            false
        }
        13 => {
            let mut temp: i32 = l.marked;
            l.add_range(l.start, (l.start_read + 2), t::MARKUP_COMMENT);
            l.start = temp;
            l.state = v.prev_state;
            false
        }
        14 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            l.add_end((INTERNAL_IN_XML_COMMENT - v.prev_state));
            true
        }
        15 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_PROCESSING_INSTRUCTION);
            true
        }
        16 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::MARKUP_PROCESSING_INSTRUCTION);
            false
        }
        17 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_DTD);
            l.start = temp;
            v.prev_state = l.state;
            l.state = COMMENT;
            false
        }
        18 => {
            v.in_internal_dtd = true;
            false
        }
        19 => {
            v.in_internal_dtd = false;
            false
        }
        20 => {
            if !v.in_internal_dtd {
                l.state = YYINITIAL;
                l.add_range(l.start, l.start_read, t::MARKUP_DTD);
            }
            false
        }
        21 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_DTD);
            l.add_end((if v.in_internal_dtd { INTERNAL_DTD_INTERNAL } else { INTERNAL_DTD }));
            true
        }
        22 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE);
            false
        }
        23 => {
            l.add(t::OPERATOR);
            false
        }
        24 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        25 => {
            l.state = YYINITIAL;
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        26 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE;
            false
        }
        27 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE;
            false
        }
        28 => {
            l.add_range(l.start, (l.start_read - 1), INTERNAL_INTAG);
            true
        }
        29 => {
            l.state = INTAG;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        30 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE);
            true
        }
        31 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE);
            true
        }
        32 => {
            let mut temp: i32 = l.start_read;
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_CDATA);
            l.add_range(temp, (l.marked - 1), t::MARKUP_CDATA_DELIMITER);
            false
        }
        33 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_CDATA);
            true
        }
        _ => true,
    }
}
