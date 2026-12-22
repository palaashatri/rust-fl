//! Shows translucent windows on Wayland.

use std::fs::File;
use std::io::Write;
use std::os::fd::AsFd;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{wl_buffer, wl_registry, wl_shm, wl_shm_pool, wl_surface};
use wayland_client::{delegate_noop, Connection, Dispatch, EventQueue, Proxy, QueueHandle};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use winit::window::Window;

struct State;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(_: &mut State, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<State>) {}
}
impl Dispatch<wl_buffer::WlBuffer, ()> for State {
    fn event(_: &mut State, buffer: &wl_buffer::WlBuffer, event: wl_buffer::Event, _: &(), _: &Connection, _: &QueueHandle<State>) {
        // the compositor no longer uses the buffer
        if let wl_buffer::Event::Release = event {
            buffer.destroy();
        }
    }
}
delegate_noop!(State: ignore wl_shm::WlShm);
delegate_noop!(State: wl_shm_pool::WlShmPool);

/// Surface of a window whose pixels may be translucent.
pub struct Surface {
    // fields are dropped in this order; the window must exist longer than the connection
    surface: wl_surface::WlSurface,
    shm: wl_shm::WlShm,
    queue: EventQueue<State>,
    _window: Rc<Window>,
}

impl Surface {
    /// Returns `None` if the window system is not Wayland.
    pub fn new(window: &Rc<Window>) -> Option<Result<Surface, String>> {
        let (RawDisplayHandle::Wayland(d), RawWindowHandle::Wayland(w)) = (window.display_handle().ok()?.as_raw(), window.window_handle().ok()?.as_raw()) else { return None };
        // SAFETY: display and surface are valid as long as the window exists, which is a field of the result
        let (backend, id) = unsafe { (Backend::from_foreign_display(d.display.as_ptr().cast()), ObjectId::from_ptr(wl_surface::WlSurface::interface(), w.surface.as_ptr().cast())) };
        let connect = || {
            let connection = Connection::from_backend(backend);
            let (globals, queue) = registry_queue_init::<State>(&connection).map_err(|e| e.to_string())?;
            let shm = globals.bind(&queue.handle(), 1..=1, ()).map_err(|e| e.to_string())?;
            let surface = wl_surface::WlSurface::from_id(&connection, id.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            Ok(Surface { surface, shm, queue, _window: window.clone() })
        };
        Some(connect())
    }

    /// Shows pixels in format `0xaarrggbb`, multiplied with alpha.
    pub fn present(&mut self, width: u32, height: u32, pixels: impl Iterator<Item = u32>) {
        let _ = self.queue.dispatch_pending(&mut State);
        let data: Vec<u8> = pixels.flat_map(u32::to_ne_bytes).collect();
        let file = match shared_file(&data) {
            Ok(f) => f,
            Err(e) => {
                flatlaf::util::logging::severe(&format!("Failed to create buffer for window: {e}"));
                return;
            }
        };
        let (w, h) = (width as i32, height as i32);
        let qh = self.queue.handle();
        let pool = self.shm.create_pool(file.as_fd(), data.len() as i32, &qh, ());
        let buffer = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Argb8888, &qh, ());
        // the memory is released together with the buffer
        pool.destroy();
        self.surface.attach(Some(&buffer), 0, 0);
        self.surface.damage(0, 0, i32::MAX, i32::MAX);
        self.surface.commit();
        let _ = self.queue.flush();
    }
}

/// Creates a file without name that can be shared with the compositor.
fn shared_file(data: &[u8]) -> std::io::Result<File> {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let folder = std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let path = folder.join(format!("flatlaf-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
    let mut file = File::options().read(true).write(true).create_new(true).open(&path)?;
    std::fs::remove_file(&path)?;
    file.write_all(data)?;
    Ok(file)
}
