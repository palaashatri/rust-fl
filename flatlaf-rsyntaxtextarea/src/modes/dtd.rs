//! Generated from `DtdTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const COMMENT: i32 = 1;
const INTAG_START: i32 = 2;
const INTAG_ELEMENT: i32 = 3;
const INTAG_ATTLIST: i32 = 4;
const INTERNAL_INTAG_START: i32 = -1;
const INTERNAL_INTAG_ELEMENT: i32 = -2;
const INTERNAL_INTAG_ATTLIST: i32 = -3;
const INTERNAL_IN_COMMENT: i32 = -(1<<11);

#[derive(Default)]
pub(crate) struct Vars {
    pub prev_state: i32,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"([^ \t\x0c<]+)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<!\-\-"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<!"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\-]+"#, action: 5, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:([A-Za-z_0-9\-\.\~]))|[%]))*))(?:([/\$A-Za-z0-9])))?))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 5, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-\->"#, action: 7, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-"#, action: 5, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([\n]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"((?:ELEMENT))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"((?:ATTLIST))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"([^ \t\x0c>]+)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([ \t\x0c]))+"#, action: 3, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(>)"#, action: 11, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"([^ \t\x0c>]+)"#, action: 13, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:([ \t\x0c]))+"#, action: 3, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(>)"#, action: 11, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"((?:CDATA)|(?:\#IMPLIED)|(?:\#REQUIRED))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"([^ \t\x0c>"']+)"#, action: 13, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"((?:(["][^"]*))["]?)"#, action: 16, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"((?:(['][^']*))[']?)"#, action: 16, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([ \t\x0c]))+"#, action: 3, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(>)"#, action: 11, kind: Kind::Normal },
    ],
    eof: &[(0, 4), (1, 8), (2, 12), (3, 14), (4, 17)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.prev_state = YYINITIAL;
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        INTERNAL_INTAG_START => {
            state = INTAG_START;
        }
        INTERNAL_INTAG_ELEMENT => {
            state = INTAG_ELEMENT;
        }
        INTERNAL_INTAG_ATTLIST => {
            state = INTAG_ATTLIST;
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
            l.add(t::IDENTIFIER);
            false
        }
        1 => {
            l.start = l.start_read;
            v.prev_state = l.state;
            l.state = COMMENT;
            false
        }
        2 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = INTAG_START;
            false
        }
        3 => {
            l.add(t::WHITESPACE);
            false
        }
        4 => {
            l.add_null_token();
            true
        }
        5 => {
            false
        }
        6 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            l.add_hyperlink(temp, (l.marked - 1), t::MARKUP_COMMENT);
            l.start = l.marked;
            false
        }
        7 => {
            let mut temp: i32 = l.marked;
            l.add_range(l.start, (l.start_read + 2), t::MARKUP_COMMENT);
            l.start = temp;
            l.state = v.prev_state;
            false
        }
        8 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            l.add_end((INTERNAL_IN_COMMENT - v.prev_state));
            true
        }
        9 => {
            l.add(t::MARKUP_TAG_NAME);
            l.state = INTAG_ELEMENT;
            false
        }
        10 => {
            l.add(t::MARKUP_TAG_NAME);
            l.state = INTAG_ATTLIST;
            false
        }
        11 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = YYINITIAL;
            false
        }
        12 => {
            l.add_end(INTERNAL_INTAG_START);
            true
        }
        13 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE);
            false
        }
        14 => {
            l.add_end(INTERNAL_INTAG_ELEMENT);
            true
        }
        15 => {
            l.add(t::MARKUP_PROCESSING_INSTRUCTION);
            false
        }
        16 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        17 => {
            l.add_end(INTERNAL_INTAG_ATTLIST);
            true
        }
        _ => true,
    }
}
