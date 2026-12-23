//! Opacity of whole windows (`java.awt.Window.setOpacity()`).

use winit::window::Window;

/// Does nothing if not supported by the window system (Wayland).
pub(crate) fn set_window_opacity(w: &Window, opacity: f32) {
    imp::set(w, opacity.clamp(0.0, 1.0));
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW, GWL_EXSTYLE, LWA_ALPHA, WS_EX_LAYERED};

    pub fn set(w: &winit::window::Window, opacity: f32) {
        let Some(h) = crate::native::windows::hwnd_of(w) else { return };
        // SAFETY: an invalid window handle is reported as error
        unsafe {
            let style = GetWindowLongPtrW(h as _, GWL_EXSTYLE);
            if style & WS_EX_LAYERED as isize == 0 {
                SetWindowLongPtrW(h as _, GWL_EXSTYLE, style | WS_EX_LAYERED as isize);
            }
            SetLayeredWindowAttributes(h as _, 0, (opacity * 255.0).round() as u8, LWA_ALPHA);
        }
    }
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
mod imp {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, PropMode};
    use x11rb::wrapper::ConnectionExt as _;

    pub fn set(w: &winit::window::Window, opacity: f32) {
        let id = match w.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Xlib(h)) => h.window as u32,
            Ok(RawWindowHandle::Xcb(h)) => h.window.get(),
            _ => return,
        };
        let _ = set_property(id, (opacity as f64 * u32::MAX as f64) as u32);
    }

    /// The property is used by the compositing manager.
    fn set_property(window: u32, value: u32) -> Result<(), Box<dyn std::error::Error>> {
        let (c, _) = x11rb::connect(None)?;
        let atom = c.intern_atom(false, b"_NET_WM_WINDOW_OPACITY")?.reply()?.atom;
        if value == u32::MAX {
            c.delete_property(window, atom)?;
        } else {
            c.change_property32(PropMode::REPLACE, window, atom, AtomEnum::CARDINAL, &[value])?;
        }
        c.flush()?;
        c.sync()?;
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod imp {
    pub fn set(w: &winit::window::Window, opacity: f32) {
        crate::native::macos::set_window_alpha(w, opacity as f64);
    }
}

#[cfg(any(target_os = "ios", target_os = "android"))]
mod imp {
    pub fn set(_w: &winit::window::Window, _opacity: f32) {}
}
