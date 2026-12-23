//! Generated from `SQLTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const CHAR: i32 = 2;
const MLC: i32 = 3;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?i:ADD)|(?i:ALL)|(?i:ALTER)|(?i:AND)|(?i:ANY)|(?i:AS)|(?i:ASC)|(?i:AUTOINCREMENT)|(?i:AVA)|(?i:BETWEEN)|(?i:BINARY)|(?i:BIT)|(?i:BOOLEAN)|(?i:BY)|(?i:BYTE)|(?i:CASE)|(?i:CHAR)|(?i:CHARACTER)|(?i:COLUMN)|(?i:CONSTRAINT)|(?i:COUNT)|(?i:COUNTER)|(?i:CREATE)|(?i:CURRENCY)|(?i:DATABASE)|(?i:DATE)|(?i:DATETIME)|(?i:DELETE)|(?i:DESC)|(?i:DISALLOW)|(?i:DISTINCT)|(?i:DISTINCTROW)|(?i:DOUBLE)|(?i:DROP)|(?i:END)|(?i:ELSE)|(?i:EXISTS)|(?i:FLOAT)|(?i:FLOAT4)|(?i:FLOAT8)|(?i:FOREIGN)|(?i:FROM)|(?i:GENERAL)|(?i:GROUP)|(?i:GUID)|(?i:HAVING)|(?i:INNER)|(?i:INSERT)|(?i:IGNORE)|(?i:IMP)|(?i:IN)|(?i:INDEX)|(?i:INT)|(?i:INTEGER)|(?i:INTEGER1)|(?i:INTEGER2)|(?i:INTEGER4)|(?i:INTO)|(?i:IS)|(?i:JOIN)|(?i:KEY)|(?i:LEFT)|(?i:LEVEL)|(?i:LIKE)|(?i:LOGICAL)|(?i:LONG)|(?i:LONGBINARY)|(?i:LONGTEXT)|(?i:MATCHED)|(?i:MAX)|(?i:MEMO)|(?i:MERGE)|(?i:MIN)|(?i:MOD)|(?i:MONEY)|(?i:NOT)|(?i:NULL)|(?i:NUMBER)|(?i:NUMERIC)|(?i:OLEOBJECT)|(?i:ON)|(?i:OPTION)|(?i:OR)|(?i:ORDER)|(?i:OUTER)|(?i:OWNERACCESS)|(?i:PARAMETERS)|(?i:PASSWORD)|(?i:PERCENT)|(?i:PIVOT)|(?i:PRIMARY)|(?i:REAL)|(?i:REFERENCES)|(?i:RIGHT)|(?i:SELECT)|(?i:SET)|(?i:SHORT)|(?i:SINGLE)|(?i:SMALLINT)|(?i:SOME)|(?i:STDEV)|(?i:STDEVP)|(?i:STRING)|(?i:SUM)|(?i:TABLE)|(?i:TABLEID)|(?i:TEXT)|(?i:THEN)|(?i:TIME)|(?i:TIMESTAMP)|(?i:TOP)|(?i:TRANSFORM)|(?i:TYPE)|(?i:UNION)|(?i:UNIQUE)|(?i:UPDATE)|(?i:USER)|(?i:USING)|(?i:VALUE)|(?i:VALUES)|(?i:VAR)|(?i:VARBINARY)|(?i:VARCHAR)|(?i:VARP)|(?i:WHEN)|(?i:WHERE)|(?i:WITH)|(?i:YESNO)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AVG)|(?i:COUNT)|(?i:MIN)|(?i:MAX)|(?i:SUM)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CURRENT_DATE)|(?i:CURRENT_TIME)|(?i:CURRENT_TIMESTAMP)|(?i:CURRENT_USER)|(?i:SESSION_USER)|(?i:SYSTEM_USER)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:BIT_LENGTH)|(?i:CHAR_LENGTH)|(?i:EXTRACT)|(?i:OCTET_LENGTH)|(?i:POSITION)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CONCATENATE)|(?i:CONVERT)|(?i:LOWER)|(?i:SUBSTRING)|(?i:TRANSLATE)|(?i:TRIM)|(?i:UPPER)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:([A-Za-z]))))(?:((?:((?:([A-Za-z]))))|(?:([0-9]))|[_]))*))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#";"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([:](?:((?:((?:([A-Za-z]))))(?:((?:((?:([A-Za-z]))))|(?:([0-9]))|[_]))*))))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?i:\-\-)))[^\n]*))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?i:/\*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t]+))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?i:>=)|(?i:<=)|(?i:<>)|>|<|=|(?i:\+)|(?i:\-)|(?i:\*)|/))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([0-9]))+))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:([0-9]))+[\.](?:([0-9]))*)|([\.](?:([0-9]))*)))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:([0-9]))+[eE][\+\-]?(?:([0-9]))+)|((?:([0-9]))+[\.](?:([0-9]))*[eE][\+\-]?[0-9]+)|([\.][0-9]*[eE][\+\-]?[0-9]+)))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"'"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:\[)[^\]]*(?i:\])"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:\[)[^\]]*"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 3, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n"]+"#, action: 15, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 16, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?i:"")"#, action: 15, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 17, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n']+"#, action: 15, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 18, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?i:'')"#, action: 15, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"'"#, action: 19, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n\*]+"#, action: 15, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 20, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(?i:\*/))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\*"#, action: 15, kind: Kind::Normal },
    ],
    eof: &[(0, 2), (1, 16), (2, 18), (3, 20)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = STRING;
            l.start = 0;
        }
        t::LITERAL_CHAR => {
            state = CHAR;
            l.start = 0;
        }
        t::COMMENT_MULTILINE => {
            state = MLC;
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
            l.add_null_token();
            true
        }
        3 => {
            l.add(t::IDENTIFIER);
            false
        }
        4 => {
            l.add(t::COMMENT_EOL);
            false
        }
        5 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        6 => {
            l.add(t::WHITESPACE);
            false
        }
        7 => {
            l.add(t::OPERATOR);
            false
        }
        8 => {
            l.add(t::SEPARATOR);
            false
        }
        9 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        10 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        11 => {
            l.start = l.marked - 1;
            l.state = STRING;
            false
        }
        12 => {
            l.start = l.marked - 1;
            l.state = CHAR;
            false
        }
        13 => {
            l.add(t::PREPROCESSOR);
            false
        }
        14 => {
            l.add(t::ERROR_IDENTIFIER);
            l.add_null_token();
            true
        }
        15 => {
            false
        }
        16 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        17 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        18 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            true
        }
        19 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            false
        }
        20 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        21 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        _ => true,
    }
}
