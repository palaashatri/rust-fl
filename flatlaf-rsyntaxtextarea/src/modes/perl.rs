//! Generated from `PerlTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const STRING: i32 = 1;
const CHAR_LITERAL: i32 = 2;
const BACKTICKS: i32 = 3;
const HEREDOC_EOF_UNQUOTED: i32 = 4;
const HEREDOC_EOF_SINGLE_QUOTED: i32 = 5;
const HEREDOC_EOT_UNQUOTED: i32 = 6;
const HEREDOC_EOT_SINGLE_QUOTED: i32 = 7;
const POD: i32 = 8;
const INTERNAL_HEREDOC_EOF_UNQUOTED: i32 = -1;
const INTERNAL_HEREDOC_EOF_SINGLE_QUOTED: i32 = -2;
const INTERNAL_HEREDOC_EOT_UNQUOTED: i32 = -3;
const INTERNAL_HEREDOC_EOT_SINGLE_QUOTED: i32 = -4;
const INTERNAL_POD: i32 = -5;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"and|cmp|continue|do|else|elsif|eq|esac|for|foreach|ge|if|last|le|ne|next|not|or|redo|sub|unless|until|while|xor"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"abs|accept|alarm|atan2|bind|binmode|bless|caller|chdir|chmod|chomp|chop|chown|chr|chroot|close|closedir|connect|cos|crypt|dbmclose|dbmopen|defined|delete|die|dump|each|endgrent|endhostent|endnetent|endprotoent|endpwent|endservent|eof|eval|exec|exists|exit|exp|fcntl|fileno|flock|fork|formline|getc|getgrent|getgrgid|getgrnam|gethostbyaddr|gethostbyname|gethostent|getlogin|getnetbyaddr|getnetbyname|getnetent|getpeername|getpgrp|getppid|getpriority|getprotobyname|getprotobynumber|getprotoent|getpwent|getpwnam|getpwuid|getservbyname|getservbyport|getservent|getsockname|getsockopt|glob|gmtime|goto|grep|hex|index|int|ioctl|join|keys|kill|last|lc|lcfirst|length|link|listen|local|localtime|log|lstat|map|mkdir|msgctl|msgget|msgrcv|msgsnd|my|next|no|oct|open|opendir|ord|our|pack|package|pipe|pop|pos|print|printf|prototype|push|quotemeta|rand|read|readdir|readline|readlink|readpipe|recv|redo|ref|rename|require|reset|return|reverse|rewinddir|rindex|rmdir|scalar|seek|seekdir|select|semctl|semget|semop|send|sethostent|setgrent|setnetent|setpgrp|setpriority|setprotoent|setpwent|setservent|setsockopt|shift|shmctl|shmget|shmread|shmwrite|shutdown|sin|sleep|socket|socketpair|sort|splice|split|sprintf|sqrt|srand|stat|study|sub|substr|symlink|syscall|sysopen|sysread|sysseek|system|syswrite|tell|telldir|tie|tied|time|times|truncate|uc|ucfirst|umask|undef|unlink|unpack|unshift|untie|use|utime|values|vec|wait|waitpid|wantarray|warn|write"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:([\$@%\)](?:\$)?))\{(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))\}))|(?:((?:([\$@%\)](?:\$)?))(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))))|(?:([\$]\{[\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)\}]))|(?:([\$][\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)]))|(?:([\$](?:(0|(?:[1-9])))))))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"'"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"`"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:\#))![^\n]*"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:\#))[^\n]*"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(/([^\*\\/]|\\[^\n])([^/\\]|\\[^\n])*/[msixpogcadlu]*))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"m/[^/]*/[msixpodualgc]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"m![^!]*![msixpodualgc]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"m(?:\|)[^\|]*(?:\|)[msixpodualgc]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"m\\[^\\]*\\[msixpodualgc]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"s/[^/]*/[^/]*/[msixpodualgcer]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"s![^!]*![^!]*![msixpodualgcer]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"s(?:\|)[^\|]*(?:\|)[^\|]*(?:\|)[msixpodualgcer]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(tr|y)/[^/]*/[^/]*/[cdsr]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(tr|y)![^!]*![^!]*![cdsr]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(tr|y)(?:\|)[^\|]*(?:\|)[^\|]*(?:\|)[cdsr]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(tr|y)\\[^\\]*\\[^\\]*\\[cdsr]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"qr/[^/]*/[msixpodual]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"qr![^/]*![msixpodual]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"qr(?:\|)[^/]*(?:\|)[msixpodual]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"qr\\[^/]*\\[msixpodual]*"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<<EOF"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:<<)(?:([ \t\x0c]))*"(?:EOF)""#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:<<)(?:([ \t\x0c]))*'(?:EOF)'"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:<<)(?:([ \t\x0c]))*`(?:EOF)`"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<<EOT"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:<<)(?:([ \t\x0c]))*"(?:EOT)""#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:<<)(?:([ \t\x0c]))*'(?:EOT)'"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:<<)(?:([ \t\x0c]))*`(?:EOT)`"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(=((?:pod)|(?:head1)|(?:head2)|(?:head3)|(?:head4)|(?:over)|(?:item)|(?:back)|(?:begin)|(?:end)|(?:for)|(?:encoding))))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;:,\.]))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|)|(?:\&\&)|(?:>>>)|(?:\->)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))|(?:((?:=\~)|(?:!\~)))|(?:(([\*]['"])|([\&]['"])))))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:[1-9])(?:(0|(?:[1-9])))*)|0))[lL]?))|(?:((?:(0(([xX](?:((?:(0|(?:[1-9])))|[A-Fa-f]))+)|((?:([0-7]))*))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"'`]|(?:\#)|(?:\\)))+))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 24, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^\n\\\$@%"]+"#, action: 25, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\\[^\n]?"#, action: 25, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:((?:((?:([\$@%\)](?:\$)?))\{(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))\}))|(?:((?:([\$@%\)](?:\$)?))(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))))|(?:([\$]\{[\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)\}]))|(?:([\$][\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)]))|(?:([\$](?:(0|(?:[1-9])))))))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:([\$@%\)](?:\$)?))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"""#, action: 28, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^\n\\']+"#, action: 25, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\[^\n]?"#, action: 25, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 29, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"'"#, action: 30, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^\n\\\$@%`]+"#, action: 25, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 31, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\\[^\n]?"#, action: 25, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:((?:((?:([\$@%\)](?:\$)?))\{(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))\}))|(?:((?:([\$@%\)](?:\$)?))(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))))|(?:([\$]\{[\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)\}]))|(?:([\$][\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)]))|(?:([\$](?:(0|(?:[1-9])))))))"#, action: 32, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:([\$@%\)](?:\$)?))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"`"#, action: 33, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"EOF"#, action: 34, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^\n\\\$@%]+"#, action: 25, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 35, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\\[^\n]?"#, action: 25, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:((?:((?:([\$@%\)](?:\$)?))\{(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))\}))|(?:((?:([\$@%\)](?:\$)?))(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))))|(?:([\$]\{[\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)\}]))|(?:([\$][\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)]))|(?:([\$](?:(0|(?:[1-9])))))))"#, action: 36, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([\$@%\)](?:\$)?))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"EOF"#, action: 34, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^\n\\]+"#, action: 25, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 37, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\\[^\n]?"#, action: 25, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"EOT"#, action: 34, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^\n\\\$@%]+"#, action: 25, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\n"#, action: 38, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\\[^\n]?"#, action: 25, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:((?:((?:([\$@%\)](?:\$)?))\{(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))\}))|(?:((?:([\$@%\)](?:\$)?))(?:((?:((?:[A-Za-z])|_))(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))))*))))|(?:([\$]\{[\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)\}]))|(?:([\$][\&`'\+\*\./\|,\\";\#%=\-\~\^:\?!@\$<>\)\(\[\]\)]))|(?:([\$](?:(0|(?:[1-9])))))))"#, action: 36, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:([\$@%\)](?:\$)?))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"EOT"#, action: 34, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"[^\n\\]+"#, action: 25, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"\n"#, action: 39, kind: Kind::Normal },
        Rule { states: &[7], regex: r#"\\[^\n]?"#, action: 25, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"[^\n=]+"#, action: 25, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"=cut"#, action: 40, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"(?:(=((?:pod)|(?:head1)|(?:head2)|(?:head3)|(?:head4)|(?:over)|(?:item)|(?:back)|(?:begin)|(?:end)|(?:for)|(?:encoding))))"#, action: 41, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"="#, action: 25, kind: Kind::Normal },
        Rule { states: &[8], regex: r#"\n"#, action: 42, kind: Kind::Normal },
    ],
    eof: &[(0, 2), (1, 26), (2, 29), (3, 31), (4, 35), (5, 37), (6, 38), (7, 39), (8, 42)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = STRING;
            l.start = 0;
        }
        t::LITERAL_CHAR => {
            state = CHAR_LITERAL;
            l.start = 0;
        }
        t::LITERAL_BACKQUOTE => {
            state = BACKTICKS;
            l.start = 0;
        }
        INTERNAL_HEREDOC_EOF_UNQUOTED => {
            state = HEREDOC_EOF_UNQUOTED;
            l.start = 0;
        }
        INTERNAL_HEREDOC_EOF_SINGLE_QUOTED => {
            state = HEREDOC_EOF_SINGLE_QUOTED;
            l.start = 0;
        }
        INTERNAL_HEREDOC_EOT_UNQUOTED => {
            state = HEREDOC_EOT_UNQUOTED;
            l.start = 0;
        }
        INTERNAL_HEREDOC_EOT_SINGLE_QUOTED => {
            state = HEREDOC_EOT_SINGLE_QUOTED;
            l.start = 0;
        }
        INTERNAL_POD => {
            state = POD;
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
            l.add(t::WHITESPACE);
            false
        }
        5 => {
            l.add(t::VARIABLE);
            false
        }
        6 => {
            l.start = l.marked - 1;
            l.state = STRING;
            false
        }
        7 => {
            l.start = l.marked - 1;
            l.state = CHAR_LITERAL;
            false
        }
        8 => {
            l.start = l.marked - 1;
            l.state = BACKTICKS;
            false
        }
        9 => {
            l.add(t::PREPROCESSOR);
            l.add_null_token();
            true
        }
        10 => {
            l.add(t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        11 => {
            let mut highlighted_as_regex: bool = false;
            if l.tokens.is_empty() {
                l.add(t::REGEX);
                highlighted_as_regex = true;
            } else {
                let mut t: Option<LexToken> = l.last_significant_token();
                if regex_can_follow_perl(&t) {
                    l.add(t::REGEX);
                    highlighted_as_regex = true;
                }
            }
            if !highlighted_as_regex {
                let mut temp: i32 = (l.start_read + 1);
                l.add_range(l.start_read, l.start_read, t::OPERATOR);
                l.marked = temp;
                l.current = l.marked;
                l.start_read = l.marked;
            }
            false
        }
        12 => {
            l.add(t::REGEX);
            false
        }
        13 => {
            l.start = l.start_read;
            l.state = HEREDOC_EOF_UNQUOTED;
            false
        }
        14 => {
            l.start = l.start_read;
            l.state = HEREDOC_EOF_SINGLE_QUOTED;
            false
        }
        15 => {
            l.start = l.start_read;
            l.state = HEREDOC_EOT_UNQUOTED;
            false
        }
        16 => {
            l.start = l.start_read;
            l.state = HEREDOC_EOT_SINGLE_QUOTED;
            false
        }
        17 => {
            l.add(t::COMMENT_EOL);
            l.start = l.marked;
            l.state = POD;
            false
        }
        18 => {
            l.add(t::SEPARATOR);
            false
        }
        19 => {
            l.add(t::OPERATOR);
            false
        }
        20 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        21 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        22 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        23 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        24 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        25 => {
            false
        }
        26 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        27 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_range(temp, (l.marked - 1), t::VARIABLE);
            l.start = l.marked;
            false
        }
        28 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        29 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            true
        }
        30 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_CHAR);
            false
        }
        31 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_BACKQUOTE);
            true
        }
        32 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_BACKQUOTE);
            l.add_range(temp, (l.marked - 1), t::VARIABLE);
            l.start = l.marked;
            false
        }
        33 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_BACKQUOTE);
            false
        }
        34 => {
            if l.start == l.start_read {
                l.add(t::PREPROCESSOR);
                l.add_null_token();
                return true;
            }
            false
        }
        35 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_HEREDOC_EOF_UNQUOTED);
            true
        }
        36 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_range(temp, (l.marked - 1), t::VARIABLE);
            l.start = l.marked;
            false
        }
        37 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_HEREDOC_EOF_SINGLE_QUOTED);
            true
        }
        38 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_HEREDOC_EOT_UNQUOTED);
            true
        }
        39 => {
            l.add_range(l.start, (l.start_read - 1), t::PREPROCESSOR);
            l.add_end(INTERNAL_HEREDOC_EOT_SINGLE_QUOTED);
            true
        }
        40 => {
            if l.start == l.start_read {
                l.add(t::COMMENT_DOCUMENTATION);
                l.state = YYINITIAL;
            }
            false
        }
        41 => {
            if l.start == l.start_read {
                let mut temp: i32 = l.start_read;
                l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
                l.add_range(temp, (l.marked - 1), t::COMMENT_EOL);
                l.start = l.marked;
            }
            false
        }
        42 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_end(INTERNAL_POD);
            true
        }
        _ => true,
    }
}
