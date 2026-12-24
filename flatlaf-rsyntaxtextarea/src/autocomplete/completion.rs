//! Texts that can be inserted (`Completion` and the classes that implement it).

use std::cell::RefCell;
use std::cmp::Ordering;
use std::fmt;
use std::ops::Range;
use std::rc::{Rc, Weak};

use flatlaf::icons::Icon;

use super::provider::{CompletionProvider, ParameterSyntax, ProviderData};
use super::DefaultCompletionProvider;

/// A parameter of a function or an attribute of a tag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parameter {
    pub name: Option<String>,
    pub param_type: Option<String>,
    /// HTML text
    pub description: Option<String>,
    /// Assistance for entering parameters ends if the user changes this parameter.
    pub is_end_param: bool,
}

impl Parameter {
    pub fn new(param_type: Option<&str>, name: Option<&str>) -> Parameter {
        Parameter { name: name.map(Into::into), param_type: param_type.map(Into::into), ..Default::default() }
    }
    pub fn with_description(mut self, description: &str) -> Parameter {
        self.description = Some(description.into());
        self
    }
    /// Name, or the type if there is no name.
    fn label(&self) -> &str {
        self.name.as_deref().or(self.param_type.as_deref()).unwrap_or("arg")
    }
}

impl fmt::Display for Parameter {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let parts: Vec<&str> = self.param_type.iter().chain(&self.name).map(String::as_str).collect();
        f.write_str(&parts.join(" "))
    }
}

/// A part of a template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplatePiece {
    Text(String),
    /// `${name}`; `${cursor}` is the final location of the caret
    Param(String),
    /// a parameter that is used again; it always has the same text
    ParamCopy(String),
}

#[derive(Clone, Debug)]
pub enum CompletionKind {
    /// `BasicCompletion`
    Basic,
    /// `ShorthandCompletion`: The replacement is a different text than the one that has to be entered.
    Shorthand,
    /// `VariableCompletion`
    Variable { var_type: Option<String>, defined_in: Option<String> },
    /// `FunctionCompletion`
    Function { return_type: Option<String>, params: Vec<Parameter>, return_description: Option<String>, defined_in: Option<String> },
    /// `MarkupTagCompletion`
    MarkupTag { attributes: Vec<Parameter>, defined_in: Option<String> },
    /// `TemplateCompletion`
    Template { pieces: Vec<TemplatePiece>, params: Vec<Parameter>, definition: String },
}

/// Text that is inserted for a completion with parameters, and locations in it (`ParameterizedCompletionInsertionInfo`).
/// All locations are relative to the beginning of the text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InsertionInfo {
    pub text: String,
    /// Range in which the caret has to stay. The end is one char behind the text of functions.
    pub caret_range: Range<usize>,
    /// Locations of the parameters. The last one may be the final location of the caret.
    pub replacements: Vec<Range<usize>>,
    /// Name of a parameter and the location where its text is inserted too.
    pub copies: Vec<(String, Range<usize>)>,
    pub selection: Range<usize>,
    /// Location of the caret after everything was entered.
    pub end: usize,
}

type SummaryFunction = Rc<dyn Fn(&Completion) -> Option<String>>;

/// A text that can be inserted.
#[derive(Clone)]
pub struct Completion {
    input_text: String,
    replacement_text: String,
    short_description: Option<String>,
    summary: Option<String>,
    summary_function: Option<SummaryFunction>,
    tool_tip: Option<String>,
    icon: Option<Rc<dyn Icon>>,
    relevance: i32,
    kind: CompletionKind,
    provider: RefCell<Weak<ProviderData>>,
}

fn add_definition(sb: &mut String, defined_in: &Option<String>) {
    if let Some(d) = defined_in {
        sb.push_str(&format!("<hr>Defined in: <em>{d}</em>"));
    }
}
fn add_table(sb: &mut String, title: &str, body: &str) {
    sb.push_str(&format!("<b>{title}:</b><br><center><table width='90%'><tr><td>{body}</td></tr></table></center><br><br>"));
}

impl Completion {
    fn new(input: &str, replacement: &str, kind: CompletionKind) -> Completion {
        Completion {
            input_text: input.into(),
            replacement_text: replacement.into(),
            short_description: None,
            summary: None,
            summary_function: None,
            tool_tip: None,
            icon: None,
            relevance: 0,
            kind,
            provider: RefCell::default(),
        }
    }
    /// A word.
    pub fn basic(text: &str) -> Completion {
        Completion::new(text, text, CompletionKind::Basic)
    }
    /// A text that is inserted if another one was entered.
    pub fn shorthand(input: &str, replacement: &str) -> Completion {
        Completion::new(input, replacement, CompletionKind::Shorthand)
    }
    pub fn variable(name: &str, var_type: Option<&str>) -> Completion {
        Completion::new(name, name, CompletionKind::Variable { var_type: var_type.map(Into::into), defined_in: None })
    }
    pub fn function(name: &str, return_type: Option<&str>, params: Vec<Parameter>) -> Completion {
        Completion::new(name, name, CompletionKind::Function { return_type: return_type.map(Into::into), params, return_description: None, defined_in: None })
    }
    /// A tag of a markup language like HTML.
    pub fn markup_tag(name: &str, attributes: Vec<Parameter>) -> Completion {
        Completion::new(name, name, CompletionKind::MarkupTag { attributes, defined_in: None })
    }
    /// A template like `for (int ${i} = 0; ${i} < ${count}; ${i}++) {\n\t${cursor}\n}`. `$$` is a dollar sign.
    pub fn template(input: &str, definition: &str, template: &str) -> Completion {
        let (pieces, params) = parse_template(template);
        Completion::new(input, "", CompletionKind::Template { pieces, params, definition: definition.into() })
    }

    /// Sets a description (HTML). It is a part of the summary of variables, functions and tags.
    pub fn with_short_description(mut self, description: &str) -> Completion {
        self.short_description = Some(description.into());
        self
    }
    /// Sets the text for the description window (HTML).
    pub fn with_summary(mut self, summary: &str) -> Completion {
        self.summary = Some(summary.into());
        self
    }
    /// Sets a function that creates the text for the description window when it is needed.
    pub fn with_summary_function(mut self, f: impl Fn(&Completion) -> Option<String> + 'static) -> Completion {
        self.summary_function = Some(Rc::new(f));
        self
    }
    pub fn with_tool_tip_text(mut self, text: &str) -> Completion {
        self.tool_tip = Some(text.into());
        self
    }
    pub fn with_icon(mut self, icon: Rc<dyn Icon>) -> Completion {
        self.icon = Some(icon);
        self
    }
    /// Completions with a higher relevance are shown before others. The default is zero.
    pub fn with_relevance(mut self, relevance: i32) -> Completion {
        self.relevance = relevance;
        self
    }
    /// Sets where a variable, function or tag is defined, e.g. the name of a header file.
    pub fn with_defined_in(mut self, text: &str) -> Completion {
        use CompletionKind::*;
        if let Variable { defined_in, .. } | Function { defined_in, .. } | MarkupTag { defined_in, .. } = &mut self.kind {
            *defined_in = Some(text.into());
        }
        self
    }
    /// Sets the description of the value that is returned by a function.
    pub fn with_return_value_description(mut self, text: &str) -> Completion {
        if let CompletionKind::Function { return_description, .. } = &mut self.kind {
            *return_description = Some(text.into());
        }
        self
    }

    /// The text that has to be entered.
    pub fn input_text(&self) -> &str {
        &self.input_text
    }
    /// The text that is inserted; empty for templates.
    pub fn replacement_text(&self) -> &str {
        &self.replacement_text
    }
    pub fn short_description(&self) -> Option<&str> {
        self.short_description.as_deref()
    }
    pub fn icon(&self) -> Option<Rc<dyn Icon>> {
        self.icon.clone()
    }
    pub fn relevance(&self) -> i32 {
        self.relevance
    }
    pub fn kind(&self) -> &CompletionKind {
        &self.kind
    }
    /// Type of a variable or of the value that is returned by a function.
    pub fn type_name(&self) -> Option<&str> {
        match &self.kind {
            CompletionKind::Variable { var_type: t, .. } | CompletionKind::Function { return_type: t, .. } => t.as_deref(),
            _ => None,
        }
    }
    pub fn defined_in(&self) -> Option<&str> {
        match &self.kind {
            CompletionKind::Variable { defined_in, .. } | CompletionKind::Function { defined_in, .. } | CompletionKind::MarkupTag { defined_in, .. } => defined_in.as_deref(),
            _ => None,
        }
    }
    /// Parameters of a function or template.
    pub fn params(&self) -> &[Parameter] {
        match &self.kind {
            CompletionKind::Function { params, .. } | CompletionKind::Template { params, .. } => params,
            _ => &[],
        }
    }
    /// Whether this is a function or template.
    pub fn is_parameterized(&self) -> bool {
        matches!(self.kind, CompletionKind::Function { .. } | CompletionKind::Template { .. })
    }
    pub fn is_template(&self) -> bool {
        matches!(self.kind, CompletionKind::Template { .. })
    }

    /// The provider to which this completion was added.
    pub fn provider(&self) -> Option<Rc<dyn CompletionProvider>> {
        self.provider.borrow().upgrade().map(|p| Rc::new(DefaultCompletionProvider::from_data(p)) as _)
    }
    pub(super) fn set_provider(&self, p: &Rc<ProviderData>) {
        *self.provider.borrow_mut() = Rc::downgrade(p);
    }
    fn syntax(&self) -> Option<ParameterSyntax> {
        self.provider.borrow().upgrade().and_then(|p| p.syntax())
    }

    /// Definition of a variable or function, e.g. `int max(int a, int b)`, or of a template.
    pub fn definition_string(&self) -> String {
        let with_type = |t: &Option<String>| t.iter().map(|t| format!("{t} ")).collect::<String>() + &self.input_text;
        match &self.kind {
            CompletionKind::Variable { var_type, .. } => with_type(var_type),
            CompletionKind::Function { return_type, params, .. } => {
                let s = self.syntax();
                let (start, separator, end) = s.map_or_else(Default::default, |s| (s.start.to_string(), s.separator, s.end.map(String::from).unwrap_or_default()));
                let params: Vec<String> = params.iter().map(Parameter::to_string).collect();
                with_type(return_type) + &start + &params.join(&separator) + &end
            }
            CompletionKind::Template { definition, .. } => definition.clone(),
            _ => self.input_text.clone(),
        }
    }
    /// HTML text for the description window.
    pub fn summary(&self) -> Option<String> {
        if let Some(f) = &self.summary_function {
            return f(self);
        }
        if self.summary.is_some() {
            return self.summary.clone();
        }
        let description = self.short_description.as_ref().map(|d| format!("<hr><br>{d}<br><br><br>"));
        match &self.kind {
            CompletionKind::Basic | CompletionKind::Template { .. } => None,
            CompletionKind::Shorthand => Some(format!("<html><body><code>{}", self.replacement_text)),
            CompletionKind::Variable { defined_in, .. } => {
                let mut sb = format!("<html><b>{}</b>{}", self.definition_string(), description.unwrap_or_default());
                add_definition(&mut sb, defined_in);
                Some(sb)
            }
            CompletionKind::Function { params, return_description, defined_in, .. } => {
                let mut sb = format!("<html><b>{}</b>{}", self.definition_string(), description.unwrap_or("<br><br><br>".into()));
                if !params.is_empty() {
                    let rows: String = params.iter().map(|p| format!("<b>{}</b>&nbsp;{}<br>", p.label(), p.description.as_deref().unwrap_or_default())).collect();
                    add_table(&mut sb, "Parameters", &rows);
                }
                if let Some(d) = return_description {
                    add_table(&mut sb, "Returns", d);
                }
                add_definition(&mut sb, defined_in);
                Some(sb)
            }
            CompletionKind::MarkupTag { attributes, defined_in } => {
                let mut sb = format!("<html><b>{}</b>{}", self.input_text, description.unwrap_or_default());
                if !attributes.is_empty() {
                    let rows: String = attributes.iter().map(|a| format!("&nbsp;&nbsp;&nbsp;<b>{}</b>&nbsp;{}<br>", a.label(), a.description.as_deref().unwrap_or_default())).collect();
                    add_table(&mut sb, "Attributes", &rows);
                }
                add_definition(&mut sb, defined_in);
                Some(sb)
            }
        }
    }
    /// Text of the tooltip that is shown if the mouse is over a text for which this completion exists.
    pub fn tool_tip_text(&self) -> Option<String> {
        self.tool_tip.clone().or_else(|| match &self.kind {
            CompletionKind::Variable { .. } => Some(self.definition_string()),
            CompletionKind::Function { .. } => self.summary(),
            _ => None,
        })
    }

    /// Text to insert for a function or template. `line_start` is the text of the line before the caret.
    /// Tabs are replaced with the given number of spaces.
    pub fn insertion_info(&self, line_start: &str, tab_size: Option<usize>) -> InsertionInfo {
        match &self.kind {
            CompletionKind::Function { params, .. } => {
                let syntax = self.syntax();
                let mut text: Vec<char> = syntax.iter().map(|s| s.start).collect();
                let min = text.len();
                let mut info = InsertionInfo::default();
                for (i, p) in params.iter().enumerate() {
                    if i > 0 {
                        text.extend(syntax.iter().flat_map(|s| s.separator.chars()));
                    }
                    let start = text.len();
                    text.extend(p.label().chars());
                    info.replacements.push(start..text.len());
                }
                info.selection = info.replacements.first().cloned().unwrap_or(text.len()..text.len());
                text.extend(syntax.and_then(|s| s.end));
                info.end = text.len();
                info.replacements.push(info.end..info.end);
                InsertionInfo { caret_range: min..text.len() + 1, text: text.into_iter().collect(), ..info }
            }
            CompletionKind::Template { pieces, params, .. } => {
                let indent: String = line_start.chars().take_while(|c| matches!(c, ' ' | '\t')).collect();
                let expand = |s: &str| {
                    let s = s.replace('\n', &format!("\n{indent}"));
                    match tab_size {
                        Some(n) => s.replace('\t', &" ".repeat(n)),
                        None => s,
                    }
                };
                let mut info = InsertionInfo::default();
                let (mut text, mut end, mut selection) = (String::new(), None, None);
                let mut len = 0;
                for p in pieces {
                    let start = len;
                    let mut add = |s: &str| {
                        text.push_str(s);
                        len += s.chars().count();
                        start..len
                    };
                    match p {
                        TemplatePiece::Text(s) => {
                            add(&expand(s));
                        }
                        TemplatePiece::Param(s) if s == "cursor" => end = Some(start),
                        TemplatePiece::Param(s) => {
                            let r = add(s);
                            selection.get_or_insert(r.clone());
                            info.replacements.push(r);
                        }
                        TemplatePiece::ParamCopy(s) => {
                            let r = add(s);
                            info.copies.push((s.clone(), r));
                        }
                    }
                }
                info.replacements.extend(end.map(|e| e..e));
                let end = end.unwrap_or(len);
                debug_assert!(params.is_empty() == selection.is_none());
                InsertionInfo { text, caret_range: 0..len, selection: selection.unwrap_or(end..end), end, ..info }
            }
            _ => {
                let n = self.replacement_text.chars().count();
                InsertionInfo { text: self.replacement_text.clone(), caret_range: 0..n, selection: n..n, end: n, ..Default::default() }
            }
        }
    }

    /// Distinguishes functions with the same name.
    fn signature(&self) -> String {
        match &self.kind {
            CompletionKind::Function { params, .. } => {
                let types: Vec<&str> = params.iter().map(|p| p.param_type.as_deref().unwrap_or("null")).collect();
                format!("{}{:02}{}", self.input_text, params.len(), types.join(","))
            }
            _ => String::new(),
        }
    }
}

impl fmt::Display for Completion {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match (&self.kind, &self.short_description) {
            (CompletionKind::Basic | CompletionKind::Shorthand, Some(d)) => write!(f, "{} - {d}", self.input_text),
            (CompletionKind::Template { definition, .. }, _) => f.write_str(definition),
            _ => f.write_str(&self.input_text),
        }
    }
}
impl fmt::Debug for Completion {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Completion").field("input", &self.input_text).field("replacement", &self.replacement_text).field("kind", &self.kind).finish()
    }
}

pub(super) fn compare_ignore_case(a: &str, b: &str) -> Ordering {
    let lower = |s: &str| s.chars().flat_map(char::to_uppercase).flat_map(char::to_lowercase).collect::<String>();
    lower(a).cmp(&lower(b))
}
impl Ord for Completion {
    /// Compares the texts that are shown, ignoring case. Functions with the same name are compared by their parameters.
    fn cmp(&self, other: &Completion) -> Ordering {
        compare_ignore_case(&self.to_string(), &other.to_string()).then_with(|| self.signature().cmp(&other.signature()))
    }
}
impl PartialOrd for Completion {
    fn partial_cmp(&self, other: &Completion) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Completion {
    fn eq(&self, other: &Completion) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Completion {}

fn parse_template(template: &str) -> (Vec<TemplatePiece>, Vec<Parameter>) {
    let (mut pieces, mut params) = (Vec::new(), Vec::<Parameter>::new());
    let mut text = String::new();
    let mut rest = template;
    while let Some(i) = rest.find('$') {
        text.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        if let Some(r) = after.strip_prefix('$') {
            text.push('$');
            rest = r;
        } else if let Some((name, r)) = after.strip_prefix('{').and_then(|a| a.split_once('}')) {
            if !text.is_empty() {
                pieces.push(TemplatePiece::Text(std::mem::take(&mut text)));
            }
            if name != "cursor" && params.iter().any(|p| p.name.as_deref() == Some(name)) {
                pieces.push(TemplatePiece::ParamCopy(name.into()));
            } else {
                pieces.push(TemplatePiece::Param(name.into()));
                if name != "cursor" {
                    params.push(Parameter::new(None, Some(name)));
                }
            }
            rest = r;
        } else {
            text.push('$');
            rest = after;
        }
    }
    text.push_str(rest);
    if !text.is_empty() {
        pieces.push(TemplatePiece::Text(text));
    }
    (pieces, params)
}
