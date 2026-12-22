//! Information about the operating system (port of `com.formdev.flatlaf.util.SystemInfo`).
//!
//! The platform is detected at compile time, but it can be overridden at runtime
//! (e.g. to load the UI defaults of another platform for testing).

use std::sync::atomic::{AtomicU8, Ordering};

/// Operating system family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Platform {
    Windows,
    MacOS,
    Linux,
    Unknown,
}

/// Linux desktop environment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Desktop {
    None,
    Gnome,
    Kde,
    Other,
}

static PLATFORM_OVERRIDE: AtomicU8 = AtomicU8::new(0);
static DESKTOP_OVERRIDE: AtomicU8 = AtomicU8::new(0);

const fn native_platform() -> Platform {
    if cfg!(target_os = "windows") {
        Platform::Windows
    } else if cfg!(target_os = "macos") {
        Platform::MacOS
    } else if cfg!(target_os = "linux") {
        Platform::Linux
    } else {
        Platform::Unknown
    }
}

#[cfg(test)]
thread_local! {
    static TEST_PLATFORM: std::cell::Cell<Option<Platform>> = const { std::cell::Cell::new(None) };
}

/// Overrides the platform for the current thread only, because tests run in parallel.
#[cfg(test)]
pub(crate) fn set_test_platform(p: Platform) {
    TEST_PLATFORM.set(Some(p));
}

/// Returns the current (possibly overridden) platform.
pub fn platform() -> Platform {
    #[cfg(test)]
    if let Some(p) = TEST_PLATFORM.get() {
        return p;
    }
    match PLATFORM_OVERRIDE.load(Ordering::Relaxed) {
        1 => Platform::Windows,
        2 => Platform::MacOS,
        3 => Platform::Linux,
        4 => Platform::Unknown,
        _ => native_platform(),
    }
}

/// Overrides the platform (`None` restores native detection).
pub fn set_platform_override(p: Option<Platform>) {
    let v = match p {
        None => 0,
        Some(Platform::Windows) => 1,
        Some(Platform::MacOS) => 2,
        Some(Platform::Linux) => 3,
        Some(Platform::Unknown) => 4,
    };
    PLATFORM_OVERRIDE.store(v, Ordering::Relaxed);
}

/// Overrides the Linux desktop (`None` restores detection from environment).
pub fn set_desktop_override(d: Option<Desktop>) {
    let v = match d {
        None => 0,
        Some(Desktop::None) => 1,
        Some(Desktop::Gnome) => 2,
        Some(Desktop::Kde) => 3,
        Some(Desktop::Other) => 4,
    };
    DESKTOP_OVERRIDE.store(v, Ordering::Relaxed);
}

pub fn is_windows() -> bool {
    platform() == Platform::Windows
}
pub fn is_macos() -> bool {
    platform() == Platform::MacOS
}
pub fn is_linux() -> bool {
    platform() == Platform::Linux
}
pub fn is_unknown_os() -> bool {
    platform() == Platform::Unknown
}

/// Returns the Linux desktop environment.
pub fn desktop() -> Desktop {
    match DESKTOP_OVERRIDE.load(Ordering::Relaxed) {
        1 => return Desktop::None,
        2 => return Desktop::Gnome,
        3 => return Desktop::Kde,
        4 => return Desktop::Other,
        _ => {}
    }
    if !is_linux() {
        return Desktop::None;
    }
    let d = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
    if d.contains("gnome") {
        Desktop::Gnome
    } else if d.contains("kde") {
        Desktop::Kde
    } else if d.is_empty() {
        Desktop::None
    } else {
        Desktop::Other
    }
}

pub fn is_gnome() -> bool {
    desktop() == Desktop::Gnome
}
pub fn is_kde() -> bool {
    desktop() == Desktop::Kde
}

pub const IS_X86_64: bool = cfg!(target_arch = "x86_64");
pub const IS_X86: bool = cfg!(target_arch = "x86");
pub const IS_AARCH64: bool = cfg!(target_arch = "aarch64");

/// Windows 10 or later (assumed for all Windows builds of the Rust port).
pub fn is_windows_10_or_later() -> bool {
    is_windows()
}
/// Windows 11 or later.
pub fn is_windows_11_or_later() -> bool {
    is_windows()
}
pub fn is_macos_10_15_catalina_or_later() -> bool {
    is_macos()
}
pub fn is_macos_10_14_mojave_or_later() -> bool {
    is_macos()
}
pub fn is_macos_10_11_el_capitan_or_later() -> bool {
    is_macos()
}
/// Full window content is supported on macOS.
pub fn is_mac_full_window_content_supported() -> bool {
    is_macos()
}
