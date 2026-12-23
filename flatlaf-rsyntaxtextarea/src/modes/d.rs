//! Generated from `DTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const MLC: i32 = 1;
const DOCCOMMENT: i32 = 2;
const NESTABLE_MLC: i32 = 3;
const EOL_COMMENT: i32 = 4;
const EOL_DOCCOMMENT: i32 = 5;
const WYSIWYG_STRING_1: i32 = 6;
const WYSIWYG_STRING_2: i32 = 7;
const INTERNAL_IN_NESTABLE_MLC: i32 = -(1<<11);

#[derive(Default)]
pub(crate) struct Vars {
    pub nested_mlc_depth: i32,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"abstract|alias|align|asm|assert|auto|body|break|case|cast|catch|class|const|continue|debug|default|delegate|delete|deprecated|do|else|enum|export|extern|final|finally|for|foreach|foreach_reverse|function|goto|if|immutable|import|in|inout|interface|invariant|is|lazy|macro|mixin|module|new|nothrow|null|out|override|package|pragma|private|protected|public|pure|ref|scope|shared|static|struct|super|switch|synchronized|template|this|throw|try|typedef|typeid|typeof|union|unittest|version|void|volatile|while|with|__FILE__|__MODULE__|__LINE__|__FUNCTION__|__PRETTY_FUNCTION__|__gshared|__traits|__vector|__parameters"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"return"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"string|wstring|dstring|size_t|ptrdiff_t|bool|byte|cdouble|cent|cfloat|char|creal|dchar|double|float|idouble|ifloat|ireal|int|long|real|short|ubyte|ucent|uint|ulong|ushort|wchar"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:([A-Za-z]))|_))|(?:\$)))(?:((?:((?:((?:([A-Za-z]))|_))|(?:\$)))|(?:(0|(?:([1-9]))))|((?:\\)(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']((?:([^\\']))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))))))))['](?:([cwd]))?))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^'\n]*))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(['][^'\n]*))['](?:([cwd]))?))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]((?:([^\\"\n]))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))))))))*["](?:([cwd]))?))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["](?:([cwd]))?))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([x](?:(["]((?:([^\\"\n]))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))))))))*["](?:([cwd]))?))))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([x](?:(["]([\\][^\n]|[^\\"])*[^"]?))))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(r["]))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(`))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"/\*\*/"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*\*))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\+))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:///))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(@(?:((?:((?:((?:([A-Za-z]))|_))|(?:\$)))(?:((?:((?:((?:([A-Za-z]))|_))|(?:\$)))|(?:(0|(?:([1-9]))))|((?:\\)(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))?))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:([1-9]))(?:((?:((?:(0|(?:([1-9]))))|[_]))*(?:(0|(?:([1-9]))))))?)|0))[lL]?))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(0[bB](?:((?:([0-1]))((?:((?:([0-1]))|[_]))*(?:([0-1])))?))))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))((?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))|[_]))*(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))?)))|((?:((?:((?:([0-7]))|[_]))*(?:([0-7]))))))))(?:(([uU][lL]?)|([lL][uU]?)))?))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:([1-9]))))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))|(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?)))))))|(?:((?:(0|(?:([1-9]))))+(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))|((?:(0|(?:([1-9]))))+[fFdD])))"#, action: 26, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:([1-9]))(?:((?:((?:(0|(?:([1-9]))))|[_]))*(?:(0|(?:([1-9]))))))?)|0))[lL]?))|(?:((?:(0(([xX](?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))((?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))|[_]))*(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))?)))|((?:((?:((?:([0-7]))|[_]))*(?:([0-7]))))))))(?:(([uU][lL]?)|([lL][uU]?)))?))|(?:((?:((?:(0|(?:([1-9]))))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))|(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?)))))))|(?:((?:(0|(?:([1-9]))))+(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))|((?:(0|(?:([1-9]))))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 28, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 28, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\*]+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 30, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 29, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(?:\*/))"#, action: 31, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\*"#, action: 29, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 32, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\n\*]+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 33, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 29, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(?:\*/))"#, action: 34, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\*"#, action: 29, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 35, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^hwf\n\+/]+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 30, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[hwf]"#, action: 29, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(?:/\+))"#, action: 36, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"/"#, action: 29, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\+/"#, action: 37, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 38, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^hwf\n]+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 39, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[hwf]"#, action: 29, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 40, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^hwf\n]+"#, action: 29, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 33, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[hwf]"#, action: 29, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 41, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^"]+"#, action: 10, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"""#, action: 42, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[^`]+"#, action: 44, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"`"#, action: 45, kind: Kind::Normal },
    ],
    eof: &[(0, 4), (1, 32), (2, 35), (3, 38), (4, 40), (5, 41), (6, 43), (7, 46)],
};

fn add_nested_mlc_end_token0(l: &mut Lexer, v: &mut Vars) {
    l.add_end((INTERNAL_IN_NESTABLE_MLC - v.nested_mlc_depth));
}

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.nested_mlc_depth = 0;
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        t::LITERAL_BACKQUOTE => {
            state = WYSIWYG_STRING_2;
        }
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = WYSIWYG_STRING_1;
        }
        t::COMMENT_MULTILINE => {
            state = MLC;
        }
        t::COMMENT_DOCUMENTATION => {
            state = DOCCOMMENT;
        }
        INTERNAL_IN_NESTABLE_MLC => {
            state = NESTABLE_MLC;
        }
        _ => {
            if initial_token_type < -1024 {
                let mut main: i32 = -(-initial_token_type & !0xff);
                match main {
                    _ => {
                        state = NESTABLE_MLC;
                    }
                }
                v.nested_mlc_depth = -initial_token_type & 0xff;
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
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        11 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        12 => {
            l.add(t::ERROR_STRING_DOUBLE);
            false
        }
        13 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            l.state = WYSIWYG_STRING_1;
            false
        }
        14 => {
            l.add(t::LITERAL_BACKQUOTE);
            l.state = WYSIWYG_STRING_2;
            false
        }
        15 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        16 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        17 => {
            l.start = l.marked - 3;
            l.state = DOCCOMMENT;
            false
        }
        18 => {
            l.start = l.marked - 2;
            v.nested_mlc_depth = 1;
            l.state = NESTABLE_MLC;
            false
        }
        19 => {
            l.start = l.marked - 2;
            l.state = EOL_COMMENT;
            false
        }
        20 => {
            l.start = l.marked - 3;
            l.state = EOL_DOCCOMMENT;
            false
        }
        21 => {
            l.add(t::ANNOTATION);
            false
        }
        22 => {
            l.add(t::SEPARATOR);
            false
        }
        23 => {
            l.add(t::OPERATOR);
            false
        }
        24 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        25 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        26 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        27 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        28 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        29 => {
            false
        }
        30 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        31 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        32 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        33 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_DOCUMENTATION);
            l.start = l.marked;
            false
        }
        34 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_DOCUMENTATION);
            false
        }
        35 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.end_read, t::COMMENT_DOCUMENTATION);
            true
        }
        36 => {
            v.nested_mlc_depth += 1;
            false
        }
        37 => {
            ();
            if { v.nested_mlc_depth -= 1; v.nested_mlc_depth } == 0 {
                l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
                l.state = YYINITIAL;
            }
            false
        }
        38 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            add_nested_mlc_end_token0(l, v);
            true
        }
        39 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        40 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        41 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_null_token();
            true
        }
        42 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            l.state = YYINITIAL;
            false
        }
        43 => {
            if l.tokens.is_empty() {
                l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            }
            true
        }
        44 => {
            l.add(t::LITERAL_BACKQUOTE);
            false
        }
        45 => {
            l.add(t::LITERAL_BACKQUOTE);
            l.state = YYINITIAL;
            false
        }
        46 => {
            if l.tokens.is_empty() {
                l.add(t::LITERAL_BACKQUOTE);
            }
            true
        }
        _ => true,
    }
}

/// Public type for an internal one.
pub(crate) fn standard_type(token_type: i32) -> i32 {
    match token_type {
        INTERNAL_IN_NESTABLE_MLC => t::COMMENT_MULTILINE,
        _ => token_type,
    }
}
