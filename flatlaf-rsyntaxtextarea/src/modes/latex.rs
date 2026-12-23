//! Generated from `LatexTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const EOL_COMMENT: i32 = 1;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"([\\](?:((?:((?:([A-Za-z]))|[_]))|(?:([0-9]))|[\-]))+)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"([\\]%)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[\{\}]"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"((?:\\begin\{)(?:((?:((?:([A-Za-z]))|[_]))|(?:([0-9]))|[\-]))+(?:\}))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"((?:\\end\{)(?:((?:((?:([A-Za-z]))|[_]))|(?:([0-9]))|[\-]))+(?:\}))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"%"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\n"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:([A-Za-z]))|[_]))|(?:([0-9]))|[\-]))+|[^\n]"#, action: 8, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n]+"#, action: 9, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|[_]))|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:([0-9])))))?))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 9, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 11, kind: Kind::Normal },
    ],
    eof: &[(0, 7), (1, 11)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::FUNCTION);
            false
        }
        1 => {
            let mut temp: i32 = l.start_read;
            l.add_range(temp, temp, t::SEPARATOR);
            l.add_range((temp + 1), (temp + 1), t::IDENTIFIER);
            false
        }
        2 => {
            l.add(t::SEPARATOR);
            false
        }
        3 => {
            let mut temp: i32 = l.start_read;
            l.add_range(temp, (temp + 5), t::RESERVED_WORD);
            l.add_range((temp + 6), (temp + 6), t::SEPARATOR);
            l.add_range((temp + 7), (l.marked - 2), t::RESERVED_WORD);
            l.add_range((l.marked - 1), (l.marked - 1), t::SEPARATOR);
            false
        }
        4 => {
            let mut temp: i32 = l.start_read;
            l.add_range(temp, (temp + 3), t::RESERVED_WORD);
            l.add_range((temp + 4), (temp + 4), t::SEPARATOR);
            l.add_range((temp + 5), (l.marked - 2), t::RESERVED_WORD);
            l.add_range((l.marked - 1), (l.marked - 1), t::SEPARATOR);
            false
        }
        5 => {
            l.add(t::WHITESPACE);
            false
        }
        6 => {
            l.start = l.marked - 1;
            l.state = EOL_COMMENT;
            false
        }
        7 => {
            l.add_null_token();
            true
        }
        8 => {
            l.add(t::IDENTIFIER);
            false
        }
        9 => {
            false
        }
        10 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        11 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
