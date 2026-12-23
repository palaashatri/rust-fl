//! Abbreviations that are replaced by a longer text (`CodeTemplateManager`).

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::{fs, io};

use crate::text_area::RSyntaxTextArea;
use crate::xml;

/// Replaces its ID, which was typed before, by another text.
pub trait CodeTemplate {
    fn id(&self) -> &str;
    fn invoke(&self, area: &RSyntaxTextArea);
    /// Content of a file for [`save`].
    fn to_xml(&self) -> Option<String> {
        None
    }
}

/// Inserts a text and moves the caret into the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticCodeTemplate {
    pub id: String,
    pub before_caret: String,
    pub after_caret: String,
}

impl StaticCodeTemplate {
    pub fn new(id: &str, before_caret: &str, after_caret: &str) -> StaticCodeTemplate {
        StaticCodeTemplate { id: id.into(), before_caret: before_caret.into(), after_caret: after_caret.into() }
    }

    /// Reads a file that was written with [`save`] or by RSyntaxTextArea.
    pub fn from_xml(text: &str) -> Result<StaticCodeTemplate, String> {
        let doc = xml::parse(text)?;
        let object = doc.descendants().find(|n| n.has_tag_name("object") && n.attribute("class").is_some_and(|c| c.ends_with(".StaticCodeTemplate"))).ok_or("not a template")?;
        let property = |name: &str| -> String {
            let e = object.children().find(|n| n.attribute("property") == Some(name));
            e.map_or(String::new(), |e| {
                let text = |n: roxmltree::Node| match n.attribute("code") {
                    // char that is not allowed in XML files
                    Some(c) => c.strip_prefix('#').and_then(|c| u32::from_str_radix(c, 16).ok()).and_then(char::from_u32).map(String::from),
                    None => n.text().filter(|_| n.is_text()).map(Into::into),
                };
                e.descendants().filter(|n| n.has_tag_name("string")).flat_map(|n| n.children()).filter_map(text).collect()
            })
        };
        let id = property("ID");
        if id.is_empty() {
            return Err("template without ID".into());
        }
        Ok(StaticCodeTemplate { id, before_caret: property("beforeCaretText"), after_caret: property("afterCaretText") })
    }
}

impl CodeTemplate for StaticCodeTemplate {
    fn id(&self) -> &str {
        &self.id
    }
    fn invoke(&self, area: &RSyntaxTextArea) {
        let text = area.line_text(area.caret_line_number());
        // other lines are indented like the current one
        let indent: String = text.iter().take_while(|c| matches!(c, ' ' | '\t')).collect();
        let indented = |s: &str| s.replace('\n', &format!("\n{indent}"));
        let start = area.selection_start() - self.id.chars().count();
        let before = indented(&self.before_caret);
        area.replace_range(&format!("{before}{}", indented(&self.after_caret)), start..area.selection_end());
        area.set_caret_position(start + before.chars().count());
    }
    fn to_xml(&self) -> Option<String> {
        let property = |name: &str, value: &str| format!("  <void property=\"{name}\">\n   <string>{}</string>\n  </void>\n", xml::escape(value));
        Some(format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<java class=\"java.beans.XMLDecoder\">\n <object class=\"org.fife.ui.rsyntaxtextarea.templates.StaticCodeTemplate\">\n{}{}{} </object>\n</java>\n",
            property("ID", &self.id),
            property("afterCaretText", &self.after_caret),
            property("beforeCaretText", &self.before_caret)
        ))
    }
}

thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    /// sorted by ID
    static TEMPLATES: RefCell<Vec<Rc<dyn CodeTemplate>>> = const { RefCell::new(Vec::new()) };
}

pub fn are_enabled() -> bool {
    ENABLED.get()
}
/// Enables templates in all text areas. They are inserted with Ctrl+Shift+Space.
pub fn set_enabled(enabled: bool) {
    ENABLED.set(enabled);
}
/// Adds a template. Another one with the same ID is replaced.
pub fn add(template: Rc<dyn CodeTemplate>) {
    remove(template.id());
    TEMPLATES.with_borrow_mut(|t| {
        let i = t.partition_point(|o| o.id() < template.id());
        t.insert(i, template);
    });
}
/// Removes a template. Returns `false` if it does not exist.
pub fn remove(id: &str) -> bool {
    TEMPLATES.with_borrow_mut(|t| {
        let len = t.len();
        t.retain(|o| o.id() != id);
        t.len() < len
    })
}
pub fn replace_all(templates: Vec<Rc<dyn CodeTemplate>>) {
    TEMPLATES.with_borrow_mut(|t| t.clear());
    templates.into_iter().for_each(add);
}
/// All templates, sorted by ID.
pub fn all() -> Vec<Rc<dyn CodeTemplate>> {
    TEMPLATES.with_borrow(|t| t.clone())
}
/// The template for the word before the caret if templates are enabled.
pub fn find(area: &RSyntaxTextArea) -> Option<Rc<dyn CodeTemplate>> {
    if !are_enabled() {
        return None;
    }
    let text = area.line_text(area.line_of_offset(area.selection_start()));
    let end = area.selection_start() - area.line_range(area.line_of_offset(area.selection_start())).start;
    let start = end - text[..end].iter().rev().take_while(|c| c.is_alphanumeric() || **c == '_').count();
    let id: String = text[start..end].iter().collect();
    TEMPLATES.with_borrow(|t| t.iter().find(|t| t.id() == id).cloned())
}

/// Loads all files `*.xml` in a directory. Returns their number. Files that are not templates are ignored.
pub fn load(directory: &Path) -> io::Result<usize> {
    let mut count = 0;
    for e in fs::read_dir(directory)? {
        let path = e?.path();
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("xml")) {
            match StaticCodeTemplate::from_xml(&fs::read_to_string(&path)?) {
                Ok(t) => {
                    add(Rc::new(t));
                    count += 1;
                }
                Err(e) => flatlaf::util::logging::config(&format!("RSyntaxTextArea: Invalid template '{}': {e}", path.display())),
            }
        }
    }
    Ok(count)
}
/// Writes all templates to files `<ID>.xml`. Files of other templates in the directory are removed.
pub fn save(directory: &Path) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    let mut names = Vec::new();
    for t in all() {
        if let Some(text) = t.to_xml() {
            let name = format!("{}.xml", t.id());
            fs::write(directory.join(&name), text)?;
            names.push(name);
        }
    }
    for e in fs::read_dir(directory)? {
        let path = e?.path();
        let known = path.file_name().is_some_and(|n| names.iter().any(|k| n == k.as_str()));
        if !known && path.extension().is_some_and(|e| e == "xml") && fs::read_to_string(&path).is_ok_and(|s| StaticCodeTemplate::from_xml(&s).is_ok()) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}
