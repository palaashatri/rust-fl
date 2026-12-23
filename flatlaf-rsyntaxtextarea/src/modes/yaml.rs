//! Generated from `YamlTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?:([^ \t\n'"\#\-:\?\.\&\*!%@`\(\)\{\}\[\];,\.]+))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t]+))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\-:\?\.\&\*!%@`]))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\#[^\n]*))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']((?:([^\\']))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))))))))*[']))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^'\n]*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(['][^'\n]*))[']))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]((?:([^\\"\n]))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))))))))*["]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\n"#, action: 11, kind: Kind::Normal },
    ],
    eof: &[(0, 11)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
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
            l.add(t::SEPARATOR);
            false
        }
        3 => {
            l.add(t::OPERATOR);
            false
        }
        4 => {
            l.add(t::COMMENT_EOL);
            false
        }
        5 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        6 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        7 => {
            l.add(t::ERROR_CHAR);
            false
        }
        8 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        9 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        10 => {
            l.add(t::ERROR_STRING_DOUBLE);
            false
        }
        11 => {
            l.add_null_token();
            true
        }
        _ => true,
    }
}
