//! Shows FlatLaf windows on the screen.
//!
//! Frames, dialogs and popups are created with the functions in [`flatlaf::swing`].
//! This crate creates native windows (with `winit`), paints the components into
//! them (with `softbuffer`) and forwards mouse and keyboard input.
//!
//! ```no_run
//! use flatlaf::laf::themes::FlatLightLaf;
//! use flatlaf::swing::window;
//! use flatlaf::Component;
//!
//! flatlaf_winit::run(|| {
//!     FlatLightLaf::setup();
//!     let f = window::frame("Hello");
//!     window::content_pane(f).add(Component::button("Click me"));
//!     window::set_close_operation(f, window::CloseOperation::Exit);
//!     window::pack(f);
//!     window::set_location_relative_to(f, None);
//!     window::show(f);
//! })
//! .unwrap();
//! ```

mod app;
mod file_dialog;
mod host;
pub mod keys;
pub mod native;
mod present;
mod screen;
mod text_settings;
#[cfg(all(unix, not(target_os = "macos")))]
mod wayland;

use std::cell::RefCell;

pub use screen::{capture_screen, ScreenCapture};
pub use winit::error::EventLoopError;
use winit::event_loop::{EventLoop, EventLoopProxy};
pub use winit::window::Theme as SystemTheme;

type Task = Box<dyn FnOnce() + Send>;

thread_local! {
    static PROXY: RefCell<Option<EventLoopProxy<Task>>> = const { RefCell::new(None) };
}

/// Runs functions on the UI thread; may be sent to other threads (`EventQueue.invokeLater()`).
#[derive(Clone)]
pub struct UiThread(EventLoopProxy<Task>);

impl UiThread {
    /// Returns `false` if the event loop is no longer running.
    pub fn invoke_later(&self, f: impl FnOnce() + Send + 'static) -> bool {
        self.0.send_event(Box::new(f)).is_ok()
    }
}

/// Access to the UI thread; `None` if invoked outside of [`run`].
pub fn ui_thread() -> Option<UiThread> {
    PROXY.with(|p| p.borrow().clone()).map(UiThread)
}

/// Runs the event loop until the last window is closed.
///
/// `init` is invoked on the UI thread as soon as windows can be shown.
pub fn run(init: impl FnOnce() + 'static) -> Result<(), EventLoopError> {
    let mut builder = EventLoop::<Task>::with_user_event();
    native::macos_menu::init(&mut builder);
    let event_loop = builder.build()?;
    PROXY.with(|p| *p.borrow_mut() = Some(event_loop.create_proxy()));
    flatlaf::graphics::set_default_text_hints(text_settings::text_hints());
    let mut app = app::App::new(Box::new(init));
    let r = event_loop.run_app(&mut app);
    drop(app);
    host::uninstall();
    PROXY.with(|p| p.borrow_mut().take());
    r
}

/// Ends [`run`].
pub fn exit() {
    host::request_exit();
}

/// If `true` (the default), [`run`] returns after the last window was closed.
pub fn set_exit_on_last_window_closed(v: bool) {
    host::STATE.with(|s| s.exit_on_last_window_closed.set(v));
}

/// Light or dark theme of the operating system, if known.
pub fn system_theme() -> Option<SystemTheme> {
    host::STATE.with(|s| s.system_theme.get())
}

/// The listener is invoked if the user switches the operating system between light and dark mode.
pub fn on_system_theme_changed(f: impl Fn(SystemTheme) + 'static) {
    host::STATE.with(|s| s.theme_listeners.borrow_mut().push(std::rc::Rc::new(f)));
}

// tests the examples of the README
#[doc = include_str!("../../README.md")]
#[cfg(doctest)]
struct Readme;
