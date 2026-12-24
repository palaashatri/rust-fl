//! The tokens of a text (`RSyntaxDocument`), and positions that move with the text.

use std::cell::{Cell, RefCell};
use std::ops::{Deref, Range};
use std::rc::{Rc, Weak};

use flatlaf::swing::text::StyledRun;

use crate::token::{self as t, LineTokens, Token, TokenType};
use crate::token_maker::TokenMaker;

/// A location in the text, which moves if text before it is inserted or removed.
#[derive(Clone, Debug)]
pub struct Position(Rc<Cell<usize>>);

impl Position {
    pub fn offset(&self) -> usize {
        self.0.get()
    }
}

/// Moves positions as text is changed.
#[derive(Default)]
pub(crate) struct Positions(RefCell<Vec<Weak<Cell<usize>>>>);

impl Positions {
    pub fn create(&self, offset: usize) -> Position {
        let p = Rc::new(Cell::new(offset));
        let mut list = self.0.borrow_mut();
        if list.len() == list.capacity() {
            list.retain(|p| p.strong_count() > 0);
        }
        list.push(Rc::downgrade(&p));
        Position(p)
    }
    pub fn changed(&self, offset: usize, removed: usize, inserted: usize) {
        self.0.borrow_mut().retain(|p| {
            let Some(p) = p.upgrade() else { return false };
            let mut o = p.get();
            if o > offset {
                o = o.max(offset + removed) - removed;
            }
            if o >= offset && (o > 0 || inserted == 0) {
                o += inserted;
            }
            p.set(o);
            true
        });
    }
}

struct Line {
    start: usize,
    tokens: Rc<LineTokens>,
    runs: Option<Rc<[StyledRun]>>,
}

/// Tokens of all lines. Only changed lines are split again.
pub(crate) struct Tokens {
    maker: Rc<dyn TokenMaker>,
    lines: Vec<Line>,
    len: usize,
}

impl Tokens {
    pub fn new(maker: Rc<dyn TokenMaker>, text: &[char]) -> Tokens {
        let mut t = Tokens { maker, lines: Vec::new(), len: text.len() };
        t.replace_lines(0..0, 0, text, text.len());
        t
    }
    pub fn maker(&self) -> Rc<dyn TokenMaker> {
        self.maker.clone()
    }
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }
    pub fn line_of(&self, offset: usize) -> usize {
        self.lines.partition_point(|l| l.start <= offset).max(1) - 1
    }
    /// Range of a line without line break.
    pub fn line_range(&self, line: usize) -> Range<usize> {
        self.lines[line].start..self.lines.get(line + 1).map_or(self.len, |n| n.start - 1)
    }
    pub fn tokens(&self, line: usize) -> Rc<LineTokens> {
        self.lines[line].tokens.clone()
    }
    pub fn runs(&self, line: usize) -> Option<Rc<[StyledRun]>> {
        self.lines[line].runs.clone()
    }
    pub fn set_runs(&mut self, line: usize, runs: Rc<[StyledRun]>) {
        self.lines[line].runs = Some(runs);
    }
    pub fn clear_runs(&mut self) {
        self.lines.iter_mut().for_each(|l| l.runs = None);
    }

    /// Updates tokens after a change. `text` is the new text.
    pub fn changed(&mut self, text: &[char], offset: usize, removed: usize, inserted: usize) {
        let first = self.line_of(offset);
        let last = self.line_of(offset + removed);
        self.len = text.len();
        for l in &mut self.lines[last + 1..] {
            l.start = l.start + inserted - removed;
        }
        let start = self.lines[first].start;
        let end = self.lines.get(last + 1).map_or(text.len(), |l| l.start - 1);
        self.replace_lines(first..last + 1, start, text, end);
    }

    /// Replaces lines by the text between two offsets.
    fn replace_lines(&mut self, lines: Range<usize>, start: usize, text: &[char], end: usize) {
        let mut state = if lines.start > 0 { self.lines[lines.start - 1].tokens.end_type } else { t::NULL };
        let old_state = if lines.end > lines.start { self.lines[lines.end - 1].tokens.end_type } else { t::NULL };
        let mut line_start = start;
        let new: Vec<Line> = text[start..end]
            .split(|c| *c == '\n')
            .map(|line| {
                let tokens = self.maker.tokenize(line, state);
                state = tokens.end_type;
                let l = Line { start: line_start, tokens: Rc::new(tokens), runs: None };
                line_start += line.len() + 1;
                l
            })
            .collect();
        let mut next = lines.start + new.len();
        self.lines.splice(lines, new);
        // the next lines may change, e.g. if a comment was opened
        let mut old_state = old_state;
        while state != old_state && next < self.lines.len() {
            let line = &text[self.line_range(next)];
            let tokens = self.maker.tokenize(line, state);
            state = tokens.end_type;
            let l = &mut self.lines[next];
            old_state = l.tokens.end_type;
            l.tokens = Rc::new(tokens);
            l.runs = None;
            next += 1;
        }
    }
}

/// The text of a line and its tokens.
#[derive(Clone)]
pub struct TokenLine {
    /// index of the line
    pub line: usize,
    /// offset of the line in the text
    pub start: usize,
    pub text: Vec<char>,
    pub tokens: Rc<LineTokens>,
}

impl TokenLine {
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = TokenRef<'_>> + ExactSizeIterator {
        (0..self.tokens.tokens.len()).map(|index| TokenRef { line: self, index })
    }
    pub fn get(&self, index: usize) -> Option<TokenRef<'_>> {
        (index < self.tokens.tokens.len()).then_some(TokenRef { line: self, index })
    }
    pub fn first(&self) -> Option<TokenRef<'_>> {
        self.get(0)
    }
    pub fn last(&self) -> Option<TokenRef<'_>> {
        self.iter().next_back()
    }
    /// The token that contains an offset of the document.
    pub fn token_at(&self, offset: usize) -> Option<TokenRef<'_>> {
        let o = offset.checked_sub(self.start)?;
        self.iter().find(|t| t.range.contains(&o))
    }
    /// The last token that is neither a comment nor white space.
    pub fn last_important(&self) -> Option<TokenRef<'_>> {
        self.iter().rev().find(|k| !t::is_comment_or_whitespace(k.token_type))
    }
    pub fn end(&self) -> usize {
        self.start + self.text.len()
    }
    pub fn is_blank(&self) -> bool {
        self.iter().all(|t| t.is_whitespace())
    }
}

/// A token within a [`TokenLine`].
#[derive(Clone, Copy)]
pub struct TokenRef<'a> {
    pub line: &'a TokenLine,
    pub index: usize,
}

impl Deref for TokenRef<'_> {
    type Target = Token;
    fn deref(&self) -> &Token {
        &self.line.tokens.tokens[self.index]
    }
}

impl<'a> TokenRef<'a> {
    /// Offset in the document.
    pub fn offset(&self) -> usize {
        self.line.start + self.range.start
    }
    pub fn end_offset(&self) -> usize {
        self.line.start + self.range.end
    }
    pub fn text(&self) -> &'a [char] {
        &self.line.text[self.range.clone()]
    }
    pub fn lexeme(&self) -> String {
        self.text().iter().collect()
    }
    pub fn next(&self) -> Option<TokenRef<'a>> {
        self.line.get(self.index + 1)
    }
    pub fn previous(&self) -> Option<TokenRef<'a>> {
        self.line.get(self.index.checked_sub(1)?)
    }
    pub fn is(&self, token_type: TokenType, text: &str) -> bool {
        self.token_type == token_type && self.text().iter().copied().eq(text.chars())
    }
    /// Whether the token consists of a single char.
    pub fn is_char(&self, c: char) -> bool {
        self.text() == [c]
    }
    pub fn is_char_of(&self, token_type: TokenType, c: char) -> bool {
        self.token_type == token_type && self.is_char(c)
    }
    pub fn is_left_curly(&self) -> bool {
        self.is_char_of(t::SEPARATOR, '{')
    }
    pub fn is_right_curly(&self) -> bool {
        self.is_char_of(t::SEPARATOR, '}')
    }
    pub fn starts_with(&self, s: &str) -> bool {
        let mut chars = self.text().iter();
        s.chars().all(|c| chars.next() == Some(&c))
    }
    pub fn ends_with(&self, s: &str) -> bool {
        let mut chars = self.text().iter().rev();
        s.chars().rev().all(|c| chars.next() == Some(&c))
    }
}
