//! Generated from `ScalaTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const MULTILINE_STRING_DOUBLE: i32 = 1;
const MLC: i32 = 2;
const EOL_COMMENT: i32 = 3;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"abstract|case|catch|class|def|do|else|extends|false|final|finally|for|forSome|if|implicit|import|lazy|match|new|null|object|override|package|private|protected|requires|return|sealed|super|this|throw|trait|try|true|type|val|var|while|with|yield"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:([A-Z\$_]))(?:(((?:((?:([A-Z\$_]))|(?:([a-z]))))|(?:([0-9])))*([_](?:((?:([^A-Z\$_a-z0-9\(\[\]\)\. \t\x0c]))+)))?))|(?:((?:([a-z]))(?:(((?:((?:([A-Z\$_]))|(?:([a-z]))))|(?:([0-9])))*([_](?:((?:([^A-Z\$_a-z0-9\(\[\]\)\. \t\x0c]))+)))?))))))))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]+))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""""#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']([\\][^\n]|[^\\'])*[^']?))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([']([\\][^\n]|[^\\'])*[^']?))[']))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([`][^`]+))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([`][^`]+))[`]))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:/\*)))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?://)))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([0-9]))+[Ll]?))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:0x)(?:((?:([0-9]))|[A-Fa-f]))+))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([0-9]))+[\.](?:([0-9]))*(?:([Ee][\+\-]?(?:([0-9]))+))?(?:([FfDd]))?|[\.](?:([0-9]))+(?:([Ee][\+\-]?(?:([0-9]))+))?(?:([FfDd]))?|(?:([0-9]))+(?:([Ee][\+\-]?(?:([0-9]))+))(?:([FfDd]))?|(?:([0-9]))+(?:([Ee][\+\-]?(?:([0-9]))+))?(?:([FfDd]))))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 2, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^"\\\n]*"#, action: 16, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]?"#, action: 16, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""""#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 16, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 18, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\n\*]+"#, action: 16, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Z\$_]))|(?:([a-z]))))|[_]|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:((?:([A-Z\$_]))|(?:([a-z]))))|(?:([0-9])))))?))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 16, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:((?:\*/)))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\*"#, action: 16, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 21, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^hwf\n]+"#, action: 16, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Z\$_]))|(?:([a-z]))))|[_]|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:((?:([A-Z\$_]))|(?:([a-z]))))|(?:([0-9])))))?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[hwf]"#, action: 16, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 23, kind: Kind::Normal },
    ],
    eof: &[(0, 1), (1, 18), (2, 21), (3, 23)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = MULTILINE_STRING_DOUBLE;
        }
        t::COMMENT_MULTILINE => {
            state = MLC;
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
            l.add_null_token();
            true
        }
        2 => {
            l.add(t::IDENTIFIER);
            false
        }
        3 => {
            l.add(t::WHITESPACE);
            false
        }
        4 => {
            l.start = l.marked - 3;
            l.state = MULTILINE_STRING_DOUBLE;
            false
        }
        5 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        6 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        7 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        8 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        9 => {
            l.add(t::LITERAL_BACKQUOTE);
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
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        14 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        15 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        16 => {
            false
        }
        17 => {
            l.add_range(l.start, (l.start_read + 2), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.state = YYINITIAL;
            false
        }
        18 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        19 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        20 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        21 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        22 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        23 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
