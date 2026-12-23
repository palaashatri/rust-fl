//! Generated from `AssemblerX86TokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?i:\.186)|(?i:\.286)|(?i:\.286P)|(?i:\.287)|(?i:\.386)|(?i:\.386P)|(?i:\.387)|(?i:\.486)|(?i:\.486P)|(?i:\.586)|(?i:\.586P)|(?i:\.686)|(?i:\.686P)|(?i:\.8086)|(?i:\.8087)|(?i:\.ALPHA)|(?i:\.BREAK)|(?i:\.BSS)|(?i:\.CODE)|(?i:\.CONST)|(?i:\.CONTINUE)|(?i:\.CREF)|(?i:\.DATA)|(?i:\.DATA\?)|(?i:\.DOSSEG)|(?i:\.ELSE)|(?i:\.ELSEIF)|(?i:\.ENDIF)|(?i:\.ENDW)|(?i:\.ERR)|(?i:\.ERR1)|(?i:\.ERR2)|(?i:\.ERRB)|(?i:\.ERRDEF)|(?i:\.ERRDIF)|(?i:\.ERRDIFI)|(?i:\.ERRE)|(?i:\.ERRIDN)|(?i:\.ERRIDNI)|(?i:\.ERRNB)|(?i:\.ERRNDEF)|(?i:\.ERRNZ)|(?i:\.EXIT)|(?i:\.FARDATA)|(?i:\.FARDATA\?)|(?i:\.IF)|(?i:\.K3D)|(?i:\.LALL)|(?i:\.LFCOND)|(?i:\.LIST)|(?i:\.LISTALL)|(?i:\.LISTIF)|(?i:\.LISTMACRO)|(?i:\.LISTMACROALL)|(?i:\.MMX)|(?i:\.MODEL)|(?i:\.MSFLOAT)|(?i:\.NO87)|(?i:\.NOCREF)|(?i:\.NOLIST)|(?i:\.NOLISTIF)|(?i:\.NOLISTMACRO)|(?i:\.RADIX)|(?i:\.REPEAT)|(?i:\.SALL)|(?i:\.SEQ)|(?i:\.SFCOND)|(?i:\.STACK)|(?i:\.STARTUP)|(?i:\.TEXT)|(?i:\.TFCOND)|(?i:\.UNTIL)|(?i:\.UNTILCXZ)|(?i:\.WHILE)|(?i:\.XALL)|(?i:\.XCREF)|(?i:\.XLIST)|(?i:\.XMM)|(?i:__FILE__)|(?i:__LINE__)|(?i:A16)|(?i:A32)|(?i:ADDR)|(?i:ALIGN)|(?i:ALIGNB)|(?i:ASSUME)|(?i:BITS)|(?i:CARRY\?)|(?i:CATSTR)|(?i:CODESEG)|(?i:COMM)|(?i:COMMENT)|(?i:COMMON)|(?i:DATASEG)|(?i:DOSSEG)|(?i:ECHO)|(?i:ELSE)|(?i:ELSEIF)|(?i:ELSEIF1)|(?i:ELSEIF2)|(?i:ELSEIFB)|(?i:ELSEIFDEF)|(?i:ELSEIFE)|(?i:ELSEIFIDN)|(?i:ELSEIFNB)|(?i:ELSEIFNDEF)|(?i:END)|(?i:ENDIF)|(?i:ENDM)|(?i:ENDP)|(?i:ENDS)|(?i:ENDSTRUC)|(?i:EVEN)|(?i:EXITM)|(?i:EXPORT)|(?i:EXTERN)|(?i:EXTERNDEF)|(?i:EXTRN)|(?i:FAR)|(?i:FOR)|(?i:FORC)|(?i:GLOBAL)|(?i:GOTO)|(?i:GROUP)|(?i:HIGH)|(?i:HIGHWORD)|(?i:IEND)|(?i:IF)|(?i:IF1)|(?i:IF2)|(?i:IFB)|(?i:IFDEF)|(?i:IFDIF)|(?i:IFDIFI)|(?i:IFE)|(?i:IFIDN)|(?i:IFIDNI)|(?i:IFNB)|(?i:IFNDEF)|(?i:IMPORT)|(?i:INCBIN)|(?i:INCLUDE)|(?i:INCLUDELIB)|(?i:INSTR)|(?i:INVOKE)|(?i:IRP)|(?i:IRPC)|(?i:ISTRUC)|(?i:LABEL)|(?i:LENGTH)|(?i:LENGTHOF)|(?i:LOCAL)|(?i:LOW)|(?i:LOWWORD)|(?i:LROFFSET)|(?i:MACRO)|(?i:NAME)|(?i:NEAR)|(?i:NOSPLIT)|(?i:O16)|(?i:O32)|(?i:OFFSET)|(?i:OPATTR)|(?i:OPTION)|(?i:ORG)|(?i:OVERFLOW\?)|(?i:PAGE)|(?i:PARITY\?)|(?i:POPCONTEXT)|(?i:PRIVATE)|(?i:PROC)|(?i:PROTO)|(?i:PTR)|(?i:PUBLIC)|(?i:PURGE)|(?i:PUSHCONTEXT)|(?i:RECORD)|(?i:REPEAT)|(?i:REPT)|(?i:SECTION)|(?i:SEG)|(?i:SEGMENT)|(?i:SHORT)|(?i:SIGN\?)|(?i:SIZE)|(?i:SIZEOF)|(?i:SIZESTR)|(?i:STACK)|(?i:STRUC)|(?i:STRUCT)|(?i:SUBSTR)|(?i:SUBTITLE)|(?i:SUBTTL)|(?i:THIS)|(?i:TITLE)|(?i:TYPE)|(?i:TYPEDEF)|(?i:UNION)|(?i:USE16)|(?i:USE32)|(?i:USES)|(?i:WHILE)|(?i:WRT)|(?i:ZERO\?)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:DB)|(?i:DW)|(?i:DD)|(?i:DF)|(?i:DQ)|(?i:DT)|(?i:RESB)|(?i:RESW)|(?i:RESD)|(?i:RESQ)|(?i:REST)|(?i:EQU)|(?i:TEXTEQU)|(?i:TIMES)|(?i:DUP)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:BYTE)|(?i:WORD)|(?i:DWORD)|(?i:FWORD)|(?i:QWORD)|(?i:TBYTE)|(?i:SBYTE)|(?i:TWORD)|(?i:SWORD)|(?i:SDWORD)|(?i:REAL4)|(?i:REAL8)|(?i:REAL10)"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AL)|(?i:BL)|(?i:CL)|(?i:DL)|(?i:AH)|(?i:BH)|(?i:CH)|(?i:DH)|(?i:AX)|(?i:BX)|(?i:CX)|(?i:DX)|(?i:SI)|(?i:DI)|(?i:SP)|(?i:BP)|(?i:EAX)|(?i:EBX)|(?i:ECX)|(?i:EDX)|(?i:ESI)|(?i:EDI)|(?i:ESP)|(?i:EBP)|(?i:CS)|(?i:DS)|(?i:SS)|(?i:ES)|(?i:FS)|(?i:GS)|(?i:ST)|(?i:ST0)|(?i:ST1)|(?i:ST2)|(?i:ST3)|(?i:ST4)|(?i:ST5)|(?i:ST6)|(?i:ST7)|(?i:MM0)|(?i:MM1)|(?i:MM2)|(?i:MM3)|(?i:MM4)|(?i:MM5)|(?i:MM6)|(?i:MM7)|(?i:XMM0)|(?i:XMM1)|(?i:XMM2)|(?i:XMM3)|(?i:XMM4)|(?i:XMM5)|(?i:XMM6)|(?i:XMM7)|(?i:CR0)|(?i:CR2)|(?i:CR3)|(?i:CR4)|(?i:DR0)|(?i:DR1)|(?i:DR2)|(?i:DR3)|(?i:DR4)|(?i:DR5)|(?i:DR6)|(?i:DR7)|(?i:TR3)|(?i:TR4)|(?i:TR5)|(?i:TR6)|(?i:TR7)"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AAA)|(?i:AAD)|(?i:AAM)|(?i:AAS)|(?i:ADC)|(?i:ADD)|(?i:ADDPS)|(?i:ADDSS)|(?i:AND)|(?i:ANDNPS)|(?i:ANDPS)|(?i:ARPL)|(?i:BOUND)|(?i:BSF)|(?i:BSR)|(?i:BSWAP)|(?i:BT)|(?i:BTC)|(?i:BTR)|(?i:BTS)|(?i:CALL)|(?i:CBW)|(?i:CDQ)|(?i:CLC)|(?i:CLD)|(?i:CLI)|(?i:CLTS)|(?i:CMC)|(?i:CMOVA)|(?i:CMOVAE)|(?i:CMOVB)|(?i:CMOVBE)|(?i:CMOVC)|(?i:CMOVE)|(?i:CMOVG)|(?i:CMOVGE)|(?i:CMOVL)|(?i:CMOVLE)|(?i:CMOVNA)|(?i:CMOVNAE)|(?i:CMOVNB)|(?i:CMOVNBE)|(?i:CMOVNC)|(?i:CMOVNE)|(?i:CMOVNG)|(?i:CMOVNGE)|(?i:CMOVNL)|(?i:CMOVNLE)|(?i:CMOVNO)|(?i:CMOVNP)|(?i:CMOVNS)|(?i:CMOVNZ)|(?i:CMOVO)|(?i:CMOVP)|(?i:CMOVPE)|(?i:CMOVPO)|(?i:CMOVS)|(?i:CMOVZ)|(?i:CMP)|(?i:CMPPS)|(?i:CMPS)|(?i:CMPSB)|(?i:CMPSD)|(?i:CMPSS)|(?i:CMPSW)|(?i:CMPXCHG)|(?i:CMPXCHGB)|(?i:COMISS)|(?i:CPUID)|(?i:CWD)|(?i:CWDE)|(?i:CVTPI2PS)|(?i:CVTPS2PI)|(?i:CVTSI2SS)|(?i:CVTSS2SI)|(?i:CVTTPS2PI)|(?i:CVTTSS2SI)|(?i:DAA)|(?i:DAS)|(?i:DEC)|(?i:DIV)|(?i:DIVPS)|(?i:DIVSS)|(?i:EMMS)|(?i:ENTER)|(?i:F2XM1)|(?i:FABS)|(?i:FADD)|(?i:FADDP)|(?i:FBLD)|(?i:FBSTP)|(?i:FCHS)|(?i:FCLEX)|(?i:FCMOVB)|(?i:FCMOVBE)|(?i:FCMOVE)|(?i:FCMOVNB)|(?i:FCMOVNBE)|(?i:FCMOVNE)|(?i:FCMOVNU)|(?i:FCMOVU)|(?i:FCOM)|(?i:FCOMI)|(?i:FCOMIP)|(?i:FCOMP)|(?i:FCOMPP)|(?i:FCOS)|(?i:FDECSTP)|(?i:FDIV)|(?i:FDIVP)|(?i:FDIVR)|(?i:FDIVRP)|(?i:FFREE)|(?i:FIADD)|(?i:FICOM)|(?i:FICOMP)|(?i:FIDIV)|(?i:FIDIVR)|(?i:FILD)|(?i:FIMUL)|(?i:FINCSTP)|(?i:FINIT)|(?i:FIST)|(?i:FISTP)|(?i:FISUB)|(?i:FISUBR)|(?i:FLD1)|(?i:FLDCW)|(?i:FLDENV)|(?i:FLDL2E)|(?i:FLDL2T)|(?i:FLDLG2)|(?i:FLDLN2)|(?i:FLDPI)|(?i:FLDZ)|(?i:FMUL)|(?i:FMULP)|(?i:FNCLEX)|(?i:FNINIT)|(?i:FNOP)|(?i:FNSAVE)|(?i:FNSTCW)|(?i:FNSTENV)|(?i:FNSTSW)|(?i:FPATAN)|(?i:FPREM)|(?i:FPREMI)|(?i:FPTAN)|(?i:FRNDINT)|(?i:FRSTOR)|(?i:FSAVE)|(?i:FSCALE)|(?i:FSIN)|(?i:FSINCOS)|(?i:FSQRT)|(?i:FST)|(?i:FSTCW)|(?i:FSTENV)|(?i:FSTP)|(?i:FSTSW)|(?i:FSUB)|(?i:FSUBP)|(?i:FSUBR)|(?i:FSUBRP)|(?i:FTST)|(?i:FUCOM)|(?i:FUCOMI)|(?i:FUCOMIP)|(?i:FUCOMP)|(?i:FUCOMPP)|(?i:FWAIT)|(?i:FXAM)|(?i:FXCH)|(?i:FXRSTOR)|(?i:FXSAVE)|(?i:FXTRACT)|(?i:FYL2X)|(?i:FYL2XP1)|(?i:HLT)|(?i:IDIV)|(?i:IMUL)|(?i:IN)|(?i:INC)|(?i:INS)|(?i:INSB)|(?i:INSD)|(?i:INSW)|(?i:INT)|(?i:INTO)|(?i:INVD)|(?i:INVLPG)|(?i:IRET)|(?i:JA)|(?i:JAE)|(?i:JB)|(?i:JBE)|(?i:JC)|(?i:JCXZ)|(?i:JE)|(?i:JECXZ)|(?i:JG)|(?i:JGE)|(?i:JL)|(?i:JLE)|(?i:JMP)|(?i:JNA)|(?i:JNAE)|(?i:JNB)|(?i:JNBE)|(?i:JNC)|(?i:JNE)|(?i:JNG)|(?i:JNGE)|(?i:JNL)|(?i:JNLE)|(?i:JNO)|(?i:JNP)|(?i:JNS)|(?i:JNZ)|(?i:JO)|(?i:JP)|(?i:JPE)|(?i:JPO)|(?i:JS)|(?i:JZ)|(?i:LAHF)|(?i:LAR)|(?i:LDMXCSR)|(?i:LDS)|(?i:LEA)|(?i:LEAVE)|(?i:LES)|(?i:LFS)|(?i:LGDT)|(?i:LGS)|(?i:LIDT)|(?i:LLDT)|(?i:LMSW)|(?i:LOCK)|(?i:LODS)|(?i:LODSB)|(?i:LODSD)|(?i:LODSW)|(?i:LOOP)|(?i:LOOPE)|(?i:LOOPNE)|(?i:LOOPNZ)|(?i:LOOPZ)|(?i:LSL)|(?i:LSS)|(?i:LTR)|(?i:MASKMOVQ)|(?i:MAXPS)|(?i:MAXSS)|(?i:MINPS)|(?i:MINSS)|(?i:MOV)|(?i:MOVAPS)|(?i:MOVD)|(?i:MOVHLPS)|(?i:MOVHPS)|(?i:MOVLHPS)|(?i:MOVLPS)|(?i:MOVMSKPS)|(?i:MOVNTPS)|(?i:MOVNTQ)|(?i:MOVQ)|(?i:MOVS)|(?i:MOVSB)|(?i:MOVSD)|(?i:MOVSS)|(?i:MOVSW)|(?i:MOVSX)|(?i:MOVUPS)|(?i:MOVZX)|(?i:MUL)|(?i:MULPS)|(?i:MULSS)|(?i:NEG)|(?i:NOP)|(?i:NOT)|(?i:OR)|(?i:ORPS)|(?i:OUT)|(?i:OUTS)|(?i:OUTSB)|(?i:OUTSD)|(?i:OUTSW)|(?i:PACKSSDW)|(?i:PACKSSWB)|(?i:PACKUSWB)|(?i:PADDB)|(?i:PADDD)|(?i:PADDSB)|(?i:PADDSW)|(?i:PADDUSB)|(?i:PADDUSW)|(?i:PADDW)|(?i:PAND)|(?i:PANDN)|(?i:PAVGB)|(?i:PAVGW)|(?i:PCMPEQB)|(?i:PCMPEQD)|(?i:PCMPEQW)|(?i:PCMPGTB)|(?i:PCMPGTD)|(?i:PCMPGTW)|(?i:PEXTRW)|(?i:PINSRW)|(?i:PMADDWD)|(?i:PMAXSW)|(?i:PMAXUB)|(?i:PMINSW)|(?i:PMINUB)|(?i:PMOVMSKB)|(?i:PMULHUW)|(?i:PMULHW)|(?i:PMULLW)|(?i:POP)|(?i:POPA)|(?i:POPAD)|(?i:POPAW)|(?i:POPF)|(?i:POPFD)|(?i:POPFW)|(?i:POR)|(?i:PREFETCH)|(?i:PSADBW)|(?i:PSHUFW)|(?i:PSLLD)|(?i:PSLLQ)|(?i:PSLLW)|(?i:PSRAD)|(?i:PSRAW)|(?i:PSRLD)|(?i:PSRLQ)|(?i:PSRLW)|(?i:PSUBB)|(?i:PSUBD)|(?i:PSUBSB)|(?i:PSUBSW)|(?i:PSUBUSB)|(?i:PSUBUSW)|(?i:PSUBW)|(?i:PUNPCKHBW)|(?i:PUNPCKHDQ)|(?i:PUNPCKHWD)|(?i:PUNPCKLBW)|(?i:PUNPCKLDQ)|(?i:PUNPCKLWD)|(?i:PUSH)|(?i:PUSHA)|(?i:PUSHAD)|(?i:PUSHAW)|(?i:PUSHF)|(?i:PUSHFD)|(?i:PUSHFW)|(?i:PXOR)|(?i:RCL)|(?i:RCR)|(?i:RDMSR)|(?i:RDPMC)|(?i:RDTSC)|(?i:REP)|(?i:REPE)|(?i:REPNE)|(?i:REPNZ)|(?i:REPZ)|(?i:RET)|(?i:RETF)|(?i:RETN)|(?i:ROL)|(?i:ROR)|(?i:RSM)|(?i:SAHF)|(?i:SAL)|(?i:SAR)|(?i:SBB)|(?i:SCAS)|(?i:SCASB)|(?i:SCASD)|(?i:SCASW)|(?i:SETA)|(?i:SETAE)|(?i:SETB)|(?i:SETBE)|(?i:SETC)|(?i:SETE)|(?i:SETG)|(?i:SETGE)|(?i:SETL)|(?i:SETLE)|(?i:SETNA)|(?i:SETNAE)|(?i:SETNB)|(?i:SETNBE)|(?i:SETNC)|(?i:SETNE)|(?i:SETNG)|(?i:SETNGE)|(?i:SETNL)|(?i:SETNLE)|(?i:SETNO)|(?i:SETNP)|(?i:SETNS)|(?i:SETNZ)|(?i:SETO)|(?i:SETP)|(?i:SETPE)|(?i:SETPO)|(?i:SETS)|(?i:SETZ)|(?i:SFENCE)|(?i:SGDT)|(?i:SHL)|(?i:SHLD)|(?i:SHR)|(?i:SHRD)|(?i:SHUFPS)|(?i:SIDT)|(?i:SLDT)|(?i:SMSW)|(?i:SQRTPS)|(?i:SQRTSS)|(?i:STC)|(?i:STD)|(?i:STI)|(?i:STMXCSR)|(?i:STOS)|(?i:STOSB)|(?i:STOSD)|(?i:STOSW)|(?i:STR)|(?i:SUB)|(?i:SUBPS)|(?i:SUBSS)|(?i:SYSENTER)|(?i:SYSEXIT)|(?i:TEST)|(?i:UB2)|(?i:UCOMISS)|(?i:UNPCKHPS)|(?i:UNPCKLPS)|(?i:WAIT)|(?i:WBINVD)|(?i:VERR)|(?i:VERW)|(?i:WRMSR)|(?i:XADD)|(?i:XCHG)|(?i:XLAT)|(?i:XLATB)|(?i:XOR)|(?i:XORPS)"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(['][^']*))[']))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^']*))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["][^"]*))["]))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["][^"]*))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:([A-Za-z_]))|(?:([0-9])))+[:]))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"%((?:([A-Za-z_]))|(?:([0-9])))*"#, action: 1, kind: Kind::LineStart },
        Rule { states: &[0], regex: r#"(?:([;]))[^\n]*"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?i:\+)|(?i:\-)|(?i:\*)|/|%|(?i:\^)|(?i:\|)|(?i:\&)|(?i:\~)|!|=|<|>))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([0-9]))+))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:([A-Za-z_]))|(?:([0-9])))[^ \t\x0c\n,\.\+\-\*/%\[\]]+))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 14, kind: Kind::Normal },
    ],
    eof: &[(0, 5)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        _ => {
            state = t::NULL;
        }
    }
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::PREPROCESSOR);
            false
        }
        1 => {
            l.add(t::FUNCTION);
            false
        }
        2 => {
            l.add(t::DATA_TYPE);
            false
        }
        3 => {
            l.add(t::VARIABLE);
            false
        }
        4 => {
            l.add(t::RESERVED_WORD);
            false
        }
        5 => {
            l.add_null_token();
            true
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
            false
        }
        9 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        10 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        11 => {
            l.add(t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        12 => {
            l.add(t::OPERATOR);
            false
        }
        13 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        14 => {
            l.add(t::IDENTIFIER);
            false
        }
        _ => true,
    }
}
