//! Generated from `FortranTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const CHAR: i32 = 2;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?i:INCLUDE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:PROGRAM)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:MODULE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:SUBROUTINE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:FUNCTION)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CONTAINS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:USE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CALL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:RETURN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:IMPLICIT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:EXPLICIT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:NONE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DATA)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:PARAMETER)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ALLOCATE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ALLOCATABLE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ALLOCATED)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DEALLOCATE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:INTEGER)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:REAL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DOUBLE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:PRECISION)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:COMPLEX)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LOGICAL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CHARACTER)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DIMENSION)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:KIND)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CASE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:SELECT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DEFAULT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CONTINUE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CYCLE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DO)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:WHILE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ELSE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:IF)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ELSEIF)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:THEN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ELSEWHERE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:END)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ENDIF)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ENDDO)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:FORALL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:WHERE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:EXIT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:GOTO)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:PAUSE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:STOP)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:BACKSPACE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CLOSE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ENDFILE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:INQUIRE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:OPEN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:PRINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:READ)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:REWIND)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:WRITE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:FORMAT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AIMAG)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AMAX0)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AMIN0)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ANINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CEILING)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CMPLX)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CONJG)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DBLE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DCMPLX)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DFLOAT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DIM)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DPROD)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:FLOAT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:FLOOR)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:IFIX)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:IMAG)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:INT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LOGICAL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:MODULO)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:NINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:REAL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:SIGN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:SNGL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:TRANSFER)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ZEXT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ABS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ACOS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AIMAG)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ALOG)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ALOG10)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AMAX0)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AMAX1)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AMIN0)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AMIN1)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AMOD)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ANINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ASIN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ATAN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ATAN2)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CABS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CCOS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CHAR)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CLOG)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CMPLX)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CONJG)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:COS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:COSH)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CSIN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:CSQRT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DABS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DACOS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DASIN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DATAN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DATAN2)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DBLE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DCOS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DCOSH)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DDIM)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DEXP)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DIM)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DLOG)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DLOG10)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DMAX1)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DMIN1)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DMOD)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DNINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DPROD)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DREAL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DSIGN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DSIN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DSINH)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DSQRT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DTAN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DTANH)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:EXP)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:FLOAT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:IABS)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ICHAR)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:IDIM)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:IDINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:IDNINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:IFIX)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:INDEX)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:INT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:ISIGN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LEN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LGE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LGT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LLE)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LLT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LOG)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:LOG10)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:MAX)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:MAX0)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:MAX1)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:MIN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:MIN0)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:MIN1)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:MOD)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:NINT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:REAL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:SIGN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:SIN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:SINH)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:SNGL)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:SQRT)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:TAN)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:TANH)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:('))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:("))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([C\*]))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(D))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(!))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(<|>|(?i:<=)|(?i:>=)|(?i:\&)|(?i:/=)|(?i:==)))|(?:(\.(lt|gt|eq|ne|le|ge|and|or)\.))))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\.(true|false)\.))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([A-Za-z0-9_\$]+))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 10, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^'\n]*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"'"#, action: 12, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 13, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^"\n]*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 14, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 15, kind: Kind::Normal },
    ],
    eof: &[(0, 1), (1, 15), (2, 13)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = STRING;
            l.start = 0;
        }
        t::LITERAL_CHAR => {
            state = CHAR;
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
            l.add_null_token();
            true
        }
        2 => {
            l.add(t::WHITESPACE);
            false
        }
        3 => {
            l.start = l.marked - 1;
            l.state = CHAR;
            false
        }
        4 => {
            l.start = l.marked - 1;
            l.state = STRING;
            false
        }
        5 => {
            if l.start_read == 0 {
                l.add_range(l.start_read, l.end_read, t::COMMENT_EOL);
                l.add_null_token();
                return true;
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        6 => {
            if l.start_read == 0 {
                l.add_range(l.start_read, l.end_read, t::COMMENT_DOCUMENTATION);
                l.add_null_token();
                return true;
            } else {
                l.add(t::IDENTIFIER);
            }
            false
        }
        7 => {
            l.add_range(l.start_read, l.end_read, t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        8 => {
            l.add(t::OPERATOR);
            false
        }
        9 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        10 => {
            l.add(t::IDENTIFIER);
            false
        }
        11 => {
            false
        }
        12 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            false
        }
        13 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            true
        }
        14 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        15 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        _ => true,
    }
}
