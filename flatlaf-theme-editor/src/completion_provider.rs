//! Completions for keys, references and values (port of `FlatCompletionProvider`).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ops::Range;
use std::rc::Rc;

use flatlaf::laf;

use crate::properties_support::keys_for_wildcard;
use crate::resources::UI_KEYS;
use crate::syntax_text_area::FlatSyntaxTextArea;

/// Parameter of a function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: &'static str,
    pub description: &'static str,
}

const OPTIONAL: &str = "(optional) ";

impl Parameter {
    /// Values that are offered for a parameter.
    pub fn choices(&self) -> Vec<Completion> {
        let values: Vec<&str> = match self.name {
            "amount" | "weight" => vec!["5%", "10%", "15%", "20%", "25%"],
            "options" => self.description.trim_start_matches(OPTIONAL).split([' ', '[', ']', '|']).filter(|s| !s.is_empty()).collect(),
            _ => Vec::new(),
        };
        values.into_iter().map(|v| Completion::new(v.to_string(), 0)).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Completion {
    /// Text that is compared with the entered text and inserted.
    pub text: String,
    pub relevance: i32,
    /// Parameters if this is a function.
    pub parameters: Option<Rc<Vec<Parameter>>>,
}

impl Completion {
    fn new(text: String, relevance: i32) -> Completion {
        Completion { text, relevance, parameters: None }
    }
}

/// Text shown in the list.
impl std::fmt::Display for Completion {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.parameters {
            Some(p) => write!(f, "{} ({})", self.text, p.iter().map(|p| p.name).collect::<Vec<_>>().join(", ")),
            None => f.write_str(&self.text),
        }
    }
}

fn sort(completions: &mut Vec<Completion>) {
    completions.sort_by_cached_key(|c| (-c.relevance, c.to_string().to_lowercase()));
    completions.dedup();
}

/// What can be completed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionKind {
    Key,
    Reference,
    Value,
}

impl CompletionKind {
    /// Determines what can be completed at the end of the given text, which is the part of the line before the caret.
    pub fn of(line_before_caret: &str) -> Option<CompletionKind> {
        if line_before_caret.trim_start().starts_with('#') {
            return None;
        }

        // key
        if !line_before_caret.contains('=') {
            return Some(CompletionKind::Key);
        }

        // value
        match line_before_caret.chars().rev().find(|c| matches!(c, '=' | '(' | ',' | '$' | '@' | '#'))? {
            '=' | '(' | ',' => Some(CompletionKind::Value),
            '$' | '@' => Some(CompletionKind::Reference),
            _ => None, // colors
        }
    }

    fn is_valid_char(self, ch: char) -> bool {
        ch.is_alphanumeric()
            || ch == '_'
            || match self {
                CompletionKind::Key => matches!(ch, '.' | '@'),
                CompletionKind::Reference => matches!(ch, '.' | '$' | '@'),
                CompletionKind::Value => false,
            }
    }

    /// Whether completions are shown automatically after typing a character.
    pub fn is_auto_activation_char(self, ch: char) -> bool {
        ch.is_alphabetic()
            || match self {
                CompletionKind::Key => matches!(ch, '@' | '.'),
                CompletionKind::Reference => matches!(ch, '$' | '@' | '.'),
                CompletionKind::Value => false,
            }
    }

    fn entered_text(self, line_before_caret: &str) -> &str {
        let len: usize = line_before_caret.chars().rev().take_while(|c| self.is_valid_char(*c)).map(char::len_utf8).sum();
        &line_before_caret[line_before_caret.len() - len..]
    }
}

/// A completion and the text that it replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub completion: Completion,
    pub range: Range<usize>,
}

type Cached = (BTreeSet<String>, Rc<Vec<Completion>>);

/// Provides completions for one text area.
#[derive(Default)]
pub struct CompletionProvider {
    keys: RefCell<Option<Cached>>,
    references: RefCell<Option<Cached>>,
}

thread_local! {
    static KNOWN_KEYS: Rc<Vec<&'static str>> = Rc::new(UI_KEYS.lines().filter(|k| !k.is_empty() && !k.ends_with("InputMap")).collect());
    static FUNCTIONS: Rc<Vec<Completion>> = Rc::new(functions());
}

/// Part of the line before the caret.
pub fn line_before_caret(t: &FlatSyntaxTextArea) -> String {
    let caret = t.caret_position();
    t.text_range(t.line_range(t.line_of_offset(caret)).start..caret)
}

/// Type of the completions that are available at the caret.
pub fn kind_at_caret(t: &FlatSyntaxTextArea) -> Option<CompletionKind> {
    let caret = t.caret_position();
    let line = t.line_range(t.line_of_offset(caret));
    if caret == line.start && t.text_range(line).trim_start().starts_with('#') {
        return None;
    }
    CompletionKind::of(&line_before_caret(t))
}

fn cached(cache: &RefCell<Option<Cached>>, keys: BTreeSet<String>, create: impl FnOnce(&BTreeSet<String>) -> Vec<Completion>) -> Rc<Vec<Completion>> {
    if let Some((k, c)) = &*cache.borrow() {
        if *k == keys {
            return c.clone();
        }
    }
    let completions = Rc::new(create(&keys));
    *cache.borrow_mut() = Some((keys, completions.clone()));
    completions
}

impl CompletionProvider {
    /// All completions for the text before the caret.
    pub fn completions(&self, t: &FlatSyntaxTextArea) -> Vec<Match> {
        let Some(kind) = kind_at_caret(t) else { return Vec::new() };
        let line = line_before_caret(t);
        let caret = t.caret_position();
        let mut result = Vec::new();
        let mut add = |kind: CompletionKind, completions: &[Completion]| {
            let entered = kind.entered_text(&line);
            let range = caret - entered.chars().count()..caret;
            let entered = entered.to_lowercase();
            let matches = completions.iter().filter(|c| c.text.to_lowercase().starts_with(&entered));
            result.extend(matches.map(|c| Match { completion: c.clone(), range: range.clone() }));
        };
        match kind {
            CompletionKind::Key => add(kind, &self.key_completions(t)),
            CompletionKind::Reference => add(kind, &self.reference_completions(t)),
            CompletionKind::Value => {
                add(kind, &FUNCTIONS.with(Rc::clone));
                add(CompletionKind::Reference, &self.reference_completions(t));
            }
        }
        result
    }

    fn key_completions(&self, t: &FlatSyntaxTextArea) -> Rc<Vec<Completion>> {
        let mut keys: BTreeSet<String> = t.support().all_keys().iter().filter(|k| !k.starts_with("*.") && !k.starts_with('[')).cloned().collect();

        // ignore key at current line
        let line = t.text_range(t.line_range(t.line_of_offset(t.caret_position())));
        let key_at_current_line = line.trim_start().split(['=', ':', ' ', '\t', '\n']).next().unwrap_or_default();
        keys.remove(key_at_current_line);

        cached(&self.keys, keys, |keys| {
            let known = KNOWN_KEYS.with(Rc::clone);
            let keys: BTreeSet<&str> = known.iter().copied().chain(keys.iter().map(String::as_str)).collect();

            // parts of keys
            let parts: BTreeSet<&str> = keys.iter().flat_map(|k| k.match_indices('.').map(|(i, _)| &k[..i])).collect();
            let mut result: Vec<Completion> = parts.iter().map(|k| Completion::new(k.to_string(), 0)).collect();
            result.extend(keys.difference(&parts).map(|k| Completion::new(format!("{k} = "), 0)));
            sort(&mut result);
            result
        })
    }

    /// Only keys that are defined in the current properties file and in its base properties files.
    fn reference_completions(&self, t: &FlatSyntaxTextArea) -> Rc<Vec<Completion>> {
        let keys = t.support().all_keys().iter().cloned().collect();
        cached(&self.references, keys, |keys| {
            let special_prefixes = laf::ui_key_special_prefixes();
            let mut result = Vec::new();
            'outer: for key in keys {
                // remove prefixes
                let mut key = key.as_str();
                while key.starts_with('[') {
                    let Some(end) = key.find(']') else { continue 'outer };
                    let (prefix, name) = key.split_at(end + 1);
                    if special_prefixes.iter().any(|p| *p == prefix) {
                        continue 'outer; // can not reference properties with special prefix
                    }
                    key = name;
                }

                if key.starts_with("*.") {
                    // resolve wildcard
                    result.extend(keys_for_wildcard(key).iter().filter(|k| !keys.contains(k.as_str())).map(|k| Completion::new(format!("${k}"), 0)));
                } else if key.starts_with('@') {
                    result.push(Completion::new(key.to_string(), 1));
                } else {
                    result.push(Completion::new(format!("${key}"), 0));
                }
            }
            sort(&mut result);
            result
        })
    }
}

fn functions() -> Vec<Completion> {
    const COLOR: &str = "a color (e.g. #f00), a reference (e.g. $Other.key) or a color function";
    const RGB: &str = "0-255 or 0-100%";
    const DERIVED: &str = "(optional) [derived]";
    const WEIGHT: &str = "(optional) 0-100%, default is 50%";
    const MIX_OPTIONS: &str = "(optional) [rgb|lrgb|oklab] [derived] [lazy]";

    let hue = ("hue", "0-360 representing degrees");
    let (saturation, lightness) = (("saturation", "0-100%"), ("lightness", "0-100%"));
    let hsl_increase_decrease = [("color", COLOR), ("amount", "0-100%"), ("options", "(optional) [relative] [autoInverse] [noAutoInverse] [lazy] [derived]")];
    let hsl_change = [("color", COLOR), ("value", "0-100%"), ("options", DERIVED)];
    let insets = [("top", "top inset"), ("left", "left inset"), ("bottom", "bottom inset"), ("right", "right inset")];
    let line = [("lineColor", COLOR), ("lineThickness", "(optional) line thickness, default is 1"), ("arc", "(optional) arc diameter of corners")];

    let f = |name: &str, params: &[(&'static str, &'static str)]| Completion {
        text: name.to_string(),
        relevance: 10,
        parameters: Some(Rc::new(params.iter().map(|&(name, description)| Parameter { name, description }).collect())),
    };
    let mut result = vec![
        f(
            "if",
            &[
                ("condition", "evaluates to true if: is not \"null\" and is not \"false\" and is not an integer with zero value"),
                ("trueValue", "used if condition is true"),
                ("falseValue", "used if condition is false"),
            ],
        ),
        f("lazy", &[("uiKey", "UI key (without leading '$')")]),
        f("systemColor", &[("name", "system color name"), ("defaultValue", "default color value used if system color is not available")]),
        f("rgb", &[("red", RGB), ("green", RGB), ("blue", RGB)]),
        f("rgba", &[("red", RGB), ("green", RGB), ("blue", RGB), ("alpha", RGB)]),
        f("hsl", &[hue, saturation, lightness]),
        f("hsla", &[hue, saturation, lightness, ("alpha", "0-100%")]),
    ];
    for name in ["lighten", "darken", "saturate", "desaturate", "fadein", "fadeout"] {
        result.push(f(name, &hsl_increase_decrease));
    }
    result.push(f("fade", &[("color", COLOR), ("amount", "0-100%"), ("options", DERIVED)]));
    result.push(f("spin", &[("color", COLOR), ("angle", "number of degrees to rotate (0-360)"), ("options", DERIVED)]));
    result.push(f("changeHue", &[("color", COLOR), ("angle", "number of degrees (0-360)"), ("options", DERIVED)]));
    for name in ["changeSaturation", "changeLightness", "changeAlpha"] {
        result.push(f(name, &hsl_change));
    }
    result.extend([
        f("mix", &[("color1", COLOR), ("color2", COLOR), ("weight", WEIGHT), ("options", MIX_OPTIONS)]),
        f("tint", &[("color", COLOR), ("weight", WEIGHT), ("options", MIX_OPTIONS)]),
        f("shade", &[("color", COLOR), ("weight", WEIGHT), ("options", MIX_OPTIONS)]),
        f("contrast", &[("color", COLOR), ("dark", COLOR), ("light", COLOR), ("threshold", "(optional) 0-100%, default is 43%")]),
        f("over", &[("foreground", COLOR), ("background", COLOR)]),
        // border functions (multiple functions separated by spaces build a compound border)
        f("empty", &insets),
        f("line", &line),
        f("line", &[&insets[..], &line].concat()),
        f(
            "matte",
            &[("top", "top line width"), ("left", "left line width"), ("bottom", "bottom line width"), ("right", "right line width"), ("matteColor", COLOR)],
        ),
    ]);
    sort(&mut result);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        use CompletionKind::*;
        for (line, kind) in [
            ("", Some(Key)),
            ("But", Some(Key)),
            (" # x", None),
            ("a = ", Some(Value)),
            ("a = li", Some(Value)),
            ("a = @x", Some(Reference)),
            ("a = lighten($B.", Some(Reference)),
            ("a = lighten($B.c,", Some(Value)),
            ("a = #f", None),
        ] {
            assert_eq!(CompletionKind::of(line), kind, "{line}");
        }
    }

    fn texts(content: &str) -> Vec<String> {
        let t = FlatSyntaxTextArea::new();
        t.set_text(content);
        t.set_caret_position(content.chars().count());
        CompletionProvider::default().completions(&t).iter().map(|m| m.completion.to_string()).collect()
    }

    #[test]
    fn completions() {
        assert_eq!(texts("a = li"), ["lighten (color, amount, options)", "line (lineColor, lineThickness, arc)", "line (top, left, bottom, right, lineColor, lineThickness, arc)"]);
        assert_eq!(texts("Button.background"), ["Button.background = "]);
        assert_eq!(texts("Button.default.focusedB"), ["Button.default.focusedBackground = ", "Button.default.focusedBorderColor = "]);
        assert!(texts("ButtonUI").contains(&"ButtonUI = ".to_string()));
        assert_eq!(texts("my.key.one = 1\nmy."), ["my.key", "my.key.one = "]);
        assert_eq!(texts("my.key = 1\n@x = 2\na = $my"), ["$my.key"]);
        assert_eq!(texts("my.key = 1\n@x = 2\na = @"), ["@x"]);
        assert_eq!(texts("# a"), [] as [&str; 0]);
    }
}
