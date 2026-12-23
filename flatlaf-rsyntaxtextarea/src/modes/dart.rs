//! Generated from `DartTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const JS_STRING: i32 = 1;
const JS_CHAR: i32 = 2;
const JS_MLC: i32 = 3;
const JS_EOL_COMMENT: i32 = 4;
const DART_MULTILINE_STRING_DOUBLE: i32 = 5;
const DART_MULTILINE_STRING_SINGLE: i32 = 6;
const INTERNAL_IN_JS_MLC: i32 = -8;
const INTERNAL_IN_JS_STRING_INVALID: i32 = -10;
const INTERNAL_IN_JS_STRING_VALID: i32 = -11;
const INTERNAL_IN_JS_CHAR_INVALID: i32 = -12;
const INTERNAL_IN_JS_CHAR_VALID: i32 = -13;
const LANG_INDEX_DEFAULT: i32 = 0;

#[derive(Default)]
pub(crate) struct Vars {
    pub valid_jsstring: bool,
    pub js_version: String,
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"abstract|assert|class|const|extends|factory|get|implements|import|interface|library|negate|new|null|operator|set|source|static|super|this|typedef|var|final|if|else|for|in|is|while|do|switch|case|default|in|try|catch|finally|break|continue|throw|assert"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"return"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"false|true"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"NaN"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"Infinity"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"bool|int|double|num|void"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"AssertionError|Clock|Collection|Comparable|Date|Dispatcher|Duration|Expect|FallThroughError|Function|HashMap|HashSet|Hashable|Isolate|Iterable|Iterator|LinkedHashMap|List|Map|Match|Math|Object|Pattern|Promise|Proxy|Queue|ReceivePort|RegExp|SendPort|Set|StopWatch|String|StringBuffer|Strings|TimeZone|TypeError|BadNumberFormatException|ClosureArgumentMismatchException|EmptyQueueException|Exception|ExpectException|IllegalAccessException|IllegalArgumentException|IllegalJSRegExpException|IndexOutOfRangeException|IntegerDivisionByZeroException|NoMoreElementsException|NoSuchMethodException|NotImplementedException|NullPointerException|ObjectNotClosureException|OutOfMemoryException|StackOverflowException|UnsupportedOperationException|WrongArgumentCountException"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[A-Za-z])|_|(?:\$)))(?:((?:((?:[A-Za-z])|_|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]+))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""""#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"'''"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[']"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"["]"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(@(?:[A-Za-z])(?:((?:[A-Za-z])|(?:(0|(?:[1-9])))))*))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"/\*\*/"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\#library|\#import|\#source|\#resource"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]\]]))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 22, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^"\\\n]*"#, action: 23, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\\[^\n]?"#, action: 23, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"""""#, action: 24, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"""#, action: 23, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 25, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^'\\\n]*"#, action: 23, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\\[^\n]?"#, action: 23, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"'''"#, action: 26, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"'"#, action: 23, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\n"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n\\"]+"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\x"#, action: 28, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\u"#, action: 28, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\"#, action: 29, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 30, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 31, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\\']+"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\x(?:((?:(0|(?:[1-9])))|[A-Fa-f])){2}"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\x"#, action: 28, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\u(?:((?:(0|(?:[1-9])))|[A-Fa-f])){4}"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\u"#, action: 28, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\[^\n]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\"#, action: 32, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"'"#, action: 33, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 34, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^hwf\n\*]+"#, action: 23, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|(?:(0|(?:[1-9])))))|_|[\-\.\~]))|[%]))*))(?:([/\$]|(?:((?:[A-Za-z])|(?:(0|(?:[1-9]))))))))?))"#, action: 35, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[hwf]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(?:\*/))"#, action: 36, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\*"#, action: 23, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 37, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^hwf\n]+"#, action: 23, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|(?:(0|(?:[1-9])))))|_|[\-\.\~]))|[%]))*))(?:([/\$]|(?:((?:[A-Za-z])|(?:(0|(?:[1-9]))))))))?))"#, action: 38, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[hwf]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 39, kind: Kind::Normal },
    ],
    eof: &[(0, 5), (1, 31), (2, 34), (3, 37), (4, 39), (5, 25), (6, 27)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    v.valid_jsstring = true;
    let mut language_index: i32 = LANG_INDEX_DEFAULT;
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = DART_MULTILINE_STRING_DOUBLE;
        }
        t::LITERAL_CHAR => {
            state = DART_MULTILINE_STRING_SINGLE;
        }
        INTERNAL_IN_JS_MLC => {
            state = JS_MLC;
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
            l.add(t::RESERVED_WORD);
            false
        }
        1 => {
            l.add(t::RESERVED_WORD_2);
            false
        }
        2 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        3 => {
            l.add(t::DATA_TYPE);
            false
        }
        4 => {
            l.add(t::FUNCTION);
            false
        }
        5 => {
            l.add_null_token();
            true
        }
        6 => {
            l.add(t::IDENTIFIER);
            false
        }
        7 => {
            l.add(t::WHITESPACE);
            false
        }
        8 => {
            l.start = l.marked - 3;
            l.state = DART_MULTILINE_STRING_DOUBLE;
            false
        }
        9 => {
            l.start = l.marked - 3;
            l.state = DART_MULTILINE_STRING_SINGLE;
            false
        }
        10 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_CHAR;
            false
        }
        11 => {
            l.start = l.marked - 1;
            v.valid_jsstring = true;
            l.state = JS_STRING;
            false
        }
        12 => {
            l.add(t::ANNOTATION);
            false
        }
        13 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        14 => {
            l.start = l.marked - 2;
            l.state = JS_MLC;
            false
        }
        15 => {
            l.start = l.marked - 2;
            l.state = JS_EOL_COMMENT;
            false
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
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        23 => {
            false
        }
        24 => {
            l.add_range(l.start, (l.start_read + 2), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.state = YYINITIAL;
            false
        }
        25 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        26 => {
            l.add_range(l.start, (l.start_read + 2), t::LITERAL_CHAR);
            l.state = YYINITIAL;
            false
        }
        27 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            true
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
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        36 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        37 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_end(INTERNAL_IN_JS_MLC);
            true
        }
        38 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        39 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}

/// Public type for an internal one.
pub(crate) fn standard_type(token_type: i32) -> i32 {
    match token_type {
        INTERNAL_IN_JS_MLC => t::COMMENT_MULTILINE,
        INTERNAL_IN_JS_STRING_INVALID | INTERNAL_IN_JS_STRING_VALID | INTERNAL_IN_JS_CHAR_INVALID | INTERNAL_IN_JS_CHAR_VALID => t::LITERAL_STRING_DOUBLE_QUOTE,
        _ => token_type,
    }
}
