//! Generated from `DelphiTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const MLC: i32 = 1;
const MLC2: i32 = 2;
const COMPILER_DIRECTIVE: i32 = 3;
const COMPILER_DIRECTIVE2: i32 = 4;
const EOL_COMMENT: i32 = 5;
const INTERNAL_MLC2: i32 = -1;
const INTERNAL_COMPILER_DIRECTIVE: i32 = -2;
const INTERNAL_COMPILER_DIRECTIVE2: i32 = -3;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"array|as|at|asm|begin|case|class|const|constructor|destructor|dispinterface|div|do|downto|else|end|except|exports|file|final|finalization|finally|for|function|goto|if|implementation|in|inherited|initialization|inline|interface|is|label|mod|not|object|of|on|or|out|packed|procedure|program|property|raise|record|repeat|resourcestring|set|sealed|shl|shr|static|string|then|threadvar|to|try|type|unit|unsafe|until|uses|var|while|with|xor"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"absolute|abstract|assembler|automated|cdecl|contains|default|deprecated|dispid|dynamic|export|external|far|forward|implements|index|library|local|message|name|namespaces|near|nil|nodefault|overload|override|package|pascal|platform|private|protected|public|published|read|readonly|register|reintroduce|requires|resident|safecall|self|stdcall|stored|varargs|virtual|write|writeonly"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"shortint|byte|char|smallint|integer|word|longint|cardinal|boolean|bytebool|wordbool|longbool|real|single|double|extended|comp|currency|pointer"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))|(?:(0|(?:[1-9])))))*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(['][^']*))[']))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^']*))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\#)(?:(0|(?:[1-9])))*))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(?:\{))(?:\$)))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(?:\(\*))(?:\$)))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:\{))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:\(\*))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\[\]]))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\^@:=<>\+\-/\*]))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 5, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\}]+"#, action: 22, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 22, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 24, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(?:\}))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\n\*]+"#, action: 22, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 22, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 26, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(?:\*\)))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\*"#, action: 22, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n\}]+"#, action: 22, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 28, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(?:\}))"#, action: 29, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^\n\*]+"#, action: 22, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 30, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:(?:\*\)))"#, action: 31, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\*"#, action: 22, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^hwf\n]+"#, action: 22, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 32, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[hwf]"#, action: 22, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 33, kind: Kind::Normal },
    ],
    eof: &[(0, 4), (1, 24), (2, 26), (3, 28), (4, 30), (5, 33)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::COMMENT_MULTILINE => {
            state = MLC;
            l.start = 0;
        }
        INTERNAL_MLC2 => {
            state = MLC2;
            l.start = 0;
        }
        INTERNAL_COMPILER_DIRECTIVE => {
            state = COMPILER_DIRECTIVE;
            l.start = 0;
        }
        INTERNAL_COMPILER_DIRECTIVE2 => {
            state = COMPILER_DIRECTIVE2;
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
            l.add(t::FUNCTION);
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
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        8 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        9 => {
            l.add(t::PREPROCESSOR);
            false
        }
        10 => {
            l.start = l.marked - 2;
            l.state = COMPILER_DIRECTIVE;
            false
        }
        11 => {
            l.start = l.marked - 3;
            l.state = COMPILER_DIRECTIVE2;
            false
        }
        12 => {
            l.start = l.marked - 1;
            l.state = MLC;
            false
        }
        13 => {
            l.start = l.marked - 2;
            l.state = MLC2;
            false
        }
        14 => {
            l.start = l.marked - 2;
            l.state = EOL_COMMENT;
            false
        }
        15 => {
            l.add(t::SEPARATOR);
            false
        }
        16 => {
            l.add(t::OPERATOR);
            false
        }
        17 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        18 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        19 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        20 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        21 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        22 => {
            false
        }
        23 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        24 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        25 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::COMMENT_MULTILINE);
            false
        }
        26 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_end(INTERNAL_MLC2);
            true
        }
        27 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        28 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_COMPILER_DIRECTIVE);
            true
        }
        29 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::PREPROCESSOR);
            false
        }
        30 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_COMPILER_DIRECTIVE2);
            true
        }
        31 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::PREPROCESSOR);
            false
        }
        32 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        33 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
