//! Generated from `MxmlTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const COMMENT: i32 = 1;
const PI: i32 = 2;
const DTD: i32 = 3;
const INTAG: i32 = 4;
const INATTR_DOUBLE: i32 = 5;
const INATTR_SINGLE: i32 = 6;
const INTAG_SCRIPT: i32 = 7;
const INATTR_DOUBLE_SCRIPT: i32 = 8;
const INATTR_SINGLE_SCRIPT: i32 = 9;
const CDATA: i32 = 10;
const AS: i32 = 11;
const AS_MLC: i32 = 12;
const AS_EOL_COMMENT: i32 = 13;
const INTERNAL_ATTR_DOUBLE: i32 = -1;
const INTERNAL_ATTR_SINGLE: i32 = -2;
const INTERNAL_INTAG: i32 = -3;
const INTERNAL_INTAG_SCRIPT: i32 = -4;
const INTERNAL_ATTR_DOUBLE_QUOTE_SCRIPT: i32 = -5;
const INTERNAL_ATTR_SINGLE_QUOTE_SCRIPT: i32 = -6;
const INTERNAL_IN_AS: i32 = -7;
const INTERNAL_IN_AS_MLC: i32 = -8;

#[derive(Default)]
pub(crate) struct Vars {
    pub complete_close_tags: bool,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"<!\-\-"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:<!\[CDATA\[)))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<!"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<\?"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<(?:((?:((?:[A-Za-z])|[:]))(?:((?:((?:[A-Za-z])|[:]))|[\-\.]|(?:(0|(?:[1-9])))))*))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:</)(?:((?:((?:[A-Za-z])|[:]))(?:((?:((?:[A-Za-z])|[:]))|[\-\.]|(?:(0|(?:[1-9])))))*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"</"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([^ \t\n<\&]+))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\&][^; \t]*[;]?))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 10, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\-]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-\->"#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\-"#, action: 11, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([\n]))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\?]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([\n]))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\?>"#, action: 16, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\?"#, action: 11, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n>]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:([\n]))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[3], regex: r#">"#, action: 18, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([^ \t\n"'=/>]+))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([ \t\x0c]))+"#, action: 10, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"="#, action: 20, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"/"#, action: 21, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"/>"#, action: 22, kind: Kind::Normal },
        Rule { states: &[4], regex: r#">"#, action: 22, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"["]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[']"#, action: 24, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^"]*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"["]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^']*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[']"#, action: 26, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"(?:([^ \t\n"'=/>]+))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"(?:([ \t\x0c]))+"#, action: 10, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"="#, action: 20, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"/"#, action: 21, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"/>"#, action: 22, kind: Kind::Normal },
        Rule { states: &[7], regex: r#">"#, action: 29, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"["]"#, action: 30, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[']"#, action: 31, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"[^"]*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"["]"#, action: 33, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"[^']*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[9], regex: r#"[']"#, action: 33, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"[^\]]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"(?:((?:\]\]>)))"#, action: 36, kind: Kind::Normal },
        Rule { states: &[10], regex: r#"\]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:</)((?:((?:[A-Za-z])|[:]))(?:((?:((?:[A-Za-z])|[:]))|[\-\.]|(?:(0|(?:[1-9])))))*:)?(?:Script)(?:([ \t\x0c]))*>))"#, action: 38, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:<!\[CDATA\[)))|(?:((?:\]\]>)))"#, action: 39, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"add|and|break|case|catch|class|const|continue|default|delete|do|dynamic|else|eq|extends|final|finally|for|for each|function|ge|get|gt|if|ifFrameLoaded|implements|import|in|include|interface|internal|label|le|lt|namespace|native|ne|new|not|on|onClipEvent|or|override|package|private|protected|public|return|set|static|super|switch|tellTarget|this|throw|try|typeof|use|var|void|while|with|null|undefined"#, action: 40, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"Array|Boolean|Color|Date|Function|int|Key|MovieClip|Math|Mouse|Null|Number|Object|Selection|Sound|String|uint|Vector|XML|XMLNode|XMLSocket"#, action: 41, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"call|escape|eval|fscommand|getProperty|getTimer|getURL|getVersion|gotoAndPlay|gotoAndStop|\#include|isFinite|isNaN|loadMovie|loadMovieNum|loadVariables|loadVariablesNum|maxscroll|newline|nextFrame|nextScene|parseFloat|parseInt|play|prevFrame|prevScene|print|printAsBitmap|printAsBitmapNum|printNum|random|removeMovieClip|scroll|setProperty|startDrag|stop|stopAllSounds|stopDrag|targetPath|toggleHighQuality|trace|unescape|unloadMovie|unloadMovieNum|updateAfterEvent"#, action: 42, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:true)|(?:false)))"#, action: 43, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:([\n]))"#, action: 44, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:([ \t\x0c]))+"#, action: 10, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:([']((?:([^\\']))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))))))))*[']))"#, action: 45, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:([']([\\][^\n]|[^\\'])*[^']?))"#, action: 46, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:([']([\\][^\n]|[^\\'])*[^']?))[']))"#, action: 47, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:(["]((?:([^\\"\n]))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))))))))*["]))"#, action: 48, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 49, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 50, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"/\*\*/"#, action: 51, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:/\*)))"#, action: 52, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?://)))"#, action: 53, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 54, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:([;,\.]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 55, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 56, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 57, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 58, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 59, kind: Kind::Normal },
        Rule { states: &[11], regex: r#"[^\n]"#, action: 59, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[^hwf\n\*]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 60, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"[hwf]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"\n"#, action: 61, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"(?:((?:\*/)))"#, action: 62, kind: Kind::Normal },
        Rule { states: &[12], regex: r#"\*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[^hwf\n]+"#, action: 11, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 63, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"[hwf]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[13], regex: r#"\n"#, action: 64, kind: Kind::Normal },
    ],
    eof: &[(0, 7), (1, 14), (2, 15), (3, 17), (4, 25), (5, 27), (6, 28), (7, 32), (8, 34), (9, 35), (10, 37), (11, 44), (12, 61), (13, 64)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::MARKUP_COMMENT => {
            state = COMMENT;
            l.start = 0;
        }
        t::MARKUP_DTD => {
            state = DTD;
            l.start = 0;
        }
        INTERNAL_ATTR_DOUBLE => {
            state = INATTR_DOUBLE;
            l.start = 0;
        }
        INTERNAL_ATTR_SINGLE => {
            state = INATTR_SINGLE;
            l.start = 0;
        }
        t::MARKUP_PROCESSING_INSTRUCTION => {
            state = PI;
            l.start = 0;
        }
        INTERNAL_INTAG => {
            state = INTAG;
            l.start = 0;
        }
        INTERNAL_INTAG_SCRIPT => {
            state = INTAG_SCRIPT;
            l.start = 0;
        }
        INTERNAL_ATTR_DOUBLE_QUOTE_SCRIPT => {
            state = INATTR_DOUBLE_SCRIPT;
            l.start = 0;
        }
        INTERNAL_ATTR_SINGLE_QUOTE_SCRIPT => {
            state = INATTR_SINGLE_SCRIPT;
            l.start = 0;
        }
        INTERNAL_IN_AS => {
            state = AS;
            l.start = 0;
        }
        INTERNAL_IN_AS_MLC => {
            state = AS_MLC;
            l.start = 0;
        }
        t::MARKUP_CDATA => {
            state = CDATA;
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
            l.start = l.marked - 4;
            l.state = COMMENT;
            false
        }
        1 => {
            l.add(t::MARKUP_CDATA_DELIMITER);
            l.start = l.marked;
            l.state = CDATA;
            false
        }
        2 => {
            l.start = l.marked - 2;
            l.state = DTD;
            false
        }
        3 => {
            l.start = l.marked - 2;
            l.state = PI;
            false
        }
        4 => {
            let mut count: i32 = l.length();
            let mut tag: String = l.text();
            l.add_range(l.start_read, l.start_read, t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - (count - 1)), (l.marked - 1), t::MARKUP_TAG_NAME);
            if (tag.ends_with(":Script") || tag == "<Script") {
                l.state = INTAG_SCRIPT;
            } else {
                l.state = INTAG;
            }
            false
        }
        5 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - (count - 2)), (l.marked - 1), t::MARKUP_TAG_NAME);
            l.state = INTAG;
            false
        }
        6 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            l.state = INTAG;
            false
        }
        7 => {
            l.add_null_token();
            true
        }
        8 => {
            l.add(t::IDENTIFIER);
            false
        }
        9 => {
            l.add(t::MARKUP_ENTITY_REFERENCE);
            false
        }
        10 => {
            l.add(t::WHITESPACE);
            false
        }
        11 => {
            false
        }
        12 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            l.add_hyperlink(temp, (l.marked - 1), t::MARKUP_COMMENT);
            l.start = l.marked;
            false
        }
        13 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 2), t::MARKUP_COMMENT);
            false
        }
        14 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_COMMENT);
            true
        }
        15 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_PROCESSING_INSTRUCTION);
            true
        }
        16 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::MARKUP_PROCESSING_INSTRUCTION);
            false
        }
        17 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_DTD);
            true
        }
        18 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::MARKUP_DTD);
            false
        }
        19 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE);
            false
        }
        20 => {
            l.add(t::OPERATOR);
            false
        }
        21 => {
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        22 => {
            l.state = YYINITIAL;
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        23 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE;
            false
        }
        24 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE;
            false
        }
        25 => {
            l.add_range(l.start, (l.start_read - 1), INTERNAL_INTAG);
            true
        }
        26 => {
            l.state = INTAG;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        27 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE);
            true
        }
        28 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE);
            true
        }
        29 => {
            l.state = AS;
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        30 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE_SCRIPT;
            false
        }
        31 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE_SCRIPT;
            false
        }
        32 => {
            l.add_range(l.start, (l.start_read - 1), INTERNAL_INTAG_SCRIPT);
            true
        }
        33 => {
            l.state = INTAG_SCRIPT;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        34 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE_QUOTE_SCRIPT);
            true
        }
        35 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE_QUOTE_SCRIPT);
            true
        }
        36 => {
            let mut temp: i32 = l.start_read;
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_CDATA);
            l.add_range(temp, (l.marked - 1), t::MARKUP_CDATA_DELIMITER);
            false
        }
        37 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_CDATA);
            true
        }
        38 => {
            let mut orig_start: i32 = l.start_read;
            let mut text: String = l.text();
            let mut tag_name_end: i32 = ((text.chars().count() as i32) - 2);
            while text.chars().nth(tag_name_end as usize).unwrap_or_default().is_whitespace() {
                tag_name_end -= 1;
            }
            let mut tag_name_len: i32 = (tag_name_end - 1);
            l.state = YYINITIAL;
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((orig_start + 2), (((orig_start + 2) + tag_name_len) - 1), t::MARKUP_TAG_NAME);
            if tag_name_end < ((text.chars().count() as i32) - 2) {
                l.add_range(((orig_start + tag_name_end) + 1), (l.marked - 2), t::WHITESPACE);
            }
            l.add_range((l.marked - 1), (l.marked - 1), t::MARKUP_TAG_DELIMITER);
            false
        }
        39 => {
            l.add(t::MARKUP_CDATA_DELIMITER);
            false
        }
        40 => {
            l.add(t::RESERVED_WORD);
            false
        }
        41 => {
            l.add(t::DATA_TYPE);
            false
        }
        42 => {
            l.add(t::FUNCTION);
            false
        }
        43 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        44 => {
            l.add_end(INTERNAL_IN_AS);
            true
        }
        45 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        46 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        47 => {
            l.add(t::ERROR_CHAR);
            false
        }
        48 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        49 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        50 => {
            l.add(t::ERROR_STRING_DOUBLE);
            false
        }
        51 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        52 => {
            l.start = l.marked - 2;
            l.state = AS_MLC;
            false
        }
        53 => {
            l.start = l.marked - 2;
            l.state = AS_EOL_COMMENT;
            false
        }
        54 => {
            l.add(t::SEPARATOR);
            false
        }
        55 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        56 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        57 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        58 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        59 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        60 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        61 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_end(INTERNAL_IN_AS_MLC);
            true
        }
        62 => {
            l.state = AS;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        63 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        64 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_end(INTERNAL_IN_AS);
            true
        }
        _ => true,
    }
}
