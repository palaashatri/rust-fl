//! Checks the list of UI defaults keys that the theme editor uses for code completion.
//! Use `cargo run --bin flatlaf-tools ui-defaults-keys` to update it.

use std::collections::BTreeSet;

use flatlaf_testing::tools::ui_defaults_keys;

#[test]
fn keys() {
    let content = std::fs::read_to_string(ui_defaults_keys::keys_file()).unwrap();
    let known: BTreeSet<&str> = content.lines().collect();
    let keys = ui_defaults_keys::collect_keys();
    let missing: Vec<_> = keys.iter().filter(|k| !known.contains(k.as_str())).collect();
    assert!(missing.is_empty(), "add to FlatLafUIKeys.txt: {missing:#?}");
    // the file is sorted
    assert_eq!(content, known.iter().fold(String::new(), |s, k| s + k + "\n"));
}
