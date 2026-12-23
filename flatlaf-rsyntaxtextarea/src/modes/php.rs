//! Generated from `PHPTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const COMMENT: i32 = 1;
const DTD: i32 = 2;
const INTAG: i32 = 3;
const INTAG_CHECK_TAG_NAME: i32 = 4;
const INATTR_DOUBLE: i32 = 5;
const INATTR_SINGLE: i32 = 6;
const INTAG_SCRIPT: i32 = 7;
const INATTR_DOUBLE_SCRIPT: i32 = 8;
const INATTR_SINGLE_SCRIPT: i32 = 9;
const INTAG_STYLE: i32 = 10;
const INATTR_DOUBLE_STYLE: i32 = 11;
const INATTR_SINGLE_STYLE: i32 = 12;
const JAVASCRIPT: i32 = 13;
const JS_CHAR: i32 = 14;
const JS_STRING: i32 = 15;
const JS_MLC: i32 = 16;
const JS_DOCCOMMENT: i32 = 17;
const JS_EOL_COMMENT: i32 = 18;
const PHP: i32 = 19;
const PHP_MLC: i32 = 20;
const PHP_STRING: i32 = 21;
const PHP_CHAR: i32 = 22;
const CSS: i32 = 23;
const CSS_PROPERTY: i32 = 24;
const CSS_VALUE: i32 = 25;
const CSS_STRING: i32 = 26;
const CSS_CHAR_LITERAL: i32 = 27;
const CSS_C_STYLE_COMMENT: i32 = 28;
const JS_TEMPLATE_LITERAL: i32 = 29;
const JS_TEMPLATE_LITERAL_EXPR: i32 = 30;
const INTERNAL_ATTR_DOUBLE: i32 = -1;
const INTERNAL_ATTR_SINGLE: i32 = -2;
const INTERNAL_INTAG: i32 = -3;
const INTERNAL_INTAG_SCRIPT: i32 = -4;
const INTERNAL_ATTR_DOUBLE_QUOTE_SCRIPT: i32 = -5;
const INTERNAL_ATTR_SINGLE_QUOTE_SCRIPT: i32 = -6;
const INTERNAL_INTAG_STYLE: i32 = -7;
const INTERNAL_ATTR_DOUBLE_QUOTE_STYLE: i32 = -8;
const INTERNAL_ATTR_SINGLE_QUOTE_STYLE: i32 = -9;
const INTERNAL_IN_JS: i32 = -10;
const INTERNAL_IN_JS_MLC: i32 = -11;
const INTERNAL_IN_JS_COMMENT_DOCUMENTATION: i32 = -12;
const INTERNAL_IN_JS_STRING_INVALID: i32 = -13;
const INTERNAL_IN_JS_STRING_VALID: i32 = -14;
const INTERNAL_IN_JS_CHAR_INVALID: i32 = -15;
const INTERNAL_IN_JS_CHAR_VALID: i32 = -16;
const INTERNAL_CSS: i32 = -17;
const INTERNAL_CSS_PROPERTY: i32 = -18;
const INTERNAL_CSS_VALUE: i32 = -19;
const INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID: i32 = -23;
const INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID: i32 = -24;
const INTERNAL_CSS_STRING: i32 = -(1<<11);
const INTERNAL_CSS_CHAR: i32 = -(2<<11);
const INTERNAL_CSS_MLC: i32 = -(3<<11);
const INTERNAL_IN_PHP: i32 = -(4<<11);
const INTERNAL_IN_PHP_MLC: i32 = -(5<<11);
const INTERNAL_IN_PHP_STRING: i32 = -(6<<11);
const INTERNAL_IN_PHP_CHAR: i32 = -(7<<11);
const LANG_INDEX_DEFAULT: i32 = 0;
const LANG_INDEX_JS: i32 = 1;
const LANG_INDEX_CSS: i32 = 2;
const LANG_INDEX_PHP: i32 = 3;

#[derive(Default)]
pub(crate) struct Vars {
    pub css_prev_state: i32,
    pub complete_close_tags: bool,
    pub php_in_state: i32,
    pub php_in_lang_index: i32,
    pub valid_jsstring: bool,
    pub var_depths: Vec<bool>,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"<!\-\-"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<[sS][cC][rR][iI][pP][tT]"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<[sS][tT][yY][lL][eE]"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<!"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<((?:[A-Za-z])|(?:(0|(?:[1-9]))))+"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:</)((?:[A-Za-z])|(?:(0|(?:[1-9]))))+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"</"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([^ \t\n<\&]+))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\&][^; \t]*[;]?))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]+))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\-]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-\->"#, action: 14, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-"#, action: 12, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([\n]))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n>]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[2], regex: r#">"#, action: 16, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([\n]))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[Aa]|[aA][bB][bB][rR]|[aA][cC][rR][oO][nN][yY][mM]|[aA][dD][dD][rR][eE][sS][sS]|[aA][pP][pP][lL][eE][tT]|[aA][rR][eE][aA]|[aA][rR][tT][iI][cC][lL][eE]|[aA][sS][iI][dD][eE]|[aA][uU][dD][iI][oO]|[bB]|[bB][aA][sS][eE]|[bB][aA][sS][eE][fF][oO][nN][tT]|[bB][dD][oO]|[bB][gG][sS][oO][uU][nN][dD]|[bB][iI][gG]|[bB][lL][iI][nN][kK]|[bB][lL][oO][cC][kK][qQ][uU][oO][tT][eE]|[bB][oO][dD][yY]|[bB][rR]|[bB][uU][tT][tT][oO][nN]|[cC][aA][nN][vV][aA][sS]|[cC][aA][pP][tT][iI][oO][nN]|[cC][eE][nN][tT][eE][rR]|[cC][iI][tT][eE]|[cC][oO][dD][eE]|[cC][oO][lL]|[cC][oO][lL][gG][rR][oO][uU][pP]|[cC][oO][mM][mM][aA][nN][dD]|[cC][oO][mM][mM][eE][nN][tT]|[dD][dD]|[dD][aA][tT][aA][gG][rR][iI][dD]|[dD][aA][tT][aA][lL][iI][sS][tT]|[dD][aA][tT][aA][tT][eE][mM][pP][lL][aA][tT][eE]|[dD][eE][lL]|[dD][eE][tT][aA][iI][lL][sS]|[dD][fF][nN]|[dD][iI][aA][lL][oO][gG]|[dD][iI][rR]|[dD][iI][vV]|[dD][lL]|[dD][tT]|[eE][mM]|[eE][mM][bB][eE][dD]|[eE][vV][eE][nN][tT][sS][oO][uU][rR][cC][eE]|[fF][iI][eE][lL][dD][sS][eE][tT]|[fF][iI][gG][uU][rR][eE]|[fF][oO][nN][tT]|[fF][oO][oO][tT][eE][rR]|[fF][oO][rR][mM]|[fF][rR][aA][mM][eE]|[fF][rR][aA][mM][eE][sS][eE][tT]|[hH][123456]|[hH][eE][aA][dD]|[hH][eE][aA][dD][eE][rR]|[hH][rR]|[hH][tT][mM][lL]|[iI]|[iI][fF][rR][aA][mM][eE]|[iI][lL][aA][yY][eE][rR]|[iI][mM][gG]|[iI][nN][pP][uU][tT]|[iI][nN][sS]|[iI][sS][iI][nN][dD][eE][xX]|[kK][bB][dD]|[kK][eE][yY][gG][eE][nN]|[lL][aA][bB][eE][lL]|[lL][aA][yY][eE][rR]|[lL][eE][gG][eE][nN][dD]|[lL][iI]|[lL][iI][nN][kK]|[mM][aA][pP]|[mM][aA][rR][kK]|[mM][aA][rR][qQ][uU][eE][eE]|[mM][eE][nN][uU]|[mM][eE][tT][aA]|[mM][eE][tT][eE][rR]|[mM][uU][lL][tT][iI][cC][oO][lL]|[nN][aA][vV]|[nN][eE][sS][tT]|[nN][oO][bB][rR]|[nN][oO][eE][mM][bB][eE][dD]|[nN][oO][fF][rR][aA][mM][eE][sS]|[nN][oO][lL][aA][yY][eE][rR]|[nN][oO][sS][cC][rR][iI][pP][tT]|[oO][bB][jJ][eE][cC][tT]|[oO][lL]|[oO][pP][tT][gG][rR][oO][uU][pP]|[oO][pP][tT][iI][oO][nN]|[oO][uU][tT][pP][uU][tT]|[pP]|[pP][aA][rR][aA][mM]|[pP][lL][aA][iI][nN][tT][eE][xX][tT]|[pP][rR][eE]|[pP][rR][oO][gG][rR][eE][sS][sS]|[qQ]|[rR][uU][lL][eE]|[sS]|[sS][aA][mM][pP]|[sS][cC][rR][iI][pP][tT]|[sS][eE][cC][tT][iI][oO][nN]|[sS][eE][lL][eE][cC][tT]|[sS][eE][rR][vV][eE][rR]|[sS][mM][aA][lL][lL]|[sS][oO][uU][rR][cC][eE]|[sS][pP][aA][cC][eE][rR]|[sS][pP][aA][nN]|[sS][tT][rR][iI][kK][eE]|[sS][tT][rR][oO][nN][gG]|[sS][tT][yY][lL][eE]|[sS][uU][bB]|[sS][uU][pP]|[tT][aA][bB][lL][eE]|[tT][bB][oO][dD][yY]|[tT][dD]|[tT][eE][xX][tT][aA][rR][eE][aA]|[tT][fF][oO][oO][tT]|[tT][hH]|[tT][hH][eE][aA][dD]|[tT][iI][mM][eE]|[tT][iI][tT][lL][eE]|[tT][rR]|[tT][tT]|[uU]|[uU][lL]|[vV][aA][rR]|[vV][iI][dD][eE][oO]"#, action: 18, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^\n]"#, action: 20, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"/"#, action: 23, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:([ \t\x0c]+))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"="#, action: 25, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"/>"#, action: 26, kind: Kind::Normal },
        Rule { states: &[3], regex: r#">"#, action: 26, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"["]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[']"#, action: 28, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 29, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^"<]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"["]"#, action: 30, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 29, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^'<]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[']"#, action: 30, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"/>"#, action: 33, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"/"#, action: 23, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"(?:([ \t\x0c]+))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"="#, action: 25, kind: Kind::Normal },
        Rule { states: &[7], regex: r#">"#, action: 34, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"["]"#, action: 35, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[']"#, action: 36, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 29, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"[^"<]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"["]"#, action: 38, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 29, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"[^'<]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"[']"#, action: 38, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"/>"#, action: 33, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"/"#, action: 23, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"(?:([ \t\x0c]+))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"="#, action: 25, kind: Kind::Normal },
        Rule { states: &[10], regex: r#">"#, action: 41, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"["]"#, action: 42, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"[']"#, action: 43, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 29, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"[^"<]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"["]"#, action: 45, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 29, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[^'<]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[']"#, action: 45, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:</)[sS][cC][rR][iI][pP][tT]>))"#, action: 48, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"break|continue|delete|else|for|function|if|in|new|this|typeof|var|void|while|with"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"return"#, action: 50, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"each"#, action: 51, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"let"#, action: 52, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"abstract"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"boolean"#, action: 53, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"byte"#, action: 53, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"case"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"catch"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"char"#, action: 53, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"class"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"const"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"debugger"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"default"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"do"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"double"#, action: 53, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"enum"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"export"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"extends"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"final"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"finally"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"float"#, action: 53, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"goto"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"implements"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"import"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"instanceof"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"int"#, action: 53, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"interface"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"long"#, action: 53, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"native"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"package"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"private"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"protected"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"public"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"short"#, action: 53, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"static"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"super"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"switch"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"synchronized"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"throw"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"throws"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"transient"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"try"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"volatile"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"null"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:true)|(?:false)))"#, action: 54, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"NaN"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"Infinity"#, action: 49, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"eval|parseInt|parseFloat|escape|unescape|isNaN|isFinite"#, action: 55, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:([\n]))"#, action: 56, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:((?:[A-Za-z])|_|(?:\$)))(?:((?:((?:[A-Za-z])|_|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:([ \t\x0c]+))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[']"#, action: 57, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"["]"#, action: 58, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[`]"#, action: 59, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"/\*\*/"#, action: 60, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:(?:/\*))"#, action: 61, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:(?:/\*\*))"#, action: 62, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:(?://))"#, action: 63, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:(/([^\*\\/]|\\[^\n])([^/\\]|\\[^\n])*/[gim]*))"#, action: 64, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:([\(\)\{\}\[\]\]]))"#, action: 65, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:([;,\.]))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 66, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 67, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 68, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 69, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 70, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[^\n]"#, action: 70, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 71, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"[^\n\\"<]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\n"#, action: 72, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 12, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\x"#, action: 73, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 12, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\u"#, action: 73, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\[^\n]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\"#, action: 74, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"""#, action: 75, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 76, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"[^\n\\'<]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 12, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\x"#, action: 73, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 12, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\u"#, action: 73, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\[^\n]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\"#, action: 77, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"'"#, action: 78, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\n"#, action: 79, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"[^\n\\\$`]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 12, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\\x"#, action: 73, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 12, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\\u"#, action: 73, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\\[^\n]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"(?:((?:\$\{)))"#, action: 80, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\$"#, action: 12, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"`"#, action: 81, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\\"#, action: 82, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\n"#, action: 83, kind: Kind::Normal },
        Rule { states: &[30], regex: r#"[^\}\$\n]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[30], regex: r#"\}"#, action: 84, kind: Kind::Normal },
        Rule { states: &[30], regex: r#"(?:((?:\$\{)))"#, action: 85, kind: Kind::Normal },
        Rule { states: &[30], regex: r#"\$"#, action: 12, kind: Kind::Normal },
        Rule { states: &[30], regex: r#"\n"#, action: 86, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"[^hwf<\n\*]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 87, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"[hwf]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"(?:((?:</)[sS][cC][rR][iI][pP][tT]>))"#, action: 88, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"(?:(?:\*/))"#, action: 89, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"\*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"\n"#, action: 90, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"[^hwf@\{\n<\*]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 91, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"[hwf]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"@(?:((?:abstract)|(?:access)|(?:alias)|(?:augments)|(?:author)|(?:borrows)|(?:callback)|(?:classdesc)|(?:constant)|(?:constructor)|(?:constructs)|(?:copyright)|(?:default)|(?:deprecated)|(?:desc)|(?:enum)|(?:event)|(?:example)|(?:exports)|(?:external)|(?:file)|(?:fires)|(?:global)|(?:ignore)|(?:inner)|(?:instance)|(?:kind)|(?:lends)|(?:license)|(?:link)|(?:member)|(?:memberof)|(?:method)|(?:mixes)|(?:mixin)|(?:module)|(?:name)|(?:namespace)|(?:param)|(?:private)|(?:property)|(?:protected)|(?:public)|(?:readonly)|(?:requires)|(?:return)|(?:returns)|(?:see)|(?:since)|(?:static)|(?:summary)|(?:this)|(?:throws)|(?:todo)|(?:type)|(?:typedef)|(?:variation)|(?:version)))"#, action: 92, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"@"#, action: 12, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"(?:\{@)(?:((?:link)|(?:linkplain)|(?:linkcode)|(?:tutorial)))[^\}]*(?:\})"#, action: 92, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"\{"#, action: 12, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"\n"#, action: 93, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"<[/]?((?:[A-Za-z])[^>]*)?>"#, action: 94, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"(?:(?:\*/))"#, action: 95, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"\*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"[^hwf<\n]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 97, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"[hwf]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"(?:((?:</)[sS][cC][rR][iI][pP][tT]>))"#, action: 98, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"\n"#, action: 99, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"(?:((?:</)[sS][tT][yY][lL][eE]>))"#, action: 100, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"(?:(((?:\*)|(?:\.)|(?:((?:((?:[A-Za-z])|_))|[\-])))((?:((?:((?:[A-Za-z])|_))|[\-]))|(?:\.)|(?:(0|(?:[1-9]))))*))"#, action: 53, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"(?:(:((?:root)|(?:nth\-child)|(?:nth\-last\-child)|(?:nth\-of\-type)|(?:nth\-last\-of\-type)|(?:first\-child)|(?:last\-child)|(?:first\-of\-type)|(?:last\-of\-type)|(?:only\-child)|(?:only\-of\-type)|(?:empty)|(?:link)|(?:visited)|(?:active)|(?:hover)|(?:focus)|(?:target)|(?:lang)|(?:enabled)|(?:disabled)|(?:checked)|(?::first\-line)|(?::first\-letter)|(?::before)|(?::after)|(?:not))))"#, action: 49, kind: Kind::Normal },
        Rule { states: &[23], regex: r#":"#, action: 53, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"(?:(@(?:(((?:\*)|(?:\.)|(?:((?:((?:[A-Za-z])|_))|[\-])))((?:((?:((?:[A-Za-z])|_))|[\-]))|(?:\.)|(?:(0|(?:[1-9]))))*))))"#, action: 101, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"(?:((?:\#)(?:(((?:\*)|(?:\.)|(?:((?:((?:[A-Za-z])|_))|[\-])))((?:((?:((?:[A-Za-z])|_))|[\-]))|(?:\.)|(?:(0|(?:[1-9]))))*))))"#, action: 102, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"\{"#, action: 103, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"[,]"#, action: 9, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"""#, action: 104, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"'"#, action: 105, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"[\+>\~\^\$\|=]"#, action: 25, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"(?:([;\(\)\[\]]))"#, action: 65, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"(?:([ \t\x0c]+))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"(?:((?:(?:/\*))))"#, action: 106, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"[^\n]"#, action: 9, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"\n"#, action: 107, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"(?:((?:</)[sS][tT][yY][lL][eE]>))"#, action: 100, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"(?:([\*]?(?:((?:((?:[A-Za-z])|_))|[\-]))((?:((?:((?:[A-Za-z])|_))|[\-]))|(?:(0|(?:[1-9]))))*))"#, action: 49, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"\}"#, action: 108, kind: Kind::Normal },
        Rule { states: &[24], regex: r#":"#, action: 109, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"(?:([ \t\x0c]+))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"(?:((?:(?:/\*))))"#, action: 106, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"[^\n]"#, action: 9, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"\n"#, action: 110, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"(?:((?:</)[sS][tT][yY][lL][eE]>))"#, action: 100, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"(?:((?:((?:((?:((?:[A-Za-z])|_))|[\-]))|[\\/]))*))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"!important"#, action: 111, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"(?:((?:((?:((?:((?:((?:[A-Za-z])|_))|[\-]))|[\\/]))*))\())"#, action: 112, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"(?:((?:([\-]?(?:(0|(?:[1-9])))+([0-9\.]+)?(pt|pc|in|mm|cm|em|ex|px|ms|s|%)?))|(?:((?:\#)[0-9a-fA-F]+))))"#, action: 66, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"""#, action: 104, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"'"#, action: 105, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\)"#, action: 65, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"[;]"#, action: 113, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"[,\.]"#, action: 9, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\}"#, action: 108, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"(?:([ \t\x0c]+))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"(?:((?:(?:/\*))))"#, action: 106, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"[^\n]"#, action: 9, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\n"#, action: 114, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 76, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"[^\n\\"<]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"\\[^\n]?"#, action: 12, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"""#, action: 115, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"\n"#, action: 116, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 76, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"[^\n\\'<]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"\\[^\n]?"#, action: 12, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"'"#, action: 117, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"\n"#, action: 118, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"(?:((?:<\?)(?:php)?))"#, action: 76, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"[^hwf\n\*<]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"<"#, action: 12, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 87, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"[hwf]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"(?:((?:(?:\*/))))"#, action: 119, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"\*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"\n"#, action: 120, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"\?>"#, action: 121, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(@(?:((?:((?:[A-Za-z])|_|(?:\$)))(?:((?:((?:[A-Za-z])|_|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*)))"#, action: 122, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"__CLASS__|__DIR__|__FILE__|__FUNCTION__|__METHOD__|__NAMESPACE__|abstract|and|array|as|break|case|catch|cfunction|class|clone|const|continue|declare|default|die|do|echo|else|elseif|empty|enddeclare|endfor|endforeach|endif|endswitch|endwhile|eval|extends|final|for|foreach|function|global|goto|if|implements|include|include_once|interface|instanceof|isset|list|namespace|new|old_function|or|print|private|protected|public|require|require_once|static|switch|throw|try|unset|use|var|while|xor|parent|self|stdClass"#, action: 49, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"exit|return"#, action: 50, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"__call|__construct|__getfunctions|__getlastrequest|__getlastresponse|__gettypes|__tostring|abs|acos|acosh|add|((?:add)((?:_namespace)|(?:_root)|(?:action)|(?:color)|(?:cslashes)|(?:entry)|(?:fill)|(?:function)|(?:shape)|(?:slashes)|(?:string)))|aggregate|aggregate_info|aggregate_methods|aggregate_methods_by_list|aggregate_methods_by_regexp|aggregate_properties|aggregate_properties_by_list|aggregate_properties_by_regexp|aggregation_info|align|((?:apd_)((?:breakpoint)|(?:callstack)|(?:clunk)|(?:continue)|(?:croak)|(?:dump_function_table)|(?:dump_persistent_resources)|(?:dump_regular_resources)|(?:echo)|(?:get_active_symbols)|(?:set_pprof_trace)|(?:set_session)|(?:set_session_trace)|(?:set_socket_session_trace)))|append|append_child|append_sibling|appendchild|appenddata|((?:array_)((?:change_key_case)|(?:chunk)|(?:combine)|(?:count_values)|(?:diff)|(?:diff_assoc)|(?:diff_key)|(?:diff_uassoc)|(?:diff_ukey)|(?:fill)|(?:filter)|(?:flip)|(?:intersect)|(?:intersect_assoc)|(?:intersect_key)|(?:intersect_uassoc)|(?:intersect_ukey)|(?:key_exists)|(?:keys)|(?:map)|(?:merge)|(?:merge_recursive)|(?:multisort)|(?:pad)|(?:pop)|(?:push)|(?:rand)|(?:reduce)|(?:reverse)|(?:search)|(?:shift)|(?:slice)|(?:splice)|(?:sum)|(?:udiff)|(?:udiff_assoc)|(?:udiff_uassoc)|(?:uintersect)|(?:uintersect_assoc)|(?:uintersect_uassoc)|(?:unique)|(?:unshift)|(?:values)|(?:walk)|(?:walk_recursive)))|arsort|ascii2ebcdic|asin|asinh|asort|assert|assert_options|assign|assignelem|asxml|atan|atan2|atanh|attreditable|attributes|base64_decode|base64_encode|base_convert|basename|bcadd|bccomp|bcdiv|bcmod|bcmul|bcpow|bcpowmod|bcscale|bcsqrt|bcsub|begintransaction|bin2hex|bind_textdomain_codeset|bindcolumn|bindec|bindparam|bindtextdomain|bzclose|bzcompress|bzdecompress|bzerrno|bzerror|bzerrstr|bzflush|bzopen|bzread|bzwrite|cal_days_in_month|cal_from_jd|cal_info|cal_to_jd|call_user_func|call_user_func_array|call_user_method|call_user_method_array|((?:ccvs_)((?:add)|(?:auth)|(?:command)|(?:count)|(?:delete)|(?:done)|(?:init)|(?:lookup)|(?:new)|(?:report)|(?:return)|(?:reverse)|(?:sale)|(?:status)|(?:textvalue)|(?:void)))|ceil|chdir|checkdate|checkdnsrr|checkin|checkout|chgrp|child_nodes|children|chmod|chop|chown|chr|chroot|chunk_split|class_exists|class_implements|class_parents|classkit_import|classkit_method_add|classkit_method_copy|classkit_method_redefine|classkit_method_remove|classkit_method_rename|clearstatcache|clone_node|clonenode|close|closedir|closelog|com|commit|compact|connect|connection_aborted|connection_status|connection_timeout|constant|content|convert_cyr_string|convert_uudecode|convert_uuencode|copy|cos|cosh|count|count_chars|crack_check|crack_closedict|crack_getlastmessage|crack_opendict|crc32|((?:create)((?:_attribute)|(?:_cdata_section)|(?:_comment)|(?:_element)|(?:_element_ns)|(?:_entity_reference)|(?:_function)|(?:_processing_instruction)|(?:_text_node)|(?:attribute)|(?:attributens)|(?:cdatasection)|(?:comment)|(?:document)|(?:documentfragment)|(?:documenttype)|(?:element)|(?:elementns)|(?:entityreference)|(?:processinginstruction)|(?:textnode)))|crypt|((?:curl_)((?:close)|(?:copy_handle)|(?:errno)|(?:error)|(?:exec)|(?:getinfo)|(?:init)|(?:multi_add_handle)|(?:multi_close)|(?:multi_exec)|(?:multi_getcontent)|(?:multi_info_read)|(?:multi_init)|(?:multi_remove_handle)|(?:multi_select)|(?:setopt)|(?:version)))|current|cybercash_base64_decode|cybercash_base64_encode|cybercash_decr|cybercash_encr|cyrus_authenticate|cyrus_bind|cyrus_close|cyrus_connect|cyrus_query|cyrus_unbind|data|date|date_sunrise|date_sunset|dblist|dbmclose|dbmdelete|dbmexists|dbmfetch|dbmfirstkey|dbminsert|dbmnextkey|dbmopen|dbmreplace|dbstat|dcgettext|dcngettext|dcstat|deaggregate|debug_backtrace|debug_print_backtrace|debug_zval_dump|debugger_off|debugger_on|decbin|dechex|decoct|decrement|define|define_syslog_variables|defined|deg2rad|delete|deletedata|description|dgettext|((?:dio_)((?:close)|(?:fcntl)|(?:open)|(?:read)|(?:seek)|(?:stat)|(?:tcsetattr)|(?:truncate)|(?:write)))|dir|dirname|disk_free_space|disk_total_space|diskfreespace|dl|dngettext|dns_check_record|dns_get_mx|dns_get_record|doctype|document_element|dom_import_simplexml|((?:domxml_)((?:new_doc)|(?:open_file)|(?:open_mem)|(?:version)|(?:xmltree)|(?:xslt_stylesheet)|(?:xslt_stylesheet_doc)|(?:xslt_stylesheet_file)))|dotnet|dotnet_load|doubleval|drawcurve|drawcurveto|drawline|drawlineto|dstanchors|dstofsrcanchors|dump_file|dump_mem|dump_node|each|easter_date|easter_days|ebcdic2ascii|end|entities|eof|erase|ereg|ereg_replace|eregi|eregi_replace|error_log|error_reporting|errorcode|errorinfo|escapeshellarg|escapeshellcmd|exec|execute|exif_imagetype|exif_read_data|exif_tagname|exif_thumbnail|exp|explode|expm1|export|extension_loaded|extract|ezmlm_hash|fclose|feof|fetch|fetchall|fetchsingle|fflush|fgetc|fgetcsv|fgets|fgetss|file|((?:file)((?:_exists)|(?:_get_contents)|(?:_put_contents)|(?:atime)|(?:ctime)|(?:group)|(?:inode)|(?:mtime)|(?:owner)|(?:perms)|(?:pro)|(?:pro_fieldcount)|(?:pro_fieldname)|(?:pro_fieldtype)|(?:pro_fieldwidth)|(?:pro_retrieve)|(?:pro_rowcount)|(?:size)|(?:type)))|find|first_child|floatval|flock|floor|flush|fmod|fnmatch|fopen|fpassthru|fprintf|fputcsv|fputs|fread|free|frenchtojd|fribidi_log2vis|fscanf|fseek|fsockopen|fstat|ftell|ftok|((?:ftp_)((?:alloc)|(?:cdup)|(?:chdir)|(?:chmod)|(?:close)|(?:connect)|(?:delete)|(?:exec)|(?:fget)|(?:fput)|(?:get)|(?:get_option)|(?:login)|(?:mdtm)|(?:mkdir)|(?:nb_continue)|(?:nb_fget)|(?:nb_fput)|(?:nb_get)|(?:nb_put)|(?:nlist)|(?:pasv)|(?:put)|(?:pwd)|(?:quit)|(?:raw)|(?:rawlist)|(?:rename)|(?:rmdir)|(?:set_option)|(?:site)|(?:size)|(?:ssl_connect)|(?:systype)))|ftruncate|ftstat|func_get_arg|func_get_args|func_num_args|function_exists|fwrite|gd_info|get|((?:get)((?:_attr)|(?:_attribute)|(?:_attribute_node)|(?:_browser)|(?:_cfg_var)|(?:_class)|(?:_class_methods)|(?:_class_vars)|(?:_content)|(?:_current_user)|(?:_declared_classes)|(?:_declared_interfaces)|(?:_defined_constants)|(?:_defined_functions)|(?:_defined_vars)|(?:_element_by_id)|(?:_elements_by_tagname)|(?:_extension_funcs)|(?:_headers)|(?:_html_translation_table)|(?:_include_path)|(?:_included_files)|(?:_loaded_extensions)|(?:_magic_quotes_gpc)|(?:_magic_quotes_runtime)|(?:_meta_tags)|(?:_nodes)|(?:_object_vars)|(?:_parent_class)|(?:_required_files)|(?:_resource_type)|(?:allheaders)|(?:atime)|(?:attr)|(?:attribute)|(?:attributenode)|(?:attributenodens)|(?:attributens)|(?:buffering)|(?:children)|(?:crc)|(?:ctime)|(?:cwd)|(?:date)|(?:depth)|(?:elem)|(?:elementbyid)|(?:elementsbytagname)|(?:elementsbytagnamens)|(?:env)|(?:filename)|(?:filetime)|(?:functions)|(?:group)|(?:height)|(?:hostbyaddr)|(?:hostbyname)|(?:hostbynamel)|(?:hostos)|(?:imagesize)|(?:inneriterator)|(?:inode)|(?:iterator)|(?:lastmod)|(?:method)|(?:mtime)|(?:mxrr)|(?:mygid)|(?:myinode)|(?:mypid)|(?:myuid)|(?:name)|(?:nameditem)|(?:nameditemns)|(?:opt)|(?:owner)|(?:packedsize)|(?:path)|(?:pathname)|(?:perms)|(?:position)|(?:protobyname)|(?:protobynumber)|(?:randmax)|(?:rusage)|(?:servbyname)|(?:servbyport)|(?:shape1)|(?:shape2)|(?:size)|(?:stats)|(?:subiterator)|(?:text)|(?:timeofday)|(?:type)|(?:unpackedsize)|(?:version)|(?:width)))|glob|gmdate|gmmktime|((?:gmp_)((?:abs)|(?:add)|(?:and)|(?:clrbit)|(?:cmp)|(?:com)|(?:div)|(?:div_q)|(?:div_qr)|(?:div_r)|(?:divexact)|(?:fact)|(?:gcd)|(?:gcdext)|(?:hamdist)|(?:init)|(?:intval)|(?:invert)|(?:jacobi)|(?:legendre)|(?:mod)|(?:mul)|(?:neg)|(?:or)|(?:perfect_square)|(?:popcount)|(?:pow)|(?:powm)|(?:prob_prime)|(?:random)|(?:scan0)|(?:scan1)|(?:setbit)|(?:sign)|(?:sqrt)|(?:sqrtrem)|(?:strval)|(?:sub)|(?:xor)))|gmstrftime|gregoriantojd|((?:gz)((?:close)|(?:compress)|(?:deflate)|(?:encode)|(?:eof)|(?:file)|(?:getc)|(?:gets)|(?:getss)|(?:inflate)|(?:open)|(?:passthru)|(?:puts)|(?:read)|(?:rewind)|(?:seek)|(?:tell)|(?:uncompress)|(?:write)))|handle|((?:has)((?:_attribute)|(?:_attributes)|(?:_child_nodes)|(?:attribute)|(?:attributens)|(?:attributes)|(?:childnodes)|(?:children)|(?:feature)|(?:next)|(?:siblings)))|header|headers_list|headers_sent|hebrev|hebrevc|hexdec|highlight_file|highlight_string|html_dump_mem|html_entity_decode|htmlentities|htmlspecialchars|((?:http_)((?:build_query)|(?:response_code)))|((?:hw_)((?:array2objrec)|(?:changeobject)|(?:children)|(?:childrenobj)|(?:close)|(?:connect)|(?:connection_info)|(?:cp)|(?:deleteobject)|(?:docbyanchor)|(?:docbyanchorobj)|(?:document_attributes)|(?:document_bodytag)|(?:document_content)|(?:document_setcontent)|(?:document_size)|(?:dummy)|(?:edittext)|(?:error)|(?:errormsg)|(?:free_document)|(?:getanchors)|(?:getanchorsobj)|(?:getandlock)|(?:getchildcoll)|(?:getchildcollobj)|(?:getchilddoccoll)|(?:getchilddoccollobj)|(?:getobject)|(?:getobjectbyquery)|(?:getobjectbyquerycoll)|(?:getobjectbyquerycollobj)|(?:getobjectbyqueryobj)|(?:getparents)|(?:getparentsobj)|(?:getrellink)|(?:getremote)|(?:getremotechildren)|(?:getsrcbydestobj)|(?:gettext)|(?:getusername)|(?:identify)|(?:incollections)|(?:info)|(?:inscoll)|(?:insdoc)|(?:insertanchors)|(?:insertdocument)|(?:insertobject)|(?:mapid)|(?:modifyobject)|(?:mv)|(?:new_document)|(?:objrec2array)|(?:output_document)|(?:pconnect)|(?:pipedocument)|(?:root)|(?:setlinkroot)|(?:stat)|(?:unlock)|(?:who)))|hwapi_hgcsp|hwstat|hypot|((?:ibase_)((?:add_user)|(?:affected_rows)|(?:backup)|(?:blob_add)|(?:blob_cancel)|(?:blob_close)|(?:blob_create)|(?:blob_echo)|(?:blob_get)|(?:blob_import)|(?:blob_info)|(?:blob_open)|(?:close)|(?:commit)|(?:commit_ret)|(?:connect)|(?:db_info)|(?:delete_user)|(?:drop_db)|(?:errcode)|(?:errmsg)|(?:execute)|(?:fetch_assoc)|(?:fetch_object)|(?:fetch_row)|(?:field_info)|(?:free_event_handler)|(?:free_query)|(?:free_result)|(?:gen_id)|(?:maintain_db)|(?:modify_user)|(?:name_result)|(?:num_fields)|(?:num_params)|(?:param_info)|(?:pconnect)|(?:prepare)|(?:query)|(?:restore)|(?:rollback)|(?:rollback_ret)|(?:server_info)|(?:service_attach)|(?:service_detach)|(?:set_event_handler)|(?:timefmt)|(?:trans)|(?:wait_event)))|iconv|((?:iconv_)((?:get_encoding)|(?:mime_decode)|(?:mime_decode_headers)|(?:mime_encode)|(?:set_encoding)|(?:strlen)|(?:strpos)|(?:strrpos)|(?:substr)))|identify|ignore_user_abort|((?:image)((?:2wbmp)|(?:_type_to_extension)|(?:_type_to_mime_type)|(?:alphablending)|(?:antialias)|(?:arc)|(?:char)|(?:charup)|(?:colorallocate)|(?:colorallocatealpha)|(?:colorat)|(?:colorclosest)|(?:colorclosestalpha)|(?:colorclosesthwb)|(?:colordeallocate)|(?:colorexact)|(?:colorexactalpha)|(?:colormatch)|(?:colorresolve)|(?:colorresolvealpha)|(?:colorset)|(?:colorsforindex)|(?:colorstotal)|(?:colortransparent)|(?:copy)|(?:copymerge)|(?:copymergegray)|(?:copyresampled)|(?:copyresized)|(?:create)|(?:createfromgd)|(?:createfromgd2)|(?:createfromgd2part)|(?:createfromgif)|(?:createfromjpeg)|(?:createfrompng)|(?:createfromstring)|(?:createfromwbmp)|(?:createfromxbm)|(?:createfromxpm)|(?:createtruecolor)|(?:dashedline)|(?:destroy)|(?:ellipse)|(?:fill)|(?:filledarc)|(?:filledellipse)|(?:filledpolygon)|(?:filledrectangle)|(?:filltoborder)|(?:filter)|(?:fontheight)|(?:fontwidth)|(?:ftbbox)|(?:fttext)|(?:gammacorrect)|(?:gd)|(?:gd2)|(?:gif)|(?:interlace)|(?:istruecolor)|(?:jpeg)|(?:layereffect)|(?:line)|(?:loadfont)|(?:palettecopy)|(?:png)|(?:polygon)|(?:psbbox)|(?:pscopyfont)|(?:psencodefont)|(?:psextendfont)|(?:psfreefont)|(?:psloadfont)|(?:psslantfont)|(?:pstext)|(?:rectangle)|(?:rotate)|(?:savealpha)|(?:setbrush)|(?:setpixel)|(?:setstyle)|(?:setthickness)|(?:settile)|(?:string)|(?:stringup)|(?:sx)|(?:sy)|(?:truecolortopalette)|(?:ttfbbox)|(?:ttftext)|(?:types)|(?:wbmp)|(?:xbm)))|((?:imap_)((?:8bit)|(?:alerts)|(?:append)|(?:base64)|(?:binary)|(?:body)|(?:bodystruct)|(?:check)|(?:clearflag_full)|(?:close)|(?:createmailbox)|(?:delete)|(?:deletemailbox)|(?:errors)|(?:expunge)|(?:fetch_overview)|(?:fetchbody)|(?:fetchheader)|(?:fetchstructure)|(?:get_quota)|(?:get_quotaroot)|(?:getacl)|(?:getmailboxes)|(?:getsubscribed)|(?:header)|(?:headerinfo)|(?:headers)|(?:last_error)|(?:list)|(?:listmailbox)|(?:listscan)|(?:listsubscribed)|(?:lsub)|(?:mail)|(?:mail_compose)|(?:mail_copy)|(?:mail_move)|(?:mailboxmsginfo)|(?:mime_header_decode)|(?:msgno)|(?:num_msg)|(?:num_recent)|(?:open)|(?:ping)|(?:qprint)|(?:renamemailbox)|(?:reopen)|(?:rfc822_parse_adrlist)|(?:rfc822_parse_headers)|(?:rfc822_write_address)|(?:scanmailbox)|(?:search)|(?:set_quota)|(?:setacl)|(?:setflag_full)|(?:sort)|(?:status)|(?:subscribe)|(?:thread)|(?:timeout)|(?:uid)|(?:undelete)|(?:unsubscribe)|(?:utf7_decode)|(?:utf7_encode)|(?:utf8)))|implode|import|import_request_variables|importnode|in_array|increment|inet_ntop|inet_pton|info|((?:ini_)((?:alter)|(?:get)|(?:get_all)|(?:restore)|(?:set)))|insert|insert_before|insertanchor|insertbefore|insertcollection|insertdata|insertdocument|interface_exists|internal_subset|intval|ip2long|iptcembed|iptcparse|((?:is_)(a|(?:array)|(?:blank_node)|(?:bool)|(?:callable)|(?:dir)|(?:double)|(?:executable)|(?:file)|(?:finite)|(?:float)|(?:infinite)|(?:int)|(?:integer)|(?:link)|(?:long)|(?:nan)|(?:null)|(?:numeric)|(?:object)|(?:readable)|(?:real)|(?:resource)|(?:scalar)|(?:soap_fault)|(?:string)|(?:subclass_of)|(?:uploaded_file)|(?:writable)|(?:writeable)))|((?:is)((?:asp)|(?:comment)|(?:dir)|(?:dot)|(?:executable)|(?:file)|(?:html)|(?:id)|(?:jste)|(?:link)|(?:php)|(?:readable)|(?:samenode)|(?:supported)|(?:text)|(?:whitespaceinelementcontent)|(?:writable)|(?:xhtml)|(?:xml)))|item|iterator_count|iterator_to_array|java_last_exception_clear|java_last_exception_get|jddayofweek|jdmonthname|jdtofrench|jdtogregorian|jdtojewish|jdtojulian|jdtounix|jewishtojd|join|jpeg2wbmp|((?:json_)((?:decode)|(?:encode)|(?:last_error)((?:_msg))?))|juliantojd|key|krsort|ksort|langdepvalue|last_child|lastinsertid|lcg_value|((?:ldap_)((?:8859_to_t61)|(?:add)|(?:bind)|(?:close)|(?:compare)|(?:connect)|(?:count_entries)|(?:delete)|(?:dn2ufn)|(?:err2str)|(?:errno)|(?:error)|(?:explode_dn)|(?:first_attribute)|(?:first_entry)|(?:first_reference)|(?:free_result)|(?:get_attributes)|(?:get_dn)|(?:get_entries)|(?:get_option)|(?:get_values)|(?:get_values_len)|(?:list)|(?:mod_add)|(?:mod_del)|(?:mod_replace)|(?:modify)|(?:next_attribute)|(?:next_entry)|(?:next_reference)|(?:parse_reference)|(?:parse_result)|(?:read)|(?:rename)|(?:sasl_bind)|(?:search)|(?:set_option)|(?:set_rebind_proc)|(?:sort)|(?:start_tls)|(?:t61_to_8859)|(?:unbind)))|levenshtein|link|linkinfo|load|loadhtml|loadhtmlfile|loadxml|localeconv|localtime|lock|log|log10|log1p|long2ip|lookupnamespaceuri|lookupprefix|lstat|ltrim|lzf_compress|lzf_decompress|lzf_optimized_for|mail|main|max|((?:mb_)((?:convert_case)|(?:convert_encoding)|(?:convert_kana)|(?:convert_variables)|(?:decode_mimeheader)|(?:decode_numericentity)|(?:detect_encoding)|(?:detect_order)|(?:encode_mimeheader)|(?:encode_numericentity)|(?:ereg)|(?:ereg_match)|(?:ereg_replace)|(?:ereg_search)|(?:ereg_search_getpos)|(?:ereg_search_getregs)|(?:ereg_search_init)|(?:ereg_search_pos)|(?:ereg_search_regs)|(?:ereg_search_setpos)|(?:eregi)|(?:eregi_replace)|(?:get_info)|(?:http_input)|(?:http_output)|(?:internal_encoding)|(?:language)|(?:list_encodings)|(?:output_handler)|(?:parse_str)|(?:preferred_mime_name)|(?:regex_encoding)|(?:regex_set_options)|(?:send_mail)|(?:split)|(?:strcut)|(?:strimwidth)|(?:strlen)|(?:strpos)|(?:strrpos)|(?:strtolower)|(?:strtoupper)|(?:strwidth)|(?:substitute_character)|(?:substr)|(?:substr_count)))|((?:mcal_)((?:append_event)|(?:close)|(?:create_calendar)|(?:date_compare)|(?:date_valid)|(?:day_of_week)|(?:day_of_year)|(?:days_in_month)|(?:delete_calendar)|(?:delete_event)|(?:event_add_attribute)|(?:event_init)|(?:event_set_alarm)|(?:event_set_category)|(?:event_set_class)|(?:event_set_description)|(?:event_set_end)|(?:event_set_recur_daily)|(?:event_set_recur_monthly_mday)|(?:event_set_recur_monthly_wday)|(?:event_set_recur_none)|(?:event_set_recur_weekly)|(?:event_set_recur_yearly)|(?:event_set_start)|(?:event_set_title)|(?:expunge)|(?:fetch_current_stream_event)|(?:fetch_event)|(?:is_leap_year)|(?:list_alarms)|(?:list_events)|(?:next_recurrence)|(?:open)|(?:popen)|(?:rename_calendar)|(?:reopen)|(?:snooze)|(?:store_event)|(?:time_valid)|(?:week_of_year)))|((?:mcrypt_)((?:cbc)|(?:cfb)|(?:create_iv)|(?:decrypt)|(?:ecb)|(?:enc_get_algorithms_name)|(?:enc_get_block_size)|(?:enc_get_iv_size)|(?:enc_get_key_size)|(?:enc_get_modes_name)|(?:enc_get_supported_key_sizes)|(?:enc_is_block_algorithm)|(?:enc_is_block_algorithm_mode)|(?:enc_is_block_mode)|(?:enc_self_test)|(?:encrypt)|(?:generic)|(?:generic_deinit)|(?:generic_end)|(?:generic_init)|(?:get_block_size)|(?:get_cipher_name)|(?:get_iv_size)|(?:get_key_size)|(?:list_algorithms)|(?:list_modes)|(?:module_close)|(?:module_get_algo_block_size)|(?:module_get_algo_key_size)|(?:module_get_supported_key_sizes)|(?:module_is_block_algorithm)|(?:module_is_block_algorithm_mode)|(?:module_is_block_mode)|(?:module_open)|(?:module_self_test)|(?:ofb)))|md5|md5_file|mdecrypt_generic|memcache_debug|memory_get_usage|metaphone|method_exists|mhash|mhash_count|mhash_get_block_size|mhash_get_hash_name|mhash_keygen_s2k|microtime|mime_content_type|mimetype|min|ming_setcubicthreshold|ming_setscale|ming_useswfversion|mkdir|mktime|money_format|move|move_uploaded_file|movepen|movepento|moveto|((?:msession_)((?:connect)|(?:count)|(?:create)|(?:destroy)|(?:disconnect)|(?:find)|(?:get)|(?:get_array)|(?:get_data)|(?:inc)|(?:list)|(?:listvar)|(?:lock)|(?:plugin)|(?:randstr)|(?:set)|(?:set_array)|(?:set_data)|(?:timeout)|(?:uniq)|(?:unlock)))|msg_get_queue|msg_receive|msg_remove_queue|msg_send|msg_set_queue|msg_stat_queue|msql|mt_getrandmax|mt_rand|mt_srand|name|natcasesort|natsort|next|next_sibling|nextframe|ngettext|nl2br|nl_langinfo|((?:node_)((?:name)|(?:type)|(?:value)))|normalize|notations|((?:notes_)((?:body)|(?:copy_db)|(?:create_db)|(?:create_note)|(?:drop_db)|(?:find_note)|(?:header_info)|(?:list_msgs)|(?:mark_read)|(?:mark_unread)|(?:nav_create)|(?:search)|(?:unread)|(?:version)))|((?:nsapi_)((?:request_headers)|(?:response_headers)|(?:virtual)))|number_format|((?:ob_)((?:clean)|(?:end_clean)|(?:end_flush)|(?:flush)|(?:get_clean)|(?:get_contents)|(?:get_flush)|(?:get_length)|(?:get_level)|(?:get_status)|(?:gzhandler)|(?:iconv_handler)|(?:implicit_flush)|(?:list_handlers)|(?:start)|(?:tidyhandler)))|object|objectbyanchor|((?:oci)((?:_bind_by_name)|(?:_cancel)|(?:_close)|(?:_commit)|(?:_connect)|(?:_define_by_name)|(?:_error)|(?:_execute)|(?:_fetch)|(?:_fetch_all)|(?:_fetch_array)|(?:_fetch_assoc)|(?:_fetch_object)|(?:_fetch_row)|(?:_field_is_null)|(?:_field_name)|(?:_field_precision)|(?:_field_scale)|(?:_field_size)|(?:_field_type)|(?:_field_type_raw)|(?:_free_statement)|(?:_internal_debug)|(?:_lob_copy)|(?:_lob_is_equal)|(?:_new_collection)|(?:_new_connect)|(?:_new_cursor)|(?:_new_descriptor)|(?:_num_fields)|(?:_num_rows)|(?:_parse)|(?:_password_change)|(?:_pconnect)|(?:_result)|(?:_rollback)|(?:_server_version)|(?:_set_prefetch)|(?:_statement_type)|(?:bindbyname)|(?:cancel)|(?:closelob)|(?:collappend)|(?:collassign)|(?:collassignelem)|(?:collgetelem)|(?:collmax)|(?:collsize)|(?:colltrim)|(?:columnisnull)|(?:columnname)|(?:columnprecision)|(?:columnscale)|(?:columnsize)|(?:columntype)|(?:columntyperaw)|(?:commit)|(?:definebyname)|(?:error)|(?:execute)|(?:fetch)|(?:fetchinto)|(?:fetchstatement)|(?:freecollection)|(?:freecursor)|(?:freedesc)|(?:freestatement)|(?:internaldebug)|(?:loadlob)|(?:logoff)|(?:logon)|(?:newcollection)|(?:newcursor)|(?:newdescriptor)|(?:nlogon)|(?:numcols)|(?:parse)|(?:plogon)|(?:result)|(?:rollback)|(?:rowcount)|(?:savelob)|(?:savelobfile)|(?:serverversion)|(?:setprefetch)|(?:statementtype)|(?:writelobtofile)|(?:writetemporarylob)))|octdec|((?:odbc_)((?:autocommit)|(?:binmode)|(?:close)|(?:close_all)|(?:columnprivileges)|(?:columns)|(?:commit)|(?:connect)|(?:cursor)|(?:data_source)|(?:do)|(?:error)|(?:errormsg)|(?:exec)|(?:execute)|(?:fetch_array)|(?:fetch_into)|(?:fetch_object)|(?:fetch_row)|(?:field_len)|(?:field_name)|(?:field_num)|(?:field_precision)|(?:field_scale)|(?:field_type)|(?:foreignkeys)|(?:free_result)|(?:gettypeinfo)|(?:longreadlen)|(?:next_result)|(?:num_fields)|(?:num_rows)|(?:pconnect)|(?:prepare)|(?:primarykeys)|(?:procedurecolumns)|(?:procedures)|(?:result)|(?:result_all)|(?:rollback)|(?:setoption)|(?:specialcolumns)|(?:statistics)|(?:tableprivileges)|(?:tables)))|offsetexists|offsetget|offsetset|offsetunset|opendir|openlog|((?:openssl_)((?:csr_export)|(?:csr_export_to_file)|(?:csr_new)|(?:csr_sign)|(?:error_string)|(?:free_key)|(?:get_privatekey)|(?:get_publickey)|(?:open)|(?:pkcs7_decrypt)|(?:pkcs7_encrypt)|(?:pkcs7_sign)|(?:pkcs7_verify)|(?:pkey_export)|(?:pkey_export_to_file)|(?:pkey_get_private)|(?:pkey_get_public)|(?:pkey_new)|(?:private_decrypt)|(?:private_encrypt)|(?:public_decrypt)|(?:public_encrypt)|(?:seal)|(?:sign)|(?:verify)|(?:x509_check_private_key)|(?:x509_checkpurpose)|(?:x509_export)|(?:x509_export_to_file)|(?:x509_free)|(?:x509_parse)|(?:x509_read)))|((?:ora_)((?:bind)|(?:close)|(?:columnname)|(?:columnsize)|(?:columntype)|(?:commit)|(?:commitoff)|(?:commiton)|(?:do)|(?:error)|(?:errorcode)|(?:exec)|(?:fetch)|(?:fetch_into)|(?:getcolumn)|(?:logoff)|(?:logon)|(?:numcols)|(?:numrows)|(?:open)|(?:parse)|(?:plogon)|(?:rollback)))|ord|output|output_add_rewrite_var|output_reset_rewrite_vars|overload|override_function|owner_document|pack|parent_node|parents|parse_ini_file|parse_str|parse_url|parsekit_compile_file|parsekit_compile_string|parsekit_func_arginfo|passthru|pathinfo|pclose|((?:pcntl_)((?:alarm)|(?:exec)|(?:fork)|(?:getpriority)|(?:setpriority)|(?:signal)|(?:wait)|(?:waitpid)|(?:wexitstatus)|(?:wifexited)|(?:wifsignaled)|(?:wifstopped)|(?:wstopsig)|(?:wtermsig)))|pconnect|((?:pdf_)((?:add_annotation)|(?:add_bookmark)|(?:add_launchlink)|(?:add_locallink)|(?:add_note)|(?:add_outline)|(?:add_pdflink)|(?:add_thumbnail)|(?:add_weblink)|(?:arc)|(?:arcn)|(?:attach_file)|(?:begin_page)|(?:begin_pattern)|(?:begin_template)|(?:circle)|(?:clip)|(?:close)|(?:close_image)|(?:close_pdi)|(?:close_pdi_page)|(?:closepath)|(?:closepath_fill_stroke)|(?:closepath_stroke)|(?:concat)|(?:continue_text)|(?:curveto)|(?:delete)|(?:end_page)|(?:end_pattern)|(?:end_template)|(?:endpath)|(?:fill)|(?:fill_stroke)|(?:findfont)|(?:fit_pdi_page)|(?:get_buffer)|(?:get_font)|(?:get_fontname)|(?:get_fontsize)|(?:get_image_height)|(?:get_image_width)|(?:get_majorversion)|(?:get_minorversion)|(?:get_parameter)|(?:get_pdi_parameter)|(?:get_pdi_value)|(?:get_value)|(?:initgraphics)|(?:lineto)|(?:load_font)|(?:makespotcolor)|(?:moveto)|(?:new)|(?:open)|(?:open_ccitt)|(?:open_file)|(?:open_gif)|(?:open_image)|(?:open_image_file)|(?:open_jpeg)|(?:open_memory_image)|(?:open_pdi)|(?:open_pdi_page)|(?:open_png)|(?:open_tiff)|(?:place_image)|(?:place_pdi_page)|(?:rect)|(?:restore)|(?:rotate)|(?:save)|(?:scale)|(?:set_border_color)|(?:set_border_dash)|(?:set_border_style)|(?:set_char_spacing)|(?:set_duration)|(?:set_font)|(?:set_horiz_scaling)|(?:set_info)|(?:set_info_author)|(?:set_info_creator)|(?:set_info_keywords)|(?:set_info_subject)|(?:set_info_title)|(?:set_leading)|(?:set_parameter)|(?:set_text_matrix)|(?:set_text_pos)|(?:set_text_rendering)|(?:set_text_rise)|(?:set_value)|(?:set_word_spacing)|(?:setcolor)|(?:setdash)|(?:setflat)|(?:setfont)|(?:setgray)|(?:setgray_fill)|(?:setgray_stroke)|(?:setlinecap)|(?:setlinejoin)|(?:setlinewidth)|(?:setmatrix)|(?:setmiterlimit)|(?:setpolydash)|(?:setrgbcolor)|(?:setrgbcolor_fill)|(?:setrgbcolor_stroke)|(?:show)|(?:show_boxed)|(?:show_xy)|(?:skew)|(?:stringwidth)|(?:stroke)|(?:translate)))|pfpro_cleanup|pfpro_init|pfpro_process|pfpro_process_raw|pfpro_version|pfsockopen|((?:pg_)((?:affected_rows)|(?:cancel_query)|(?:client_encoding)|(?:close)|(?:connect)|(?:connection_busy)|(?:connection_reset)|(?:connection_status)|(?:convert)|(?:copy_from)|(?:copy_to)|(?:dbname)|(?:delete)|(?:end_copy)|(?:escape_bytea)|(?:escape_string)|(?:fetch_all)|(?:fetch_array)|(?:fetch_assoc)|(?:fetch_object)|(?:fetch_result)|(?:fetch_row)|(?:field_is_null)|(?:field_name)|(?:field_num)|(?:field_prtlen)|(?:field_size)|(?:field_type)|(?:free_result)|(?:get_notify)|(?:get_pid)|(?:get_result)|(?:host)|(?:insert)|(?:last_error)|(?:last_notice)|(?:last_oid)|(?:lo_close)|(?:lo_create)|(?:lo_export)|(?:lo_import)|(?:lo_open)|(?:lo_read)|(?:lo_read_all)|(?:lo_seek)|(?:lo_tell)|(?:lo_unlink)|(?:lo_write)|(?:meta_data)|(?:num_fields)|(?:num_rows)|(?:options)|(?:parameter_status)|(?:pconnect)|(?:ping)|(?:port)|(?:put_line)|(?:query)|(?:result_error)|(?:result_seek)|(?:result_status)|(?:select)|(?:send_query)|(?:set_client_encoding)|(?:trace)|(?:tty)|(?:unescape_bytea)|(?:untrace)|(?:update)|(?:version)))|php_check_syntax|php_ini_scanned_files|php_logo_guid|php_sapi_name|php_strip_whitespace|php_uname|phpcredits|phpinfo|phpversion|pi|png2wbmp|popen|pos|((?:posix_)((?:ctermid)|(?:get_last_error)|(?:getcwd)|(?:getegid)|(?:geteuid)|(?:getgid)|(?:getgrgid)|(?:getgrnam)|(?:getgroups)|(?:getlogin)|(?:getpgid)|(?:getpgrp)|(?:getpid)|(?:getppid)|(?:getpwnam)|(?:getpwuid)|(?:getrlimit)|(?:getsid)|(?:getuid)|(?:isatty)|(?:kill)|(?:mkfifo)|(?:setegid)|(?:seteuid)|(?:setgid)|(?:setpgid)|(?:setsid)|(?:setuid)|(?:strerror)|(?:times)|(?:ttyname)|(?:uname)))|pow|prefix|preg_grep|preg_match|preg_match_all|preg_quote|preg_replace|preg_replace_callback|preg_split|prepare|prev|previous_sibling|print_r|((?:printer_)((?:abort)|(?:close)|(?:create_brush)|(?:create_dc)|(?:create_font)|(?:create_pen)|(?:delete_brush)|(?:delete_dc)|(?:delete_font)|(?:delete_pen)|(?:draw_bmp)|(?:draw_chord)|(?:draw_elipse)|(?:draw_line)|(?:draw_pie)|(?:draw_rectangle)|(?:draw_roundrect)|(?:draw_text)|(?:end_doc)|(?:end_page)|(?:get_option)|(?:list)|(?:logical_fontheight)|(?:open)|(?:select_brush)|(?:select_font)|(?:select_pen)|(?:set_option)|(?:start_doc)|(?:start_page)|(?:write)))|printf|proc_close|proc_get_status|proc_nice|proc_open|proc_terminate|process|public_id|putenv|qdom_error|qdom_tree|query|quoted_printable_decode|quotemeta|rad2deg|rand|range|rar_close|rar_entry_get|rar_list|rar_open|rawurldecode|rawurlencode|read|read_exif_data|readdir|readfile|readgzfile|readline|((?:readline_)((?:add_history)|(?:callback_handler_install)|(?:callback_handler_remove)|(?:callback_read_char)|(?:clear_history)|(?:completion_function)|(?:info)|(?:list_history)|(?:on_new_line)|(?:read_history)|(?:redisplay)|(?:write_history)))|readlink|realpath|reason|recode|recode_file|recode_string|register_shutdown_function|register_tick_function|registernamespace|relaxngvalidate|relaxngvalidatesource|remove|remove_attribute|remove_child|removeattribute|removeattributenode|removeattributens|removechild|rename|rename_function|replace|replace_child|replace_node|replacechild|replacedata|reset|restore_error_handler|restore_exception_handler|restore_include_path|result_dump_file|result_dump_mem|rewind|rewinddir|rmdir|rollback|rotate|rotateto|round|rowcount|rsort|rtrim|save|savehtml|savehtmlfile|savexml|scale|scaleto|scandir|schemavalidate|schemavalidatesource|seek|sem_acquire|sem_get|sem_release|sem_remove|serialize|((?:sesam_)((?:affected_rows)|(?:commit)|(?:connect)|(?:diagnostic)|(?:disconnect)|(?:errormsg)|(?:execimm)|(?:fetch_array)|(?:fetch_result)|(?:fetch_row)|(?:field_array)|(?:field_name)|(?:free_result)|(?:num_fields)|(?:query)|(?:rollback)|(?:seek_row)|(?:sesam_settransaction)))|((?:session_)((?:cache_expire)|(?:cache_limiter)|(?:commit)|(?:decode)|(?:destroy)|(?:encode)|(?:get_cookie_params)|(?:id)|(?:is_registered)|(?:module_name)|(?:name)|(?:regenerate_id)|(?:register)|(?:save_path)|(?:set_cookie_params)|(?:set_save_handler)|(?:start)|(?:unregister)|(?:unset)|(?:write_close)))|set|((?:set)((?:_attribute)|(?:_content)|(?:_error_handler)|(?:_exception_handler)|(?:_file_buffer)|(?:_include_path)|(?:_magic_quotes_runtime)|(?:_name)|(?:_namespace)|(?:_time_limit)|(?:action)|(?:attribute)|(?:attributenode)|(?:attributenodens)|(?:attributens)|(?:background)|(?:bounds)|(?:buffering)|(?:class)|(?:color)|(?:commitedversion)|(?:cookie)|(?:depth)|(?:dimension)|(?:down)|(?:font)|(?:frames)|(?:height)|(?:hit)|(?:indentation)|(?:leftfill)|(?:leftmargin)|(?:line)|(?:linespacing)|(?:locale)|(?:margins)|(?:name)|(?:over)|(?:persistence)|(?:rate)|(?:ratio)|(?:rawcookie)|(?:rightfill)|(?:rightmargin)|(?:spacing)|(?:type)|(?:up)))|sha1|sha1_file|shell_exec|shm_attach|shm_detach|shm_get_var|shm_put_var|shm_remove|shm_remove_var|shmop_close|shmop_delete|shmop_open|shmop_read|shmop_size|shmop_write|show_source|shuffle|similar_text|simplexml_import_dom|simplexml_load_file|simplexml_load_string|sin|sinh|size|sizeof|skewx|skewxto|skewy|skewyto|sleep|((?:socket_)((?:accept)|(?:bind)|(?:clear_error)|(?:close)|(?:connect)|(?:create)|(?:create_listen)|(?:create_pair)|(?:get_option)|(?:get_status)|(?:getpeername)|(?:getsockname)|(?:last_error)|(?:listen)|(?:read)|(?:recv)|(?:recvfrom)|(?:select)|(?:send)|(?:sendto)|(?:set_block)|(?:set_blocking)|(?:set_nonblock)|(?:set_option)|(?:set_timeout)|(?:shutdown)|(?:strerror)|(?:write)))|sort|soundex|specified|spl_classes|split|spliti|splittext|sprintf|sql_regcase|sqrt|srand|srcanchors|srcsofdst|sscanf|stat|((?:str_)((?:ireplace)|(?:pad)|(?:repeat)|(?:replace)|(?:rot13)|(?:shuffle)|(?:split)|(?:word_count)))|strcasecmp|strchr|strcmp|strcoll|strcspn|((?:stream_)((?:context_create)|(?:context_get_default)|(?:context_get_options)|(?:context_set_option)|(?:context_set_params)|(?:copy_to_stream)|(?:filter_append)|(?:filter_prepend)|(?:filter_register)|(?:filter_remove)|(?:get_contents)|(?:get_filters)|(?:get_line)|(?:get_meta_data)|(?:get_transports)|(?:get_wrappers)|(?:register_wrapper)|(?:select)|(?:set_blocking)|(?:set_timeout)|(?:set_write_buffer)|(?:socket_accept)|(?:socket_client)|(?:socket_enable_crypto)|(?:socket_get_name)|(?:socket_recvfrom)|(?:socket_sendto)|(?:socket_server)|(?:wrapper_register)|(?:wrapper_restore)|(?:wrapper_unregister)))|((?:str)((?:eammp3)|(?:ftime)|(?:ip_tags)|(?:ipcslashes)|(?:ipos)|(?:ipslashes)|(?:istr)|(?:len)|(?:natcasecmp)|(?:natcmp)|(?:ncasecmp)|(?:ncmp)|(?:pbrk)|(?:pos)|(?:ptime)|(?:rchr)|(?:rev)|(?:ripos)|(?:rpos)|(?:spn)|(?:str)|(?:tok)|(?:tolower)|(?:totime)|(?:toupper)|(?:tr)|(?:val)))|substr|substr_compare|substr_count|substr_replace|substringdata|((?:swf_)((?:actiongeturl)|(?:actiongotoframe)|(?:actiongotolabel)|(?:actionnextframe)|(?:actionplay)|(?:actionprevframe)|(?:actionsettarget)|(?:actionstop)|(?:actiontogglequality)|(?:actionwaitforframe)|(?:addbuttonrecord)|(?:addcolor)|(?:closefile)|(?:definebitmap)|(?:definefont)|(?:defineline)|(?:definepoly)|(?:definerect)|(?:definetext)|(?:endbutton)|(?:enddoaction)|(?:endshape)|(?:endsymbol)|(?:fontsize)|(?:fontslant)|(?:fonttracking)|(?:getbitmapinfo)|(?:getfontinfo)|(?:getframe)|(?:labelframe)|(?:lookat)|(?:modifyobject)|(?:mulcolor)|(?:nextid)|(?:oncondition)|(?:openfile)|(?:ortho)|(?:ortho2)|(?:perspective)|(?:placeobject)|(?:polarview)|(?:popmatrix)|(?:posround)|(?:pushmatrix)|(?:removeobject)|(?:rotate)|(?:scale)|(?:setfont)|(?:setframe)|(?:shapearc)|(?:shapecurveto)|(?:shapecurveto3)|(?:shapefillbitmapclip)|(?:shapefillbitmaptile)|(?:shapefilloff)|(?:shapefillsolid)|(?:shapelinesolid)|(?:shapelineto)|(?:shapemoveto)|(?:showframe)|(?:startbutton)|(?:startdoaction)|(?:startshape)|(?:startsymbol)|(?:textwidth)|(?:translate)|(?:viewport)))|swfbutton_keypress|symlink|syslog|system|system_id|tagname|tan|tanh|target|tcpwrap_check|tell|tempnam|textdomain|((?:tidy_)((?:access_count)|(?:clean_repair)|(?:config_count)|(?:diagnose)|(?:error_count)|(?:get_body)|(?:get_config)|(?:get_error_buffer)|(?:get_head)|(?:get_html)|(?:get_html_ver)|(?:get_output)|(?:get_release)|(?:get_root)|(?:get_status)|(?:getopt)|(?:is_xhtml)|(?:is_xml)|(?:load_config)|(?:parse_file)|(?:parse_string)|(?:repair_file)|(?:repair_string)|(?:reset_config)|(?:save_config)|(?:set_encoding)|(?:setopt)|(?:warning_count)))|time|time_nanosleep|title|tmpfile|token_get_all|token_name|touch|trigger_error|trim|truncate|type|uasort|ucfirst|ucwords|uksort|umask|uniqid|unixtojd|unlink|unlink_node|unlock|unpack|unregister_tick_function|unserialize|urldecode|urlencode|user|user_error|userlist|usleep|usort|(?:utf8_)((?:decode)|(?:encode))|valid|validate|value|values|(?:var_)((?:dump)|(?:export))|((?:variant_)((?:abs)|(?:add)|(?:and)|(?:cast)|(?:cat)|(?:cmp)|(?:date_from_timestamp)|(?:date_to_timestamp)|(?:div)|(?:eqv)|(?:fix)|(?:get_type)|(?:idiv)|(?:imp)|(?:int)|(?:mod)|(?:mul)|(?:neg)|(?:not)|(?:or)|(?:pow)|(?:round)|(?:set)|(?:set_type)|(?:sub)|(?:xor)))|version_compare|vfprintf|virtual|((?:vpopmail_)((?:add_alias_domain)|(?:add_alias_domain_ex)|(?:add_domain)|(?:add_domain_ex)|(?:add_user)|(?:alias_add)|(?:alias_del)|(?:alias_del_domain)|(?:alias_get)|(?:alias_get_all)|(?:auth_user)|(?:del_domain)|(?:del_domain_ex)|(?:del_user)|(?:error)|(?:passwd)|(?:set_user_quota)))|vprintf|vsprintf|((?:w32api_)((?:deftype)|(?:init_dtype)|(?:invoke_function)|(?:register_function)|(?:set_call_method)))|wddx_add_vars|wddx_deserialize|wddx_packet_end|wddx_packet_start|wddx_serialize_value|wddx_serialize_vars|wordwrap|write|writetemporary|xattr_get|xattr_list|xattr_remove|xattr_set|xattr_supported|xinclude|((?:xml)((?:_error_string)|(?:_get_current_byte_index)|(?:_get_current_column_number)|(?:_get_current_line_number)|(?:_get_error_code)|(?:_parse)|(?:_parse_into_struct)|(?:_parser_create)|(?:_parser_create_ns)|(?:_parser_free)|(?:_parser_get_option)|(?:_parser_set_option)|(?:_set_character_data_handler)|(?:_set_default_handler)|(?:_set_element_handler)|(?:_set_end_namespace_decl_handler)|(?:_set_external_entity_ref_handler)|(?:_set_notation_decl_handler)|(?:_set_object)|(?:_set_processing_instruction_handler)|(?:_set_start_namespace_decl_handler)|(?:_set_unparsed_entity_decl_handler)|(?:rpc_decode)|(?:rpc_decode_request)|(?:rpc_encode)|(?:rpc_encode_request)|(?:rpc_get_type)|(?:rpc_is_fault)|(?:rpc_parse_method_descriptions)|(?:rpc_server_add_introspection_data)|(?:rpc_server_call_method)|(?:rpc_server_create)|(?:rpc_server_destroy)|(?:rpc_server_register_introspection_callback)|(?:rpc_server_register_method)|(?:rpc_set_type)))|xpath|xpath_eval|xpath_eval_expression|xpath_new_context|xptr_eval|xptr_new_context|((?:xsl_xsltprocessor_)((?:get_parameter)|(?:has_exslt_support)|(?:import_stylesheet)|(?:register_php_functions)|(?:remove_parameter)|(?:set_parameter)|(?:transform_to_doc)|(?:transform_to_uri)|(?:transform_to_xml)|(?:xslt_backend_info)))|((?:xslt_)((?:backend_name)|(?:backend_version)|(?:create)|(?:errno)|(?:error)|(?:free)|(?:getopt)|(?:process)|(?:set_base)|(?:set_encoding)|(?:set_error_handler)|(?:set_log)|(?:set_object)|(?:set_sax_handler)|(?:set_sax_handlers)|(?:set_scheme_handler)|(?:set_scheme_handlers)|(?:setopt)))|((?:yp_)((?:all)|(?:cat)|(?:err_string)|(?:errno)|(?:first)|(?:get_default_domain)|(?:master)|(?:match)|(?:next)|(?:yp_order)))|zend_logo_guid|zend_version|((?:zip_)((?:close)|(?:entry_close)|(?:entry_compressedsize)|(?:entry_compressionmethod)|(?:entry_filesize)|(?:entry_name)|(?:entry_open)|(?:entry_read)|(?:open)|(?:read)))|zlib_get_coding_type|((?:mysql_)((?:affected_rows)|(?:client_encoding)|(?:close)|(?:connect)|(?:create_db)|(?:data_seek)|(?:db_)((?:name)|(?:query))|(?:drop_db)|(?:errno)|(?:error)|(?:escape_string)|(?:fetch_)((?:array)|(?:assoc)|(?:field)|(?:lengths)|(?:object)|(?:row))|(?:field_)((?:flags)|(?:len)|(?:name)|(?:seek)|(?:table)|(?:type))|(?:free_result)|(?:get_)((?:client_info)|(?:host_info)|(?:proto_info)|(?:server_info))|(?:info)|(?:insert_id)|(?:list_)((?:dbs)|(?:fields)|(?:processes)|(?:tables))|(?:num_)((?:fields)|(?:rows))|(?:pconnect)|(?:ping)|(?:query)|(?:real_escape_string)|(?:result)|(?:select_db)|(?:set_charset)|(?:stat)|(?:tablename)|(?:thread_id)|(?:unbuffered_query)))|apache_request_headers|apache_response_headers|attr_get|attr_set|autocommit|bind_param|bind_result|bzclose|bzflush|bzwrite|change_user|character_set_name|checkdnsrr|chop|client_encoding|close|commit|connect|data_seek|debug|disable_reads_from_master|disable_rpl_parse|diskfreespace|doubleval|dump_debug_info|enable_reads_from_master|enable_rpl_parse|escape_string|execute|fbsql|fbsql_tablename|fetch|fetch_array|fetch_assoc|fetch_field|fetch_field_direct|fetch_fields|fetch_object|fetch_row|field_count|field_seek|fputs|free|free_result|ftp_quit|get_client_info|get_required_files|get_server_info|getallheaders|getmxrr|gmp_div|((?:gz)((?:close)|(?:eof)|(?:getc)|(?:gets)|(?:getss)|(?:passthru)|(?:puts)|(?:read)|(?:rewind)|(?:seek)|(?:tell)|(?:gzwrite)))|imap_create|imap_fetchtext|imap_header|imap_listmailbox|imap_listsubscribed|imap_rename|ini_alter|init|is_double|is_int|is_integer|is_real|is_writeable|join|key_exists|kill|ldap_close|ldap_modify|magic_quotes_runtime|master_query|ming_keypress|ming_setcubicthreshold|ming_setscale|ming_useconstants|ming_useswfversion|more_results|next_result|num_rows|((?:oci)((?:_free_cursor)|(?:bindbyname)|(?:cancel)|(?:collappend)|(?:collassignelem)|(?:collgetelem)|(?:collmax)|(?:collsize)|(?:colltrim)|(?:columnisnull)|(?:columnname)|(?:columnprecision)|(?:columnscale)|(?:columnsize)|(?:columntype)|(?:columntyperaw)|(?:commit)|(?:definebyname)|(?:error)|(?:execute)|(?:fetch)|(?:fetchstatement)|(?:freecollection)|(?:freecursor)|(?:freedesc)|(?:freestatement)|(?:internaldebug)|(?:loadlob)|(?:logoff)|(?:logon)|(?:newcollection)|(?:newcursor)|(?:newdescriptor)|(?:nlogon)|(?:numcols)|(?:parse)|(?:passwordchange)|(?:plogon)|(?:result)|(?:rollback)|(?:rowcount)|(?:savelob)|(?:savelobfile)|(?:serverversion)|(?:setprefetch)|(?:statementtype)|(?:writelobtofile)))|odbc_do|odbc_field_precision|openssl_free_key|openssl_get_privatekey|openssl_get_publickey|options|((?:pg_)((?:clientencoding)|(?:cmdtuples)|(?:errormessage)|(?:exec)|(?:fieldisnull)|(?:fieldname)|(?:fieldnum)|(?:fieldprtlen)|(?:fieldsize)|(?:fieldtype)|(?:freeresult)|(?:getlastoid)|(?:loclose)|(?:locreate)|(?:loexport)|(?:loimport)|(?:loopen)|(?:loread)|(?:loreadall)|(?:lounlink)|(?:lowrite)|(?:numfields)|(?:numrows)|(?:result)|(?:setclientencoding)))|ping|pos|posix_errno|prepare|query|read_exif_data|real_connect|real_escape_string|real_query|recode|reset|result_metadata|rollback|rpl_parse_enabled|rpl_probe|rpl_query_type|select_db|send_long_data|session_commit|set_file_buffer|set_local_infile_default|set_local_infile_handler|set_opt|show_source|sizeof|slave_query|snmpwalkoid|socket_get_status|socket_getopt|socket_set_blocking|socket_set_timeout|socket_setopt|sqlite_fetch_string|sqlite_has_more|ssl_set|stat|stmt|stmt_init|store_result|strchr|stream_register_wrapper|thread_safe|use_result|user_error|((?:velocis_)((?:autocommit)|(?:close)|(?:commit)|(?:connect)|(?:exec)|(?:fetch)|(?:fieldname)|(?:fieldnum)|(?:freeresult)|(?:off_autocommit)|(?:result)|(?:rollback)))|virtual"#, action: 55, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:((?:true)|(?:false)))|(?:TRUE)|(?:FALSE)))"#, action: 54, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:null)|(?:NULL)))"#, action: 49, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:\$)(?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))"#, action: 102, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:([\n]))"#, action: 123, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:((?:[A-Za-z])|_|(?:\$)))(?:((?:((?:[A-Za-z])|_|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:([ \t\x0c]+))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"["]"#, action: 124, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"[']"#, action: 125, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"/\*\*/"#, action: 60, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:(?:/\*))"#, action: 126, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?://)|[\#]))[^\n]*"#, action: 127, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:([\(\)\{\}\[\]\]]))"#, action: 65, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:([;,\.]))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 66, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 67, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 68, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 69, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 70, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"[^\n]"#, action: 9, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"[^hwf\n\*]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 87, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"[hwf]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"(?:(?:\*/))"#, action: 128, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"\*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"\n"#, action: 129, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"[^\n\\\$"]+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"\\[^\n]?"#, action: 12, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"(?:((?:\$)(?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))"#, action: 130, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"\$"#, action: 12, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"""#, action: 131, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"\n"#, action: 132, kind: Kind::Normal },
        Rule { states: &[22], regex: r#"[^\n\\']+"#, action: 12, kind: Kind::Normal },
        Rule { states: &[22], regex: r#"\\[^\n]?"#, action: 12, kind: Kind::Normal },
        Rule { states: &[22], regex: r#"'"#, action: 133, kind: Kind::Normal },
        Rule { states: &[22], regex: r#"\n"#, action: 134, kind: Kind::Normal },
    ],
    eof: &[(0, 8), (1, 15), (2, 17), (3, 21), (4, 21), (5, 31), (6, 32), (7, 37), (8, 39), (9, 40), (10, 44), (11, 46), (12, 47), (13, 56), (14, 79), (15, 72), (16, 90), (17, 96), (18, 99), (19, 123), (20, 129), (21, 132), (22, 134), (23, 107), (24, 110), (25, 114), (26, 116), (27, 118), (28, 120), (29, 83), (30, 86)],
};

fn add_php_end_token1(l: &mut Lexer, v: &mut Vars, end_token_state: i32) {
    l.add_end(((end_token_state - v.php_in_state) - (v.php_in_lang_index << 16)));
}

fn yybegin2(l: &mut Lexer, v: &mut Vars, state: i32, language_index: i32) {
    v.php_in_lang_index = l.language_index();
    l.state = state;
    l.set_language_index(language_index);
}

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.php_in_state = YYINITIAL;
    v.css_prev_state = CSS;
    let mut language_index: i32 = LANG_INDEX_DEFAULT;
    let mut state: i32 = 0;
    match initial_token_type {
        t::MARKUP_COMMENT => {
            state = COMMENT;
        }
        INTERNAL_INTAG => {
            state = INTAG;
        }
        INTERNAL_INTAG_SCRIPT => {
            state = INTAG_SCRIPT;
        }
        INTERNAL_INTAG_STYLE => {
            state = INTAG_STYLE;
        }
        INTERNAL_ATTR_DOUBLE => {
            state = INATTR_DOUBLE;
        }
        INTERNAL_ATTR_SINGLE => {
            state = INATTR_SINGLE;
        }
        INTERNAL_ATTR_DOUBLE_QUOTE_SCRIPT => {
            state = INATTR_DOUBLE_SCRIPT;
        }
        INTERNAL_ATTR_SINGLE_QUOTE_SCRIPT => {
            state = INATTR_SINGLE_SCRIPT;
        }
        INTERNAL_ATTR_DOUBLE_QUOTE_STYLE => {
            state = INATTR_DOUBLE_STYLE;
        }
        INTERNAL_ATTR_SINGLE_QUOTE_STYLE => {
            state = INATTR_SINGLE_STYLE;
        }
        INTERNAL_IN_JS => {
            state = JAVASCRIPT;
            language_index = LANG_INDEX_JS;
        }
        INTERNAL_IN_JS_MLC => {
            state = JS_MLC;
            language_index = LANG_INDEX_JS;
        }
        INTERNAL_IN_JS_COMMENT_DOCUMENTATION => {
            state = JS_DOCCOMMENT;
            language_index = LANG_INDEX_JS;
            v.valid_jsstring = false;
        }
        INTERNAL_IN_JS_STRING_INVALID => {
            state = JS_STRING;
            language_index = LANG_INDEX_JS;
            v.valid_jsstring = false;
        }
        INTERNAL_IN_JS_STRING_VALID => {
            state = JS_STRING;
            language_index = LANG_INDEX_JS;
            v.valid_jsstring = true;
        }
        INTERNAL_IN_JS_CHAR_INVALID => {
            state = JS_CHAR;
            language_index = LANG_INDEX_JS;
            v.valid_jsstring = false;
        }
        INTERNAL_IN_JS_CHAR_VALID => {
            state = JS_CHAR;
            language_index = LANG_INDEX_JS;
            v.valid_jsstring = true;
        }
        INTERNAL_CSS => {
            state = CSS;
            language_index = LANG_INDEX_CSS;
        }
        INTERNAL_CSS_PROPERTY => {
            state = CSS_PROPERTY;
            language_index = LANG_INDEX_CSS;
        }
        INTERNAL_CSS_VALUE => {
            state = CSS_VALUE;
            language_index = LANG_INDEX_CSS;
        }
        INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID => {
            state = JS_TEMPLATE_LITERAL;
            language_index = LANG_INDEX_JS;
            v.valid_jsstring = true;
        }
        INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID => {
            state = JS_TEMPLATE_LITERAL;
            language_index = LANG_INDEX_JS;
            v.valid_jsstring = false;
        }
        _ => {
            if initial_token_type < -1024 {
                let mut main: i32 = -(-initial_token_type & 0x0000ff00);
                match main {
                    INTERNAL_IN_PHP_MLC => {
                        state = PHP_MLC;
                        language_index = LANG_INDEX_PHP;
                        v.php_in_state = -initial_token_type & 0xff;
                        v.php_in_lang_index = ((-initial_token_type & 0x00ff0000) >> 16);
                    }
                    INTERNAL_IN_PHP_STRING => {
                        state = PHP_STRING;
                        language_index = LANG_INDEX_PHP;
                        v.php_in_state = -initial_token_type & 0xff;
                        v.php_in_lang_index = ((-initial_token_type & 0x00ff0000) >> 16);
                    }
                    INTERNAL_IN_PHP_CHAR => {
                        state = PHP_CHAR;
                        language_index = LANG_INDEX_PHP;
                        v.php_in_state = -initial_token_type & 0xff;
                        v.php_in_lang_index = ((-initial_token_type & 0x00ff0000) >> 16);
                    }
                    INTERNAL_CSS_STRING => {
                        state = CSS_STRING;
                        language_index = LANG_INDEX_CSS;
                        v.css_prev_state = -initial_token_type & 0xff;
                    }
                    INTERNAL_CSS_CHAR => {
                        state = CSS_CHAR_LITERAL;
                        language_index = LANG_INDEX_CSS;
                        v.css_prev_state = -initial_token_type & 0xff;
                    }
                    INTERNAL_CSS_MLC => {
                        state = CSS_C_STYLE_COMMENT;
                        language_index = LANG_INDEX_CSS;
                        v.css_prev_state = -initial_token_type & 0xff;
                    }
                    _ => {
                        state = PHP;
                        language_index = LANG_INDEX_PHP;
                        v.php_in_state = -initial_token_type & 0xff;
                        v.php_in_lang_index = ((-initial_token_type & 0x00ff0000) >> 16);
                    }
                }
            } else {
                state = YYINITIAL;
            }
        }
    }
    l.set_language_index(language_index);
    l.start = 0;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.start = l.marked - 4;
            l.state = COMMENT;
            false
        }
        1 => {
            l.add_range(l.start_read, l.start_read, t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 6), (l.marked - 1), t::MARKUP_TAG_NAME);
            l.start = l.marked;
            l.state = INTAG_SCRIPT;
            false
        }
        2 => {
            l.add_range(l.start_read, l.start_read, t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 5), (l.marked - 1), t::MARKUP_TAG_NAME);
            l.start = l.marked;
            v.css_prev_state = l.state;
            l.state = INTAG_STYLE;
            false
        }
        3 => {
            l.start = l.marked - 2;
            l.state = DTD;
            false
        }
        4 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            v.php_in_state = l.state;
            yybegin2(l, v, PHP, LANG_INDEX_PHP);
            false
        }
        5 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, l.start_read, t::MARKUP_TAG_DELIMITER);
            l.marked -= count - 1;
            l.state = INTAG_CHECK_TAG_NAME;
            false
        }
        6 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.marked -= count - 2;
            l.state = INTAG_CHECK_TAG_NAME;
            false
        }
        7 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = INTAG;
            false
        }
        8 => {
            l.add_null_token();
            true
        }
        9 => {
            l.add(t::IDENTIFIER);
            false
        }
        10 => {
            l.add(t::MARKUP_ENTITY_REFERENCE);
            false
        }
        11 => {
            l.add(t::WHITESPACE);
            false
        }
        12 => {
            false
        }
        13 => {
            let mut temp: i32 = l.start_read;
            if l.start <= (l.start_read - 1) {
                l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            }
            l.add_hyperlink(temp, (l.marked - 1), t::MARKUP_COMMENT);
            l.start = l.marked;
            false
        }
        14 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 2), t::MARKUP_COMMENT);
            false
        }
        15 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            true
        }
        16 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::MARKUP_DTD);
            false
        }
        17 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_DTD);
            true
        }
        18 => {
            l.add(t::MARKUP_TAG_NAME);
            false
        }
        19 => {
            l.pushback(l.length());
            l.state = INTAG;
            false
        }
        20 => {
            l.pushback(1);
            l.state = INTAG;
            false
        }
        21 => {
            l.add_range(l.marked, l.marked, INTERNAL_INTAG);
            true
        }
        22 => {
            l.add(t::SEPARATOR);
            v.php_in_state = l.state;
            yybegin2(l, v, PHP, LANG_INDEX_PHP);
            false
        }
        23 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        24 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE);
            false
        }
        25 => {
            l.add(t::OPERATOR);
            false
        }
        26 => {
            l.state = YYINITIAL;
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        27 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE;
            false
        }
        28 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE;
            false
        }
        29 => {
            let mut temp: i32 = l.start_read;
            if l.start_read > l.start {
                l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            }
            l.add_range(temp, (l.marked - 1), t::SEPARATOR);
            v.php_in_state = l.state;
            yybegin2(l, v, PHP, LANG_INDEX_PHP);
            false
        }
        30 => {
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.state = INTAG;
            false
        }
        31 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE);
            true
        }
        32 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE);
            true
        }
        33 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = YYINITIAL;
            false
        }
        34 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            yybegin2(l, v, JAVASCRIPT, LANG_INDEX_JS);
            false
        }
        35 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE_SCRIPT;
            false
        }
        36 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE_SCRIPT;
            false
        }
        37 => {
            l.add_range(l.marked, l.marked, INTERNAL_INTAG_SCRIPT);
            true
        }
        38 => {
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.state = INTAG_SCRIPT;
            false
        }
        39 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE_QUOTE_SCRIPT);
            true
        }
        40 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE_QUOTE_SCRIPT);
            true
        }
        41 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            yybegin2(l, v, CSS, LANG_INDEX_CSS);
            false
        }
        42 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE_STYLE;
            false
        }
        43 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE_STYLE;
            false
        }
        44 => {
            l.add_range(l.marked, l.marked, INTERNAL_INTAG_STYLE);
            true
        }
        45 => {
            l.state = INTAG_STYLE;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        46 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE_QUOTE_STYLE);
            true
        }
        47 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE_QUOTE_STYLE);
            true
        }
        48 => {
            yybegin2(l, v, YYINITIAL, LANG_INDEX_DEFAULT);
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 7), (l.marked - 2), t::MARKUP_TAG_NAME);
            l.add_range((l.marked - 1), (l.marked - 1), t::MARKUP_TAG_DELIMITER);
            false
        }
        49 => {
            l.add(t::RESERVED_WORD);
            false
        }
        50 => {
            l.add(t::RESERVED_WORD_2);
            false
        }
        51 => {
            if is_javascript_compatible("1.6") {
                l.add(t::RESERVED_WORD);
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        52 => {
            if is_javascript_compatible("1.7") {
                l.add(t::RESERVED_WORD);
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        53 => {
            l.add(t::DATA_TYPE);
            false
        }
        54 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        55 => {
            l.add(t::FUNCTION);
            false
        }
        56 => {
            l.add_end(INTERNAL_IN_JS);
            true
        }
        57 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_CHAR;
            false
        }
        58 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_STRING;
            false
        }
        59 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_TEMPLATE_LITERAL;
            false
        }
        60 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        61 => {
            l.start = l.marked - 2;
            l.state = JS_MLC;
            false
        }
        62 => {
            l.start = l.marked - 3;
            l.state = JS_DOCCOMMENT;
            false
        }
        63 => {
            l.start = l.marked - 2;
            l.state = JS_EOL_COMMENT;
            false
        }
        64 => {
            let mut highlighted_as_regex: bool = false;
            if l.tokens.is_empty() {
                l.add(t::REGEX);
                highlighted_as_regex = true;
            } else {
                let mut t: Option<LexToken> = l.last_significant_token();
                if regex_can_follow_in_java_script(&t) {
                    l.add(t::REGEX);
                    highlighted_as_regex = true;
                }
            }
            if !highlighted_as_regex {
                let mut temp: i32 = (l.start_read + 1);
                l.add_range(l.start_read, l.start_read, t::OPERATOR);
                l.marked = temp;
                l.current = l.marked;
                l.start_read = l.marked;
            }
            false
        }
        65 => {
            l.add(t::SEPARATOR);
            false
        }
        66 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        67 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        68 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        69 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        70 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        71 => {
            let mut temp: i32 = l.start_read;
            if l.start_read > l.start {
                l.add_range(l.start, (l.start_read - 1), (if v.valid_jsstring { t::LITERAL_STRING_DOUBLE_QUOTE } else { t::ERROR_STRING_DOUBLE }));
            }
            v.valid_jsstring = true;
            l.add_range(temp, (l.marked - 1), t::SEPARATOR);
            v.php_in_state = l.state;
            yybegin2(l, v, PHP, LANG_INDEX_PHP);
            false
        }
        72 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
            l.add_end(INTERNAL_IN_JS);
            true
        }
        73 => {
            v.valid_jsstring = false;
            false
        }
        74 => {
            if v.valid_jsstring {
                l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
                l.add_end(INTERNAL_IN_JS_STRING_VALID);
            } else {
                l.add_range(l.start, l.start_read, t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_JS_STRING_INVALID);
            }
            true
        }
        75 => {
            let mut typ: i32 = (if v.valid_jsstring { t::LITERAL_STRING_DOUBLE_QUOTE } else { t::ERROR_STRING_DOUBLE });
            l.add_range(l.start, l.start_read, typ);
            l.state = JAVASCRIPT;
            false
        }
        76 => {
            let mut temp: i32 = l.start_read;
            if l.start_read > l.start {
                l.add_range(l.start, (l.start_read - 1), (if v.valid_jsstring { t::LITERAL_CHAR } else { t::ERROR_CHAR }));
            }
            v.valid_jsstring = true;
            l.add_range(temp, (l.marked - 1), t::SEPARATOR);
            v.php_in_state = l.state;
            yybegin2(l, v, PHP, LANG_INDEX_PHP);
            false
        }
        77 => {
            if v.valid_jsstring {
                l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
                l.add_end(INTERNAL_IN_JS_CHAR_VALID);
            } else {
                l.add_range(l.start, l.start_read, t::ERROR_CHAR);
                l.add_end(INTERNAL_IN_JS_CHAR_INVALID);
            }
            true
        }
        78 => {
            let mut typ: i32 = (if v.valid_jsstring { t::LITERAL_CHAR } else { t::ERROR_CHAR });
            l.add_range(l.start, l.start_read, typ);
            l.state = JAVASCRIPT;
            false
        }
        79 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_CHAR);
            l.add_end(INTERNAL_IN_JS);
            true
        }
        80 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_BACKQUOTE);
            l.start = l.marked - 2;
            if false {
                v.var_depths.clear();
            } else {
                v.var_depths.clear();
            }
            v.var_depths.push(true);
            l.state = JS_TEMPLATE_LITERAL_EXPR;
            false
        }
        81 => {
            let mut typ: i32 = (if v.valid_jsstring { t::LITERAL_BACKQUOTE } else { t::ERROR_STRING_DOUBLE });
            l.add_range(l.start, l.start_read, typ);
            l.state = JAVASCRIPT;
            false
        }
        82 => {
            if v.valid_jsstring {
                l.add_range(l.start, l.start_read, t::LITERAL_BACKQUOTE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID);
            } else {
                l.add_range(l.start, l.start_read, t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID);
            }
            true
        }
        83 => {
            if v.valid_jsstring {
                l.add_range(l.start, (l.start_read - 1), t::LITERAL_BACKQUOTE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID);
            } else {
                l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID);
            }
            true
        }
        84 => {
            if !v.var_depths.is_empty() {
                v.var_depths.pop();
                if v.var_depths.is_empty() {
                    l.add_range(l.start, l.start_read, t::VARIABLE);
                    l.start = l.marked;
                    l.state = JS_TEMPLATE_LITERAL;
                }
            }
            false
        }
        85 => {
            v.var_depths.push(true);
            false
        }
        86 => {
            l.add_range(l.start, (l.start_read - 1), t::VARIABLE);
            l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID);
            true
        }
        87 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        88 => {
            l.state = YYINITIAL;
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_range(temp, (temp + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 7), (l.marked - 2), t::MARKUP_TAG_NAME);
            l.add_range((l.marked - 1), (l.marked - 1), t::MARKUP_TAG_DELIMITER);
            false
        }
        89 => {
            l.state = JAVASCRIPT;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        90 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_end(INTERNAL_IN_JS_MLC);
            true
        }
        91 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_DOCUMENTATION);
            l.start = l.marked;
            false
        }
        92 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_range(temp, (l.marked - 1), t::COMMENT_KEYWORD);
            l.start = l.marked;
            false
        }
        93 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_end(INTERNAL_IN_JS_COMMENT_DOCUMENTATION);
            true
        }
        94 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_range(temp, (l.marked - 1), t::COMMENT_MARKUP);
            l.start = l.marked;
            false
        }
        95 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_DOCUMENTATION);
            false
        }
        96 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.end_read, t::COMMENT_DOCUMENTATION);
            l.add_end(INTERNAL_IN_JS_COMMENT_DOCUMENTATION);
            true
        }
        97 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        98 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            yybegin2(l, v, YYINITIAL, LANG_INDEX_DEFAULT);
            l.add_range(temp, (temp + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 7), (l.marked - 2), t::MARKUP_TAG_NAME);
            l.add_range((l.marked - 1), (l.marked - 1), t::MARKUP_TAG_DELIMITER);
            false
        }
        99 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_end(INTERNAL_IN_JS);
            true
        }
        100 => {
            yybegin2(l, v, YYINITIAL, LANG_INDEX_DEFAULT);
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 6), (l.marked - 2), t::MARKUP_TAG_NAME);
            l.add_range((l.marked - 1), (l.marked - 1), t::MARKUP_TAG_DELIMITER);
            false
        }
        101 => {
            l.add(t::REGEX);
            false
        }
        102 => {
            l.add(t::VARIABLE);
            false
        }
        103 => {
            l.add(t::SEPARATOR);
            l.state = CSS_PROPERTY;
            false
        }
        104 => {
            l.start = l.marked - 1;
            v.css_prev_state = l.state;
            l.state = CSS_STRING;
            false
        }
        105 => {
            l.start = l.marked - 1;
            v.css_prev_state = l.state;
            l.state = CSS_CHAR_LITERAL;
            false
        }
        106 => {
            l.start = l.marked - 2;
            v.css_prev_state = l.state;
            l.state = CSS_C_STYLE_COMMENT;
            false
        }
        107 => {
            l.add_end(INTERNAL_CSS);
            true
        }
        108 => {
            l.add(t::SEPARATOR);
            l.state = CSS;
            false
        }
        109 => {
            l.add(t::OPERATOR);
            l.state = CSS_VALUE;
            false
        }
        110 => {
            l.add_end(INTERNAL_CSS_PROPERTY);
            true
        }
        111 => {
            l.add(t::ANNOTATION);
            false
        }
        112 => {
            let mut temp: i32 = (l.marked - 2);
            l.add_range(l.start_read, temp, t::FUNCTION);
            l.add_range((l.marked - 1), (l.marked - 1), t::SEPARATOR);
            l.current = l.marked;
            l.start_read = l.current;
            false
        }
        113 => {
            l.add(t::OPERATOR);
            l.state = CSS_PROPERTY;
            false
        }
        114 => {
            l.add_end(INTERNAL_CSS_VALUE);
            true
        }
        115 => {
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            l.state = v.css_prev_state;
            false
        }
        116 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_end((INTERNAL_CSS_STRING - v.css_prev_state));
            true
        }
        117 => {
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            l.state = v.css_prev_state;
            false
        }
        118 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            l.add_end((INTERNAL_CSS_CHAR - v.css_prev_state));
            true
        }
        119 => {
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            l.state = v.css_prev_state;
            false
        }
        120 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_end((INTERNAL_CSS_MLC - v.css_prev_state));
            true
        }
        121 => {
            yybegin2(l, v, v.php_in_state, v.php_in_lang_index);
            l.add(t::MARKUP_TAG_DELIMITER);
            l.start = l.marked;
            false
        }
        122 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, l.start_read, t::FUNCTION);
            l.marked -= count - 1;
            false
        }
        123 => {
            add_php_end_token1(l, v, INTERNAL_IN_PHP);
            true
        }
        124 => {
            l.start = l.marked - 1;
            l.state = PHP_STRING;
            false
        }
        125 => {
            l.start = l.marked - 1;
            l.state = PHP_CHAR;
            false
        }
        126 => {
            l.start = l.marked - 2;
            l.state = PHP_MLC;
            false
        }
        127 => {
            l.add(t::COMMENT_EOL);
            add_php_end_token1(l, v, INTERNAL_IN_PHP);
            true
        }
        128 => {
            l.state = PHP;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        129 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            add_php_end_token1(l, v, INTERNAL_IN_PHP_MLC);
            true
        }
        130 => {
            let mut temp: i32 = l.start_read;
            if l.start <= (l.start_read - 1) {
                l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            }
            l.add_range(temp, (l.marked - 1), t::VARIABLE);
            l.start = l.marked;
            false
        }
        131 => {
            l.state = PHP;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        132 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            add_php_end_token1(l, v, INTERNAL_IN_PHP_STRING);
            true
        }
        133 => {
            l.state = PHP;
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            false
        }
        134 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            add_php_end_token1(l, v, INTERNAL_IN_PHP_CHAR);
            true
        }
        _ => true,
    }
}
