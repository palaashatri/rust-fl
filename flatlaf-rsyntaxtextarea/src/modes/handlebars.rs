//! Generated from `HandlebarsTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const COMMENT: i32 = 1;
const PI: i32 = 2;
const DTD: i32 = 3;
const INTAG: i32 = 4;
const INTAG_CHECK_TAG_NAME: i32 = 5;
const INATTR_DOUBLE: i32 = 6;
const INATTR_SINGLE: i32 = 7;
const INTAG_SCRIPT: i32 = 8;
const INATTR_DOUBLE_SCRIPT: i32 = 9;
const INATTR_SINGLE_SCRIPT: i32 = 10;
const INTAG_STYLE: i32 = 11;
const INATTR_DOUBLE_STYLE: i32 = 12;
const INATTR_SINGLE_STYLE: i32 = 13;
const JAVASCRIPT: i32 = 14;
const JS_STRING: i32 = 15;
const JS_CHAR: i32 = 16;
const JS_MLC: i32 = 17;
const JS_EOL_COMMENT: i32 = 18;
const CSS: i32 = 19;
const CSS_PROPERTY: i32 = 20;
const CSS_VALUE: i32 = 21;
const CSS_STRING: i32 = 22;
const CSS_CHAR_LITERAL: i32 = 23;
const CSS_C_STYLE_COMMENT: i32 = 24;
const JS_TEMPLATE_LITERAL: i32 = 25;
const JS_TEMPLATE_LITERAL_EXPR: i32 = 26;
const HB: i32 = 27;
const HB_STRING: i32 = 28;
const HB_CHAR_LITERAL: i32 = 29;
const HB_COMMENT_1: i32 = 30;
const HB_COMMENT_2: i32 = 31;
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
const INTERNAL_IN_JS_STRING_INVALID: i32 = -12;
const INTERNAL_IN_JS_STRING_VALID: i32 = -13;
const INTERNAL_IN_JS_CHAR_INVALID: i32 = -14;
const INTERNAL_IN_JS_CHAR_VALID: i32 = -15;
const INTERNAL_CSS: i32 = -16;
const INTERNAL_CSS_PROPERTY: i32 = -17;
const INTERNAL_CSS_VALUE: i32 = -18;
const INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID: i32 = -23;
const INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID: i32 = -24;
const INTERNAL_CSS_STRING: i32 = -(1<<11);
const INTERNAL_CSS_CHAR: i32 = -(2<<11);
const INTERNAL_CSS_MLC: i32 = -(3<<11);
const INTERNAL_IN_HB: i32 = -(4<<11);
const INTERNAL_IN_HB_MLC_1: i32 = -(5<<11);
const INTERNAL_IN_HB_MLC_2: i32 = -(6<<11);
const INTERNAL_IN_HB_STRING: i32 = -(7<<11);
const INTERNAL_IN_HB_CHAR: i32 = -(8<<11);
const LANG_INDEX_DEFAULT: i32 = 0;
const LANG_INDEX_JS: i32 = 1;
const LANG_INDEX_CSS: i32 = 2;
const LANG_INDEX_HANDLEBARS: i32 = 3;

#[derive(Default)]
pub(crate) struct Vars {
    pub css_prev_state: i32,
    pub complete_close_tags: bool,
    pub valid_jsstring: bool,
    pub valid_handlebars_string: bool,
    pub hb_curly_count: i32,
    pub hb_in_state: i32,
    pub hb_in_lang_index: i32,
    pub var_depths: Vec<bool>,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"<!\-\-"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<[sS][cC][rR][iI][pP][tT]"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<[sS][tT][yY][lL][eE]"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<!"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<\?"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<((?:[A-Za-z])|(?:(0|(?:[1-9]))))+"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:</)((?:[A-Za-z])|(?:(0|(?:[1-9]))))+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"</"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\{\{!)))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\{\{!\-\-)))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\{\{\{\{"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\{\{\{"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\{\{"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\{"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"([\}]+)"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([^ \t\n<\&\{\}]+))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\&][^; \t]*[;]?))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]+))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\-]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|[_]))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([\n]))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-\->"#, action: 20, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-"#, action: 17, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\?]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([\n]))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\?>"#, action: 22, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\?"#, action: 17, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n>]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[3], regex: r#">"#, action: 23, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:([\n]))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[Aa]|[aA][bB][bB][rR]|[aA][cC][rR][oO][nN][yY][mM]|[aA][dD][dD][rR][eE][sS][sS]|[aA][pP][pP][lL][eE][tT]|[aA][rR][eE][aA]|[aA][rR][tT][iI][cC][lL][eE]|[aA][sS][iI][dD][eE]|[aA][uU][dD][iI][oO]|[bB]|[bB][aA][sS][eE]|[bB][aA][sS][eE][fF][oO][nN][tT]|[bB][dD][oO]|[bB][gG][sS][oO][uU][nN][dD]|[bB][iI][gG]|[bB][lL][iI][nN][kK]|[bB][lL][oO][cC][kK][qQ][uU][oO][tT][eE]|[bB][oO][dD][yY]|[bB][rR]|[bB][uU][tT][tT][oO][nN]|[cC][aA][nN][vV][aA][sS]|[cC][aA][pP][tT][iI][oO][nN]|[cC][eE][nN][tT][eE][rR]|[cC][iI][tT][eE]|[cC][oO][dD][eE]|[cC][oO][lL]|[cC][oO][lL][gG][rR][oO][uU][pP]|[cC][oO][mM][mM][aA][nN][dD]|[cC][oO][mM][mM][eE][nN][tT]|[dD][dD]|[dD][aA][tT][aA][gG][rR][iI][dD]|[dD][aA][tT][aA][lL][iI][sS][tT]|[dD][aA][tT][aA][tT][eE][mM][pP][lL][aA][tT][eE]|[dD][eE][lL]|[dD][eE][tT][aA][iI][lL][sS]|[dD][fF][nN]|[dD][iI][aA][lL][oO][gG]|[dD][iI][rR]|[dD][iI][vV]|[dD][lL]|[dD][tT]|[eE][mM]|[eE][mM][bB][eE][dD]|[eE][vV][eE][nN][tT][sS][oO][uU][rR][cC][eE]|[fF][iI][eE][lL][dD][sS][eE][tT]|[fF][iI][gG][uU][rR][eE]|[fF][oO][nN][tT]|[fF][oO][oO][tT][eE][rR]|[fF][oO][rR][mM]|[fF][rR][aA][mM][eE]|[fF][rR][aA][mM][eE][sS][eE][tT]|[hH][123456]|[hH][eE][aA][dD]|[hH][eE][aA][dD][eE][rR]|[hH][rR]|[hH][tT][mM][lL]|[iI]|[iI][fF][rR][aA][mM][eE]|[iI][lL][aA][yY][eE][rR]|[iI][mM][gG]|[iI][nN][pP][uU][tT]|[iI][nN][sS]|[iI][sS][iI][nN][dD][eE][xX]|[kK][bB][dD]|[kK][eE][yY][gG][eE][nN]|[lL][aA][bB][eE][lL]|[lL][aA][yY][eE][rR]|[lL][eE][gG][eE][nN][dD]|[lL][iI]|[lL][iI][nN][kK]|[mM][aA][pP]|[mM][aA][rR][kK]|[mM][aA][rR][qQ][uU][eE][eE]|[mM][eE][nN][uU]|[mM][eE][tT][aA]|[mM][eE][tT][eE][rR]|[mM][uU][lL][tT][iI][cC][oO][lL]|[nN][aA][vV]|[nN][eE][sS][tT]|[nN][oO][bB][rR]|[nN][oO][eE][mM][bB][eE][dD]|[nN][oO][fF][rR][aA][mM][eE][sS]|[nN][oO][lL][aA][yY][eE][rR]|[nN][oO][sS][cC][rR][iI][pP][tT]|[oO][bB][jJ][eE][cC][tT]|[oO][lL]|[oO][pP][tT][gG][rR][oO][uU][pP]|[oO][pP][tT][iI][oO][nN]|[oO][uU][tT][pP][uU][tT]|[pP]|[pP][aA][rR][aA][mM]|[pP][lL][aA][iI][nN][tT][eE][xX][tT]|[pP][rR][eE]|[pP][rR][oO][gG][rR][eE][sS][sS]|[qQ]|[rR][uU][lL][eE]|[sS]|[sS][aA][mM][pP]|[sS][cC][rR][iI][pP][tT]|[sS][eE][cC][tT][iI][oO][nN]|[sS][eE][lL][eE][cC][tT]|[sS][eE][rR][vV][eE][rR]|[sS][mM][aA][lL][lL]|[sS][oO][uU][rR][cC][eE]|[sS][pP][aA][cC][eE][rR]|[sS][pP][aA][nN]|[sS][tT][rR][iI][kK][eE]|[sS][tT][rR][oO][nN][gG]|[sS][tT][yY][lL][eE]|[sS][uU][bB]|[sS][uU][pP]|[tT][aA][bB][lL][eE]|[tT][bB][oO][dD][yY]|[tT][dD]|[tT][eE][xX][tT][aA][rR][eE][aA]|[tT][fF][oO][oO][tT]|[tT][hH]|[tT][hH][eE][aA][dD]|[tT][iI][mM][eE]|[tT][iI][tT][lL][eE]|[tT][rR]|[tT][tT]|[uU]|[uU][lL]|[vV][aA][rR]|[vV][iI][dD][eE][oO]"#, action: 25, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 26, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^\n]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\{\{\{\{|\{\{\{|\{\{"#, action: 29, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\{"#, action: 30, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"/"#, action: 31, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 30, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([ \t\x0c]+))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"="#, action: 32, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"/>"#, action: 33, kind: Kind::Normal },
        Rule { states: &[4], regex: r#">"#, action: 33, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"["]"#, action: 34, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[']"#, action: 35, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\{\{\{\{|\{\{\{|\{\{"#, action: 36, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\{"#, action: 17, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^"\{]*"#, action: 17, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"["]"#, action: 37, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"\{\{\{\{|\{\{\{|\{\{"#, action: 36, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"\{"#, action: 17, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[^'\{]*"#, action: 17, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[']"#, action: 37, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 30, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"/>"#, action: 40, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"/"#, action: 31, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"(?:([ \t\x0c]+))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"="#, action: 32, kind: Kind::Normal },
        Rule { states: &[8], regex: r#">"#, action: 41, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"["]"#, action: 42, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"[']"#, action: 43, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"[^"]*"#, action: 17, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"["]"#, action: 45, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"[^']*"#, action: 17, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"[']"#, action: 45, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:([^ \t\n"'/=>]+))"#, action: 30, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"/>"#, action: 40, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"/"#, action: 31, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:([ \t\x0c]+))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"="#, action: 32, kind: Kind::Normal },
        Rule { states: &[11], regex: r#">"#, action: 48, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"["]"#, action: 49, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"[']"#, action: 50, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[^"]*"#, action: 17, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"["]"#, action: 52, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[^']*"#, action: 17, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[']"#, action: 52, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:((?:</)[sS][cC][rR][iI][pP][tT]>))"#, action: 55, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"async|await|break|case|catch|class|const|continue|debugger|delete|do|else|export|extends|finally|for|function|if|import|in|instanceof|new|null|of|static|super|switch|this|throw|try|typeof|var|void|while|with|yield"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"return"#, action: 57, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"each"#, action: 58, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"let"#, action: 59, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"abstract"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"boolean"#, action: 60, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"byte"#, action: 60, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"char"#, action: 60, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"default"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"double"#, action: 60, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"enum"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"final"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"float"#, action: 60, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"goto"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"implements"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"int"#, action: 60, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"interface"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"long"#, action: 60, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"native"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"package"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"private"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"protected"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"public"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"short"#, action: 60, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"synchronized"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"throws"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"transient"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"volatile"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"false|true"#, action: 61, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"NaN"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"Infinity"#, action: 56, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"eval|parseInt|parseFloat|escape|unescape|isNaN|isFinite"#, action: 62, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:([\n]))"#, action: 63, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:((?:((?:[A-Za-z])|_|(?:\$)))(?:((?:((?:[A-Za-z])|_|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:([ \t\x0c]+))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"[']"#, action: 64, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"["]"#, action: 65, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"[`]"#, action: 66, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"/\*\*/"#, action: 67, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:(?:/\*))"#, action: 68, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:(?://))"#, action: 69, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:(/([^\*\\/]|\\[^\n])([^/\\]|\\[^\n])*/[gim]*))"#, action: 70, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:([\(\)\{\}\[\]\]]))"#, action: 71, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:([;,\.]))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 32, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 72, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 73, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 74, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 75, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 76, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"[^\n]"#, action: 76, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"[^\n\\"]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 17, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\x"#, action: 77, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 17, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\u"#, action: 77, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\[^\n]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\\"#, action: 78, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"""#, action: 79, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\n"#, action: 80, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"[^\n\\']+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 17, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"\\x"#, action: 77, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 17, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"\\u"#, action: 77, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"\\[^\n]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"\\"#, action: 81, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"'"#, action: 82, kind: Kind::Normal },
        Rule { states: &[16], regex: r#"\n"#, action: 83, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"[^\n\\\$`]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 17, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\\x"#, action: 77, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 17, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\\u"#, action: 77, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\\[^\n]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"(?:((?:\$\{)))"#, action: 84, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\$"#, action: 17, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"`"#, action: 85, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\\"#, action: 86, kind: Kind::Normal },
        Rule { states: &[25], regex: r#"\n"#, action: 87, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"[^\}\$\n]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"\}"#, action: 88, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"(?:((?:\$\{)))"#, action: 89, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"\$"#, action: 17, kind: Kind::Normal },
        Rule { states: &[26], regex: r#"\n"#, action: 90, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"[^hwf<\n\*]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|[_]))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 91, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"[hwf]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"(?:((?:</)[sS][cC][rR][iI][pP][tT]>))"#, action: 92, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"<"#, action: 17, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"(?:(?:\*/))"#, action: 93, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"\*"#, action: 17, kind: Kind::Normal },
        Rule { states: &[17], regex: r#"\n"#, action: 94, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"[^hwf<\n]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|[_]))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 95, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"[hwf]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"(?:((?:</)[sS][cC][rR][iI][pP][tT]>))"#, action: 96, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"<"#, action: 17, kind: Kind::Normal },
        Rule { states: &[18], regex: r#"\n"#, action: 97, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:</)[sS][tT][yY][lL][eE]>))"#, action: 98, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:(((?:\*)|(?:\.)|(?:((?:((?:[A-Za-z])|[_]))|[\-])))((?:((?:((?:[A-Za-z])|[_]))|[\-]))|(?:\.)|(?:(0|(?:[1-9]))))*))"#, action: 60, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:(:((?:root)|(?:nth\-child)|(?:nth\-last\-child)|(?:nth\-of\-type)|(?:nth\-last\-of\-type)|(?:first\-child)|(?:last\-child)|(?:first\-of\-type)|(?:last\-of\-type)|(?:only\-child)|(?:only\-of\-type)|(?:empty)|(?:link)|(?:visited)|(?:active)|(?:hover)|(?:focus)|(?:target)|(?:lang)|(?:enabled)|(?:disabled)|(?:checked)|(?::first\-line)|(?::first\-letter)|(?::before)|(?::after)|(?:not))))"#, action: 56, kind: Kind::Normal },
        Rule { states: &[19], regex: r#":"#, action: 60, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:(@(?:(((?:\*)|(?:\.)|(?:((?:((?:[A-Za-z])|[_]))|[\-])))((?:((?:((?:[A-Za-z])|[_]))|[\-]))|(?:\.)|(?:(0|(?:[1-9]))))*))))"#, action: 99, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:\#)(?:(((?:\*)|(?:\.)|(?:((?:((?:[A-Za-z])|[_]))|[\-])))((?:((?:((?:[A-Za-z])|[_]))|[\-]))|(?:\.)|(?:(0|(?:[1-9]))))*))))"#, action: 100, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"\{"#, action: 101, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"[,]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"""#, action: 102, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"'"#, action: 103, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"[\+>\~\^\$\|=]"#, action: 32, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:([;\(\)\[\]]))"#, action: 71, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:([ \t\x0c]+))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"(?:((?:(?:/\*))))"#, action: 104, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"[^\n]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[19], regex: r#"\n"#, action: 105, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"(?:((?:</)[sS][tT][yY][lL][eE]>))"#, action: 98, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"(?:([\*]?(?:((?:((?:[A-Za-z])|[_]))|[\-]))((?:((?:((?:[A-Za-z])|[_]))|[\-]))|(?:(0|(?:[1-9]))))*))"#, action: 56, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"\{"#, action: 71, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"\}"#, action: 106, kind: Kind::Normal },
        Rule { states: &[20], regex: r#":"#, action: 107, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"(?:([ \t\x0c]+))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"(?:((?:(?:/\*))))"#, action: 104, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"[^\n]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[20], regex: r#"\n"#, action: 108, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"(?:((?:</)[sS][tT][yY][lL][eE]>))"#, action: 98, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"(?:((?:((?:((?:((?:[A-Za-z])|[_]))|[\-]))|[\\/]))*))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"!important"#, action: 109, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"(?:((?:((?:((?:((?:((?:[A-Za-z])|[_]))|[\-]))|[\\/]))*))\())"#, action: 110, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"(?:((?:([\-]?(?:(0|(?:[1-9])))+([0-9\.]+)?(pt|pc|in|mm|cm|em|ex|px|ms|s|%)?))|(?:((?:\#)[0-9a-fA-F]+))))"#, action: 72, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"""#, action: 102, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"'"#, action: 103, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"\)"#, action: 71, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"[;]"#, action: 111, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"[,\.]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"\}"#, action: 106, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"(?:([ \t\x0c]+))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"(?:((?:(?:/\*))))"#, action: 104, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"[^\n]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[21], regex: r#"\n"#, action: 112, kind: Kind::Normal },
        Rule { states: &[22], regex: r#"[^\n\\"]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[22], regex: r#"\\[^\n]?"#, action: 17, kind: Kind::Normal },
        Rule { states: &[22], regex: r#"""#, action: 113, kind: Kind::Normal },
        Rule { states: &[22], regex: r#"\n"#, action: 114, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"[^\n\\']+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"\\[^\n]?"#, action: 17, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"'"#, action: 115, kind: Kind::Normal },
        Rule { states: &[23], regex: r#"\n"#, action: 116, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"[^hwf\n\*]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|[_]))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 91, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"[hwf]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"(?:((?:(?:\*/))))"#, action: 117, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"\*"#, action: 17, kind: Kind::Normal },
        Rule { states: &[24], regex: r#"\n"#, action: 118, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"\}\}\}\}"#, action: 119, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"\}\}\}"#, action: 120, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"\}\}"#, action: 121, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"""#, action: 122, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"'"#, action: 123, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"[\-]?(?:(0|(?:[1-9])))+([\.](?:(0|(?:[1-9])))+)?"#, action: 74, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"false|true"#, action: 61, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"else|null|undefined"#, action: 56, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"[\#/](if|unless|each|with)"#, action: 62, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"lookup|log"#, action: 62, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"(?:((?:([^ \t\n!%\&\*\+,\./;<=>@`\|\{\}\[\]\(\)"'\^\~0123456789]+))(?:([^ \t\n!%\&\*\+,\./;<=>@`\|\{\}\[\]\(\)"'\^\~]+))*))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"(?:([!%\&\*\+,\./;<=>@`\|\^\~]))"#, action: 32, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"(?:([\[\]\{\}\(\)]))"#, action: 71, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"[^\n]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[27], regex: r#"\n"#, action: 124, kind: Kind::Normal },
        Rule { states: &[30], regex: r#"[^\n\}]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[30], regex: r#"\}\}"#, action: 125, kind: Kind::Normal },
        Rule { states: &[30], regex: r#"[\}]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[30], regex: r#"\n"#, action: 126, kind: Kind::Normal },
        Rule { states: &[31], regex: r#"[^\n\-]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[31], regex: r#"\-\-\}\}"#, action: 125, kind: Kind::Normal },
        Rule { states: &[31], regex: r#"[\-]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[31], regex: r#"\n"#, action: 127, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"[^\n\\"]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"\\["]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"\\"#, action: 128, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"""#, action: 129, kind: Kind::Normal },
        Rule { states: &[28], regex: r#"\n"#, action: 130, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"[^\n\\']+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\\[']"#, action: 17, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\\"#, action: 128, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"'"#, action: 131, kind: Kind::Normal },
        Rule { states: &[29], regex: r#"\n"#, action: 132, kind: Kind::Normal },
    ],
    eof: &[(0, 14), (1, 19), (2, 21), (3, 24), (4, 28), (5, 28), (6, 38), (7, 39), (8, 44), (9, 46), (10, 47), (11, 51), (12, 53), (13, 54), (14, 63), (15, 80), (16, 83), (17, 94), (18, 97), (19, 105), (20, 108), (21, 112), (22, 114), (23, 116), (24, 118), (25, 87), (26, 90), (27, 124), (28, 130), (29, 132), (30, 126), (31, 127)],
};

fn add_handlebars_end_token1(l: &mut Lexer, v: &mut Vars, end_token_state: i32) {
    l.add_end(((end_token_state - v.hb_in_state) - (v.hb_in_lang_index << 16) - (v.hb_curly_count << 24)));
}

fn yybegin2(l: &mut Lexer, v: &mut Vars, state: i32, language_index: i32) {
    v.hb_in_lang_index = l.language_index();
    l.state = state;
    l.set_language_index(language_index);
}

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.hb_in_state = YYINITIAL;
    v.css_prev_state = CSS;
    let mut language_index: i32 = 0;
    v.hb_curly_count = if initial_token_type < 0 { -initial_token_type >> 24 } else { 0 };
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
        INTERNAL_IN_JS_STRING_INVALID => {
            state = JS_STRING;
            v.valid_jsstring = false;
            language_index = LANG_INDEX_JS;
        }
        INTERNAL_IN_JS_STRING_VALID => {
            state = JS_STRING;
            v.valid_jsstring = true;
            language_index = LANG_INDEX_JS;
        }
        INTERNAL_IN_JS_CHAR_INVALID => {
            state = JS_CHAR;
            v.valid_jsstring = false;
            language_index = LANG_INDEX_JS;
        }
        INTERNAL_IN_JS_CHAR_VALID => {
            state = JS_CHAR;
            v.valid_jsstring = true;
            language_index = LANG_INDEX_JS;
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
            v.valid_jsstring = true;
            language_index = LANG_INDEX_JS;
        }
        INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID => {
            state = JS_TEMPLATE_LITERAL;
            v.valid_jsstring = false;
            language_index = LANG_INDEX_JS;
        }
        _ => {
            if initial_token_type < -1024 {
                let mut main: i32 = -(-initial_token_type & 0xffff00);
                match main {
                    INTERNAL_IN_HB_CHAR => {
                        state = HB_CHAR_LITERAL;
                        language_index = LANG_INDEX_HANDLEBARS;
                        v.hb_in_state = -initial_token_type & 0xff;
                        v.hb_in_lang_index = ((-initial_token_type & 0x00ff0000) >> 16);
                    }
                    INTERNAL_IN_HB_STRING => {
                        state = HB_STRING;
                        language_index = LANG_INDEX_HANDLEBARS;
                        v.hb_in_state = -initial_token_type & 0xff;
                        v.hb_in_lang_index = ((-initial_token_type & 0x00ff0000) >> 16);
                    }
                    INTERNAL_IN_HB_MLC_1 => {
                        state = HB_COMMENT_1;
                        language_index = LANG_INDEX_HANDLEBARS;
                        v.hb_in_state = -initial_token_type & 0xff;
                        v.hb_in_lang_index = ((-initial_token_type & 0x00ff0000) >> 16);
                    }
                    INTERNAL_IN_HB_MLC_2 => {
                        state = HB_COMMENT_2;
                        language_index = LANG_INDEX_HANDLEBARS;
                        v.hb_in_state = -initial_token_type & 0xff;
                        v.hb_in_lang_index = ((-initial_token_type & 0x00ff0000) >> 16);
                    }
                    INTERNAL_CSS_STRING => {
                        state = CSS_STRING;
                        v.css_prev_state = -initial_token_type & 0xff;
                        language_index = LANG_INDEX_CSS;
                    }
                    INTERNAL_CSS_CHAR => {
                        state = CSS_CHAR_LITERAL;
                        v.css_prev_state = -initial_token_type & 0xff;
                        language_index = LANG_INDEX_CSS;
                    }
                    INTERNAL_CSS_MLC => {
                        state = CSS_C_STYLE_COMMENT;
                        v.css_prev_state = -initial_token_type & 0xff;
                        language_index = LANG_INDEX_CSS;
                    }
                    _ => {
                        state = HB;
                        language_index = LANG_INDEX_HANDLEBARS;
                        v.hb_in_state = -initial_token_type & 0xff;
                        v.hb_in_lang_index = ((-initial_token_type & 0x00ff0000) >> 16);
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
            l.start = l.marked - 2;
            l.state = PI;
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
            l.start = l.marked - 3;
            yybegin2(l, v, HB_COMMENT_1, LANG_INDEX_HANDLEBARS);
            false
        }
        9 => {
            l.start = l.marked - 5;
            yybegin2(l, v, HB_COMMENT_2, LANG_INDEX_HANDLEBARS);
            false
        }
        10 => {
            l.add(t::SEPARATOR);
            v.hb_curly_count = 4;
            v.hb_in_state = l.state;
            yybegin2(l, v, HB, LANG_INDEX_HANDLEBARS);
            false
        }
        11 => {
            l.add(t::SEPARATOR);
            v.hb_curly_count = 3;
            v.hb_in_state = l.state;
            yybegin2(l, v, HB, LANG_INDEX_HANDLEBARS);
            false
        }
        12 => {
            l.add(t::SEPARATOR);
            v.hb_curly_count = 2;
            v.hb_in_state = l.state;
            yybegin2(l, v, HB, LANG_INDEX_HANDLEBARS);
            false
        }
        13 => {
            l.add(t::IDENTIFIER);
            false
        }
        14 => {
            l.add_null_token();
            true
        }
        15 => {
            l.add(t::MARKUP_ENTITY_REFERENCE);
            false
        }
        16 => {
            l.add(t::WHITESPACE);
            false
        }
        17 => {
            false
        }
        18 => {
            let mut temp: i32 = l.start_read;
            if l.start <= (l.start_read - 1) {
                l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            }
            l.add_hyperlink(temp, (l.marked - 1), t::MARKUP_COMMENT);
            l.start = l.marked;
            false
        }
        19 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            true
        }
        20 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 2), t::MARKUP_COMMENT);
            false
        }
        21 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_PROCESSING_INSTRUCTION);
            true
        }
        22 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::MARKUP_PROCESSING_INSTRUCTION);
            false
        }
        23 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::MARKUP_DTD);
            false
        }
        24 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_DTD);
            true
        }
        25 => {
            l.add(t::MARKUP_TAG_NAME);
            false
        }
        26 => {
            l.pushback(l.length());
            l.state = INTAG;
            false
        }
        27 => {
            l.pushback(1);
            l.state = INTAG;
            false
        }
        28 => {
            l.add_range(l.marked, l.marked, INTERNAL_INTAG);
            true
        }
        29 => {
            v.hb_curly_count = l.marked - l.start_read;
            l.add(t::SEPARATOR);
            v.hb_in_state = l.state;
            yybegin2(l, v, HB, LANG_INDEX_HANDLEBARS);
            false
        }
        30 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE);
            false
        }
        31 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        32 => {
            l.add(t::OPERATOR);
            false
        }
        33 => {
            l.state = YYINITIAL;
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        34 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE;
            false
        }
        35 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE;
            false
        }
        36 => {
            let mut temp: i32 = l.start_read;
            if l.start_read > l.start {
                l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            }
            v.hb_curly_count = l.marked - temp;
            l.add_range(temp, (l.marked - 1), t::SEPARATOR);
            v.hb_in_state = l.state;
            yybegin2(l, v, HB, LANG_INDEX_HANDLEBARS);
            false
        }
        37 => {
            l.state = INTAG;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        38 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE);
            true
        }
        39 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE);
            true
        }
        40 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = YYINITIAL;
            false
        }
        41 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            yybegin2(l, v, JAVASCRIPT, LANG_INDEX_JS);
            false
        }
        42 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE_SCRIPT;
            false
        }
        43 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE_SCRIPT;
            false
        }
        44 => {
            l.add_range(l.marked, l.marked, INTERNAL_INTAG_SCRIPT);
            true
        }
        45 => {
            l.state = INTAG_SCRIPT;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        46 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE_QUOTE_SCRIPT);
            true
        }
        47 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE_QUOTE_SCRIPT);
            true
        }
        48 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            yybegin2(l, v, CSS, LANG_INDEX_CSS);
            false
        }
        49 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE_STYLE;
            false
        }
        50 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE_STYLE;
            false
        }
        51 => {
            l.add_range(l.marked, l.marked, INTERNAL_INTAG_STYLE);
            true
        }
        52 => {
            l.state = INTAG_STYLE;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        53 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE_QUOTE_STYLE);
            true
        }
        54 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE_QUOTE_STYLE);
            true
        }
        55 => {
            yybegin2(l, v, YYINITIAL, LANG_INDEX_DEFAULT);
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 7), (l.marked - 2), t::MARKUP_TAG_NAME);
            l.add_range((l.marked - 1), (l.marked - 1), t::MARKUP_TAG_DELIMITER);
            false
        }
        56 => {
            l.add(t::RESERVED_WORD);
            false
        }
        57 => {
            l.add(t::RESERVED_WORD_2);
            false
        }
        58 => {
            if is_javascript_compatible("1.6") {
                l.add(t::RESERVED_WORD);
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        59 => {
            if is_javascript_compatible("1.7") {
                l.add(t::RESERVED_WORD);
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        60 => {
            l.add(t::DATA_TYPE);
            false
        }
        61 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        62 => {
            l.add(t::FUNCTION);
            false
        }
        63 => {
            l.add_end(INTERNAL_IN_JS);
            true
        }
        64 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_CHAR;
            false
        }
        65 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_STRING;
            false
        }
        66 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_TEMPLATE_LITERAL;
            false
        }
        67 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        68 => {
            l.start = l.marked - 2;
            l.state = JS_MLC;
            false
        }
        69 => {
            l.start = l.marked - 2;
            l.state = JS_EOL_COMMENT;
            false
        }
        70 => {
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
        71 => {
            l.add(t::SEPARATOR);
            false
        }
        72 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        73 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        74 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        75 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        76 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        77 => {
            v.valid_jsstring = false;
            false
        }
        78 => {
            if v.valid_jsstring {
                l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
                l.add_end(INTERNAL_IN_JS_STRING_VALID);
            } else {
                l.add_range(l.start, l.start_read, t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_JS_STRING_INVALID);
            }
            true
        }
        79 => {
            let mut typ: i32 = (if v.valid_jsstring { t::LITERAL_STRING_DOUBLE_QUOTE } else { t::ERROR_STRING_DOUBLE });
            l.add_range(l.start, l.start_read, typ);
            l.state = JAVASCRIPT;
            false
        }
        80 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
            l.add_end(INTERNAL_IN_JS);
            true
        }
        81 => {
            if v.valid_jsstring {
                l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
                l.add_end(INTERNAL_IN_JS_CHAR_VALID);
            } else {
                l.add_range(l.start, l.start_read, t::ERROR_CHAR);
                l.add_end(INTERNAL_IN_JS_CHAR_INVALID);
            }
            true
        }
        82 => {
            let mut typ: i32 = (if v.valid_jsstring { t::LITERAL_CHAR } else { t::ERROR_CHAR });
            l.add_range(l.start, l.start_read, typ);
            l.state = JAVASCRIPT;
            false
        }
        83 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_CHAR);
            l.add_end(INTERNAL_IN_JS);
            true
        }
        84 => {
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
        85 => {
            let mut typ: i32 = (if v.valid_jsstring { t::LITERAL_BACKQUOTE } else { t::ERROR_STRING_DOUBLE });
            l.add_range(l.start, l.start_read, typ);
            l.state = JAVASCRIPT;
            false
        }
        86 => {
            if v.valid_jsstring {
                l.add_range(l.start, l.start_read, t::LITERAL_BACKQUOTE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID);
            } else {
                l.add_range(l.start, l.start_read, t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID);
            }
            true
        }
        87 => {
            if v.valid_jsstring {
                l.add_range(l.start, (l.start_read - 1), t::LITERAL_BACKQUOTE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID);
            } else {
                l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID);
            }
            true
        }
        88 => {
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
        89 => {
            v.var_depths.push(true);
            false
        }
        90 => {
            l.add_range(l.start, (l.start_read - 1), t::VARIABLE);
            l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID);
            true
        }
        91 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        92 => {
            yybegin2(l, v, YYINITIAL, LANG_INDEX_DEFAULT);
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_range(temp, (temp + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 7), (l.marked - 2), t::MARKUP_TAG_NAME);
            l.add_range((l.marked - 1), (l.marked - 1), t::MARKUP_TAG_DELIMITER);
            false
        }
        93 => {
            l.state = JAVASCRIPT;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        94 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_end(INTERNAL_IN_JS_MLC);
            true
        }
        95 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        96 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            yybegin2(l, v, YYINITIAL, LANG_INDEX_DEFAULT);
            l.add_range(temp, (temp + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 7), (l.marked - 2), t::MARKUP_TAG_NAME);
            l.add_range((l.marked - 1), (l.marked - 1), t::MARKUP_TAG_DELIMITER);
            false
        }
        97 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_end(INTERNAL_IN_JS);
            true
        }
        98 => {
            yybegin2(l, v, YYINITIAL, LANG_INDEX_DEFAULT);
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - 6), (l.marked - 2), t::MARKUP_TAG_NAME);
            l.add_range((l.marked - 1), (l.marked - 1), t::MARKUP_TAG_DELIMITER);
            false
        }
        99 => {
            l.add(t::REGEX);
            false
        }
        100 => {
            l.add(t::VARIABLE);
            false
        }
        101 => {
            l.add(t::SEPARATOR);
            l.state = CSS_PROPERTY;
            false
        }
        102 => {
            l.start = l.marked - 1;
            v.css_prev_state = l.state;
            l.state = CSS_STRING;
            false
        }
        103 => {
            l.start = l.marked - 1;
            v.css_prev_state = l.state;
            l.state = CSS_CHAR_LITERAL;
            false
        }
        104 => {
            l.start = l.marked - 2;
            v.css_prev_state = l.state;
            l.state = CSS_C_STYLE_COMMENT;
            false
        }
        105 => {
            l.add_end(INTERNAL_CSS);
            true
        }
        106 => {
            l.add(t::SEPARATOR);
            l.state = CSS;
            false
        }
        107 => {
            l.add(t::OPERATOR);
            l.state = CSS_VALUE;
            false
        }
        108 => {
            l.add_end(INTERNAL_CSS_PROPERTY);
            true
        }
        109 => {
            l.add(t::PREPROCESSOR);
            false
        }
        110 => {
            let mut temp: i32 = (l.marked - 2);
            l.add_range(l.start_read, temp, t::FUNCTION);
            l.add_range((l.marked - 1), (l.marked - 1), t::SEPARATOR);
            l.current = l.marked;
            l.start_read = l.current;
            false
        }
        111 => {
            l.add(t::OPERATOR);
            l.state = CSS_PROPERTY;
            false
        }
        112 => {
            l.add_end(INTERNAL_CSS_VALUE);
            true
        }
        113 => {
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            l.state = v.css_prev_state;
            false
        }
        114 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_end((INTERNAL_CSS_STRING - v.css_prev_state));
            true
        }
        115 => {
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            l.state = v.css_prev_state;
            false
        }
        116 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            l.add_end((INTERNAL_CSS_CHAR - v.css_prev_state));
            true
        }
        117 => {
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            l.state = v.css_prev_state;
            false
        }
        118 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_end((INTERNAL_CSS_MLC - v.css_prev_state));
            true
        }
        119 => {
            yybegin2(l, v, v.hb_in_state, v.hb_in_lang_index);
            if v.hb_curly_count == 4 {
                l.add(t::SEPARATOR);
            } else {
                if v.hb_curly_count == 3 {
                    l.add_range(l.start_read, (l.start_read + 2), t::SEPARATOR);
                    l.marked -= 1;
                } else {
                    l.add_range(l.start_read, (l.start_read + 1), t::SEPARATOR);
                    l.marked -= 2;
                }
            }
            l.start = l.marked;
            false
        }
        120 => {
            if v.hb_curly_count == 4 {
                l.add(t::IDENTIFIER);
            } else {
                if v.hb_curly_count == 3 {
                    yybegin2(l, v, v.hb_in_state, v.hb_in_lang_index);
                    l.add(t::SEPARATOR);
                    l.start = l.marked;
                } else {
                    yybegin2(l, v, v.hb_in_state, v.hb_in_lang_index);
                    l.add_range(l.start_read, (l.start_read + 1), t::SEPARATOR);
                    l.marked -= 1;
                    l.start = l.marked;
                }
            }
            false
        }
        121 => {
            if v.hb_curly_count == 2 {
                yybegin2(l, v, v.hb_in_state, v.hb_in_lang_index);
                l.add(t::SEPARATOR);
                l.start = l.marked;
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        122 => {
            l.start = l.marked - 1;
            v.valid_handlebars_string = true;
            l.state = HB_STRING;
            false
        }
        123 => {
            l.start = l.marked - 1;
            v.valid_handlebars_string = true;
            l.state = HB_CHAR_LITERAL;
            false
        }
        124 => {
            add_handlebars_end_token1(l, v, INTERNAL_IN_HB);
            true
        }
        125 => {
            l.add_range(l.start, (l.marked - 1), t::COMMENT_MULTILINE);
            yybegin2(l, v, YYINITIAL, LANG_INDEX_DEFAULT);
            false
        }
        126 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            add_handlebars_end_token1(l, v, INTERNAL_IN_HB_MLC_1);
            true
        }
        127 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            add_handlebars_end_token1(l, v, INTERNAL_IN_HB_MLC_2);
            true
        }
        128 => {
            v.valid_handlebars_string = false;
            false
        }
        129 => {
            let mut typ: i32 = (if v.valid_handlebars_string { t::LITERAL_STRING_DOUBLE_QUOTE } else { t::ERROR_STRING_DOUBLE });
            l.add_range(l.start, l.start_read, typ);
            l.state = HB;
            false
        }
        130 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
            add_handlebars_end_token1(l, v, INTERNAL_IN_HB);
            true
        }
        131 => {
            let mut typ: i32 = (if v.valid_handlebars_string { t::LITERAL_CHAR } else { t::ERROR_CHAR });
            l.add_range(l.start, l.start_read, typ);
            l.state = HB;
            false
        }
        132 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_CHAR);
            add_handlebars_end_token1(l, v, INTERNAL_IN_HB);
            true
        }
        _ => true,
    }
}
