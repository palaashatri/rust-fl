//! Texts of the components. They can be replaced with UI defaults that have the same key.

use flatlaf::ui_manager;

const TEXTS: &[(&str, &str)] = &[
    ("Search.searchFieldLabel", "Find"),
    ("Search.searchTitle", "Find"),
    ("Search.matchCase", "Case sensitive"),
    ("Search.wrapSearch", "Wrap Search"),
    ("Search.backwardsSearch", "Backward"),
    ("Search.match", "Find"),
    ("Search.findNext", "Find Next"),
    ("Search.findPrevious", "Find Previous"),
    ("Search.notFound", "Value not found"),
    ("Search.contains", "contains"),
    ("Search.equals", "equals"),
    ("Search.startsWith", "starts with"),
    ("Search.endsWith", "ends with"),
    ("JXDialog.close", "Close"),
    ("ColorSelectionButton.title", "Choose a color"),
];

pub(crate) fn text(key: &str) -> String {
    ui_manager::get_string(key).unwrap_or_else(|| TEXTS.iter().find(|t| t.0 == key).map_or(key, |t| t.1).to_string())
}
