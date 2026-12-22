//! Functions of the window system that are used by the look and feel
//! (port of `FlatNativeWindowsLibrary`, `FlatNativeMacLibrary` and `FlatNativeLinuxLibrary`).
//!
//! The modules are available on all platforms; on other platforms `is_loaded()`
//! returns `false` and the functions do nothing.
//! The look and feel does not use them if the system property `flatlaf.useNativeLibrary` is `false`.

use std::path::PathBuf;

pub(crate) mod beep;
pub mod library;
pub mod linux;
pub mod macos;
pub(crate) mod macos_dialogs;
pub(crate) mod macos_menu;
pub(crate) mod opacity;
pub mod windows;
pub(crate) mod windows_dialogs;

/// File type that a file dialog can open or save.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileType {
    /// Name shown in the combo box (e.g. "Text Files").
    pub name: String,
    /// Patterns (e.g. "*.txt") or file name extensions on macOS (e.g. "txt").
    pub patterns: Vec<String>,
}

/// Result of a file dialog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chosen {
    /// Files that the user has selected; empty if canceled.
    pub files: Vec<PathBuf>,
    /// Selected file type or `-1`.
    pub file_type_index: i32,
}
