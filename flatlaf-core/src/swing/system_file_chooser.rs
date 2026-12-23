//! File chooser that uses the file dialogs of the operating system (port of `SystemFileChooser`).
//!
//! The dialogs are provided by the windowing crate (see [`set_provider`]). If they are not
//! available, or if disabled with the system property `flatlaf.useSystemFileChooser`, then the
//! file chooser of this library is used.
//!
//! Dialogs do not block: the functions return immediately and invoke a function when the
//! dialog was closed.
//!
//! ```no_run
//! use flatlaf::swing::system_file_chooser::{FileFilter, SystemFileChooser};
//!
//! let chooser = SystemFileChooser::new();
//! chooser.add_choosable_file_filter(FileFilter::extensions("Text Files", &["txt", "md"]));
//! chooser.show_open_dialog(None, |chooser, approved| {
//!     if approved {
//!         println!("{:?}", chooser.selected_file());
//!     }
//! });
//! ```
//!
//! # Differences to the file chooser of this library
//!
//! - "Open" dialogs do not allow choosing files that do not exist.
//! - "Save" dialogs always ask whether an existing file should be overwritten and
//!   do not support multi-selection.
//! - "Save" dialogs are not available for directories.
//! - Files and directories at the same time are only supported in "Open" dialogs on macOS.
//! - The filter "All Files" is the last filter by default, and the first added filter is selected.
//! - If no current directory is specified, then the last visited directory is used
//!   (see [`set_state_store`]).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub use super::file_chooser::{FileDialogType, FileSelectionMode};
use super::file_chooser::{self, text};
use super::option_pane::{self, Message};
use super::input;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::laf::{is_laf_dark, system_properties};
use crate::ui::component::Component;
use crate::util::geom::Dimension;
use crate::util::system_info;
use crate::util::ui_scale::{scale, unscale};

/// Selects the files that are shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileFilter {
    /// Files with one of the extensions (without dot).
    Extensions { description: String, extensions: Vec<String> },
    /// Files whose name matches one of the patterns (with wildcards `*` and `?`). Not supported on macOS,
    /// where the file chooser of this library is shown.
    Patterns { description: String, patterns: Vec<String> },
    /// All files.
    AcceptAll,
}

impl FileFilter {
    /// Panics if an extension is empty or contains `.` or `*`.
    pub fn extensions(description: &str, extensions: &[&str]) -> FileFilter {
        assert!(!extensions.is_empty(), "missing extensions");
        for e in extensions {
            assert!(!e.is_empty(), "extension is empty");
            assert!(!e.contains(['.', '*']), "extension must not contain '.' or '*'");
        }
        FileFilter::Extensions { description: description.to_string(), extensions: extensions.iter().map(|s| s.to_string()).collect() }
    }
    /// Panics if a pattern is empty.
    pub fn patterns(description: &str, patterns: &[&str]) -> FileFilter {
        assert!(!patterns.is_empty(), "missing patterns");
        assert!(patterns.iter().all(|p| !p.is_empty()), "pattern is empty");
        FileFilter::Patterns { description: description.to_string(), patterns: patterns.iter().map(|s| s.to_string()).collect() }
    }
    pub fn description(&self) -> String {
        match self {
            FileFilter::Extensions { description, .. } | FileFilter::Patterns { description, .. } => description.clone(),
            FileFilter::AcceptAll => text("FileChooser.acceptAllFileFilterText"),
        }
    }
    fn to_chooser_filter(&self) -> file_chooser::FileFilter {
        match self {
            FileFilter::Extensions { description, extensions } => {
                file_chooser::FileFilter::extensions(description, &extensions.iter().map(String::as_str).collect::<Vec<_>>())
            }
            FileFilter::Patterns { description, patterns } => {
                let accept: Vec<_> = patterns
                    .iter()
                    .map(|p| {
                        // "*.*" matches all files on Windows
                        let p = if system_info::is_windows() && p.ends_with("*.*") { &p[..p.len() - 2] } else { p };
                        // brackets have no special meaning
                        file_chooser::FileFilter::glob(&p.to_lowercase().replace('[', "[[]")).accept
                    })
                    .collect();
                file_chooser::FileFilter::new(description, move |f| {
                    let lower = f.file_name().map(|n| PathBuf::from(n.to_string_lossy().to_lowercase())).unwrap_or_default();
                    accept.iter().any(|a| a(&lower))
                })
            }
            FileFilter::AcceptAll => file_chooser::FileFilter::all(),
        }
    }
}

//---- state store ----

/// Stores the state of file choosers (e.g. in the preferences of the application).
pub trait StateStore {
    fn get(&self, key: &str) -> Option<String>;
    /// `None` removes the value.
    fn put(&self, key: &str, value: Option<&str>);
}

/// Key of the last visited directory.
pub const KEY_CURRENT_DIRECTORY: &str = "currentDirectory";
const KEY_LAST_WINDOW_SIZE: &str = "lastWindowSize";

#[derive(Default)]
struct InMemoryStateStore(RefCell<HashMap<String, String>>);

impl StateStore for InMemoryStateStore {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key).cloned()
    }
    fn put(&self, key: &str, value: Option<&str>) {
        match value {
            Some(v) => self.0.borrow_mut().insert(key.to_string(), v.to_string()),
            None => self.0.borrow_mut().remove(key),
        };
    }
}

//---- platform properties ----

/// Windows: Text displayed in front of the filename text field (string).
pub const WINDOWS_FILE_NAME_LABEL: &str = "windows.fileNameLabel";
/// Windows: Folder used if there is no recently used folder available (string).
/// Windows stores the recently used folder of each application, so this is probably used only once
/// when the application opens a file dialog for the first time.
pub const WINDOWS_DEFAULT_FOLDER: &str = "windows.defaultFolder";
/// Windows: Default extension to be added to the file name in the "Save" dialog (string).
pub const WINDOWS_DEFAULT_EXTENSION: &str = "windows.defaultExtension";
/// macOS: Text displayed at the top of dialogs (string).
pub const MAC_MESSAGE: &str = "mac.message";
/// macOS: Text displayed in front of the filter combo box (string).
pub const MAC_FILTER_FIELD_LABEL: &str = "mac.filterFieldLabel";
/// macOS: Text displayed in front of the filename text field in the "Save" dialog (string).
pub const MAC_NAME_FIELD_LABEL: &str = "mac.nameFieldLabel";
/// macOS: If `true`, displays file packages (e.g. applications) as directories and allows the user to
/// navigate into the file package.
pub const MAC_TREATS_FILE_PACKAGES_AS_DIRECTORIES: &str = "mac.treatsFilePackagesAsDirectories";
/// Windows: Low-level options to set (integer; see the constants `FOS_*` of the windowing crate).
pub const WINDOWS_OPTIONS_SET: &str = "windows.optionsSet";
/// Windows: Low-level options to clear (integer; see the constants `FOS_*` of the windowing crate).
pub const WINDOWS_OPTIONS_CLEAR: &str = "windows.optionsClear";
/// macOS: Low-level options to set (integer; see the constants `FC_*` of the windowing crate).
pub const MAC_OPTIONS_SET: &str = "mac.optionsSet";
/// macOS: Low-level options to clear (integer; see the constants `FC_*` of the windowing crate).
pub const MAC_OPTIONS_CLEAR: &str = "mac.optionsClear";
/// Linux: Low-level options to set (integer; see the constants `FC_*` of the windowing crate).
pub const LINUX_OPTIONS_SET: &str = "linux.optionsSet";
/// Linux: Low-level options to clear (integer; see the constants `FC_*` of the windowing crate).
pub const LINUX_OPTIONS_CLEAR: &str = "linux.optionsClear";

//---- provider ----

/// Preferred appearance of the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
    System,
}

/// Describes a dialog of the operating system.
#[derive(Clone, Debug)]
pub struct Request {
    pub owner: Option<Component>,
    pub dialog_type: FileDialogType,
    pub title: Option<String>,
    pub approve_button_text: Option<String>,
    pub approve_button_mnemonic: Option<char>,
    pub mode: FileSelectionMode,
    pub multi_selection: bool,
    pub show_hidden_files: bool,
    pub directory: Option<PathBuf>,
    /// Initial file name.
    pub file_name: Option<String>,
    /// Empty if all files should be shown.
    pub filters: Vec<FileFilter>,
    /// Index of the initial filter.
    pub filter_index: usize,
    pub appearance: Appearance,
    /// Initially selected file or directory.
    pub selected_file: Option<PathBuf>,
    /// See [`SystemFileChooser::put_platform_property`].
    pub platform_properties: HashMap<String, Value>,
    /// Checks the chosen files before the dialog is closed; `None` if not necessary.
    pub approver: Option<Approver>,
}

impl Request {
    /// Value of a platform property that is a string.
    pub fn platform_string(&self, key: &str) -> Option<String> {
        self.platform_properties.get(key).and_then(|v| v.as_str().map(str::to_string))
    }
    /// Value of a platform property that is an integer, without the bits in `blocked`.
    pub fn platform_options(&self, key: &str, blocked: i32) -> i32 {
        self.platform_properties.get(key).and_then(Value::as_int).unwrap_or(0) & !blocked
    }
}

/// Invokes the function set with [`SystemFileChooser::set_approve_callback`] while a dialog of the operating system is open.
#[derive(Clone)]
pub struct Approver(Rc<dyn Fn(&Response) -> Approval>);

impl std::fmt::Debug for Approver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Approver")
    }
}

impl Approver {
    /// Starts checking the files. Must be invoked on the UI thread.
    pub fn check(&self, r: &Response) -> Approval {
        (self.0)(r)
    }
}

/// Message to be shown in front of a dialog of the operating system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemMessage {
    /// See constants in [`option_pane`](super::option_pane).
    pub message_type: i32,
    pub primary_text: String,
    pub secondary_text: Option<String>,
    pub default_button: usize,
    /// Texts of buttons. `_` marks mnemonics; `__` is an underscore. If empty, an "OK" button should be shown.
    pub buttons: Vec<String>,
}

/// What a dialog of the operating system has to do next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApprovalStep {
    /// Show the message and pass the index of the pressed button to [`Approval::message_closed`].
    ShowMessage(SystemMessage),
    /// Close the dialog.
    Close,
    /// Keep the dialog open.
    KeepOpen,
}

type OnMessageClose = Box<dyn FnOnce(i32)>;
type Messages = Rc<RefCell<VecDeque<(SystemMessage, OnMessageClose)>>>;

/// State of checking files while a dialog of the operating system is open.
pub struct Approval {
    approved: Rc<Cell<bool>>,
    messages: Messages,
    shown: Option<OnMessageClose>,
}

impl Approval {
    pub fn next_step(&mut self) -> ApprovalStep {
        if let Some((m, on_close)) = self.messages.borrow_mut().pop_front() {
            self.shown = Some(on_close);
            ApprovalStep::ShowMessage(m)
        } else if self.approved.get() {
            ApprovalStep::Close
        } else {
            ApprovalStep::KeepOpen
        }
    }
    /// Invoked after a message was closed. `button` is the index of the pressed button or `-1`.
    pub fn message_closed(&mut self, button: i32) {
        if let Some(f) = self.shown.take() {
            f(button);
        }
    }
}

/// Result of a dialog of the operating system.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Response {
    /// Chosen files; empty if canceled.
    pub files: Vec<PathBuf>,
    /// Index of the chosen filter if known.
    pub filter_index: Option<usize>,
    /// Whether the files were already checked with [`Request::approver`].
    pub approved: bool,
    /// Whether the dialog could not be shown. In this case the file chooser of this library is shown.
    pub failed: bool,
}

/// Shows dialogs of the operating system.
pub trait SystemFileChooserProvider {
    /// Shows a dialog and invokes `on_close` on the UI thread. Returns `false` without
    /// invoking `on_close` if the dialog is not supported.
    fn show_dialog(&self, request: &Request, on_close: Rc<dyn Fn(Response)>) -> bool;
}

thread_local! {
    static PROVIDER: RefCell<Option<Rc<dyn SystemFileChooserProvider>>> = const { RefCell::new(None) };
    static STATE_STORE: RefCell<Rc<dyn StateStore>> = RefCell::new(Rc::new(InMemoryStateStore::default()));
}

/// Sets the provider for dialogs of the operating system.
pub fn set_provider(p: Option<Rc<dyn SystemFileChooserProvider>>) {
    PROVIDER.with(|x| *x.borrow_mut() = p);
}

/// Sets the store for the state of file choosers; `None` keeps the state in memory.
pub fn set_state_store(s: Option<Rc<dyn StateStore>>) {
    STATE_STORE.with(|x| *x.borrow_mut() = s.unwrap_or_else(|| Rc::new(InMemoryStateStore::default())));
}
pub fn state_store() -> Rc<dyn StateStore> {
    STATE_STORE.with(|x| x.borrow().clone())
}

//---- approve callback ----

/// Passed to the function set with [`SystemFileChooser::set_approve_callback`].
#[derive(Clone)]
pub struct ApproveContext(Context);

#[derive(Clone)]
enum Context {
    /// a component is used to show messages
    Component { parent: Option<Component>, title: String, approve: Rc<dyn Fn()> },
    /// messages are shown by the dialog of the operating system
    System { approved: Rc<Cell<bool>>, messages: Messages },
}

impl ApproveContext {
    /// Shows a message in front of the file dialog. `on_close` gets the index of the
    /// pressed button or `-1`. Texts of buttons may contain mnemonics (e.g. `"_Yes"`; use `__` for an underscore).
    ///
    /// Do not use other functions to show a message while a dialog of the operating system is open.
    pub fn show_message_dialog(&self, message_type: i32, primary_text: &str, secondary_text: Option<&str>, default_button: usize, buttons: &[&str], on_close: impl FnOnce(i32) + 'static) {
        match &self.0 {
            Context::Component { parent, title, .. } => {
                let message = secondary_text.map_or_else(|| primary_text.to_string(), |s| format!("{primary_text}\n\n{s}"));
                let mut buttons: Vec<Message> = buttons.iter().map(|b| Message::Text(b.replace("__", "\u{1}").replace('_', "").replace('\u{1}', "_"))).collect();
                if buttons.is_empty() {
                    buttons.push(Message::Text(text("OptionPane.okButtonText")));
                }
                let initial = default_button.min(buttons.len() - 1);
                option_pane::show_option_dialog(*parent, message.as_str(), title, message_type, buttons, Some(initial), on_close);
            }
            Context::System { messages, .. } => {
                let m = SystemMessage {
                    message_type,
                    primary_text: primary_text.to_string(),
                    secondary_text: secondary_text.map(str::to_string),
                    default_button,
                    buttons: buttons.iter().map(|b| b.to_string()).collect(),
                };
                messages.borrow_mut().push_back((m, Box::new(on_close)));
            }
        }
    }
    /// Closes the file dialog and approves the selection. Useful if the callback has shown
    /// a message and returned `false`. Must be invoked in `on_close` of the message.
    pub fn approve(&self) {
        match &self.0 {
            Context::Component { approve, .. } => approve(),
            Context::System { approved, .. } => approved.set(true),
        }
    }
}

type ApproveCallback = Rc<dyn Fn(&[PathBuf], &ApproveContext) -> bool>;

//---- SystemFileChooser ----

struct Data {
    dialog_type: Cell<FileDialogType>,
    title: RefCell<Option<String>>,
    approve_button_text: RefCell<Option<String>>,
    approve_button_mnemonic: Cell<Option<char>>,
    mode: Cell<FileSelectionMode>,
    multi_selection: Cell<bool>,
    show_hidden_files: Cell<bool>,
    directory: RefCell<Option<PathBuf>>,
    files: RefCell<Vec<PathBuf>>,
    filters: RefCell<Vec<FileFilter>>,
    filter: RefCell<Option<FileFilter>>,
    accept_all: Cell<bool>,
    keep_accept_all_at_end: Cell<bool>,
    approve_callback: RefCell<Option<ApproveCallback>>,
    state_store_id: RefCell<Option<String>>,
    platform_properties: RefCell<HashMap<String, Value>>,
}

/// File chooser that uses the file dialogs of the operating system. See [module](self) for details.
#[derive(Clone)]
pub struct SystemFileChooser(Rc<Data>);

impl Default for SystemFileChooser {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemFileChooser {
    pub fn new() -> SystemFileChooser {
        SystemFileChooser(Rc::new(Data {
            dialog_type: Cell::default(),
            title: RefCell::default(),
            approve_button_text: RefCell::default(),
            approve_button_mnemonic: Cell::new(None),
            mode: Cell::default(),
            multi_selection: Cell::new(false),
            show_hidden_files: Cell::new(false),
            directory: RefCell::default(),
            files: RefCell::default(),
            filters: RefCell::new(vec![FileFilter::AcceptAll]),
            filter: RefCell::new(Some(FileFilter::AcceptAll)),
            accept_all: Cell::new(true),
            keep_accept_all_at_end: Cell::new(true),
            approve_callback: RefCell::default(),
            state_store_id: RefCell::default(),
            platform_properties: RefCell::default(),
        }))
    }
    pub fn with_directory(directory: &Path) -> SystemFileChooser {
        let c = Self::new();
        c.set_current_directory(Some(directory));
        c
    }

    pub fn dialog_type(&self) -> FileDialogType {
        self.0.dialog_type.get()
    }
    /// Type of the dialog that is shown by [`show_dialog`](Self::show_dialog).
    pub fn set_dialog_type(&self, dialog_type: FileDialogType) {
        self.0.dialog_type.set(dialog_type);
    }
    pub fn dialog_title(&self) -> Option<String> {
        self.0.title.borrow().clone()
    }
    pub fn set_dialog_title(&self, title: Option<&str>) {
        *self.0.title.borrow_mut() = title.map(str::to_string);
    }
    pub fn approve_button_text(&self) -> Option<String> {
        self.0.approve_button_text.borrow().clone()
    }
    pub fn set_approve_button_text(&self, text: Option<&str>) {
        *self.0.approve_button_text.borrow_mut() = text.map(str::to_string);
    }
    pub fn approve_button_mnemonic(&self) -> Option<char> {
        self.0.approve_button_mnemonic.get()
    }
    /// Mnemonic of the approve button (e.g. `'O'`).
    pub fn set_approve_button_mnemonic(&self, ch: Option<char>) {
        self.0.approve_button_mnemonic.set(ch);
    }
    pub fn file_selection_mode(&self) -> FileSelectionMode {
        self.0.mode.get()
    }
    pub fn set_file_selection_mode(&self, mode: FileSelectionMode) {
        self.0.mode.set(mode);
    }
    pub fn is_multi_selection(&self) -> bool {
        self.0.multi_selection.get()
    }
    pub fn set_multi_selection(&self, v: bool) {
        self.0.multi_selection.set(v);
    }
    pub fn is_show_hidden_files(&self) -> bool {
        self.0.show_hidden_files.get()
    }
    pub fn set_show_hidden_files(&self, v: bool) {
        self.0.show_hidden_files.set(v);
    }

    /// Current directory, by default the last visited directory or the home directory.
    pub fn current_directory(&self) -> Option<PathBuf> {
        if self.0.directory.borrow().is_none() {
            let stored = state_store().get(&self.state_key(KEY_CURRENT_DIRECTORY)).and_then(|d| existing_directory(Path::new(&d)));
            *self.0.directory.borrow_mut() = stored.or_else(file_chooser::home_directory);
        }
        self.0.directory.borrow().clone()
    }
    /// Uses the nearest existing parent if the directory does not exist.
    pub fn set_current_directory(&self, dir: Option<&Path>) {
        *self.0.directory.borrow_mut() = dir.and_then(existing_directory);
    }
    /// Chosen file or `None` if canceled.
    pub fn selected_file(&self) -> Option<PathBuf> {
        self.0.files.borrow().first().cloned()
    }
    pub fn set_selected_file(&self, file: Option<&Path>) {
        self.set_selected_files(file.map(Path::to_path_buf).into_iter().collect());
    }
    /// Chosen files, also if multi-selection is disabled.
    pub fn selected_files(&self) -> Vec<PathBuf> {
        self.0.files.borrow().clone()
    }
    pub fn set_selected_files(&self, files: Vec<PathBuf>) {
        if let Some(f) = files.first().filter(|f| f.is_absolute()) {
            if self.current_directory().as_deref() != f.parent() {
                self.set_current_directory(f.parent());
            }
        }
        *self.0.files.borrow_mut() = files;
    }

    //---- filters ----

    pub fn choosable_file_filters(&self) -> Vec<FileFilter> {
        self.0.filters.borrow().clone()
    }
    /// Adds a filter before "All Files". The first added filter is selected.
    /// Add [`FileFilter::AcceptAll`] to place "All Files" somewhere else.
    pub fn add_choosable_file_filter(&self, filter: FileFilter) {
        if filter == FileFilter::AcceptAll {
            self.0.keep_accept_all_at_end.set(false);
        }
        let select = {
            let mut filters = self.0.filters.borrow_mut();
            if filters.contains(&filter) {
                return;
            }
            if self.0.keep_accept_all_at_end.get() && filters.last() == Some(&FileFilter::AcceptAll) {
                let i = filters.len() - 1;
                filters.insert(i, filter.clone());
            } else {
                filters.push(filter.clone());
            }
            filters.len() == 2 && filters[1] == FileFilter::AcceptAll
        };
        if select || self.0.filter.borrow().is_none() {
            self.set_file_filter(Some(filter));
        }
    }
    pub fn remove_choosable_file_filter(&self, filter: &FileFilter) -> bool {
        let Some(i) = self.0.filters.borrow().iter().position(|f| f == filter) else { return false };
        self.0.filters.borrow_mut().remove(i);
        if self.0.filter.borrow().as_ref() == Some(filter) {
            let new = if self.0.accept_all.get() && *filter != FileFilter::AcceptAll {
                Some(FileFilter::AcceptAll)
            } else {
                self.0.filters.borrow().first().cloned()
            };
            self.set_file_filter(new);
        }
        true
    }
    pub fn reset_choosable_file_filters(&self) {
        self.0.filters.borrow_mut().clear();
        self.set_file_filter(None);
        if self.0.accept_all.get() {
            self.add_choosable_file_filter(FileFilter::AcceptAll);
            self.0.keep_accept_all_at_end.set(true);
        }
    }
    pub fn is_accept_all_file_filter_used(&self) -> bool {
        self.0.accept_all.get()
    }
    pub fn set_accept_all_file_filter_used(&self, v: bool) {
        self.0.accept_all.set(v);
        self.remove_choosable_file_filter(&FileFilter::AcceptAll);
        if v {
            self.add_choosable_file_filter(FileFilter::AcceptAll);
            self.0.keep_accept_all_at_end.set(true);
        }
    }
    pub fn file_filter(&self) -> Option<FileFilter> {
        self.0.filter.borrow().clone()
    }
    pub fn set_file_filter(&self, filter: Option<FileFilter>) {
        *self.0.filter.borrow_mut() = filter;
    }
    fn filters_for_dialog(&self) -> Vec<FileFilter> {
        let mut filters = self.choosable_file_filters();
        match self.file_filter() {
            // no filter needed
            None | Some(FileFilter::AcceptAll) if filters == [FileFilter::AcceptAll] => Vec::new(),
            Some(f) if !filters.contains(&f) => {
                filters.insert(0, f);
                filters
            }
            _ => filters,
        }
    }

    /// Sets a function that is invoked if the user presses the approve button. If it returns `false`,
    /// the dialog stays open (or is shown again if the operating system does not support checking files while it is open).
    pub fn set_approve_callback(&self, f: Option<Rc<dyn Fn(&[PathBuf], &ApproveContext) -> bool>>) {
        *self.0.approve_callback.borrow_mut() = f;
    }
    pub fn approve_callback(&self) -> Option<Rc<dyn Fn(&[PathBuf], &ApproveContext) -> bool>> {
        self.0.approve_callback.borrow().clone()
    }

    /// Sets a property that is supported only by the dialog of one operating system.
    /// See the constants `WINDOWS_*`, `MAC_*` and `LINUX_*` in this module. `Value::Null` removes the property.
    pub fn put_platform_property(&self, key: &str, value: impl Into<Value>) {
        match value.into() {
            Value::Null => self.0.platform_properties.borrow_mut().remove(key),
            v => self.0.platform_properties.borrow_mut().insert(key.to_string(), v),
        };
    }
    pub fn platform_property(&self, key: &str) -> Option<Value> {
        self.0.platform_properties.borrow().get(key).cloned()
    }

    /// Identifies the state of this file chooser in the state store. Use different identifiers
    /// if file choosers should remember different directories.
    pub fn set_state_store_id(&self, id: Option<&str>) {
        *self.0.state_store_id.borrow_mut() = id.map(str::to_string);
    }
    pub fn state_store_id(&self) -> Option<String> {
        self.0.state_store_id.borrow().clone()
    }
    fn state_key(&self, key: &str) -> String {
        self.0.state_store_id.borrow().as_ref().map_or_else(|| key.to_string(), |id| format!("{id}.{key}"))
    }

    //---- dialogs ----

    /// Shows an "Open" dialog. `on_close` gets `true` if the user has chosen files.
    pub fn show_open_dialog(&self, parent: Option<Component>, on_close: impl FnOnce(&SystemFileChooser, bool) + 'static) {
        self.show(parent, FileDialogType::Open, Box::new(on_close));
    }
    /// Shows a "Save" dialog. `on_close` gets `true` if the user has chosen a file.
    pub fn show_save_dialog(&self, parent: Option<Component>, on_close: impl FnOnce(&SystemFileChooser, bool) + 'static) {
        self.show(parent, FileDialogType::Save, Box::new(on_close));
    }

    /// Shows a dialog of the type [`dialog_type`](Self::dialog_type) with a custom approve button.
    pub fn show_dialog(&self, parent: Option<Component>, approve_button_text: Option<&str>, on_close: impl FnOnce(&SystemFileChooser, bool) + 'static) {
        if approve_button_text.is_some() {
            self.set_approve_button_text(approve_button_text);
        }
        self.show(parent, self.dialog_type(), Box::new(on_close));
    }

    fn show(&self, parent: Option<Component>, dialog_type: FileDialogType, on_close: OnClose) {
        self.0.dialog_type.set(dialog_type);
        let owner = parent.and_then(|p| p.window()).or_else(crate::ui::flat_ui_utils::active_window);
        let on_close = Rc::new(Cell::new(Some(on_close)));
        if !self.show_system_dialog(owner, on_close.clone()) {
            self.show_component_dialog(owner, on_close);
        }
    }

    fn finish(&self, files: Vec<PathBuf>, on_close: &Cell<Option<OnClose>>) {
        let Some(on_close) = on_close.take() else { return };
        let approved = !files.is_empty();
        self.set_selected_files(files);
        if approved {
            let dir = self.current_directory().map(|d| d.to_string_lossy().into_owned());
            state_store().put(&self.state_key(KEY_CURRENT_DIRECTORY), dir.as_deref());
        }
        on_close(self, approved);
    }

    /// Shows a dialog of the operating system.
    fn show_system_dialog(&self, owner: Option<Component>, on_close: Rc<Cell<Option<OnClose>>>) -> bool {
        if !system_properties::get_boolean(system_properties::USE_SYSTEM_FILE_CHOOSER, true) {
            return false;
        }
        let Some(provider) = PROVIDER.with(|p| p.borrow().clone()) else { return false };
        let directories = self.0.mode.get() == FileSelectionMode::DirectoriesOnly;
        let filters = if directories { Vec::new() } else { self.filters_for_dialog() };
        if system_info::is_macos() && filters.iter().any(|f| matches!(f, FileFilter::Patterns { .. })) {
            return false;
        }
        let selected = self.selected_file();
        let (directory, file_name) = match &selected {
            Some(f) if f.is_dir() => (Some(f.clone()), None),
            Some(f) => (f.parent().map(Path::to_path_buf), f.file_name().map(|n| n.to_string_lossy().into_owned())),
            None => (self.current_directory(), None),
        };
        let approver = self.0.approve_callback.borrow().clone().map(|callback| {
            let (this, filters) = (self.clone(), filters.clone());
            Approver(Rc::new(move |r: &Response| {
                this.update_file_filter(&filters, r.filter_index);
                let (approved, messages) = (Rc::new(Cell::new(false)), Messages::default());
                let context = ApproveContext(Context::System { approved: approved.clone(), messages: messages.clone() });
                if callback(&r.files, &context) {
                    approved.set(true);
                }
                Approval { approved, messages, shown: None }
            }))
        });
        let request = Request {
            owner,
            dialog_type: if directories { FileDialogType::Open } else { self.0.dialog_type.get() },
            title: self.dialog_title(),
            approve_button_text: self.approve_button_text(),
            approve_button_mnemonic: self.approve_button_mnemonic(),
            mode: self.0.mode.get(),
            multi_selection: self.0.multi_selection.get(),
            show_hidden_files: self.0.show_hidden_files.get(),
            directory,
            file_name,
            filter_index: self.file_filter().and_then(|f| filters.iter().position(|x| *x == f)).unwrap_or(0),
            filters,
            appearance: match ui_manager::get_string("SystemFileChooser.preferredAppearance").as_deref() {
                Some("light") => Appearance::Light,
                Some("dark") => Appearance::Dark,
                Some("system") => Appearance::System,
                _ if is_laf_dark() => Appearance::Dark,
                _ => Appearance::Light,
            },
            selected_file: selected,
            platform_properties: self.0.platform_properties.borrow().clone(),
            approver,
        };
        let this = self.clone();
        let filters = request.filters.clone();
        let done = Rc::new(move |r: Response| {
            input::set_input_blocked(false);
            if r.failed {
                this.show_component_dialog(owner, on_close.clone());
                return;
            }
            this.update_file_filter(&filters, r.filter_index);
            let callback = this.0.approve_callback.borrow().clone();
            if let Some(callback) = callback.filter(|_| !r.files.is_empty() && !r.approved) {
                let (this2, files, close) = (this.clone(), r.files.clone(), on_close.clone());
                let context = ApproveContext(Context::Component {
                    parent: owner,
                    title: this.default_title(),
                    approve: Rc::new(move || this2.finish(files.clone(), &close)),
                });
                if !callback(&r.files, &context) {
                    if on_close.take().map(|f| on_close.set(Some(f))).is_some() {
                        // show dialog again
                        this.set_selected_files(r.files);
                        this.show_system_dialog(owner, on_close.clone());
                    }
                    return;
                }
            }
            this.finish(r.files, &on_close);
        });
        // like modal dialogs
        input::set_input_blocked(true);
        let shown = provider.show_dialog(&request, done);
        if !shown {
            input::set_input_blocked(false);
        }
        shown
    }

    fn update_file_filter(&self, filters: &[FileFilter], index: Option<usize>) {
        if let Some(f) = index.and_then(|i| filters.get(i)) {
            self.set_file_filter(Some(f.clone()));
        }
    }

    fn default_title(&self) -> String {
        self.dialog_title().unwrap_or_else(|| text(if self.0.dialog_type.get() == FileDialogType::Save { "FileChooser.saveDialogTitleText" } else { "FileChooser.openDialogTitleText" }))
    }

    /// Shows the file chooser of this library (`SwingFileChooserProvider`).
    fn show_component_dialog(&self, owner: Option<Component>, on_close: Rc<Cell<Option<OnClose>>>) {
        let c = Component::file_chooser(None);
        let dialog_type = self.0.dialog_type.get();
        let open = dialog_type == FileDialogType::Open;
        c.set_file_dialog_type(dialog_type);
        c.set_file_dialog_title(self.dialog_title().as_deref());
        c.set_approve_button_text(self.approve_button_text().as_deref());
        c.set_approve_button_mnemonic(self.approve_button_mnemonic());
        let mut mode = self.0.mode.get();
        if mode == FileSelectionMode::FilesAndDirectories && (!system_info::is_macos() || !open) {
            mode = FileSelectionMode::FilesOnly;
        }
        c.set_file_selection_mode(mode);
        // "Save" dialogs of operating systems do not support multi-selection
        c.set_multi_file_selection(self.0.multi_selection.get() && (open || mode == FileSelectionMode::DirectoriesOnly));
        c.set_show_hidden_files(self.0.show_hidden_files.get());
        let filters = if mode == FileSelectionMode::DirectoriesOnly { Vec::new() } else { self.filters_for_dialog() };
        let chooser_filters: Vec<_> = filters.iter().map(FileFilter::to_chooser_filter).collect();
        if !filters.is_empty() {
            c.set_accept_all_file_filter_used(false);
            for f in &chooser_filters {
                c.add_choosable_file_filter(f.clone());
            }
            let i = self.file_filter().and_then(|f| filters.iter().position(|x| *x == f)).unwrap_or(0);
            c.set_file_filter(chooser_filters.get(i).cloned());
        }
        if let Some(d) = self.current_directory() {
            c.set_current_directory(&d);
        }
        c.set_selected_file(self.selected_file().as_deref());

        // restore window size
        let store = state_store();
        let size_key = self.state_key(KEY_LAST_WINDOW_SIZE);
        if let Some((w, h)) = store.get(&size_key).and_then(|s| s.split_once(' ').map(|(w, h)| (w.parse::<i32>(), h.parse::<i32>()))) {
            if let (Ok(w), Ok(h)) = (w, h) {
                let p = c.preferred_size();
                c.set_preferred_size(Some(Dimension::new(scale(w).max(p.width), scale(h).max(p.height))));
            }
        }

        let update_filter = {
            let this = self.clone();
            move |c: Component| {
                if let Some(f) = c.file_filter() {
                    if let Some(i) = chooser_filters.iter().position(|x| Rc::ptr_eq(&x.accept, &f.accept)) {
                        this.set_file_filter(filters.get(i).cloned());
                    }
                }
            }
        };

        // check files before closing
        let approved = Rc::new(Cell::new(false));
        let this = self.clone();
        let update = update_filter.clone();
        c.set_approve_filter(Some(Rc::new(move |c| {
            if approved.get() {
                return true;
            }
            let files = files_of(c);
            if files.is_empty() {
                return false;
            }
            let title = this.default_title();
            if open || mode == FileSelectionMode::DirectoriesOnly {
                if let Some(f) = files.iter().find(|f| !f.exists()) {
                    let message = if mode == FileSelectionMode::DirectoriesOnly {
                        "Path does not exist.\nCheck the path and try again."
                    } else {
                        "File not found.\nCheck the file name and try again."
                    };
                    let message = format!("{}\n{message}", name_of(f));
                    option_pane::show_message_dialog(Some(c), message.as_str(), Some(&title), option_pane::WARNING_MESSAGE);
                    return false;
                }
            }
            update(c);
            let approve: Rc<dyn Fn()> = {
                let approved = approved.clone();
                Rc::new(move || {
                    approved.set(true);
                    if c.is_alive() {
                        c.approve_file_selection();
                    }
                    approved.set(false);
                })
            };
            let context = ApproveContext(Context::Component { parent: Some(c), title: title.clone(), approve: approve.clone() });
            let callback = this.0.approve_callback.borrow().clone();
            if let Some(f) = files.iter().find(|f| f.exists()).filter(|_| !open && mode != FileSelectionMode::DirectoriesOnly) {
                let message = format!("{} already exists.\nDo you want to replace it?", name_of(f));
                let options = vec![Message::Text(text("OptionPane.yesButtonText")), Message::Text(text("OptionPane.noButtonText"))];
                let files = files.clone();
                option_pane::show_option_dialog(Some(c), message.as_str(), &format!("Confirm {title}"), option_pane::WARNING_MESSAGE, options, Some(1), move |v| {
                    if v == 0 && callback.is_none_or(|f| f(&files, &context)) {
                        approve();
                    }
                });
                return false;
            }
            callback.is_none_or(|f| f(&files, &context))
        })));

        let this = self.clone();
        c.show_file_dialog(owner, move |c, approved| {
            update_filter(c);
            if c.width() > 0 && c.height() > 0 {
                store.put(&size_key, Some(&format!("{} {}", unscale(c.width()), unscale(c.height()))));
            }
            let files = if approved { files_of(c) } else { Vec::new() };
            c.dispose();
            this.finish(files, &on_close);
        });
    }
}

type OnClose = Box<dyn FnOnce(&SystemFileChooser, bool)>;

fn files_of(c: Component) -> Vec<PathBuf> {
    if c.is_multi_file_selection() {
        c.selected_files()
    } else {
        c.selected_file().into_iter().collect()
    }
}

fn name_of(f: &Path) -> String {
    f.file_name().unwrap_or(f.as_os_str()).to_string_lossy().into_owned()
}

fn existing_directory(dir: &Path) -> Option<PathBuf> {
    dir.ancestors().find(|d| d.is_dir()).map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters() {
        let c = SystemFileChooser::new();
        assert!(c.filters_for_dialog().is_empty());
        let (txt, pdf) = (FileFilter::extensions("Text", &["txt"]), FileFilter::extensions("PDF", &["pdf"]));
        c.add_choosable_file_filter(txt.clone());
        c.add_choosable_file_filter(pdf.clone());
        assert_eq!(c.choosable_file_filters(), [txt.clone(), pdf.clone(), FileFilter::AcceptAll]);
        assert_eq!(c.file_filter(), Some(txt.clone()));
        c.remove_choosable_file_filter(&txt);
        assert_eq!(c.file_filter(), Some(FileFilter::AcceptAll));
        c.set_accept_all_file_filter_used(false);
        assert_eq!(c.file_filter(), Some(pdf.clone()));
        c.set_file_filter(Some(txt.clone()));
        assert_eq!(c.filters_for_dialog(), [txt.clone(), pdf]);
        c.reset_choosable_file_filters();
        c.add_choosable_file_filter(txt.clone());
        assert_eq!(c.choosable_file_filters(), [txt]);
        assert!((FileFilter::patterns("", &["*.TXT", "a?"]).to_chooser_filter().accept)(Path::new("/x/file.Txt")));
        assert!(!(FileFilter::patterns("", &["*.TXT", "a?"]).to_chooser_filter().accept)(Path::new("/x/abc")));
    }

    struct Provider(RefCell<Vec<Request>>);
    impl SystemFileChooserProvider for Provider {
        fn show_dialog(&self, request: &Request, on_close: Rc<dyn Fn(Response)>) -> bool {
            self.0.borrow_mut().push(request.clone());
            let n = self.0.borrow().len();
            on_close(Response { files: vec![std::env::temp_dir().join(format!("{n}"))], filter_index: Some(1), ..Response::default() });
            true
        }
    }

    #[test]
    fn provider_and_callback() {
        let p = Rc::new(Provider(RefCell::default()));
        set_provider(Some(p.clone()));
        let c = SystemFileChooser::new();
        c.add_choosable_file_filter(FileFilter::extensions("Text", &["txt"]));
        // first file is rejected --> dialog is shown again
        c.set_approve_callback(Some(Rc::new(|files, _| files[0].ends_with("2"))));
        let result = Rc::new(Cell::new(false));
        let r = result.clone();
        c.show_save_dialog(None, move |c, approved| {
            assert!(c.selected_file().unwrap().ends_with("2"));
            r.set(approved);
        });
        assert!(result.get());
        assert_eq!(p.0.borrow().len(), 2);
        c.set_approve_callback(None);
        assert!(c.approve_callback().is_none());
        assert_eq!(p.0.borrow()[1].file_name.as_deref(), Some("1"));
        assert_eq!(c.file_filter(), Some(FileFilter::AcceptAll));
        // custom approve button
        c.set_dialog_type(FileDialogType::Save);
        c.show_dialog(None, Some("Export"), |_, _| ());
        assert_eq!(p.0.borrow()[2].dialog_type, FileDialogType::Save);
        assert_eq!(p.0.borrow()[2].approve_button_text.as_deref(), Some("Export"));
        // directory is remembered
        assert_eq!(SystemFileChooser::new().current_directory(), Some(std::env::temp_dir()));
        set_provider(None);
    }

    /// Dialog that checks files while it is open.
    struct ApprovingProvider(RefCell<Vec<ApprovalStep>>);
    impl SystemFileChooserProvider for ApprovingProvider {
        fn show_dialog(&self, request: &Request, on_close: Rc<dyn Fn(Response)>) -> bool {
            assert_eq!(request.platform_string(MAC_MESSAGE).as_deref(), Some("message"));
            assert_eq!(request.platform_options(LINUX_OPTIONS_SET, 1), 4);
            for name in ["bad", "ask", "good"] {
                let response = Response { files: vec![name.into()], filter_index: Some(1), approved: true, failed: false };
                let mut a = request.approver.as_ref().unwrap().check(&response);
                loop {
                    let step = a.next_step();
                    self.0.borrow_mut().push(step.clone());
                    match step {
                        ApprovalStep::ShowMessage(m) => a.message_closed(m.default_button as i32),
                        ApprovalStep::KeepOpen => break,
                        ApprovalStep::Close => {
                            on_close(response);
                            return true;
                        }
                    }
                }
            }
            unreachable!()
        }
    }

    #[test]
    fn approve_while_open() {
        let p = Rc::new(ApprovingProvider(RefCell::default()));
        set_provider(Some(p.clone()));
        let c = SystemFileChooser::new();
        c.put_platform_property(MAC_MESSAGE, "message");
        c.put_platform_property(LINUX_OPTIONS_SET, 5);
        c.put_platform_property(LINUX_OPTIONS_CLEAR, 5);
        c.put_platform_property(LINUX_OPTIONS_CLEAR, Value::Null);
        assert!(c.platform_property(LINUX_OPTIONS_CLEAR).is_none());
        c.set_approve_callback(Some(Rc::new(|files, context| {
            if files[0].ends_with("ask") {
                let context2 = context.clone();
                context.show_message_dialog(option_pane::QUESTION_MESSAGE, "Use it?", None, 1, &["_No", "_Yes"], move |b| {
                    if b == 1 {
                        context2.approve();
                    }
                });
            }
            false
        })));
        let result = Rc::new(RefCell::new(None));
        let r = result.clone();
        c.show_open_dialog(None, move |c, approved| *r.borrow_mut() = c.selected_file().filter(|_| approved));
        assert!(result.borrow().as_ref().unwrap().ends_with("ask"));
        let steps = p.0.borrow();
        assert_eq!(steps[0], ApprovalStep::KeepOpen);
        assert!(matches!(&steps[1], ApprovalStep::ShowMessage(m) if m.primary_text == "Use it?" && m.buttons == ["_No", "_Yes"]));
        assert_eq!(steps[2..], [ApprovalStep::Close]);
        set_provider(None);
    }
}
