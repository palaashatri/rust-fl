//! Functions of the window system that are used by the look and feel
//! (port of `FlatNativeWindowsLibrary` and `FlatNativeMacLibrary`).
//!
//! The modules are available on all platforms; on other platforms `is_loaded()`
//! returns `false` and the functions do nothing.

pub mod macos;
pub(crate) mod macos_menu;
pub(crate) mod opacity;
pub mod windows;
