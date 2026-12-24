//! Guesses the language of a file (`FileTypeUtil`).

use crate::token_maker::*;

/// Patterns for file names. Names without wildcards are more important.
pub const FILE_FILTERS: &[(&str, &[&str])] = &[
    (SYNTAX_STYLE_ACTIONSCRIPT, &["*.as", "*.asc"]),
    (SYNTAX_STYLE_ASSEMBLER_6502, &["*.s"]),
    (SYNTAX_STYLE_ASSEMBLER_X86, &["*.asm"]),
    (SYNTAX_STYLE_BBCODE, &["*.bbc"]),
    (SYNTAX_STYLE_C, &["*.c"]),
    (SYNTAX_STYLE_CLOJURE, &["*.clj"]),
    (SYNTAX_STYLE_CPLUSPLUS, &["*.cpp", "*.cxx", "*.h", "*.hpp"]),
    (SYNTAX_STYLE_CSHARP, &["*.cs"]),
    (SYNTAX_STYLE_CSS, &["*.css"]),
    (SYNTAX_STYLE_CSV, &["*.csv"]),
    (SYNTAX_STYLE_D, &["*.d"]),
    (SYNTAX_STYLE_DART, &["*.dart"]),
    (SYNTAX_STYLE_DELPHI, &["*.pas"]),
    (SYNTAX_STYLE_DOCKERFILE, &["*.dockerfile", "Dockerfile"]),
    (SYNTAX_STYLE_DTD, &["*.dtd"]),
    (SYNTAX_STYLE_FORTRAN, &["*.f", "*.for", "*.fort", "*.f77", "*.f90"]),
    (SYNTAX_STYLE_GO, &["*.go"]),
    (SYNTAX_STYLE_GROOVY, &["*.groovy", "*.gradle", "*.grv", "*.gy", "*.gvy", "*.gsh"]),
    (SYNTAX_STYLE_HANDLEBARS, &["*.hbs", "*.handlebars"]),
    (SYNTAX_STYLE_HOSTS, &["hosts"]),
    (SYNTAX_STYLE_HTACCESS, &[".htaccess"]),
    (SYNTAX_STYLE_HTML, &["*.htm", "*.html"]),
    (SYNTAX_STYLE_INI, &["*.ini", ".editorconfig"]),
    (SYNTAX_STYLE_JAVA, &["*.java"]),
    (SYNTAX_STYLE_JAVASCRIPT, &["*.js", "*.jsx"]),
    (SYNTAX_STYLE_JSON_WITH_COMMENTS, &[".jshintrc", "tslint.json"]),
    (SYNTAX_STYLE_JSON, &["*.json"]),
    (SYNTAX_STYLE_JSP, &["*.jsp"]),
    (SYNTAX_STYLE_KOTLIN, &["*.kt", "*.kts"]),
    (SYNTAX_STYLE_LATEX, &["*.tex", "*.ltx", "*.latex"]),
    (SYNTAX_STYLE_LESS, &["*.less"]),
    (SYNTAX_STYLE_LISP, &["*.cl", "*.clisp", "*.el", "*.l", "*.lisp", "*.lsp", "*.ml"]),
    (SYNTAX_STYLE_LUA, &["*.lua"]),
    (SYNTAX_STYLE_MAKEFILE, &["Makefile", "makefile"]),
    (SYNTAX_STYLE_MARKDOWN, &["*.md"]),
    (SYNTAX_STYLE_MXML, &["*.mxml"]),
    (SYNTAX_STYLE_NSIS, &["*.nsi"]),
    (SYNTAX_STYLE_PERL, &["*.perl", "*.pl", "*.pm"]),
    (SYNTAX_STYLE_PHP, &["*.php"]),
    (SYNTAX_STYLE_PROPERTIES_FILE, &["*.properties"]),
    (SYNTAX_STYLE_PROTO, &["*.proto"]),
    (SYNTAX_STYLE_PYTHON, &["*.py"]),
    (SYNTAX_STYLE_RUBY, &["*.rb", "Vagrantfile"]),
    // not in the Java version
    (SYNTAX_STYLE_RUST, &["*.rs"]),
    (SYNTAX_STYLE_SAS, &["*.sas"]),
    (SYNTAX_STYLE_SCALA, &["*.scala"]),
    (SYNTAX_STYLE_SQL, &["*.sql"]),
    (SYNTAX_STYLE_TCL, &["*.tcl", "*.tk"]),
    (SYNTAX_STYLE_TYPESCRIPT, &["*.ts", "*.tsx"]),
    (SYNTAX_STYLE_UNIX_SHELL, &["*.sh", "*.?sh"]),
    (SYNTAX_STYLE_VISUAL_BASIC, &["*.vb"]),
    (SYNTAX_STYLE_WINDOWS_BATCH, &["*.bat", "*.cmd"]),
    (SYNTAX_STYLE_XML, &["*.xml", "*.xsl", "*.xsd", "*.xslt", "*.wsdl", "*.svg", "*.tmx", "*.pom", "*.manifest"]),
    (SYNTAX_STYLE_YAML, &["*.yml", "*.yaml"]),
];

/// Whether a name matches a pattern with `*` and `?`. Upper and lower case are the same.
pub fn matches_filter(name: &str, filter: &str) -> bool {
    fn matches(name: &[char], filter: &[char]) -> bool {
        match filter.split_first() {
            None => name.is_empty(),
            Some(('*', rest)) => (0..=name.len()).any(|i| matches(&name[i..], rest)),
            Some((f, rest)) => name.split_first().is_some_and(|(c, name)| (*f == '?' || c == f) && matches(name, rest)),
        }
    }
    let chars = |s: &str| s.to_lowercase().chars().collect::<Vec<_>>();
    matches(&chars(name), &chars(filter))
}

/// Syntax style for a file name. The extensions of backup files, e.g. `.bak`, are ignored.
pub fn style_for_file_name(name: &str) -> &'static str {
    style_for_file_name_with(strip_backup_extension(name), FILE_FILTERS)
}
/// Syntax style for a file name with own patterns.
pub fn style_for_file_name_with<'a>(name: &str, filters: &[(&'a str, &[&str])]) -> &'a str {
    let find = |exact: bool| filters.iter().find(|f| f.1.iter().any(|f| exact != f.contains(['*', '?']) && matches_filter(name, f)));
    find(true).or_else(|| find(false)).map_or(SYNTAX_STYLE_NONE, |f| f.0)
}

/// Guesses the syntax style from the first line, e.g. `#!/bin/sh`.
pub fn style_for_text(text: &str) -> &'static str {
    let line = text.split('\n').next().unwrap_or_default();
    if let Some(command) = line.strip_prefix("#!") {
        let mut words = command.split(' ');
        let mut program = words.next().unwrap_or_default();
        if program == "/usr/bin/env" {
            program = words.next().unwrap_or_default();
        }
        let styles = [
            ("sh", SYNTAX_STYLE_UNIX_SHELL),
            ("perl", SYNTAX_STYLE_PERL),
            ("php", SYNTAX_STYLE_PHP),
            ("python", SYNTAX_STYLE_PYTHON),
            ("lua", SYNTAX_STYLE_LUA),
            ("ruby", SYNTAX_STYLE_RUBY),
        ];
        return styles.iter().find(|s| program.ends_with(s.0)).map_or(SYNTAX_STYLE_NONE, |s| s.1);
    }
    if line.starts_with("<?xml") && line.ends_with("?>") {
        SYNTAX_STYLE_XML
    } else if line.get(..14).is_some_and(|l| l.eq_ignore_ascii_case("<!doctype html")) {
        SYNTAX_STYLE_HTML
    } else {
        SYNTAX_STYLE_NONE
    }
}

/// Removes `.bak`, `.old` and `.orig`.
pub fn strip_backup_extension(name: &str) -> &str {
    [".bak", ".old", ".orig"].iter().find_map(|e| name.strip_suffix(e)).unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles() {
        for (name, style) in [
            ("Foo.java", SYNTAX_STYLE_JAVA),
            ("foo.XML.bak", SYNTAX_STYLE_XML),
            ("tslint.json", SYNTAX_STYLE_JSON_WITH_COMMENTS),
            ("a.json", SYNTAX_STYLE_JSON),
            ("Dockerfile", SYNTAX_STYLE_DOCKERFILE),
            ("a.zsh", SYNTAX_STYLE_UNIX_SHELL),
            ("foo", SYNTAX_STYLE_NONE),
        ] {
            assert_eq!(style_for_file_name(name), style, "{name}");
        }
        for (text, style) in [
            ("#!/bin/bash\n", SYNTAX_STYLE_UNIX_SHELL),
            ("#!/usr/bin/env python -v", SYNTAX_STYLE_PYTHON),
            ("#!/usr/bin/perl -w\nfoo", SYNTAX_STYLE_PERL),
            ("<?xml version=\"1.0\"?>\n<a/>", SYNTAX_STYLE_XML),
            ("<!DOCTYPE html>", SYNTAX_STYLE_HTML),
            ("foo", SYNTAX_STYLE_NONE),
        ] {
            assert_eq!(style_for_text(text), style, "{text}");
        }
    }
}
