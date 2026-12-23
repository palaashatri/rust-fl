//! Marks other occurrences of the token at the caret (`MarkOccurrencesSupport` and `OccurrenceMarker`).

use std::ops::Range;

use crate::syntax::{TokenLine, TokenRef};
use crate::text_area::RSyntaxTextArea;
use crate::token as t;
use crate::token_maker::OccurrenceMarker;

/// HTML elements that need a closing tag.
const TAGS_REQUIRING_CLOSING: &str = " html head title style script noscript body section nav article aside h1 h2 h3 h4 h5 h6 header footer address pre dialog \
    blockquote ol ul dl a q cite em strong small mark dfn abbr time progress meter code var samp kbd sub sup span i b bdo ruby rt rp ins del figure iframe object \
    video audio canvas map table caption form fieldset label button select datalist textarea output details bb menu legend div acronym applet big blink center dir \
    font frame frameset isindex listing marquee nobr noembed noframes plaintext s spacer strike tt u xmp ";

/// Whether an HTML element needs a closing tag.
pub fn requires_closing_tag(name: &str) -> bool {
    !name.contains(' ') && TAGS_REQUIRING_CLOSING.contains(&format!(" {} ", name.to_lowercase()))
}

/// Locations of all occurrences of the token at the caret; `None` if it cannot be marked.
pub(crate) fn find(area: &RSyntaxTextArea) -> Option<Vec<Range<usize>>> {
    let maker = area.token_maker();
    let marker = maker.occurrence_marker();
    if let OccurrenceMarker::Custom(m) = marker {
        return m.occurrences(area);
    }
    let dot = area.caret_position();
    let line = area.token_line(area.caret_line_number());
    let valid = |k: &TokenRef| maker.mark_occurrences_of(k.token_type);
    let token = match marker {
        OccurrenceMarker::Default => {
            let non_word = |k: &TokenRef| k.len() == 1 && !maker.is_identifier_char(k.language_index, k.text()[0]);
            line.token_at(dot).filter(|k| valid(k) && !non_word(k)).or_else(|| line.token_at(dot.checked_sub(1)?))
        }
        _ => tag_at(&line, dot, &valid),
    };
    let token = token.filter(valid)?;
    if marker_is_tag(&marker, &token) {
        return Some(tag_occurrences(area, &token, matches!(marker, OccurrenceMarker::Html)));
    }
    let text = token.text();
    let mut ranges = Vec::new();
    for l in (0..area.line_count()).map(|l| area.token_line(l)) {
        ranges.extend(l.iter().filter(|k| k.token_type == token.token_type && k.text() == text).map(|k| k.offset()..k.end_offset()));
    }
    Some(ranges)
}

fn marker_is_tag(marker: &OccurrenceMarker, token: &TokenRef) -> bool {
    match marker {
        OccurrenceMarker::Html => token.token_type == t::MARKUP_TAG_NAME,
        OccurrenceMarker::Xml => true,
        _ => false,
    }
}

/// The token at the caret, or the name of the tag that contains the caret.
fn tag_at<'a>(line: &'a TokenLine, dot: usize, valid: &dyn Fn(&TokenRef) -> bool) -> Option<TokenRef<'a>> {
    let mut tag = None;
    for k in line.iter() {
        if k.token_type == t::MARKUP_TAG_NAME {
            tag = Some(k);
        }
        let contains = k.offset() <= dot && dot < k.end_offset();
        if contains || k.end_offset() == dot {
            if valid(&k) && k.token_type != t::MARKUP_TAG_NAME {
                return Some(k);
            }
            if contains {
                break;
            }
        }
        if k.token_type == t::MARKUP_TAG_DELIMITER && (k.is_char('>') || k.is(t::MARKUP_TAG_DELIMITER, "/>")) {
            tag = None;
        }
    }
    tag
}

/// Locations of the name in the opening and the closing tag.
fn tag_occurrences(area: &RSyntaxTextArea, name: &TokenRef, html: bool) -> Vec<Range<usize>> {
    const DELIMITER: t::TokenType = t::MARKUP_TAG_DELIMITER;
    let Some(before) = name.previous().filter(|k| k.token_type == DELIMITER) else { return Vec::new() };
    let forward = before.is_char('<');
    if forward && html && !requires_closing_tag(&name.lexeme()) || !forward && !before.is(DELIMITER, "</") {
        return Vec::new();
    }
    let range = name.offset()..name.end_offset();
    let same = |k: &Option<TokenRef>| k.is_some_and(|k| k.text() == name.text());
    let mut depth = 0;
    if forward {
        for l in name.line.line..area.line_count() {
            let line = area.token_line(l);
            for k in line.iter().filter(|k| k.token_type == DELIMITER && k.offset() > name.offset()) {
                let next = k.next();
                if k.is(DELIMITER, "</") && same(&next) {
                    if depth == 0 {
                        let next = next.unwrap();
                        return vec![next.offset()..next.end_offset(), range];
                    }
                    depth -= 1;
                } else if k.is_char('<') && same(&next) {
                    depth += 1;
                }
            }
        }
        return Vec::new();
    }
    for l in (0..=name.line.line).rev() {
        let line = area.token_line(l);
        let mut tags: Vec<(bool, Range<usize>)> = Vec::new();
        let mut possible_match = false;
        for k in line.iter().filter(|k| k.token_type == DELIMITER).take_while(|k| k.offset() < before.offset()) {
            let next = k.next().filter(|n| n.text() == name.text());
            if k.is_char('<') {
                possible_match = next.is_some();
                tags.extend(next.map(|n| (true, n.offset()..n.end_offset())));
            } else if k.is_char('>') {
                possible_match = false;
            } else if k.is(DELIMITER, "/>") && possible_match {
                tags.pop();
                possible_match = false;
            } else if k.is(DELIMITER, "</") {
                tags.extend(next.map(|n| (false, n.offset()..n.end_offset())));
            }
        }
        for (open, r) in tags.into_iter().rev() {
            depth += if open { -1 } else { 1 };
            if depth == -1 {
                return vec![r, range];
            }
        }
    }
    Vec::new()
}
