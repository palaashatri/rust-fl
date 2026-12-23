//! Takes pictures of the screen (`java.awt.Robot.createScreenCapture()`).

use flatlaf::graphics::Image;
use flatlaf::{Component, Rectangle};

use crate::host;

/// Picture of a screen.
#[derive(Clone)]
pub struct ScreenCapture {
    /// Picture in physical pixels.
    pub image: Image,
    /// Location and size of the screen in user space.
    pub bounds: Rectangle,
}

/// Takes a picture of the screen on which a window is shown, or of the primary screen.
///
/// Returns `None` if this is not possible: Wayland does not allow it, and on macOS the user has to grant the permission.
pub fn capture_screen(window: Option<Component>) -> Option<ScreenCapture> {
    if host::STATE.with(|s| s.is_wayland.get()) {
        return None;
    }
    let (monitor, scale_factor) = host::monitor(window)?;
    let (p, s) = (monitor.position(), monitor.size());
    let bounds = host::monitor_bounds(&monitor, scale_factor);
    let image = capture(p.x, p.y, s.width, s.height, bounds)?;
    Some(ScreenCapture { image, bounds })
}

/// Converts pixels with 32 bits (blue, green, red, unused).
#[cfg(not(target_os = "macos"))]
fn from_bgrx(width: u32, height: u32, mut data: Vec<u8>) -> Option<Image> {
    for p in data.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
        p[3] = 255;
    }
    Image::from_rgba(width, height, &data)
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
fn capture(x: i32, y: i32, width: u32, height: u32, _bounds: Rectangle) -> Option<Image> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt, ImageFormat, ImageOrder};

    let (connection, screen) = x11rb::connect(None).ok()?;
    let setup = connection.setup();
    let root = setup.roots.get(screen)?.root;
    let image = connection.get_image(ImageFormat::Z_PIXMAP, root, x as i16, y as i16, width as u16, height as u16, !0).ok()?.reply().ok()?;

    // only true color with 32 bits per pixel is supported
    let format = setup.pixmap_formats.iter().find(|f| f.depth == image.depth)?;
    if format.bits_per_pixel != 32 {
        return None;
    }
    let mut data = image.data;
    if setup.image_byte_order == ImageOrder::MSB_FIRST {
        data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.reverse());
    }
    from_bgrx(width, height, data)
}

#[cfg(windows)]
fn capture(x: i32, y: i32, width: u32, height: u32, _bounds: Rectangle) -> Option<Image> {
    use windows_sys::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT,
        DIB_RGB_COLORS, SRCCOPY,
    };

    let (w, h) = (width as i32, height as i32);
    let mut data = vec![0u8; width as usize * height as usize * 4];
    // SAFETY: all handles are used on this thread only and released below; `GetDIBits` writes `h` lines with `w` pixels
    // of 32 bits, which is the size of `data`
    let lines = unsafe {
        let screen = GetDC(std::ptr::null_mut());
        if screen.is_null() {
            return None;
        }
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, bitmap);
        let ok = BitBlt(dc, 0, 0, w, h, screen, x, y, SRCCOPY | CAPTUREBLT);
        SelectObject(dc, old);

        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        // top-down
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let lines = if ok != 0 { GetDIBits(dc, bitmap, 0, height, data.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS) } else { 0 };

        DeleteObject(bitmap);
        DeleteDC(dc);
        ReleaseDC(std::ptr::null_mut(), screen);
        lines
    };
    if lines != h {
        return None;
    }
    from_bgrx(width, height, data)
}

#[cfg(target_os = "macos")]
fn capture(_x: i32, _y: i32, _width: u32, _height: u32, b: Rectangle) -> Option<Image> {
    let file = std::env::temp_dir().join(format!("flatlaf-screen-{}.png", std::process::id()));
    let region = format!("-R{},{},{},{}", b.x, b.y, b.width, b.height);
    let status = std::process::Command::new("/usr/sbin/screencapture").args(["-x", "-t", "png", &region]).arg(&file).status().ok()?;
    let image = if status.success() { Image::load_png(&file) } else { None };
    let _ = std::fs::remove_file(&file);
    image
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn capture(_x: i32, _y: i32, _width: u32, _height: u32, _bounds: Rectangle) -> Option<Image> {
    None
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
    use super::*;
    use flatlaf::Color;

    #[test]
    fn convert() {
        let i = from_bgrx(2, 1, vec![1, 2, 3, 0, 4, 5, 6, 0]).unwrap();
        assert_eq!((i.pixel(0, 0), i.pixel(1, 0)), (Some(Color::rgb(3, 2, 1)), Some(Color::rgb(6, 5, 4))));
    }
}
