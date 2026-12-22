//! Editor actions (port of `FlatSyntaxTextAreaActions` and of the default actions of RSyntaxTextArea).

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use flatlaf::defaults::loader;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::color_chooser;
use flatlaf::swing::text;
use flatlaf::ui::component::Kind;
use flatlaf::{Color, Component, Point};

use crate::color_pipette;
use crate::prefs;
use crate::syntax_text_area::FlatSyntaxTextArea;

pub const DUPLICATE_LINES_UP: &str = "FlatLaf.DuplicateLinesUpAction";
pub const DUPLICATE_LINES_DOWN: &str = "FlatLaf.DuplicateLinesDownAction";
pub const INCREMENT_NUMBER: &str = "FlatLaf.IncrementNumberAction";
pub const DECREMENT_NUMBER: &str = "FlatLaf.DecrementNumberAction";
pub const INSERT_COLOR: &str = "FlatLaf.InsertColorAction";
pub const PICK_COLOR: &str = "FlatLaf.PickColorAction";

pub const TOGGLE_COMMENT: &str = "RSTA.ToggleCommentAction";
pub const DECREASE_INDENT: &str = "RSTA.DecreaseIndentAction";
pub const GO_TO_MATCHING_BRACKET: &str = "RSTA.GoToMatchingBracketAction";
pub const DELETE_LINE: &str = "RTA.DeleteLineAction";
pub const JOIN_LINES: &str = "RTA.JoinLinesAction";
pub const LINE_UP: &str = "RTA.LineUpAction";
pub const LINE_DOWN: &str = "RTA.LineDownAction";
pub const DELETE_REST_OF_LINE: &str = "RTA.DeleteRestOfLineAction";
pub const DELETE_PREV_WORD: &str = "RTA.DeletePrevWordAction";
pub const NEXT_OCCURRENCE: &str = "RTA.NextOccurrenceAction";
pub const PREV_OCCURRENCE: &str = "RTA.PrevOccurrenceAction";
pub const DUMB_COMPLETE_WORD: &str = "RTA.DumbCompleteWordAction";
pub const TOGGLE_OVERWRITE: &str = "RTA.ToggleTextModeAction";

/// Key bindings that are not in the input map of text areas.
const KEYS: &[(&str, &str)] = &[
    ("menu alt UP", DUPLICATE_LINES_UP),
    ("menu alt DOWN", DUPLICATE_LINES_DOWN),
    ("menu UP", INCREMENT_NUMBER),
    ("menu DOWN", DECREMENT_NUMBER),
    // for German keyboards where Ctrl+/ does not work
    ("menu 7", TOGGLE_COMMENT),
    ("menu SLASH", TOGGLE_COMMENT),
    ("menu OPEN_BRACKET", GO_TO_MATCHING_BRACKET),
    ("menu D", DELETE_LINE),
    ("menu J", JOIN_LINES),
    ("menu K", NEXT_OCCURRENCE),
    ("menu shift K", PREV_OCCURRENCE),
    ("menu DELETE", DELETE_REST_OF_LINE),
    ("menu BACK_SPACE", DELETE_PREV_WORD),
    ("menu ENTER", DUMB_COMPLETE_WORD),
    ("alt UP", LINE_UP),
    ("alt DOWN", LINE_DOWN),
    ("shift TAB", DECREASE_INDENT),
    ("INSERT", TOGGLE_OVERWRITE),
    ("menu Z", "undo"),
    ("menu Y", "redo"),
];

/// The action for a key stroke.
pub fn action_for_key(key: &KeyStroke) -> Option<&'static str> {
    let menu = if cfg!(target_os = "macos") { "meta" } else { "ctrl" };
    let key = key.to_string();
    // order of modifiers is fixed
    KEYS.iter().find(|(k, _)| KeyStroke::parse(&k.replace("menu", menu)).is_some_and(|k| k.to_string() == key)).map(|(_, a)| *a)
}

/// Performs an action. Returns `false` if the action is not known.
pub fn perform(t: &FlatSyntaxTextArea, action: &str) -> bool {
    let editable = t.is_editable() && t.is_enabled();
    let dot = t.caret_position();
    let move_to = |pos: usize, extend: bool| text::move_caret(t.component(), pos, extend);
    match action {
        "caret-begin-line" => move_to(begin_line(t), false),
        "selection-begin-line" => move_to(begin_line(t), true),
        "caret-next-word" => move_to(next_word(t, dot), false),
        "selection-next-word" => move_to(next_word(t, dot), true),
        "caret-previous-word" => move_to(previous_word(t, dot), false),
        "selection-previous-word" => move_to(previous_word(t, dot), true),
        "select-word" => select_word(t),
        "select-line" => {
            let r = t.line_range(t.line_of_offset(dot));
            t.select(r.start, r.end);
        }
        GO_TO_MATCHING_BRACKET => {
            if let Some((_, other)) = t.matching_brackets() {
                move_to(other + 1, false);
            }
        }
        NEXT_OCCURRENCE => go_to_occurrence(t, true),
        PREV_OCCURRENCE => go_to_occurrence(t, false),
        "insert-break" | "insert-tab" | DUPLICATE_LINES_UP | DUPLICATE_LINES_DOWN | INCREMENT_NUMBER | DECREMENT_NUMBER | INSERT_COLOR | PICK_COLOR | TOGGLE_COMMENT | DECREASE_INDENT
        | DELETE_LINE | JOIN_LINES | LINE_UP | LINE_DOWN | DELETE_REST_OF_LINE | DELETE_PREV_WORD | DUMB_COMPLETE_WORD | "delete-previous-word" | "delete-next-word"
            if !editable => {}
        "insert-break" => insert_break(t),
        "insert-tab" => insert_tab(t),
        DECREASE_INDENT => edit_lines(t, |line| match line.first() {
            Some('\t') => (1, ""),
            _ => (line.iter().take(5).take_while(|c| **c == ' ').count(), ""),
        }),
        TOGGLE_COMMENT => {
            let (first, last) = selected_lines(t);
            let commented = (first..=last).all(|l| t.text_range(t.line_range(l)).starts_with('#'));
            edit_lines(t, |_| if commented { (1, "") } else { (0, "#") });
        }
        DUPLICATE_LINES_UP => duplicate_lines(t, true),
        DUPLICATE_LINES_DOWN => duplicate_lines(t, false),
        INCREMENT_NUMBER => increment(t, true),
        DECREMENT_NUMBER => increment(t, false),
        INSERT_COLOR => insert_color(t),
        PICK_COLOR => pick_color(t),
        DELETE_LINE => {
            let (first, last) = selected_lines(t);
            let start = t.line_range(first).start;
            let end = (t.line_range(last).end + 1).min(t.doc().len());
            t.replace_range("", start..end);
        }
        JOIN_LINES => {
            let end = t.line_range(t.line_of_offset(dot)).end;
            if end < t.doc().len() {
                t.replace_range("", end..end + 1);
            }
        }
        LINE_UP => move_lines(t, true),
        LINE_DOWN => move_lines(t, false),
        DELETE_REST_OF_LINE => {
            let end = t.line_range(t.line_of_offset(dot)).end;
            delete_and_keep_selection(t, dot..end);
        }
        DELETE_PREV_WORD | "delete-previous-word" => {
            let start = t.selection_start();
            delete_and_keep_selection(t, previous_word(t, start)..start);
        }
        "delete-next-word" => {
            let start = t.selection_start();
            t.replace_range("", start..next_word(t, start));
        }
        DUMB_COMPLETE_WORD => dumb_complete_word(t),
        TOGGLE_OVERWRITE => t.set_overwrite_mode(!t.is_overwrite_mode()),
        _ => return false,
    }
    true
}

/// Inserts a typed character. Returns `false` if default processing is sufficient.
pub fn type_char(t: &FlatSyntaxTextArea, ch: char) -> bool {
    let range = t.selection_start()..t.selection_end();
    if !range.is_empty() {
        // surround selected text
        let close = match ch {
            '(' => ')',
            '[' => ']',
            '{' => '}',
            '"' | '\'' | '`' => ch,
            _ => return false,
        };
        let text = t.text_range(range.clone());
        let (mark, dot) = (t.caret_mark(), t.caret_position());
        // delimiters are inserted as one edit
        t.replace_range(&format!("{ch}{text}{close}"), range.clone());
        t.select(mark + 1, dot + 1);
        return true;
    }
    if t.is_overwrite_mode() && t.doc().char_at(range.start).is_some_and(|c| c != '\n') {
        t.replace_range(&ch.to_string(), range.start..range.start + 1);
        return true;
    }
    false
}

//---- lines ----

/// First and last selected line. The last line is not included if the selection ends at its start.
fn selected_lines(t: &FlatSyntaxTextArea) -> (usize, usize) {
    let (start, end) = (t.selection_start(), t.selection_end());
    let first = t.line_of_offset(start);
    let mut last = t.line_of_offset(end);
    if last > first && t.line_range(last).start == end {
        last -= 1;
    }
    (first, last)
}

/// Replaces chars at the start of the selected lines. The function returns the number of removed chars and the new text.
fn edit_lines(t: &FlatSyntaxTextArea, f: impl Fn(&[char]) -> (usize, &'static str)) {
    let (first, last) = selected_lines(t);
    let range = t.line_range(first).start..t.line_range(last).end;
    let old = t.text_range(range.clone());
    let (mut mark, mut dot) = (t.caret_mark(), t.caret_position());
    let (old_mark, old_dot) = (mark, dot);
    let mut lines = Vec::new();
    let mut start = range.start;
    for line in old.split('\n') {
        let chars: Vec<char> = line.chars().collect();
        let (removed, inserted) = f(&chars);
        for (new, old) in [(&mut mark, old_mark), (&mut dot, old_dot)] {
            if old >= start {
                *new = *new + inserted.chars().count() - removed.min(old - start);
            }
        }
        lines.push(format!("{inserted}{}", chars[removed..].iter().collect::<String>()));
        start += chars.len() + 1;
    }
    let new = lines.join("\n");
    if new != old {
        t.replace_range(&new, range);
        t.select(mark, dot);
    }
}

fn delete_and_keep_selection(t: &FlatSyntaxTextArea, range: Range<usize>) {
    let adjust = |o: usize| if o <= range.start { o } else { o.max(range.end) - range.len() };
    let (mark, dot) = (adjust(t.caret_mark()), adjust(t.caret_position()));
    t.replace_range("", range);
    t.select(mark, dot);
}

fn insert_break(t: &FlatSyntaxTextArea) {
    let range = t.selection_start()..t.selection_end();
    if !range.is_empty() {
        return t.replace_range("\n", range);
    }
    // keep indentation
    let dot = range.start;
    let line = t.line_range(t.line_of_offset(dot));
    let is_space = |c: &char| *c == ' ' || *c == '\t';
    let (indent, before, after) = t.doc().with_chars(|text| {
        let before = &text[line.start..dot];
        let indent = before.iter().take_while(|c| is_space(c)).count();
        (before[..indent].iter().collect::<String>(), indent < before.len(), text[dot..line.end].iter().take_while(|c| is_space(c)).count())
    });
    if indent.is_empty() && dot > line.start {
        t.replace_range("\n", range);
    } else {
        // whitespace at caret is removed; the line is empty if there is only whitespace before the caret
        let start = if before { dot } else { line.start };
        t.replace_range(&format!("\n{indent}"), start..dot + after);
    }
}

fn insert_tab(t: &FlatSyntaxTextArea) {
    if t.selection_start() < t.selection_end() {
        edit_lines(t, |_| (0, "\t"));
    } else {
        t.replace_selection("\t");
    }
}

fn duplicate_lines(t: &FlatSyntaxTextArea, up: bool) {
    let (first, last) = selected_lines(t);
    let start = t.line_range(first).start;
    let mut text = t.text_range(start..t.line_range(last).end);
    text.push('\n');
    let len = text.chars().count();
    t.replace_range(&text, start..start);
    let new_start = if up { start } else { start + len };
    t.select(new_start, new_start + len - 1);
}

fn move_lines(t: &FlatSyntaxTextArea, up: bool) {
    let (first, last) = selected_lines(t);
    let lines = t.line_range(first).start..t.line_range(last).end;
    let len = lines.len();
    let text = t.text_range(lines.clone());
    let start = if up {
        if first == 0 {
            return;
        }
        let other = t.line_range(first - 1);
        t.replace_range(&format!("{text}\n{}", t.text_range(other.clone())), other.start..lines.end);
        other.start
    } else {
        if last + 1 >= t.line_starts().len() {
            return;
        }
        let other = t.line_range(last + 1);
        t.replace_range(&format!("{}\n{text}", t.text_range(other.clone())), lines.start..other.end);
        lines.start + other.len() + 1
    };
    t.select(start, start + len);
}

//---- words ----

#[derive(PartialEq, Clone, Copy)]
enum CharClass {
    Word,
    Space,
    Other,
}

fn class(c: char) -> CharClass {
    match c {
        '_' => CharClass::Word,
        c if c.is_alphanumeric() => CharClass::Word,
        c if c.is_whitespace() => CharClass::Space,
        _ => CharClass::Other,
    }
}

fn begin_line(t: &FlatSyntaxTextArea) -> usize {
    let dot = t.caret_position();
    let line = t.line_range(t.line_of_offset(dot));
    let start = line.start;
    let indent = t.doc().with_chars(|text| text[line].iter().take_while(|c| c.is_whitespace()).count());
    if dot == start + indent {
        start
    } else {
        start + indent
    }
}

fn previous_word(t: &FlatSyntaxTextArea, pos: usize) -> usize {
    let start = t.line_range(t.line_of_offset(pos)).start;
    if pos == start {
        return pos.saturating_sub(1);
    }
    t.doc().with_chars(|text| {
        let mut i = pos;
        while i > start && class(text[i - 1]) == CharClass::Space {
            i -= 1;
        }
        if i > start {
            let c = class(text[i - 1]);
            while i > start && class(text[i - 1]) == c {
                i -= 1;
            }
        }
        i
    })
}

fn next_word(t: &FlatSyntaxTextArea, pos: usize) -> usize {
    let end = t.line_range(t.line_of_offset(pos)).end;
    t.doc().with_chars(|text| {
        if pos == end {
            return (pos + 1).min(text.len());
        }
        let c = class(text[pos]);
        let mut i = pos;
        while i < end && class(text[i]) == c {
            i += 1;
        }
        while i < end && class(text[i]) == CharClass::Space {
            i += 1;
        }
        i
    })
}

fn select_word(t: &FlatSyntaxTextArea) {
    let dot = t.caret_position();
    let line = t.line_range(t.line_of_offset(dot));
    if line.is_empty() {
        return;
    }
    let (start, end) = t.doc().with_chars(|text| {
        let i = if dot == line.end { dot - 1 } else { dot };
        let c = class(text[i]);
        if c == CharClass::Other {
            return (dot, dot);
        }
        let start = (line.start..i).rev().take_while(|i| class(text[*i]) == c).last().unwrap_or(i);
        let end = (i..line.end).take_while(|i| class(text[*i]) == c).last().unwrap_or(i) + 1;
        (start, end)
    });
    t.select(start, end);
}

/// Finds text in a text. The search starts at the given position (or ends there if searching backward).
fn find(text: &[char], word: &[char], pos: usize, forward: bool) -> Option<usize> {
    if word.is_empty() || word.len() > text.len() {
        return None;
    }
    let matches = |i: &usize| text[*i..*i + word.len()] == *word;
    if forward {
        (pos..=text.len() - word.len()).find(matches)
    } else {
        (0..=pos.checked_sub(word.len())?).rev().find(matches)
    }
}

fn go_to_occurrence(t: &FlatSyntaxTextArea, forward: bool) {
    let Some(word) = t.selected_text() else { return };
    let word: Vec<char> = word.chars().collect();
    let pos = if forward { t.selection_end() } else { t.selection_start() };
    if let Some(i) = t.doc().with_chars(|text| find(text, &word, pos, forward)) {
        t.select(i, i + word.len());
    }
}

/// Completes the word before the caret with the nearest previous word that has the same start.
fn dumb_complete_word(t: &FlatSyntaxTextArea) {
    let dot = t.caret_position();
    let completion = t.doc().with_chars(|text| {
        let is_word = |i: usize| class(text[i]) == CharClass::Word;
        let start = (0..dot).rev().take_while(|i| is_word(*i)).last()?;
        let prefix = &text[start..dot];
        let mut end = start;
        while let Some(i) = find(text, prefix, end, false) {
            let word_end = (i..start).take_while(|i| is_word(*i)).last()? + 1;
            if (i == 0 || !is_word(i - 1)) && word_end > i + prefix.len() {
                return Some(text[i + prefix.len()..word_end].iter().collect::<String>());
            }
            end = i + prefix.len() - 1;
        }
        None
    });
    if let Some(s) = completion {
        t.replace_range(&s, dot..dot);
    }
}

//---- numbers and colors ----

/// Range of the color at a position.
pub fn find_color_at(text: &[char], position: usize) -> Option<Range<usize>> {
    // find first '#' or hex digit
    let start = (0..position).rev().take_while(|i| text[*i] == '#' || text[*i].is_ascii_hexdigit()).last().unwrap_or(position);
    // find last hex digit
    let end = position + text[position..].iter().take_while(|c| c.is_ascii_hexdigit()).count();
    // check for valid length (#RGB, #RGBA, #RRGGBB or #RRGGBBAA) and whether starts with '#'
    (matches!(end - start, 4 | 5 | 7 | 9) && text[start] == '#').then_some(start..end)
}

fn color_at_caret(t: &FlatSyntaxTextArea) -> Option<Range<usize>> {
    t.doc().with_chars(|text| find_color_at(text, t.caret_position()))
}

/// Formats a color as short as possible (#RGB, #RGBA, #RRGGBB or #RRGGBBAA).
pub fn color_to_string(color: Color) -> String {
    let parts = [color.red(), color.green(), color.blue(), color.alpha()];
    let count = if color.alpha() != 255 { 4 } else { 3 };
    let short = parts.iter().all(|p| p >> 4 == p & 0xf);
    let digits = parts[..count].iter().map(|p| if short { format!("{:x}", p & 0xf) } else { format!("{p:02x}") });
    format!("#{}", digits.collect::<String>())
}

fn increment(t: &FlatSyntaxTextArea, increment: bool) {
    if let Some(color) = color_at_caret(t) {
        increment_color(t, color, increment);
        return;
    }
    let dot = t.caret_position();
    let range = t.doc().with_chars(|text| {
        let before = text[..dot].iter().rev().take_while(|c| c.is_ascii_digit()).count();
        let after = text[dot..].iter().take_while(|c| c.is_ascii_digit()).count();
        dot - before..dot + after
    });
    if let Ok(number) = t.text_range(range.clone()).parse::<i64>() {
        let new = if increment { number.checked_add(1) } else { number.checked_sub(1) };
        if let Some(new) = new.filter(|n| *n >= 0) {
            t.replace_range(&new.to_string(), range);
        }
    }
}

/// Changes the part of a color (red, green, blue or alpha) at the caret.
fn increment_color(t: &FlatSyntaxTextArea, color: Range<usize>, increment: bool) {
    let dot = t.caret_position();
    let digits = if color.len() <= 5 { 1 } else { 2 };
    let first = color.start + 1;
    let start = if digits == 1 {
        dot.saturating_sub(1)
    } else {
        // the caret may be before '#'
        let offset = dot.saturating_sub(first);
        (first + offset + offset % 2).saturating_sub(2)
    };
    let start = start.max(first);
    let Ok(number) = i32::from_str_radix(&t.text_range(start..start + digits), 16) else { return };

    // wrap numbers if less than zero or too large
    let count = if digits == 1 { 16 } else { 256 };
    let number = (number + if increment { 1 } else { -1 }).rem_euclid(count);
    t.replace_range(&if digits == 1 { format!("{number:x}") } else { format!("{number:02x}") }, start..start + digits);
}

/// Replaces the color at the caret (or inserts a color) and shows changes immediately. Preview changes are not recorded for undo.
struct ColorPreview {
    text_area: Component,
    start: usize,
    old: String,
    len: Cell<usize>,
}

impl ColorPreview {
    fn new(t: &FlatSyntaxTextArea) -> Rc<ColorPreview> {
        let range = color_at_caret(t).unwrap_or(t.caret_position()..t.caret_position());
        Rc::new(ColorPreview { text_area: t.component(), start: range.start, old: t.text_range(range.clone()), len: Cell::new(range.len()) })
    }
    fn text_area(&self) -> Option<FlatSyntaxTextArea> {
        Some(self.text_area).filter(|c| c.is_alive()).and_then(FlatSyntaxTextArea::of)
    }
    fn set_text(&self, t: &FlatSyntaxTextArea, s: &str) {
        if t.text_range(self.start..self.start + self.len.get()) != s {
            t.replace_range(s, self.start..self.start + self.len.get());
            self.len.set(s.chars().count());
        }
    }
    fn preview(&self, color: Color) {
        if let Some(t) = self.text_area() {
            t.doc().without_undo(|| self.set_text(&t, &color_to_string(color)));
        }
    }
    fn finish(&self, color: Option<Color>) {
        if let Some(t) = self.text_area() {
            // restore original string
            t.doc().without_undo(|| self.set_text(&t, &self.old));
            // update editor
            if let Some(c) = color {
                self.set_text(&t, &color_to_string(c));
            }
        }
    }
}

const KEY_SELECTED_TAB: &str = "colorchooser.selectedTab";

fn insert_color(t: &FlatSyntaxTextArea) {
    thread_local!(static LAST_LOCATION: Cell<Option<Point>> = const { Cell::new(None) });

    // find current color at caret
    let preview = ColorPreview::new(t);
    let current = loader::parse_color(&preview.old).unwrap_or(Color::WHITE);

    // create color chooser
    let chooser = Component::color_chooser(current);
    let tabbed_pane = chooser.child(0).filter(|c| c.kind() == Kind::TabbedPane);
    if let Some(p) = tabbed_pane {
        let selected = prefs::state().get_int(KEY_SELECTED_TAB, -1);
        if selected >= 0 && selected < p.tab_count() as i32 {
            p.set_selected_index(Some(selected as usize));
        }
    }

    // update editor immediately for live preview
    let p = preview.clone();
    chooser.on_change(move |c| p.preview(c.chooser_color()));

    // show color chooser dialog
    let dialog: Rc<Cell<Option<Component>>> = Rc::default();
    let d = dialog.clone();
    let shown = color_chooser::show_chooser(t.window(), "Insert Color", chooser, move |color| {
        preview.finish(color);
        // remember selected tab
        if let (Some(_), Some(p)) = (color, tabbed_pane) {
            prefs::state().put_int(KEY_SELECTED_TAB, p.selected_index().map_or(-1, |i| i as i32));
        }
        LAST_LOCATION.set(d.get().filter(|d| d.is_alive()).map(|d| d.location()));
    });
    dialog.set(Some(shown));
    if let Some(l) = LAST_LOCATION.get() {
        shown.set_location(l.x, l.y);
    }
}

fn pick_color(t: &FlatSyntaxTextArea) {
    let preview = ColorPreview::new(t);
    let p = preview.clone();
    color_pipette::pick(t.window(), move |c| p.preview(c), move |c| preview.finish(c));
}

//---- popup menu ----

pub fn show_popup_menu(t: &FlatSyntaxTextArea, x: i32, y: i32) {
    t.request_focus();
    // move caret if there is no selection
    if t.selection_start() == t.selection_end() {
        t.set_caret_position(text::view_to_model(t.component(), x, y));
    }
    let popup = Component::new_popup_menu();
    let c = t.component();
    let doc = t.doc();
    let has_selection = t.selection_start() < t.selection_end();
    let add = |text: &str, enabled: bool, action: &'static str| {
        let item = Component::menu_item(text);
        item.set_enabled(enabled);
        item.on_action(move |_| {
            if let Some(t) = FlatSyntaxTextArea::of(c) {
                t.perform_action(action);
            }
        });
        popup.add(item);
    };
    let editable = t.is_editable();
    add(if doc.can_undo() { "Undo" } else { "Can't Undo" }, doc.can_undo(), "undo");
    add(if doc.can_redo() { "Redo" } else { "Can't Redo" }, doc.can_redo(), "redo");
    popup.add_separator();
    add("Cut", has_selection && editable, "cut-to-clipboard");
    add("Copy", has_selection, "copy-to-clipboard");
    add("Paste", editable, "paste-from-clipboard");
    add("Delete", has_selection && editable, "delete-previous");
    popup.add_separator();
    add("Select All", true, "select-all");
    popup.show_popup(c, x, y);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unescape(s: &str) -> (String, usize, usize) {
        let mut text = String::new();
        let (mut dot, mut mark) = (0, None);
        let mut chars = s.chars();
        while let Some(c) = chars.next() {
            match c {
                '^' => dot = text.chars().count(),
                '~' => mark = Some(text.chars().count()),
                '\\' => text.push(match chars.next() {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    c => c.unwrap(),
                }),
                c => text.push(c),
            }
        }
        (text, dot, mark.unwrap_or(dot))
    }

    #[test]
    fn same_as_rsyntaxtextarea() {
        let t = FlatSyntaxTextArea::new();
        let mut errors = Vec::new();
        for line in include_str!("../tests/actions.txt").lines() {
            let mut parts = line.splitn(3, " | ");
            let (action, before, after) = (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap());
            let (text, dot, mark) = unescape(before);
            t.set_text(&text);
            t.doc().discard_all_edits();
            t.select(mark, dot);
            match action.trim_end().strip_prefix("typed ") {
                Some(ch) => {
                    let ch = ch.chars().next().unwrap();
                    if !type_char(&t, ch) {
                        t.replace_selection(&ch.to_string());
                    }
                }
                None => assert!(t.perform_action(action.trim_end()), "unknown action {action}"),
            }
            let result = (t.doc().text(), t.caret_position(), t.caret_mark());
            if result != unescape(after) {
                errors.push(format!("{line}\n    {result:?}"));
            }
            // edits are undone in one step
            if t.doc().text() != text {
                t.doc().undo();
                assert_eq!(t.doc().text(), text, "undo {line}");
            }
        }
        assert!(errors.is_empty(), "{} errors\n{}", errors.len(), errors.join("\n"));
    }

    #[test]
    fn colors() {
        let find = |s: &str, p| find_color_at(&s.chars().collect::<Vec<_>>(), p);
        assert_eq!(find("a = #fff", 6), Some(4..8));
        assert_eq!(find("a = #12345678;", 13), Some(4..13));
        assert_eq!(find("a = #12", 6), None);
        assert_eq!(find("a = 1234", 6), None);
        assert_eq!(color_to_string(Color::rgb(0x11, 0x22, 0x33)), "#123");
        assert_eq!(color_to_string(Color::rgba(0x11, 0x22, 0x33, 0x44)), "#1234");
        assert_eq!(color_to_string(Color::rgb(0x11, 0x22, 0x34)), "#112234");
        assert_eq!(color_to_string(Color::rgba(0x11, 0x22, 0x33, 0x4a)), "#1122334a");
    }

    #[test]
    fn color_preview_is_undone_in_one_step() {
        let t = FlatSyntaxTextArea::new();
        t.set_text("a = #fff\n");
        t.doc().discard_all_edits();
        t.set_caret_position(6);
        let p = ColorPreview::new(&t);
        p.preview(Color::rgb(1, 2, 3));
        assert_eq!(t.doc().text(), "a = #010203\n");
        p.preview(Color::rgb(0x11, 0x22, 0x33));
        p.finish(Some(Color::rgb(3, 2, 1)));
        assert_eq!(t.doc().text(), "a = #030201\n");
        t.doc().undo();
        assert_eq!(t.doc().text(), "a = #fff\n");
        assert!(!t.doc().can_undo());

        let p = ColorPreview::new(&t);
        p.preview(Color::rgb(1, 2, 3));
        p.finish(None);
        assert_eq!(t.doc().text(), "a = #fff\n");
    }

    #[test]
    fn keys() {
        let key = |s: &str| action_for_key(&KeyStroke::parse(s).unwrap());
        assert_eq!(key("alt UP"), Some(LINE_UP));
        assert_eq!(key("shift TAB"), Some(DECREASE_INDENT));
        if !cfg!(target_os = "macos") {
            assert_eq!(key("ctrl alt UP"), Some(DUPLICATE_LINES_UP));
            assert_eq!(key("shift ctrl K"), Some(PREV_OCCURRENCE));
        }
        assert_eq!(key("UP"), None);
    }
}
