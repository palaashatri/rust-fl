//! Searches and replaces text (replacement for `SearchEngine` and `SearchContext` of RSyntaxTextArea).

use std::ops::Range;

use regex::{Captures, Regex, RegexBuilder};

use crate::syntax_text_area::FlatSyntaxTextArea;

/// What to search and how.
#[derive(Clone, Debug)]
pub struct SearchContext {
    pub search_for: String,
    pub replace_with: String,
    pub match_case: bool,
    pub whole_word: bool,
    pub regular_expression: bool,
    pub search_forward: bool,
    /// Continue at the other end of the text.
    pub search_wrap: bool,
}

impl Default for SearchContext {
    fn default() -> Self {
        SearchContext {
            search_for: String::new(),
            replace_with: String::new(),
            match_case: false,
            whole_word: false,
            regular_expression: false,
            search_forward: true,
            search_wrap: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchResult {
    /// Number of found or replaced matches.
    pub count: usize,
    /// Number of matches in the text.
    pub marked_count: usize,
}

struct Match {
    /// Range in chars.
    range: Range<usize>,
    replacement: String,
}

impl SearchContext {
    /// `None` if there is nothing to search for or if the regular expression is invalid.
    fn regex(&self) -> Option<Regex> {
        if self.search_for.is_empty() {
            return None;
        }
        let pattern = if self.regular_expression { self.search_for.clone() } else { regex::escape(&self.search_for) };
        RegexBuilder::new(&pattern).case_insensitive(!self.match_case).multi_line(true).build().ok()
    }

    fn matches(&self, text: &str) -> Vec<Match> {
        let Some(regex) = self.regex() else { return Vec::new() };
        let is_word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        let mut result = Vec::new();
        // convert byte offsets to char offsets
        let (mut byte, mut char) = (0, 0);
        for c in regex.captures_iter(text) {
            let m = c.get(0).unwrap();
            if m.is_empty() || self.whole_word && (is_word(text[..m.start()].chars().next_back()) || is_word(text[m.end()..].chars().next())) {
                continue;
            }
            let start = char + text[byte..m.start()].chars().count();
            let end = start + m.as_str().chars().count();
            (byte, char) = (m.end(), end);
            let replacement = if self.regular_expression { expand(&self.replace_with, &c) } else { self.replace_with.clone() };
            result.push(Match { range: start..end, replacement });
        }
        result
    }
}

/// Replaces group references (`$1`) and escape sequences.
fn expand(template: &str, captures: &Captures) -> String {
    let mut result = String::new();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n') => result.push('\n'),
                Some('t') => result.push('\t'),
                Some(c) => result.push(c),
                None => {}
            },
            '$' if chars.peek().is_some_and(char::is_ascii_digit) => {
                let mut group = chars.next().unwrap() as usize - '0' as usize;
                // use more digits if the group exists
                while let Some(d) = chars.peek().and_then(|c| c.to_digit(10)) {
                    if group * 10 + d as usize >= captures.len() {
                        break;
                    }
                    group = group * 10 + d as usize;
                    chars.next();
                }
                result.push_str(captures.get(group).map_or("", |m| m.as_str()));
            }
            c => result.push(c),
        }
    }
    result
}

fn mark(t: &FlatSyntaxTextArea, matches: &[Match]) {
    t.set_mark_all_ranges(matches.iter().map(|m| m.range.clone()).collect());
}

/// Highlights all matches.
pub fn mark_all(t: &FlatSyntaxTextArea, context: &SearchContext) -> SearchResult {
    let matches = context.matches(&t.doc().text());
    mark(t, &matches);
    SearchResult { count: 0, marked_count: matches.len() }
}

/// Selects the next match (or the previous match if searching backward) and highlights all matches.
pub fn find(t: &FlatSyntaxTextArea, context: &SearchContext) -> SearchResult {
    find_from(t, context, if context.search_forward { t.selection_end() } else { t.selection_start() }).0
}

fn find_from(t: &FlatSyntaxTextArea, context: &SearchContext, pos: usize) -> (SearchResult, Option<Match>) {
    let mut matches = context.matches(&t.doc().text());
    mark(t, &matches);
    let marked_count = matches.len();
    let found = if context.search_forward {
        matches.iter().position(|m| m.range.start >= pos).or(context.search_wrap.then_some(0))
    } else {
        matches.iter().rposition(|m| m.range.end <= pos).or(marked_count.checked_sub(1).filter(|_| context.search_wrap))
    };
    let found = found.filter(|i| *i < marked_count).map(|i| matches.swap_remove(i));
    if let Some(m) = &found {
        t.select_and_possibly_center(m.range.clone());
    }
    (SearchResult { count: found.is_some() as usize, marked_count }, found)
}

/// Replaces the selected match (or the next match if none is selected) and selects the next match.
pub fn replace(t: &FlatSyntaxTextArea, context: &SearchContext) -> SearchResult {
    let pos = if context.search_forward { t.selection_start() } else { t.selection_end() };
    let (result, found) = find_from(t, context, pos);
    let Some(m) = found else { return result };
    t.replace_range(&m.replacement, m.range.clone());

    // find next
    let pos = if context.search_forward { t.caret_position() } else { m.range.start };
    let (next, _) = find_from(t, context, pos);
    SearchResult { count: 1, marked_count: next.marked_count }
}

/// Replaces all matches.
pub fn replace_all(t: &FlatSyntaxTextArea, context: &SearchContext) -> SearchResult {
    let text = t.doc().text();
    let matches = context.matches(&text);
    if let (Some(first), Some(last)) = (matches.first(), matches.last()) {
        // use one edit
        let range = first.range.start..last.range.end;
        let chars: Vec<char> = text.chars().collect();
        let mut new = String::new();
        let mut pos = range.start;
        for m in &matches {
            new.extend(&chars[pos..m.range.start]);
            new.push_str(&m.replacement);
            pos = m.range.end;
        }
        t.replace_range(&new, range);
    }
    SearchResult { count: matches.len(), ..mark_all(t, context) }
}

#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    fn context(s: &str) -> SearchContext {
        SearchContext { search_for: s.into(), search_wrap: true, ..Default::default() }
    }
    fn ranges(c: &SearchContext, text: &str) -> Vec<Range<usize>> {
        c.matches(text).into_iter().map(|m| m.range).collect()
    }

    #[test]
    fn matches() {
        let mut c = context("ab");
        assert_eq!(ranges(&c, "äab Ab abc"), [1..3, 4..6, 7..9]);
        c.whole_word = true;
        assert_eq!(ranges(&c, "äab Ab abc"), [4..6]);
        c.whole_word = false;
        c.match_case = true;
        assert_eq!(ranges(&c, "äab Ab abc"), [1..3, 7..9]);
        c.search_for = "a.c".into();
        assert!(ranges(&c, "abc").is_empty());
        c.regular_expression = true;
        assert_eq!(ranges(&c, "abc"), [0..3]);
        c.search_for = "^x*".into();
        assert_eq!(ranges(&c, "xx\n\nx"), [0..2, 4..5]);
        c.search_for = "(".into();
        assert!(ranges(&c, "((").is_empty());
        assert!(ranges(&context(""), "abc").is_empty());
    }

    #[test]
    fn find_and_replace() {
        let t = FlatSyntaxTextArea::new();
        t.set_text("one two one\none");
        t.set_caret_position(1);
        let mut c = context("one");
        let selection = || (t.selection_start(), t.selection_end());
        let one = SearchResult { count: 1, marked_count: 3 };
        for start in [8, 12, 0] {
            assert_eq!(find(&t, &c), one);
            assert_eq!(selection(), (start, start + 3));
        }
        c.search_forward = false;
        find(&t, &c);
        assert_eq!(selection(), (12, 15));
        assert_eq!(t.mark_all_ranges(), [0..3, 8..11, 12..15]);

        c.search_forward = true;
        c.replace_with = "x".into();
        assert_eq!(replace(&t, &c), SearchResult { count: 1, marked_count: 2 });
        assert_eq!(t.doc().text(), "one two one\nx");
        assert_eq!(selection(), (0, 3));

        c.regular_expression = true;
        c.search_for = "(o)(n)e".into();
        c.replace_with = "$2$1\\n$20".into();
        assert_eq!(replace_all(&t, &c), SearchResult { count: 2, marked_count: 0 });
        assert_eq!(t.doc().text(), "no\nn0 two no\nn0\nx");
        t.doc().undo();
        assert_eq!(t.doc().text(), "one two one\nx");

        c.search_wrap = false;
        t.set_caret_position(9);
        assert_eq!(find(&t, &c), SearchResult { count: 0, marked_count: 2 });
        assert_eq!(selection(), (9, 9));
    }
}
