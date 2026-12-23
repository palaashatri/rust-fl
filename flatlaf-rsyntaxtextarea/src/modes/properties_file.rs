//! Generated from `PropertiesFileTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const VALUE: i32 = 1;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?:([^=: \t\n\#!]*))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([=:]))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t]+))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\#!][^\n]*))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:('))[^']*(?:('))?"#, action: 5, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^'\{\\]+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:\{)[^\}]*(?:\})?"#, action: 7, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[\\][^\n]"#, action: 6, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[\\]"#, action: 8, kind: Kind::Normal },
    ],
    eof: &[(0, 4), (1, 9)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = VALUE;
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
            l.add(t::RESERVED_WORD);
            false
        }
        1 => {
            l.start = l.marked;
            l.add(t::OPERATOR);
            l.state = VALUE;
            false
        }
        2 => {
            l.add(t::WHITESPACE);
            false
        }
        3 => {
            l.add(t::COMMENT_EOL);
            false
        }
        4 => {
            l.add_null_token();
            true
        }
        5 => {
            l.add_range(l.start, (l.marked - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.start = l.marked;
            false
        }
        6 => {
            false
        }
        7 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_range(temp, (l.marked - 1), t::VARIABLE);
            l.start = l.marked;
            false
        }
        8 => {
            l.add_range(l.start, l.end_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        9 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
