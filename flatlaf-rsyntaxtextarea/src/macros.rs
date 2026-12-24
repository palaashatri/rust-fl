//! Recorded actions (`Macro`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::xml;

/// An action that was performed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacroRecord {
    /// Name of the action.
    pub id: String,
    /// E.g. the char that was typed.
    pub command: String,
}

/// Actions that can be performed again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Macro {
    pub name: String,
    pub records: Vec<MacroRecord>,
}

impl Default for Macro {
    fn default() -> Macro {
        Macro::new("<Untitled>")
    }
}

impl Macro {
    pub fn new(name: &str) -> Macro {
        Macro { name: name.into(), records: Vec::new() }
    }
    pub fn add(&mut self, id: &str, command: &str) {
        self.records.push(MacroRecord { id: id.into(), command: command.into() });
    }

    /// Reads a macro that was written with [`Macro::to_xml`] or by RSyntaxTextArea.
    pub fn from_xml(text: &str) -> Result<Macro, String> {
        let doc = xml::parse(text)?;
        let root = doc.root_element();
        if root.tag_name().name() != "macro" {
            return Err("not a macro".into());
        }
        let mut m = Macro::default();
        for e in root.children().filter(|e| e.is_element()) {
            let text: String = e.children().filter_map(|t| t.text()).collect();
            match e.tag_name().name() {
                "macroName" => m.name = text,
                "action" => m.add(e.attribute("id").ok_or("action without id")?, &text),
                _ => {}
            }
        }
        Ok(m)
    }
    pub fn to_xml(&self) -> String {
        let data = |s: &str| format!("<![CDATA[{}]]>", s.replace("]]>", "]]]]><![CDATA[>"));
        let mut r = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<!-- Macro recorded with a text area. -->\n<macro>\n  <macroName>{}</macroName>\n", data(&self.name));
        for a in &self.records {
            // control characters are not allowed in XML files; they are not needed because the action is known
            let command: String = a.command.chars().filter(|c| *c >= ' ').collect();
            r += &format!("  <action id=\"{}\">{}</action>\n", xml::escape(&a.id), data(&command));
        }
        r + "</macro>\n"
    }
}

thread_local! {
    static CURRENT: RefCell<Option<Rc<Macro>>> = const { RefCell::new(None) };
    static RECORDING: Cell<bool> = const { Cell::new(false) };
}

/// The macro that was recorded or loaded last.
pub fn current_macro() -> Option<Rc<Macro>> {
    CURRENT.with(|c| c.borrow().clone())
}
/// Sets the macro that is performed by "playback last macro" in all text areas.
pub fn load_macro(m: Option<Macro>) {
    CURRENT.with(|c| *c.borrow_mut() = m.map(Rc::new));
}
pub fn is_recording() -> bool {
    RECORDING.get()
}
/// Begins recording of actions in all text areas. The last macro is replaced.
pub fn begin_recording() {
    if !RECORDING.replace(true) {
        load_macro(Some(Macro::default()));
    }
}
pub fn end_recording() {
    RECORDING.set(false);
}

pub(crate) fn record(id: &str, command: &str) {
    if is_recording() {
        CURRENT.with(|c| Rc::make_mut(c.borrow_mut().get_or_insert_default()).add(id, command));
    }
}
