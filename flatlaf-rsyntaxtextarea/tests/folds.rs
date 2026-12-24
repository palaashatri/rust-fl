//! Compares the folds of texts in many languages with those of the Java library, and checks how folds change the view.
//!
//! `tests/data/folds.txt` contains the folds of the texts in `tests/tokens` as printed by a Java program. `FOLDS_FILE` selects another file.

use std::fmt::Write;

use flatlaf_rsyntaxtextarea::fold::{Fold, FoldType};
use flatlaf_rsyntaxtextarea::token_maker::SYNTAX_STYLE_JAVA;
use flatlaf_rsyntaxtextarea::RSyntaxTextArea;

fn describe(out: &mut String, fold: &Fold, depth: usize) {
    let fold_type = match fold.fold_type() {
        FoldType::Code => 0,
        FoldType::Comment => 1,
        FoldType::Imports => 2,
        FoldType::Custom(t) => t,
    };
    // Java uses the largest integer if there is no end
    writeln!(out, "{depth} {fold_type} {}..{}", fold.start_offset(), fold.end_offset().min(i32::MAX as usize)).unwrap();
    for f in fold.children() {
        describe(out, &f, depth + 1);
    }
}

#[test]
fn same_folds_as_java() {
    flatlaf::laf::themes::FlatLightLaf::setup();
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/");
    let file = std::env::var("FOLDS_FILE").unwrap_or_else(|_| format!("{dir}data/folds.txt"));
    let expected = std::fs::read_to_string(file).unwrap();
    let mut failures = String::new();
    for expected in expected.split("# ").skip(1) {
        let (header, expected) = expected.split_once('\n').unwrap();
        let (name, style) = header.split_once(' ').unwrap();
        let path = if name.starts_with('/') { name.into() } else { format!("{dir}tokens/{name}") };
        // Java counts UTF-16 units
        let text: String = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n").replace('\r', "\n").chars().map(|c| if c > '\u{ffff}' { '?' } else { c }).collect();
        let area = RSyntaxTextArea::new("", 20, 80);
        area.set_syntax_editing_style(style);
        area.set_code_folding_enabled(true);
        area.set_text(&text);
        area.fold_manager().reparse();
        // Java has empty tokens at the end of some lines; comments that start there are found at the next line
        let chars: Vec<char> = text.chars().collect();
        let expected: String = expected
            .lines()
            .map(|l| {
                let (head, range) = l.rsplit_once(' ').unwrap();
                let (start, end) = range.split_once("..").unwrap();
                let start: usize = start.parse().unwrap();
                format!("{head} {}..{end}\n", start + (chars[start] == '\n') as usize)
            })
            .collect();
        let mut actual = String::new();
        for f in area.fold_manager().folds().iter() {
            describe(&mut actual, f, 0);
        }
        if actual != expected {
            let i = actual.lines().zip(expected.lines()).take_while(|(a, b)| a == b).count();
            let show = |s: &str| s.lines().skip(i).take(3).collect::<Vec<_>>().join(", ");
            writeln!(failures, "{name}: {}/{} folds, java {} | rust {}", actual.lines().count(), expected.lines().count(), show(&expected), show(&actual)).unwrap();
        }
    }
    assert!(failures.is_empty(), "{failures}");
}

#[test]
fn collapse_and_expand() {
    flatlaf::laf::themes::FlatLightLaf::setup();
    let area = RSyntaxTextArea::new("", 20, 80);
    area.set_syntax_editing_style(SYNTAX_STYLE_JAVA);
    area.set_code_folding_enabled(true);
    area.set_text("/*\n * a\n */\nclass A {\n  void a() {\n    b();\n  }\n}\nend");
    let folds = area.fold_manager();
    folds.reparse();
    assert_eq!(folds.fold_count(), 2);
    let (comment, class) = (folds.folds()[0].clone(), folds.folds()[1].clone());
    assert_eq!((comment.start_line(), comment.end_line()), (0, 2));
    assert_eq!((class.start_line(), class.end_line()), (3, 7));
    let y = |line: usize| area.char_rect(area.line_range(line).start).y;
    let height = area.line_height();
    assert_eq!(y(8) - y(0), 8 * height);

    let method = class.children()[0].clone();
    method.set_collapsed(true);
    assert_eq!(y(8) - y(0), 6 * height);
    assert_eq!(folds.hidden_line_count(), 2);
    assert!(folds.is_line_hidden(5) && !folds.is_line_hidden(4) && !folds.is_line_hidden(7));
    class.set_collapsed(true);
    assert_eq!(folds.hidden_line_count(), 4);
    assert_eq!(folds.visible_line_below(3), Some(8));
    assert_eq!(folds.visible_line_above(8), Some(3));
    // the state survives changes of the text
    area.replace_range("int i;\n", 0..0);
    folds.reparse();
    let class = folds.folds()[1].clone();
    assert!(class.is_collapsed() && class.children()[0].is_collapsed());
    assert_eq!(folds.hidden_line_count(), 4);
    // the caret opens folds
    assert!(folds.ensure_offset_not_in_closed_fold(area.line_range(6).start + 4));
    assert_eq!(folds.hidden_line_count(), 0);

    folds.collapse_types(&[FoldType::Comment]);
    assert_eq!(folds.hidden_line_count(), 2);
    area.set_code_folding_enabled(false);
    assert_eq!(y(9) - y(0), 9 * height);
}
