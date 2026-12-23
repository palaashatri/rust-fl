//! Text documents (`javax.swing.text.PlainDocument`, `DefaultStyledDocument`
//! and `UndoManager`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::icons::Icon;
use crate::ui::component::Component;
use crate::util::color::Color;
use crate::util::font::Font;

/// Character attributes of styled documents. `None` inherits from the component.
#[derive(Clone, Default)]
pub struct CharStyle {
    pub family: Option<String>,
    pub size: Option<f32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: bool,
    pub strike_through: bool,
    pub superscript: bool,
    pub subscript: bool,
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    /// Icon painted instead of the text (`StyleConstants.setIcon`).
    pub icon: Option<Rc<dyn Icon>>,
    /// Embedded component (`StyleConstants.setComponent`).
    pub component: Option<Component>,
    /// Target of a hyperlink.
    pub href: Option<Rc<str>>,
}

impl CharStyle {
    /// Font for this style derived from a base font.
    pub fn font(&self, base: &Font) -> Font {
        let mut style = base.style();
        let mut flag = |f: Option<bool>, bit: i32| match f {
            Some(true) => style |= bit,
            Some(false) => style &= !bit,
            None => {}
        };
        flag(self.bold, Font::BOLD);
        flag(self.italic, Font::ITALIC);
        let mut size = self.size.unwrap_or(base.size2d());
        if self.superscript || self.subscript {
            size -= 2.0;
        }
        match &self.family {
            Some(f) => Font::new(f, style, size),
            None => base.derive_style(style).derive_size(size),
        }
    }
    fn same(&self, o: &CharStyle) -> bool {
        let icon = match (&self.icon, &o.icon) {
            (None, None) => true,
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        icon && self.family == o.family
            && self.size == o.size
            && self.bold == o.bold
            && self.italic == o.italic
            && self.underline == o.underline
            && self.strike_through == o.strike_through
            && self.superscript == o.superscript
            && self.subscript == o.subscript
            && self.foreground == o.foreground
            && self.background == o.background
            && self.component == o.component
            && self.href == o.href
    }
}

/// Horizontal alignment of a paragraph.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// Meaning of a paragraph, which determines its font.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ParagraphKind {
    #[default]
    Normal,
    /// Heading with level 1 to 6.
    Heading(u8),
    /// Text in a monospaced font.
    Preformatted,
    /// Horizontal line, if the paragraph is empty.
    Rule,
}

impl ParagraphKind {
    /// Font for paragraphs of this kind derived from the font of the component.
    pub fn font(self, base: &Font) -> Font {
        match self {
            ParagraphKind::Heading(level) => {
                const FACTORS: [f32; 6] = [2.0, 1.5, 1.17, 1.0, 0.83, 0.67];
                let f = FACTORS[(level.clamp(1, 6) - 1) as usize];
                base.derive_style(base.style() | Font::BOLD).derive_size((base.size2d() * f).round())
            }
            ParagraphKind::Preformatted => Font::new(Font::MONOSPACED, base.style(), base.size2d()),
            _ => base.clone(),
        }
    }
}

/// Marker in front of a paragraph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListMarker {
    Bullet,
    /// The number of the paragraph in the list.
    Number,
}

/// Paragraph attributes of styled documents.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParagraphStyle {
    pub align: Align,
    pub left_indent: f32,
    pub right_indent: f32,
    pub first_line_indent: f32,
    pub space_above: f32,
    pub space_below: f32,
    pub kind: ParagraphKind,
    /// Painted in the left indent.
    pub marker: Option<ListMarker>,
}

/// Change of a document: `removed` chars at `offset` were replaced by `inserted` chars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentEvent {
    pub offset: usize,
    pub removed: usize,
    pub inserted: usize,
}

pub type DocumentListener = Rc<dyn Fn(&DocumentEvent)>;
/// Filter for inserted text (`DocumentFilter`): (document, offset, removed length, text) → text to insert or `None` to reject the change.
pub type DocumentFilter = Rc<dyn Fn(&Document, usize, usize, &str) -> Option<String>>;

type Runs = Vec<(usize, CharStyle)>;
type Paragraphs = Vec<(usize, ParagraphStyle)>;

/// Text and styles before and after a change. The text is the same if only styles were changed.
struct Edit {
    offset: usize,
    removed: Vec<char>,
    removed_runs: Runs,
    inserted: Vec<char>,
    inserted_runs: Runs,
    old_paragraphs: Paragraphs,
    new_paragraphs: Paragraphs,
    style_only: bool,
    /// edits with the same number are undone together
    group: u64,
}

#[derive(Default)]
struct Undo {
    enabled: bool,
    active: bool,
    /// number of the current group; zero if edits are not grouped
    group: u64,
    last_group: u64,
    /// edits within this time are undone together
    merge_delay: Option<Duration>,
    last_edit: Option<Instant>,
    done: Vec<Edit>,
    undone: Vec<Edit>,
}

/// A text document. Offsets are char indices.
#[derive(Default)]
pub struct Document {
    text: RefCell<Vec<char>>,
    /// style runs (length, style); empty for plain documents
    runs: RefCell<Runs>,
    /// style of the paragraph starting at an offset
    paragraphs: RefCell<Paragraphs>,
    styled: Cell<bool>,
    version: Cell<u64>,
    single_line: Cell<bool>,
    listeners: RefCell<Vec<(u64, DocumentListener)>>,
    next_id: Cell<u64>,
    filter: RefCell<Option<DocumentFilter>>,
    undo: RefCell<Undo>,
}

fn split_runs(runs: &mut Runs, at: usize) -> usize {
    let mut pos = 0;
    for i in 0..runs.len() {
        if pos == at {
            return i;
        }
        if at < pos + runs[i].0 {
            let (len, st) = runs[i].clone();
            runs[i].0 = at - pos;
            runs.insert(i + 1, (len - (at - pos), st));
            return i + 1;
        }
        pos += runs[i].0;
    }
    runs.len()
}

fn merge_runs(runs: &mut Runs) {
    runs.retain(|r| r.0 > 0);
    let mut i = 1;
    while i < runs.len() {
        if runs[i].1.icon.is_none() && runs[i].1.component.is_none() && runs[i - 1].1.same(&runs[i].1) {
            runs[i - 1].0 += runs[i].0;
            runs.remove(i);
        } else {
            i += 1;
        }
    }
}

impl Document {
    /// Creates a plain text document.
    pub fn plain(text: &str) -> Document {
        let d = Document::default();
        *d.text.borrow_mut() = text.replace("\r\n", "\n").replace('\r', "\n").chars().collect();
        d
    }
    /// Creates an empty styled document.
    pub fn styled() -> Document {
        let d = Document::default();
        d.styled.set(true);
        d
    }

    pub fn is_styled(&self) -> bool {
        self.styled.get()
    }
    /// Whether line breaks are replaced with spaces (`filterNewlines`).
    pub fn set_single_line(&self, v: bool) {
        self.single_line.set(v);
    }
    /// Incremented on each modification.
    pub fn version(&self) -> u64 {
        self.version.get()
    }
    pub fn len(&self) -> usize {
        self.text.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn text(&self) -> String {
        self.text.borrow().iter().collect()
    }
    pub fn text_range(&self, start: usize, end: usize) -> String {
        let t = self.text.borrow();
        let end = end.min(t.len());
        t[start.min(end)..end].iter().collect()
    }
    pub fn char_at(&self, i: usize) -> Option<char> {
        self.text.borrow().get(i).copied()
    }
    pub fn with_chars<R>(&self, f: impl FnOnce(&[char]) -> R) -> R {
        f(&self.text.borrow())
    }
    pub fn line_count(&self) -> usize {
        self.text.borrow().iter().filter(|c| **c == '\n').count() + 1
    }
    /// Start and end offset (without line break) of the line that contains the offset.
    pub fn line_at(&self, offset: usize) -> (usize, usize) {
        let t = self.text.borrow();
        let o = offset.min(t.len());
        let s = t[..o].iter().rposition(|c| *c == '\n').map(|i| i + 1).unwrap_or(0);
        let e = t[o..].iter().position(|c| *c == '\n').map(|i| i + o).unwrap_or(t.len());
        (s, e)
    }

    pub fn add_listener(&self, l: DocumentListener) -> u64 {
        let id = self.next_id.get() + 1;
        self.next_id.set(id);
        self.listeners.borrow_mut().push((id, l));
        id
    }
    /// Adds a listener that is invoked before all others, i.e. also before the component that shows the document.
    pub fn add_first_listener(&self, l: DocumentListener) -> u64 {
        let id = self.next_id.get() + 1;
        self.next_id.set(id);
        self.listeners.borrow_mut().insert(0, (id, l));
        id
    }
    pub fn remove_listener(&self, id: u64) {
        self.listeners.borrow_mut().retain(|l| l.0 != id);
    }
    pub fn set_filter(&self, f: Option<DocumentFilter>) {
        *self.filter.borrow_mut() = f;
    }

    fn fire(&self, e: DocumentEvent) {
        self.version.set(self.version.get() + 1);
        let ls: Vec<_> = self.listeners.borrow().iter().map(|l| l.1.clone()).collect();
        for l in ls {
            l(&e);
        }
    }

    fn apply(&self, offset: usize, removed: usize, inserted: &[char], runs: Option<Runs>) -> Edit {
        let old_paragraphs = self.paragraphs.borrow().clone();
        // whether the paragraphs before the end of the removed text are removed completely
        let whole = removed > 0 && self.line_at(offset).0 == offset && self.char_at(offset + removed - 1) == Some('\n');
        // attributes for new paragraphs
        let split = self.styled.get().then(|| self.paragraph_style(self.line_at(offset).0));
        let old: Vec<char> = self.text.borrow_mut().splice(offset..offset + removed, inserted.iter().copied()).collect();
        let mut old_runs = Vec::new();
        let mut new_runs = Vec::new();
        if self.styled.get() {
            let mut r = self.runs.borrow_mut();
            let a = split_runs(&mut r, offset);
            let b = split_runs(&mut r, offset + removed);
            new_runs = runs.unwrap_or_else(|| {
                // inherit style from previous char
                let st = if a > 0 { r[a - 1].1.clone() } else { r.get(a).map(|x| x.1.clone()).unwrap_or_default() };
                vec![(inserted.len(), CharStyle { icon: None, component: None, ..st })]
            });
            new_runs.retain(|x| x.0 > 0);
            old_runs = r.splice(a..b, new_runs.iter().cloned()).collect();
            merge_runs(&mut r);
            // move paragraph styles
            let mut ps = self.paragraphs.borrow_mut();
            if removed > 0 {
                // if paragraphs are joined, the attributes of the first one are used
                ps.retain(|p| if whole { p.0 < offset || p.0 >= offset + removed } else { p.0 <= offset || p.0 > offset + removed });
            }
            for p in ps.iter_mut() {
                if whole && inserted.is_empty() && p.0 == offset + removed {
                    p.0 = offset;
                } else if p.0 > offset {
                    p.0 = p.0 - removed + inserted.len();
                }
            }
            // new paragraphs have the attributes of the split one; there is only one rule
            let mut new = split.unwrap_or_default();
            if new.kind == ParagraphKind::Rule {
                new.kind = ParagraphKind::Normal;
            }
            for (i, _) in inserted.iter().enumerate().filter(|(_, c)| **c == '\n') {
                let start = offset + i + 1;
                if new != ParagraphStyle::default() && !ps.iter().any(|p| p.0 == start) {
                    ps.push((start, new));
                }
            }
        }
        Edit { offset, removed: old, removed_runs: old_runs, inserted: inserted.to_vec(), inserted_runs: new_runs, old_paragraphs, new_paragraphs: self.paragraphs.borrow().clone(), style_only: false, group: 0 }
    }

    fn replace_impl(&self, offset: usize, removed: usize, text: &str, runs: Option<Runs>) -> bool {
        let n = self.len();
        let offset = offset.min(n);
        let removed = removed.min(n - offset);
        let mut text = text.replace("\r\n", "\n").replace('\r', "\n");
        if self.single_line.get() {
            text = text.replace('\n', " ");
        }
        let filter = self.filter.borrow().clone();
        if let Some(f) = filter {
            match f(self, offset, removed, &text) {
                Some(t) => text = t,
                None => return false,
            }
        }
        let ins: Vec<char> = text.chars().collect();
        if removed == 0 && ins.is_empty() {
            return true;
        }
        let edit = self.apply(offset, removed, &ins, runs);
        {
            let mut u = self.undo.borrow_mut();
            if u.enabled && !u.active {
                u.undone.clear();
                // merge typed chars into one edit
                let merge = u.group == 0 && u.last_edit.is_some() && u.done.last().is_some_and(|l| {
                    !l.style_only && removed == 0 && l.removed.is_empty() && ins.len() == 1 && ins[0] != '\n' && l.offset + l.inserted.len() == offset && l.inserted.last().is_some_and(|c| c.is_whitespace() || !ins[0].is_whitespace())
                });
                if merge {
                    let l = u.done.last_mut().unwrap();
                    l.inserted.extend(edit.inserted);
                    l.inserted_runs.extend(edit.inserted_runs);
                    l.new_paragraphs = edit.new_paragraphs;
                } else {
                    let mut group = u.group;
                    if group == 0 && u.merge_delay.zip(u.last_edit).is_some_and(|(d, t)| t.elapsed() < d) {
                        let next = u.last_group + 1;
                        if let Some(l) = u.done.last_mut() {
                            if l.group == 0 {
                                l.group = next;
                            }
                            group = l.group;
                        }
                        u.last_group = next;
                    }
                    u.done.push(Edit { group, ..edit });
                }
                u.last_edit = Some(Instant::now());
            }
        }
        self.fire(DocumentEvent { offset, removed, inserted: ins.len() });
        true
    }

    /// Replaces a range; returns `false` if rejected by the filter.
    pub fn replace(&self, offset: usize, removed: usize, text: &str) -> bool {
        self.replace_impl(offset, removed, text, None)
    }
    pub fn insert(&self, offset: usize, text: &str) -> bool {
        self.replace(offset, 0, text)
    }
    pub fn remove(&self, offset: usize, len: usize) -> bool {
        self.replace(offset, len, "")
    }
    pub fn set_text(&self, text: &str) -> bool {
        self.replace(0, self.len(), text)
    }

    /// Inserts text with character attributes.
    pub fn insert_styled(&self, offset: usize, text: &str, style: CharStyle) -> bool {
        self.styled.set(true);
        self.ensure_runs();
        let n = text.replace("\r\n", "\n").chars().count();
        self.replace_impl(offset, 0, text, Some(vec![(n, style)]))
    }
    /// Appends text with character attributes.
    pub fn append_styled(&self, text: &str, style: CharStyle) -> bool {
        self.insert_styled(self.len(), text, style)
    }
    fn ensure_runs(&self) {
        let n = self.len();
        let mut r = self.runs.borrow_mut();
        let have: usize = r.iter().map(|x| x.0).sum();
        if have < n {
            r.push((n - have, CharStyle::default()));
        }
    }
    /// Modifies the character attributes of a range.
    pub fn set_character_style(&self, offset: usize, len: usize, f: impl Fn(&mut CharStyle)) {
        self.styled.set(true);
        self.ensure_runs();
        self.record_style_edit(offset, len, || {
            let mut r = self.runs.borrow_mut();
            let a = split_runs(&mut r, offset);
            let b = split_runs(&mut r, offset + len);
            for x in &mut r[a..b] {
                f(&mut x.1);
            }
            merge_runs(&mut r);
        });
        self.fire(DocumentEvent { offset, removed: 0, inserted: 0 });
    }
    /// Changes styles so that they can be undone.
    fn record_style_edit(&self, offset: usize, len: usize, change: impl FnOnce()) {
        let (enabled, group) = {
            let u = self.undo.borrow();
            (u.enabled && !u.active, u.group)
        };
        if !enabled {
            return change();
        }
        let runs = || self.style_runs(offset, offset + len).into_iter().map(|(a, b, s)| (b - a, s)).collect::<Runs>();
        let (removed_runs, old_paragraphs) = (runs(), self.paragraphs.borrow().clone());
        change();
        let edit = Edit { offset, removed: vec![], removed_runs, inserted: vec![], inserted_runs: runs(), old_paragraphs, new_paragraphs: self.paragraphs.borrow().clone(), style_only: true, group };
        let mut u = self.undo.borrow_mut();
        u.undone.clear();
        u.done.push(edit);
    }
    /// Modifies the attributes of all paragraphs that intersect the range.
    pub fn set_paragraph_style(&self, offset: usize, len: usize, f: impl Fn(&mut ParagraphStyle)) {
        self.styled.set(true);
        self.ensure_runs();
        self.record_style_edit(offset, 0, || {
            let mut o = self.line_at(offset).0;
            loop {
                let mut st = self.paragraph_style(o);
                f(&mut st);
                {
                    let mut ps = self.paragraphs.borrow_mut();
                    ps.retain(|p| p.0 != o);
                    ps.push((o, st));
                }
                let e = self.line_at(o).1;
                if e >= offset + len || e >= self.len() {
                    break;
                }
                o = e + 1;
            }
        });
        self.fire(DocumentEvent { offset, removed: 0, inserted: 0 });
    }
    /// Attributes of the paragraph that starts at the offset.
    pub fn paragraph_style(&self, start: usize) -> ParagraphStyle {
        self.paragraphs.borrow().iter().find(|p| p.0 == start).map(|p| p.1).unwrap_or_default()
    }
    /// Style runs intersecting a range: (start, end, style).
    pub fn style_runs(&self, start: usize, end: usize) -> Vec<(usize, usize, CharStyle)> {
        self.ensure_runs();
        let mut v = Vec::new();
        let mut pos = 0;
        for (len, st) in self.runs.borrow().iter() {
            let (a, b) = (pos.max(start), (pos + len).min(end));
            if a < b {
                v.push((a, b, st.clone()));
            }
            pos += len;
            if pos >= end {
                break;
            }
        }
        v
    }
    /// Style of the char at the offset.
    pub fn character_style(&self, offset: usize) -> CharStyle {
        self.style_runs(offset, offset + 1).pop().map(|r| r.2).unwrap_or_default()
    }

    /// Describes paragraphs and runs of characters with same style (action `dump-model`).
    pub fn dump(&self) -> String {
        let mut s = String::from("<document>\n");
        let mut o = 0;
        loop {
            let end = self.line_at(o).1;
            let next = (end + 1).min(self.len().max(end));
            s += &format!("  <paragraph {o},{next} {:?}>\n", self.paragraph_style(o));
            for (a, b, x) in self.style_runs(o, next) {
                let text: String = (a..b).filter_map(|i| self.char_at(i)).collect();
                s += &format!("    <content {a},{b}");
                let flags = [(x.bold, "bold"), (x.italic, "italic"), (Some(x.underline).filter(|b| *b), "underline"), (Some(x.strike_through).filter(|b| *b), "strikethrough"), (Some(x.superscript).filter(|b| *b), "superscript"), (Some(x.subscript).filter(|b| *b), "subscript")];
                for (value, name) in flags {
                    if let Some(v) = value {
                        s += &format!(" {name}={v}");
                    }
                }
                if let Some(f) = &x.family {
                    s += &format!(" family={f}");
                }
                if let Some(v) = x.size {
                    s += &format!(" size={v}");
                }
                if let Some(v) = &x.foreground {
                    s += &format!(" foreground={v:?}");
                }
                if let Some(v) = &x.background {
                    s += &format!(" background={v:?}");
                }
                if x.icon.is_some() {
                    s += " icon";
                }
                if x.component.is_some() {
                    s += " component";
                }
                s += &format!(">\n      {text:?}\n");
            }
            if end >= self.len() {
                return s;
            }
            o = end + 1;
        }
    }

    //---- undo ----

    /// Enables recording of edits for [`undo`](Self::undo).
    pub fn set_undo_enabled(&self, enabled: bool) {
        self.undo.borrow_mut().enabled = enabled;
        self.discard_all_edits();
    }
    /// Edits are undone together if the time between them is shorter than the given time.
    pub fn set_undo_merge_delay(&self, delay: Option<Duration>) {
        self.undo.borrow_mut().merge_delay = delay;
    }
    /// The next edit is not undone together with the previous edit.
    pub fn end_undo_merge(&self) {
        self.undo.borrow_mut().last_edit = None;
    }
    pub fn discard_all_edits(&self) {
        let mut u = self.undo.borrow_mut();
        u.last_edit = None;
        u.done.clear();
        u.undone.clear();
    }
    /// Runs a function without recording edits. The function must leave the text in a state
    /// that recorded edits can be applied to (e.g. for a live preview that is reverted later).
    pub fn without_undo(&self, f: impl FnOnce()) {
        let old = std::mem::replace(&mut self.undo.borrow_mut().active, true);
        f();
        self.undo.borrow_mut().active = old;
    }
    /// Runs a function that changes the document several times; the changes are undone together.
    pub fn as_one_edit<R>(&self, f: impl FnOnce() -> R) -> R {
        let old = {
            let mut u = self.undo.borrow_mut();
            let old = u.group;
            if old == 0 {
                u.last_group += 1;
                u.group = u.last_group;
            }
            old
        };
        let r = f();
        self.undo.borrow_mut().group = old;
        r
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.borrow().done.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.undo.borrow().undone.is_empty()
    }
    /// Reverts the last edit; returns the new caret position. This is the end of the changed
    /// text, or `None` if there is nothing to undo or only styles were changed.
    pub fn undo(&self) -> Option<usize> {
        self.undo_or_redo(true)
    }
    /// Repeats the last undone edit; returns the new caret position like [`undo`](Self::undo).
    pub fn redo(&self) -> Option<usize> {
        self.undo_or_redo(false)
    }
    fn undo_or_redo(&self, undo: bool) -> Option<usize> {
        let mut position = None;
        let mut group = None;
        loop {
            let e = {
                let mut u = self.undo.borrow_mut();
                let list = if undo { &mut u.done } else { &mut u.undone };
                if group.is_some_and(|g| g == 0 || list.last().is_none_or(|e| e.group != g)) {
                    return position;
                }
                list.pop()?
            };
            group = Some(e.group);
            self.undo.borrow_mut().active = true;
            let (from, to, runs, paragraphs) = if undo { (&e.inserted, &e.removed, &e.removed_runs, &e.old_paragraphs) } else { (&e.removed, &e.inserted, &e.inserted_runs, &e.new_paragraphs) };
            if e.style_only {
                let len = runs.iter().map(|r| r.0).sum::<usize>();
                let mut r = self.runs.borrow_mut();
                let (a, b) = (split_runs(&mut r, e.offset), split_runs(&mut r, e.offset + len));
                r.splice(a..b, runs.iter().cloned());
                merge_runs(&mut r);
            } else {
                self.apply(e.offset, from.len(), to, Some(runs.clone()));
                position = Some(e.offset + to.len());
            }
            *self.paragraphs.borrow_mut() = paragraphs.clone();
            self.fire(DocumentEvent { offset: e.offset, removed: from.len(), inserted: to.len() });
            let mut u = self.undo.borrow_mut();
            u.active = false;
            u.last_edit = None;
            if undo { u.undone.push(e) } else { u.done.push(e) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_undo_redo() {
        let d = Document::plain("ab");
        d.set_undo_enabled(true);
        d.insert(2, "c");
        d.insert(3, "d");
        d.remove(0, 1);
        assert_eq!(d.text(), "bcd");
        d.undo();
        assert_eq!(d.text(), "abcd");
        d.undo();
        assert_eq!(d.text(), "ab");
        assert!(!d.can_undo());
        assert_eq!(d.redo(), Some(4));
        assert_eq!(d.text(), "abcd");
        d.without_undo(|| {
            d.insert(0, "x");
            d.remove(0, 1);
        });
        assert!(d.can_redo());
        d.undo();
        assert_eq!(d.text(), "ab");
    }

    #[test]
    fn styled_runs() {
        let d = Document::styled();
        d.append_styled("plain ", CharStyle::default());
        d.append_styled("bold", CharStyle { bold: Some(true), ..Default::default() });
        d.insert(8, "X");
        let r = d.style_runs(0, d.len());
        assert_eq!(r.len(), 2);
        assert_eq!((r[1].0, r[1].1, r[1].2.bold), (6, 11, Some(true)));
        d.remove(4, 4);
        let r = d.style_runs(0, d.len());
        assert_eq!((r[0].1, r[1].1), (4, 7));
    }

    #[test]
    fn undo_styles() {
        let d = Document::styled();
        d.append_styled("one\ntwo\nthree", CharStyle::default());
        d.set_undo_enabled(true);
        let before = d.dump();
        d.set_character_style(1, 5, |s| s.bold = Some(true));
        let bold = d.dump();
        d.as_one_edit(|| {
            d.set_paragraph_style(5, 6, |p| p.kind = ParagraphKind::Heading(1));
            d.insert(5, "\n");
            d.remove(0, 1);
        });
        let all = d.dump();
        assert_eq!((d.paragraph_style(3).kind, d.paragraph_style(5).kind), (ParagraphKind::Heading(1), ParagraphKind::Heading(1)));
        assert_eq!(d.undo(), Some(5));
        assert_eq!(d.dump(), bold);
        assert_eq!(d.undo(), None);
        assert_eq!(d.dump(), before);
        assert!(!d.can_undo() && d.undo().is_none());
        d.redo();
        assert_eq!(d.dump(), bold);
        assert_eq!(d.redo(), Some(0));
        assert_eq!((d.dump(), d.can_redo()), (all, false));
    }

    #[test]
    fn paragraph_styles_follow_text() {
        let d = Document::styled();
        d.append_styled("a\nb\nc", CharStyle::default());
        d.set_paragraph_style(0, 1, |p| p.align = Align::Center);
        d.set_paragraph_style(2, 1, |p| p.align = Align::Right);
        let aligns = || {
            let mut starts = vec![0];
            starts.extend(d.text().chars().enumerate().filter(|(_, c)| *c == '\n').map(|(i, _)| i + 1));
            starts.into_iter().map(|o| d.paragraph_style(o).align).collect::<Vec<_>>()
        };
        use Align::*;
        assert_eq!(aligns(), [Center, Right, Left]);
        // split
        d.insert(1, "x\ny");
        assert_eq!(aligns(), [Center, Center, Right, Left]);
        // join
        d.remove(4, 1);
        assert_eq!((d.text().as_str(), aligns()), ("ax\nyb\nc", vec![Center, Center, Left]));
        // whole paragraphs
        d.remove(0, 6);
        assert_eq!((d.text().as_str(), aligns()), ("c", vec![Left]));
    }

    #[test]
    fn filter_and_single_line() {
        let d = Document::plain("");
        d.set_single_line(true);
        d.insert(0, "a\nb");
        assert_eq!(d.text(), "a b");
        d.set_filter(Some(Rc::new(|_, _, _, t| t.chars().all(|c| c.is_ascii_digit()).then(|| t.to_string()))));
        assert!(!d.insert(0, "x"));
        assert!(d.insert(0, "1"));
        assert_eq!(d.line_at(2), (0, 4));
    }
}
