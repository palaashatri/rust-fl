//! Compares layouts with results of the original MigLayout 5.3.
#[test]
#[cfg(not(any(windows, target_os = "macos")))]
fn same_as_original() {
    let actual = flatlaf_testing::mig::run(include_str!("../fixtures/mig_layout.txt"));
    let expected = include_str!("../fixtures/mig_layout_expected.txt");
    for (a, e) in actual.split("# ").zip(expected.split("# ")) {
        assert_eq!(a, e);
    }
    assert_eq!(actual.len(), expected.len());
}
