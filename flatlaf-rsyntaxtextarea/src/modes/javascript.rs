//! Generated from `JavaScriptTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const JS_STRING: i32 = 1;
const JS_CHAR: i32 = 2;
const JS_MLC: i32 = 3;
const JS_DOCCOMMENT: i32 = 4;
const JS_EOL_COMMENT: i32 = 5;
const E4X: i32 = 6;
const E4X_COMMENT: i32 = 7;
const E4X_PI: i32 = 8;
const E4X_DTD: i32 = 9;
const E4X_INTAG: i32 = 10;
const E4X_INATTR_DOUBLE: i32 = 11;
const E4X_INATTR_SINGLE: i32 = 12;
const E4X_CDATA: i32 = 13;
const JS_TEMPLATE_LITERAL: i32 = 14;
const JS_TEMPLATE_LITERAL_EXPR: i32 = 15;
const INTERNAL_IN_JS_MLC: i32 = -8;
const INTERNAL_IN_JS_COMMENT_DOCUMENTATION: i32 = -9;
const INTERNAL_IN_JS_STRING_INVALID: i32 = -10;
const INTERNAL_IN_JS_STRING_VALID: i32 = -11;
const INTERNAL_IN_JS_CHAR_INVALID: i32 = -12;
const INTERNAL_IN_JS_CHAR_VALID: i32 = -13;
const INTERNAL_E4X: i32 = -14;
const INTERNAL_E4X_INTAG: i32 = -15;
const INTERNAL_E4X_MARKUP_PROCESSING_INSTRUCTION: i32 = -16;
const INTERNAL_E4X_COMMENT: i32 = -17;
const INTERNAL_E4X_DTD: i32 = -18;
const INTERNAL_E4X_DTD_INTERNAL: i32 = -19;
const INTERNAL_E4X_ATTR_SINGLE: i32 = -20;
const INTERNAL_E4X_ATTR_DOUBLE: i32 = -21;
const INTERNAL_E4X_MARKUP_CDATA: i32 = -22;
const INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID: i32 = -23;
const INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID: i32 = -24;
const LANG_INDEX_DEFAULT: i32 = 0;
const LANG_INDEX_E4X: i32 = 1;

#[derive(Default)]
pub(crate) struct Vars {
    pub valid_jsstring: bool,
    pub e4x_in_internal_dtd: bool,
    pub e4x_prev_state: i32,
    pub js_version: String,
    pub e4x_supported: bool,
    pub var_depths: Vec<bool>,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"async|await|break|case|catch|class|const|continue|debugger|delete|do|else|export|extends|finally|for|function|if|import|in|instanceof|new|null|of|static|super|switch|this|throw|try|typeof|var|void|while|with|yield"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"return"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"each"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"let"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(@(?:[A-Za-z])(?:((?:[A-Za-z])|(?:(0|(?:[1-9])))))*))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"abstract"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"boolean"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"byte"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"char"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"default"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"double"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"enum"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"final"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"float"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"goto"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"implements"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"int"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"interface"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"long"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"native"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"package"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"private"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"protected"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"public"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"short"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"synchronized"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"throws"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"transient"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"volatile"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"false|true"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"NaN"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"Infinity"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"eval|parseInt|parseFloat|escape|unescape|isNaN|isFinite"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[A-Za-z])|_|(?:\$)))(?:((?:((?:[A-Za-z])|_|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]+))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[']"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"["]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[`]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"/\*\*/"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*\*))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(/([^\*\\/]|\\[^\n])([^/\\]|\\[^\n])*/[gim]*))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]\]]))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[\+]?=(?:([ \t\x0c]+))*<"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 26, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n\\"]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\x"#, action: 28, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\u"#, action: 28, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\"#, action: 29, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 30, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 31, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\\']+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\x"#, action: 28, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\u"#, action: 28, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\[^\n]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\"#, action: 32, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"'"#, action: 33, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 34, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"[^\n\\\$`]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 27, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\x"#, action: 28, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 27, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\u"#, action: 28, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\[^\n]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"(?:((?:\$\{)))"#, action: 35, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\$"#, action: 27, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"`"#, action: 36, kind: Kind::Normal },
        Rule { states: &[14], regex: r#"\\|\n"#, action: 37, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"[^\}\$\n]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\}"#, action: 38, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"(?:((?:\$\{)))"#, action: 39, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\$"#, action: 27, kind: Kind::Normal },
        Rule { states: &[15], regex: r#"\n"#, action: 40, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^hwf\n\*]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|(?:(0|(?:[1-9])))))|_|[\-\.\~]))|[%]))*))(?:([/\$]|(?:((?:[A-Za-z])|(?:(0|(?:[1-9]))))))))?))"#, action: 41, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(?:\*/))"#, action: 42, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 43, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^hwf@\{\n<\*]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|(?:(0|(?:[1-9])))))|_|[\-\.\~]))|[%]))*))(?:([/\$]|(?:((?:[A-Za-z])|(?:(0|(?:[1-9]))))))))?))"#, action: 44, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"@(?:((?:abstract)|(?:access)|(?:alias)|(?:augments)|(?:author)|(?:borrows)|(?:callback)|(?:classdesc)|(?:constant)|(?:constructor)|(?:constructs)|(?:copyright)|(?:default)|(?:deprecated)|(?:desc)|(?:enum)|(?:event)|(?:example)|(?:exports)|(?:external)|(?:file)|(?:fires)|(?:global)|(?:ignore)|(?:inner)|(?:instance)|(?:kind)|(?:lends)|(?:license)|(?:link)|(?:member)|(?:memberof)|(?:method)|(?:mixes)|(?:mixin)|(?:module)|(?:name)|(?:namespace)|(?:param)|(?:private)|(?:property)|(?:protected)|(?:public)|(?:readonly)|(?:requires)|(?:return)|(?:returns)|(?:see)|(?:since)|(?:static)|(?:summary)|(?:this)|(?:throws)|(?:todo)|(?:type)|(?:typedef)|(?:variation)|(?:version)))"#, action: 45, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"@"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:\{@)(?:((?:link)|(?:linkplain)|(?:linkcode)|(?:tutorial)))[^\}]*(?:\})"#, action: 45, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\{"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 46, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"<[/]?((?:[A-Za-z])[^>]*)?>"#, action: 47, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"<"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:(?:\*/))"#, action: 48, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^hwf\n]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|(?:(0|(?:[1-9])))))|_|[\-\.\~]))|[%]))*))(?:([/\$]|(?:((?:[A-Za-z])|(?:(0|(?:[1-9]))))))))?))"#, action: 50, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 51, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"<!\-\-"#, action: 52, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:((?:<!\[CDATA\[)))"#, action: 53, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"<!"#, action: 54, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"<\?"#, action: 55, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"<(?:((?:([:A-Z_a-z]))(?:((?:([:A-Z_a-z]))|[\-\.0-9]))*))"#, action: 56, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:</)(?:((?:([:A-Z_a-z]))(?:((?:([:A-Z_a-z]))|[\-\.0-9]))*))"#, action: 57, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"<"#, action: 58, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"</"#, action: 58, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:([^ \t\n<\&;]+))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:([;]))"#, action: 59, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:([\&][^; \t]*[;]?))"#, action: 60, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:([ \t\x0c]+))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:([\n]))"#, action: 61, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[^hwf\n\-]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|(?:(0|(?:[1-9])))))|_|[\-\.\~]))|[%]))*))(?:([/\$]|(?:((?:[A-Za-z])|(?:(0|(?:[1-9]))))))))?))"#, action: 62, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"\-\->"#, action: 63, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"\-"#, action: 27, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"(?:([\n]))"#, action: 64, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"[^\n\?]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"\?>"#, action: 65, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"\?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"(?:([\n]))"#, action: 66, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"[^\n\[\]<>]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"<!\-\-"#, action: 67, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"<"#, action: 27, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"\["#, action: 68, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"\]"#, action: 69, kind: Kind::Normal },
        Rule { states: &[9], regex: r#">"#, action: 70, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"(?:([\n]))"#, action: 71, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"(?:([^ \t\n"'=/>]+))"#, action: 72, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"(?:([ \t\x0c]+))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"="#, action: 21, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"/"#, action: 73, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"/>"#, action: 74, kind: Kind::Normal },
        Rule { states: &[10], regex: r#">"#, action: 74, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"["]"#, action: 75, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"[']"#, action: 76, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"[^"]*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"["]"#, action: 78, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[^']*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[']"#, action: 78, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[^\]]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:((?:\]\]>)))"#, action: 81, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"\]"#, action: 27, kind: Kind::Normal },
    ],
    eof: &[(0, 8), (1, 31), (2, 34), (3, 43), (4, 49), (5, 51), (6, 61), (7, 64), (8, 66), (9, 71), (10, 77), (11, 79), (12, 80), (13, 82), (14, 37), (15, 40)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.valid_jsstring = true;
    v.e4x_prev_state = YYINITIAL;
    v.e4x_in_internal_dtd = false;
    let mut language_index: i32 = LANG_INDEX_DEFAULT;
    let mut state: i32 = 0;
    match initial_token_type {
        INTERNAL_IN_JS_MLC => {
            state = JS_MLC;
        }
        INTERNAL_IN_JS_COMMENT_DOCUMENTATION => {
            state = JS_DOCCOMMENT;
            l.start = 0;
        }
        INTERNAL_IN_JS_STRING_INVALID => {
            state = JS_STRING;
            v.valid_jsstring = false;
        }
        INTERNAL_IN_JS_STRING_VALID => {
            state = JS_STRING;
        }
        INTERNAL_IN_JS_CHAR_INVALID => {
            state = JS_CHAR;
            v.valid_jsstring = false;
        }
        INTERNAL_IN_JS_CHAR_VALID => {
            state = JS_CHAR;
        }
        INTERNAL_E4X => {
            state = E4X;
            language_index = LANG_INDEX_E4X;
        }
        INTERNAL_E4X_INTAG => {
            state = E4X_INTAG;
            language_index = LANG_INDEX_E4X;
        }
        INTERNAL_E4X_MARKUP_PROCESSING_INSTRUCTION => {
            state = E4X_PI;
            language_index = LANG_INDEX_E4X;
        }
        INTERNAL_E4X_DTD => {
            state = E4X_DTD;
            language_index = LANG_INDEX_E4X;
        }
        INTERNAL_E4X_DTD_INTERNAL => {
            state = E4X_DTD;
            v.e4x_in_internal_dtd = true;
            language_index = LANG_INDEX_E4X;
        }
        INTERNAL_E4X_ATTR_SINGLE => {
            state = E4X_INATTR_SINGLE;
            language_index = LANG_INDEX_E4X;
        }
        INTERNAL_E4X_ATTR_DOUBLE => {
            state = E4X_INATTR_DOUBLE;
            language_index = LANG_INDEX_E4X;
        }
        INTERNAL_E4X_MARKUP_CDATA => {
            state = E4X_CDATA;
            language_index = LANG_INDEX_E4X;
        }
        INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID => {
            state = JS_TEMPLATE_LITERAL;
            v.valid_jsstring = true;
        }
        INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID => {
            state = JS_TEMPLATE_LITERAL;
            v.valid_jsstring = false;
        }
        _ => {
            if initial_token_type < -1024 {
                let mut main: i32 = -(-initial_token_type & !0xff);
                match main {
                    _ => {
                        state = E4X_COMMENT;
                    }
                }
                v.e4x_prev_state = -initial_token_type & 0xff;
                language_index = LANG_INDEX_E4X;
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
            l.add(t::RESERVED_WORD);
            false
        }
        1 => {
            l.add(t::RESERVED_WORD_2);
            false
        }
        2 => {
            if is_e4x_supported() {
                l.add(t::RESERVED_WORD);
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        3 => {
            if is_javascript_compatible("1.7") {
                l.add(t::RESERVED_WORD);
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        4 => {
            l.add((if is_e4x_supported() { t::MARKUP_TAG_ATTRIBUTE } else { t::ERROR_IDENTIFIER }));
            false
        }
        5 => {
            l.add(t::DATA_TYPE);
            false
        }
        6 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        7 => {
            l.add(t::FUNCTION);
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
            l.add(t::WHITESPACE);
            false
        }
        11 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_CHAR;
            false
        }
        12 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_STRING;
            false
        }
        13 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_TEMPLATE_LITERAL;
            false
        }
        14 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        15 => {
            l.start = l.marked - 2;
            l.state = JS_MLC;
            false
        }
        16 => {
            l.start = l.marked - 3;
            l.state = JS_DOCCOMMENT;
            false
        }
        17 => {
            l.start = l.marked - 2;
            l.state = JS_EOL_COMMENT;
            false
        }
        18 => {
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
        19 => {
            l.add(t::SEPARATOR);
            false
        }
        20 => {
            let mut start: i32 = l.start_read;
            let mut operator_len: i32 = (if l.char_at(0) == '+' { 2 } else { 1 });
            let mut yylen: i32 = l.length();
            l.add_range(l.start_read, ((l.start_read + operator_len) - 1), t::OPERATOR);
            if yylen > (operator_len + 1) {
                l.add_range((start + operator_len), (l.marked - 2), t::WHITESPACE);
            }
            l.marked = l.marked - 1;
            l.current = l.marked;
            l.start_read = l.marked;
            if is_e4x_supported() {
                l.begin(E4X, LANG_INDEX_E4X);
            }
            false
        }
        21 => {
            l.add(t::OPERATOR);
            false
        }
        22 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        23 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        24 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        25 => {
            l.add(t::ERROR_NUMBER_FORMAT);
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
            v.valid_jsstring = false;
            false
        }
        29 => {
            if v.valid_jsstring {
                l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
                l.add_end(INTERNAL_IN_JS_STRING_VALID);
            } else {
                l.add_range(l.start, l.start_read, t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_JS_STRING_INVALID);
            }
            true
        }
        30 => {
            let mut typ: i32 = (if v.valid_jsstring { t::LITERAL_STRING_DOUBLE_QUOTE } else { t::ERROR_STRING_DOUBLE });
            l.add_range(l.start, l.start_read, typ);
            l.state = YYINITIAL;
            false
        }
        31 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        32 => {
            if v.valid_jsstring {
                l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
                l.add_end(INTERNAL_IN_JS_CHAR_VALID);
            } else {
                l.add_range(l.start, l.start_read, t::ERROR_CHAR);
                l.add_end(INTERNAL_IN_JS_CHAR_INVALID);
            }
            true
        }
        33 => {
            let mut typ: i32 = (if v.valid_jsstring { t::LITERAL_CHAR } else { t::ERROR_CHAR });
            l.add_range(l.start, l.start_read, typ);
            l.state = YYINITIAL;
            false
        }
        34 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        35 => {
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
        36 => {
            let mut typ: i32 = (if v.valid_jsstring { t::LITERAL_BACKQUOTE } else { t::ERROR_STRING_DOUBLE });
            l.add_range(l.start, l.start_read, typ);
            l.state = YYINITIAL;
            false
        }
        37 => {
            if v.valid_jsstring {
                l.add_range(l.start, (l.start_read - 1), t::LITERAL_BACKQUOTE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID);
            } else {
                l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
                l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID);
            }
            true
        }
        38 => {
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
        39 => {
            v.var_depths.push(true);
            false
        }
        40 => {
            l.add_range(l.start, (l.start_read - 1), t::VARIABLE);
            l.add_end(INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID);
            true
        }
        41 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        42 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        43 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_end(INTERNAL_IN_JS_MLC);
            true
        }
        44 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_DOCUMENTATION);
            l.start = l.marked;
            false
        }
        45 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_range(temp, (l.marked - 1), t::COMMENT_KEYWORD);
            l.start = l.marked;
            false
        }
        46 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_end(INTERNAL_IN_JS_COMMENT_DOCUMENTATION);
            true
        }
        47 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_range(temp, (l.marked - 1), t::COMMENT_MARKUP);
            l.start = l.marked;
            false
        }
        48 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_DOCUMENTATION);
            false
        }
        49 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.end_read, t::COMMENT_DOCUMENTATION);
            l.add_end(INTERNAL_IN_JS_COMMENT_DOCUMENTATION);
            true
        }
        50 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        51 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        52 => {
            l.start = l.start_read;
            v.e4x_prev_state = l.state;
            l.state = E4X_COMMENT;
            false
        }
        53 => {
            l.add(t::MARKUP_CDATA_DELIMITER);
            l.start = l.marked;
            l.state = E4X_CDATA;
            false
        }
        54 => {
            l.start = l.marked - 2;
            v.e4x_in_internal_dtd = false;
            l.state = E4X_DTD;
            false
        }
        55 => {
            l.start = l.marked - 2;
            l.state = E4X_PI;
            false
        }
        56 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, l.start_read, t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - (count - 1)), (l.marked - 1), t::MARKUP_TAG_NAME);
            l.state = E4X_INTAG;
            false
        }
        57 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - (count - 2)), (l.marked - 1), t::MARKUP_TAG_NAME);
            l.state = E4X_INTAG;
            false
        }
        58 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = E4X_INTAG;
            false
        }
        59 => {
            l.begin(YYINITIAL, LANG_INDEX_DEFAULT);
            l.add(t::IDENTIFIER);
            false
        }
        60 => {
            l.add(t::MARKUP_ENTITY_REFERENCE);
            false
        }
        61 => {
            l.add_end(INTERNAL_E4X);
            true
        }
        62 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            l.add_hyperlink(temp, (l.marked - 1), t::MARKUP_COMMENT);
            l.start = l.marked;
            false
        }
        63 => {
            let mut temp: i32 = l.marked;
            l.add_range(l.start, (l.start_read + 2), t::MARKUP_COMMENT);
            l.start = temp;
            l.state = v.e4x_prev_state;
            false
        }
        64 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            l.add_end((INTERNAL_E4X_COMMENT - v.e4x_prev_state));
            true
        }
        65 => {
            l.state = E4X;
            l.add_range(l.start, (l.start_read + 1), t::MARKUP_PROCESSING_INSTRUCTION);
            false
        }
        66 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_PROCESSING_INSTRUCTION);
            l.add_end(INTERNAL_E4X_MARKUP_PROCESSING_INSTRUCTION);
            true
        }
        67 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_DTD);
            l.start = temp;
            v.e4x_prev_state = l.state;
            l.state = E4X_COMMENT;
            false
        }
        68 => {
            v.e4x_in_internal_dtd = true;
            false
        }
        69 => {
            v.e4x_in_internal_dtd = false;
            false
        }
        70 => {
            if !v.e4x_in_internal_dtd {
                l.state = E4X;
                l.add_range(l.start, l.start_read, t::MARKUP_DTD);
            }
            false
        }
        71 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_DTD);
            l.add_end((if v.e4x_in_internal_dtd { INTERNAL_E4X_DTD_INTERNAL } else { INTERNAL_E4X_DTD }));
            true
        }
        72 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE);
            false
        }
        73 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        74 => {
            l.state = E4X;
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        75 => {
            l.start = l.marked - 1;
            l.state = E4X_INATTR_DOUBLE;
            false
        }
        76 => {
            l.start = l.marked - 1;
            l.state = E4X_INATTR_SINGLE;
            false
        }
        77 => {
            l.add_range(l.start, (l.start_read - 1), INTERNAL_E4X_INTAG);
            true
        }
        78 => {
            l.state = E4X_INTAG;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        79 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_E4X_ATTR_DOUBLE);
            true
        }
        80 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_E4X_ATTR_SINGLE);
            true
        }
        81 => {
            let mut temp: i32 = l.start_read;
            l.state = E4X;
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_CDATA);
            l.add_range(temp, (l.marked - 1), t::MARKUP_CDATA_DELIMITER);
            false
        }
        82 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_CDATA);
            l.add_end(INTERNAL_E4X_MARKUP_CDATA);
            true
        }
        _ => true,
    }
}

/// Public type for an internal one.
pub(crate) fn standard_type(token_type: i32) -> i32 {
    match token_type {
        INTERNAL_IN_JS_MLC => t::COMMENT_MULTILINE,
        INTERNAL_IN_JS_COMMENT_DOCUMENTATION => t::COMMENT_DOCUMENTATION,
        INTERNAL_IN_JS_STRING_INVALID | INTERNAL_IN_JS_STRING_VALID | INTERNAL_IN_JS_CHAR_INVALID | INTERNAL_IN_JS_CHAR_VALID => t::LITERAL_STRING_DOUBLE_QUOTE,
        INTERNAL_IN_JS_TEMPLATE_LITERAL_VALID => t::LITERAL_BACKQUOTE,
        INTERNAL_IN_JS_TEMPLATE_LITERAL_INVALID => t::ERROR_STRING_DOUBLE,
        _ => token_type,
    }
}
