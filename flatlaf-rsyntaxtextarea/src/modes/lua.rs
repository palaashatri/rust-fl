//! Generated from `LuaTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const MLC: i32 = 1;
const LONGSTRING: i32 = 2;
const LINECOMMENT: i32 = 3;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"break|do|else|elseif|end|for|function|goto|if|in|local|nil|repeat|return|then|until|while"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<number>|<name>|<string>|<eof>|NULL"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"_G|_VERSION|assert|collectgarbage|dofile|error|getfenv|getmetatable|ipairs|load|loadfile|loadstring|module|next|pairs|pcall|print|rawequal|rawget|rawset|require|select|setfenv|setmetatable|tonumber|tostring|type|unpack|xpcall"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([']([^'\n]|(?:\\'))*))'))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']([^'\n]|(?:\\'))*))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([^"\n]|(?:\\"))*))["]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([^"\n]|(?:\\"))*))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\[\[)))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\-\-)))(?:((?:\[\[)))))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\-\-)))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]\]]))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;:,\.]))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:\*)|/|(?:\^)|%))|(?:(<|>|(?:<=)|(?:>=)|(?:==)|(?:\~=)))|(?:((?:and)|(?:or)|(?:not)|(?:\#)))|(?:((?:\.\.)))|(?:((?:((?:\.\.)))(?:\.)))))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:[A-Za-z_])((?:[A-Za-z_])|(?:[0-9]))*))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\.)?(?:[0-9])((?:[0-9])|(?:\.))*([eE][\+\-]?)?((?:[A-Za-z_])|(?:[0-9]))*))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 14, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n\]]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:((?:\]\])))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\]]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 20, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:((?:\]\])))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 22, kind: Kind::Normal },
    ],
    eof: &[(0, 4), (1, 18), (2, 20), (3, 22)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::COMMENT_MULTILINE => {
            state = MLC;
            l.start = 0;
        }
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = LONGSTRING;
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
            l.add(t::DATA_TYPE);
            false
        }
        2 => {
            l.add(t::FUNCTION);
            false
        }
        3 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        4 => {
            l.add_null_token();
            true
        }
        5 => {
            l.add(t::WHITESPACE);
            false
        }
        6 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        7 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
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
            l.start = l.marked - 2;
            l.state = LONGSTRING;
            false
        }
        11 => {
            l.start = l.marked - 4;
            l.state = MLC;
            false
        }
        12 => {
            l.start = l.marked - 2;
            l.state = LINECOMMENT;
            false
        }
        13 => {
            l.add(t::SEPARATOR);
            false
        }
        14 => {
            l.add(t::IDENTIFIER);
            false
        }
        15 => {
            l.add(t::OPERATOR);
            false
        }
        16 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        17 => {
            false
        }
        18 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        19 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        20 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        21 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        22 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            true
        }
        _ => true,
    }
}
