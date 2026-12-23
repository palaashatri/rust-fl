//! Targets of hyperlinks (`org.jdesktop.swingx.hyperlink`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::swing::renderer::value_text;
use flatlaf::Value;

/// A link that remembers whether it was visited (`LinkModel`).
pub struct LinkModel {
    text: RefCell<Option<String>>,
    target: RefCell<Option<String>>,
    url: RefCell<Option<String>>,
    visited: Cell<bool>,
}

impl LinkModel {
    pub fn new(text: &str, target: Option<&str>, url: &str) -> Rc<LinkModel> {
        let m = LinkModel { text: RefCell::new(Some(text.into())), target: RefCell::new(target.map(Into::into)), url: RefCell::default(), visited: Cell::new(false) };
        m.set_url(url);
        Rc::new(m)
    }
    /// The text, or the URL if there is no text.
    pub fn text(&self) -> String {
        self.text.borrow().clone().or_else(|| self.url()).unwrap_or_default()
    }
    pub fn set_text(&self, text: Option<&str>) {
        *self.text.borrow_mut() = text.map(Into::into);
    }
    /// The URL; `None` if it is malformed.
    pub fn url(&self) -> Option<String> {
        self.url.borrow().clone()
    }
    /// Sets the URL and marks the link as not visited.
    pub fn set_url(&self, url: &str) {
        let valid = url.split_once(':').is_some_and(|(scheme, rest)| {
            !rest.is_empty() && scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
        });
        *self.url.borrow_mut() = valid.then(|| url.to_string());
        self.visited.set(false);
    }
    /// Name of the frame in which the URL should be opened.
    pub fn target(&self) -> String {
        self.target.borrow().clone().unwrap_or_else(|| "_blank".into())
    }
    pub fn set_target(&self, target: Option<&str>) {
        *self.target.borrow_mut() = target.map(Into::into);
    }
    pub fn is_visited(&self) -> bool {
        self.visited.get()
    }
    pub fn set_visited(&self, visited: bool) {
        self.visited.set(visited);
    }
}

type Visitor = Rc<dyn Fn(&Value)>;

/// What happens if a link is clicked (`AbstractHyperlinkAction`, `HyperlinkAction` and `LinkModelAction`).
#[derive(Clone)]
pub struct HyperlinkAction {
    visit: Visitor,
    accepts: Rc<dyn Fn(&Value) -> bool>,
    text: Rc<dyn Fn(&Value) -> String>,
    visited: Rc<RefCell<Vec<Value>>>,
}

impl HyperlinkAction {
    /// Invokes a function with the value of the clicked cell.
    pub fn new(visit: impl Fn(&Value) + 'static) -> HyperlinkAction {
        HyperlinkAction {
            visit: Rc::new(visit),
            accepts: Rc::new(|v| !v.is_null()),
            text: Rc::new(|v| v.as_object::<Rc<LinkModel>>().map_or_else(|| value_text(v), |m| m.text())),
            visited: Rc::default(),
        }
    }
    /// Opens URLs, given as text or [`LinkModel`], in the web browser or mail program.
    pub fn browse() -> HyperlinkAction {
        let url = |v: &Value| v.as_object::<Rc<LinkModel>>().map_or_else(|| v.as_str().map(Into::into), |m| m.url());
        HyperlinkAction::new(move |v| {
            if let Some(url) = url(v) {
                let _ = flatlaf::swing::desktop::browse(&url);
            }
        })
        .with_accepts(move |v| url(v).is_some())
    }
    /// Shows files in an editor pane (`EditorPaneLinkVisitor`), given as paths, `file:` URLs or [`LinkModel`].
    /// Other URLs are opened in the web browser.
    pub fn show_in(pane: crate::JXEditorPane) -> HyperlinkAction {
        let browse = HyperlinkAction::browse();
        let accepts = browse.accepts.clone();
        HyperlinkAction::new(move |v| {
            let Some(url) = v.as_object::<Rc<LinkModel>>().map_or_else(|| v.as_str().map(Into::into), |m| m.url()) else { return };
            let url: String = url;
            let path = url.strip_prefix("file://").or(url.strip_prefix("file:")).unwrap_or(&url);
            match std::fs::read_to_string(path) {
                Ok(text) => {
                    let is_html = [".html", ".htm"].iter().any(|e| path.to_lowercase().ends_with(e));
                    pane.set_content_type(if is_html { "text/html" } else { "text/plain" });
                    pane.set_text(&text);
                }
                Err(_) => (browse.visit)(v),
            }
        })
        .with_accepts(move |v| accepts(v))
    }
    /// Values that can be clicked.
    pub fn with_accepts(self, accepts: impl Fn(&Value) -> bool + 'static) -> HyperlinkAction {
        HyperlinkAction { accepts: Rc::new(accepts), ..self }
    }
    pub fn with_text(self, text: impl Fn(&Value) -> String + 'static) -> HyperlinkAction {
        HyperlinkAction { text: Rc::new(text), ..self }
    }
    pub fn text(&self, v: &Value) -> String {
        (self.text)(v)
    }
    pub fn is_target(&self, v: &Value) -> bool {
        (self.accepts)(v)
    }
    pub fn is_visited(&self, v: &Value) -> bool {
        match v.as_object::<Rc<LinkModel>>() {
            Some(m) => m.is_visited(),
            None => self.visited.borrow().contains(v),
        }
    }
    /// Visits the link and remembers it. Returns `false` if the value can not be clicked.
    pub fn perform(&self, v: &Value) -> bool {
        if !self.is_target(v) {
            return false;
        }
        (self.visit)(v);
        match v.as_object::<Rc<LinkModel>>() {
            Some(m) => m.set_visited(true),
            None if !self.is_visited(v) => self.visited.borrow_mut().push(v.clone()),
            None => {}
        }
        true
    }
}
