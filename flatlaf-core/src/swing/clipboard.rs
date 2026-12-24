//! Text clipboard. Works in-process; the windowing layer may connect it to the
//! system clipboard with [`set_provider`].

use std::cell::RefCell;
use std::rc::Rc;

/// Access to a system clipboard.
pub trait ClipboardProvider {
    fn get_text(&self) -> Option<String>;
    fn set_text(&self, text: &str);
    /// Sets a text with fonts and colors. The RTF text is not available to other programs if this is not implemented.
    fn set_styled_text(&self, text: &str, _html: &str, _rtf: &str) {
        self.set_text(text);
    }
}

/// A text with fonts and colors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyledText {
    pub text: String,
    pub html: String,
    pub rtf: String,
}

thread_local! {
    static CONTENT: RefCell<Option<String>> = const { RefCell::new(None) };
    static STYLED: RefCell<Option<StyledText>> = const { RefCell::new(None) };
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
    STYLED.with(|c| *c.borrow_mut() = None);
    let p = PROVIDER.with(|p| p.borrow().clone());
    if let Some(p) = p {
        p.set_text(text);
    }
}

/// Puts a text into the clipboard that can be pasted with fonts and colors into other programs.
pub fn set_styled_text(text: &str, html: &str, rtf: &str) {
    CONTENT.with(|c| *c.borrow_mut() = Some(text.to_string()));
    STYLED.with(|c| *c.borrow_mut() = Some(StyledText { text: text.into(), html: html.into(), rtf: rtf.into() }));
    let p = PROVIDER.with(|p| p.borrow().clone());
    if let Some(p) = p {
        p.set_styled_text(text, html, rtf);
    }
}

/// The text of the last [`set_styled_text`] if it is still in the clipboard.
pub fn get_styled_text() -> Option<StyledText> {
    let s = STYLED.with(|c| c.borrow().clone())?;
    get_text().is_some_and(|t| t.replace("\r\n", "\n") == s.text).then_some(s)
}
