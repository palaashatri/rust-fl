//! Generated from `PythonTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const LONG_STRING_1: i32 = 1;
const LONG_STRING_2: i32 = 2;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"and|as|assert|break|class|continue|def|del|elif|else|except|exec|finally|for|from|global|if|import|in|is|lambda|not|or|pass|print|raise|return|try|while|yield"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"char|double|float|int|long|short|signed|unsigned|void"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"abs|apply|bool|buffer|callable|chr|classmethod|cmp|coerce|compile|complex|delattr|dict|dir|divmod|enumerate|eval|execfile|file|filter|float|getattr|globals|hasattr|hash|hex|id|input|int|intern|isinstance|issubclass|iter|len|list|locals|long|map|max|min|object|oct|open|ord|pow|property|range|raw_input|reduce|reload|repr|round|setattr|slice|staticmethod|str|sum|super|tuple|type|unichr|unicode|vars|xrange|zip"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"True|False|None"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:([a-z]))|(?:([A-Z]))))|_)((?:((?:([a-z]))|(?:([A-Z]))))|(?:([0-9]))|_)*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(r|u[rR]?|R|U[rR]?))?(?:((?:(['](?:((?:([^\\\n']))|(?:([\\][^\n]))))*[']?))|(?:(["](?:((?:([^\\\n"]))|(?:([\\][^\n]))))*["]?))))))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(r|u[rR]?|R|U[rR]?))?'''))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(r|u[rR]?|R|U[rR]?))?"""))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\#)[^\n]*))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\(|\)|\[|\]|\{|\}"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"=|\+|\-|\*|/|%|\*\*|\~|<|>|<<|>>|==|\+=|\-=|\*=|/=|%=|>>=|<<=|\^|\&|\&\&|\||\|\||\?|:|,|!|\+\+|\-\-|\.|,"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:([1-9]))(?:([0-9]))*|0))|(?:(0(?:([0-7]))+))|(?:(0[xX](?:((?:([0-9]))|[a-f]|[A-F]))+))))[lL]))|(?:((?:((?:([1-9]))(?:([0-9]))*|0))|(?:(0(?:([0-7]))+))|(?:(0[xX](?:((?:([0-9]))|[a-f]|[A-F]))+))))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:([0-9]))+))?(?:((?:\.)(?:([0-9]))+))|(?:((?:([0-9]))+))(?:\.)))|(?:(((?:((?:([0-9]))+))|(?:((?:((?:([0-9]))+))?(?:((?:\.)(?:([0-9]))+))|(?:((?:([0-9]))+))(?:\.))))(?:([eE][\+\-]?(?:([0-9]))+))))))|(?:(((?:((?:((?:((?:([0-9]))+))?(?:((?:\.)(?:([0-9]))+))|(?:((?:([0-9]))+))(?:\.)))|(?:(((?:((?:([0-9]))+))|(?:((?:((?:([0-9]))+))?(?:((?:\.)(?:([0-9]))+))|(?:((?:([0-9]))+))(?:\.))))(?:([eE][\+\-]?(?:([0-9]))+))))))|(?:((?:([0-9]))+)))[jJ]))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([0-9]))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)))+))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(@(?:(((?:((?:([a-z]))|(?:([A-Z]))))|_)((?:((?:([a-z]))|(?:([A-Z]))))|(?:([0-9]))|_)*))))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#";"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^']+"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"'''"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"'"#, action: 18, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^"]+"#, action: 7, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"""""#, action: 21, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"""#, action: 7, kind: Kind::Normal },
    ],
    eof: &[(0, 4), (1, 20), (2, 22)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = LONG_STRING_2;
        }
        t::LITERAL_CHAR => {
            state = LONG_STRING_1;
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
            l.state = LONG_STRING_1;
            l.add(t::LITERAL_CHAR);
            false
        }
        9 => {
            l.state = LONG_STRING_2;
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        10 => {
            l.add(t::COMMENT_EOL);
            false
        }
        11 => {
            l.add(t::SEPARATOR);
            false
        }
        12 => {
            l.add(t::OPERATOR);
            false
        }
        13 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        14 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        15 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        16 => {
            l.add(t::ANNOTATION);
            false
        }
        17 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        18 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        19 => {
            l.state = YYINITIAL;
            l.add(t::LITERAL_CHAR);
            false
        }
        20 => {
            if l.tokens.is_empty() {
                l.add(t::LITERAL_CHAR);
            }
            true
        }
        21 => {
            l.state = YYINITIAL;
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        22 => {
            if l.tokens.is_empty() {
                l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            }
            true
        }
        _ => true,
    }
}
