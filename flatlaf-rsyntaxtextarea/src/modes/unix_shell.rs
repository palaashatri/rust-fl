//! Generated from `UnixShellTokenMaker.java` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const OPERATORS: &str = "=|><&";
const SEPARATORS: &str = "()[]";
const SEPARATORS2: &str = ".,;";
const shellVariables: &str = "#-?$!*@_";
const IGNORE_CASE: bool = false;
const WORDS: &[(i32, &[&str])] = &[
    (t::RESERVED_WORD, &[
        "case", "do", "done", "elif", "else", "esac", "fi", "for", "if", "in", "select", "then", "until", "while",
    ]),
    (t::FUNCTION, &[
        "Mail", "addbib", "admin", "alias", "apropos", "ar", "at", "awk", "banner", "basename", "batch", "bg", "biff", "bin-mail",
        "binmail", "break", "cal", "calendar", "cancel", "cat", "cb", "cc", "cd", "cdc", "chdir", "checkeq", "checknr", "chfn",
        "chgrp", "chmod", "chown", "chsh", "clear", "cmp", "colcrt", "comb", "comm", "command", "compress", "continue", "cp", "cpio",
        "cpp", "crontab", "csh", "ctags", "curl", "cut", "cvs", "date", "dbx", "delta", "deroff", "df", "diff", "dtree",
        "du", "e", "echo", "ed", "edit", "enscript", "eqn", "error", "eval", "ex", "exec", "exit", "expand", "export",
        "expr", "false", "fc", "fg", "file", "find", "finger", "fmt", "fmt_mail", "fold", "ftp", "function", "gcore", "get",
        "getopts", "gprof", "grep", "groups", "gunzip", "gzip", "hashcheck", "hashmake", "head", "help", "history", "imake", "indent", "install",
        "jobs", "join", "kill", "last", "ld", "leave", "less", "let", "lex", "lint", "ln", "login", "look", "lookbib",
        "lorder", "lp", "lpq", "lpr", "lprm", "ls", "mail", "make", "man", "md", "mesg", "mkdir", "mkstr", "more",
        "mount", "mv", "nawk", "neqn", "nice", "nm", "nroff", "od", "page", "passwd", "paste", "pr", "print", "printenv",
        "printf", "prof", "prs", "prt", "ps", "ptx", "pwd", "quota", "ranlib", "rcp", "rcs", "rcsdiff", "read", "readonly",
        "red", "return", "rev", "rlogin", "rm", "rmdel", "rmdir", "roffbib", "rsh", "rup", "ruptime", "rusers", "rwall", "rwho",
        "sact", "sccs", "sccsdiff", "script", "sed", "set", "setgroups", "setsenv", "sh", "shift", "size", "sleep", "sort", "sortbib",
        "spell", "split", "ssh", "strings", "strip", "stty", "su", "sudo", "symorder", "tabs", "tail", "talk", "tar", "tbl",
        "tee", "telnet", "test", "tftp", "time", "times", "touch", "trap", "troff", "true", "tsort", "tty", "type", "typeset",
        "ue", "ul", "ulimit", "umask", "unalias", "uncompress", "unexpand", "unget", "unifdef", "uniq", "units", "unset", "uptime", "users",
        "uucp", "uudecode", "uuencode", "uulog", "uuname", "uusend", "uux", "vacation", "val", "vedit", "vgrind", "vi", "view", "vtroff",
        "w", "wait", "wall", "wc", "what", "whatis", "whence", "whereis", "which", "who", "whoami", "write", "xargs", "xstr",
        "yacc", "yes", "zcat",
    ]),
];

#[derive(Default)]
pub(crate) struct Vars {
    current_token_start: i32,
    current_token_type: i32,
    var_type: i32,
}

fn add_token(l: &mut Lexer, start: i32, end: i32, token_type: i32) {
    l.add_word(start, end, token_type, WORDS, IGNORE_CASE);
}

pub(crate) fn tokenize(l: &mut Lexer, v: &mut Vars, start_token_type: i32) {
    let mut offset: i32 = 0;
    let mut count: i32 = l.len();
    let mut end: i32 = (offset + count);
    v.current_token_start = offset;
    v.current_token_type = start_token_type;
    let mut backslash: bool = false;
    let mut i: i32 = offset;
    while i < end {
        let mut c: char = l.ch(i);
        's1: {
            match v.current_token_type {
                t::NULL => {
                    v.current_token_start = i;
                    's2: {
                        match c {
                            ' ' | '\t' => {
                                v.current_token_type = t::WHITESPACE;
                            }
                            '`' => {
                                if backslash {
                                    add_token(l, v.current_token_start, i, t::IDENTIFIER);
                                    backslash = false;
                                } else {
                                    v.current_token_type = t::LITERAL_BACKQUOTE;
                                }
                            }
                            '"' => {
                                if backslash {
                                    add_token(l, v.current_token_start, i, t::IDENTIFIER);
                                    backslash = false;
                                } else {
                                    v.current_token_type = t::LITERAL_STRING_DOUBLE_QUOTE;
                                }
                            }
                            '\'' => {
                                if backslash {
                                    add_token(l, v.current_token_start, i, t::IDENTIFIER);
                                    backslash = false;
                                } else {
                                    v.current_token_type = t::LITERAL_CHAR;
                                }
                            }
                            '\\' => {
                                add_token(l, v.current_token_start, i, t::IDENTIFIER);
                                v.current_token_type = t::NULL;
                                backslash = !backslash;
                            }
                            '$' => {
                                if backslash {
                                    add_token(l, v.current_token_start, i, t::IDENTIFIER);
                                    backslash = false;
                                } else {
                                    v.current_token_type = t::VARIABLE;
                                }
                            }
                            '#' => {
                                backslash = false;
                                v.current_token_type = t::COMMENT_EOL;
                            }
                            _ => {
                                if c.is_ascii_digit() {
                                    v.current_token_type = t::LITERAL_NUMBER_DECIMAL_INT;
                                    break 's2;
                                } else {
                                    if ((c.is_ascii_alphabetic() || c == '/') || c == '_') {
                                        v.current_token_type = t::IDENTIFIER;
                                        break 's2;
                                    }
                                }
                                let mut index_of: i32 = char_index(OPERATORS, c);
                                if index_of > -1 {
                                    add_token(l, v.current_token_start, i, t::OPERATOR);
                                    v.current_token_type = t::NULL;
                                    break 's2;
                                }
                                index_of = char_index(SEPARATORS, c);
                                if index_of > -1 {
                                    add_token(l, v.current_token_start, i, t::SEPARATOR);
                                    v.current_token_type = t::NULL;
                                    break 's2;
                                }
                                index_of = char_index(SEPARATORS2, c);
                                if index_of > -1 {
                                    add_token(l, v.current_token_start, i, t::IDENTIFIER);
                                    v.current_token_type = t::NULL;
                                    break 's2;
                                } else {
                                    v.current_token_type = t::IDENTIFIER;
                                    break 's2;
                                }
                            }
                        }
                    }
                }
                t::WHITESPACE => {
                    's3: {
                        match c {
                            ' ' | '\t' => {
                            }
                            '\\' => {
                                add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                                add_token(l, i, i, t::IDENTIFIER);
                                v.current_token_type = t::NULL;
                                backslash = true;
                            }
                            '`' => {
                                add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                                v.current_token_start = i;
                                v.current_token_type = t::LITERAL_BACKQUOTE;
                                backslash = false;
                            }
                            '"' => {
                                add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                                v.current_token_start = i;
                                v.current_token_type = t::LITERAL_STRING_DOUBLE_QUOTE;
                                backslash = false;
                            }
                            '\'' => {
                                add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                                v.current_token_start = i;
                                v.current_token_type = t::LITERAL_CHAR;
                                backslash = false;
                            }
                            '$' => {
                                add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                                v.current_token_start = i;
                                v.current_token_type = t::VARIABLE;
                                backslash = false;
                            }
                            '#' => {
                                add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                                v.current_token_start = i;
                                v.current_token_type = t::COMMENT_EOL;
                            }
                            _ => {
                                add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                                v.current_token_start = i;
                                if c.is_ascii_digit() {
                                    v.current_token_type = t::LITERAL_NUMBER_DECIMAL_INT;
                                    break 's3;
                                } else {
                                    if ((c.is_ascii_alphabetic() || c == '/') || c == '_') {
                                        v.current_token_type = t::IDENTIFIER;
                                        break 's3;
                                    }
                                }
                                let mut index_of: i32 = char_index(OPERATORS, c);
                                if index_of > -1 {
                                    add_token(l, i, i, t::OPERATOR);
                                    v.current_token_type = t::NULL;
                                    break 's3;
                                }
                                index_of = char_index(SEPARATORS, c);
                                if index_of > -1 {
                                    add_token(l, i, i, t::SEPARATOR);
                                    v.current_token_type = t::NULL;
                                    break 's3;
                                }
                                index_of = char_index(SEPARATORS2, c);
                                if index_of > -1 {
                                    add_token(l, i, i, t::IDENTIFIER);
                                    v.current_token_type = t::NULL;
                                    break 's3;
                                } else {
                                    v.current_token_type = t::IDENTIFIER;
                                }
                            }
                        }
                    }
                }
                t::LITERAL_NUMBER_DECIMAL_INT => {
                    's5: {
                        match c {
                            ' ' | '\t' => {
                                add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                v.current_token_start = i;
                                v.current_token_type = t::WHITESPACE;
                            }
                            '`' => {
                                add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                v.current_token_start = i;
                                v.current_token_type = t::LITERAL_BACKQUOTE;
                                backslash = false;
                            }
                            '"' => {
                                add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                v.current_token_start = i;
                                v.current_token_type = t::LITERAL_STRING_DOUBLE_QUOTE;
                                backslash = false;
                            }
                            '\'' => {
                                add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                v.current_token_start = i;
                                v.current_token_type = t::LITERAL_CHAR;
                                backslash = false;
                            }
                            '$' => {
                                add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                v.current_token_start = i;
                                v.current_token_type = t::VARIABLE;
                                backslash = false;
                            }
                            '\\' => {
                                add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                add_token(l, i, i, t::IDENTIFIER);
                                v.current_token_type = t::NULL;
                                backslash = true;
                            }
                            _ => {
                                if c.is_ascii_digit() {
                                    break 's5;
                                }
                                let mut index_of: i32 = char_index(OPERATORS, c);
                                if index_of > -1 {
                                    add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                    add_token(l, i, i, t::OPERATOR);
                                    v.current_token_type = t::NULL;
                                    break 's5;
                                }
                                index_of = char_index(SEPARATORS, c);
                                if index_of > -1 {
                                    add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                    add_token(l, i, i, t::SEPARATOR);
                                    v.current_token_type = t::NULL;
                                    break 's5;
                                }
                                index_of = char_index(SEPARATORS2, c);
                                if index_of > -1 {
                                    add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                    add_token(l, i, i, t::IDENTIFIER);
                                    v.current_token_type = t::NULL;
                                    break 's5;
                                }
                                add_token(l, v.current_token_start, (i - 1), t::LITERAL_NUMBER_DECIMAL_INT);
                                i -= 1;
                                v.current_token_type = t::NULL;
                            }
                        }
                    }
                }
                t::VARIABLE => {
                    if c == '{' {
                        while { i += 1; i } < end {
                            if l.ch(i) == '}' {
                                add_token(l, v.current_token_start, i, t::VARIABLE);
                                v.current_token_type = t::NULL;
                                break;
                            }
                        }
                        if i == end {
                            add_token(l, v.current_token_start, (end - 1), t::VARIABLE);
                            v.current_token_type = t::NULL;
                        }
                        break 's1;
                    }
                    while i < end {
                        c = l.ch(i);
                        if !c.is_ascii_alphanumeric() && char_index(shellVariables, c) == -1 && c != '_' {
                            add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                            i -= 1;
                            v.current_token_type = t::NULL;
                            break;
                        }
                        i += 1;
                    }
                    if i == end {
                        add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                        v.current_token_type = t::NULL;
                    }
                }
                t::COMMENT_EOL => {
                    if c == '!' {
                        v.current_token_type = t::PREPROCESSOR;
                    }
                    i = end - 1;
                    add_token(l, v.current_token_start, i, v.current_token_type);
                    v.current_token_type = t::NULL;
                }
                t::LITERAL_CHAR => {
                    if c == '\\' {
                        backslash = !backslash;
                    } else {
                        if c == '\'' && !backslash {
                            add_token(l, v.current_token_start, i, t::LITERAL_CHAR);
                            v.current_token_start = i + 1;
                            v.current_token_type = t::NULL;
                        }
                        backslash = false;
                    }
                }
                t::LITERAL_BACKQUOTE => {
                    's6: {
                        match c {
                            '\\' => {
                                backslash = !backslash;
                            }
                            '`' => {
                                if !backslash {
                                    add_token(l, v.current_token_start, i, t::LITERAL_BACKQUOTE);
                                    v.current_token_type = t::NULL;
                                    break 's6;
                                }
                                backslash = false;
                            }
                            '$' => {
                                if backslash {
                                    backslash = false;
                                    break 's6;
                                }
                                add_token(l, v.current_token_start, (i - 1), t::LITERAL_BACKQUOTE);
                                v.current_token_type = t::VARIABLE;
                                v.current_token_start = i;
                                if i < (end - 1) && l.ch((i + 1)) == '{' {
                                    i += 1;
                                    while { i += 1; i } < end {
                                        if l.ch(i) == '}' {
                                            add_token(l, v.current_token_start, i, t::VARIABLE);
                                            i += 1;
                                            if i < end {
                                                c = l.ch(i);
                                                if c == '`' {
                                                    add_token(l, i, i, t::LITERAL_BACKQUOTE);
                                                    v.current_token_type = t::NULL;
                                                    break;
                                                } else {
                                                    v.current_token_start = i;
                                                    v.current_token_type = t::LITERAL_BACKQUOTE;
                                                    i -= 1;
                                                    break;
                                                }
                                            } else {
                                                v.current_token_start = i;
                                                v.current_token_type = t::LITERAL_BACKQUOTE;
                                                break;
                                            }
                                        }
                                    }
                                    if i == end {
                                        add_token(l, v.current_token_start, (end - 1), t::VARIABLE);
                                        v.current_token_start = end;
                                        v.current_token_type = t::LITERAL_BACKQUOTE;
                                        break 's6;
                                    }
                                }
                                if (v.current_token_type == t::NULL || v.current_token_type == t::LITERAL_BACKQUOTE) {
                                    break 's6;
                                }
                                while { i += 1; i } < end {
                                    c = l.ch(i);
                                    if !c.is_ascii_alphanumeric() && char_index(shellVariables, c) == -1 && c != '_' {
                                        add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                                        if c == '`' {
                                            add_token(l, i, i, t::LITERAL_BACKQUOTE);
                                            v.current_token_type = t::NULL;
                                            break;
                                        } else {
                                            v.current_token_start = i;
                                            v.current_token_type = t::LITERAL_BACKQUOTE;
                                            i -= 1;
                                            break;
                                        }
                                    }
                                }
                                if i == end {
                                    add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                                    v.current_token_start = i;
                                    v.current_token_type = t::LITERAL_BACKQUOTE;
                                }
                            }
                            _ => {
                                backslash = false;
                            }
                        }
                    }
                }
                t::LITERAL_STRING_DOUBLE_QUOTE => {
                    's7: {
                        match c {
                            '\\' => {
                                backslash = !backslash;
                            }
                            '"' => {
                                if !backslash {
                                    add_token(l, v.current_token_start, i, t::LITERAL_STRING_DOUBLE_QUOTE);
                                    v.current_token_type = t::NULL;
                                    break 's7;
                                }
                                backslash = false;
                            }
                            '$' => {
                                if backslash {
                                    backslash = false;
                                    break 's7;
                                }
                                add_token(l, v.current_token_start, (i - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
                                v.current_token_type = t::VARIABLE;
                                v.current_token_start = i;
                                if i < (end - 1) && l.ch((i + 1)) == '{' {
                                    i += 1;
                                    while { i += 1; i } < end {
                                        if l.ch(i) == '}' {
                                            add_token(l, v.current_token_start, i, t::VARIABLE);
                                            i += 1;
                                            if i < end {
                                                c = l.ch(i);
                                                if c == '"' {
                                                    add_token(l, i, i, t::LITERAL_STRING_DOUBLE_QUOTE);
                                                    v.current_token_type = t::NULL;
                                                    break;
                                                } else {
                                                    v.current_token_start = i;
                                                    v.current_token_type = t::LITERAL_STRING_DOUBLE_QUOTE;
                                                    i -= 1;
                                                    break;
                                                }
                                            } else {
                                                v.current_token_start = i;
                                                v.current_token_type = t::LITERAL_STRING_DOUBLE_QUOTE;
                                                break;
                                            }
                                        }
                                    }
                                    if i == end {
                                        add_token(l, v.current_token_start, (end - 1), t::VARIABLE);
                                        v.current_token_start = end;
                                        v.current_token_type = t::LITERAL_STRING_DOUBLE_QUOTE;
                                        break 's7;
                                    }
                                }
                                if (v.current_token_type == t::NULL || v.current_token_type == t::LITERAL_STRING_DOUBLE_QUOTE) {
                                    break 's7;
                                }
                                while { i += 1; i } < end {
                                    c = l.ch(i);
                                    if !c.is_ascii_alphanumeric() && char_index(shellVariables, c) == -1 && c != '_' {
                                        add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                                        if c == '"' {
                                            add_token(l, i, i, t::LITERAL_STRING_DOUBLE_QUOTE);
                                            v.current_token_type = t::NULL;
                                            break;
                                        } else {
                                            v.current_token_start = i;
                                            v.current_token_type = t::LITERAL_STRING_DOUBLE_QUOTE;
                                            i -= 1;
                                            break;
                                        }
                                    }
                                }
                                if i == end {
                                    add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                                    v.current_token_start = i;
                                    v.current_token_type = t::LITERAL_STRING_DOUBLE_QUOTE;
                                }
                            }
                            _ => {
                                backslash = false;
                            }
                        }
                    }
                }
                _ => {
                    's4: {
                        match c {
                            ' ' | '\t' => {
                                add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                v.current_token_start = i;
                                v.current_token_type = t::WHITESPACE;
                            }
                            '/' => {
                                add_token(l, v.current_token_start, i, t::IDENTIFIER);
                                v.current_token_start = i + 1;
                                v.current_token_type = t::NULL;
                            }
                            '`' => {
                                add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                v.current_token_start = i;
                                v.current_token_type = t::LITERAL_BACKQUOTE;
                                backslash = false;
                            }
                            '"' => {
                                add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                v.current_token_start = i;
                                v.current_token_type = t::LITERAL_STRING_DOUBLE_QUOTE;
                                backslash = false;
                            }
                            '\'' => {
                                add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                v.current_token_start = i;
                                v.current_token_type = t::LITERAL_CHAR;
                                backslash = false;
                            }
                            '\\' => {
                                add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                add_token(l, i, i, t::IDENTIFIER);
                                v.current_token_type = t::NULL;
                                backslash = true;
                            }
                            '$' => {
                                add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                v.current_token_start = i;
                                v.current_token_type = t::VARIABLE;
                                backslash = false;
                            }
                            '=' => {
                                add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                                add_token(l, i, i, t::OPERATOR);
                                v.current_token_type = t::NULL;
                            }
                            _ => {
                                if ((c.is_ascii_alphanumeric() || c == '/') || c == '_') {
                                    break 's4;
                                }
                                let mut index_of: i32 = char_index(OPERATORS, c);
                                if index_of > -1 {
                                    add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                    add_token(l, i, i, t::OPERATOR);
                                    v.current_token_type = t::NULL;
                                    break 's4;
                                }
                                index_of = char_index(SEPARATORS, c);
                                if index_of > -1 {
                                    add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                    add_token(l, i, i, t::SEPARATOR);
                                    v.current_token_type = t::NULL;
                                    break 's4;
                                }
                                index_of = char_index(SEPARATORS2, c);
                                if index_of > -1 {
                                    add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                    add_token(l, i, i, t::IDENTIFIER);
                                    v.current_token_type = t::NULL;
                                    break 's4;
                                }
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
    match v.current_token_type {
        t::LITERAL_BACKQUOTE | t::LITERAL_STRING_DOUBLE_QUOTE | t::LITERAL_CHAR => {
            add_token(l, v.current_token_start, (end - 1), v.current_token_type);
        }
        t::NULL => {
            l.add_null_token();
        }
        _ => {
            add_token(l, v.current_token_start, (end - 1), v.current_token_type);
            l.add_null_token();
        }
    }
}
