//! Generated from `Assembler6502TokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const EOL_COMMENT: i32 = 2;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?i:ADC)|(?i:AND)|(?i:ASL)|(?i:BCC)|(?i:BCS)|(?i:BEQ)|(?i:BIT)|(?i:BMI)|(?i:BNE)|(?i:BPL)|(?i:BRK)|(?i:BVC)|(?i:BVS)|(?i:CLC)|(?i:CLD)|(?i:CLI)|(?i:CLV)|(?i:CMP)|(?i:CPX)|(?i:CPY)|(?i:DEC)|(?i:DEX)|(?i:DEY)|(?i:EOR)|(?i:INC)|(?i:INX)|(?i:INY)|(?i:JMP)|(?i:JSR)|(?i:LDA)|(?i:LDX)|(?i:LDY)|(?i:LSR)|(?i:NOP)|(?i:ORA)|(?i:PHA)|(?i:PHP)|(?i:PLA)|(?i:PLP)|(?i:ROL)|(?i:ROR)|(?i:RTI)|(?i:RTS)|(?i:SBC)|(?i:SEC)|(?i:SED)|(?i:SEI)|(?i:STA)|(?i:STX)|(?i:STY)|(?i:TAX)|(?i:TAY)|(?i:TSX)|(?i:TXA)|(?i:TXS)|(?i:TYA)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DB)|(?i:DW)|(?i:DD)|(?i:DF)|(?i:DQ)|(?i:DT)|(?i:RESB)|(?i:RESW)|(?i:RESD)|(?i:RESQ)|(?i:REST)|(?i:EQU)|(?i:TEXTEQU)|(?i:TIMES)|(?i:DUP)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LR)|(?i:ANC)|(?i:ARR)|(?i:AXS)|(?i:DCP)|(?i:ISC)|(?i:LAS)|(?i:LAX)|(?i:RLA)|(?i:RRA)|(?i:SAX)|(?i:SLO)|(?i:SRE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"@(?:((?:([A-Za-z]))|_))+|((?i:\#)([^ \t]+|(?:((?:(["][^"]*))["]))|(?:(["][^"]*))))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(['][^']*))[']))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^']*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["][^"]*))["]))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["][^"]*))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:([A-Za-z]))|_))|(?:([0-9])))+[:]))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"%(?:((?:([A-Za-z]))|_))((?:((?:([A-Za-z]))|_))|(?:([0-9])))*"#, action: 0, kind: Kind::LineStart },
        Rule { states: &[0], regex: r#"(?:([;]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?i:\+)|(?i:\-)|(?i:\~)|(?i:\.BITNOT)|(?i:\.LOBYTE)|(?i:\.HIBYTE)|(?i:\^)|(?i:\.BANKBYTE)|(?i:\*)|/|(?i:\.MOD)|(?i:\&)|(?i:\.BITAND)|(?i:\.BITXOR)|(?i:<<)|(?i:\.SHL)|(?i:>>)|(?i:\.SHR)|(?i:\|)|(?i:\.BITOR)|=|(?i:<>)|<|>|(?i:<=)|(?i:>=)|(?i:\&\&)|(?i:\.AND)|(?i:\.XOR)|(?i:\|\|)|(?i:\.OR)|!|(?i:\.NOT)))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:\.)(?:(((?:((?:([A-Za-z]))|_))|(?:([0-9])))[^ \t\x0c\n,\.\+\-\*/%\[\]]+))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:([0-9]))+))|(?:((?i:\$)[0-9A-Fa-f]+|[0-9A-Fa-f]+(?i:h)))|(?:(%[0-1]+))))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:([A-Za-z]))|_))|(?:([0-9])))[^ \t\x0c\n,\.\+\-\*/%\[\]]+))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 12, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\n]+"#, action: 13, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?i:://)|(?i:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:([0-9]))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:([0-9])))))?))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 15, kind: Kind::Normal },
    ],
    eof: &[(0, 2), (2, 15)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        _ => {
            state = YYINITIAL;
        }
    }
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::FUNCTION);
            false
        }
        1 => {
            l.add(t::PREPROCESSOR);
            false
        }
        2 => {
            l.add_null_token();
            true
        }
        3 => {
            l.add(t::WHITESPACE);
            false
        }
        4 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        5 => {
            l.add(t::ERROR_CHAR);
            false
        }
        6 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        7 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        8 => {
            l.start = l.marked - 1;
            l.state = EOL_COMMENT;
            false
        }
        9 => {
            l.add(t::OPERATOR);
            false
        }
        10 => {
            l.add(t::VARIABLE);
            false
        }
        11 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        12 => {
            l.add(t::IDENTIFIER);
            false
        }
        13 => {
            false
        }
        14 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        15 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
