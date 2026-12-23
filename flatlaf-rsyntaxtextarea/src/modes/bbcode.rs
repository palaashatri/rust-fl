//! Generated from `BBCodeTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const INTAG: i32 = 1;
const INTERNAL_INTAG: i32 = -1;

#[derive(Default)]
pub(crate) struct Vars {
    pub complete_close_tags: bool,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?:([^ \t\x0c\n\[]+))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]+))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\["#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\[/"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"/"#, action: 4, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(b|i|u|s|(?:size)|(?:color)|(?:center)|(?:quote)|(?:url)|(?:img)|(?:ul)|(?:li)|(?:ol)|(?:youtube)|(?:gvideo)))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([^ \t\x0c\n\[\]/=]+))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([ \t\x0c]+))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"="#, action: 7, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"/\]"#, action: 8, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\]"#, action: 8, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n]"#, action: 0, kind: Kind::Normal },
    ],
    eof: &[(0, 3), (1, 9)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        INTERNAL_INTAG => {
            state = INTAG;
            l.start = 0;
        }
        _ => {
            state = t::NULL;
        }
    }
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::IDENTIFIER);
            false
        }
        1 => {
            l.add(t::WHITESPACE);
            false
        }
        2 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = INTAG;
            false
        }
        3 => {
            l.add_null_token();
            true
        }
        4 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        5 => {
            l.add(t::MARKUP_TAG_NAME);
            false
        }
        6 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE);
            false
        }
        7 => {
            l.add(t::OPERATOR);
            false
        }
        8 => {
            l.state = YYINITIAL;
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        9 => {
            l.add_range(l.marked, l.marked, INTERNAL_INTAG);
            true
        }
        _ => true,
    }
}
