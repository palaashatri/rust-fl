//! Generated from `CsvTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const INTERNAL_STRING: i32 = -(1<<11);

#[derive(Default)]
pub(crate) struct Vars {
    pub even_odd: i32,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"""#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[,]"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^,"\n]+"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\n"#, action: 3, kind: Kind::Normal },
        Rule { states: &[1], regex: r#""""#, action: 4, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^"\n]+"#, action: 4, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 5, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 6, kind: Kind::Normal },
    ],
    eof: &[(0, 3), (1, 6)],
};

fn add_even_or_odd_column_token0(l: &mut Lexer, v: &mut Vars) {
    add_even_or_odd_column_token2(l, v, l.start_read, (l.marked - 1));
}

fn add_even_or_odd_column_token2(l: &mut Lexer, v: &mut Vars, start: i32, end: i32) {
    l.add_range(start, end, (if v.even_odd == 0 { t::IDENTIFIER } else { t::DATA_TYPE }));
}

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    v.even_odd = 0;
    if initial_token_type < -1024 {
        state = STRING;
        v.even_odd = initial_token_type & 1;
        l.start = 0;
    }
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.start = l.marked - 1;
            l.state = STRING;
            false
        }
        1 => {
            l.add(t::OPERATOR);
            v.even_odd = ((v.even_odd + 1) & 1);
            false
        }
        2 => {
            add_even_or_odd_column_token0(l, v);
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
            l.state = YYINITIAL;
            add_even_or_odd_column_token2(l, v, l.start, l.start_read);
            false
        }
        6 => {
            add_even_or_odd_column_token2(l, v, l.start, l.end_read);
            l.add_end((INTERNAL_STRING | v.even_odd));
            true
        }
        _ => true,
    }
}

/// Public type for an internal one.
pub(crate) fn standard_type(token_type: i32) -> i32 {
    match token_type {
        INTERNAL_STRING => t::LITERAL_STRING_DOUBLE_QUOTE,
        _ => token_type,
    }
}
