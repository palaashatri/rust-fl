//! Generated from `ClojureTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const EOL_COMMENT: i32 = 2;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"case|class|cond|condp|def|defmacro|defn|do|fn|for|if|if\-let|if\-not|instance\?|let|loop|monitor\-enter|monitor\-exit|new|quote|recur|set!|this|throw|try\-finally|var|when|when\-first|when\-let|when\-not"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\*warn\-on\-reflection\*|\*1|\*2|\*3|\*agent\*|\*allow\-unresolved\-args\*|\*assert\*|\*clojure\-version\*|\*command\-line\-args\*|\*compile\-files\*|\*compile\-path\*|\*e|\*err\*|\*file\*|\*flush\-on\-newline\*|\*fn\-loader\*|\*in\*|\*math\-context\*|\*ns\*|\*out\*|\*print\-dup\*|\*print\-length\*|\*print\-level\*|\*print\-meta\*|\*print\-readably\*|\*read\-eval\*|\*source\-path\*|\*unchecked\-math\*|\*use\-context\-classloader\*"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\*current\-namespace\*|\*in\*|\*out\*|\*print\-meta\*|\->|\.\.|agent|agent\-errors|agent\-of|aget|alter|and|any|appl|apply|array|aset|aset\-boolean|aset\-byte|aset\-double|aset\-float|aset\-int|aset\-long|aset\-short|assoc|binding|boolean|byte|char|clear\-agent\-errors|commute|comp|complement|concat|conj|cons|constantly|count|cycle|dec|defmethod|defmulti|delay|deref|dissoc|doseq|dotimes|doto|double|drop|drop\-while|ensure|eql\-ref\?|eql\?|eval|every|ffirst|filter|find|find\-var|first|float|fnseq|frest|gensym|get|hash\-map|identity|implement|import|in\-namespace|inc|int|into|into\-array|iterate|key|keys|lazy\-cons|list|list\*|load\-file|locking|long|make\-array|make\-proxy|map|mapcat|max|memfn|merge|meta|min|name|namespace|neg\?|newline|nil\?|not|not\-any|not\-every|nth|or|peek|pmap|pop|pos\?|print|prn|quot|range|read|reduce|ref|refer|rem|remove\-method|repeat|replicate|rest|reverse|rfirst|rrest|rseq|second|seq|set|short|sorted\-map|sorted\-map\-by|split\-at|split\-with|str|strcat|sym|sync|take|take\-while|time|unimport|unintern|unrefer|val|vals|vector|with\-meta|zero\?|zipmap"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\\\.)|(?:\\space)|(?:\\tab)|(?:\\newline)))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:nil)))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\('\|`\)))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\(\~@\|\~\)))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\#')[\.]*[ \t\n;\("]))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\#\^)|(?:\#\^\{)))[^s\t\n;"\}]*([ \t\n;"]|(?:\}))))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(;))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|<|(?:\*)|(?:>=)|%|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:>>>)))|(?:(=))))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:[1-9])(?:[0-9])*)|0))[lL]?))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:[0-9])|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[0-9])+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:[0-9])+(?:([fFdD]?))))|(?:[0-9])+((?:([fFdD]?))|(?:([eE][\+\-]?(?:[0-9])+(?:([fFdD]?))))))))|(?:((?:\.)(?:[0-9])+((?:([fFdD]?))|(?:([eE][\+\-]?(?:[0-9])+(?:([fFdD]?)))))))|(?:((?:[0-9])+(?:([eE][\+\-]?(?:[0-9])+(?:([fFdD]?))))))|((?:[0-9])+[fFdD])))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:[1-9])(?:[0-9])*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:[0-9])|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:[0-9])+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:[0-9])+(?:([fFdD]?))))|(?:[0-9])+((?:([fFdD]?))|(?:([eE][\+\-]?(?:[0-9])+(?:([fFdD]?))))))))|(?:((?:\.)(?:[0-9])+((?:([fFdD]?))|(?:([eE][\+\-]?(?:[0-9])+(?:([fFdD]?)))))))|(?:((?:[0-9])+(?:([eE][\+\-]?(?:[0-9])+(?:([fFdD]?))))))|((?:[0-9])+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']))+))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([:][a-zA-Z\?!\-\+\*/][a-zA-Z0-9\?!\-\+\*/]*))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([a-zA-Z0-9\?!\-\+\*\./<>_]*))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n\\"]+"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]?"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#""""#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 20, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 21, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\n]+"#, action: 19, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|[_]))|(?:[0-9])|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:[0-9]))))?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 19, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 23, kind: Kind::Normal },
    ],
    eof: &[(0, 3), (1, 21), (2, 23)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = STRING;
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
            l.add(t::VARIABLE);
            false
        }
        2 => {
            l.add(t::FUNCTION);
            false
        }
        3 => {
            l.add_null_token();
            true
        }
        4 => {
            l.add(t::WHITESPACE);
            false
        }
        5 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        6 => {
            l.start = l.marked - 1;
            l.state = STRING;
            false
        }
        7 => {
            l.add(t::DATA_TYPE);
            false
        }
        8 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        9 => {
            l.add(t::SEPARATOR);
            false
        }
        10 => {
            l.start = l.marked - 1;
            l.state = EOL_COMMENT;
            false
        }
        11 => {
            l.add(t::OPERATOR);
            false
        }
        12 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        13 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        14 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        15 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        16 => {
            l.add(t::PREPROCESSOR);
            false
        }
        17 => {
            l.add(t::IDENTIFIER);
            false
        }
        18 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        19 => {
            false
        }
        20 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        21 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        22 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        23 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
