//! Splits lines of text into tokens (`TokenMaker`, `TokenMakerFactory`, `SyntaxConstants`).

use crate::lexer::{Grammar, Lexer};
use crate::modes;
use crate::token::{self as t, LineTokens, Token, TokenType};

/// Marks the token that is under the caret (`OccurrenceMarker`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OccurrenceMarker {
    /// Marks all tokens with the same type and text.
    Default,
    /// Marks the opening and closing tag; elements that need no closing tag are ignored.
    Html,
    /// Marks the opening and closing tag.
    Xml,
}

/// Beginning and end of a comment that fills the rest of the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineComment {
    pub start: &'static str,
    pub end: Option<&'static str>,
}

const fn comment(start: &'static str) -> Option<LineComment> {
    Some(LineComment { start, end: None })
}
const MARKUP_COMMENT: Option<LineComment> = Some(LineComment { start: "<!--", end: Some("-->") });

#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    Plain,
    /// curly braces, comments with `/*`
    C,
    Markup,
}

struct Language {
    style: &'static str,
    family: Family,
    comment: Option<LineComment>,
    tokenize: fn(&mut Lexer, TokenType),
}

fn run<V: Default>(l: &mut Lexer, initial: TokenType, g: &'static Grammar, init: fn(&mut Lexer, &mut V, TokenType), action: fn(&mut Lexer, &mut V, u16) -> bool) {
    let mut v = V::default();
    init(l, &mut v, initial);
    l.run(g, |l, a| action(l, &mut v, a));
}

macro_rules! languages {
    ($($(#[$m:meta])* $name:ident = $style:literal, $module:ident, $family:ident, $comment:expr;)*) => {
        $($(#[$m])* pub const $name: &str = $style;)*
        static LANGUAGES: &[Language] = &[$(Language {
            style: $style,
            family: Family::$family,
            comment: $comment,
            tokenize: |l, initial| run(l, initial, &modes::$module::GRAMMAR, modes::$module::init, modes::$module::action),
        }),*];
    };
}

languages! {
    /// No syntax highlighting; only web addresses are recognized.
    SYNTAX_STYLE_NONE = "text/plain", plain_text, Plain, None;
    SYNTAX_STYLE_ACTIONSCRIPT = "text/actionscript", action_script, C, comment("//");
    SYNTAX_STYLE_ASSEMBLER_X86 = "text/asm", assembler_x86, Plain, comment(";");
    SYNTAX_STYLE_ASSEMBLER_6502 = "text/asm6502", assembler6502, Plain, comment(";");
    SYNTAX_STYLE_BBCODE = "text/bbcode", bbcode, Markup, None;
    SYNTAX_STYLE_C = "text/c", c, C, comment("//");
    SYNTAX_STYLE_CLOJURE = "text/clojure", clojure, Plain, comment(";");
    SYNTAX_STYLE_CPLUSPLUS = "text/cpp", cpp, C, comment("//");
    SYNTAX_STYLE_CSHARP = "text/cs", csharp, C, comment("//");
    SYNTAX_STYLE_CSS = "text/css", css, C, Some(LineComment { start: "/*", end: Some("*/") });
    SYNTAX_STYLE_CSV = "text/csv", csv, Plain, None;
    SYNTAX_STYLE_D = "text/d", d, C, comment("//");
    SYNTAX_STYLE_DART = "text/dart", dart, C, comment("//");
    SYNTAX_STYLE_DELPHI = "text/delphi", delphi, Plain, comment("//");
    SYNTAX_STYLE_DOCKERFILE = "text/dockerfile", docker, Plain, comment("#");
    SYNTAX_STYLE_DTD = "text/dtd", dtd, Plain, None;
    SYNTAX_STYLE_FORTRAN = "text/fortran", fortran, Plain, comment("!");
    SYNTAX_STYLE_GO = "text/golang", go, C, comment("//");
    SYNTAX_STYLE_GROOVY = "text/groovy", groovy, C, comment("//");
    SYNTAX_STYLE_HANDLEBARS = "text/handlebars", handlebars, Markup, MARKUP_COMMENT;
    SYNTAX_STYLE_HOSTS = "text/hosts", hosts, Plain, comment("#");
    SYNTAX_STYLE_HTACCESS = "text/htaccess", htaccess, Plain, comment("#");
    SYNTAX_STYLE_HTML = "text/html", html, Markup, MARKUP_COMMENT;
    SYNTAX_STYLE_INI = "text/ini", ini, Plain, comment(";");
    SYNTAX_STYLE_JAVA = "text/java", java, C, comment("//");
    SYNTAX_STYLE_JAVASCRIPT = "text/javascript", javascript, C, comment("//");
    SYNTAX_STYLE_JSON = "text/json", json, C, None;
    SYNTAX_STYLE_JSP = "text/jsp", jsp, Markup, MARKUP_COMMENT;
    SYNTAX_STYLE_KOTLIN = "text/kotlin", kotlin, C, comment("//");
    SYNTAX_STYLE_LATEX = "text/latex", latex, Plain, comment("%");
    SYNTAX_STYLE_LISP = "text/lisp", lisp, Plain, comment(";");
    SYNTAX_STYLE_LUA = "text/lua", lua, Plain, comment("--");
    SYNTAX_STYLE_MAKEFILE = "text/makefile", makefile, Plain, comment("#");
    SYNTAX_STYLE_MARKDOWN = "text/markdown", markdown, Markup, None;
    SYNTAX_STYLE_MXML = "text/mxml", mxml, Markup, MARKUP_COMMENT;
    SYNTAX_STYLE_NSIS = "text/nsis", nsis, C, comment("#");
    SYNTAX_STYLE_PERL = "text/perl", perl, C, comment("#");
    SYNTAX_STYLE_PHP = "text/php", php, Markup, MARKUP_COMMENT;
    SYNTAX_STYLE_PROTO = "text/proto", proto, C, comment("//");
    SYNTAX_STYLE_PROPERTIES_FILE = "text/properties", properties_file, Plain, comment("#");
    SYNTAX_STYLE_PYTHON = "text/python", python, Plain, comment("#");
    SYNTAX_STYLE_RUBY = "text/ruby", ruby, Plain, comment("#");
    SYNTAX_STYLE_RUST = "text/rust", rust, C, comment("//");
    SYNTAX_STYLE_SAS = "text/sas", sas, Plain, comment("*");
    SYNTAX_STYLE_SCALA = "text/scala", scala, C, comment("//");
    SYNTAX_STYLE_SQL = "text/sql", sql, Plain, comment("--");
    SYNTAX_STYLE_TCL = "text/tcl", tcl, C, comment("#");
    SYNTAX_STYLE_TYPESCRIPT = "text/typescript", typescript, C, comment("//");
    SYNTAX_STYLE_VISUAL_BASIC = "text/vb", visual_basic, Plain, comment("'");
    SYNTAX_STYLE_XML = "text/xml", xml, Markup, MARKUP_COMMENT;
    SYNTAX_STYLE_YAML = "text/yaml", yaml, Plain, comment("#");
}
pub const SYNTAX_STYLE_JSON_WITH_COMMENTS: &str = "text/jshintrc";
pub const SYNTAX_STYLE_LESS: &str = "text/less";
pub const SYNTAX_STYLE_UNIX_SHELL: &str = "text/unix";
pub const SYNTAX_STYLE_WINDOWS_BATCH: &str = "text/bat";

static MORE_LANGUAGES: &[Language] = &[
    Language {
        style: SYNTAX_STYLE_JSON_WITH_COMMENTS,
        family: Family::C,
        comment: None,
        tokenize: |l, initial| {
            let mut v = modes::json::Vars { highlight_eol_comments: true };
            modes::json::init(l, &mut v, initial);
            l.run(&modes::json::GRAMMAR, |l, a| modes::json::action(l, &mut v, a));
        },
    },
    Language {
        style: SYNTAX_STYLE_LESS,
        family: Family::C,
        comment: comment("//"),
        tokenize: |l, initial| {
            let mut v = modes::css::Vars { highlighting_less: true, ..Default::default() };
            modes::css::init(l, &mut v, initial);
            l.run(&modes::css::GRAMMAR, |l, a| modes::css::action(l, &mut v, a));
        },
    },
    Language { style: SYNTAX_STYLE_UNIX_SHELL, family: Family::Plain, comment: comment("#"), tokenize: |l, initial| modes::unix_shell::tokenize(l, &mut Default::default(), initial) },
    Language { style: SYNTAX_STYLE_WINDOWS_BATCH, family: Family::Plain, comment: comment("rem "), tokenize: |l, initial| modes::windows_batch::tokenize(l, &mut Default::default(), initial) },
];

/// All syntax styles.
pub fn syntax_styles() -> Vec<&'static str> {
    let mut styles: Vec<&str> = LANGUAGES.iter().chain(MORE_LANGUAGES).map(|l| l.style).collect();
    styles.sort();
    styles
}

/// Indices of the languages within markup files.
const JS: usize = 1;
const CSS: usize = 2;
/// PHP in PHP files, or Handlebars
const THIRD: usize = 3;

/// Splits lines of one language into tokens, and knows some facts about the language.
#[derive(Clone, Copy)]
pub struct TokenMaker(&'static Language);

impl TokenMaker {
    /// Token maker for one of the constants `SYNTAX_STYLE_…`; plain text if the style is unknown.
    pub fn new(style: &str) -> TokenMaker {
        TokenMaker(LANGUAGES.iter().chain(MORE_LANGUAGES).find(|l| l.style == style).unwrap_or(&LANGUAGES[0]))
    }
    pub fn style(&self) -> &'static str {
        self.0.style
    }

    /// Splits a line. The initial type is the end type of the previous line, or `NULL` for the first one.
    pub fn tokenize(&self, line: &[char], initial_type: TokenType) -> LineTokens {
        let mut l = Lexer::new(line);
        (self.0.tokenize)(&mut l, initial_type);
        let mut r = l.finish();
        if self.style() == SYNTAX_STYLE_NONE {
            r.end_type = t::NULL;
        }
        r
    }
    /// Splits several lines.
    pub fn tokenize_text(&self, text: &str) -> Vec<LineTokens> {
        let mut state = t::NULL;
        text.split('\n')
            .map(|line| {
                let r = self.tokenize(&line.chars().collect::<Vec<_>>(), state);
                state = r.end_type;
                r
            })
            .collect()
    }

    /// Whether curly braces enclose blocks of code, so that they are indented automatically.
    pub fn curly_braces_denote_code_blocks(&self, language: usize) -> bool {
        match self.style() {
            SYNTAX_STYLE_HTML | SYNTAX_STYLE_HANDLEBARS | SYNTAX_STYLE_JSP => matches!(language, JS | CSS),
            SYNTAX_STYLE_PHP => matches!(language, JS | CSS | THIRD),
            SYNTAX_STYLE_SQL => true,
            _ => self.0.family == Family::C,
        }
    }
    /// Whether pressing Enter within a comment `/* … */` continues it.
    pub fn continues_comments(&self) -> bool {
        self.0.family == Family::C
    }
    pub fn is_markup_language(&self) -> bool {
        self.0.family == Family::Markup
    }
    /// Beginning and end of comments, for the action that toggles comments.
    pub fn line_comment(&self, language: usize) -> Option<LineComment> {
        match (self.style(), language) {
            (SYNTAX_STYLE_HTML | SYNTAX_STYLE_HANDLEBARS | SYNTAX_STYLE_JSP | SYNTAX_STYLE_PHP, JS) | (SYNTAX_STYLE_PHP, THIRD) => comment("//"),
            (SYNTAX_STYLE_HTML | SYNTAX_STYLE_HANDLEBARS | SYNTAX_STYLE_JSP | SYNTAX_STYLE_PHP, CSS) => Some(LineComment { start: "/*", end: Some("*/") }),
            (SYNTAX_STYLE_HANDLEBARS, THIRD) => Some(LineComment { start: "{{!--", end: Some("--}}") }),
            _ => self.0.comment,
        }
    }
    /// Whether other occurrences of a token are marked if the caret is in it.
    pub fn mark_occurrences_of(&self, token_type: TokenType) -> bool {
        let types: &[TokenType] = match self.style() {
            SYNTAX_STYLE_CSS => &[t::RESERVED_WORD],
            SYNTAX_STYLE_LESS => &[t::RESERVED_WORD, t::VARIABLE],
            SYNTAX_STYLE_CSV => &[t::IDENTIFIER, t::DATA_TYPE],
            SYNTAX_STYLE_DOCKERFILE => &[t::IDENTIFIER, t::RESERVED_WORD],
            SYNTAX_STYLE_DTD | SYNTAX_STYLE_JSON | SYNTAX_STYLE_JSON_WITH_COMMENTS | SYNTAX_STYLE_MXML | SYNTAX_STYLE_NONE => &[],
            SYNTAX_STYLE_HTML | SYNTAX_STYLE_HANDLEBARS | SYNTAX_STYLE_MARKDOWN | SYNTAX_STYLE_XML => &[t::MARKUP_TAG_NAME],
            SYNTAX_STYLE_HOSTS => &[t::RESERVED_WORD],
            SYNTAX_STYLE_JSP | SYNTAX_STYLE_PHP => &[t::FUNCTION, t::VARIABLE, t::MARKUP_TAG_NAME],
            SYNTAX_STYLE_MAKEFILE | SYNTAX_STYLE_SAS | SYNTAX_STYLE_RUBY | SYNTAX_STYLE_UNIX_SHELL | SYNTAX_STYLE_WINDOWS_BATCH => &[t::IDENTIFIER, t::VARIABLE],
            SYNTAX_STYLE_PERL => &[t::IDENTIFIER, t::FUNCTION, t::VARIABLE],
            _ if self.0.family == Family::C => &[t::IDENTIFIER, t::FUNCTION],
            _ => &[t::IDENTIFIER],
        };
        types.contains(&token_type)
    }
    pub fn occurrence_marker(&self) -> OccurrenceMarker {
        match self.style() {
            SYNTAX_STYLE_HTML | SYNTAX_STYLE_HANDLEBARS | SYNTAX_STYLE_JSP | SYNTAX_STYLE_MARKDOWN | SYNTAX_STYLE_PHP => OccurrenceMarker::Html,
            SYNTAX_STYLE_XML => OccurrenceMarker::Xml,
            _ => OccurrenceMarker::Default,
        }
    }
    /// Whether the line after a line that ends with this token is indented.
    pub fn should_indent_next_line_after(&self, line: &[char], token: Option<&Token>) -> bool {
        let Some(token) = token.filter(|k| k.len() == 1) else { return false };
        let c = line.get(token.range.start).copied().unwrap_or('\0');
        match self.style() {
            SYNTAX_STYLE_JSON | SYNTAX_STYLE_JSON_WITH_COMMENTS => matches!(c, '{' | '['),
            SYNTAX_STYLE_PYTHON => matches!(c, ':' | '\\'),
            SYNTAX_STYLE_SQL => false,
            _ => matches!(c, '{' | '(') && self.curly_braces_denote_code_blocks(token.language_index),
        }
    }
    /// Whether a char belongs to words, e.g. for a double-click.
    pub fn is_identifier_char(&self, language: usize, c: char) -> bool {
        let hyphens = match self.style() {
            SYNTAX_STYLE_CSS | SYNTAX_STYLE_LESS | SYNTAX_STYLE_CSV | SYNTAX_STYLE_JSP | SYNTAX_STYLE_MARKDOWN => true,
            SYNTAX_STYLE_HTML => language != JS,
            SYNTAX_STYLE_HANDLEBARS => matches!(language, 0 | CSS | THIRD),
            _ => false,
        };
        c.is_alphanumeric() || c == '_' || if hyphens { matches!(c, '-' | '.') } else { c == '$' }
    }
    /// Public type for an internal one at the end of a line, e.g. multi-line comment.
    pub fn standard_token_type(&self, token_type: TokenType) -> TokenType {
        match self.style() {
            SYNTAX_STYLE_CSS | SYNTAX_STYLE_LESS => modes::css::standard_type(token_type),
            SYNTAX_STYLE_CSV => modes::csv::standard_type(token_type),
            SYNTAX_STYLE_D => modes::d::standard_type(token_type),
            SYNTAX_STYLE_DART => modes::dart::standard_type(token_type),
            SYNTAX_STYLE_JAVASCRIPT => modes::javascript::standard_type(token_type),
            SYNTAX_STYLE_TYPESCRIPT => modes::typescript::standard_type(token_type),
            SYNTAX_STYLE_RUST => modes::rust::standard_type(token_type),
            _ => token_type,
        }
    }
}
