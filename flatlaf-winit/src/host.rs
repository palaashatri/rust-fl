//! State shared by the event loop and the hooks that are invoked by the toolkit.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::swing::clipboard::{self, ClipboardProvider};
use flatlaf::swing::window::{self, ResizeDirection, WindowHost};
use flatlaf::swing::input;
use flatlaf::ui::component::{set_repaint_hook, set_revalidate_hook};
use flatlaf::ui::popup::{self, PopupHost};
use flatlaf::ui::timer;
use flatlaf::util::geom::{Point, Rectangle};
use flatlaf::Component;
use winit::dpi::PhysicalPosition;
use winit::monitor::MonitorHandle;
use winit::window::{ResizeDirection as WinitDirection, Theme, Window};

#[derive(Default)]
pub struct State {
    /// native windows of frames and dialogs
    pub windows: RefCell<Vec<(Component, Rc<Window>)>>,
    /// areas to repaint (relative to the root component)
    pub dirty: RefCell<Vec<(Component, Rectangle)>>,
    pub monitor: RefCell<Option<MonitorHandle>>,
    pub monitors: RefCell<Vec<MonitorHandle>>,
    pub to_front: RefCell<Vec<Component>>,
    pub exit: Cell<bool>,
    pub exit_on_last_window_closed: Cell<bool>,
    pub is_wayland: Cell<bool>,
    pub system_theme: Cell<Option<Theme>>,
    #[allow(clippy::type_complexity)]
    pub theme_listeners: RefCell<Vec<Rc<dyn Fn(Theme)>>>,
}

thread_local! {
    pub static STATE: State = State { exit_on_last_window_closed: Cell::new(true), ..State::default() };
}

pub fn request_exit() {
    STATE.with(|s| s.exit.set(true));
}

pub fn native_window(c: Component) -> Option<Rc<Window>> {
    STATE.with(|s| s.windows.borrow().iter().find(|w| w.0 == c).map(|w| w.1.clone()))
}

fn mark_dirty(c: Component, r: Rectangle) {
    // convert to coordinates of the root and clip at ancestors
    let mut r = r.intersection(&c.local_bounds());
    let mut c = c;
    loop {
        if r.width <= 0 || r.height <= 0 || !c.is_visible() {
            return;
        }
        let Some(p) = c.parent() else { break };
        r = Rectangle::new(r.x + c.x(), r.y + c.y(), r.width, r.height).intersection(&p.local_bounds());
        c = p;
    }
    add_dirty(c, r);
}

/// Unlike components, windows may also be marked outside of their (outdated) bounds.
pub fn add_dirty(root: Component, r: Rectangle) {
    STATE.with(|s| {
        let mut d = s.dirty.borrow_mut();
        match d.iter_mut().find(|x| x.0 == root) {
            Some(x) => x.1 = x.1.union(&r),
            None => d.push((root, r)),
        }
    })
}

/// Bounds of a monitor in user space units.
pub fn monitor_bounds(m: &MonitorHandle, scale: f64) -> Rectangle {
    let (p, s) = (m.position(), m.size());
    let f = |v: f64| (v / scale).round() as i32;
    Rectangle::new(f(p.x as f64), f(p.y as f64), f(s.width as f64), f(s.height as f64))
}

/// Monitor on which a window is shown (or the primary monitor) and its scale factor.
pub fn monitor(w: Option<Component>) -> Option<(MonitorHandle, f64)> {
    if let Some(n) = w.and_then(native_window) {
        if let Some(m) = n.current_monitor() {
            return Some((m, n.scale_factor()));
        }
    }
    STATE.with(|s| s.monitor.borrow().as_ref().map(|m| (m.clone(), m.scale_factor())))
}

struct Host;

impl WindowHost for Host {
    // windows are created and destroyed in App::sync()
    fn window_shown(&self, _w: Component) {}
    fn window_hidden(&self, _w: Component) {}
    fn capture_screen(&self, w: Option<Component>) -> Option<(flatlaf::graphics::Image, Rectangle)> {
        crate::capture_screen(w).map(|c| (c.image, c.bounds))
    }
    fn window_to_front(&self, w: Component) {
        STATE.with(|s| s.to_front.borrow_mut().push(w));
    }
    fn begin_move(&self, w: Component) -> bool {
        let ok = native_window(w).is_some_and(|n| n.drag_window().is_ok());
        if ok {
            timer::invoke_later(input::cancel_drag);
        }
        ok
    }
    fn begin_resize(&self, w: Component, d: ResizeDirection) -> bool {
        let d = match d {
            ResizeDirection::North => WinitDirection::North,
            ResizeDirection::South => WinitDirection::South,
            ResizeDirection::East => WinitDirection::East,
            ResizeDirection::West => WinitDirection::West,
            ResizeDirection::NorthEast => WinitDirection::NorthEast,
            ResizeDirection::NorthWest => WinitDirection::NorthWest,
            ResizeDirection::SouthEast => WinitDirection::SouthEast,
            ResizeDirection::SouthWest => WinitDirection::SouthWest,
        };
        let ok = native_window(w).is_some_and(|n| n.drag_resize_window(d).is_ok());
        if ok {
            timer::invoke_later(input::cancel_drag);
        }
        ok
    }
    fn show_window_menu(&self, w: Component, p: Point) {
        if let Some(n) = native_window(w) {
            n.show_window_menu(winit::dpi::LogicalPosition::new(p.x, p.y));
        }
    }
    fn screen_bounds(&self, w: Option<Component>) -> Option<Rectangle> {
        monitor(w).map(|(m, sf)| monitor_bounds(&m, sf))
    }
    fn scale_factor(&self, w: Component) -> f32 {
        native_window(w).map_or(1.0, |n| n.scale_factor() as f32)
    }
    fn exit(&self) {
        request_exit();
    }
}

struct Popups;

impl PopupHost for Popups {
    fn screen_bounds(&self, w: Component) -> Option<Rectangle> {
        // on Wayland, windows do not know their location on the screen,
        // and it is not possible to place popups outside of the window
        if STATE.with(|s| s.is_wayland.get()) {
            return None;
        }
        let n = native_window(w)?;
        let p: PhysicalPosition<i32> = n.inner_position().ok()?;
        let sf = n.scale_factor();
        let b = monitor_bounds(&n.current_monitor()?, sf);
        Some(Rectangle::new(b.x - (p.x as f64 / sf).round() as i32, b.y - (p.y as f64 / sf).round() as i32, b.width, b.height))
    }
}

struct Clipboard(RefCell<arboard::Clipboard>);

impl ClipboardProvider for Clipboard {
    fn get_text(&self) -> Option<String> {
        self.0.borrow_mut().get_text().ok()
    }
    fn set_text(&self, text: &str) {
        let _ = self.0.borrow_mut().set_text(text);
    }
    fn set_styled_text(&self, text: &str, html: &str, _rtf: &str) {
        let _ = self.0.borrow_mut().set_html(html, Some(text));
    }
}

pub fn install() {
    STATE.with(|s| s.exit.set(false));
    window::set_window_host(Some(Rc::new(Host)));
    popup::set_popup_host(Some(Rc::new(Popups)));
    set_repaint_hook(Some(Rc::new(mark_dirty)));
    // layout is validated before painting
    set_revalidate_hook(None);
    crate::file_dialog::install();
    flatlaf::laf::set_beep_handler(Some(crate::native::beep::beep));
    if let Ok(c) = arboard::Clipboard::new() {
        clipboard::set_provider(Some(Rc::new(Clipboard(RefCell::new(c)))));
    }
}

pub fn uninstall() {
    window::set_window_host(None);
    popup::set_popup_host(None);
    set_repaint_hook(None);
    clipboard::set_provider(None);
    crate::file_dialog::uninstall();
    flatlaf::laf::set_beep_handler(None);
    STATE.with(|s| {
        s.windows.borrow_mut().clear();
        s.dirty.borrow_mut().clear();
        s.to_front.borrow_mut().clear();
        s.monitor.borrow_mut().take();
        s.monitors.borrow_mut().clear();
    });
}
