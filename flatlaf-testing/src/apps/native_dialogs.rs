//! Helpers for the test windows of native file dialogs.

use std::path::PathBuf;
use std::thread;

use super::prelude::*;
use flatlaf_extras::components::State;
use flatlaf_winit::native::Chosen;

pub use flatlaf::swing::option_pane::{INFORMATION_MESSAGE, WARNING_MESSAGE};
pub use flatlaf_winit::native::FileType;

/// Text of a text field or `None` if it is empty.
pub fn text(field: Component) -> Option<String> {
    Some(field.text()).filter(|s| !s.is_empty())
}
pub fn path(field: Component) -> Option<PathBuf> {
    text(field).map(PathBuf::from)
}

/// Options to set and to clear. Options of indeterminate check boxes are not changed.
pub fn options(check_boxes: &[(i32, &FlatTriStateCheckBox)]) -> (i32, i32) {
    let of = |state: State| check_boxes.iter().filter(|(_, c)| c.state() == state).fold(0, |all, (o, _)| all | o);
    (of(State::Selected), of(State::Unselected))
}

/// Parses file types that the user has entered as `name,pattern,pattern,null,name,...`.
pub fn file_types(field: Component) -> Vec<FileType> {
    let item = field.selected_item();
    let parts: Vec<&str> = item.as_str().unwrap_or_default().trim().split(',').filter(|s| !s.is_empty()).collect();
    let types = parts.split(|p| *p == "null").filter_map(|t| t.split_first());
    types.map(|(name, patterns)| FileType { name: name.to_string(), patterns: patterns.iter().map(|p| p.to_string()).collect() }).collect()
}

/// Shows a dialog and waits until it is closed (`direct`), or does this in a new thread.
pub fn run(direct: bool, output: Component, show: impl FnOnce() -> Option<Chosen> + Send + 'static) {
    if direct {
        return output_result(output, show());
    }
    let Some(ui) = flatlaf_winit::ui_thread() else { return };
    thread::spawn(move || {
        let result = show();
        ui.invoke_later(move || output_result(output, result));
    });
}

pub fn output_result(output: Component, result: Option<Chosen>) {
    let (files, index) = match result {
        Some(r) if !r.files.is_empty() => (r.files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join("\n"), r.file_type_index),
        r => ("null".to_string(), r.map_or(-1, |r| r.file_type_index)),
    };
    output.set_text(&format!("{files}\n\nretFileTypeIndex {index}"));
}

pub fn show_not_available(owner: Option<Component>) {
    flatlaf::swing::option_pane::show_message_dialog(owner, "The dialogs are not available on this system.", None, INFORMATION_MESSAGE);
}
