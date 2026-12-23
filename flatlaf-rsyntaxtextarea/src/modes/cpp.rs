//! Generated from `CPlusPlusTokenMaker.flex` by `tools/convert_flex.py`.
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
        Rule { states: &[0], regex: r#"auto|break|case|catch|class|const|const_cast|continue|default|delete|do|dynamic_cast|else|enum|explicit|extern|for|friend|goto|if|inline|mutable|namespace|new|operator|private|protected|public|register|reinterpret_cast|sizeof|static|static_cast|struct|switch|template|this|throw|try|typedef|typeid|typename|union|using|virtual|volatile|while"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"return"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"true|false|char|div_t|double|float|int|ldiv_t|long|short|signed|size_t|unsigned|void|wchar_t"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"abort|abs|acos|asctime|asin|assert|atan2|atan|atexit|atof|atoi|atol|bsearch|btowc|calloc|ceil|clearerr|clock|cosh|cos|ctime|difftime|div|errno|exit|exp|fabs|fclose|feof|ferror|fflush|fgetc|fgetpos|fgetwc|fgets|fgetws|floor|fmod|fopen|fprintf|fputc|fputs|fputwc|fputws|fread|free|freopen|frexp|fscanf|fseek|fsetpos|ftell|fwprintf|fwrite|fwscanf|getchar|getc|getenv|gets|getwc|getwchar|gmtime|isalnum|isalpha|iscntrl|isdigit|isgraph|islower|isprint|ispunct|isspace|isupper|isxdigit|labs|ldexp|ldiv|localeconv|localtime|log10|log|longjmp|malloc|mblen|mbrlen|mbrtowc|mbsinit|mbsrtowcs|mbstowcs|mbtowc|memchr|memcmp|memcpy|memmove|memset|mktime|modf|offsetof|perror|pow|printf|putchar|putc|puts|putwc|putwchar|qsort|raise|rand|realloc|remove|rename|rewind|scanf|setbuf|setjmp|setlocale|setvbuf|setvbuf|signal|sinh|sin|sprintf|sqrt|srand|sscanf|strcat|strchr|strcmp|strcmp|strcoll|strcpy|strcspn|strerror|strftime|strlen|strncat|strncmp|strncpy|strpbrk|strrchr|strspn|strstr|strtod|strtok|strtol|strtoul|strxfrm|swprintf|swscanf|system|tanh|tan|time|tmpfile|tmpnam|tolower|toupper|ungetc|ungetwc|va_arg|va_end|va_start|vfprintf|vfwprintf|vprintf|vsprintf|vswprintf|vwprintf|wcrtomb|wcscat|wcschr|wcscmp|wcscoll|wcscpy|wcscspn|wcsftime|wcslen|wcsncat|wcsncmp|wcsncpy|wcspbrk|wcsrchr|wcsrtombs|wcsspn|wcsstr|wcstod|wcstok|wcstol|wcstombs|wcstoul|wcsxfrm|wctob|wctomb|wmemchr|wmemcmp|wmemcpy|wmemmove|wmemset|wprintf|wscanf"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"__DATE__|__TIME__|__FILE__|__LINE__|__STDC__"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\n"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:[A-Za-z])|_))((?:((?:[A-Za-z])|_))|(?:[0-9])|[\$])*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:[ \t\x0c])+"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:\#)(?:[ \t\x0c])*(?:include)(?:[ \t\x0c])*<[A-Za-z0-9_\./\-]+>"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:\#)(?:[ \t\x0c])*(?:define|elif|else|endif|error|if|ifdef|ifndef|include|line|pragma|undef)"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([']((?:([\\]([abfnrtv'"\?\\0e])))|(?:((?:([\\](?:[0-7])))|(?:([\\](?:[0-7])(?:[0-7])))|(?:([\\][0-3](?:[0-7])(?:[0-7])))))|(?:([\\][xX](?:(?:[0-9])|[A-Fa-f])(?:(?:[0-9])|[A-Fa-f])))|(?:((?:\?\?=)|(?:\?\?\()|(?:\?\?\))|(?:\?\?/)|(?:\?\?')|(?:\?\?<)|(?:\?\?>)|(?:\?\?!)|(?:\?\?\-)))|(?:([^'\n\\])))))[']))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']((?:([\\]([abfnrtv'"\?\\0e])))|(?:((?:([\\](?:[0-7])))|(?:([\\](?:[0-7])(?:[0-7])))|(?:([\\][0-3](?:[0-7])(?:[0-7])))))|(?:([\\][xX](?:(?:[0-9])|[A-Fa-f])(?:(?:[0-9])|[A-Fa-f])))|(?:((?:\?\?=)|(?:\?\?\()|(?:\?\?\))|(?:\?\?/)|(?:\?\?')|(?:\?\?<)|(?:\?\?>)|(?:\?\?!)|(?:\?\?\-)))|(?:([^'\n\\])))))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^'\n]*))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(([']['])|(?:(['][^'\n]*))[']))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]((((((?:\?))*)((?:([\\]([abfnrtv'"\?\\0e])))|(?:((?:([\\](?:[0-7])))|(?:([\\](?:[0-7])(?:[0-7])))|(?:([\\][0-3](?:[0-7])(?:[0-7])))))|(?:([\\][xX](?:(?:[0-9])|[A-Fa-f])(?:(?:[0-9])|[A-Fa-f])))|(?:((?:\?\?=)|(?:\?\?\()|(?:\?\?\))|(?:\?\?/)|(?:\?\?')|(?:\?\?<)|(?:\?\?>)|(?:\?\?!)|(?:\?\?\-)))))|(?:(((?:\?)(((?:\?))*)[^=\(\)/'<>!\-\\\?"\n])|((?:\?)[=\(\)/'<>!\-])))|(?:([^"\n\\])))*)(((?:\?))*)["]))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\(|\)|\[|\]|\{|\}"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:\?\?=)|(?:\?\?\()|(?:\?\?\))|(?:\?\?/)|(?:\?\?')|(?:\?\?<)|(?:\?\?>)|(?:\?\?!)|(?:\?\?\-)))|=|\+|\-|\*|/|%|\~|<|>|<<|>>|==|\+=|\-=|\*=|/=|%=|\&=|\|=|\^=|>=|<=|!=|>>=|<<=|\^|\&|\&\&|\||\|\||\?|:|,|!|\+\+|\-\-|\.|,"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:[0-9])+(?:[eE][\+\-]?(?:[0-9])+)?(?:(([uU][lL]?)|([lL][uU]?)))?))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(0[xX](?:(?:[0-9])|[A-Fa-f])+(?:(([uU][lL]?)|([lL][uU]?)))?))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((((?:[0-9])*[\.](?:[0-9])+)|((?:[0-9])+[\.](?:[0-9])*))(?:[eE][\+\-]?(?:[0-9])+)?[fFlL]?))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:[0-9])+(?:[eE][\+\-]?(?:[0-9])+)?(?:(([uU][lL]?)|([lL][uU]?)))?))|(?:(0[xX](?:(?:[0-9])|[A-Fa-f])+(?:(([uU][lL]?)|([lL][uU]?)))?))|(?:((((?:[0-9])*[\.](?:[0-9])+)|((?:[0-9])+[\.](?:[0-9])*))(?:[eE][\+\-]?(?:[0-9])+)?[fFlL]?)))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)))+))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\\"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)))+))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[0], regex: r#";"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 23, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\*]+"#, action: 24, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:[0-9])|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:[0-9]))))?))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 24, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(?:\*/))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\*"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf\\\n]+"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:[0-9])|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:[0-9]))))?))"#, action: 28, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\[^\n]"#, action: 24, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\\"#, action: 29, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 30, kind: Kind::Normal },
    ],
    eof: &[(0, 5), (1, 26), (2, 30)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        t::COMMENT_EOL => {
            state = EOL_COMMENT;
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
            l.add(t::PREPROCESSOR);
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
            let mut start: i32 = l.start_read;
            let mut end: i32 = (start + 1);
            while l.ch(end).is_whitespace() {
                end += 1;
            }
            end += (("include".chars().count() as i32) - 1);
            l.add_range(start, end, t::PREPROCESSOR);
            end = end + 1;
            start = end;
            while l.ch((end + 1)).is_whitespace() {
                end += 1;
            }
            l.add_range(start, end, t::WHITESPACE);
            l.add_range((end + 1), (l.marked - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        9 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        10 => {
            l.add(t::ERROR_CHAR);
            false
        }
        11 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        12 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        13 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        14 => {
            l.add(t::ERROR_STRING_DOUBLE);
            false
        }
        15 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        16 => {
            l.start = l.marked - 2;
            l.state = EOL_COMMENT;
            false
        }
        17 => {
            l.add(t::SEPARATOR);
            false
        }
        18 => {
            l.add(t::OPERATOR);
            false
        }
        19 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        20 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        21 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        22 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        23 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        24 => {
            false
        }
        25 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        26 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        27 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        28 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        29 => {
            l.add_range(l.start, l.start_read, t::COMMENT_EOL);
            true
        }
        30 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
