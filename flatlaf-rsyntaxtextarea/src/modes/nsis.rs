//! Generated from `NSISTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const CHAR_LITERAL: i32 = 2;
const BACKTICKS: i32 = 3;
const MLC: i32 = 4;
const EOL_COMMENT: i32 = 5;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?i:function)|(?i:functionend)|(?i:section)|(?i:sectionend)|(?i:subsection)|(?i:subsectionend)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:addbrandingimage)|(?i:addsize)|(?i:allowrootdirinstall)|(?i:allowskipfiles)|(?i:autoclosewindow)|(?i:bggradient)|(?i:brandingtext)|(?i:bringtofront)|(?i:callinstdll)|(?i:caption)|(?i:changeui)|(?i:checkbitmap)|(?i:completedtext)|(?i:componenttext)|(?i:copyfiles)|(?i:crccheck)|(?i:createdirectory)|(?i:createfont)|(?i:createshortcut)|(?i:delete)|(?i:deleteinisec)|(?i:deleteinistr)|(?i:deleteregkey)|(?i:deleteregvalue)|(?i:detailprint)|(?i:detailsbuttontext)|(?i:dirshow)|(?i:dirtext)|(?i:enumregkey)|(?i:enumregvalue)|(?i:exch)|(?i:exec)|(?i:execshell)|(?i:execwait)|(?i:expandenvstrings)|(?i:file)|(?i:fileclose)|(?i:fileerrortext)|(?i:fileopen)|(?i:fileread)|(?i:filereadbyte)|(?i:fileseek)|(?i:filewrite)|(?i:filewritebyte)|(?i:findclose)|(?i:findfirst)|(?i:findnext)|(?i:findwindow)|(?i:flushini)|(?i:getcurinsttype)|(?i:getcurrentaddress)|(?i:getdlgitem)|(?i:getdllversion)|(?i:getdllversionlocal)|(?i:getfiletime)|(?i:getfiletimelocal)|(?i:getfullpathname)|(?i:getfunctionaddress)|(?i:getlabeladdress)|(?i:gettempfilename)|(?i:getwindowtext)|(?i:hidewindow)|(?i:icon)|(?i:initpluginsdir)|(?i:installbuttontext)|(?i:installcolors)|(?i:installdir)|(?i:installdirregkey)|(?i:instprogressflags)|(?i:insttype)|(?i:insttypegettext)|(?i:insttypesettext)|(?i:intfmt)|(?i:intop)|(?i:langstring)|(?i:langstringup)|(?i:licensebkcolor)|(?i:licensedata)|(?i:licenseforceselection)|(?i:licensetext)|(?i:loadlanguagefile)|(?i:loadlanguagefile)|(?i:logset)|(?i:logtext)|(?i:miscbuttontext)|(?i:name)|(?i:nop)|(?i:outfile)|(?i:page)|(?i:plugindir)|(?i:pop)|(?i:push)|(?i:readenvstr)|(?i:readinistr)|(?i:readregdword)|(?i:readregstr)|(?i:regdll)|(?i:rename)|(?i:requestexecutionlevel)|(?i:reservefile)|(?i:rmdir)|(?i:searchpath)|(?i:sectiongetflags)|(?i:sectiongetinsttypes)|(?i:sectiongetsize)|(?i:sectiongettext)|(?i:sectionin)|(?i:sectionsetflags)|(?i:sectionsetinsttypes)|(?i:sectionsetsize)|(?i:sectionsettext)|(?i:sendmessage)|(?i:setautoclose)|(?i:setbkcolor)|(?i:setbrandingimage)|(?i:setcompress)|(?i:setcompressor)|(?i:setcurinsttype)|(?i:setdatablockoptimize)|(?i:setdatesave)|(?i:setdetailsprint)|(?i:setdetailsview)|(?i:setfileattributes)|(?i:setfont)|(?i:setoutpath)|(?i:setoverwrite)|(?i:setpluginunload)|(?i:setrebootflag)|(?i:setshellvarcontext)|(?i:setstaticbkcolor)|(?i:setwindowlong)|(?i:showinstdetails)|(?i:showuninstdetails)|(?i:showwindow)|(?i:silentinstall)|(?i:silentuninstall)|(?i:sleep)|(?i:spacetexts)|(?i:strcpy)|(?i:strlen)|(?i:subcaption)|(?i:uninstallbuttontext)|(?i:uninstallcaption)|(?i:uninstallicon)|(?i:uninstallsubcaption)|(?i:uninstalltext)|(?i:uninstpage)|(?i:unregdll)|(?i:var)|(?i:viaddversionkey)|(?i:videscription)|(?i:vicompanyname)|(?i:vicomments)|(?i:vilegalcopyrights)|(?i:vilegaltrademarks)|(?i:viproductname)|(?i:viproductversion)|(?i:windowicon)|(?i:writeinistr)|(?i:writeregbin)|(?i:writeregdword)|(?i:writeregexpandstr)|(?i:writeregstr)|(?i:writeuninstaller)|(?i:xpstyle)|(?i:abort)|(?i:call)|(?i:clearerrors)|(?i:goto)|(?i:ifabort)|(?i:iferrors)|(?i:iffileexists)|(?i:ifrebootflag)|(?i:intcmp)|(?i:intcmpu)|(?i:iswindow)|(?i:messagebox)|(?i:reboot)|(?i:return)|(?i:quit)|(?i:seterrors)|(?i:strcmp)|(?i:strcmps)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:!addincludedir)|(?i:!addplugindir)|(?i:!define)|(?i:!include)|(?i:!cd)|(?i:!echo)|(?i:!error)|(?i:!insertmacro)|(?i:!packhdr)|(?i:!system)|(?i:!warning)|(?i:!undef)|(?i:!verbose)|(?i:!ifdef)|(?i:!ifndef)|(?i:!if)|(?i:!else)|(?i:!endif)|(?i:!macro)|(?i:!macroend)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:\$0)|(?i:\$1)|(?i:\$2)|(?i:\$3)|(?i:\$4)|(?i:\$5)|(?i:\$6)|(?i:\$7)|(?i:\$8)|(?i:\$9)|(?i:\$INSTDIR)|(?i:\$OUTDIR)|(?i:\$CMDLINE)|(?i:\$LANGUAGE)|((?i:\$R0)(?:(0|(?:([1-9])))))|(?i:ARCHIVE)|(?i:CENTER)|(?i:CONTROL)|(?i:CUR)|(?i:EXT)|((?i:F)(?:([1-9])))|((?i:F1)(?:(0|(?:([1-9])))))|((?i:F2)[0-4])|(?i:FILE_ATTRIBUTE_ARCHIVE)|(?i:MB_ABORTRETRYIGNORE)|(?i:RIGHT)|(?i:RO)|(?i:SET)|(?i:SHIFT)|(?i:SW_SHOWMAXIMIZED)|(?i:SW_SHOWMINIMIZED)|(?i:SW_SHOWNORMAL)|(?i:a)|(?i:admin)|(?i:all)|(?i:alwaysoff)|(?i:auto)|(?i:both)|(?i:bottom)|(?i:bzip2)|(?i:checkbox)|(?i:colored)|(?i:components)|(?i:current)|(?i:custom)|(?i:directory)|(?i:force)|(?i:hide)|(?i:highest)|(?i:ifnewer)|(?i:instfiles)|(?i:license)|(?i:listonly)|(?i:manual)|(?i:nevershow)|(?i:none)|(?i:off)|(?i:on)|(?i:r)|(?i:radiobuttons)|(?i:show)|(?i:silent)|(?i:silentlog)|(?i:smooth)|(?i:textonly)|(?i:top)|(?i:try)|(?i:uninstConfirm)|(?i:user)|(?i:w)|(?i:zlib)|(?i:\$\$)|(?i:\$DESKTOP)|(?i:\$EXEDIR)|(?i:\$HWNDPARENT)|(?i:\$PLUGINSDIR)|(?i:\$PROGRAMFILES)|(?i:\$QUICKLAUNCH)|(?i:\$SMPROGRAMS)|(?i:\$SMSTARTUP)|(?i:\$STARTMENU)|(?i:\$SYSDIR)|(?i:\$TEMP)|(?i:\$WINDIR)|(?i:\$\n)|(?i:\$\r)|(?i:\$\{NSISDIR\})|(?i:ALT)|(?i:END)|(?i:FILE_ATTRIBUTE_HIDDEN)|(?i:FILE_ATTRIBUTE_NORMAL)|(?i:FILE_ATTRIBUTE_OFFLINE)|(?i:FILE_ATTRIBUTE_READONLY)|(?i:FILE_ATTRIBUTE_SYSTEM)|(?i:FILE_ATTRIBUTE_TEMPORARY)|(?i:HIDDEN)|(?i:HKCC)|(?i:HKCR)|(?i:HKCU)|(?i:HKDD)|(?i:HKLM)|(?i:HKPD)|(?i:HKU)|(?i:SHCTX)|(?i:IDABORT)|(?i:IDCANCEL)|(?i:IDIGNORE)|(?i:IDNO)|(?i:IDOK)|(?i:IDRETRY)|(?i:IDYES)|(?i:LEFT)|(?i:MB_DEFBUTTON1)|(?i:MB_DEFBUTTON2)|(?i:MB_DEFBUTTON3)|(?i:MB_DEFBUTTON4)|(?i:MB_ICONEXCLAMATION)|(?i:MB_ICONINFORMATION)|(?i:MB_ICONQUESTION)|(?i:MB_ICONSTOP)|(?i:MB_OK)|(?i:MB_OKCANCEL)|(?i:MB_RETRYCANCEL)|(?i:MB_RIGHT)|(?i:MB_SETFOREGROUND)|(?i:MB_TOPMOST)|(?i:MB_YESNO)|(?i:MB_YESNOCANCEL)|(?i:NORMAL)|(?i:OFFLINE)|(?i:READONLY)|(?i:SYSTEM)|(?i:TEMPORARY)"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?i:\+)|(?i:\-)|(?i:<=)|(?i:\^)|(?i:\+\+)|<|(?i:\*)|(?i:>=)|%|(?i:\-\-)|>|/|(?i:!=)|(?i:\?)|(?i:>>)|!|(?i:\&)|(?i:==)|:|(?i:>>)|(?i:\~)|(?i:\|)|(?i:\&\&)))|(?:(=|(?i:\-=)|(?i:\*=)|(?i:/=)|(?i:\|=)|(?i:\&=)|(?i:\^=)|(?i:\+=)|(?i:%=)|(?i:<<=)|(?i:>>=)))))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?i:true)|(?i:false)))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))|(?:(0|(?:([1-9]))))|((?i:\\)(?:((?i:u)(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?i:\$)))((?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))|(?:(0|(?:([1-9]))))|((?i:\\)(?:((?i:u)(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))|(?i:\{)(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))|(?:(0|(?:([1-9]))))|((?i:\\)(?:((?i:u)(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))(?i:\}))))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"'"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"`"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:/\*\*/)"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?i:/\*)))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;\#]))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:([1-9]))(?:(0|(?:([1-9]))))*)|0))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(0(([xX](?:((?:(0|(?:([1-9]))))|[A-Fa-f]))+)|((?:([0-7]))*))))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:(((?:([1-9]))(?:(0|(?:([1-9]))))*)|0))|(?:(0(([xX](?:((?:(0|(?:([1-9]))))|[A-Fa-f]))+)|((?:([0-7]))*)))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?i:\#)|(?i:\\)))+))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 6, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n\\\$"]+"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\"#, action: 19, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:((?:((?i:\$)))((?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))|(?:(0|(?:([1-9]))))|((?i:\\)(?:((?i:u)(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))|(?i:\{)(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))|(?:(0|(?:([1-9]))))|((?i:\\)(?:((?i:u)(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))(?i:\}))))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:((?i:\$)))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 21, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 22, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\\\$']+"#, action: 18, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\[^\n]"#, action: 18, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\"#, action: 23, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:((?:((?i:\$)))((?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))|(?:(0|(?:([1-9]))))|((?i:\\)(?:((?i:u)(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))|(?i:\{)(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))|(?:(0|(?:([1-9]))))|((?i:\\)(?:((?i:u)(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))(?i:\}))))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:((?i:\$)))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"'"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 25, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n\\\$`]+"#, action: 18, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\\[^\n]"#, action: 18, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\\"#, action: 26, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:((?:((?i:\$)))((?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))|(?:(0|(?:([1-9]))))|((?i:\\)(?:((?i:u)(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))|(?i:\{)(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))(?:((?:((?:((?:([A-Za-z]))|_))|[\$/]))|(?:(0|(?:([1-9]))))|((?i:\\)(?:((?i:u)(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))(?i:\}))))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:((?i:\$)))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"`"#, action: 28, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 29, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^hwf\n\*]+"#, action: 18, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:(((https?|f(tp|ile))(?i:://)|(?i:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 30, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[hwf]"#, action: 18, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 31, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:((?i:\*/)))"#, action: 32, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\*"#, action: 18, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^hwf\n]+"#, action: 18, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"(?:(((https?|f(tp|ile))(?i:://)|(?i:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 33, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[hwf]"#, action: 18, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 34, kind: Kind::Normal },
    ],
    eof: &[(0, 3), (1, 22), (2, 25), (3, 29), (4, 31), (5, 34)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = STRING;
        }
        t::LITERAL_CHAR => {
            state = CHAR_LITERAL;
        }
        t::LITERAL_BACKQUOTE => {
            state = BACKTICKS;
        }
        t::COMMENT_MULTILINE => {
            state = MLC;
        }
        _ => {}
    }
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
            l.add(t::FUNCTION);
            false
        }
        2 => {
            l.add(t::VARIABLE);
            false
        }
        3 => {
            l.add_null_token();
            true
        }
        4 => {
            l.add(t::OPERATOR);
            false
        }
        5 => {
            l.add(t::LITERAL_BOOLEAN);
            false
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
            l.start = l.marked - 1;
            l.state = STRING;
            false
        }
        9 => {
            l.start = l.marked - 1;
            l.state = CHAR_LITERAL;
            false
        }
        10 => {
            l.start = l.marked - 1;
            l.state = BACKTICKS;
            false
        }
        11 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        12 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        13 => {
            l.start = l.marked - 1;
            l.state = EOL_COMMENT;
            false
        }
        14 => {
            l.add(t::SEPARATOR);
            false
        }
        15 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        16 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        17 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        18 => {
            false
        }
        19 => {
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        20 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_range(temp, (l.marked - 1), t::VARIABLE);
            l.start = l.marked;
            false
        }
        21 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        22 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
            true
        }
        23 => {
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            true
        }
        24 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            false
        }
        25 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_CHAR);
            true
        }
        26 => {
            l.add_range(l.start, l.start_read, t::LITERAL_BACKQUOTE);
            true
        }
        27 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_BACKQUOTE);
            l.add_range(temp, (l.marked - 1), t::VARIABLE);
            l.start = l.marked;
            false
        }
        28 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_BACKQUOTE);
            false
        }
        29 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_BACKQUOTE);
            true
        }
        30 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        31 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        32 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        33 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        34 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
