//! File dialogs of the operating system (port of the providers in `SystemFileChooser`).

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{channel, Sender};
use std::thread;

use flatlaf::swing::system_file_chooser::{
    self, Appearance, Approval, ApprovalStep, FileDialogType, FileFilter, FileSelectionMode, Request, Response, SystemFileChooserProvider, SystemMessage, LINUX_OPTIONS_CLEAR, LINUX_OPTIONS_SET,
    MAC_FILTER_FIELD_LABEL, MAC_MESSAGE, MAC_NAME_FIELD_LABEL, MAC_OPTIONS_CLEAR, MAC_OPTIONS_SET, MAC_TREATS_FILE_PACKAGES_AS_DIRECTORIES, WINDOWS_DEFAULT_EXTENSION, WINDOWS_DEFAULT_FOLDER,
    WINDOWS_FILE_NAME_LABEL, WINDOWS_OPTIONS_CLEAR, WINDOWS_OPTIONS_SET,
};

use crate::native::{library, linux, macos, windows, Chosen, FileType};
use crate::{host, ui_thread, UiThread};

pub fn install() {
    system_file_chooser::set_provider(Some(Rc::new(Provider)));
}
pub fn uninstall() {
    system_file_chooser::set_provider(None);
    PENDING.with(|p| p.borrow_mut().clear());
}

type OnClose = Rc<dyn Fn(Response)>;

/// Dialog that is shown.
struct Pending {
    id: u64,
    request: Request,
    on_close: OnClose,
    approval: Option<Approval>,
}

thread_local! {
    static PENDING: RefCell<Vec<Pending>> = const { RefCell::new(Vec::new()) };
    static NEXT_ID: Cell<u64> = const { Cell::new(0) };
}

fn with_pending<R>(id: u64, f: impl FnOnce(&mut Pending) -> R) -> Option<R> {
    PENDING.with(|p| p.borrow_mut().iter_mut().find(|x| x.id == id).map(f))
}

/// Invoked after a dialog was closed. `None` means that it could not be shown.
fn closed(id: u64, result: Option<Chosen>) {
    let pending = PENDING.with(|p| {
        let mut p = p.borrow_mut();
        p.iter().position(|x| x.id == id).map(|i| p.remove(i))
    });
    if let Some(p) = pending {
        let approved = p.request.approver.is_some();
        (p.on_close)(match result {
            Some(r) => Response { files: r.files, filter_index: usize::try_from(r.file_type_index).ok(), approved, failed: false },
            None => Response { failed: true, ..Response::default() },
        });
    }
}

struct Provider;

impl SystemFileChooserProvider for Provider {
    fn show_dialog(&self, r: &Request, on_close: OnClose) -> bool {
        let Some(ui) = ui_thread() else { return false };
        let id = NEXT_ID.with(|n| n.replace(n.get() + 1));
        PENDING.with(|p| p.borrow_mut().push(Pending { id, request: r.clone(), on_close, approval: None }));
        let shown = show(r, id, ui);
        if !shown {
            PENDING.with(|p| p.borrow_mut().retain(|x| x.id != id));
        }
        shown
    }
}

fn show(r: &Request, id: u64, ui: UiThread) -> bool {
    if !library::is_used() {
        return false;
    }
    if cfg!(windows) {
        let params = windows_params(r);
        let callback = r.approver.is_some().then(|| {
            let ui = ui.clone();
            Box::new(move |files: &[PathBuf], index: i32, dialog: isize| check_files(&ui, id, files, index, |m| show_windows_message(dialog, m))) as windows::FileChooserCallback
        });
        return run_in_thread(ui, id, move || windows::show_file_chooser(params, callback));
    }
    if cfg!(target_os = "macos") {
        let params = mac_params(r);
        let callback = r.approver.is_some().then(|| {
            Box::new(move |files: &[PathBuf], index: i32, dialog: isize| {
                let mut message = None;
                loop {
                    match next_step(id, files, index, message.take()) {
                        ApprovalStep::ShowMessage(m) => message = Some(show_mac_message(dialog, &m)),
                        s => break s == ApprovalStep::Close,
                    }
                }
            }) as macos::FileChooserCallback
        });
        let shown = macos::run_on_main_loop(move || {
            let result = macos::show_file_chooser(params, callback);
            // process the result in the event loop
            ui.invoke_later(move || closed(id, result));
        });
        if let Some(ui) = ui_thread() {
            // wake up
            ui.invoke_later(|| ());
        }
        return shown;
    }
    show_linux(r, id, ui)
}

/// Shows a dialog in a new thread because this blocks the thread.
fn run_in_thread(ui: UiThread, id: u64, show: impl FnOnce() -> Option<Chosen> + Send + 'static) -> bool {
    let show = move || {
        let result = show();
        ui.invoke_later(move || closed(id, result));
    };
    thread::Builder::new().name("FlatLaf SystemFileChooser".to_string()).spawn(show).is_ok()
}

//---- approve callback ----

/// Starts checking files, or continues after a message was closed. Invoked on the UI thread.
fn next_step(id: u64, files: &[PathBuf], filter_index: i32, message_result: Option<i32>) -> ApprovalStep {
    let Some((approver, approval)) = with_pending(id, |p| (p.request.approver.clone(), p.approval.take())) else { return ApprovalStep::KeepOpen };
    // the callback may do anything
    let mut approval = match (message_result, approval, approver) {
        (Some(button), Some(mut a), _) => {
            a.message_closed(button);
            a
        }
        (None, _, Some(a)) => a.check(&Response { files: files.to_vec(), filter_index: usize::try_from(filter_index).ok(), ..Response::default() }),
        _ => return ApprovalStep::Close,
    };
    let step = approval.next_step();
    with_pending(id, |p| p.approval = Some(approval));
    step
}

/// Checks files on the UI thread. Invoked on the thread of a dialog, on which messages are shown.
fn check_files(ui: &UiThread, id: u64, files: &[PathBuf], filter_index: i32, show_message: impl Fn(&SystemMessage) -> i32) -> bool {
    let mut message = None;
    loop {
        let (tx, rx): (Sender<ApprovalStep>, _) = channel();
        let (files, m) = (files.to_vec(), message.take());
        if !ui.invoke_later(move || drop(tx.send(next_step(id, &files, filter_index, m)))) {
            return true;
        }
        match rx.recv() {
            Ok(ApprovalStep::ShowMessage(m)) => message = Some(show_message(&m)),
            Ok(s) => return s == ApprovalStep::Close,
            Err(_) => return true,
        }
    }
}

//---- parameters ----

/// Marks the mnemonic in the text of the approve button.
fn button_text(r: &Request, marker: char) -> Option<String> {
    let mut text = r.approve_button_text.as_ref()?.replace(marker, &format!("{marker}{marker}"));
    if let Some(i) = r.approve_button_mnemonic.and_then(|m| text.char_indices().find(|c| c.1.to_uppercase().eq(m.to_uppercase()))) {
        text.insert(i.0, marker);
    }
    Some(text)
}
fn dark(r: &Request) -> Option<bool> {
    match r.appearance {
        Appearance::Light => Some(false),
        Appearance::Dark => Some(true),
        Appearance::System => None,
    }
}
fn file_types(r: &Request, patterns: impl Fn(&FileFilter) -> Vec<String>) -> Vec<FileType> {
    r.filters.iter().map(|f| FileType { name: f.description(), patterns: patterns(f) }).collect()
}

fn windows_params(r: &Request) -> windows::FileChooserParams {
    use windows::options::*;

    let open = r.dialog_type == FileDialogType::Open;
    // paths
    let (mut file_name, mut folder, mut save_as_item) = (None, None, None);
    match &r.selected_file {
        Some(f) if f.exists() && !open => save_as_item = Some(f.clone()),
        Some(f) => {
            file_name = f.file_name().map(|n| n.to_string_lossy().into_owned());
            folder = f.parent().map(PathBuf::from);
        }
        None => folder = r.directory.clone(),
    }

    // options
    let blocked = FOS_PICKFOLDERS | FOS_ALLOWMULTISELECT | FOS_FORCESHOWHIDDEN | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR;
    // do not allow choosing "This PC" in the "Select Folder" dialog
    let mut options_set = r.platform_options(WINDOWS_OPTIONS_SET, blocked) | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR;
    let options_clear = r.platform_options(WINDOWS_OPTIONS_CLEAR, blocked);
    if options_clear & FOS_OVERWRITEPROMPT == 0 {
        options_set |= FOS_OVERWRITEPROMPT;
    }
    if r.mode == FileSelectionMode::DirectoriesOnly {
        options_set |= FOS_PICKFOLDERS;
    }
    if r.multi_selection {
        options_set |= FOS_ALLOWMULTISELECT;
    }
    if r.show_hidden_files {
        options_set |= FOS_FORCESHOWHIDDEN;
    }

    let mut types = file_types(r, |f| match f {
        FileFilter::Extensions { extensions, .. } => extensions.iter().map(|e| format!("*.{e}")).collect(),
        FileFilter::Patterns { patterns, .. } => patterns.clone(),
        FileFilter::AcceptAll => vec!["*.*".to_string()],
    });
    if types.is_empty() && !open {
        // otherwise Windows would show an empty combo box
        types.push(FileType { name: FileFilter::AcceptAll.description(), patterns: vec!["*.*".to_string()] });
    }
    windows::FileChooserParams {
        owner: r.owner.and_then(windows::hwnd),
        open,
        title: r.title.clone(),
        ok_button_label: button_text(r, '&'),
        file_name_label: r.platform_string(WINDOWS_FILE_NAME_LABEL),
        file_name,
        folder,
        save_as_item,
        default_folder: r.platform_string(WINDOWS_DEFAULT_FOLDER).map(PathBuf::from),
        default_extension: r.platform_string(WINDOWS_DEFAULT_EXTENSION),
        options_set,
        options_clear,
        file_type_index: r.filter_index,
        file_types: types,
    }
}

fn mac_params(r: &Request) -> macos::FileChooserParams {
    use macos::options::*;

    let mut open = r.dialog_type == FileDialogType::Open;
    let blocked = FC_CAN_CHOOSE_FILES | FC_CAN_CHOOSE_DIRECTORIES | FC_ALLOWS_MULTIPLE_SELECTION | FC_SHOWS_HIDDEN_FILES;
    let mut options_set = r.platform_options(MAC_OPTIONS_SET, blocked);
    let mut options_clear = r.platform_options(MAC_OPTIONS_CLEAR, blocked);
    if options_clear & FC_ACCESSORY_VIEW_DISCLOSED == 0 {
        options_set |= FC_ACCESSORY_VIEW_DISCLOSED;
    }
    match r.mode {
        FileSelectionMode::DirectoriesOnly => {
            options_set |= FC_CAN_CHOOSE_DIRECTORIES | FC_CAN_CREATE_DIRECTORIES;
            options_clear |= FC_CAN_CHOOSE_FILES;
            open = true;
        }
        // not supported in "Save" dialogs
        FileSelectionMode::FilesAndDirectories if open => options_set |= FC_CAN_CHOOSE_FILES | FC_CAN_CHOOSE_DIRECTORIES,
        _ => {}
    }
    if r.multi_selection {
        options_set |= FC_ALLOWS_MULTIPLE_SELECTION;
    }
    if r.show_hidden_files {
        options_set |= FC_SHOWS_HIDDEN_FILES;
    }
    if r.platform_properties.get(MAC_TREATS_FILE_PACKAGES_AS_DIRECTORIES).and_then(|v| v.as_bool()) == Some(true) {
        options_set |= FC_TREATS_FILE_PACKAGES_AS_DIRECTORIES;
    }
    macos::FileChooserParams {
        dark: dark(r),
        open,
        title: r.title.clone(),
        prompt: r.approve_button_text.clone(),
        message: r.platform_string(MAC_MESSAGE),
        filter_field_label: r.platform_string(MAC_FILTER_FIELD_LABEL),
        name_field_label: r.platform_string(MAC_NAME_FIELD_LABEL),
        name_field_string_value: r.file_name.clone(),
        directory: r.directory.clone(),
        options_set,
        options_clear,
        file_type_index: r.filter_index,
        file_types: file_types(r, |f| match f {
            FileFilter::Extensions { extensions, .. } => extensions.clone(),
            // not supported on macOS
            FileFilter::Patterns { .. } => Vec::new(),
            FileFilter::AcceptAll => vec!["*".to_string()],
        }),
    }
}

fn linux_params(r: &Request) -> linux::FileChooserParams {
    use linux::*;

    let blocked = FC_SELECT_FOLDER | FC_SELECT_MULTIPLE | FC_SHOW_HIDDEN;
    let mut options_set = r.platform_options(LINUX_OPTIONS_SET, blocked);
    let mut options_clear = r.platform_options(LINUX_OPTIONS_CLEAR, blocked);
    if options_clear & FC_DO_OVERWRITE_CONFIRMATION == 0 {
        options_set |= FC_DO_OVERWRITE_CONFIRMATION;
    }
    if r.mode == FileSelectionMode::DirectoriesOnly {
        options_set |= FC_SELECT_FOLDER;
    }
    if r.multi_selection {
        options_set |= FC_SELECT_MULTIPLE;
    }
    if r.show_hidden_files {
        options_set |= FC_SHOW_HIDDEN;
    } else {
        // necessary because GTK remembers the last state
        options_clear |= FC_SHOW_HIDDEN;
    }
    linux::FileChooserParams {
        owner: r.owner.and_then(window_id),
        dark: dark(r),
        open: r.dialog_type == FileDialogType::Open,
        title: r.title.clone(),
        ok_button_label: button_text(r, '_'),
        current_name: r.file_name.clone(),
        current_folder: r.directory.clone(),
        options_set,
        options_clear,
        file_type_index: r.filter_index,
        file_types: file_types(r, |f| match f {
            FileFilter::Extensions { extensions, .. } => extensions.iter().map(|e| format!("*.{}", ignore_case(e))).collect(),
            FileFilter::Patterns { patterns, .. } => patterns.iter().map(|p| ignore_case(p)).collect(),
            FileFilter::AcceptAll => vec!["*".to_string()],
        }),
    }
}

/// Pattern that matches upper and lower case letters.
fn ignore_case(pattern: &str) -> String {
    let mut s = String::new();
    for c in pattern.chars() {
        if c.is_alphabetic() {
            s.push('[');
            s.extend(c.to_lowercase());
            s.extend(c.to_uppercase());
            s.push(']');
        } else {
            s.push(c);
        }
    }
    s
}

//---- messages ----

fn show_windows_message(dialog: isize, m: &SystemMessage) -> i32 {
    let text = m.secondary_text.as_ref().map_or_else(|| m.primary_text.clone(), |s| format!("{}\n\n{s}", m.primary_text));
    let mut buttons: Vec<String> = m.buttons.iter().map(|b| b.replace('&', "&&").replace("__", "\u{1}").replace('_', "&").replace('\u{1}', "_")).collect();
    if buttons.is_empty() {
        buttons.push("OK".to_string());
    }
    let buttons: Vec<&str> = buttons.iter().map(String::as_str).collect();
    windows::show_message_dialog(dialog, m.message_type, None, &text, m.default_button, &buttons)
}

fn show_mac_message(dialog: isize, m: &SystemMessage) -> i32 {
    let buttons: Vec<String> = m.buttons.iter().map(|b| b.replace("__", "\u{1}").replace('_', "").replace('\u{1}', "_")).collect();
    let buttons: Vec<&str> = buttons.iter().map(String::as_str).collect();
    macos::show_message_dialog(dialog, m.message_type, &m.primary_text, m.secondary_text.as_deref(), m.default_button, &buttons)
}

fn show_gtk_message(dialog: isize, m: &SystemMessage) -> i32 {
    let buttons: Vec<&str> = m.buttons.iter().map(String::as_str).collect();
    linux::show_message_dialog(dialog, m.message_type, &m.primary_text, m.secondary_text.as_deref(), m.default_button, &buttons)
}

//---- Linux ----

fn show_linux(r: &Request, id: u64, ui: UiThread) -> bool {
    // GTK can not use windows of this application as owner on Wayland, but desktop portals can
    let is_wayland = host::STATE.with(|s| s.is_wayland.get());
    if !is_wayland && linux::is_gtk3_available() {
        let params = linux_params(r);
        let callback = r.approver.is_some().then(|| {
            let ui = ui.clone();
            Box::new(move |files: &[PathBuf], index: i32, dialog: isize| check_files(&ui, id, files, index, |m| show_gtk_message(dialog, m))) as linux::FileChooserCallback
        });
        return run_in_thread(ui, id, move || linux::show_file_chooser(params, callback));
    }
    portal::show(r, id, ui)
}

/// Dialogs of desktop portals (or Zenity). They can not check files while they are open.
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
mod portal {
    use std::future::Future;
    use std::path::PathBuf;
    use std::pin::pin;
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};
    use std::thread::{self, Thread};

    use flatlaf::swing::system_file_chooser::{FileDialogType, FileFilter, FileSelectionMode, Request, Response};
    use rfd::{AsyncFileDialog, FileHandle};

    use crate::{host, UiThread};

    pub fn show(r: &Request, id: u64, ui: UiThread) -> bool {
        if !is_available() {
            return false;
        }
        let mut d = AsyncFileDialog::new();
        // the first filter is the initial one
        let filters = r.filters.iter().enumerate();
        let sorted = filters.clone().filter(|(i, _)| *i == r.filter_index).chain(filters.filter(|(i, _)| *i != r.filter_index));
        for (_, f) in sorted {
            let Some(extensions) = extensions(f) else { return false };
            d = d.add_filter(f.description(), &extensions);
        }
        if let Some(t) = &r.title {
            d = d.set_title(t);
        }
        if let Some(p) = &r.directory {
            d = d.set_directory(p);
        }
        if let Some(n) = &r.file_name {
            d = d.set_file_name(n);
        }
        if let Some(w) = r.owner.and_then(host::native_window) {
            d = d.set_parent(&*w);
        }

        let done = move |files: Vec<PathBuf>| {
            ui.invoke_later(move || closed(id, files));
        };
        let one = |f: Option<FileHandle>| f.map(|f| f.path().to_path_buf()).into_iter().collect::<Vec<_>>();
        let many = |f: Option<Vec<FileHandle>>| f.unwrap_or_default().iter().map(|f| f.path().to_path_buf()).collect::<Vec<_>>();
        match (r.mode == FileSelectionMode::DirectoriesOnly, r.dialog_type == FileDialogType::Save, r.multi_selection) {
            (true, _, false) => wait(d.pick_folder(), move |f| done(one(f))),
            (true, _, true) => wait(d.pick_folders(), move |f| done(many(f))),
            (false, true, _) => wait(d.save_file(), move |f| done(one(f))),
            (false, false, false) => wait(d.pick_file(), move |f| done(one(f))),
            (false, false, true) => wait(d.pick_files(), move |f| done(many(f))),
        }
        true
    }

    fn closed(id: u64, files: Vec<PathBuf>) {
        let pending = super::PENDING.with(|p| {
            let mut p = p.borrow_mut();
            p.iter().position(|x| x.id == id).map(|i| p.remove(i))
        });
        if let Some(p) = pending {
            // files are not yet checked
            (p.on_close)(Response { files, ..Response::default() });
        }
    }

    /// Extensions of a filter; `None` if the filter has patterns that are not supported.
    pub(super) fn extensions(f: &FileFilter) -> Option<Vec<String>> {
        match f {
            FileFilter::Extensions { extensions, .. } => Some(ignore_case(extensions.iter().map(String::as_str))),
            FileFilter::Patterns { patterns, .. } => {
                let e: Option<Vec<&str>> = patterns.iter().map(|p| p.strip_prefix("*.").filter(|e| !e.contains(['*', '?', '[']))).collect();
                Some(ignore_case(e?.into_iter()))
            }
            FileFilter::AcceptAll => Some(vec!["*".to_string()]),
        }
    }

    /// Portals distinguish between upper and lower case.
    fn ignore_case<'a>(extensions: impl Iterator<Item = &'a str>) -> Vec<String> {
        let mut v = Vec::new();
        for e in extensions {
            for e in [e.to_string(), e.to_lowercase(), e.to_uppercase()] {
                if !v.contains(&e) {
                    v.push(e);
                }
            }
        }
        v
    }

    /// Waits in another thread until the future is ready.
    pub(super) fn wait<T>(f: impl Future<Output = T> + Send + 'static, done: impl FnOnce(T) + Send + 'static) {
        struct Unpark(Thread);
        impl Wake for Unpark {
            fn wake(self: Arc<Self>) {
                self.0.unpark();
            }
        }
        thread::spawn(move || {
            let mut f = pin!(f);
            let waker = Waker::from(Arc::new(Unpark(thread::current())));
            let mut context = Context::from_waker(&waker);
            let result = loop {
                match f.as_mut().poll(&mut context) {
                    Poll::Ready(r) => break r,
                    Poll::Pending => thread::park(),
                }
            };
            done(result);
        });
    }

    /// Whether file dialogs are available. If the desktop does not provide them,
    /// the dialog would immediately return without a result.
    fn is_available() -> bool {
        use std::env::{split_paths, var_os};

        let zenity = var_os("PATH").is_some_and(|p| split_paths(&p).any(|d| d.join("zenity").is_file()));
        let bus = var_os("DBUS_SESSION_BUS_ADDRESS").is_some() || var_os("XDG_RUNTIME_DIR").is_some_and(|d| PathBuf::from(d).join("bus").exists());
        let data = var_os("XDG_DATA_DIRS").filter(|d| !d.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        // desktop portals that implement file choosers
        let portal = || {
            split_paths(&data).filter_map(|d| d.join("xdg-desktop-portal/portals").read_dir().ok()).flatten().flatten().any(|f| {
                f.path().extension().is_some_and(|e| e == "portal") && std::fs::read_to_string(f.path()).is_ok_and(|s| s.contains("org.freedesktop.impl.portal.FileChooser"))
            })
        };
        // sandboxed applications can not see the portals of the host
        zenity || bus && (portal() || PathBuf::from("/.flatpak-info").exists())
    }
}

#[cfg(not(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android")))))]
mod portal {
    pub fn show(_r: &super::Request, _id: u64, _ui: super::UiThread) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> Request {
        Request {
            owner: None,
            dialog_type: FileDialogType::Save,
            title: None,
            approve_button_text: Some("Save_&_Close".to_string()),
            approve_button_mnemonic: Some('C'),
            mode: FileSelectionMode::FilesOnly,
            multi_selection: true,
            show_hidden_files: false,
            directory: Some("/dir".into()),
            file_name: Some("new.txt".to_string()),
            filters: vec![FileFilter::extensions("Text", &["txt", "md"]), FileFilter::AcceptAll],
            filter_index: 1,
            appearance: Appearance::Dark,
            selected_file: Some("/dir/new.txt".into()),
            platform_properties: [(LINUX_OPTIONS_SET.to_string(), (linux::FC_CREATE_FOLDERS | linux::FC_SELECT_FOLDER).into()), (MAC_MESSAGE.to_string(), "message".into())].into(),
            approver: None,
        }
    }

    #[test]
    fn parameters() {
        let r = request();
        let w = windows_params(&r);
        assert_eq!(w.ok_button_label.as_deref(), Some("Save_&&_&Close"));
        assert_eq!((w.file_name.as_deref(), w.save_as_item), (Some("new.txt"), None));
        assert_eq!(w.file_types[0].patterns, ["*.txt", "*.md"]);
        assert_eq!(w.file_types[1].patterns, ["*.*"]);
        assert_eq!(w.options_set & windows::options::FOS_OVERWRITEPROMPT, windows::options::FOS_OVERWRITEPROMPT);

        let m = mac_params(&r);
        assert_eq!((m.open, m.message.as_deref(), m.dark), (false, Some("message"), Some(true)));
        assert_eq!(m.file_types[0].patterns, ["txt", "md"]);

        let l = linux_params(&r);
        assert_eq!(l.ok_button_label.as_deref(), Some("Save__&___Close"));
        assert_eq!(l.file_types[0].patterns, ["*.[tT][xX][tT]", "*.[mM][dD]"]);
        // the option for selecting folders can not be set
        assert_eq!(l.options_set, linux::FC_CREATE_FOLDERS | linux::FC_DO_OVERWRITE_CONFIRMATION | linux::FC_SELECT_MULTIPLE);
        assert_eq!((l.file_type_index, l.options_clear), (1, linux::FC_SHOW_HIDDEN));

        let folders = Request { mode: FileSelectionMode::DirectoriesOnly, filters: Vec::new(), ..r };
        assert!(mac_params(&folders).open);
        assert_ne!(windows_params(&folders).options_set & windows::options::FOS_PICKFOLDERS, 0);
    }

    #[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
    #[test]
    fn portals() {
        let e = portal::extensions(&FileFilter::extensions("", &["Txt"])).unwrap();
        assert_eq!(e, ["Txt", "txt", "TXT"]);
        assert!(portal::extensions(&FileFilter::patterns("", &["*.txt"])).is_some());
        assert!(portal::extensions(&FileFilter::patterns("", &["*.txt", "a*.txt"])).is_none());

        let (tx, rx) = channel();
        portal::wait(async { 5 }, move |v| tx.send(v).unwrap());
        assert_eq!(rx.recv(), Ok(5));
    }
}
