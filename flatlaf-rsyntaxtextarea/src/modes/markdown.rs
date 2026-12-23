//! Generated from `MarkdownTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const INTAG: i32 = 1;
const INTAG_CHECK_TAG_NAME: i32 = 2;
const INATTR_DOUBLE: i32 = 3;
const INATTR_SINGLE: i32 = 4;
const BOLDITALIC1: i32 = 5;
const BOLDITALIC2: i32 = 6;
const BOLD1: i32 = 7;
const BOLD2: i32 = 8;
const ITALIC1: i32 = 9;
const ITALIC2: i32 = 10;
const STRIKETHROUGH: i32 = 11;
const CODE: i32 = 12;
const SYNTAX_HIGHLIGHTING: i32 = 13;
const INTERNAL_ATTR_DOUBLE: i32 = -1;
const INTERNAL_ATTR_SINGLE: i32 = -2;
const INTERNAL_INTAG: i32 = -3;
const INTERNAL_IN_BOLDITALIC1: i32 = -4;
const INTERNAL_IN_BOLDITALIC2: i32 = -5;
const INTERNAL_IN_BOLD1: i32 = -6;
const INTERNAL_IN_BOLD2: i32 = -7;
const INTERNAL_IN_ITALIC1: i32 = -8;
const INTERNAL_IN_ITALIC2: i32 = -9;
const INTERNAL_IN_CODE: i32 = -10;
const INTERNAL_IN_SYNTAX_HIGHLIGHTING: i32 = -11;
const INTERNAL_IN_STRIKETHROUGH: i32 = -12;

#[derive(Default)]
pub(crate) struct Vars {
    pub complete_close_tags: bool,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?:[\#])[^\n]*"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"```"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:```)[A-Za-z0-9\-]+"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[\-\*\+] "#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[0-9]+(?:\. )"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\*\*\*"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"___"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\*\*"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"__"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\*"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"_"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[`]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\~\~"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\~"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#">[^\n]*"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[!]?(?:\[)[^\]]+(?:\]\()[^\)]*(?:\))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|[_]))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))>"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<(?:([^@]+@[^@]+\.[^@]+))>"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:\-\-\-)[^\n]*"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<((?:[A-Za-z])|(?:(0|(?:[1-9]))))+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:</)((?:[A-Za-z])|(?:(0|(?:[1-9]))))+"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"</"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([^ \t\n<\&\*`_\~][^ \t\n<\&\*`\~]*))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\&][^; \t]*[;]?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]+))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[Aa]|[aA][bB][bB][rR]|[aA][cC][rR][oO][nN][yY][mM]|[aA][dD][dD][rR][eE][sS][sS]|[aA][pP][pP][lL][eE][tT]|[aA][rR][eE][aA]|[aA][rR][tT][iI][cC][lL][eE]|[aA][sS][iI][dD][eE]|[aA][uU][dD][iI][oO]|[bB]|[bB][aA][sS][eE]|[bB][aA][sS][eE][fF][oO][nN][tT]|[bB][dD][oO]|[bB][gG][sS][oO][uU][nN][dD]|[bB][iI][gG]|[bB][lL][iI][nN][kK]|[bB][lL][oO][cC][kK][qQ][uU][oO][tT][eE]|[bB][oO][dD][yY]|[bB][rR]|[bB][uU][tT][tT][oO][nN]|[cC][aA][nN][vV][aA][sS]|[cC][aA][pP][tT][iI][oO][nN]|[cC][eE][nN][tT][eE][rR]|[cC][iI][tT][eE]|[cC][oO][dD][eE]|[cC][oO][lL]|[cC][oO][lL][gG][rR][oO][uU][pP]|[cC][oO][mM][mM][aA][nN][dD]|[cC][oO][mM][mM][eE][nN][tT]|[dD][dD]|[dD][aA][tT][aA][gG][rR][iI][dD]|[dD][aA][tT][aA][lL][iI][sS][tT]|[dD][aA][tT][aA][tT][eE][mM][pP][lL][aA][tT][eE]|[dD][eE][lL]|[dD][eE][tT][aA][iI][lL][sS]|[dD][fF][nN]|[dD][iI][aA][lL][oO][gG]|[dD][iI][rR]|[dD][iI][vV]|[dD][lL]|[dD][tT]|[eE][mM]|[eE][mM][bB][eE][dD]|[eE][vV][eE][nN][tT][sS][oO][uU][rR][cC][eE]|[fF][iI][eE][lL][dD][sS][eE][tT]|[fF][iI][gG][uU][rR][eE]|[fF][oO][nN][tT]|[fF][oO][oO][tT][eE][rR]|[fF][oO][rR][mM]|[fF][rR][aA][mM][eE]|[fF][rR][aA][mM][eE][sS][eE][tT]|[hH][123456]|[hH][eE][aA][dD]|[hH][eE][aA][dD][eE][rR]|[hH][rR]|[hH][tT][mM][lL]|[iI]|[iI][fF][rR][aA][mM][eE]|[iI][lL][aA][yY][eE][rR]|[iI][mM][gG]|[iI][nN][pP][uU][tT]|[iI][nN][sS]|[iI][sS][iI][nN][dD][eE][xX]|[kK][bB][dD]|[kK][eE][yY][gG][eE][nN]|[lL][aA][bB][eE][lL]|[lL][aA][yY][eE][rR]|[lL][eE][gG][eE][nN][dD]|[lL][iI]|[lL][iI][nN][kK]|[mM][aA][pP]|[mM][aA][rR][kK]|[mM][aA][rR][qQ][uU][eE][eE]|[mM][eE][nN][uU]|[mM][eE][tT][aA]|[mM][eE][tT][eE][rR]|[mM][uU][lL][tT][iI][cC][oO][lL]|[nN][aA][vV]|[nN][eE][sS][tT]|[nN][oO][bB][rR]|[nN][oO][eE][mM][bB][eE][dD]|[nN][oO][fF][rR][aA][mM][eE][sS]|[nN][oO][lL][aA][yY][eE][rR]|[nN][oO][sS][cC][rR][iI][pP][tT]|[oO][bB][jJ][eE][cC][tT]|[oO][lL]|[oO][pP][tT][gG][rR][oO][uU][pP]|[oO][pP][tT][iI][oO][nN]|[oO][uU][tT][pP][uU][tT]|[pP]|[pP][aA][rR][aA][mM]|[pP][lL][aA][iI][nN][tT][eE][xX][tT]|[pP][rR][eE]|[pP][rR][oO][gG][rR][eE][sS][sS]|[qQ]|[rR][uU][lL][eE]|[sS]|[sS][aA][mM][pP]|[sS][eE][cC][tT][iI][oO][nN]|[sS][eE][lL][eE][cC][tT]|[sS][eE][rR][vV][eE][rR]|[sS][mM][aA][lL][lL]|[sS][oO][uU][rR][cC][eE]|[sS][pP][aA][cC][eE][rR]|[sS][pP][aA][nN]|[sS][tT][rR][iI][kK][eE]|[sS][tT][rR][oO][nN][gG]|[sS][uU][bB]|[sS][uU][pP]|[tT][aA][bB][lL][eE]|[tT][bB][oO][dD][yY]|[tT][dD]|[tT][eE][xX][tT][aA][rR][eE][aA]|[tT][fF][oO][oO][tT]|[tT][hH]|[tT][hH][eE][aA][dD]|[tT][iI][mM][eE]|[tT][iI][tT][lL][eE]|[tT][rR]|[tT][tT]|[uU]|[uU][lL]|[vV][aA][rR]|[vV][iI][dD][eE][oO]"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"/"#, action: 28, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 29, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([ \t\x0c]+))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"="#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"/>"#, action: 30, kind: Kind::Normal },
        Rule { states: &[1], regex: r#">"#, action: 30, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"["]"#, action: 31, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[']"#, action: 32, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^"]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"["]"#, action: 34, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^']*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[']"#, action: 34, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^\*]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[\*][\*][\*]"#, action: 37, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[\*]"#, action: 33, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^_]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[_][_][_]"#, action: 37, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[_]"#, action: 33, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[^\*]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[\*][\*]"#, action: 40, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[\*]"#, action: 33, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"[^_]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"[_][_]"#, action: 40, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"[_]"#, action: 33, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"[^\*]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"[\*]"#, action: 43, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"[^_]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"[_]"#, action: 43, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"[^\~]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"[\~][\~]"#, action: 46, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"[\~]"#, action: 33, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[^`]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[`]"#, action: 48, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[^`]*"#, action: 33, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[`][`][`]"#, action: 50, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[`]"#, action: 33, kind: Kind::Normal },
    ],
    eof: &[(0, 20), (1, 27), (2, 27), (3, 35), (4, 36), (5, 38), (6, 39), (7, 41), (8, 42), (9, 44), (10, 45), (11, 47), (12, 49), (13, 51)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut language_index: i32 = 0;
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        INTERNAL_INTAG => {
            state = INTAG;
        }
        INTERNAL_ATTR_DOUBLE => {
            state = INATTR_DOUBLE;
        }
        INTERNAL_ATTR_SINGLE => {
            state = INATTR_SINGLE;
        }
        INTERNAL_IN_BOLDITALIC1 => {
            state = BOLDITALIC1;
        }
        INTERNAL_IN_BOLDITALIC2 => {
            state = BOLDITALIC2;
        }
        INTERNAL_IN_BOLD1 => {
            state = BOLD1;
        }
        INTERNAL_IN_BOLD2 => {
            state = BOLD2;
        }
        INTERNAL_IN_ITALIC1 => {
            state = ITALIC1;
        }
        INTERNAL_IN_ITALIC2 => {
            state = ITALIC2;
        }
        INTERNAL_IN_CODE => {
            state = CODE;
        }
        INTERNAL_IN_SYNTAX_HIGHLIGHTING => {
            state = SYNTAX_HIGHLIGHTING;
        }
        INTERNAL_IN_STRIKETHROUGH => {
            state = STRIKETHROUGH;
        }
        _ => {
            state = YYINITIAL;
        }
    }
    l.set_language_index(language_index);
    l.start = 0;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            if l.tokens.is_empty() {
                l.add(t::RESERVED_WORD);
            } else {
                let mut count: i32 = l.length();
                l.add_range(l.start_read, (l.start_read + 1), t::IDENTIFIER);
                l.marked -= count - 1;
            }
            false
        }
        1 => {
            l.start = l.marked - 3;
            l.state = SYNTAX_HIGHLIGHTING;
            false
        }
        2 => {
            l.start = l.start_read;
            let mut length: i32 = l.length();
            l.add_range(l.start, (l.start + 2), t::PREPROCESSOR);
            l.add_range((l.start + 3), ((l.start + length) - 1), t::VARIABLE);
            l.start = l.marked;
            l.state = SYNTAX_HIGHLIGHTING;
            false
        }
        3 => {
            if l.is_blank() {
                l.start = l.start_read;
                l.add_range(l.start, l.start, t::LITERAL_NUMBER_DECIMAL_INT);
                l.add_range((l.start + 1), (l.start + 1), t::WHITESPACE);
            } else {
                l.start = l.start_read;
                l.add_range(l.start, l.start, t::IDENTIFIER);
                l.add_range((l.start + 1), (l.start + 1), t::WHITESPACE);
            }
            false
        }
        4 => {
            if l.is_blank() {
                l.start = l.start_read;
                let mut length: i32 = l.length();
                l.add_range(l.start, ((l.start + length) - 3), t::LITERAL_NUMBER_DECIMAL_INT);
                l.add_range(((l.start + length) - 2), ((l.start + length) - 2), t::IDENTIFIER);
                l.add_range(((l.start + length) - 1), ((l.start + length) - 1), t::WHITESPACE);
            } else {
                l.start = l.start_read;
                let mut length: i32 = l.length();
                l.add_range(l.start, ((l.start + length) - 2), t::IDENTIFIER);
                l.add_range(((l.start + length) - 1), ((l.start + length) - 1), t::WHITESPACE);
            }
            false
        }
        5 => {
            l.start = l.marked - 3;
            l.state = BOLDITALIC1;
            false
        }
        6 => {
            l.start = l.marked - 3;
            l.state = BOLDITALIC2;
            false
        }
        7 => {
            l.start = l.marked - 2;
            l.state = BOLD1;
            false
        }
        8 => {
            l.start = l.marked - 2;
            l.state = BOLD2;
            false
        }
        9 => {
            l.start = l.marked - 1;
            l.state = ITALIC1;
            false
        }
        10 => {
            l.start = l.marked - 1;
            l.state = ITALIC2;
            false
        }
        11 => {
            l.start = l.marked - 1;
            l.state = CODE;
            false
        }
        12 => {
            l.start = l.marked - 2;
            l.state = STRIKETHROUGH;
            false
        }
        13 => {
            l.add(t::OPERATOR);
            false
        }
        14 => {
            if l.is_blank() {
                l.add(t::COMMENT_EOL);
            } else {
                let mut count: i32 = l.length();
                l.add_range(l.start_read, l.start_read, t::IDENTIFIER);
                l.marked -= count - 1;
            }
            false
        }
        15 => {
            l.start = l.start_read;
            let mut count: i32 = l.length();
            let mut r_bracket: i32 = char_index(&l.text(), ']');
            l.add_range(l.start, (l.start + r_bracket), t::REGEX);
            l.add_range(((l.start + r_bracket) + 1), ((l.start + count) - 1), t::ANNOTATION);
            false
        }
        16 => {
            let mut first_on_line: bool = l.tokens.is_empty();
            l.start = l.start_read;
            if first_on_line {
                if l.length() == 3 {
                    l.add(t::COMMENT_DOCUMENTATION);
                } else {
                    l.add_range(l.start, (l.start + 2), t::IDENTIFIER);
                    l.marked = l.start + 3;
                }
            } else {
                l.add_range(l.start, (l.start + 2), t::IDENTIFIER);
                l.marked = l.start + 3;
            }
            false
        }
        17 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, l.start_read, t::MARKUP_TAG_DELIMITER);
            l.marked -= count - 1;
            l.state = INTAG_CHECK_TAG_NAME;
            false
        }
        18 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.marked -= count - 2;
            l.state = INTAG_CHECK_TAG_NAME;
            false
        }
        19 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = INTAG;
            false
        }
        20 => {
            l.add_null_token();
            true
        }
        21 => {
            l.add(t::IDENTIFIER);
            false
        }
        22 => {
            l.add(t::MARKUP_ENTITY_REFERENCE);
            false
        }
        23 => {
            l.add(t::WHITESPACE);
            false
        }
        24 => {
            l.add(t::MARKUP_TAG_NAME);
            false
        }
        25 => {
            l.pushback(l.length());
            l.state = INTAG;
            false
        }
        26 => {
            l.pushback(1);
            l.state = INTAG;
            false
        }
        27 => {
            l.add_range(l.marked, l.marked, INTERNAL_INTAG);
            true
        }
        28 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        29 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE);
            false
        }
        30 => {
            l.state = YYINITIAL;
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        31 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE;
            false
        }
        32 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE;
            false
        }
        33 => {
            false
        }
        34 => {
            l.state = INTAG;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        35 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE);
            true
        }
        36 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE);
            true
        }
        37 => {
            l.add_range(l.start, (l.start_read + 2), t::FUNCTION);
            l.state = YYINITIAL;
            false
        }
        38 => {
            l.add_range(l.start, (l.start_read - 1), t::FUNCTION);
            l.add_end(INTERNAL_IN_BOLDITALIC1);
            true
        }
        39 => {
            l.add_range(l.start, (l.start_read - 1), t::FUNCTION);
            l.add_end(INTERNAL_IN_BOLDITALIC2);
            true
        }
        40 => {
            l.add_range(l.start, (l.start_read + 1), t::RESERVED_WORD_2);
            l.state = YYINITIAL;
            false
        }
        41 => {
            l.add_range(l.start, (l.start_read - 1), t::RESERVED_WORD_2);
            l.add_end(INTERNAL_IN_BOLD1);
            true
        }
        42 => {
            l.add_range(l.start, (l.start_read - 1), t::RESERVED_WORD_2);
            l.add_end(INTERNAL_IN_BOLD2);
            true
        }
        43 => {
            l.add_range(l.start, l.start_read, t::DATA_TYPE);
            l.state = YYINITIAL;
            false
        }
        44 => {
            l.add_range(l.start, (l.start_read - 1), t::DATA_TYPE);
            l.add_end(INTERNAL_IN_ITALIC1);
            true
        }
        45 => {
            l.add_range(l.start, (l.start_read - 1), t::DATA_TYPE);
            l.add_end(INTERNAL_IN_ITALIC2);
            true
        }
        46 => {
            l.add_range(l.start, (l.start_read + 1), t::OPERATOR);
            l.state = YYINITIAL;
            false
        }
        47 => {
            l.add_range(l.start, (l.start_read - 1), t::OPERATOR);
            l.add_end(INTERNAL_IN_STRIKETHROUGH);
            true
        }
        48 => {
            l.add_range(l.start, l.start_read, t::PREPROCESSOR);
            l.state = YYINITIAL;
            false
        }
        49 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_IN_CODE);
            true
        }
        50 => {
            l.add_range(l.start, (l.start_read + 2), t::PREPROCESSOR);
            l.state = YYINITIAL;
            false
        }
        51 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_IN_SYNTAX_HIGHLIGHTING);
            true
        }
        _ => true,
    }
}
