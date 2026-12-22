//! Window attributes of the Desktop Window Manager (port of `FlatNativeWindowsLibrary`)
//! and hit testing for title bar buttons (port of `FlatWindowsNativeWindowBorder`).

pub use super::windows_dialogs::{options, show_file_chooser, show_message_box, show_message_dialog, FileChooserCallback, FileChooserParams};
use flatlaf::util::color::Color;
use flatlaf::{Component, Rectangle};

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

/// Whether the functions are available and not disabled ([`super::library::is_used`]).
pub fn is_loaded() -> bool {
    cfg!(windows) && super::library::is_used()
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
    is_loaded() && flatlaf::util::system_info::is_windows_11_or_later() && !imp::is_remote_session()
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

/// Bounds of the buttons in a title bar that is painted by the look and feel, in physical pixels of the client area.
///
/// Windows needs to know them for showing the snap layouts menu of Windows 11 when hovering the maximize button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TitleBarButtons {
    pub minimize: Option<Rectangle>,
    pub maximize: Option<Rectangle>,
    pub close: Option<Rectangle>,
}

// results of WM_NCHITTEST
const HTMINBUTTON: u32 = 8;
const HTMAXBUTTON: u32 = 9;
const HTCLOSE: u32 = 20;

#[cfg_attr(not(windows), allow(dead_code))]
impl TitleBarButtons {
    /// Result of `WM_NCHITTEST` for a location in the client area; `None` if there is no button.
    fn hit_test(&self, x: i32, y: i32) -> Option<u32> {
        let at = |r: Option<Rectangle>| r.is_some_and(|r| r.contains(x, y));
        [(self.minimize, HTMINBUTTON), (self.maximize, HTMAXBUTTON), (self.close, HTCLOSE)].into_iter().find(|b| at(b.0)).map(|b| b.1)
    }
    fn is_button(hit: u32) -> bool {
        matches!(hit, HTMINBUTTON | HTMAXBUTTON | HTCLOSE)
    }
}

/// Whether shadow and border of undecorated windows are created with [`extend_frame`].
///
/// `winit` moves the client area of undecorated windows down by one pixel instead, so that Windows adds shadow and border.
/// But then the client area ends below the window, and Windows 11 does not show the snap layouts menu.
/// On Windows 10, which has no snap layouts, the extended frame would be visible as white line.
pub(crate) fn use_extended_frame() -> bool {
    cfg!(windows) && flatlaf::util::system_info::is_windows_11_or_later()
}

/// Extends the frame of an undecorated window by one pixel into the client area, so that it gets shadow and border.
pub(crate) fn extend_frame(w: &winit::window::Window, extend: bool) {
    if let Some(h) = hwnd_of(w).filter(|_| use_extended_frame()) {
        imp::extend_frame(h, i32::from(extend));
    }
}

/// Changes the bounds of the title bar buttons of a window.
pub(crate) fn set_title_bar_buttons(w: &winit::window::Window, buttons: TitleBarButtons) {
    if let Some(h) = hwnd_of(w) {
        imp::set_title_bar_buttons(h, buttons);
    }
}

#[cfg(windows)]
mod imp {
    use super::TitleBarButtons;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::{DwmExtendFrameIntoClientArea, DwmSetWindowAttribute};
    use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
    use windows_sys::Win32::UI::Controls::{MARGINS, WM_MOUSELEAVE};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT};
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetSystemMetrics, SendMessageW, WindowFromPoint, HTCLIENT, SM_REMOTESESSION, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCDESTROY, WM_NCHITTEST,
        WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN, WM_NCLBUTTONUP, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE,
    };

    thread_local! {
        /// Title bar buttons of windows. Windows are used only on the thread that has created them.
        static BUTTONS: RefCell<HashMap<isize, TitleBarButtons>> = RefCell::default();
    }
    const SUBCLASS_ID: usize = 0x464c_4146;

    pub fn set_title_bar_buttons(hwnd: isize, buttons: TitleBarButtons) {
        let old = BUTTONS.with(|b| b.borrow_mut().insert(hwnd, buttons));
        if old.is_none() {
            // SAFETY: the window belongs to this thread; the subclass is removed when the window is destroyed
            unsafe { SetWindowSubclass(hwnd as _, Some(window_proc), SUBCLASS_ID, 0) };
        }
    }

    /// Converts screen coordinates in the parameter of a mouse message to client coordinates.
    fn to_client(hwnd: HWND, l: LPARAM) -> POINT {
        // coordinates may be negative if there are multiple screens
        let mut p = POINT { x: (l & 0xffff) as i16 as i32, y: ((l >> 16) & 0xffff) as i16 as i32 };
        // SAFETY: `p` is valid for the duration of the call
        unsafe { ScreenToClient(hwnd, &mut p) };
        p
    }
    fn hit_test(hwnd: HWND, p: POINT) -> Option<u32> {
        BUTTONS.with(|b| b.borrow().get(&(hwnd as isize)).and_then(|b| b.hit_test(p.x, p.y)))
    }
    /// Sends a mouse event to the client area, where it is processed by the button.
    fn send_to_client_area(hwnd: HWND, msg: u32, l: LPARAM) {
        let p = to_client(hwnd, l);
        // SAFETY: the window belongs to this thread
        unsafe { SendMessageW(hwnd, msg, 0, ((p.y as u16 as u32) << 16 | p.x as u16 as u32) as LPARAM) };
    }
    fn track_leave(hwnd: HWND, flags: u32) {
        let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | flags, hwndTrack: hwnd, dwHoverTime: 0 };
        // SAFETY: `t` is valid for the duration of the call
        unsafe { TrackMouseEvent(&mut t) };
    }
    /// Location of the mouse in the client area, or `None` if the mouse is not over the window.
    fn mouse_location(hwnd: HWND) -> Option<POINT> {
        let mut p = POINT { x: 0, y: 0 };
        // SAFETY: `p` is valid for the duration of the calls
        unsafe {
            if GetCursorPos(&mut p) == 0 || WindowFromPoint(p) != hwnd {
                return None;
            }
            ScreenToClient(hwnd, &mut p);
        }
        Some(p)
    }

    unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM, _id: usize, _data: usize) -> LRESULT {
        let is_button = TitleBarButtons::is_button(w as u32);
        match msg {
            WM_NCHITTEST => {
                // SAFETY: parameters are passed unchanged
                let result = unsafe { DefSubclassProc(hwnd, msg, w, l) };
                return if result == HTCLIENT as LRESULT { hit_test(hwnd, to_client(hwnd, l)).map_or(result, |h| h as LRESULT) } else { result };
            }
            WM_NCMOUSEMOVE if is_button => {
                send_to_client_area(hwnd, WM_MOUSEMOVE, l);
                track_leave(hwnd, TME_NONCLIENT);
            }
            // mouse was moved from the client area to a button, which is still in the client area for us
            WM_MOUSELEAVE if mouse_location(hwnd).is_some_and(|p| hit_test(hwnd, p).is_some()) => return 0,
            WM_NCMOUSELEAVE => match mouse_location(hwnd) {
                // moved to the client area
                Some(p) if hit_test(hwnd, p).is_none() => track_leave(hwnd, 0),
                Some(_) => {}
                // SAFETY: the window belongs to this thread
                None => unsafe {
                    SendMessageW(hwnd, WM_MOUSELEAVE, 0, 0);
                },
            },
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if is_button => {
                send_to_client_area(hwnd, WM_LBUTTONDOWN, l);
                return 0;
            }
            WM_NCLBUTTONUP if is_button => {
                send_to_client_area(hwnd, WM_LBUTTONUP, l);
                return 0;
            }
            WM_NCDESTROY => {
                BUTTONS.with(|b| b.borrow_mut().remove(&(hwnd as isize)));
                // SAFETY: removes what was added in `set_title_bar_buttons()`
                unsafe { RemoveWindowSubclass(hwnd, Some(window_proc), SUBCLASS_ID) };
            }
            _ => {}
        }
        // SAFETY: parameters are passed unchanged
        unsafe { DefSubclassProc(hwnd, msg, w, l) }
    }

    pub fn set(hwnd: isize, attribute: u32, value: u32) -> bool {
        // SAFETY: `value` is valid for the duration of the call; an invalid window handle is reported as error.
        unsafe { DwmSetWindowAttribute(hwnd as _, attribute as _, (&raw const value).cast(), size_of::<u32>() as u32) == 0 }
    }
    pub fn extend_frame(hwnd: isize, bottom: i32) {
        let margins = MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: 0, cyBottomHeight: bottom };
        // SAFETY: `margins` is valid for the duration of the call; an invalid window handle is reported as error.
        unsafe { DwmExtendFrameIntoClientArea(hwnd as _, &margins) };
    }
    pub fn is_remote_session() -> bool {
        // SAFETY: function has no preconditions
        unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn set_title_bar_buttons(_hwnd: isize, _buttons: super::TitleBarButtons) {}
    pub fn set(_hwnd: isize, _attribute: u32, _value: u32) -> bool {
        false
    }
    pub fn extend_frame(_hwnd: isize, _bottom: i32) {}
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

    #[test]
    fn title_bar_buttons() {
        let b = TitleBarButtons { minimize: None, maximize: Some(Rectangle::new(100, 0, 46, 32)), close: Some(Rectangle::new(146, 0, 46, 32)) };
        assert_eq!(b.hit_test(100, 0), Some(HTMAXBUTTON));
        assert_eq!(b.hit_test(145, 31), Some(HTMAXBUTTON));
        assert_eq!(b.hit_test(146, 31), Some(HTCLOSE));
        assert_eq!(b.hit_test(99, 10), None);
        assert_eq!(b.hit_test(100, 32), None);
    }
}
