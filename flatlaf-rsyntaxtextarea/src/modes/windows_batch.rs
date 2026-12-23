//! Generated from `WindowsBatchTokenMaker.java` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const BRACKET_VAR: i32 = 0;
const TILDE_VAR: i32 = 1;
const NORMAL_VAR: i32 = 2;
const DOUBLE_PERCENT_VAR: i32 = 3;
const OPERATORS: &str = "@:*<>=?";
const IGNORE_CASE: bool = true;
const WORDS: &[(i32, &[&str])] = &[
    (t::RESERVED_WORD, &[
        "ansi.sys", "append", "arp", "assign", "assoc", "at", "attrib", "break", "cacls", "call", "cd", "chcp", "chdir", "chkdsk",
        "chknfts", "choice", "cls", "cmd", "color", "comp", "compact", "control", "convert", "copy", "ctty", "date", "debug", "defrag",
        "del", "deltree", "dir", "diskcomp", "diskcopy", "do", "doskey", "dosshell", "drivparm", "echo", "edit", "edlin", "emm386", "erase",
        "exist", "exit", "expand", "extract", "fasthelp", "fc", "fdisk", "find", "for", "format", "ftp", "goto", "graftabl", "help",
        "if", "ifshlp.sys", "in", "ipconfig", "keyb", "kill", "label", "lh", "loadfix", "loadhigh", "lock", "md", "mem", "mkdir",
        "mklink", "mode", "more", "move", "msav", "mscdex", "msd", "nbtstat", "net", "netstat", "nlsfunc", "not", "nslookup", "path",
        "pathping", "pause", "ping", "popd", "power", "print", "prompt", "pushd", "qbasic", "rd", "ren", "rename", "rmdir", "route",
        "sc", "scandisk", "scandreg", "set", "setver", "setx", "share", "shift", "shutdown", "smartdrv", "sort", "start", "subset", "switches",
        "sys", "time", "tracert", "tree", "type", "undelete", "unformat", "unlock", "ver", "verify", "vol", "xcopy",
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
    let mut i: i32 = offset;
    while i < end {
        let mut c: char = l.ch(i);
        match v.current_token_type {
            t::NULL => {
                v.current_token_start = i;
                's2: {
                    match c {
                        ' ' | '\t' => {
                            v.current_token_type = t::WHITESPACE;
                        }
                        '"' => {
                            v.current_token_type = t::ERROR_STRING_DOUBLE;
                        }
                        '%' => {
                            v.current_token_type = t::VARIABLE;
                        }
                        '(' | ')' => {
                            add_token(l, v.current_token_start, i, t::SEPARATOR);
                            v.current_token_type = t::NULL;
                        }
                        ',' | ';' => {
                            add_token(l, v.current_token_start, i, t::IDENTIFIER);
                            v.current_token_type = t::NULL;
                        }
                        ':' => {
                            if l.tokens.is_empty() {
                                if i < (end - 1) && l.ch((i + 1)) == ':' {
                                    v.current_token_type = t::COMMENT_EOL;
                                } else {
                                    v.current_token_type = t::PREPROCESSOR;
                                }
                            } else {
                                v.current_token_type = t::IDENTIFIER;
                            }
                        }
                        _ => {
                            if (c.is_ascii_alphanumeric() || c == '\\') {
                                v.current_token_type = t::IDENTIFIER;
                                break 's2;
                            }
                            let mut index_of: i32 = char_index(OPERATORS, c);
                            if index_of > -1 {
                                add_token(l, v.current_token_start, i, t::OPERATOR);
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
                        '"' => {
                            add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                            v.current_token_start = i;
                            v.current_token_type = t::ERROR_STRING_DOUBLE;
                        }
                        '%' => {
                            add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                            v.current_token_start = i;
                            v.current_token_type = t::VARIABLE;
                        }
                        '(' | ')' => {
                            add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                            add_token(l, i, i, t::SEPARATOR);
                            v.current_token_type = t::NULL;
                        }
                        ',' | ';' => {
                            add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                            add_token(l, i, i, t::IDENTIFIER);
                            v.current_token_type = t::NULL;
                        }
                        ':' => {
                            add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                            v.current_token_start = i;
                            if (l.tokens.len() == 1) {
                                if i < (end - 1) && l.ch((i + 1)) == ':' {
                                    v.current_token_type = t::COMMENT_EOL;
                                } else {
                                    v.current_token_type = t::PREPROCESSOR;
                                }
                            } else {
                                v.current_token_type = t::IDENTIFIER;
                            }
                        }
                        _ => {
                            add_token(l, v.current_token_start, (i - 1), t::WHITESPACE);
                            v.current_token_start = i;
                            if (c.is_ascii_alphanumeric() || c == '\\') {
                                v.current_token_type = t::IDENTIFIER;
                                break 's3;
                            }
                            let mut index_of: i32 = char_index(OPERATORS, c);
                            if index_of > -1 {
                                add_token(l, v.current_token_start, i, t::OPERATOR);
                                v.current_token_type = t::NULL;
                                break 's3;
                            } else {
                                v.current_token_type = t::IDENTIFIER;
                            }
                        }
                    }
                }
            }
            t::COMMENT_EOL => {
                i = end - 1;
                add_token(l, v.current_token_start, i, t::COMMENT_EOL);
                v.current_token_type = t::NULL;
            }
            t::PREPROCESSOR => {
                i = end - 1;
                add_token(l, v.current_token_start, i, t::PREPROCESSOR);
                v.current_token_type = t::NULL;
            }
            t::ERROR_STRING_DOUBLE => {
                if c == '"' {
                    add_token(l, v.current_token_start, i, t::LITERAL_STRING_DOUBLE_QUOTE);
                    v.current_token_start = i + 1;
                    v.current_token_type = t::NULL;
                }
            }
            t::VARIABLE => {
                if i == (v.current_token_start + 1) {
                    v.var_type = NORMAL_VAR;
                    's5: {
                        match c {
                            '{' => {
                                v.var_type = BRACKET_VAR;
                            }
                            '~' => {
                                v.var_type = TILDE_VAR;
                            }
                            '%' => {
                                v.var_type = DOUBLE_PERCENT_VAR;
                            }
                            _ => {
                                if ((c.is_ascii_alphabetic() || c == '_') || c == ' ') {
                                    break 's5;
                                } else {
                                    if c.is_ascii_digit() {
                                        add_token(l, v.current_token_start, i, t::VARIABLE);
                                        v.current_token_type = t::NULL;
                                        break 's5;
                                    } else {
                                        add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                                        i -= 1;
                                        v.current_token_type = t::NULL;
                                        break 's5;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    match v.var_type {
                        BRACKET_VAR => {
                            if c == '}' {
                                add_token(l, v.current_token_start, i, t::VARIABLE);
                                v.current_token_type = t::NULL;
                            }
                        }
                        TILDE_VAR => {
                            if !c.is_ascii_alphanumeric() {
                                add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                                i -= 1;
                                v.current_token_type = t::NULL;
                            }
                        }
                        DOUBLE_PERCENT_VAR => {
                            if c == '%' {
                                if i < (end - 1) && l.ch((i + 1)) == '%' {
                                    i += 1;
                                    add_token(l, v.current_token_start, i, t::VARIABLE);
                                    v.current_token_type = t::NULL;
                                }
                            } else {
                                if !c.is_ascii_alphanumeric() && c != ':' && c != '~' && c != ',' && c != '-' {
                                    add_token(l, v.current_token_start, (i - 1), t::VARIABLE);
                                    v.current_token_type = t::NULL;
                                    i -= 1;
                                }
                            }
                        }
                        _ => {
                            if c == '%' {
                                add_token(l, v.current_token_start, i, t::VARIABLE);
                                v.current_token_type = t::NULL;
                            }
                        }
                    }
                }
            }
            _ => {
                's4: {
                    match c {
                        ' ' | '\t' => {
                            if (i - v.current_token_start) == 3 && (l.ch((i - 3)) == 'r' || l.ch((i - 3)) == 'R') && (l.ch((i - 2)) == 'e' || l.ch((i - 2)) == 'E') && (l.ch((i - 1)) == 'm' || l.ch((i - 1)) == 'M') {
                                v.current_token_type = t::COMMENT_EOL;
                                break 's4;
                            }
                            add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                            v.current_token_start = i;
                            v.current_token_type = t::WHITESPACE;
                        }
                        '"' => {
                            add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                            v.current_token_start = i;
                            v.current_token_type = t::ERROR_STRING_DOUBLE;
                        }
                        '%' => {
                            add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                            v.current_token_start = i;
                            v.current_token_type = t::VARIABLE;
                        }
                        '\\' => {
                            if (i - v.current_token_start) == 3 && (l.ch((i - 3)) == 'r' || l.ch((i - 3)) == 'R') && (l.ch((i - 2)) == 'e' || l.ch((i - 2)) == 'E') && (l.ch((i - 1)) == 'm' || l.ch((i - 1)) == 'M') {
                                v.current_token_type = t::COMMENT_EOL;
                            }
                        }
                        '.' | '_' => {
                        }
                        '(' | ')' => {
                            add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                            add_token(l, i, i, t::SEPARATOR);
                            v.current_token_type = t::NULL;
                        }
                        ',' | ';' => {
                            add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                            add_token(l, i, i, t::IDENTIFIER);
                            v.current_token_type = t::NULL;
                        }
                        _ => {
                            if (c.is_ascii_alphanumeric() || c == '\\') {
                                break 's4;
                            }
                            let mut index_of: i32 = char_index(OPERATORS, c);
                            if index_of > -1 {
                                add_token(l, v.current_token_start, (i - 1), t::IDENTIFIER);
                                add_token(l, i, i, t::OPERATOR);
                                v.current_token_type = t::NULL;
                                break 's4;
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
    if v.current_token_type != t::NULL {
        if (end - v.current_token_start) == 3 && (l.ch((end - 3)) == 'r' || l.ch((end - 3)) == 'R') && (l.ch((end - 2)) == 'e' || l.ch((end - 2)) == 'E') && (l.ch((end - 1)) == 'm' || l.ch((end - 1)) == 'M') {
            v.current_token_type = t::COMMENT_EOL;
        }
        add_token(l, v.current_token_start, (end - 1), v.current_token_type);
    }
    l.add_null_token();
}
