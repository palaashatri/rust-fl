//! Compares results of actions with RSyntaxTextArea 3.4.0. The file was created with the Java library.
//! `^` is the caret and `~` the other end of the selection.

mod common;

use common::{escape, unescape};
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind};
use flatlaf::Component;
use flatlaf_rsyntaxtextarea::RSyntaxTextArea;

fn type_char(c: Component, ch: char) {
    let e = KeyEvent { kind: KeyEventKind::Typed, key: ch.to_string(), ch: Some(ch), modifiers: 0, consumed: false };
    flatlaf::ui::dispatch_event(c, &Event::Key(e));
}

#[test]
fn same_as_java() {
    flatlaf::laf::FlatLightLaf::setup();
    let area = RSyntaxTextArea::new("", 0, 0);
    area.set_size(800, 600);
    area.set_closing_markup_tags(true);
    let mut errors = Vec::new();
    let mut count = 0;
    for line in include_str!("data/actions.txt").lines() {
        // always selects text in Java, although there is another action for that
        if line.contains("| caret-end-word |") {
            continue;
        }
        count += 1;
        let parts: Vec<&str> = line.splitn(4, " | ").collect();
        let (text, dot, mark) = unescape(parts[2]);
        area.set_text("");
        area.set_syntax_editing_style(parts[0]);
        area.set_text(&text);
        area.document().unwrap().discard_all_edits();
        area.select(mark, dot);
        flatlaf_rsyntaxtextarea::search::set_selected_occurrence_text(None);
        match parts[1].strip_prefix("typed ") {
            Some(ch) => type_char(area.component(), ch.chars().next().unwrap()),
            None => assert!(area.perform_action(parts[1]), "unknown action {}", parts[1]),
        }
        let result = escape(&area.text(), area.caret_position(), area.caret_mark());
        if result != parts[3] {
            errors.push(format!("{line}\n    {result}"));
        }
        let d = area.document().unwrap();
        if d.text() != text {
            d.undo();
            if d.text() != text {
                errors.push(format!("undo {line}"));
            }
        }
    }
    if let Ok(f) = std::env::var("ERRORS") {
        std::fs::write(f, errors.join("\n")).unwrap();
    }
    assert!(errors.is_empty(), "{} of {count} different\n{}", errors.len(), errors[..errors.len().min(40)].join("\n"));
}
