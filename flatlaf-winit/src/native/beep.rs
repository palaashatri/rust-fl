//! System beep.

#[cfg(windows)]
pub fn beep() {
    // SAFETY: function without pointers
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(windows_sys::Win32::UI::WindowsAndMessaging::MB_OK);
    }
}

#[cfg(target_os = "macos")]
pub fn beep() {
    // SAFETY: function without parameters
    unsafe { objc2_app_kit::NSBeep() }
}

/// Uses the bell of the X server. On Wayland, this requires Xwayland.
#[cfg(not(any(windows, target_os = "macos")))]
pub fn beep() {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::ConnectionExt;
    if let Ok((c, _)) = x11rb::connect(None) {
        let _ = c.bell(0);
        let _ = c.flush();
    }
}
