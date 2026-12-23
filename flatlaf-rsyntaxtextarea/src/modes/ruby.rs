//! Generated from `RubyTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const STRING_Q_BANG: i32 = 2;
const STRING_Q_CURLY_BRACE: i32 = 3;
const STRING_Q_PAREN: i32 = 4;
const STRING_Q_SLASH: i32 = 5;
const STRING_Q_SQUARE_BRACKET: i32 = 6;
const STRING_Q_LT: i32 = 7;
const CHAR_LITERAL: i32 = 8;
const BACKTICKS: i32 = 9;
const HEREDOC_EOF: i32 = 10;
const HEREDOC_EOT: i32 = 11;
const DOCCOMMENT: i32 = 12;
const INTERNAL_HEREDOC_EOF: i32 = -1;
const INTERNAL_HEREDOC_EOT: i32 = -2;
const INTERNAL_STRING_Q_BANG: i32 = -3;
const INTERNAL_STRING_Q_CURLY_BRACE: i32 = -4;
const INTERNAL_STRING_Q_LT: i32 = -5;
const INTERNAL_STRING_Q_PAREN: i32 = -6;
const INTERNAL_STRING_Q_SLASH: i32 = -7;
const INTERNAL_STRING_Q_SQUARE_BRACKET: i32 = -8;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"alias|BEGIN|begin|break|case|class|def|defined|do|else|elsif|END|end|ensure|for|if|in|module|next|nil|private|protected|public|redo|rescue|retry|return|self|super|then|undef|unless|until|when|while|yield"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"Array|Float|Integer|String|at_exit|autoload|binding|caller|catch|chop|chop!|chomp|chomp!|eval|exec|exit|exit!|fail|fork|format|gets|global_variables|gsub|gsub!|iterator\?|lambda|load|local_variables|loop|open|p|print|printf|proc|putc|puts|raise|rand|readline|readlines|require|select|sleep|split|sprintf|srand|sub|sub!|syscall|system|test|trace_var|trap|untrace_var"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"and|or|not"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\$)([!@\&`'\+0-9\~=/,;\.<>_\*\$\?:"]|(?:DEBUG)|(?:FILENAME)|(?:LOAD_PATH)|(?:stderr)|(?:stdin)|(?:stdout)|(?:VERBOSE)|([\-][0adFiIlpwv]))))|([@][@]?|[\$])(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([:](?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"'"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[%][QqWwx]?[\(]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[%][QqWwx]?[\{]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[%][QqWwx]?[\[]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[%][QqWwx]?[<]"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[%][QqWwx]?[!]"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[%][QqWwx]?[/]"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"`"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:\#))[^\n]*"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:=begin))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<<EOF|(?:<<)(?:([ \t\x0c]))*"(?:EOF)"|(?:<<)(?:([ \t\x0c]))*'(?:EOF)'|(?:<<)(?:([ \t\x0c]))*`(?:EOF)`"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<<EOT|(?:<<)(?:([ \t\x0c]))*"(?:EOT)"|(?:<<)(?:([ \t\x0c]))*'(?:EOT)'|(?:<<)(?:([ \t\x0c]))*`(?:EOT)`"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:::)|(?:\.)|(?:\-)|(?:\+)|!|(?:\~)|(?:\*)|/|%|(?:<<)|(?:>>)|(?:\&)|(?:\|)|(?:\^)))|(?:(>|(?:>=)|<|(?:<=)|(?:<=>)|(?:==)|(?:===)|(?:!=)|(?:=\~)|(?:!\~)|(?:\&\&)|(?:\|\|)))|(?:((?:\.\.)|(?:\.\.\.)|=|(?:\+=)|(?:\-=)|(?:\*=)|(?:/=)|(?:%=)))))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:0b)(?:([01]))([01_]*(?:([01])))?))|(?:(0([0-7_]*(?:([0-7])))?))|(?:((?:0d)(?:(0|(?:[1-9])))((?:((?:(0|(?:[1-9])))|[_]))*(?:(0|(?:[1-9]))))?))|(?:((?:[1-9])((?:((?:(0|(?:[1-9])))|[_]))*(?:(0|(?:[1-9]))))?))))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:0x)(?:((?:(0|(?:[1-9])))|[A-Fa-f]))([0-9a-zA-Z_]*(?:((?:(0|(?:[1-9])))|[A-Fa-f])))?))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:[1-9])((?:((?:(0|(?:[1-9])))|[_]))*(?:(0|(?:[1-9]))))?[Ee][\+\-]?((?:(0|(?:[1-9])))((?:((?:(0|(?:[1-9])))|[_]))*(?:(0|(?:[1-9]))))?)?))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 26, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 7, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n\\"]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 28, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 29, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\\!]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"!"#, action: 28, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 30, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n\\\}]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\}"#, action: 28, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 31, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[^\n\\>]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[7], regex: r#">"#, action: 28, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"\n"#, action: 32, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^\n\\\)]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\)"#, action: 28, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 33, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^\n\\/]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"/"#, action: 28, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 34, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^\n\\\]]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\]"#, action: 28, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\n"#, action: 35, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"[^\n\\']+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"'"#, action: 36, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"\n"#, action: 37, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"[^\n\\`]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"`"#, action: 38, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"\n"#, action: 39, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"EOF"#, action: 40, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"[^\n\\]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"\n"#, action: 41, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"EOT"#, action: 40, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"[^\n\\]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"\n"#, action: 42, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[^hwf\n=]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:[A-Za-z])|_|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 43, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"(?:(?:=end))"#, action: 44, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"="#, action: 27, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"\n"#, action: 45, kind: Kind::Normal },
    ],
    eof: &[(0, 6), (1, 29), (2, 30), (3, 31), (4, 33), (5, 34), (6, 35), (7, 32), (8, 37), (9, 39), (10, 41), (11, 42), (12, 45)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = 0;
    match initial_token_type {
        t::COMMENT_DOCUMENTATION => {
            state = DOCCOMMENT;
            l.start = 0;
        }
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = STRING;
            l.start = 0;
        }
        t::LITERAL_CHAR => {
            state = CHAR_LITERAL;
            l.start = 0;
        }
        t::LITERAL_BACKQUOTE => {
            state = BACKTICKS;
            l.start = 0;
        }
        INTERNAL_HEREDOC_EOF => {
            state = HEREDOC_EOF;
            l.start = 0;
        }
        INTERNAL_HEREDOC_EOT => {
            state = HEREDOC_EOT;
            l.start = 0;
        }
        INTERNAL_STRING_Q_BANG => {
            state = STRING_Q_BANG;
            l.start = 0;
        }
        INTERNAL_STRING_Q_CURLY_BRACE => {
            state = STRING_Q_CURLY_BRACE;
            l.start = 0;
        }
        INTERNAL_STRING_Q_LT => {
            state = STRING_Q_LT;
            l.start = 0;
        }
        INTERNAL_STRING_Q_PAREN => {
            state = STRING_Q_PAREN;
            l.start = 0;
        }
        INTERNAL_STRING_Q_SLASH => {
            state = STRING_Q_SLASH;
            l.start = 0;
        }
        INTERNAL_STRING_Q_SQUARE_BRACKET => {
            state = STRING_Q_SQUARE_BRACKET;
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
            l.add(t::FUNCTION);
            false
        }
        2 => {
            l.add(t::OPERATOR);
            false
        }
        3 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        4 => {
            l.add(t::VARIABLE);
            false
        }
        5 => {
            l.add(t::PREPROCESSOR);
            false
        }
        6 => {
            l.add_null_token();
            true
        }
        7 => {
            l.add(t::IDENTIFIER);
            false
        }
        8 => {
            l.add(t::WHITESPACE);
            false
        }
        9 => {
            l.start = l.marked - 1;
            l.state = STRING;
            false
        }
        10 => {
            l.start = l.marked - 1;
            l.state = CHAR_LITERAL;
            false
        }
        11 => {
            l.start = (l.marked - l.length());
            l.state = STRING_Q_PAREN;
            false
        }
        12 => {
            l.start = (l.marked - l.length());
            l.state = STRING_Q_CURLY_BRACE;
            false
        }
        13 => {
            l.start = (l.marked - l.length());
            l.state = STRING_Q_SQUARE_BRACKET;
            false
        }
        14 => {
            l.start = (l.marked - l.length());
            l.state = STRING_Q_LT;
            false
        }
        15 => {
            l.start = (l.marked - l.length());
            l.state = STRING_Q_BANG;
            false
        }
        16 => {
            l.start = (l.marked - l.length());
            l.state = STRING_Q_SLASH;
            false
        }
        17 => {
            l.start = l.marked - 1;
            l.state = BACKTICKS;
            false
        }
        18 => {
            l.add(t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        19 => {
            l.start = l.marked - 6;
            l.state = DOCCOMMENT;
            false
        }
        20 => {
            l.start = l.start_read;
            l.state = HEREDOC_EOF;
            false
        }
        21 => {
            l.start = l.start_read;
            l.state = HEREDOC_EOT;
            false
        }
        22 => {
            l.add(t::SEPARATOR);
            false
        }
        23 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        24 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        25 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        26 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        27 => {
            false
        }
        28 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        29 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        30 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_end(INTERNAL_STRING_Q_BANG);
            true
        }
        31 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_end(INTERNAL_STRING_Q_CURLY_BRACE);
            true
        }
        32 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_end(INTERNAL_STRING_Q_LT);
            true
        }
        33 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_end(INTERNAL_STRING_Q_PAREN);
            true
        }
        34 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_end(INTERNAL_STRING_Q_SLASH);
            true
        }
        35 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_end(INTERNAL_STRING_Q_SQUARE_BRACKET);
            true
        }
        36 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            false
        }
        37 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            true
        }
        38 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_BACKQUOTE);
            false
        }
        39 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_BACKQUOTE);
            true
        }
        40 => {
            if l.start == l.start_read {
                l.add(t::PREPROCESSOR);
                l.add_null_token();
                return true;
            }
            false
        }
        41 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_HEREDOC_EOF);
            true
        }
        42 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_HEREDOC_EOT);
            true
        }
        43 => {
            let mut temp: i32 = l.start_read;
            if l.start <= (l.start_read - 1) {
                l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            }
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_DOCUMENTATION);
            l.start = l.marked;
            false
        }
        44 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 3), t::COMMENT_DOCUMENTATION);
            false
        }
        45 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.end_read, t::COMMENT_DOCUMENTATION);
            true
        }
        _ => true,
    }
}
