//! Sources of completions (`CompletionProvider`, `DefaultCompletionProvider` and `LanguageAwareCompletionProvider`).

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::io;
use std::path::Path;
use std::rc::Rc;

use flatlaf::swing::text::view_to_model;
use flatlaf::{Component, Point};

use super::completion::{compare_ignore_case, Completion, Parameter};
use crate::text_area::ToolTipSupplier;
use crate::token::{self, TokenType};
use crate::{xml, RSyntaxTextArea};

/// Chars around and between the parameters of functions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParameterSyntax {
    pub start: char,
    pub separator: String,
    pub end: Option<char>,
}

/// Returns the values that are shown for a parameter.
pub type ParameterChoicesProvider = Rc<dyn Fn(Component, &Parameter) -> Vec<Rc<Completion>>>;

/// Finds completions for the text at the caret.
pub trait CompletionProvider {
    /// The part of a completion that was already entered; `None` if there are no completions at the caret.
    fn already_entered_text(&self, c: Component) -> Option<String>;
    /// Completions for the text before the caret.
    fn completions(&self, c: Component) -> Vec<Rc<Completion>>;
    /// Completions for the word at a location, e.g. for tooltips.
    fn completions_at(&self, _c: Component, _p: Point) -> Vec<Rc<Completion>> {
        Vec::new()
    }
    /// Completions with this input text, ignoring case.
    fn completions_by_input_text(&self, _text: &str) -> Vec<Rc<Completion>> {
        Vec::new()
    }
    /// Functions with the name before the bracket at the caret.
    fn parameterized_completions(&self, _c: Component) -> Vec<Rc<Completion>> {
        Vec::new()
    }
    fn parameter_syntax(&self) -> Option<ParameterSyntax> {
        None
    }
    fn parameter_choices(&self) -> Option<ParameterChoicesProvider> {
        None
    }
    /// Whether completions are shown automatically for the char before the caret.
    fn is_auto_activate_okay(&self, _c: Component) -> bool {
        false
    }
}

/// A function that shows information about the word at the mouse location; for [`RSyntaxTextArea::set_tool_tip_supplier`].
pub fn tool_tip_supplier(provider: Rc<dyn CompletionProvider>) -> ToolTipSupplier {
    Rc::new(move |a, p| provider.completions_at(a.component(), p).first().and_then(|c| c.tool_tip_text()))
}

pub(crate) struct ProviderData {
    /// sorted by input text
    completions: RefCell<Vec<Rc<Completion>>>,
    parent: RefCell<Option<Rc<dyn CompletionProvider>>>,
    syntax: RefCell<Option<ParameterSyntax>>,
    choices: RefCell<Option<ParameterChoicesProvider>>,
    activate_after_letters: Cell<bool>,
    activation_chars: RefCell<String>,
    word_chars: RefCell<Rc<dyn Fn(char) -> bool>>,
}

impl ProviderData {
    pub fn syntax(&self) -> Option<ParameterSyntax> {
        self.syntax.borrow().clone()
    }
}

/// A list of completions. The entered text is the word before the caret. Clones have the same list.
#[derive(Clone)]
pub struct DefaultCompletionProvider(Rc<ProviderData>);

impl Default for DefaultCompletionProvider {
    fn default() -> Self {
        DefaultCompletionProvider(Rc::new(ProviderData {
            completions: RefCell::default(),
            parent: RefCell::default(),
            syntax: RefCell::default(),
            choices: RefCell::default(),
            activate_after_letters: Cell::new(false),
            activation_chars: RefCell::default(),
            word_chars: RefCell::new(Rc::new(|c| c.is_alphanumeric() || c == '_')),
        }))
    }
}

fn text_before_caret(c: Component) -> Vec<char> {
    let Some(d) = c.document() else { return Vec::new() };
    let dot = c.caret_position();
    let start = d.line_at(dot).0;
    d.with_chars(|t| t[start..dot].to_vec())
}

fn compare_by_input(a: &Rc<Completion>, b: &Rc<Completion>) -> Ordering {
    compare_ignore_case(a.input_text(), b.input_text()).then_with(|| a.cmp(b))
}
pub(super) fn starts_with_ignore_case(s: &str, prefix: &str) -> bool {
    let (mut s, mut p) = (s.chars().flat_map(char::to_lowercase), prefix.chars().flat_map(char::to_lowercase));
    p.all(|c| s.next() == Some(c))
}
/// Sorts by relevance and then by name.
pub(super) fn sort_by_relevance(v: &mut [Rc<Completion>]) {
    v.sort_by(|a, b| b.relevance().cmp(&a.relevance()).then_with(|| a.cmp(b)));
}

impl DefaultCompletionProvider {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_words<S: AsRef<str>>(words: impl IntoIterator<Item = S>) -> Self {
        let p = Self::default();
        p.add_all(words.into_iter().map(|w| Completion::basic(w.as_ref())));
        p
    }
    pub(super) fn from_data(data: Rc<ProviderData>) -> Self {
        DefaultCompletionProvider(data)
    }
    pub fn add(&self, c: Completion) {
        self.add_all([c]);
    }
    pub fn add_all(&self, completions: impl IntoIterator<Item = Completion>) {
        let mut v = self.0.completions.borrow_mut();
        for c in completions {
            c.set_provider(&self.0);
            v.push(Rc::new(c));
        }
        v.sort_by(compare_by_input);
    }
    /// Removes a completion that is equal to the given one.
    pub fn remove(&self, c: &Completion) -> bool {
        let mut v = self.0.completions.borrow_mut();
        let i = v.iter().position(|e| **e == *c);
        i.map(|i| v.remove(i)).is_some()
    }
    pub fn clear(&self) {
        self.0.completions.borrow_mut().clear();
    }
    /// All completions of this provider, sorted by their input texts.
    pub fn all(&self) -> Vec<Rc<Completion>> {
        self.0.completions.borrow().clone()
    }
    pub fn parent(&self) -> Option<Rc<dyn CompletionProvider>> {
        self.0.parent.borrow().clone()
    }
    /// The completions of the parent are shown too.
    pub fn set_parent(&self, parent: Option<Rc<dyn CompletionProvider>>) {
        *self.0.parent.borrow_mut() = parent;
    }
    /// Sets the chars around and between the parameters of functions, e.g. `(`, `, ` and `)`.
    pub fn set_parameter_syntax(&self, start: char, separator: &str, end: Option<char>) {
        assert!(!start.is_control() && !end.is_some_and(char::is_control) && !separator.is_empty(), "invalid syntax of parameters");
        *self.0.syntax.borrow_mut() = Some(ParameterSyntax { start, separator: separator.into(), end });
    }
    pub fn clear_parameter_syntax(&self) {
        *self.0.syntax.borrow_mut() = None;
    }
    pub fn set_parameter_choices(&self, p: Option<ParameterChoicesProvider>) {
        *self.0.choices.borrow_mut() = p;
    }
    /// Sets the chars after which completions are shown automatically.
    pub fn set_auto_activation_rules(&self, letters: bool, others: &str) {
        self.0.activate_after_letters.set(letters);
        *self.0.activation_chars.borrow_mut() = others.into();
    }
    /// Sets which chars belong to words. The default are letters, digits and underscores.
    pub fn set_word_chars(&self, f: impl Fn(char) -> bool + 'static) {
        *self.0.word_chars.borrow_mut() = Rc::new(f);
    }

    /// Adds the completions of a XML document and uses its syntax for parameters.
    /// See `CompletionXml.dtd` of the AutoComplete library for the format.
    pub fn load_from_xml(&self, text: &str) -> Result<(), String> {
        let doc = xml::parse(text)?;
        let root = doc.root_element();
        let child = |e: roxmltree::Node, name: &str| e.children().find(|c| c.has_tag_name(name)).map(|e| e.descendants().filter(|n| n.is_text()).filter_map(|n| n.text()).collect::<String>()).filter(|s| !s.is_empty());
        let mut completions = Vec::new();
        for k in root.children().filter(|e| e.has_tag_name("keywords")).flat_map(|e| e.children()).filter(|e| e.has_tag_name("keyword")) {
            let name = k.attribute("name").ok_or("keyword without name")?;
            let params = || {
                let elements = k.children().filter(|e| e.has_tag_name("params")).flat_map(|e| e.children()).filter(|e| e.has_tag_name("param"));
                let param = |p: roxmltree::Node| Parameter { description: child(p, "desc"), is_end_param: xml::is_true(p.attribute("endParam")), ..Parameter::new(p.attribute("type"), p.attribute("name")) };
                elements.map(param).collect::<Vec<_>>()
            };
            let mut c = match k.attribute("type").unwrap_or_default() {
                "function" => Completion::function(name, k.attribute("returnType"), params()),
                "constant" => Completion::variable(name, k.attribute("returnType")),
                "tag" => Completion::markup_tag(name, params()),
                "other" => Completion::basic(name),
                t => return Err(format!("unexpected type: {t}")),
            };
            if let Some(d) = child(k, "desc") {
                c = if k.attribute("type") == Some("other") { c.with_summary(&d) } else { c.with_short_description(&d) };
            }
            if let Some(d) = child(k, "returnValDesc") {
                c = c.with_return_value_description(&d);
            }
            if let Some(d) = k.attribute("definedIn") {
                c = c.with_defined_in(d);
            }
            completions.push(c);
        }
        self.add_all(completions);
        if let Some(e) = root.children().find(|e| e.has_tag_name("environment")) {
            let char_of = |name: &str| e.attribute(name).filter(|s| s.chars().count() == 1).and_then(|s| s.chars().next());
            if let (Some(start), Some(separator)) = (char_of("paramStartChar"), e.attribute("paramSeparator").filter(|s| !s.is_empty())) {
                self.set_parameter_syntax(start, separator, char_of("paramEndChar"));
            }
        }
        Ok(())
    }
    pub fn load_from_file(&self, path: &Path) -> io::Result<()> {
        self.load_from_xml(&std::fs::read_to_string(path)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    /// The word that ends at the end of a text.
    fn last_word(&self, text: &[char]) -> String {
        let is_word = self.0.word_chars.borrow().clone();
        let start = text.iter().rposition(|c| !is_word(*c)).map_or(0, |i| i + 1);
        text[start..].iter().collect()
    }
}

impl CompletionProvider for DefaultCompletionProvider {
    fn already_entered_text(&self, c: Component) -> Option<String> {
        Some(self.last_word(&text_before_caret(c)))
    }
    fn completions(&self, c: Component) -> Vec<Rc<Completion>> {
        let Some(text) = self.already_entered_text(c) else { return Vec::new() };
        let mut v: Vec<_> = self.0.completions.borrow().iter().filter(|c| starts_with_ignore_case(c.input_text(), &text)).cloned().collect();
        v.extend(self.parent().iter().flat_map(|p| p.completions(c)));
        sort_by_relevance(&mut v);
        v
    }
    fn completions_at(&self, c: Component, p: Point) -> Vec<Rc<Completion>> {
        let Some(d) = c.document() else { return Vec::new() };
        let offset = view_to_model(c, p.x, p.y);
        let (start, end) = d.line_at(offset);
        let is_word = self.0.word_chars.borrow().clone();
        let mut text = self.last_word(&d.with_chars(|t| t[start..offset].to_vec()));
        text.extend(d.text_range(offset, end).chars().take_while(|c| is_word(*c)));
        if offset >= d.len() || text.is_empty() { Vec::new() } else { self.completions_by_input_text(&text) }
    }
    fn completions_by_input_text(&self, text: &str) -> Vec<Rc<Completion>> {
        self.0.completions.borrow().iter().filter(|c| compare_ignore_case(c.input_text(), text) == Ordering::Equal).cloned().collect()
    }
    fn parameterized_completions(&self, c: Component) -> Vec<Rc<Completion>> {
        let text = text_before_caret(c);
        if self.0.syntax().is_none() || text.len() < 2 {
            return Vec::new();
        }
        let text = &text[..text.len() - 1];
        let end = text.iter().rposition(|c| !c.is_whitespace()).map_or(0, |i| i + 1);
        self.completions_by_input_text(&self.last_word(&text[..end])).into_iter().filter(|c| c.is_parameterized()).collect()
    }
    fn parameter_syntax(&self) -> Option<ParameterSyntax> {
        self.0.syntax()
    }
    fn parameter_choices(&self) -> Option<ParameterChoicesProvider> {
        self.0.choices.borrow().clone()
    }
    fn is_auto_activate_okay(&self, c: Component) -> bool {
        text_before_caret(c).last().is_some_and(|c| self.0.activate_after_letters.get() && c.is_alphabetic() || self.0.activation_chars.borrow().contains(*c))
    }
}

/// Uses different completions in code, strings and comments. Works only with [`RSyntaxTextArea`].
#[derive(Clone)]
pub struct LanguageAwareCompletionProvider {
    default: Rc<dyn CompletionProvider>,
    string: Option<Rc<dyn CompletionProvider>>,
    comment: Option<Rc<dyn CompletionProvider>>,
    doc_comment: Option<Rc<dyn CompletionProvider>>,
}

impl LanguageAwareCompletionProvider {
    pub fn new(default: Rc<dyn CompletionProvider>) -> Self {
        LanguageAwareCompletionProvider { default, string: None, comment: None, doc_comment: None }
    }
    pub fn with_string_provider(mut self, p: Rc<dyn CompletionProvider>) -> Self {
        self.string = Some(p);
        self
    }
    pub fn with_comment_provider(mut self, p: Rc<dyn CompletionProvider>) -> Self {
        self.comment = Some(p);
        self
    }
    pub fn with_doc_comment_provider(mut self, p: Rc<dyn CompletionProvider>) -> Self {
        self.doc_comment = Some(p);
        self
    }
    fn provider_for_type(&self, t: TokenType) -> Option<&Rc<dyn CompletionProvider>> {
        match t {
            token::LITERAL_STRING_DOUBLE_QUOTE | token::ERROR_STRING_DOUBLE => self.string.as_ref(),
            token::COMMENT_EOL | token::COMMENT_MULTILINE => self.comment.as_ref(),
            token::COMMENT_DOCUMENTATION => self.doc_comment.as_ref(),
            _ => Some(&self.default),
        }
    }
    /// The provider for the token at the caret.
    pub fn provider_for(&self, c: Component) -> Option<&Rc<dyn CompletionProvider>> {
        let a = RSyntaxTextArea::of(c)?;
        let dot = a.caret_position();
        let line = a.token_line(a.line_of_offset(dot));
        let column = dot - line.start;
        let tokens = &line.tokens.tokens;
        let Some(t) = tokens.iter().find(|t| t.range.contains(&column)) else {
            // at the end of the line
            let last = |line: usize| a.token_line(line).tokens.tokens.iter().rev().map(|t| t.token_type).find(|t| *t != token::NULL);
            let end = line.tokens.end_type;
            return match last(line.line) {
                // an empty line within a comment
                None if end != token::NULL => self.provider_for_type((0..line.line).rev().find_map(last).unwrap_or(token::NULL)),
                // a closed string
                Some(token::LITERAL_STRING_DOUBLE_QUOTE) => Some(&self.default),
                t => self.provider_for_type(t.unwrap_or(token::NULL)),
            };
        };
        if t.range.start == column {
            return Some(&self.default);
        }
        match t.token_type {
            token::NULL | token::WHITESPACE | token::IDENTIFIER | token::VARIABLE | token::PREPROCESSOR | token::DATA_TYPE | token::FUNCTION | token::OPERATOR => Some(&self.default),
            token::LITERAL_STRING_DOUBLE_QUOTE | token::ERROR_STRING_DOUBLE | token::COMMENT_EOL | token::COMMENT_MULTILINE | token::COMMENT_DOCUMENTATION => self.provider_for_type(t.token_type),
            _ => None,
        }
    }
}

impl CompletionProvider for LanguageAwareCompletionProvider {
    fn already_entered_text(&self, c: Component) -> Option<String> {
        self.provider_for(c)?.already_entered_text(c)
    }
    fn completions(&self, c: Component) -> Vec<Rc<Completion>> {
        self.provider_for(c).map_or_else(Vec::new, |p| p.completions(c))
    }
    fn completions_at(&self, c: Component, p: Point) -> Vec<Rc<Completion>> {
        self.default.completions_at(c, p)
    }
    fn completions_by_input_text(&self, text: &str) -> Vec<Rc<Completion>> {
        self.default.completions_by_input_text(text)
    }
    fn parameterized_completions(&self, c: Component) -> Vec<Rc<Completion>> {
        self.provider_for(c).filter(|p| Rc::ptr_eq(p, &self.default)).map_or_else(Vec::new, |p| p.parameterized_completions(c))
    }
    fn parameter_syntax(&self) -> Option<ParameterSyntax> {
        self.default.parameter_syntax()
    }
    fn parameter_choices(&self) -> Option<ParameterChoicesProvider> {
        self.default.parameter_choices()
    }
    fn is_auto_activate_okay(&self, c: Component) -> bool {
        self.provider_for(c).is_some_and(|p| p.is_auto_activate_okay(c))
    }
}
