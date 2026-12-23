//! Text clipboard. Works in-process; the windowing layer may connect it to the
//! system clipboard with [`set_provider`].

use std::cell::RefCell;
use std::rc::Rc;

/// Access to a system clipboard.
pub trait ClipboardProvider {
    fn get_text(&self) -> Option<String>;
    fn set_text(&self, text: &str);
}

thread_local! {
    static CONTENT: RefCell<Option<String>> = const { RefCell::new(None) };
    static PROVIDER: RefCell<Option<Rc<dyn ClipboardProvider>>> = const { RefCell::new(None) };
}

pub fn set_provider(p: Option<Rc<dyn ClipboardProvider>>) {
    PROVIDER.with(|x| *x.borrow_mut() = p);
}

pub fn get_text() -> Option<String> {
    let p = PROVIDER.with(|p| p.borrow().clone());
    p.and_then(|p| p.get_text()).or_else(|| CONTENT.with(|c| c.borrow().clone()))
}

pub fn set_text(text: &str) {
    CONTENT.with(|c| *c.borrow_mut() = Some(text.to_string()));
    let p = PROVIDER.with(|p| p.borrow().clone());
    if let Some(p) = p {
        p.set_text(text);
    }
}
