//! Generated from `ActionScriptTokenMaker.flex` by `tools/convert_flex.py`.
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
        Rule { states: &[0], regex: r#"add|and|break|case|catch|class|const|continue|default|delete|do|dynamic|else|eq|extends|final|finally|for|for each|function|ge|get|gt|if|ifFrameLoaded|implements|import|in|include|interface|internal|label|le|lt|namespace|native|ne|new|not|on|onClipEvent|or|override|package|private|protected|public|return|set|static|super|switch|tellTarget|this|throw|try|typeof|use|var|void|while|with|null|undefined"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"Array|Boolean|Color|Date|Function|int|Key|MovieClip|Math|Mouse|Null|Number|Object|Selection|Sound|String|uint|Vector|XML|XMLNode|XMLSocket"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"call|escape|eval|fscommand|getProperty|getTimer|getURL|getVersion|gotoAndPlay|gotoAndStop|\#include|int|isFinite|isNaN|loadMovie|loadMovieNum|loadVariables|loadVariablesNum|maxscroll|newline|nextFrame|nextScene|Number|parseFloat|parseInt|play|prevFrame|prevScene|print|printAsBitmap|printAsBitmapNum|printNum|random|removeMovieClip|scroll|setProperty|startDrag|stop|stopAllSounds|stopDrag|String|targetPath|tellTarget|toggleHighQuality|trace|unescape|unloadMovie|unloadMovieNum|updateAfterEvent"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']((?:([^\\']))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))))))))*[']))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']([\\][^\n]|[^\\'])*[^']*))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([']([\\][^\n]|[^\\'])*[^']*))[']))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]((?:([^\\"\n]))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))))))))*["]))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"/\*\*/"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:/\*)))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?://)))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 22, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\*]+"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 25, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:((?:\*/)))"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\*"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\n]+"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 28, kind: Kind::Normal },
    ],
    eof: &[(0, 4), (1, 25), (2, 28)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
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
            l.add(t::LITERAL_CHAR);
            false
        }
        8 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        9 => {
            l.add(t::ERROR_CHAR);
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
            l.add(t::COMMENT_MULTILINE);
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
