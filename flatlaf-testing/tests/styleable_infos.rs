//! Compares styling properties with the dump of the Java version.

use flatlaf_testing::styleable_infos::{collect, dump};

#[test]
fn styleable_infos() {
    flatlaf_swingx::install();
    flatlaf::laf::themes::FlatLightLaf::setup();
    let actual = dump(collect());
    let expected = include_str!("../dumps/styleable-infos.txt");
    let sections = |s: &str| s.split("#---- ").map(|s| s.to_string()).collect::<Vec<_>>();
    let mut errors = String::new();
    for (e, a) in sections(expected).iter().zip(sections(&actual)) {
        let missing = e.lines().filter(|l| !a.lines().any(|a| a == *l)).map(|l| format!("  - {l}\n"));
        let unexpected = a.lines().filter(|l| !e.lines().any(|e| e == *l)).map(|l| format!("  + {l}\n"));
        let diff: String = missing.chain(unexpected).collect();
        if !diff.is_empty() {
            errors += &format!("{}\n{diff}", e.lines().next().unwrap_or_default());
        }
    }
    assert!(errors.is_empty(), "\n{errors}");
    assert_eq!(actual, expected);
}
