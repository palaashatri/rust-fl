//! File choosers (`JFileChooser`).

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use super::layout::{BorderLayout, CENTER};
use super::window;
use crate::defaults::ui_manager;
use crate::icons::Icon;
use crate::ui::component::{Component, Kind};
use crate::ui::flat::file_chooser as ui;

/// What the user can choose (`JFileChooser.setFileSelectionMode()`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileSelectionMode {
    #[default]
    FilesOnly,
    DirectoriesOnly,
    FilesAndDirectories,
}

/// `JFileChooser.setDialogType()`
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileDialogType {
    #[default]
    Open,
    Save,
    Custom,
}

type FileAccept = Rc<dyn Fn(&Path) -> bool>;

/// Selects the files that are shown (`FileFilter`).
#[derive(Clone)]
pub struct FileFilter {
    pub description: String,
    /// Is not invoked for directories.
    pub accept: FileAccept,
}

impl FileFilter {
    pub fn new(description: &str, accept: impl Fn(&Path) -> bool + 'static) -> FileFilter {
        FileFilter { description: description.to_string(), accept: Rc::new(accept) }
    }
    /// Accepts files with the given extensions (`FileNameExtensionFilter`).
    pub fn extensions(description: &str, extensions: &[&str]) -> FileFilter {
        let ext: Vec<String> = extensions.iter().map(|e| e.to_lowercase()).collect();
        FileFilter::new(description, move |p| p.extension().is_some_and(|e| ext.contains(&e.to_string_lossy().to_lowercase())))
    }
    /// Accepts all files (`JFileChooser.getAcceptAllFileFilter()`).
    pub fn all() -> FileFilter {
        FileFilter::new(&text("FileChooser.acceptAllFileFilterText"), |_| true)
    }
    /// Accepts files whose names match a pattern with the wildcards `*`, `?` and `[...]`.
    pub fn glob(pattern: &str) -> FileFilter {
        let p: Vec<char> = pattern.chars().collect();
        FileFilter::new(pattern, move |f| glob_match(&p, &f.file_name().map(|n| n.to_string_lossy().chars().collect::<Vec<_>>()).unwrap_or_default()))
    }
}

fn glob_match(p: &[char], s: &[char]) -> bool {
    match p.first() {
        None => s.is_empty(),
        Some('*') => (0..=s.len()).any(|i| glob_match(&p[1..], &s[i..])),
        Some('?') => !s.is_empty() && glob_match(&p[1..], &s[1..]),
        Some('[') if p.contains(&']') => {
            let end = p.iter().position(|c| *c == ']').unwrap();
            let Some(c) = s.first() else { return false };
            let (negate, set) = if matches!(p.get(1), Some('!' | '^')) { (true, &p[2..end]) } else { (false, &p[1..end]) };
            let mut i = 0;
            let mut found = false;
            while i < set.len() {
                if i + 2 < set.len() && set[i + 1] == '-' {
                    found |= (set[i]..=set[i + 2]).contains(c);
                    i += 3;
                } else {
                    found |= set[i] == *c;
                    i += 1;
                }
            }
            found != negate && glob_match(&p[end + 1..], &s[1..])
        }
        Some(c) => s.first() == Some(c) && glob_match(&p[1..], &s[1..]),
    }
}

/// A file or directory shown in the file chooser.
#[derive(Clone, Debug)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// Customizes names and icons of files (`FileView`).
#[derive(Clone, Default)]
#[allow(clippy::type_complexity)]
pub struct FileView {
    pub name: Option<Rc<dyn Fn(&Path) -> Option<String>>>,
    pub icon: Option<Rc<dyn Fn(&Path) -> Option<Rc<dyn Icon>>>>,
}

/// Customizes the shortcuts at the leading side of the file chooser
/// (UI defaults `FileChooser.shortcuts.filesFunction`, `displayNameFunction` and `iconFunction`).
#[derive(Clone, Default)]
#[allow(clippy::type_complexity)]
pub struct Shortcuts {
    /// Gets the default shortcuts of the platform and returns the shortcuts to use.
    pub files: Option<Rc<dyn Fn(Vec<PathBuf>) -> Vec<PathBuf>>>,
    pub display_name: Option<Rc<dyn Fn(&Path) -> Option<String>>>,
    pub icon: Option<Rc<dyn Fn(&Path) -> Option<Rc<dyn Icon>>>>,
}

thread_local! {
    static SHORTCUTS: RefCell<Shortcuts> = RefCell::default();
}

/// Sets the shortcuts of file choosers that are created later.
pub fn set_shortcuts(s: Shortcuts) {
    SHORTCUTS.with(|x| *x.borrow_mut() = s);
}
pub fn shortcuts() -> Shortcuts {
    SHORTCUTS.with(|x| x.borrow().clone())
}
/// Default shortcuts of the platform (`FileSystemView.getChooserShortcutPanelFiles()`).
pub fn default_shortcut_files() -> Vec<PathBuf> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let mut v: Vec<PathBuf> = Vec::new();
    if let Some(h) = home_directory() {
        v.extend(["Desktop", "Documents", "Downloads"].iter().map(|n| h.join(n)).filter(|p| p.is_dir()));
        v.push(h);
    }
    v.extend(roots());
    v
}

pub(crate) struct ChooserModel {
    pub dir: RefCell<PathBuf>,
    pub entries: RefCell<Rc<Vec<FileEntry>>>,
    pub selected: RefCell<Vec<PathBuf>>,
    pub dialog_type: Cell<FileDialogType>,
    pub mode: Cell<FileSelectionMode>,
    pub multi: Cell<bool>,
    pub hidden_files: Cell<bool>,
    pub drag: Cell<bool>,
    pub filters: RefCell<Vec<FileFilter>>,
    pub accept_all: Cell<bool>,
    pub filter: RefCell<Option<FileFilter>>,
    pub approve_text: RefCell<Option<String>>,
    pub approve_mnemonic: Cell<Option<char>>,
    pub title: RefCell<Option<String>>,
    pub control_buttons: Cell<bool>,
    pub accessory: Cell<Option<Component>>,
    pub file_view: RefCell<FileView>,
    pub details: Cell<bool>,
    /// `true` if approved, `false` if canceled
    #[allow(clippy::type_complexity)]
    listeners: RefCell<Vec<Rc<dyn Fn(Component, bool)>>>,
    /// Decides whether the selection is approved.
    #[allow(clippy::type_complexity)]
    approve_filter: RefCell<Option<Rc<dyn Fn(Component) -> bool>>>,
}

pub(crate) fn init(c: Component) {
    c.set_model(Rc::new(ChooserModel {
        dir: RefCell::new(home_directory().unwrap_or_else(|| PathBuf::from("/"))),
        entries: RefCell::default(),
        selected: RefCell::default(),
        dialog_type: Cell::default(),
        mode: Cell::default(),
        multi: Cell::new(false),
        hidden_files: Cell::new(false),
        drag: Cell::new(false),
        filters: RefCell::default(),
        accept_all: Cell::new(true),
        filter: RefCell::new(None),
        approve_text: RefCell::new(None),
        approve_mnemonic: Cell::new(None),
        title: RefCell::new(None),
        control_buttons: Cell::new(true),
        accessory: Cell::new(None),
        file_view: RefCell::default(),
        details: Cell::new(false),
        listeners: RefCell::default(),
        approve_filter: RefCell::default(),
    }));
    rescan_model(c);
}

pub(crate) fn model(c: Component) -> Rc<ChooserModel> {
    c.model::<ChooserModel>().expect("file chooser")
}

/// Localized text.
pub(crate) fn text(key: &str) -> String {
    ui_manager::get_string(key).unwrap_or_default()
}

//---- file system ----

pub fn home_directory() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).filter(|p| p.is_absolute())
}

/// Roots of the file system.
pub fn roots() -> Vec<PathBuf> {
    if cfg!(windows) {
        ('A'..='Z').map(|c| PathBuf::from(format!("{c}:\\"))).filter(|p| p.is_dir()).collect()
    } else {
        vec![PathBuf::from("/")]
    }
}

#[cfg(windows)]
fn is_hidden(e: &std::fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 2;
    e.metadata().is_ok_and(|m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0)
}
#[cfg(not(windows))]
fn is_hidden(e: &std::fs::DirEntry) -> bool {
    e.file_name().to_string_lossy().starts_with('.')
}

fn compare_names(a: &str, b: &str) -> Ordering {
    a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b))
}

/// Reads the files of the current directory.
fn rescan_model(c: Component) {
    let m = model(c);
    let filter = m.filter.borrow().clone();
    let mut v: Vec<FileEntry> = Vec::new();
    for e in std::fs::read_dir(&*m.dir.borrow()).into_iter().flatten().flatten() {
        if !m.hidden_files.get() && is_hidden(&e) {
            continue;
        }
        let path = e.path();
        // follows symbolic links
        let md = std::fs::metadata(&path).ok();
        let is_dir = md.as_ref().is_some_and(|m| m.is_dir());
        if !is_dir && (m.mode.get() == FileSelectionMode::DirectoriesOnly || filter.as_ref().is_some_and(|f| !(f.accept)(&path))) {
            continue;
        }
        v.push(FileEntry { name: display_name(c, &path), path, is_dir, size: md.as_ref().map_or(0, |m| m.len()), modified: md.and_then(|m| m.modified().ok()) });
    }
    v.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| compare_names(&a.name, &b.name)));
    *m.entries.borrow_mut() = Rc::new(v);
}

/// Name of a file shown to the user (`JFileChooser.getName()`).
pub fn display_name(c: Component, p: &Path) -> String {
    let f = model(c).file_view.borrow().name.clone();
    f.and_then(|f| f(p)).unwrap_or_else(|| p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned())
}

/// Icon of a file (`JFileChooser.getIcon()`).
pub fn file_icon(c: Component, p: &Path, is_dir: bool) -> Option<Rc<dyn Icon>> {
    let f = model(c).file_view.borrow().icon.clone();
    f.and_then(|f| f(p)).or_else(|| default_file_icon(p, is_dir))
}
/// `BasicFileView.getIcon()`
pub fn default_file_icon(p: &Path, is_dir: bool) -> Option<Rc<dyn Icon>> {
    ui_manager::get_icon(match is_dir {
        true if cfg!(windows) && p.parent().is_none() => "FileView.hardDriveIcon",
        true => "FileView.directoryIcon",
        false => "FileView.fileIcon",
    })
}

impl Component {
    /// Creates a file chooser that shows a directory; `None` for the home directory.
    pub fn file_chooser(directory: Option<&Path>) -> Component {
        let c = Component::new(Kind::FileChooser);
        if let Some(d) = directory {
            c.set_current_directory(d);
        }
        c
    }
    pub fn current_directory(self) -> PathBuf {
        model(self).dir.borrow().clone()
    }
    pub fn set_current_directory(self, d: &Path) {
        let mut d = std::path::absolute(d).unwrap_or_else(|_| d.to_path_buf());
        // use existing parent directory
        while !d.is_dir() {
            if !d.pop() {
                return;
            }
        }
        let m = model(self);
        if *m.dir.borrow() == d {
            return;
        }
        *m.dir.borrow_mut() = d;
        rescan_model(self);
        ui::directory_changed(self);
        self.fire(crate::ui::component::ListenerKind::Change);
    }
    pub fn change_to_parent_directory(self) {
        if let Some(p) = self.current_directory().parent() {
            self.set_current_directory(p);
        }
    }
    /// Reads the current directory again.
    pub fn rescan_current_directory(self) {
        rescan_model(self);
        ui::files_changed(self);
    }
    /// Files of the current directory.
    pub fn file_entries(self) -> Rc<Vec<FileEntry>> {
        model(self).entries.borrow().clone()
    }
    pub fn selected_file(self) -> Option<PathBuf> {
        model(self).selected.borrow().first().cloned()
    }
    pub fn selected_files(self) -> Vec<PathBuf> {
        model(self).selected.borrow().clone()
    }
    pub fn set_selected_file(self, f: Option<&Path>) {
        self.set_selected_files(f.map(|f| vec![f.to_path_buf()]).unwrap_or_default());
    }
    pub fn set_selected_files(self, files: Vec<PathBuf>) {
        let m = model(self);
        let dir = self.current_directory();
        let files: Vec<PathBuf> = files.into_iter().map(|f| if f.is_absolute() { f } else { dir.join(f) }).collect();
        if let Some(d) = files.first().and_then(|f| f.parent()).filter(|d| **d != dir) {
            self.set_current_directory(d);
        }
        *m.selected.borrow_mut() = files;
        ui::selection_changed(self);
        self.fire(crate::ui::component::ListenerKind::Selection);
    }
    /// Changes the selection without updating the delegate.
    pub(crate) fn set_selected_files_from_ui(self, files: Vec<PathBuf>) {
        let m = model(self);
        if *m.selected.borrow() != files {
            *m.selected.borrow_mut() = files;
            self.fire(crate::ui::component::ListenerKind::Selection);
        }
    }

    pub fn file_dialog_type(self) -> FileDialogType {
        model(self).dialog_type.get()
    }
    pub fn set_file_dialog_type(self, t: FileDialogType) {
        model(self).dialog_type.set(t);
        ui::texts_changed(self);
    }
    pub fn file_selection_mode(self) -> FileSelectionMode {
        model(self).mode.get()
    }
    pub fn set_file_selection_mode(self, mode: FileSelectionMode) {
        model(self).mode.set(mode);
        rescan_model(self);
        ui::rebuild(self);
    }
    pub fn is_multi_file_selection(self) -> bool {
        model(self).multi.get()
    }
    pub fn set_multi_file_selection(self, v: bool) {
        model(self).multi.set(v);
        ui::rebuild(self);
    }
    pub fn is_show_hidden_files(self) -> bool {
        model(self).hidden_files.get()
    }
    pub fn set_show_hidden_files(self, v: bool) {
        model(self).hidden_files.set(v);
        self.rescan_current_directory();
    }
    pub fn is_file_drag_enabled(self) -> bool {
        model(self).drag.get()
    }
    /// Whether files can be dragged from the file chooser to other components.
    /// The transferred object is a `Vec<PathBuf>`; the text contains one path per line.
    pub fn set_file_drag_enabled(self, v: bool) {
        model(self).drag.set(v);
        ui::rebuild(self);
    }
    /// Text of the approve button; `None` for the default text.
    pub fn set_approve_button_text(self, t: Option<&str>) {
        *model(self).approve_text.borrow_mut() = t.map(str::to_string);
        ui::texts_changed(self);
    }
    /// Mnemonic of the approve button (e.g. `'O'`).
    pub fn set_approve_button_mnemonic(self, ch: Option<char>) {
        model(self).approve_mnemonic.set(ch);
        ui::texts_changed(self);
    }
    pub fn set_file_dialog_title(self, t: Option<&str>) {
        *model(self).title.borrow_mut() = t.map(str::to_string);
    }
    /// Title of dialogs that show the file chooser.
    pub fn file_dialog_title(self) -> String {
        let m = model(self);
        let t = m.title.borrow().clone();
        t.unwrap_or_else(|| match m.dialog_type.get() {
            FileDialogType::Open => text("FileChooser.openDialogTitleText"),
            FileDialogType::Save => text("FileChooser.saveDialogTitleText"),
            FileDialogType::Custom => m.approve_text.borrow().clone().unwrap_or_default(),
        })
    }
    pub fn is_control_buttons_shown(self) -> bool {
        model(self).control_buttons.get()
    }
    /// Whether the buttons to approve and cancel are shown.
    pub fn set_control_buttons_shown(self, v: bool) {
        model(self).control_buttons.set(v);
        ui::rebuild(self);
    }
    /// Component shown at the trailing side (e.g. a preview).
    pub fn set_accessory(self, a: Option<Component>) {
        model(self).accessory.set(a);
        ui::rebuild(self);
    }
    pub fn set_file_view(self, v: FileView) {
        *model(self).file_view.borrow_mut() = v;
        self.rescan_current_directory();
    }
    /// All filters the user can choose.
    pub fn choosable_file_filters(self) -> Vec<FileFilter> {
        let m = model(self);
        let mut v = Vec::new();
        if m.accept_all.get() {
            v.push(FileFilter::all());
        }
        v.extend(m.filters.borrow().iter().cloned());
        v
    }
    /// Adds a filter to the choosable filters and selects it, if it is the first one.
    pub fn add_choosable_file_filter(self, f: FileFilter) {
        let m = model(self);
        m.filters.borrow_mut().push(f.clone());
        if m.filter.borrow().is_none() {
            *m.filter.borrow_mut() = Some(f);
        }
        rescan_model(self);
        ui::rebuild(self);
    }
    /// Removes the filters with a description from the choosable filters.
    pub fn remove_choosable_file_filter(self, description: &str) {
        let m = model(self);
        m.filters.borrow_mut().retain(|f| f.description != description);
        if m.filter.borrow().as_ref().is_some_and(|f| f.description == description) {
            *m.filter.borrow_mut() = self.choosable_file_filters().into_iter().next();
        }
        rescan_model(self);
        ui::rebuild(self);
    }
    pub fn is_accept_all_file_filter_used(self) -> bool {
        model(self).accept_all.get()
    }
    /// Whether the filter "All Files" is available.
    pub fn set_accept_all_file_filter_used(self, v: bool) {
        model(self).accept_all.set(v);
        ui::rebuild(self);
    }
    /// Sets the current filter; `None` shows all files.
    pub fn set_file_filter(self, f: Option<FileFilter>) {
        *model(self).filter.borrow_mut() = f;
        rescan_model(self);
        ui::filter_changed(self);
        ui::files_changed(self);
    }
    pub fn file_filter(self) -> Option<FileFilter> {
        model(self).filter.borrow().clone()
    }
    /// Whether files are shown in a table with size and date.
    pub fn is_details_view(self) -> bool {
        model(self).details.get()
    }
    pub fn set_details_view(self, v: bool) {
        if model(self).details.replace(v) != v {
            ui::view_type_changed(self);
        }
    }

    /// The user has chosen files (`JFileChooser.approveSelection()`).
    pub fn approve_file_selection(self) {
        let filter = model(self).approve_filter.borrow().clone();
        if filter.is_none_or(|f| f(self)) {
            self.fire_file_chooser(true);
        }
    }
    /// Sets a function that is invoked if the user approves the selection (replacement for overriding
    /// `JFileChooser.approveSelection()`). If it returns `false`, the file chooser stays open.
    pub fn set_approve_filter(self, f: Option<Rc<dyn Fn(Component) -> bool>>) {
        *model(self).approve_filter.borrow_mut() = f;
    }
    pub fn cancel_file_selection(self) {
        self.fire_file_chooser(false);
    }
    fn fire_file_chooser(self, approved: bool) {
        let l = model(self).listeners.borrow().clone();
        for l in l {
            if self.is_alive() {
                l(self, approved);
            }
        }
    }
    /// Invoked with `true` if the user has chosen files, or with `false` if canceled.
    pub fn on_file_chooser_closed(self, f: impl Fn(Component, bool) + 'static) {
        model(self).listeners.borrow_mut().push(Rc::new(f));
    }

    /// Shows the file chooser in a modal dialog. The function returns immediately; `on_close`
    /// is invoked when the dialog is closed, with `true` if the user has chosen files.
    /// The file chooser may be used again for another dialog.
    pub fn show_file_dialog(self, parent: Option<Component>, on_close: impl FnOnce(Component, bool) + 'static) -> Component {
        let d = window::dialog(parent.and_then(|p| p.window()), &self.file_dialog_title(), true);
        let content = window::content_pane(d);
        content.set_layout(Some(BorderLayout::new(0, 0)));
        content.add_with(self, CENTER);
        window::set_dialog_decoration_style(d, window::decoration::FILE_CHOOSER_DIALOG);
        d.set_left_to_right(self.is_left_to_right());
        self.rescan_current_directory();
        window::pack(d);
        window::set_location_relative_to(d, parent);
        let result = Rc::new(Cell::new(false));
        let r = result.clone();
        self.on_file_chooser_closed(move |_, approved| {
            if d.is_alive() && d.is_visible() {
                r.set(approved);
                window::close(d);
            }
        });
        let f = RefCell::new(Some(Box::new(on_close)));
        window::on_closed(d, move |d| {
            if let Some(f) = f.take() {
                if let Some(p) = self.parent() {
                    p.remove(self);
                }
                d.dispose();
                f(self, result.get());
            }
        });
        window::show(d);
        ui::dialog_shown(self);
        d
    }
    /// `JFileChooser.showOpenDialog()`
    pub fn show_open_dialog(self, parent: Option<Component>, on_close: impl FnOnce(Component, bool) + 'static) -> Component {
        self.set_file_dialog_type(FileDialogType::Open);
        self.show_file_dialog(parent, on_close)
    }
    /// `JFileChooser.showSaveDialog()`
    pub fn show_save_dialog(self, parent: Option<Component>, on_close: impl FnOnce(Component, bool) + 'static) -> Component {
        self.set_file_dialog_type(FileDialogType::Save);
        self.show_file_dialog(parent, on_close)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob() {
        let m = |p: &str, s: &str| (FileFilter::glob(p).accept)(Path::new(s));
        assert!(m("*.txt", "/x/a.txt"));
        assert!(!m("*.txt", "/x/a.png"));
        assert!(m("a?c*", "abcd"));
        assert!(m("[a-c]x", "bx"));
        assert!(!m("[!a-c]x", "bx"));
    }
}
