//! Generated from `RustTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const BYTE_STRING_LITERAL: i32 = 2;
const RAW_STRING_LITERAL: i32 = 3;
const RAW_BYTE_STRING_LITERAL: i32 = 3;
const MLC: i32 = 4;
const DOCCOMMENT: i32 = 5;
const EOL_COMMENT: i32 = 6;
const LINE_DOCCOMMENT: i32 = 7;
const INTERNAL_IN_STRING_INVALID: i32 = -1;
const INTERNAL_IN_STRING_VALID: i32 = -2;
const INTERNAL_IN_BYTE_STRING_INVALID: i32 = -3;
const INTERNAL_IN_BYTE_STRING_VALID: i32 = -4;
const INTERNAL_IN_RAW_STRING_INVALID: i32 = -(1<<11);
const INTERNAL_IN_RAW_STRING_VALID: i32 = -(2<<11);
const INTERNAL_IN_RAW_BYTE_STRING_INVALID: i32 = -(3<<11);
const INTERNAL_IN_RAW_BYTE_STRING_VALID: i32 = -(4<<11);

#[derive(Default)]
pub(crate) struct Vars {
    pub valid_string: bool,
    pub pound_count: i32,
    pub delimiter: String,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"_|abstract|alignof|as|become|box|break|const|continue|crate|do|dyn|else|enum|extern|final|fn|for|if|impl|in|let|loop|macro|match|mod|move|mut|offsetof|override|priv|proc|pub|pure|ref|self|sizeof|static|struct|super|trait|type|typeof|union|unsafe|unsized|use|virtual|where|while|yield"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"return"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"i8|u8|i16|u16|i32|u32|i64|u64|i128|u128|isize|usize|f32|f64|bool|char|str|tup"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([\p{L}\p{Nl}\p{Sc}\p{Pc}]))(?:([\p{L}\p{Nl}\p{Sc}\p{Pc}\p{Nd}\p{Mn}\p{Mc}\p{Cf}\x00-\x08\x0e-\x1b\x7f-\u{9f}]|((?:\\)(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']((?:([^\\']))|(?:((?:\\)(([bstnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))))))))[']))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^'\n]*))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(['][^'\n]*))[']))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"["]"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"b["]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"r[\#]*["]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"br[\#]*["]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"/\*\*/"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*\*))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:///))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:([1-9]))(?:((?:((?:(0|(?:([1-9]))))|[_]))*(?:(0|(?:([1-9]))))))?)|0))[lL]?))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(0[bB](?:((?:([0-1]))((?:((?:([0-1]))|[_]))*(?:([0-1])))?))))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))((?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))|[_]))*(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))?)))|((?:((?:((?:([0-7]))|[_]))*(?:([0-7]))))))))[lL]?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:([1-9]))))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))|(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?)))))))|(?:((?:(0|(?:([1-9]))))+(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))|((?:(0|(?:([1-9]))))+[fFdD])))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:([1-9]))(?:((?:((?:(0|(?:([1-9]))))|[_]))*(?:(0|(?:([1-9]))))))?)|0))[lL]?))|(?:((?:(0(([xX](?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))((?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))|[_]))*(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))?)))|((?:((?:((?:([0-7]))|[_]))*(?:([0-7]))))))))[lL]?))|(?:((?:((?:(0|(?:([1-9]))))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))|(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?)))))))|(?:((?:(0|(?:([1-9]))))+(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))|((?:(0|(?:([1-9]))))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 25, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\\"]+"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\x(?:((?:(0|(?:([1-9]))))|[A-Fa-f])){2}"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\x"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\u(?:((?:(0|(?:([1-9]))))|[A-Fa-f])){4}"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\u"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 28, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\\"]+"#, action: 26, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\x(?:((?:(0|(?:([1-9]))))|[A-Fa-f])){2}"#, action: 26, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\x"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\u"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\[^\n]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\"#, action: 26, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"""#, action: 28, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^"]+"#, action: 26, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"["][\#]*"#, action: 31, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^"]+"#, action: 26, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"["][\#]*"#, action: 31, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^hwf\n\*]+"#, action: 26, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 34, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[hwf]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:(?:\*/))"#, action: 35, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\*"#, action: 26, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 36, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^hwf\n\*]+"#, action: 26, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 37, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[hwf]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 38, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:(?:\*/))"#, action: 39, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\*"#, action: 26, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^hwf]+"#, action: 26, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 41, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[hwf]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[^hwf]+"#, action: 26, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 43, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[hwf]"#, action: 26, kind: Kind::Normal },
    ],
    eof: &[(0, 4), (1, 29), (2, 30), (3, 32), (4, 36), (5, 40), (6, 42), (7, 44)],
};

fn add_raw_string_literal_end_token1(l: &mut Lexer, v: &mut Vars, end_token_state: i32) {
    l.add_end((end_token_state - v.pound_count));
}

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.valid_string = true;
    v.pound_count = 0;
    let mut state: i32 = 0;
    match initial_token_type {
        INTERNAL_IN_BYTE_STRING_INVALID => {
            state = BYTE_STRING_LITERAL;
            v.valid_string = false;
        }
        INTERNAL_IN_BYTE_STRING_VALID => {
            state = BYTE_STRING_LITERAL;
        }
        INTERNAL_IN_STRING_INVALID => {
            state = STRING;
            v.valid_string = false;
        }
        INTERNAL_IN_STRING_VALID => {
            state = STRING;
        }
        t::COMMENT_MULTILINE => {
            state = MLC;
        }
        t::COMMENT_DOCUMENTATION => {
            state = DOCCOMMENT;
        }
        _ => {
            if initial_token_type < -1024 {
                let mut main: i32 = -(-initial_token_type & 0x0000ff00);
                match main {
                    INTERNAL_IN_RAW_STRING_VALID => {
                        state = RAW_STRING_LITERAL;
                        v.pound_count = -initial_token_type & 0xff;
                        v.delimiter = create_delimiter(v.pound_count, '"');
                    }
                    INTERNAL_IN_RAW_BYTE_STRING_INVALID => {
                        state = RAW_BYTE_STRING_LITERAL;
                        v.valid_string = false;
                        v.pound_count = -initial_token_type & 0xff;
                        v.delimiter = create_delimiter(v.pound_count, '"');
                    }
                    INTERNAL_IN_RAW_BYTE_STRING_VALID => {
                        state = RAW_BYTE_STRING_LITERAL;
                        v.pound_count = -initial_token_type & 0xff;
                        v.delimiter = create_delimiter(v.pound_count, '"');
                    }
                    _ => {
                        state = RAW_STRING_LITERAL;
                        v.valid_string = false;
                        v.pound_count = -initial_token_type & 0xff;
                        v.delimiter = create_delimiter(v.pound_count, '"');
                    }
                }
            } else {
                state = YYINITIAL;
            }
        }
    }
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
            l.add(t::RESERVED_WORD_2);
            false
        }
        2 => {
            l.add(t::DATA_TYPE);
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
            l.add(t::IDENTIFIER);
            false
        }
        6 => {
            l.add(t::WHITESPACE);
            false
        }
        7 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        8 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        9 => {
            l.add(t::ERROR_CHAR);
            false
        }
        10 => {
            l.start = l.marked - 1;
            v.valid_string = true;
            l.state = STRING;
            false
        }
        11 => {
            l.start = l.marked - 2;
            v.valid_string = true;
            l.state = BYTE_STRING_LITERAL;
            false
        }
        12 => {
            l.start = (l.marked - l.length());
            v.valid_string = true;
            v.pound_count = (l.length() - 2);
            v.delimiter = create_delimiter(v.pound_count, '#');
            l.state = RAW_STRING_LITERAL;
            false
        }
        13 => {
            l.start = (l.marked - l.length());
            v.valid_string = true;
            v.pound_count = (l.length() - 3);
            v.delimiter = create_delimiter(v.pound_count, '#');
            l.state = RAW_BYTE_STRING_LITERAL;
            false
        }
        14 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        15 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        16 => {
            l.start = l.marked - 3;
            l.state = DOCCOMMENT;
            false
        }
        17 => {
            l.start = l.marked - 2;
            l.state = EOL_COMMENT;
            false
        }
        18 => {
            l.start = l.marked - 3;
            l.state = LINE_DOCCOMMENT;
            false
        }
        19 => {
            l.add(t::SEPARATOR);
            false
        }
        20 => {
            l.add(t::OPERATOR);
            false
        }
        21 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        22 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        23 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        24 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        25 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        26 => {
            false
        }
        27 => {
            v.valid_string = false;
            false
        }
        28 => {
            let mut typ: i32 = (if v.valid_string { t::LITERAL_STRING_DOUBLE_QUOTE } else { t::ERROR_STRING_DOUBLE });
            l.add_range(l.start, l.start_read, typ);
            l.state = YYINITIAL;
            false
        }
        29 => {
            if v.valid_string {
                l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
                l.add_end(INTERNAL_IN_STRING_VALID);
            } else {
                l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_STRING_INVALID);
            }
            true
        }
        30 => {
            if v.valid_string {
                l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
                l.add_end(INTERNAL_IN_BYTE_STRING_VALID);
            } else {
                l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_BYTE_STRING_INVALID);
            }
            true
        }
        31 => {
            let mut token_length: i32 = l.length();
            if token_length >= (v.delimiter.chars().count() as i32) {
                let mut typ: i32 = (if v.valid_string { t::LITERAL_STRING_DOUBLE_QUOTE } else { t::ERROR_STRING_DOUBLE });
                let mut end: i32 = (l.start_read + (v.delimiter.chars().count() as i32));
                l.add_range(l.start, (end - 1), typ);
                l.marked = end;
                l.current = l.marked;
                l.start_read = l.marked;
                l.state = YYINITIAL;
            }
            false
        }
        32 => {
            if v.valid_string {
                l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
                add_raw_string_literal_end_token1(l, v, INTERNAL_IN_RAW_STRING_VALID);
            } else {
                l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
                add_raw_string_literal_end_token1(l, v, INTERNAL_IN_RAW_STRING_INVALID);
            }
            true
        }
        33 => {
            if v.valid_string {
                l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
                add_raw_string_literal_end_token1(l, v, INTERNAL_IN_RAW_BYTE_STRING_VALID);
            } else {
                l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
                add_raw_string_literal_end_token1(l, v, INTERNAL_IN_RAW_BYTE_STRING_INVALID);
            }
            true
        }
        34 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        35 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        36 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        37 => {
            let mut temp: i32 = l.start_read;
            if l.start <= (l.start_read - 1) {
                l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            }
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_DOCUMENTATION);
            l.start = l.marked;
            false
        }
        38 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            true
        }
        39 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_DOCUMENTATION);
            false
        }
        40 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.end_read, t::COMMENT_DOCUMENTATION);
            true
        }
        41 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        42 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        43 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_DOCUMENTATION);
            l.start = l.marked;
            false
        }
        44 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_null_token();
            true
        }
        _ => true,
    }
}

/// Public type for an internal one.
pub(crate) fn standard_type(token_type: i32) -> i32 {
    match token_type {
        INTERNAL_IN_BYTE_STRING_INVALID | INTERNAL_IN_BYTE_STRING_VALID | INTERNAL_IN_RAW_BYTE_STRING_INVALID | INTERNAL_IN_RAW_BYTE_STRING_VALID | INTERNAL_IN_RAW_STRING_INVALID | INTERNAL_IN_RAW_STRING_VALID | INTERNAL_IN_STRING_INVALID | INTERNAL_IN_STRING_VALID => t::LITERAL_STRING_DOUBLE_QUOTE,
        _ => token_type,
    }
}
