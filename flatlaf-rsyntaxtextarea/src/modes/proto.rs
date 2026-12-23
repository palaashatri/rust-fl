//! Generated from `ProtoTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const MLC: i32 = 1;
const EOL_COMMENT: i32 = 2;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"enum|extend|import|max|message|oneof|option|optional|package|public|repeated|returns|required|reserved|rpc|service|syntax|to|weak"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"double|float|int32|int64|uint32|uint64|sint32|sint64|fixed32|fixed64|sfixed32|sfixed64|bool|string|bytes"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((['](?:((?:([\\][xX](?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))))|(?:([\\](?:([0-7]))(?:([0-7]))(?:([0-7]))))|(?:([\\][abfnrtv\\'"]))|[^\n\x00\\]))*['])|(["](?:((?:([\\][xX](?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))))|(?:([\\](?:([0-7]))(?:([0-7]))(?:([0-7]))))|(?:([\\][abfnrtv\\'"]))|[^\n\x00\\]))*["])))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^'\n]*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(['][^'\n]*))[']))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([1-9](?:([0-9]))*))|(?:(0(?:([0-7]))*))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(0[xX](?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))*))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:([0-9]))+))(?:\.)(?:((?:([0-9]))+))?(?:([eE][\+\-]?(?:([0-9]))+))?)|((?:((?:([0-9]))+))(?:([eE][\+\-]?(?:([0-9]))+))?)|((?:\.)(?:((?:([0-9]))+))(?:([eE][\+\-]?(?:([0-9]))+))?))|(?:inf)|(?:nan))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:([1-9](?:([0-9]))*))|(?:(0[xX](?:((?:([0-9]))|[A-Fa-f]))(?:((?:([0-9]))|[A-Fa-f]))*))|(?:(0(?:([0-7]))*))|(?:(((?:((?:([0-9]))+))(?:\.)(?:((?:([0-9]))+))?(?:([eE][\+\-]?(?:([0-9]))+))?)|((?:((?:([0-9]))+))(?:([eE][\+\-]?(?:([0-9]))+))?)|((?:\.)(?:((?:([0-9]))+))(?:([eE][\+\-]?(?:([0-9]))+))?))|(?:inf)|(?:nan)))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([A-Za-z]))((?:([A-Za-z]))|(?:([0-9]))|_)*))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\*]+"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:([A-Za-z]))|_|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:([0-9])))))?))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(?:\*/))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\*"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 22, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\n]+"#, action: 19, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:([A-Za-z]))|_|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:([0-9])))))?))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 19, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 24, kind: Kind::Normal },
    ],
    eof: &[(0, 3), (1, 22), (2, 24)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = 0;
    match initial_token_type {
        t::COMMENT_MULTILINE => {
            state = MLC;
            l.start = 0;
        }
        _ => {
            state = YYINITIAL;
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
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        3 => {
            l.add_null_token();
            true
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
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        7 => {
            l.add(t::ERROR_CHAR);
            false
        }
        8 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        9 => {
            l.add(t::ERROR_STRING_DOUBLE);
            false
        }
        10 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        11 => {
            l.start = l.marked - 2;
            l.state = EOL_COMMENT;
            false
        }
        12 => {
            l.add(t::SEPARATOR);
            false
        }
        13 => {
            l.add(t::IDENTIFIER);
            false
        }
        14 => {
            l.add(t::OPERATOR);
            false
        }
        15 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        16 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        17 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        18 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        19 => {
            false
        }
        20 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        21 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        22 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        23 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        24 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
