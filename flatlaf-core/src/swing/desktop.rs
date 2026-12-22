//! Integration into the application menu of the desktop (port of `FlatDesktop`).
//!
//! On macOS, the application menu contains the items "About", "Preferences" and "Quit".
//! Handlers for them can be set in this module; they are invoked by the windowing layer with
//! [`invoke`]. On other platforms there is no application menu and nothing is supported.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Items of the application menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    About,
    Preferences,
    Quit,
}

/// Used by the quit handler to tell whether the application quits.
#[derive(Clone)]
pub struct QuitResponse {
    quit: Rc<Cell<Option<bool>>>,
    respond: Rc<dyn Fn(bool)>,
}

impl QuitResponse {
    fn respond(&self, quit: bool) {
        // only the first response counts
        if self.quit.get().is_none() {
            self.quit.set(Some(quit));
            (self.respond)(quit);
        }
    }
    /// Quits the application.
    pub fn perform_quit(&self) {
        self.respond(true);
    }
    /// Does not quit the application.
    pub fn cancel_quit(&self) {
        self.respond(false);
    }
}

type Handler = Rc<dyn Fn()>;
type QuitHandler = Rc<dyn Fn(QuitResponse)>;

#[derive(Default)]
struct Handlers {
    supported: Vec<Action>,
    about: Option<Handler>,
    preferences: Option<Handler>,
    quit: Option<QuitHandler>,
}

thread_local! {
    static HANDLERS: RefCell<Handlers> = RefCell::default();
}

/// Whether the platform supports handlers for an item.
pub fn is_supported(action: Action) -> bool {
    HANDLERS.with(|h| h.borrow().supported.contains(&action))
}

/// Whether there is a handler for an item.
pub fn has_handler(action: Action) -> bool {
    HANDLERS.with(|h| {
        let h = h.borrow();
        match action {
            Action::About => h.about.is_some(),
            Action::Preferences => h.preferences.is_some(),
            Action::Quit => h.quit.is_some(),
        }
    })
}

/// Sets which items the platform supports (invoked by the windowing layer).
pub fn set_supported(actions: &[Action]) {
    HANDLERS.with(|h| h.borrow_mut().supported = actions.to_vec());
}

/// Sets the handler that is invoked if the user selects "About". Does nothing if not supported.
pub fn set_about_handler(handler: impl Fn() + 'static) {
    if is_supported(Action::About) {
        HANDLERS.with(|h| h.borrow_mut().about = Some(Rc::new(handler)));
    }
}

/// Sets the handler that is invoked if the user selects "Preferences". Does nothing if not supported.
pub fn set_preferences_handler(handler: impl Fn() + 'static) {
    if is_supported(Action::Preferences) {
        HANDLERS.with(|h| h.borrow_mut().preferences = Some(Rc::new(handler)));
    }
}

/// Sets the handler that is invoked if the application should quit. Does nothing if not supported.
///
/// The handler must invoke either [`QuitResponse::perform_quit`] or [`QuitResponse::cancel_quit`].
pub fn set_quit_handler(handler: impl Fn(QuitResponse) + 'static) {
    if is_supported(Action::Quit) {
        HANDLERS.with(|h| h.borrow_mut().quit = Some(Rc::new(handler)));
    }
}

/// Invokes the handler of an item. Returns `false` if there is none.
///
/// `respond` is invoked with `true` if the application should quit
/// (only used for [`Action::Quit`]).
pub fn invoke(action: Action, respond: impl Fn(bool) + 'static) -> bool {
    let (handler, quit) = HANDLERS.with(|h| {
        let h = h.borrow();
        match action {
            Action::About => (h.about.clone(), None),
            Action::Preferences => (h.preferences.clone(), None),
            Action::Quit => (None, h.quit.clone()),
        }
    });
    if let Some(f) = handler {
        // use "invoke later" because the handler may show a modal dialog
        crate::ui::timer::invoke_later(move || f());
        true
    } else if let Some(f) = quit {
        f(QuitResponse { quit: Rc::default(), respond: Rc::new(respond) });
        true
    } else {
        false
    }
}

/// Opens a web page in the default browser (`Desktop.browse()`).
/// Only URLs with the schemes `http`, `https`, `mailto` and `file` are accepted.
pub fn browse(url: &str) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};
    use std::process::{Command, Stdio};

    let scheme = url.split_once(':').map(|s| s.0.to_ascii_lowercase()).unwrap_or_default();
    if !["http", "https", "mailto", "file"].contains(&scheme.as_str()) || url.chars().any(|c| c.is_control()) {
        return Err(Error::new(ErrorKind::InvalidInput, format!("invalid URL '{url}'")));
    }
    let mut c = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        Command::new("xdg-open")
    };
    let mut child = c.arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    // avoid zombie processes
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handlers() {
        set_quit_handler(|r| r.perform_quit());
        assert!(!invoke(Action::Quit, |_| ()), "not supported");
        set_supported(&[Action::Quit]);
        set_quit_handler(|r| {
            r.cancel_quit();
            r.perform_quit();
        });
        let result = Rc::new(Cell::new(None));
        let r = result.clone();
        assert!(invoke(Action::Quit, move |quit| r.set(Some(quit))));
        assert_eq!(result.get(), Some(false));
        assert!(!is_supported(Action::About));
    }
}
