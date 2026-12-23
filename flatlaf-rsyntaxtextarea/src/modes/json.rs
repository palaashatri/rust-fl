//! Generated from `JsonTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const EOL_COMMENT: i32 = 1;

#[derive(Default)]
pub(crate) struct Vars {
    pub highlight_eol_comments: bool,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"null"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]((?:([^\\"\n]))|(?:((?:\\)(([btnfr"\\/])|(?:(u(?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))))))))*["]))([ \t\x0c]*):"#, action: 1, kind: Kind::Lookahead },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^" \t\x0c\[\]\{\}:,0-9\-/]))(?:((?:([^" \t\x0c\[\]\{\}:,0-9\-/]))|(?:([0-9]))|[\-]))*))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]+))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]((?:([^\\"\n]))|(?:((?:\\)(([btnfr"\\/])|(?:(u(?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))))))))*["]))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\{\}\[\]]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([:,]))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\-)?(?:([0-9]))+))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\-)?(?:([0-9]))+))((?:\.)((?:([0-9]))+))?([eE][\+\-]?(?:([0-9]))+)?))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"/"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\n"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 3, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n]+"#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:([0-9])))))?))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 15, kind: Kind::Normal },
    ],
    eof: &[(0, 12), (1, 15)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    l.start = 0;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::RESERVED_WORD);
            false
        }
        1 => {
            l.add(t::VARIABLE);
            false
        }
        2 => {
            l.add(t::LITERAL_BOOLEAN);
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
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        6 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        7 => {
            l.add(t::ERROR_STRING_DOUBLE);
            false
        }
        8 => {
            l.add(t::SEPARATOR);
            false
        }
        9 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        10 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        11 => {
            if v.highlight_eol_comments {
                l.start = l.marked - 2;
                l.state = EOL_COMMENT;
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        12 => {
            l.add_null_token();
            true
        }
        13 => {
            false
        }
        14 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        15 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
