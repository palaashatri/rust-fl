//! A text area for files (`TextEditorPane` and `FileLocation`).

use std::cell::{Cell, RefCell};
use std::io;
use std::ops::Deref;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::SystemTime;

use flatlaf::{Component, Value};

use crate::text_area::RSyntaxTextArea;
use crate::unicode;

pub const FULL_PATH_PROPERTY: &str = "TextEditorPane.fileFullPath";
pub const DIRTY_PROPERTY: &str = "TextEditorPane.dirty";
pub const READ_ONLY_PROPERTY: &str = "TextEditorPane.readOnly";
pub const ENCODING_PROPERTY: &str = "TextEditorPane.encoding";
const DEFAULT_FILE_NAME: &str = "Untitled.txt";

/// Where a file is stored. Implement this trait for files on servers.
pub trait FileLocation {
    fn full_path(&self) -> String;
    fn file_name(&self) -> String;
    fn read(&self) -> io::Result<Vec<u8>>;
    fn write(&self, bytes: &[u8]) -> io::Result<()>;
    /// Time of the last change if known.
    fn last_modified(&self) -> Option<SystemTime> {
        None
    }
    fn is_local(&self) -> bool {
        false
    }
    fn is_local_and_exists(&self) -> bool {
        false
    }
    fn is_writable(&self) -> bool {
        true
    }
}

/// A file on this computer.
#[derive(Clone, Debug)]
pub struct LocalFile(PathBuf);

impl LocalFile {
    pub fn new(path: impl Into<PathBuf>) -> LocalFile {
        let path = path.into();
        LocalFile(path.canonicalize().or_else(|_| std::path::absolute(&path)).unwrap_or(path))
    }
}
impl FileLocation for LocalFile {
    fn full_path(&self) -> String {
        self.0.to_string_lossy().into()
    }
    fn file_name(&self) -> String {
        self.0.file_name().unwrap_or_default().to_string_lossy().into()
    }
    fn read(&self) -> io::Result<Vec<u8>> {
        std::fs::read(&self.0)
    }
    fn write(&self, bytes: &[u8]) -> io::Result<()> {
        std::fs::write(&self.0, bytes)
    }
    fn last_modified(&self) -> Option<SystemTime> {
        self.0.metadata().and_then(|m| m.modified()).ok()
    }
    fn is_local(&self) -> bool {
        true
    }
    fn is_local_and_exists(&self) -> bool {
        self.0.exists()
    }
    fn is_writable(&self) -> bool {
        self.0.metadata().is_ok_and(|m| !m.permissions().readonly())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineSeparator {
    Lf,
    CrLf,
    Cr,
}

impl LineSeparator {
    pub fn system() -> LineSeparator {
        if cfg!(windows) { LineSeparator::CrLf } else { LineSeparator::Lf }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            LineSeparator::Lf => "\n",
            LineSeparator::CrLf => "\r\n",
            LineSeparator::Cr => "\r",
        }
    }
    /// The first line separator of a text.
    pub fn of(text: &str) -> Option<LineSeparator> {
        let i = text.find(['\r', '\n'])?;
        Some(match &text[i..] {
            t if t.starts_with("\r\n") => LineSeparator::CrLf,
            t if t.starts_with('\r') => LineSeparator::Cr,
            _ => LineSeparator::Lf,
        })
    }
}

struct Data {
    location: RefCell<Rc<dyn FileLocation>>,
    encoding: RefCell<String>,
    line_separator: Cell<LineSeparator>,
    read_only: Cell<bool>,
    dirty: Cell<bool>,
    writing_utf8_mark: Cell<bool>,
    last_save_or_load_time: Cell<Option<SystemTime>>,
    loading: Cell<bool>,
}

/// A text area for a file. It knows the file, its encoding, and whether the text was changed since it was saved.
#[derive(Clone)]
pub struct TextEditorPane {
    area: RSyntaxTextArea,
    data: Rc<Data>,
}

impl Deref for TextEditorPane {
    type Target = RSyntaxTextArea;
    fn deref(&self) -> &RSyntaxTextArea {
        &self.area
    }
}

const DATA_KEY: &str = "__TextEditorPane";

impl TextEditorPane {
    /// An empty pane for a new file.
    pub fn new(rows: i32, columns: i32) -> TextEditorPane {
        let area = RSyntaxTextArea::new("", rows, columns);
        let data = Rc::new(Data {
            location: RefCell::new(Rc::new(LocalFile::new(DEFAULT_FILE_NAME))),
            encoding: RefCell::new("UTF-8".into()),
            line_separator: Cell::new(LineSeparator::system()),
            read_only: Cell::default(),
            dirty: Cell::default(),
            writing_utf8_mark: Cell::default(),
            last_save_or_load_time: Cell::default(),
            loading: Cell::default(),
        });
        let c = area.component();
        c.put_client_property(DATA_KEY, Value::Object(data.clone()));
        c.on_text_change(|c| {
            if let Some(p) = TextEditorPane::of(c).filter(|p| !p.data.loading.get()) {
                p.set_dirty(true);
            }
        });
        TextEditorPane { area, data }
    }
    /// The handle for a component that was created by this type.
    pub fn of(c: Component) -> Option<TextEditorPane> {
        let Value::Object(o) = c.client_property(DATA_KEY) else { return None };
        Some(TextEditorPane { area: RSyntaxTextArea::of(c)?, data: o.downcast().ok()? })
    }

    pub fn location(&self) -> Rc<dyn FileLocation> {
        self.data.location.borrow().clone()
    }
    pub fn file_full_path(&self) -> String {
        self.location().full_path()
    }
    pub fn file_name(&self) -> String {
        self.location().file_name()
    }
    pub fn encoding(&self) -> String {
        self.data.encoding.borrow().clone()
    }
    /// Sets the encoding for saving the file.
    pub fn set_encoding(&self, encoding: &str) -> io::Result<()> {
        if !unicode::is_supported(encoding) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("unsupported encoding '{encoding}'")));
        }
        let old = self.data.encoding.replace(encoding.into());
        if old != encoding {
            self.fire_property_change(ENCODING_PROPERTY, &old.into(), &encoding.into());
            self.set_dirty(true);
        }
        Ok(())
    }
    /// Whether UTF-8 files are saved with a byte order mark. By default, this is done if the loaded file had one.
    pub fn is_writing_utf8_mark(&self) -> bool {
        self.data.writing_utf8_mark.get()
    }
    pub fn set_writing_utf8_mark(&self, write: bool) {
        self.data.writing_utf8_mark.set(write);
    }
    /// The line separator of the file. In the text area, it is always `\n`.
    pub fn line_separator(&self) -> LineSeparator {
        self.data.line_separator.get()
    }
    pub fn set_line_separator(&self, separator: LineSeparator) {
        if self.data.line_separator.replace(separator) != separator {
            self.set_dirty(true);
        }
    }
    /// Whether the text was changed since it was loaded or saved.
    pub fn is_dirty(&self) -> bool {
        self.data.dirty.get()
    }
    pub fn set_dirty(&self, dirty: bool) {
        let old = self.data.dirty.replace(dirty);
        if old != dirty {
            self.fire_property_change(DIRTY_PROPERTY, &old.into(), &dirty.into());
        }
    }
    /// Whether the file can not be written. The text can be changed nevertheless.
    pub fn is_read_only(&self) -> bool {
        self.data.read_only.get()
    }
    pub fn set_read_only(&self, read_only: bool) {
        let old = self.data.read_only.replace(read_only);
        if old != read_only {
            self.fire_property_change(READ_ONLY_PROPERTY, &old.into(), &read_only.into());
        }
    }
    pub fn is_local(&self) -> bool {
        self.location().is_local()
    }
    pub fn is_local_and_exists(&self) -> bool {
        self.location().is_local_and_exists()
    }
    /// Time of the last change of the file when it was loaded or saved.
    pub fn last_save_or_load_time(&self) -> Option<SystemTime> {
        self.data.last_save_or_load_time.get()
    }
    /// Whether another program has changed the file.
    pub fn is_modified_outside_editor(&self) -> bool {
        self.location().last_modified().is_some_and(|t| self.last_save_or_load_time().is_none_or(|old| t > old))
    }
    /// Uses the current time of the file to detect changes by other programs.
    pub fn sync_last_save_or_load_time(&self) {
        self.data.last_save_or_load_time.set(self.location().last_modified());
    }

    /// Loads a file. The text is empty if a local file does not exist.
    /// The default encoding is used for files without byte order mark; UTF-8 if it is `None`.
    pub fn load(&self, location: Rc<dyn FileLocation>, default_encoding: Option<&str>) -> io::Result<()> {
        let missing = location.is_local() && !location.is_local_and_exists();
        let bytes = if missing { Vec::new() } else { location.read()? };
        let (text, encoding) = unicode::decode(&bytes, default_encoding)?;
        self.show_text(&text);
        *self.data.encoding.borrow_mut() = encoding;
        self.data.writing_utf8_mark.set(bytes.starts_with(&[0xef, 0xbb, 0xbf]));
        self.set_caret_position(0);
        self.set_read_only(!missing && !location.is_writable());
        self.set_location(location);
        Ok(())
    }
    /// Loads the file again. This can not be undone.
    pub fn reload(&self) -> io::Result<()> {
        let (text, encoding) = unicode::decode(&self.location().read()?, Some(&self.encoding()))?;
        let dot = self.caret_position();
        self.show_text(&text);
        self.set_encoding(&encoding)?;
        self.set_caret_position(dot.min(self.doc().len()));
        self.set_dirty(false);
        self.sync_last_save_or_load_time();
        Ok(())
    }
    fn show_text(&self, text: &str) {
        self.data.line_separator.set(LineSeparator::of(text).unwrap_or(LineSeparator::system()));
        self.data.loading.set(true);
        self.set_text(&text.replace("\r\n", "\n").replace('\r', "\n"));
        self.data.loading.set(false);
        self.doc().discard_all_edits();
    }
    fn set_location(&self, location: Rc<dyn FileLocation>) {
        let old = self.file_full_path();
        *self.data.location.borrow_mut() = location;
        self.set_dirty(false);
        self.sync_last_save_or_load_time();
        self.fire_property_change(FULL_PATH_PROPERTY, &old.into(), &self.file_full_path().into());
    }
    pub fn save(&self) -> io::Result<()> {
        self.write_to(&*self.location())?;
        self.set_dirty(false);
        self.sync_last_save_or_load_time();
        Ok(())
    }
    /// Saves the text to another file, which is used from now on.
    pub fn save_as(&self, location: Rc<dyn FileLocation>) -> io::Result<()> {
        self.write_to(&*location)?;
        self.set_location(location);
        Ok(())
    }
    fn write_to(&self, location: &dyn FileLocation) -> io::Result<()> {
        let mut text = self.text();
        if self.line_separator() != LineSeparator::Lf {
            text = text.replace('\n', self.line_separator().as_str());
        }
        location.write(&unicode::encode(&text, &self.encoding(), self.is_writing_utf8_mark())?)
    }
}
