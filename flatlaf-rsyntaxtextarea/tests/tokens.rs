//! Compares the tokens of many lines in all languages with those of the Java library.
//!
//! `tests/tokens/<language>.txt` contains the lines, `.exp` the tokens as printed by a Java program. The state is reset every ten lines.
//! `TOKENS_DIR` selects another directory.

use flatlaf_rsyntaxtextarea::token_maker::{syntax_styles, TokenMaker};

#[test]
fn same_tokens_as_java() {
    let dir = std::env::var("TOKENS_DIR").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/tests/tokens").into());
    let mut failures = Vec::new();
    for style in syntax_styles() {
        let name = style.strip_prefix("text/").unwrap();
        let text = std::fs::read_to_string(format!("{dir}/{name}.txt")).unwrap();
        let expected = std::fs::read_to_string(format!("{dir}/{name}.exp")).unwrap();
        let maker = TokenMaker::new(style);
        assert_eq!(maker.style(), style);
        let mut state = 0;
        let (mut wrong, mut first) = (0, String::new());
        for (i, (line, expected)) in text.split('\n').zip(expected.lines()).enumerate() {
            if i % 10 == 0 {
                state = 0;
            }
            if expected.starts_with("EXC") {
                state = 0;
                continue;
            }
            let r = maker.tokenize(&line.chars().collect::<Vec<_>>(), state);
            let tokens: String = r.tokens.iter().map(|t| format!("{} {} {}{}{},", t.token_type, t.range.start, t.range.end, if t.hyperlink { "h" } else { "" }, if t.language_index > 0 { format!("l{}", t.language_index) } else { String::new() })).collect();
            // Handlebars: the number of braces is not in the type in Java
            let end_type = if r.end_type < 0 { -(-r.end_type & 0xffffff) } else { r.end_type };
            let actual = format!("{tokens}{end_type}");
            if actual != expected {
                wrong += 1;
                if wrong <= 2 {
                    first += &format!("\n  line {} from state {state}: {line:?}\n    java {expected}\n    rust {actual}", i + 1);
                }
            }
            state = if actual == expected { r.end_type } else { expected.rsplit(',').next().unwrap().parse().unwrap() };
        }
        if wrong > 0 {
            failures.push(format!("{name}: {wrong} lines{first}"));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
