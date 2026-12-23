//! Generated from `DockerTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const CHAR_LITERAL: i32 = 2;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?i:maintainer)|(?i:from)|(?i:onbuild)|(?i:run)|(?i:expose)|(?i:env)|(?i:add)|(?i:copy)|(?i:volume)|(?i:user)|(?i:workdir)|(?i:cmd)|(?i:entrypoint)|(?i:label)|(?i:arg)|(?i:stopsignal)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[A-Za-z])|(?:[0-9])|[_\-\.]))|(?:((?:[A-Za-z])|(?:[0-9])|[_\-\.]))*))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:\[)|(?i:\])"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:\|)|>|(?i:>>)"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"'"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:\#)[^\n]*"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:\n)"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 1, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n\\"]+"#, action: 9, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]?"#, action: 9, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 10, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 11, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\\']+"#, action: 9, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\[^\n]?"#, action: 9, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"'"#, action: 12, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 13, kind: Kind::Normal },
    ],
    eof: &[(0, 8), (1, 11), (2, 13)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::RESERVED_WORD);
            false
        }
        1 => {
            l.add(t::IDENTIFIER);
            false
        }
        2 => {
            l.add(t::WHITESPACE);
            false
        }
        3 => {
            l.add(t::SEPARATOR);
            false
        }
        4 => {
            l.add(t::OPERATOR);
            false
        }
        5 => {
            l.start = l.marked - 1;
            l.state = STRING;
            false
        }
        6 => {
            l.start = l.marked - 1;
            l.state = CHAR_LITERAL;
            false
        }
        7 => {
            l.add(t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        8 => {
            l.add_null_token();
            true
        }
        9 => {
            false
        }
        10 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        11 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        12 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            false
        }
        13 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            true
        }
        _ => true,
    }
}
