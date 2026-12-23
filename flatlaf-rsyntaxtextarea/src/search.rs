//! Find and replace (`SearchEngine`, `SearchContext` and `SearchResult`).

use std::cell::RefCell;
use std::ops::Range;

use fancy_regex::{Captures, Regex};
use flatlaf::swing::scroll;
use flatlaf::Rectangle;

use crate::text_area::RSyntaxTextArea;

/// What to search for and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchContext {
    pub search_for: String,
    pub replace_with: String,
    pub match_case: bool,
    pub whole_word: bool,
    /// Whether to search forward or backward from the caret or selection.
    pub forward: bool,
    /// Whether to continue at the other end of the text.
    pub wrap: bool,
    /// Whether all matches are highlighted.
    pub mark_all: bool,
    /// Whether [`SearchContext::search_for`] is a regular expression. `^` and `$` match at every line.
    /// The replacement may have groups, e.g. `$1`, and escaped chars `\n`, `\t` and `\$`.
    pub regular_expression: bool,
}

impl Default for SearchContext {
    fn default() -> SearchContext {
        SearchContext::new("")
    }
}

impl SearchContext {
    pub fn new(search_for: &str) -> SearchContext {
        SearchContext {
            search_for: search_for.into(),
            replace_with: String::new(),
            match_case: false,
            whole_word: false,
            forward: true,
            wrap: false,
            mark_all: true,
            regular_expression: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchResult {
    /// The match, or after replacing, the next match or the end of the replacement.
    pub range: Option<Range<usize>>,
    /// Number of matches that were found or replaced.
    pub count: usize,
    /// Number of matches that were highlighted.
    pub marked_count: usize,
    /// Whether the match was found after continuing at the other end of the text.
    pub wrapped: bool,
}

impl SearchResult {
    pub fn was_found(&self) -> bool {
        self.count > 0
    }
}

/// `None` if the expression is invalid.
pub(crate) fn compile_regex(context: &SearchContext) -> Option<Regex> {
    let word = if context.whole_word { r"\b" } else { "" };
    let flags = if context.match_case { "(?m)" } else { "(?mi)" };
    Regex::new(&format!("{flags}{word}{}{word}", context.search_for)).ok()
}

fn lower_case(c: char) -> char {
    let mut l = c.to_lowercase();
    l.next().filter(|_| l.next().is_none()).unwrap_or(c)
}

enum Pattern {
    Plain { chars: Vec<char>, match_case: bool, whole_word: bool },
    Regex(Regex),
    Invalid,
}

/// A text and the number of chars before bytes.
struct Text {
    text: String,
    /// indices of bytes
    offsets: Vec<usize>,
}

impl Text {
    fn new(text: String) -> Text {
        let offsets = text.char_indices().map(|(i, _)| i).chain([text.len()]).collect();
        Text { text, offsets }
    }
    fn range(&self, start: usize, end: usize) -> Range<usize> {
        self.offsets.partition_point(|o| *o < start)..self.offsets.partition_point(|o| *o < end)
    }
}

impl Pattern {
    fn new(context: &SearchContext) -> Pattern {
        if context.regular_expression {
            return compile_regex(context).map_or(Pattern::Invalid, Pattern::Regex);
        }
        let chars = context.search_for.chars().map(|c| if context.match_case { c } else { lower_case(c) }).collect();
        Pattern::Plain { chars, match_case: context.match_case, whole_word: context.whole_word }
    }
    /// All matches that are not empty.
    fn matches(&self, area: &RSyntaxTextArea) -> Vec<Range<usize>> {
        match self {
            Pattern::Plain { chars, match_case, whole_word } => area.doc().with_chars(|text| {
                let (n, mut i, mut result) = (chars.len(), 0, Vec::new());
                while i + n <= text.len() {
                    let equal = text[i..i + n].iter().zip(chars).all(|(a, b)| a == b || (!match_case && lower_case(*a) == *b));
                    let is_part = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric());
                    if equal && !(*whole_word && (i.checked_sub(1).is_some_and(|i| is_part(text.get(i))) || is_part(text.get(i + n)))) {
                        result.push(i..i + n);
                        i += n;
                    } else {
                        i += 1;
                    }
                }
                result
            }),
            Pattern::Regex(r) => {
                let text = Text::new(area.text());
                r.find_iter(&text.text).flatten().filter(|m| m.start() < m.end()).map(|m| text.range(m.start(), m.end())).collect()
            }
            Pattern::Invalid => Vec::new(),
        }
    }
    /// The first match after an offset or the last one before it.
    fn find(&self, area: &RSyntaxTextArea, from: usize, forward: bool) -> Option<Range<usize>> {
        match self {
            Pattern::Plain { chars, match_case, whole_word } => area.doc().with_chars(|text| {
                let n = chars.len();
                let is_part = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric());
                let matches = |i: &usize| {
                    let i = *i;
                    text[i..i + n].iter().zip(chars).all(|(a, b)| a == b || (!match_case && lower_case(*a) == *b))
                        && !(*whole_word && (i.checked_sub(1).is_some_and(|i| is_part(text.get(i))) || is_part(text.get(i + n))))
                };
                let i = if forward { (from..(text.len() + 1).saturating_sub(n)).find(matches) } else { (0..(from + 1).saturating_sub(n)).rev().find(matches) };
                i.map(|i| i..i + n)
            }),
            Pattern::Regex(r) => {
                let text = Text::new(area.text());
                let not_empty = |m: &fancy_regex::Match| m.start() < m.end();
                let m = if forward {
                    let mut start = text.offsets[from];
                    loop {
                        let m = r.find_from_pos(&text.text, start).ok().flatten()?;
                        if not_empty(&m) {
                            break Some(m);
                        }
                        // skip a char
                        start = text.offsets.get(text.offsets.partition_point(|o| *o <= m.start())).copied()?;
                    }
                } else {
                    r.find_iter(&text.text).flatten().take_while(|m| m.end() <= text.offsets[from]).filter(not_empty).last()
                };
                m.map(|m| text.range(m.start(), m.end()))
            }
            Pattern::Invalid => None,
        }
    }
}

/// Selects the next or previous match.
pub fn find(area: &RSyntaxTextArea, context: &SearchContext) -> SearchResult {
    area.clear_mark_all_highlights();
    let len = area.doc().len();
    if context.search_for.is_empty() || len == 0 {
        if context.mark_all {
            area.mark_all(Vec::new());
        }
        return SearchResult::default();
    }
    let start = if context.forward { area.selection_end() } else { area.selection_start() };
    if !context.wrap && start == if context.forward { len } else { 0 } {
        return SearchResult::default();
    }
    let marked_count = if context.mark_all { mark_all(area, context).marked_count } else { 0 };
    let pattern = Pattern::new(context);
    let mut range = pattern.find(area, start, context.forward);
    let mut wrapped = false;
    if range.is_none() && context.wrap {
        wrapped = true;
        range = pattern.find(area, if context.forward { 0 } else { len }, context.forward);
    }
    if let Some(r) = &range {
        select_and_possibly_center(area, r.clone(), true);
    }
    SearchResult { count: range.is_some() as usize, range, marked_count, wrapped }
}

/// Highlights all matches if [`SearchContext::mark_all`] is set; otherwise removes the highlights.
pub fn mark_all(area: &RSyntaxTextArea, context: &SearchContext) -> SearchResult {
    area.clear_mark_all_highlights();
    let ranges = if context.mark_all && !context.search_for.is_empty() { Pattern::new(context).matches(area) } else { Vec::new() };
    let marked_count = ranges.len();
    area.mark_all(ranges);
    SearchResult { marked_count, ..Default::default() }
}

/// Text for a match of a regular expression. Fails if the replacement has an invalid group.
fn replacement(c: &Captures<str>, template: &str) -> Result<String, String> {
    let chars: Vec<char> = template.chars().collect();
    let mut result = String::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\\' => {
                i += 1;
                result.push(match chars.get(i).ok_or("incomplete escape sequence at the end of the replacement")? {
                    'n' => '\n',
                    't' => '\t',
                    c => *c,
                });
                i += 1;
            }
            '$' => {
                i += 1;
                let digit = |i: usize| chars.get(i).and_then(|c| c.to_digit(10)).map(|d| d as usize);
                let mut group = digit(i).ok_or_else(|| format!("No group {}", chars.get(i).map(char::to_string).unwrap_or_default()))?;
                i += 1;
                while let Some(g) = digit(i).map(|d| group * 10 + d).filter(|g| *g < c.len()) {
                    group = g;
                    i += 1;
                }
                if group >= c.len() {
                    return Err(format!("No group {group}"));
                }
                result.push_str(c.get(group).map_or("", |m| m.as_str()));
            }
            c => {
                result.push(c);
                i += 1;
            }
        }
    }
    Ok(result)
}

/// Selects the range, replaces it and returns the end of the replacement.
fn replace_range(area: &RSyntaxTextArea, r: Range<usize>, text: &str) -> usize {
    area.select(r.start, r.end);
    let len = area.doc().len() - r.len();
    area.replace_selection(text);
    r.start + area.doc().len() - len
}

/// Replaces the selected match, or the next one, and selects the match after it.
/// Fails if the replacement for a regular expression is invalid.
pub fn replace(area: &RSyntaxTextArea, context: &SearchContext) -> Result<SearchResult, String> {
    area.clear_mark_all_highlights();
    if context.search_for.is_empty() {
        return Ok(SearchResult::default());
    }
    // the selected text is searched, too
    let start = if context.forward { area.selection_start() } else { area.selection_end() };
    area.set_caret_position(start);
    let mut result = Ok(SearchResult::default());
    area.doc().as_one_edit(|| {
        result = if context.regular_expression { replace_regex(area, context, start) } else { Ok(replace_plain(area, context)) };
    });
    result
}
fn replace_plain(area: &RSyntaxTextArea, context: &SearchContext) -> SearchResult {
    let mut result = find(area, context);
    if let Some(r) = result.range.clone() {
        let end = replace_range(area, r.clone(), &context.replace_with);
        let dot = if context.forward { end } else { r.start };
        area.set_caret_position(dot);
        let next = find(area, context);
        if next.was_found() {
            result.wrapped = next.wrapped;
        }
        let range = next.range.unwrap_or(dot..dot);
        select_and_possibly_center(area, range.clone(), true);
        result.range = Some(range);
    }
    result
}
fn find_captures<T>(area: &RSyntaxTextArea, regex: &Regex, from: usize, forward: bool, f: impl Fn(&Captures<str>) -> T) -> Option<(Range<usize>, T)> {
    let text = Text::new(area.text());
    let c = if forward {
        regex.captures_from_pos(text.text.as_str(), text.offsets[from]).ok().flatten()
    } else {
        regex.captures_iter(text.text.as_str()).flatten().take_while(|c| c.get(0).is_some_and(|m| m.end() <= text.offsets[from])).last()
    }?;
    let m = c.get(0)?;
    Some((text.range(m.start(), m.end()), f(&c)))
}
fn replace_regex(area: &RSyntaxTextArea, context: &SearchContext, start: usize) -> Result<SearchResult, String> {
    let marked_count = if context.mark_all { mark_all(area, context).marked_count } else { 0 };
    let mut result = SearchResult { marked_count, ..Default::default() };
    let Some(regex) = compile_regex(context) else { return Ok(result) };
    let mut found = find_captures(area, &regex, start, context.forward, |c| replacement(c, &context.replace_with));
    if found.is_none() && context.wrap {
        result.wrapped = true;
        let start = if context.forward { 0 } else { area.doc().len() };
        found = find_captures(area, &regex, start, context.forward, |c| replacement(c, &context.replace_with));
    }
    if let Some((r, text)) = found {
        let end = replace_range(area, r.clone(), &text?);
        let dot = if context.forward { end } else { r.start };
        let range = find_captures(area, &regex, dot, context.forward, |_| ()).map_or(dot..dot, |f| f.0);
        select_and_possibly_center(area, range.clone(), true);
        result.range = Some(range);
        result.count = 1;
    }
    Ok(result)
}

/// Replaces all matches in the whole text. The caret is moved behind the last one.
pub fn replace_all(area: &RSyntaxTextArea, context: &SearchContext) -> Result<SearchResult, String> {
    area.clear_mark_all_highlights();
    if context.search_for.is_empty() {
        return Ok(SearchResult::default());
    }
    let matches: Vec<(Range<usize>, String)> = match Pattern::new(context) {
        Pattern::Regex(r) => {
            let text = Text::new(area.text());
            let result: Result<Vec<_>, String> = r.captures_iter(text.text.as_str()).flatten().filter_map(|c| c.get(0).map(|m| Ok((text.range(m.start(), m.end()), replacement(&c, &context.replace_with)?)))).collect();
            result?
        }
        p => p.matches(area).into_iter().map(|r| (r, context.replace_with.clone())).collect(),
    };
    let mut shift = 0;
    let mut range = None;
    area.doc().as_one_edit(|| {
        for (r, text) in &matches {
            let start = (r.start as isize + shift) as usize;
            let end = replace_range(area, start..start + r.len(), text);
            shift += (end - start) as isize - r.len() as isize;
            range = Some(end..end);
        }
    });
    if let Some(r) = &range {
        select_and_possibly_center(area, r.clone(), true);
    }
    Ok(SearchResult { range, count: matches.len(), ..Default::default() })
}

/// Opens folds that contain the range and scrolls it to the center of the view if it is not visible.
pub fn select_and_possibly_center(area: &RSyntaxTextArea, range: Range<usize>, select: bool) {
    let folds = area.fold_manager();
    let mut opened = false;
    if folds.is_code_folding_supported_and_enabled() {
        opened = folds.ensure_offset_not_in_closed_fold(range.start);
        opened |= folds.ensure_offset_not_in_closed_fold(range.end);
    }
    let old = scroll::visible_rect(area.component());
    if old.is_empty() {
        if select {
            area.select(range.start, range.end);
        }
        return;
    }
    let r = area.char_rect(range.start).union(&area.char_rect(range.end));
    if opened || !(old.x <= r.x && old.y <= r.y && r.x + r.width <= old.x + old.width && r.y + r.height <= old.y + old.height) {
        let center = |pos: i32, size: i32, view: i32, total: i32| (pos - (view - size) / 2).min(total - view).max(0);
        let size = area.preferred_size();
        let x = center(r.x, r.width, old.width, area.width().max(size.width));
        let y = center(r.y, r.height, old.height, area.height().max(size.height));
        scroll::scroll_rect_to_visible(area.component(), Rectangle::new(x, y, old.width, old.height));
    }
    if select {
        area.select(range.start, range.end);
    }
}

thread_local! {
    static OCCURRENCE_TEXT: RefCell<Option<String>> = const { RefCell::new(None) };
}
/// The text for "next occurrence" if no text is selected.
pub fn selected_occurrence_text() -> Option<String> {
    OCCURRENCE_TEXT.with(|t| t.borrow().clone())
}
pub fn set_selected_occurrence_text(text: Option<&str>) {
    OCCURRENCE_TEXT.with(|t| *t.borrow_mut() = text.map(Into::into));
}
