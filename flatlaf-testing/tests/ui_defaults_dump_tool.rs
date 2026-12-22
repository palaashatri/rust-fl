//! Compares the output of the dump tool with the dumps of the Java version.

use std::path::Path;

use flatlaf_testing::tools::ui_defaults_dump::dump_core_themes;

/// Text without header, and without types and values that are different in Rust.
fn normalize(text: &str) -> Vec<String> {
    // implementation details of Swing
    const SKIP: &[&str] = &["AATextInfoPropertyKey", "#----  ----", "ImageIconUIResource", "DefaultListCellRenderer", "Menu.shortcutKeys", "#---- html ----"];
    const HEADER: &[&str] = &["Class", "ID", "Name", "Java", "Rust", "OS"];
    text.lines()
        .filter(|l| {
            let first = l.trim_start_matches(['-', '+']).split_whitespace().next().unwrap_or("");
            !l.is_empty() && !HEADER.contains(&first) && !SKIP.iter().any(|s| l.contains(s))
        })
        .map(|l| {
            // line color of borders for list and table cells and popup menus
            let l = if l.contains("CellBorder$") || l.contains("FlatPopupMenuBorder") { l.split("    lineColor=").next().unwrap_or(l) } else { l };
            // simple line borders
            let l = if l.contains("line: ") { l.split_whitespace().next().unwrap_or(l) } else { l };
            l.replace("java.awt.Dimension", "javax.swing.plaf.DimensionUIResource [UI]")
        })
        .collect()
}

/// Names of the actions of all components, without class names of the actions.
fn normalize_action_maps(text: &str) -> Vec<String> {
    let mut v = Vec::new();
    for section in text.split("#---- ").skip(1) {
        let mut lines = section.lines();
        let component = lines.next().unwrap_or_default();
        let is_count = |l: &str| l.starts_with(|c: char| c.is_ascii_digit());
        let mut names: Vec<_> = lines.map(str::trim).filter(|l| !l.is_empty() && !is_count(l)).map(|l| l.split("  ").next().unwrap_or(l)).map(|n| n.split(" javax.").next().unwrap_or(n)).collect();
        names.sort_unstable();
        names.dedup();
        v.push(format!("{component} {}", names.len()));
        v.extend(names.iter().map(|n| format!("{component} {n}")));
    }
    v
}

#[test]
fn dumps() {
    let dir = std::env::temp_dir().join(format!("flatlaf-dumps-{}", std::process::id()));
    let files = dump_core_themes(&dir).unwrap();
    assert_eq!(files.len(), 14);
    let upstream = Path::new(env!("CARGO_MANIFEST_DIR")).join("dumps/uidefaults");
    let mut errors = Vec::new();
    for file in files {
        let name = file.file_name().unwrap().to_str().unwrap().replace(env!("CARGO_PKG_VERSION"), "1.8.0");
        let normalize = if name.contains("_ActionMap") { normalize_action_maps } else { normalize };
        let expected = normalize(&std::fs::read_to_string(upstream.join(&name)).unwrap());
        let actual = normalize(&std::fs::read_to_string(&file).unwrap());
        assert!(expected.len() > 20, "{name}");
        if let Some((e, a)) = expected.iter().zip(&actual).find(|(e, a)| e != a) {
            errors.push(format!("{name}:\n  expected {e}\n  actual   {a}"));
        } else if expected.len() != actual.len() {
            errors.push(format!("{name}: {} lines, expected {}", actual.len(), expected.len()));
        }
    }
    let _ = std::fs::remove_dir_all(dir);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
