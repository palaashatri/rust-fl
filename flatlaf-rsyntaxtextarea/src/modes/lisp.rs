//! Generated from `LispTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const MLC: i32 = 2;
const EOL_COMMENT: i32 = 3;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"defclass|defconstant|defgeneric|define\-compiler\-macro|define\-condition|define\-method\-combination|define\-modify\-macro|define\-setf\-expander|define\-symbol\-macro|defmacro|defmethod|defpackage|defparameter|defsetf|defstruct|deftype|defun|defvar"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"abort|assert|block|break|case|catch|ccase|cerror|cond|ctypecase|declaim|declare|do|do\*|do\-all\-symbols|do\-external\-symbols|do\-symbols|dolist|dotimes|ecase|error|etypecase|eval\-when|flet|handler\-bind|handler\-case|if|ignore\-errors|in\-package|labels|lambda|let|let\*|locally|loop|macrolet|multiple\-value\-bind|proclaim|prog|prog\*|prog1|prog2|progn|progv|provide|require|restart\-bind|restart\-case|restart\-name|return|return\-from|signal|symbol\-macrolet|tagbody|the|throw|typecase|unless|unwind\-protect|when|with\-accessors|with\-compilation\-unit|with\-condition\-restarts|with\-hash\-table\-iterator|with\-input\-from\-string|with\-open\-file|with\-open\-stream|with\-output\-to\-string|with\-package\-iterator|with\-simple\-restart|with\-slots|with\-standard\-io\-syntax"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"["]"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:\#\|))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#";"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)]))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n\\"]+"#, action: 14, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 15, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]?"#, action: 14, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 16, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\n\|]+"#, action: 14, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 14, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 18, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(?:\|\#))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\|"#, action: 14, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^hwf\n]+"#, action: 14, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[hwf]"#, action: 14, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 21, kind: Kind::Normal },
    ],
    eof: &[(0, 1), (1, 15), (2, 18), (3, 21)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::COMMENT_MULTILINE => {
            state = MLC;
            l.start = 0;
        }
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = STRING;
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
            l.start = l.marked - 1;
            l.state = STRING;
            false
        }
        5 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        6 => {
            l.start = l.marked - 1;
            l.state = EOL_COMMENT;
            false
        }
        7 => {
            l.add(t::SEPARATOR);
            false
        }
        8 => {
            l.add(t::OPERATOR);
            false
        }
        9 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        10 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        11 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        12 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        13 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        14 => {
            false
        }
        15 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        16 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        17 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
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
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        21 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
