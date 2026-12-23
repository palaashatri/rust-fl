//! File and message dialogs of GTK 3 (port of the functions of `FlatNativeLinuxLibrary` that use GTK).
//!
//! GTK is loaded when it is used for the first time, and always used on the same thread.

use std::path::PathBuf;

use super::{Chosen, FileType};

/// Options for file dialogs (see <https://docs.gtk.org/gtk3/iface.FileChooser.html#properties>).
pub const FC_SELECT_FOLDER: i32 = 1 << 0;
pub const FC_SELECT_MULTIPLE: i32 = 1 << 1;
pub const FC_SHOW_HIDDEN: i32 = 1 << 2;
/// Default.
pub const FC_LOCAL_ONLY: i32 = 1 << 3;
pub const FC_DO_OVERWRITE_CONFIRMATION: i32 = 1 << 4;
/// Default for "Save" dialogs.
pub const FC_CREATE_FOLDERS: i32 = 1 << 5;

/// Describes a file dialog (<https://docs.gtk.org/gtk3/class.FileChooserDialog.html>).
#[derive(Clone, Debug, Default)]
pub struct FileChooserParams {
    /// X11 window (see [`window_id`]).
    pub owner: Option<u32>,
    /// Preferred appearance.
    pub dark: Option<bool>,
    pub open: bool,
    pub title: Option<String>,
    /// Use `_` for mnemonics and `__` for underscores.
    pub ok_button_label: Option<String>,
    /// File name shown in "Save" dialogs.
    pub current_name: Option<String>,
    pub current_folder: Option<PathBuf>,
    /// See the constants `FC_*`.
    pub options_set: i32,
    pub options_clear: i32,
    pub file_type_index: usize,
    /// Patterns are for example `"*.txt"` or `"*"`.
    pub file_types: Vec<FileType>,
}

/// Invoked on the thread of GTK if the user approves files. The parameters are the files, the index of the
/// filter and the parent for [`show_message_dialog`]. If it returns `false`, the dialog stays open.
pub type FileChooserCallback = Box<dyn FnMut(&[PathBuf], i32, isize) -> bool + Send>;

/// Whether the functions are available and not disabled ([`super::library::is_used`]).
pub fn is_loaded() -> bool {
    cfg!(target_os = "linux") && super::library::is_used()
}

/// Whether GTK 3 is available.
pub fn is_gtk3_available() -> bool {
    is_loaded() && imp::is_available()
}

/// X11 window; `None` on Wayland.
pub fn window_id(w: flatlaf::Component) -> Option<u32> {
    crate::host::native_window(w).and_then(|n| imp::window_id(&n))
}

/// Shows a file dialog and blocks the current thread until the user closes it. Returns `None` on failures.
/// Should be invoked in a new thread to avoid blocking the user interface.
pub fn show_file_chooser(params: FileChooserParams, callback: Option<FileChooserCallback>) -> Option<Chosen> {
    imp::show_file_chooser(params, callback)
}

/// Shows a message (<https://docs.gtk.org/gtk3/class.MessageDialog.html>). Only for use in a [`FileChooserCallback`].
/// Returns the index of the pressed button, or `-1` if closed with the ESC key.
/// The constants for `message_type` are in `flatlaf::swing::option_pane`. An "OK" button is shown if there are no buttons.
pub fn show_message_dialog(parent: isize, message_type: i32, primary_text: &str, secondary_text: Option<&str>, default_button: usize, buttons: &[&str]) -> i32 {
    imp::show_message_dialog(parent, message_type, primary_text, secondary_text, default_button, buttons)
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
mod imp {
    use std::cell::RefCell;
    use std::ffi::{c_char, c_int, c_ulong, c_void, CStr, CString, OsStr};
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::ptr::{null, null_mut};
    use std::sync::mpsc::{channel, Sender};
    use std::sync::OnceLock;

    use flatlaf::swing::option_pane;
    use libloading::Library;
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use super::*;

    type Ptr = *mut c_void;
    type Str = *const c_char;

    const GTK_RESPONSE_ACCEPT: c_int = -3;
    const GTK_RESPONSE_CANCEL: c_int = -6;
    const GTK_DIALOG_MODAL: c_int = 1;
    const GDK_PROPERTY_CHANGE_MASK: c_int = 1 << 16;
    const FILTER_INDEX: &CStr = c"flatlaf-filter-index";

    #[repr(C)]
    struct GSList {
        data: Ptr,
        next: *mut GSList,
    }

    /// Functions of the library.
    macro_rules! functions {
        ({ $($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)* } variadic { $($vname:ident: fn($($varg:ty),*) $(-> $vret:ty)?;)* }) => {
            #[allow(non_snake_case)]
            struct Gtk {
                $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
                $($vname: unsafe extern "C" fn($($varg),*, ...) $(-> $vret)?,)*
            }
            impl Gtk {
                /// # Safety
                /// `lib` must be GTK 3 and must not be unloaded.
                unsafe fn load(lib: &Library) -> Result<Gtk, libloading::Error> {
                    unsafe {
                        Ok(Gtk {
                            $($name: *lib.get(concat!(stringify!($name), "\0").as_bytes())?,)*
                            $($vname: *lib.get(concat!(stringify!($vname), "\0").as_bytes())?,)*
                        })
                    }
                }
            }
        };
    }

    functions! {{
        XSetErrorHandler: fn(Ptr) -> Ptr;
        g_dgettext: fn(Str, Str) -> Str;
        g_free: fn(Ptr);
        g_object_get_data: fn(Ptr, Str) -> Ptr;
        g_object_set_data: fn(Ptr, Str, Ptr);
        g_object_unref: fn(Ptr);
        g_settings_schema_source_get_default: fn() -> Ptr;
        g_settings_schema_source_lookup: fn(Ptr, Str, c_int) -> Ptr;
        g_settings_schema_unref: fn(Ptr);
        g_signal_connect_data: fn(Ptr, Str, Ptr, Ptr, Ptr, c_int) -> c_ulong;
        g_slist_free: fn(*mut GSList);
        gdk_display_get_default: fn() -> Ptr;
        gdk_screen_get_default: fn() -> Ptr;
        gdk_set_allowed_backends: fn(Str);
        gdk_window_get_events: fn(Ptr) -> c_int;
        gdk_window_get_screen: fn(Ptr) -> Ptr;
        gdk_window_set_events: fn(Ptr, c_int);
        gdk_window_set_transient_for: fn(Ptr, Ptr);
        gdk_x11_get_server_time: fn(Ptr) -> u32;
        gdk_x11_window_foreign_new_for_display: fn(Ptr, c_ulong) -> Ptr;
        gtk_dialog_add_button: fn(Ptr, Str, c_int) -> Ptr;
        gtk_dialog_run: fn(Ptr) -> c_int;
        gtk_dialog_set_default_response: fn(Ptr, c_int);
        gtk_file_chooser_add_filter: fn(Ptr, Ptr);
        gtk_file_chooser_get_filenames: fn(Ptr) -> *mut GSList;
        gtk_file_chooser_get_filter: fn(Ptr) -> Ptr;
        gtk_file_chooser_set_create_folders: fn(Ptr, c_int);
        gtk_file_chooser_set_current_folder: fn(Ptr, Str) -> c_int;
        gtk_file_chooser_set_current_name: fn(Ptr, Str);
        gtk_file_chooser_set_do_overwrite_confirmation: fn(Ptr, c_int);
        gtk_file_chooser_set_filter: fn(Ptr, Ptr);
        gtk_file_chooser_set_local_only: fn(Ptr, c_int);
        gtk_file_chooser_set_select_multiple: fn(Ptr, c_int);
        gtk_file_chooser_set_show_hidden: fn(Ptr, c_int);
        gtk_file_filter_add_pattern: fn(Ptr, Str);
        gtk_file_filter_new: fn() -> Ptr;
        gtk_file_filter_set_name: fn(Ptr, Str);
        gtk_init_check: fn(Ptr, Ptr) -> c_int;
        gtk_main: fn();
        gtk_main_quit: fn();
        gtk_settings_get_for_screen: fn(Ptr) -> Ptr;
        gtk_widget_destroy: fn(Ptr);
        gtk_widget_get_window: fn(Ptr) -> Ptr;
        gtk_widget_hide: fn(Ptr);
        gtk_widget_show: fn(Ptr);
        gtk_window_present_with_time: fn(Ptr, u32);
        gtk_window_set_modal: fn(Ptr, c_int);
        gtk_window_set_screen: fn(Ptr, Ptr);
    } variadic {
        g_object_get: fn(Ptr, Str);
        g_object_set: fn(Ptr, Str);
        gtk_file_chooser_dialog_new: fn(Str, Ptr, c_int, Str) -> Ptr;
        gtk_message_dialog_format_secondary_text: fn(Ptr, Str);
        gtk_message_dialog_new: fn(Ptr, c_int, c_int, c_int, Str) -> Ptr;
    }}

    fn library() -> Option<&'static Library> {
        static LIBRARY: OnceLock<Option<Library>> = OnceLock::new();
        // SAFETY: the library is not unloaded; loading it has no preconditions
        LIBRARY.get_or_init(|| ["libgtk-3.so.0", "libgtk-3.so"].iter().find_map(|n| unsafe { Library::new(n) }.ok())).as_ref()
    }
    pub fn is_available() -> bool {
        library().is_some()
    }

    pub fn window_id(w: &winit::window::Window) -> Option<u32> {
        match w.window_handle().ok()?.as_raw() {
            RawWindowHandle::Xlib(h) => Some(h.window as u32),
            RawWindowHandle::Xcb(h) => Some(h.window.get()),
            _ => None,
        }
    }

    //---- thread ----

    type Job = Box<dyn FnOnce(Option<&'static Gtk>) + Send>;

    thread_local! {
        /// Only set on the thread of GTK.
        static GTK: RefCell<Option<Option<&'static Gtk>>> = const { RefCell::new(None) };
    }

    /// Runs a function on the thread of GTK and waits for its result. The parameter is `None` if GTK can not be used.
    fn run<R: Send + 'static>(f: impl FnOnce(Option<&'static Gtk>) -> R + Send + 'static) -> Option<R> {
        static THREAD: OnceLock<Sender<Job>> = OnceLock::new();

        if let Some(gtk) = GTK.with(|g| *g.borrow()) {
            return Some(f(gtk));
        }
        let jobs = THREAD.get_or_init(|| {
            let (tx, rx) = channel::<Job>();
            let thread = std::thread::Builder::new().name("FlatLaf GTK".to_string()).spawn(move || {
                let gtk = init();
                GTK.with(|g| g.replace(Some(gtk)));
                for job in rx {
                    job(gtk);
                }
            });
            if let Err(e) = thread {
                flatlaf::util::logging::severe(&format!("Failed to start thread for GTK: {e}"));
            }
            tx
        });
        let (tx, rx) = channel();
        jobs.send(Box::new(move |g| drop(tx.send(f(g))))).ok()?;
        rx.recv().ok()
    }

    fn init() -> Option<&'static Gtk> {
        // SAFETY: arguments of the functions are valid; GTK is only used on this thread
        unsafe {
            let gtk = match Gtk::load(library()?) {
                Ok(g) => Box::leak(Box::new(g)),
                Err(e) => {
                    flatlaf::util::logging::severe(&format!("Failed to load GTK 3: {e}"));
                    return None;
                }
            };
            // the error handler of GDK terminates the process, also if the error was caused by another connection
            let handler = (gtk.XSetErrorHandler)(null_mut());
            (gtk.XSetErrorHandler)(handler);
            // only X11 windows can be used as owner
            (gtk.gdk_set_allowed_backends)(c"x11".as_ptr());
            let ok = (gtk.gtk_init_check)(null_mut(), null_mut()) != 0;
            (gtk.XSetErrorHandler)(handler);
            if !ok {
                return None;
            }
            // check whether required GSettings schemas are installed (e.g. on NixOS), otherwise GTK terminates the process
            let source = (gtk.g_settings_schema_source_get_default)();
            if source.is_null() {
                return None;
            }
            let schema = (gtk.g_settings_schema_source_lookup)(source, c"org.gtk.Settings.FileChooser".as_ptr(), 0);
            if schema.is_null() {
                return None;
            }
            (gtk.g_settings_schema_unref)(schema);
            Some(gtk)
        }
    }

    //---- helper ----

    fn c_string(s: impl AsRef<[u8]>) -> CString {
        CString::new(s.as_ref().iter().copied().filter(|b| *b != 0).collect::<Vec<_>>()).unwrap_or_default()
    }

    impl Gtk {
        /// Text translated by GTK.
        unsafe fn text(&self, s: &'static CStr) -> CString {
            unsafe { CStr::from_ptr((self.g_dgettext)(c"gtk30".as_ptr(), s.as_ptr())).to_owned() }
        }
        unsafe fn connect(&self, object: Ptr, signal: &CStr, f: Ptr, data: Ptr) {
            unsafe { (self.g_signal_connect_data)(object, signal.as_ptr(), f, data, null_mut(), 0) };
        }

        unsafe fn init_filters(&self, chooser: Ptr, p: &FileChooserParams) {
            for (i, t) in p.file_types.iter().enumerate() {
                unsafe {
                    let filter = (self.gtk_file_filter_new)();
                    (self.gtk_file_filter_set_name)(filter, c_string(&t.name).as_ptr());
                    for pattern in &t.patterns {
                        (self.gtk_file_filter_add_pattern)(filter, c_string(pattern).as_ptr());
                    }
                    (self.gtk_file_chooser_add_filter)(chooser, filter);
                    if i == p.file_type_index {
                        (self.gtk_file_chooser_set_filter)(chooser, filter);
                    }
                    (self.g_object_set_data)(filter, FILTER_INDEX.as_ptr(), (i + 1) as Ptr);
                }
            }
        }

        unsafe fn set_appearance(&self, screen: Ptr, dark: bool) {
            unsafe {
                let settings = (self.gtk_settings_get_for_screen)(screen);
                let mut theme: *mut c_char = null_mut();
                (self.g_object_get)(settings, c"gtk-theme-name".as_ptr(), &raw mut theme, null::<c_char>());
                if !theme.is_null() {
                    // "gtk-application-prefer-dark-theme" does not work if the current theme is dark
                    // --> try to switch to the light theme
                    let light = CStr::from_ptr(theme).to_bytes().strip_suffix(b"-dark").map(c_string);
                    if let Some(light) = light.filter(|t| !dark && Path::new("/usr/share/themes").join(OsStr::from_bytes(t.as_bytes())).is_dir()) {
                        (self.g_object_set)(settings, c"gtk-theme-name".as_ptr(), light.as_ptr(), null::<c_char>());
                    }
                    (self.g_free)(theme.cast());
                }
                (self.g_object_set)(settings, c"gtk-application-prefer-dark-theme".as_ptr(), c_int::from(dark), null::<c_char>());
            }
        }

        unsafe fn files(&self, chooser: Ptr) -> Vec<PathBuf> {
            let mut files = Vec::new();
            unsafe {
                let list = (self.gtk_file_chooser_get_filenames)(chooser);
                let mut l = list;
                while !l.is_null() {
                    let name: *mut c_char = (*l).data.cast();
                    if !name.is_null() {
                        files.push(PathBuf::from(OsStr::from_bytes(CStr::from_ptr(name).to_bytes())));
                        (self.g_free)(name.cast());
                    }
                    l = (*l).next;
                }
                (self.g_slist_free)(list);
            }
            files
        }
    }

    //---- file chooser ----

    struct ResponseData {
        gtk: &'static Gtk,
        callback: Option<FileChooserCallback>,
        files: Vec<PathBuf>,
        filter_index: i32,
    }

    struct Owner {
        gtk: &'static Gtk,
        window: Ptr,
    }

    /// Makes the dialog a transient of the owner, which centers it on the owner and keeps it above the owner.
    unsafe extern "C" fn realized(dialog: Ptr, data: Ptr) {
        // SAFETY: `data` was passed when connecting the signal
        unsafe {
            let o = &*data.cast::<Owner>();
            (o.gtk.gdk_window_set_transient_for)((o.gtk.gtk_widget_get_window)(dialog), o.window);
        }
    }

    unsafe extern "C" fn response(dialog: Ptr, response: c_int, data: Ptr) {
        // SAFETY: `data` was passed when connecting the signal
        unsafe {
            let d = &mut *data.cast::<ResponseData>();
            // selected filter (even if canceled)
            let filter = (d.gtk.gtk_file_chooser_get_filter)(dialog);
            d.filter_index = if filter.is_null() { -1 } else { (d.gtk.g_object_get_data)(filter, FILTER_INDEX.as_ptr()) as i32 - 1 };
            if response == GTK_RESPONSE_ACCEPT {
                let files = d.gtk.files(dialog);
                if let Some(f) = &mut d.callback {
                    if !f(&files, d.filter_index, dialog as isize) {
                        // keep dialog open
                        return;
                    }
                }
                d.files = files;
            }
            // close dialog and quit loop
            (d.gtk.gtk_widget_hide)(dialog);
            (d.gtk.gtk_widget_destroy)(dialog);
            (d.gtk.gtk_main_quit)();
        }
    }

    pub fn show_file_chooser(p: FileChooserParams, callback: Option<FileChooserCallback>) -> Option<Chosen> {
        // SAFETY: `run()` invokes the function on the thread of GTK
        run(move |gtk| gtk.map(|gtk| unsafe { show(gtk, &p, callback) }))?
    }

    /// # Safety
    /// Must be invoked on the thread of GTK.
    unsafe fn show(gtk: &'static Gtk, p: &FileChooserParams, callback: Option<FileChooserCallback>) -> Chosen {
        let folder = p.options_set & FC_SELECT_FOLDER != 0;
        let multiple = p.options_set & FC_SELECT_MULTIPLE != 0;
        let opt = |s: &Option<String>| s.as_ref().map(c_string);
        unsafe {
            let title = opt(&p.title).unwrap_or_else(|| {
                gtk.text(match (folder, p.open, multiple) {
                    (true, _, true) => c"Select Folders",
                    (true, _, false) => c"Select Folder",
                    (false, true, true) => c"Open Files",
                    (false, true, false) => c"Open File",
                    (false, false, _) => c"Save File",
                })
            });
            let ok = opt(&p.ok_button_label).unwrap_or_else(|| gtk.text(if folder { c"_Select" } else if p.open { c"_Open" } else { c"_Save" }));
            let cancel = gtk.text(c"_Cancel");
            // GTK_FILE_CHOOSER_ACTION_*
            let action = if folder { 2 } else { c_int::from(!p.open) };
            // the X11 window can not be used as parent because a GtkWindow is required
            let dialog = (gtk.gtk_file_chooser_dialog_new)(title.as_ptr(), null_mut(), action, cancel.as_ptr(), GTK_RESPONSE_CANCEL, ok.as_ptr(), GTK_RESPONSE_ACCEPT, null::<c_char>());

            // current name and folder
            if let Some(n) = opt(&p.current_name).filter(|_| !p.open && !folder) {
                (gtk.gtk_file_chooser_set_current_name)(dialog, n.as_ptr());
            }
            if let Some(f) = &p.current_folder {
                (gtk.gtk_file_chooser_set_current_folder)(dialog, c_string(f.as_os_str().as_bytes()).as_ptr());
            }

            // options
            for (option, f) in [
                (FC_SELECT_MULTIPLE, gtk.gtk_file_chooser_set_select_multiple),
                (FC_SHOW_HIDDEN, gtk.gtk_file_chooser_set_show_hidden),
                (FC_LOCAL_ONLY, gtk.gtk_file_chooser_set_local_only),
                (FC_DO_OVERWRITE_CONFIRMATION, gtk.gtk_file_chooser_set_do_overwrite_confirmation),
                (FC_CREATE_FOLDERS, gtk.gtk_file_chooser_set_create_folders),
            ] {
                if (p.options_set | p.options_clear) & option != 0 {
                    f(dialog, c_int::from(p.options_set & option != 0));
                }
            }

            gtk.init_filters(dialog, p);

            // modality
            let owner_window = p.owner.map_or(null_mut(), |id| (gtk.gdk_x11_window_foreign_new_for_display)((gtk.gdk_display_get_default)(), id as c_ulong));
            let mut owner = Owner { gtk, window: owner_window };
            let mut screen = (gtk.gdk_screen_get_default)();
            if !owner_window.is_null() {
                (gtk.gtk_window_set_modal)(dialog, 1);
                screen = (gtk.gdk_window_get_screen)(owner_window);
                (gtk.gtk_window_set_screen)(dialog, screen);
                gtk.connect(dialog, c"realize", realized as Ptr, (&raw mut owner).cast());
            }
            if let Some(dark) = p.dark {
                gtk.set_appearance(screen, dark);
            }

            // show dialog
            let mut data = ResponseData { gtk, callback, files: Vec::new(), filter_index: -1 };
            gtk.connect(dialog, c"response", response as Ptr, (&raw mut data).cast());
            (gtk.gtk_widget_show)(dialog);

            // necessary to bring the dialog to the front and to make it active
            let window = (gtk.gtk_widget_get_window)(dialog);
            (gtk.gdk_window_set_events)(window, (gtk.gdk_window_get_events)(window) | GDK_PROPERTY_CHANGE_MASK);
            (gtk.gtk_window_present_with_time)(dialog, (gtk.gdk_x11_get_server_time)(window));

            // is quit in `response`
            (gtk.gtk_main)();

            if !owner_window.is_null() {
                (gtk.g_object_unref)(owner_window);
            }
            Chosen { files: data.files, file_type_index: data.filter_index }
        }
    }

    //---- message dialog ----

    pub fn show_message_dialog(parent: isize, message_type: i32, primary_text: &str, secondary_text: Option<&str>, default_button: usize, buttons: &[&str]) -> i32 {
        let (primary, secondary) = (c_string(primary_text), secondary_text.map(c_string));
        let buttons: Vec<CString> = buttons.iter().map(c_string).collect();
        let show = move |gtk: Option<&'static Gtk>| {
            let Some(gtk) = gtk else { return -1 };
            // GTK_MESSAGE_*
            let message_type = match message_type {
                option_pane::ERROR_MESSAGE => 3,
                option_pane::INFORMATION_MESSAGE => 0,
                option_pane::WARNING_MESSAGE => 1,
                option_pane::QUESTION_MESSAGE => 2,
                _ => 4,
            };
            // GTK_BUTTONS_NONE or GTK_BUTTONS_OK
            let default_buttons = c_int::from(buttons.is_empty());
            // SAFETY: on the thread of GTK; `parent` is the dialog that was passed to the callback
            let response = unsafe {
                let dialog = (gtk.gtk_message_dialog_new)(parent as Ptr, GTK_DIALOG_MODAL, message_type, default_buttons, c"%s".as_ptr(), primary.as_ptr());
                if let Some(s) = &secondary {
                    (gtk.gtk_message_dialog_format_secondary_text)(dialog, c"%s".as_ptr(), s.as_ptr());
                }
                for (i, b) in buttons.iter().enumerate() {
                    (gtk.gtk_dialog_add_button)(dialog, b.as_ptr(), i as c_int);
                }
                if !buttons.is_empty() {
                    (gtk.gtk_dialog_set_default_response)(dialog, default_button.min(buttons.len() - 1) as c_int);
                }
                let r = (gtk.gtk_dialog_run)(dialog);
                (gtk.gtk_widget_destroy)(dialog);
                r
            };
            response.max(-1)
        };
        run(show).unwrap_or(-1)
    }

}

#[cfg(not(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android")))))]
mod imp {
    use super::*;

    pub fn is_available() -> bool {
        false
    }
    pub fn window_id(_w: &winit::window::Window) -> Option<u32> {
        None
    }
    pub fn show_file_chooser(_p: FileChooserParams, _callback: Option<FileChooserCallback>) -> Option<Chosen> {
        None
    }
    pub fn show_message_dialog(_parent: isize, _message_type: i32, _primary_text: &str, _secondary_text: Option<&str>, _default_button: usize, _buttons: &[&str]) -> i32 {
        -1
    }
}
