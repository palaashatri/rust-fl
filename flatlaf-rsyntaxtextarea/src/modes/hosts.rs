//! Generated from `HostsTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const EOL_COMMENT: i32 = 1;

#[derive(Default)]
pub(crate) struct Vars {
    pub first: bool,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?:([^\# \t\n]+))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t]+))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:\#))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\n"#, action: 3, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n]+"#, action: 4, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:([A-Za-z0-9_\-\.\~]))|[%]))*))(?:([/\$A-Za-z0-9])))?))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 4, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 6, kind: Kind::Normal },
    ],
    eof: &[(0, 3), (1, 6)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.first = true;
    let mut state: i32 = YYINITIAL;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add((if v.first { t::RESERVED_WORD } else { t::IDENTIFIER }));
            v.first = false;
            false
        }
        1 => {
            l.add(t::WHITESPACE);
            false
        }
        2 => {
            l.start = l.marked - 1;
            l.state = EOL_COMMENT;
            false
        }
        3 => {
            l.add_null_token();
            true
        }
        4 => {
            false
        }
        5 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        6 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
