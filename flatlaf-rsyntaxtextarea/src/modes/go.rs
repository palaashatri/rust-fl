//! Generated from `GoTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const MLC: i32 = 1;
const EOL_COMMENT: i32 = 2;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"break|case|chan|const|continue|default|defer|else|fallthrough|for|func|go|goto|if|import|interface|map|package|range|select|struct|switch|type|var"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"return"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"bool|string|int|int8|int16|int32|int64|uint|uint8|uint16|uint32|uint64|uintptr|byte|rune|float32|float64|complex64|complex128"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"append|cap|close|complex|copy|delete|imag|len|make|new|panic|print|println|real|recover"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"Compare|Contains|ContainsAny|ContainsRune|Count|EqualsFold|Fields|FieldsFunc|HasPrefix|HasSuffix|Index|IndexAny|IndexByte|IndexFunc|IndexRune|Join|LastIndex|LastIndexAny|LastIndexByte|LastIndexFunc|Map|Repeat|Replace|ReplaceAll|Split|SplitAfter|SplitAfterN|SplitN|Title|ToLower|ToLowerSpecial|ToTitle|ToTitleSpecial|ToUpper|ToUppserSpecial|Trim|TrimFunc|TrimLeft|TrimLeftFunc|TrimPrefix|TrimRight|TrimRightFunc|TrimSpace|TrimSuffix"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"((?:true)|(?:false)|(?:nil))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\n"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[A-Za-z])|[_]))((?:((?:[A-Za-z])|[_]))|(?:[0-9])|[\$])*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:[ \t\x0c])+"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([']((?:([\\]([abfnrtv'"\?\\0e])))|(?:((?:([\\](?:[0-7])))|(?:([\\](?:[0-7])(?:[0-7])))|(?:([\\][0-3](?:[0-7])(?:[0-7])))))|(?:([\\][xX](?:(?:[0-9])|[A-Fa-f])(?:(?:[0-9])|[A-Fa-f])))|(?:((?:\?\?=)|(?:\?\?\()|(?:\?\?\))|(?:\?\?/)|(?:\?\?')|(?:\?\?<)|(?:\?\?>)|(?:\?\?!)|(?:\?\?\-)))|(?:([^'\n\\])))))[']))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']((?:([\\]([abfnrtv'"\?\\0e])))|(?:((?:([\\](?:[0-7])))|(?:([\\](?:[0-7])(?:[0-7])))|(?:([\\][0-3](?:[0-7])(?:[0-7])))))|(?:([\\][xX](?:(?:[0-9])|[A-Fa-f])(?:(?:[0-9])|[A-Fa-f])))|(?:((?:\?\?=)|(?:\?\?\()|(?:\?\?\))|(?:\?\?/)|(?:\?\?')|(?:\?\?<)|(?:\?\?>)|(?:\?\?!)|(?:\?\?\-)))|(?:([^'\n\\])))))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^'\n]*))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(([']['])|(?:(['][^'\n]*))[']))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]((((((?:\?))*)((?:([\\]([abfnrtv'"\?\\0e])))|(?:((?:([\\](?:[0-7])))|(?:([\\](?:[0-7])(?:[0-7])))|(?:([\\][0-3](?:[0-7])(?:[0-7])))))|(?:([\\][xX](?:(?:[0-9])|[A-Fa-f])(?:(?:[0-9])|[A-Fa-f])))|(?:((?:\?\?=)|(?:\?\?\()|(?:\?\?\))|(?:\?\?/)|(?:\?\?')|(?:\?\?<)|(?:\?\?>)|(?:\?\?!)|(?:\?\?\-)))))|(?:(((?:\?)(((?:\?))*)[^=\(\)/'<>!\-\\\?"\n])|((?:\?)[=\(\)/'<>!\-])))|(?:([^"\n\\])))*)(((?:\?))*)["]))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\(|\)|\[|\]|\{|\}"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\?\?=)|(?:\?\?\()|(?:\?\?\))|(?:\?\?/)|(?:\?\?')|(?:\?\?<)|(?:\?\?>)|(?:\?\?!)|(?:\?\?\-)))|=|:=|\+|\-|\*|/|%|\~|<|<\-|>|<<|>>|==|\+=|\-=|\*=|/=|%=|\&=|\|=|\^=|>=|<=|!=|>>=|<<=|\^|\&|\&\&|\&\^|\&\^=|\.\.\.|\||\|\||\?|:|,|!|\+\+|\-\-|\.|,"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([1-9](?:[0-9])*))|(?:(0(?:[0-7])*))))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(0[xX](?:(?:[0-9])|[A-Fa-f])+))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((((?:[0-9])*[\.](?:[0-9])+)|((?:[0-9])+[\.](?:[0-9])*))(?:[eE][\+\-]?(?:[0-9])+)?))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:[0-9])+|(?:((((?:[0-9])*[\.](?:[0-9])+)|((?:[0-9])+[\.](?:[0-9])*))(?:[eE][\+\-]?(?:[0-9])+)?)))i))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:([1-9](?:[0-9])*))|(?:(0(?:[0-7])*))))|(?:(0[xX](?:(?:[0-9])|[A-Fa-f])+))|(?:((((?:[0-9])*[\.](?:[0-9])+)|((?:[0-9])+[\.](?:[0-9])*))(?:[eE][\+\-]?(?:[0-9])+)?)))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)))+))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\\"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)))+))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#";"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 22, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\*]+"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|[_]))|(?:[0-9])|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:[0-9]))))?))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 25, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(?:\*/))"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\*"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\n]+"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|[_]))|(?:[0-9])|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:[0-9]))))?))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 28, kind: Kind::Normal },
    ],
    eof: &[(0, 5), (1, 25), (2, 28)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        t::COMMENT_MULTILINE => {
            state = MLC;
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
            l.add(t::RESERVED_WORD_2);
            false
        }
        2 => {
            l.add(t::DATA_TYPE);
            false
        }
        3 => {
            l.add(t::FUNCTION);
            false
        }
        4 => {
            l.add(t::LITERAL_BOOLEAN);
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
            l.add(t::LITERAL_CHAR);
            false
        }
        9 => {
            l.add(t::ERROR_CHAR);
            false
        }
        10 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        11 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        12 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        13 => {
            l.add(t::ERROR_STRING_DOUBLE);
            false
        }
        14 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        15 => {
            l.start = l.marked - 2;
            l.state = EOL_COMMENT;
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
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        25 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        26 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        27 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        28 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
