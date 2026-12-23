//! Generated from `CSharpTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const DELIMITEDCOMMENT: i32 = 1;
const DOCUMENTCOMMENT: i32 = 2;
const VERBATIMSTRING: i32 = 3;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"abstract|as|base|break|case|catch|checked|class|const|continue|decimal|default|delegate|do|else|enum|event|explicit|extern|finally|fixed|for|foreach|goto|if|implicit|in|interface|internal|is|lock|namespace|new|null|object|operator|out|override|params|private|protected|public|readonly|ref|return|sealed|sizeof|stackalloc|static|string|struct|switch|this|throw|try|typeof|unchecked|unsafe|using|virtual|void|volatile|while"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"bool|byte|char|double|float|int|long|object|sbyte|short|string|uint|ulong|ushort"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(@?(?:((?:((?:([A-Za-z]))|[_]))(?:((?:((?:([A-Za-z]))|(?:([0-9]))|(?:([_\-]))))+))?))))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\t ]+))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:('(?:((?:([^'\\\n]))|(?:((?:\\)['"\\0abfnrtv]))|(?:((?:\\x)(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))?(?:([0-9A-Fa-f]))?(?:([0-9A-Fa-f]))?))|(?:((?:((?:\\u)(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))))|(?:((?:\\U)(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))))))))))'))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:('(?:((?:([^'\\\n]))|(?:((?:\\)['"\\0abfnrtv]))|(?:((?:\\x)(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))?(?:([0-9A-Fa-f]))?(?:([0-9A-Fa-f]))?))|(?:((?:((?:\\u)(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))))|(?:((?:\\U)(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))))))))))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:('[^'\n]*))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:'')|(?:('[^'\n]*))[']))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:@")))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["](?:((?:((?:([^"\\\n]))|(?:((?:\\)['"\\0abfnrtv]))|(?:((?:\\x)(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))?(?:([0-9A-Fa-f]))?(?:([0-9A-Fa-f]))?))|(?:((?:((?:\\u)(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))))|(?:((?:\\U)(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))(?:([0-9A-Fa-f]))))))))+))?["]))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:/\*)))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:///)))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?://)([^/](?:((?:([^\n]))+))?)?))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\{\}\[\]\(\)]))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([,;]))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(:))|(?:((?:\+)|(?:\-)|(?:\*)|/|%|(?:\&)|(?:\|)|(?:\^)|!|(?:\~)))|(?:(=|<|>|(?:\?)|(?:\+\+)|(?:\-\-)|(?:\&\&)|(?:\|\|)|(?:<<)|(?:>>)))|(?:((?:==)|(?:!=)|(?:<=)|(?:>=)|(?:\+=)|(?:\-=)|(?:\*=)|(?:/=)|(?:%=)|(?:\&=)))|(?:((?:\|=)|(?:\^=)|(?:<<=)|(?:>>=)|(?:\->)))))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:([0-9]))+))(?:(([uU][lL]?)|([lL][uU]?)))?))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(0[xX](?:((?:([0-9A-Fa-f]))+))(?:(([uU][lL]?)|([lL][uU]?)))?))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:([0-9]))+))(?:\.)(?:((?:([0-9]))+))(?:([eE](?:([\+\-]))?(?:((?:([0-9]))+))))?(?:([fFdDmM]))?))|(?:((?:\.)(?:((?:([0-9]))+))(?:([eE](?:([\+\-]))?(?:((?:([0-9]))+))))?(?:([fFdDmM]))?))|(?:((?:((?:([0-9]))+))(?:([eE](?:([\+\-]))?(?:((?:([0-9]))+))))(?:([fFdDmM]))?))|(?:((?:((?:([0-9]))+))(?:([fFdDmM]))))))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:((?:([0-9]))+))(?:(([uU][lL]?)|([lL][uU]?)))?))|(?:(0[xX](?:((?:([0-9A-Fa-f]))+))(?:(([uU][lL]?)|([lL][uU]?)))?))|(?:((?:((?:((?:([0-9]))+))(?:\.)(?:((?:([0-9]))+))(?:([eE](?:([\+\-]))?(?:((?:([0-9]))+))))?(?:([fFdDmM]))?))|(?:((?:\.)(?:((?:([0-9]))+))(?:([eE](?:([\+\-]))?(?:((?:([0-9]))+))))?(?:([fFdDmM]))?))|(?:((?:((?:([0-9]))+))(?:([eE](?:([\+\-]))?(?:((?:([0-9]))+))))(?:([fFdDmM]))?))|(?:((?:((?:([0-9]))+))(?:([fFdDmM])))))))(?:(([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\))))+))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([\t ]+))?(?:\#)(?:([\t ]+))?(?:((?:define)|(?:undef)|(?:if)|(?:elif)|(?:else)|(?:endif)|(?:line)|(?:error)|(?:warning)|(?:region)|(?:endregion)))(?:([^\n]))*))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\))))+))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\*]+"#, action: 24, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:([A-Za-z_]|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|[A-Za-z0-9])))?))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 24, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:((?:\*/)))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\*"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf<\n]*"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:([A-Za-z_]|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|[A-Za-z0-9])))?))"#, action: 28, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 29, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"<[^>]*>"#, action: 30, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"<"#, action: 31, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^"\n]*"#, action: 24, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:((?:"")))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"""#, action: 32, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 33, kind: Kind::Normal },
    ],
    eof: &[(0, 2), (1, 26), (2, 29), (3, 33)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = VERBATIMSTRING;
            l.start = 0;
        }
        t::COMMENT_MULTILINE => {
            state = DELIMITEDCOMMENT;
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
            l.add_null_token();
            true
        }
        3 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        4 => {
            l.add(t::IDENTIFIER);
            false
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
            false
        }
        8 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        9 => {
            l.start = l.marked - 2;
            l.state = VERBATIMSTRING;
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
            l.start = l.marked - 2;
            l.state = DELIMITEDCOMMENT;
            false
        }
        14 => {
            l.start = l.marked - 3;
            l.state = DOCUMENTCOMMENT;
            false
        }
        15 => {
            l.add(t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        16 => {
            l.add(t::SEPARATOR);
            false
        }
        17 => {
            l.add(t::OPERATOR);
            false
        }
        18 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        19 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        20 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        21 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        22 => {
            l.add(t::PREPROCESSOR);
            false
        }
        23 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        24 => {
            false
        }
        25 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        26 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        27 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        28 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_DOCUMENTATION);
            l.start = l.marked;
            false
        }
        29 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_null_token();
            true
        }
        30 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_range(temp, (l.marked - 1), t::PREPROCESSOR);
            l.start = l.marked;
            false
        }
        31 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_range(temp, l.end_read, t::PREPROCESSOR);
            l.add_null_token();
            true
        }
        32 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        33 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        _ => true,
    }
}
