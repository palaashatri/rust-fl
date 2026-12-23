//! Shows pixels in native windows.
//!
//! This is done by `softbuffer`, which supports translucent pixels only on X11 and Windows.

use std::num::NonZeroU32;
use std::rc::Rc;

use flatlaf::util::geom::Rectangle;
use tiny_skia::{Pixmap, PremultipliedColorU8};
use winit::window::Window;

use crate::native::macos;

pub type Context = softbuffer::Context<Rc<Window>>;
type Surface = softbuffer::Surface<Rc<Window>, Rc<Window>>;

pub struct Presenter {
    kind: PresenterKind,
    window: Rc<Window>,
    size: (u32, u32),
    /// whether pixels of the window may be translucent
    translucent: bool,
}

enum PresenterKind {
    Softbuffer(Surface),
    #[cfg(all(unix, not(target_os = "macos")))]
    Wayland(crate::wayland::Surface),
}

/// Opaque pixels as `0x00rrggbb`.
fn opaque(p: &PremultipliedColorU8) -> u32 {
    (p.red() as u32) << 16 | (p.green() as u32) << 8 | p.blue() as u32
}
/// Translucent pixels as `0xaarrggbb` (multiplied with alpha).
fn translucent(p: &PremultipliedColorU8) -> u32 {
    (p.alpha() as u32) << 24 | opaque(p)
}

impl Presenter {
    pub fn new(context: &Context, window: Rc<Window>, translucent: bool) -> Result<Presenter, String> {
        #[cfg(all(unix, not(target_os = "macos")))]
        if translucent {
            if let Some(s) = crate::wayland::Surface::new(&window) {
                return Ok(Presenter { kind: PresenterKind::Wayland(s?), window, size: (0, 0), translucent });
            }
        }
        let surface = Surface::new(context, window.clone()).map_err(|e| e.to_string())?;
        Ok(Presenter { kind: PresenterKind::Softbuffer(surface), window, size: (0, 0), translucent })
    }

    /// Shows the pixels. `dirty` is the area that has changed since the last invocation.
    /// `opacity` is applied to all pixels if the window system does not support it.
    pub fn present(&mut self, pixmap: &Pixmap, dirty: Option<Rectangle>, opacity: f32) {
        let (width, height) = (pixmap.width(), pixmap.height());
        let (Some(nw), Some(nh)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else { return };
        // there is only one kind on Windows and macOS
        #[allow(clippy::infallible_destructuring_match)]
        let surface = match &mut self.kind {
            PresenterKind::Softbuffer(s) => s,
            #[cfg(all(unix, not(target_os = "macos")))]
            PresenterKind::Wayland(s) => {
                let o = (opacity.clamp(0.0, 1.0) * 256.0) as u32;
                let scaled = |p: &PremultipliedColorU8| {
                    let f = |v: u8| (v as u32 * o) >> 8;
                    f(p.alpha()) << 24 | f(p.red()) << 16 | f(p.green()) << 8 | f(p.blue())
                };
                self.window.pre_present_notify();
                s.present(width, height, pixmap.pixels().iter().map(scaled));
                return;
            }
        };
        let _ = opacity;
        if self.size != (width, height) {
            if surface.resize(nw, nh).is_err() {
                return;
            }
            self.size = (width, height);
        }
        let Ok(mut buffer) = surface.buffer_mut() else { return };
        let full = Rectangle::new(0, 0, width as i32, height as i32);
        let area = if buffer.age() == 1 { dirty.unwrap_or(full) } else { full };
        let src = pixmap.pixels();
        let convert = if self.translucent { translucent } else { opaque };
        for y in area.y as usize..(area.y + area.height) as usize {
            let row = y * width as usize + area.x as usize..y * width as usize + (area.x + area.width) as usize;
            for (d, s) in buffer[row.clone()].iter_mut().zip(&src[row]) {
                *d = convert(s);
            }
        }
        self.window.pre_present_notify();
        let damage = (|| Some(softbuffer::Rect { x: area.x as u32, y: area.y as u32, width: NonZeroU32::new(area.width as u32)?, height: NonZeroU32::new(area.height as u32)? }))();
        let _ = match damage {
            Some(r) => buffer.present_with_damage(&[r]),
            None => buffer.present(),
        };
        if self.translucent {
            // `softbuffer` always shows an opaque image on macOS
            macos::set_window_image(&self.window, width, height, pixmap.data());
        }
    }
}
