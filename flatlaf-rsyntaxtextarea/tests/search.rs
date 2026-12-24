//! Compares find and replace with RSyntaxTextArea 3.4.0. The file was created with the Java library.
//! It has no expressions with `^`, `$` or lookbehind because Java searches in a part of the text only.

mod common;

use common::{escape, unescape};
use flatlaf_rsyntaxtextarea::search::{self, SearchContext};
use flatlaf_rsyntaxtextarea::RSyntaxTextArea;

#[test]
fn same_as_java() {
    flatlaf::laf::themes::FlatLightLaf::setup();
    let area = RSyntaxTextArea::new("", 0, 0);
    area.set_size(800, 600);
    let mut errors = Vec::new();
    let mut count = 0;
    for line in include_str!("data/search.txt").lines() {
        count += 1;
        let parts: Vec<&str> = line.splitn(7, " | ").collect();
        let (text, dot, mark) = unescape(parts[4]);
        let pattern = |s: &str| s.replace("\\\\", "\\");
        area.set_text(&text);
        area.select(mark, dot);
        let flags: u32 = parts[1].parse().unwrap();
        let search_for = pattern(parts[2]);
        let regex = search_for.strip_prefix('/');
        let context = SearchContext {
            search_for: regex.unwrap_or(&search_for).into(),
            replace_with: pattern(parts[3]),
            regular_expression: regex.is_some(),
            match_case: flags & 1 != 0,
            whole_word: flags & 2 != 0,
            forward: flags & 4 == 0,
            wrap: flags & 8 != 0,
            ..Default::default()
        };
        let result = match parts[0] {
            "find" => Ok(search::find(&area, &context)),
            "markAll" => Ok(search::mark_all(&area, &context)),
            "replace" => search::replace(&area, &context),
            _ => search::replace_all(&area, &context),
        };
        let result = match result {
            Ok(r) => {
                let range = r.range.map_or("-".into(), |r| format!("{}..{}", r.start, r.end));
                let s = format!("{range} {} {} {}", r.count, r.marked_count, if r.wrapped { "wrapped" } else { "" });
                format!("{} | {}", s.trim(), escape(&area.text(), area.caret_position(), area.caret_mark()))
            }
            Err(_) => "error | ".into(),
        };
        let expected = parts[5..].join(" | ");
        let same = match parts[0] {
            // in Java, the caret may be a char behind the last replacement
            "replaceAll" => result.replace(['^', '~'], "") == expected.replace(['^', '~'], ""),
            // Java finds the replacement again
            "replace" if regex.is_some() && !context.forward => {
                let text = |s: &str| s.split_once(' ').unwrap().1.replace(['^', '~'], "");
                text(&result) == text(&expected) || context.wrap && expected.starts_with("- 0")
            }
            // Java does not continue at the other end of the text
            "replace" if regex.is_some() && context.wrap && expected.starts_with("- 0") => true,
            // Java ignores the last char if it continues at the end
            _ => result == expected || !context.forward && result.contains("wrapped"),
        };
        if !same {
            errors.push(format!("{line}\n    {result}"));
        }
    }
    if let Ok(f) = std::env::var("ERRORS") {
        std::fs::write(f, errors.join("\n")).unwrap();
    }
    assert!(errors.is_empty(), "{} of {count} different\n{}", errors.len(), errors[..errors.len().min(40)].join("\n"));
}

#[test]
fn regex_knows_whole_text() {
    flatlaf::laf::themes::FlatLightLaf::setup();
    let area = RSyntaxTextArea::new("foo bar\n\nfoo", 0, 0);
    let mut c = SearchContext { regular_expression: true, ..SearchContext::new(r"^\w") };
    assert_eq!(search::mark_all(&area, &c).marked_count, 2);
    area.set_caret_position(1);
    assert_eq!(search::find(&area, &c).range, Some(9..10));
    c.search_for = "o$".into();
    c.forward = false;
    assert_eq!(search::find(&area, &c).range, None);
    c.search_for = r"(?<=o)o".into();
    c.replace_with = "0".into();
    assert_eq!(search::replace_all(&area, &c).unwrap().count, 2);
    assert_eq!(area.text(), "fo0 bar\n\nfo0");
    area.document().unwrap().undo();
    assert_eq!(area.text(), "foo bar\n\nfoo");
}
