//! Generated from `SASTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 2;
const CHAR: i32 = 4;
const MLC: i32 = 6;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?i:_all_)|(?i:_character_)|(?i:_data_)|(?i:_infile_)|(?i:_last_)|(?i:_null_)|(?i:_numeric_)|(?i:_page_)|(?i:_temporary_)|(?i:abend)|(?i:abort)|(?i:all)|(?i:alter)|(?i:and)|(?i:array)|(?i:as)|(?i:ascending)|(?i:attrib)|(?i:axis)|(?i:bell)|(?i:blank)|(?i:border)|(?i:bounds)|(?i:by)|(?i:call)|(?i:cancel)|(?i:cards)|(?i:cards4)|(?i:choro)|(?i:class)|(?i:classes)|(?i:clear)|(?i:close)|(?i:compute)|(?i:contrast)|(?i:coord)|(?i:coordinates)|(?i:cov)|(?i:create)|(?i:data)|(?i:datalines)|(?i:datalines4)|(?i:delete)|(?i:descending)|(?i:describe)|(?i:discrete)|(?i:disk)|(?i:display)|(?i:dm)|(?i:do)|(?i:drop)|(?i:dummy)|(?i:else)|(?i:end)|(?i:endrsubmit)|(?i:endsas)|(?i:error)|(?i:except)|(?i:expandtabs)|(?i:factors)|(?i:file)|(?i:filename)|(?i:flowover)|(?i:footnote)|(?i:frame)|(?i:freq)|(?i:from)|(?i:go)|(?i:goption)|(?i:goptions)|(?i:goto)|(?i:grid)|(?i:group)|(?i:groupby)|(?i:groupformat)|(?i:having)|(?i:haxis)|(?i:hbar)|(?i:heading)|(?i:high)|(?i:html)|(?i:id)|(?i:if)|(?i:infile)|(?i:informat)|(?i:inner)|(?i:input)|(?i:insert)|(?i:intersect)|(?i:keep)|(?i:keylabel)|(?i:label)|(?i:lable)|(?i:legend)|(?i:length)|(?i:libname)|(?i:lineqs)|(?i:link)|(?i:list)|(?i:listing)|(?i:log)|(?i:lostcard)|(?i:low)|(?i:mark)|(?i:matings)|(?i:mean)|(?i:merge)|(?i:missing)|(?i:missover)|(?i:mod)|(?i:model)|(?i:modify)|(?i:n)|(?i:nocell)|(?i:nocharacters)|(?i:nodupkey)|(?i:noexpandtabs)|(?i:noframe)|(?i:noheading)|(?i:noinput)|(?i:nolegend)|(?i:nopad)|(?i:noprint)|(?i:nosharebuffers)|(?i:not)|(?i:note)|(?i:notitle)|(?i:notitles)|(?i:notsorted)|(?i:ods)|(?i:old)|(?i:option)|(?i:or)|(?i:order)|(?i:orderby)|(?i:other)|(?i:otherwise)|(?i:outer)|(?i:output)|(?i:over)|(?i:overlay)|(?i:overprint)|(?i:pad)|(?i:pageby)|(?i:pagesize)|(?i:parmcards)|(?i:parmcards4)|(?i:parms)|(?i:pattern)|(?i:pct)|(?i:pctn)|(?i:pctsum)|(?i:picture)|(?i:pie)|(?i:pie3d)|(?i:plotter)|(?i:predict)|(?i:prefix)|(?i:printer)|(?i:proc)|(?i:ps)|(?i:put)|(?i:quit)|(?i:random)|(?i:range)|(?i:remove)|(?i:rename)|(?i:response)|(?i:replace)|(?i:reset)|(?i:retain)|(?i:return)|(?i:rsubmit)|(?i:run)|(?i:s2)|(?i:select)|(?i:set)|(?i:sharebuffers)|(?i:signoff)|(?i:signon)|(?i:sim)|(?i:skip)|(?i:source2)|(?i:startsas)|(?i:std)|(?i:stop)|(?i:stopover)|(?i:strata)|(?i:sum)|(?i:sumby)|(?i:supvar)|(?i:symbol)|(?i:table)|(?i:tables)|(?i:tape)|(?i:terminal)|(?i:test)|(?i:then)|(?i:time)|(?i:title)|(?i:to)|(?i:transform)|(?i:treatments)|(?i:truncover)|(?i:unbuf)|(?i:unbuffered)|(?i:union)|(?i:until)|(?i:update)|(?i:validate)|(?i:value)|(?i:var)|(?i:variables)|(?i:vaxis)|(?i:vbar)|(?i:weight)|(?i:when)|(?i:where)|(?i:while)|(?i:with)|(?i:window)|(?i:x)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:append)|(?i:calendar)|(?i:catalog)|(?i:chart)|(?i:cimport)|(?i:compare)|(?i:contents)|(?i:copy)|(?i:cpm)|(?i:cport)|(?i:datasets)|(?i:display)|(?i:explode)|(?i:export)|(?i:fontreg)|(?i:format)|(?i:forms)|(?i:fslist)|(?i:import)|(?i:means)|(?i:migrate)|(?i:options)|(?i:optload)|(?i:optsave)|(?i:plot)|(?i:pmenu)|(?i:print)|(?i:printto)|(?i:proto)|(?i:prtdef)|(?i:prtexp)|(?i:pwencode)|(?i:rank)|(?i:registry)|(?i:report)|(?i:sort)|(?i:sql)|(?i:standard)|(?i:summary)|(?i:tabulate)|(?i:template)|(?i:timeplot)|(?i:transpose)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:corr)|(?i:freq)|(?i:univariate)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:%abort)|(?i:%bquote)|(?i:%by)|(?i:%cms)|(?i:%copy)|(?i:%display)|(?i:%do)|(?i:%else)|(?i:%end)|(?i:%eval)|(?i:%global)|(?i:%go)|(?i:%goto)|(?i:%if)|(?i:%inc)|(?i:%include)|(?i:%index)|(?i:%input)|(?i:%keydef)|(?i:%length)|(?i:%let)|(?i:%local)|(?i:%macro)|(?i:%mend)|(?i:%nrbquote)|(?i:%nrquote)|(?i:%nrstr)|(?i:%put)|(?i:%qscan)|(?i:%qsubstr)|(?i:%qsysfunc)|(?i:%quote)|(?i:%qupcase)|(?i:%scan)|(?i:%str)|(?i:%substr)|(?i:%superq)|(?i:%syscall)|(?i:%sysevalf)|(?i:%sysexec)|(?i:%sysfunc)|(?i:%sysget)|(?i:%sysprod)|(?i:%sysrput)|(?i:%then)|(?i:%to)|(?i:%tso)|(?i:%unquote)|(?i:%until)|(?i:%upcase)|(?i:%while)|(?i:%window)"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\n]))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[ \t]*(?:((?i:\*)))"#, action: 4, kind: Kind::LineStart },
        Rule { states: &[0], regex: r#"(?:((?i:/\*)))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?i:\+)|(?i:\-)|(?i:\*)|/|(?i:\^)|(?i:\|)))|(?:(([\^\~]?=)|(>[=]?)|(<[=]?)))|(?:((?i:eq)|(?i:ne)|(?i:gt)|(?i:lt)|(?i:ge)|(?i:le)|(?i:in)))))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)]))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:([A-Za-z_]))|(?:([0-9])))+))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\&(?:(((?:([A-Za-z_]))|(?:([0-9])))+))))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t]+))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:("))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:('))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 8, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n"]+"#, action: 13, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([\n]))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:("))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^\n']+"#, action: 13, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([\n]))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:('))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^\n\*]+"#, action: 13, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:([\n]))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:((?i:\*/)))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\*"#, action: 13, kind: Kind::Normal },
    ],
    eof: &[(0, 3), (2, 14), (4, 18), (6, 19)],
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
            l.add_null_token();
            true
        }
        4 => {
            l.start = l.start_read;
            if l.length() > 1 {
                l.add_range(l.start_read, (l.marked - 2), t::WHITESPACE);
                l.start_read = l.marked - 1;
            }
            if l.start == 0 {
                l.add_range(l.start_read, l.end_read, t::COMMENT_EOL);
                l.add_null_token();
                return true;
            } else {
                l.add_range(l.start_read, l.start_read, t::OPERATOR);
            }
            false
        }
        5 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        6 => {
            l.add(t::OPERATOR);
            false
        }
        7 => {
            l.add(t::SEPARATOR);
            false
        }
        8 => {
            l.add(t::IDENTIFIER);
            false
        }
        9 => {
            l.add(t::VARIABLE);
            false
        }
        10 => {
            l.add(t::WHITESPACE);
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
            false
        }
        14 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        15 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        16 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            true
        }
        17 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            false
        }
        18 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            true
        }
        19 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        20 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        _ => true,
    }
}
