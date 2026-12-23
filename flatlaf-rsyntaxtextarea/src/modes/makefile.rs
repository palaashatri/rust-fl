//! Generated from `MakefileTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const VAR: i32 = 1;

#[derive(Default)]
pub(crate) struct Vars {
    pub var_depths: Vec<bool>,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"addprefix|addsuffix|basename|dir|filter|filter\-out|findstring|firstword|foreach|join|notdir|origin|pathsubst|shell|sort|strip|suffix|wildcard|word|words|ifeq|ifneq|else|endif|define|endef|ifdef|ifndef"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:[A-Za-z])|[_\-\.]))(?:((?:((?:[A-Za-z])|[_\-\.]))|(?:[0-9])))*)):))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[A-Za-z])|[_\-\.]))(?:((?:((?:[A-Za-z])|[_\-\.]))|(?:[0-9])))*))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([']([^'\n]|(?:\\'))*))'))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']([^'\n]|(?:\\'))*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([^"\n]|(?:\\"))*))["]))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([^"\n]|(?:\\"))*))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([`]([^`\n]|(?:\\`))*))`))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([`]([^`\n]|(?:\\`))*))`))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\$\{)))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\$\()))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:\#))[^\n]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([:\+\?]?=))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:[0-9])+))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 3, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\}\)\$\#]+"#, action: 15, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\}"#, action: 16, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\)"#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\$\{"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\$\("#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\$"#, action: 15, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:\#)[^\n]*"#, action: 20, kind: Kind::Normal },
    ],
    eof: &[(0, 1), (1, 21)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let state = 0;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::RESERVED_WORD);
            false
        }
        1 => {
            l.add_null_token();
            true
        }
        2 => {
            l.add(t::PREPROCESSOR);
            false
        }
        3 => {
            l.add(t::IDENTIFIER);
            false
        }
        4 => {
            l.add(t::WHITESPACE);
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
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        8 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        9 => {
            l.add(t::LITERAL_BACKQUOTE);
            false
        }
        10 => {
            if false {
                v.var_depths.clear();
            } else {
                v.var_depths.clear();
            }
            v.var_depths.push(true);
            l.start = l.marked - 2;
            l.state = VAR;
            false
        }
        11 => {
            if false {
                v.var_depths.clear();
            } else {
                v.var_depths.clear();
            }
            v.var_depths.push(false);
            l.start = l.marked - 2;
            l.state = VAR;
            false
        }
        12 => {
            l.add(t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        13 => {
            l.add(t::OPERATOR);
            false
        }
        14 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        15 => {
            false
        }
        16 => {
            if !v.var_depths.is_empty() && v.var_depths.last().copied().unwrap_or(false) {
                v.var_depths.pop();
                if v.var_depths.is_empty() {
                    l.add_range(l.start, l.start_read, t::VARIABLE);
                    l.state = YYINITIAL;
                }
            }
            false
        }
        17 => {
            if !v.var_depths.is_empty() && !v.var_depths.last().copied().unwrap_or(false) {
                v.var_depths.pop();
                if v.var_depths.is_empty() {
                    l.add_range(l.start, l.start_read, t::VARIABLE);
                    l.state = YYINITIAL;
                }
            }
            false
        }
        18 => {
            v.var_depths.push(true);
            false
        }
        19 => {
            v.var_depths.push(false);
            false
        }
        20 => {
            let mut temp1: i32 = l.start_read;
            let mut temp2: i32 = l.marked;
            l.add_range(l.start, (l.start_read - 1), t::VARIABLE);
            l.add_range(temp1, (temp2 - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        21 => {
            l.add_range(l.start, (l.start_read - 1), t::VARIABLE);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
