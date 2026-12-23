//! Generated from `IniTokenMaker.flex` by `tools/convert_flex.py`.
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
        Rule { states: &[0], regex: r#"(?:([^ \t\n\#;\[=]*))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([=]))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t]+))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\#;][^\n]*))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\[][^\]]*[\]]?))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([^ \t\n\#;\[=]*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([=]))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([ \t]+))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([\#;][^\n]*))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([\[][^\]]*[\]]?))"#, action: 4, kind: Kind::Normal },
    ],
    eof: &[(0, 5), (1, 5)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::DATA_TYPE);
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
            l.add(t::PREPROCESSOR);
            false
        }
        5 => {
            l.add_null_token();
            true
        }
        6 => {
            l.add(t::IDENTIFIER);
            false
        }
        7 => {
            l.start = l.marked;
            l.add(t::OPERATOR);
            false
        }
        _ => true,
    }
}
