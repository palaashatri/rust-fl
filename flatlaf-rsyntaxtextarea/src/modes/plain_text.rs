//! Generated from `PlainTextTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:([\p{L}\p{Nd}]))|[_\-\.\~]))|[%]))*))(?:([/\$]|(?:([\p{L}\p{Nd}])))))?))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([\p{L}\p{Nd}]))+))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([^\p{L}\p{Nd} \t\n]))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t]+))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 3, kind: Kind::Normal },
    ],
    eof: &[(0, 3)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let state = 0;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add_link(t::IDENTIFIER, true);
            false
        }
        1 => {
            l.add_link(t::IDENTIFIER, false);
            false
        }
        2 => {
            l.add_link(t::WHITESPACE, false);
            false
        }
        3 => {
            l.add_null_token();
            true
        }
        _ => true,
    }
}
