//! Generated from `TclTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"append"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"array"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"auto_mkindex"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"concat"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"console"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"eval"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"expr"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"format"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"global"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"set"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"trace"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"unset"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"upvar"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"join"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"lappend"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"lindex"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"linsert"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"list"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"llength"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"lrange"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"lreplace"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"lsearch"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"lsort"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"split"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"scan"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"string"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"regexp"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"regsub"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"if"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"else"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"elseif"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"switch"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"for"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"foreach"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"while"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"break"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"continue"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"proc"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"return"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"source"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"unkown"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"uplevel"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"cd"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"close"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"eof"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"file"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"flush"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"gets"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"glob"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"open"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"read"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"puts"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"pwd"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"seek"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"tell"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"catch"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"error"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"exec"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"pid"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"after"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"time"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"exit"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"history"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"rename"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"info"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"ceil"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"floor"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"round"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"incr"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"hypot"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"abs"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"acos"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"cos"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"cosh"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"asin"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"sin"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"sinh"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"atan"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"atan2"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"tan"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"tanh"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"log"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"log10"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"fmod"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"pow"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"hypot"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"sqrt"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"double"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"int"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"bind"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"button"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"canvas"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"checkbutton"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"destroy"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"entry"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"focus"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"frame"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"grab"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"image"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"label"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"listbox"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"lower"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"menu"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"menubutton"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"message"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"option"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"pack"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"placer"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"radiobutton"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"raise"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"scale"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"scrollbar"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"selection"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"send"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"text"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"tk"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"tkerror"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"tkwait"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"toplevel"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"update"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"winfo"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"wm"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[A-Za-z])|_|(?:\$)))(?:((?:((?:[A-Za-z])|_|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:\#))[^\n]*"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(=|!|(?:\+)|(?:\-)|(?:\*)|/|>=?|<=?|%|(?:\&)|(?:\|)|(?:\^)|(?:\~)))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 13, kind: Kind::Normal },
    ],
    eof: &[(0, 1)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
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
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        5 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        6 => {
            l.add(t::COMMENT_EOL);
            l.add_null_token();
            true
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
        _ => true,
    }
}
