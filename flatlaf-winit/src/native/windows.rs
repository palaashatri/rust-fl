//! Window attributes of the Desktop Window Manager (port of `FlatNativeWindowsLibrary`).

use flatlaf::util::color::Color;
use flatlaf::Component;

// attributes for dwm_set_window_attribute_*()
// https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute
/// Windows 10 build 18985 or later.
pub const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
/// Windows 11 or later.
pub const DWMWA_BORDER_COLOR: u32 = 34;
/// Windows 11 or later.
pub const DWMWA_CAPTION_COLOR: u32 = 35;
/// Windows 11 or later.
pub const DWMWA_TEXT_COLOR: u32 = 36;

/// Rounded corners of a window (Windows 11 or later).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CornerPreference {
    #[default]
    Default = 0,
    DoNotRound = 1,
    Round = 2,
    RoundSmall = 3,
}

/// Color of a window attribute (`COLORREF`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum AttributeColor {
    /// Default color of the system.
    #[default]
    Default,
    /// Do not paint (border only).
    None,
    Color(Color),
}

impl AttributeColor {
    /// The color as `0x00bbggrr`.
    pub fn color_ref(self) -> u32 {
        match self {
            AttributeColor::Default => 0xffff_ffff,
            AttributeColor::None => 0xffff_fffe,
            AttributeColor::Color(c) => c.red() as u32 | (c.green() as u32) << 8 | (c.blue() as u32) << 16,
        }
    }
}

/// Whether the functions are available.
pub fn is_loaded() -> bool {
    cfg!(windows)
}

/// Native handle of a shown frame or dialog.
pub fn hwnd(w: Component) -> Option<isize> {
    crate::host::native_window(w).and_then(|n| hwnd_of(&n))
}

/// Native handle of a `winit` window.
pub(crate) fn hwnd_of(w: &winit::window::Window) -> Option<isize> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match w.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

/// Whether Windows rounds the corners of windows.
///
/// This is not the case in remote sessions.
pub fn is_dwm_rounded_corners_supported() -> bool {
    flatlaf::util::system_info::is_windows_11_or_later() && !imp::is_remote_session()
}

/// Returns `false` if the attribute could not be changed.
pub fn dwm_set_window_corner_preference(hwnd: isize, p: CornerPreference) -> bool {
    /// `DWMWA_WINDOW_CORNER_PREFERENCE`
    const ATTRIBUTE: u32 = 33;
    imp::set(hwnd, ATTRIBUTE, p as i32 as u32)
}
/// Returns `false` if the attribute could not be changed.
pub fn dwm_set_window_attribute_bool(hwnd: isize, attribute: u32, value: bool) -> bool {
    imp::set(hwnd, attribute, value as u32)
}
/// Returns `false` if the attribute could not be changed.
pub fn dwm_set_window_attribute_color(hwnd: isize, attribute: u32, color: AttributeColor) -> bool {
    imp::set(hwnd, attribute, color.color_ref())
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_REMOTESESSION};

    pub fn set(hwnd: isize, attribute: u32, value: u32) -> bool {
        // SAFETY: `value` is valid for the duration of the call; an invalid window handle is reported as error.
        unsafe { DwmSetWindowAttribute(hwnd as _, attribute as _, (&raw const value).cast(), size_of::<u32>() as u32) == 0 }
    }
    pub fn is_remote_session() -> bool {
        // SAFETY: function has no preconditions
        unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn set(_hwnd: isize, _attribute: u32, _value: u32) -> bool {
        false
    }
    pub fn is_remote_session() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_ref() {
        assert_eq!(AttributeColor::Color(Color::rgb(0x11, 0x22, 0x33)).color_ref(), 0x0033_2211);
        assert_eq!(AttributeColor::Default.color_ref(), 0xffff_ffff);
        assert_eq!(AttributeColor::None.color_ref(), 0xffff_fffe);
    }
}
