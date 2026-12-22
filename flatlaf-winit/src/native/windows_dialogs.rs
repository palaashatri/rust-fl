//! File and message dialogs of Windows (`FlatNativeWindowsLibrary.showFileChooser()`, `showMessageDialog()` and `showMessageBox()`).

use std::path::PathBuf;

use super::{Chosen, FileType};

/// Options for file dialogs (see <https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/ne-shobjidl_core-_fileopendialogoptions>).
pub mod options {
    /// Default for "Save" dialogs.
    pub const FOS_OVERWRITEPROMPT: i32 = 0x2;
    pub const FOS_STRICTFILETYPES: i32 = 0x4;
    /// Default.
    pub const FOS_NOCHANGEDIR: i32 = 0x8;
    pub const FOS_PICKFOLDERS: i32 = 0x20;
    pub const FOS_FORCEFILESYSTEM: i32 = 0x40;
    pub const FOS_ALLNONSTORAGEITEMS: i32 = 0x80;
    pub const FOS_NOVALIDATE: i32 = 0x100;
    pub const FOS_ALLOWMULTISELECT: i32 = 0x200;
    /// Default.
    pub const FOS_PATHMUSTEXIST: i32 = 0x800;
    /// Default for "Open" dialogs.
    pub const FOS_FILEMUSTEXIST: i32 = 0x1000;
    pub const FOS_CREATEPROMPT: i32 = 0x2000;
    pub const FOS_SHAREAWARE: i32 = 0x4000;
    /// Default for "Save" dialogs.
    pub const FOS_NOREADONLYRETURN: i32 = 0x8000;
    pub const FOS_NOTESTFILECREATE: i32 = 0x10000;
    pub const FOS_HIDEMRUPLACES: i32 = 0x20000;
    pub const FOS_HIDEPINNEDPLACES: i32 = 0x40000;
    pub const FOS_NODEREFERENCELINKS: i32 = 0x100000;
    pub const FOS_OKBUTTONNEEDSINTERACTION: i32 = 0x200000;
    pub const FOS_DONTADDTORECENT: i32 = 0x2000000;
    pub const FOS_FORCESHOWHIDDEN: i32 = 0x10000000;
    pub const FOS_DEFAULTNOMINIMODE: i32 = 0x20000000;
    pub const FOS_FORCEPREVIEWPANEON: i32 = 0x40000000;
    pub const FOS_SUPPORTSTREAMABLEITEMS: i32 = i32::MIN;
}

/// Describes a file dialog (<https://learn.microsoft.com/en-us/windows/win32/shell/common-file-dialog>).
#[derive(Clone, Debug, Default)]
pub struct FileChooserParams {
    /// Handle of the owner (see [`hwnd`](super::windows::hwnd)).
    pub owner: Option<isize>,
    pub open: bool,
    pub title: Option<String>,
    /// Use `&` for mnemonics and `&&` for ampersands.
    pub ok_button_label: Option<String>,
    pub file_name_label: Option<String>,
    /// File name shown in the text field.
    pub file_name: Option<String>,
    pub folder: Option<PathBuf>,
    /// Existing file that is the initial entry in a "Save" dialog. For new files use `file_name`.
    pub save_as_item: Option<PathBuf>,
    /// Folder used if there is no recently used folder. Windows stores the recently used folder of applications.
    pub default_folder: Option<PathBuf>,
    /// Extension added to file names in "Save" dialogs.
    pub default_extension: Option<String>,
    /// See [`options`].
    pub options_set: i32,
    pub options_clear: i32,
    pub file_type_index: usize,
    /// Patterns are for example `"*.txt"` or `"*.*"`.
    pub file_types: Vec<FileType>,
}

/// Invoked on the thread of the dialog if the user approves files. The parameters are the files, the index of the
/// filter and the handle of the dialog. If it returns `false`, the dialog stays open.
pub type FileChooserCallback = Box<dyn FnMut(&[PathBuf], i32, isize) -> bool + Send>;

/// Shows a file dialog and blocks the current thread until the user closes it. Returns `None` on failures.
/// Should be invoked in a new thread to avoid blocking the user interface.
pub fn show_file_chooser(params: FileChooserParams, callback: Option<FileChooserCallback>) -> Option<Chosen> {
    imp::show_file_chooser(params, callback)
}

/// Shows a modal message dialog. Only for use in a [`FileChooserCallback`].
/// Returns the index of the pressed button, or `-1` if closed with the ESC key.
/// The constants for `message_type` are in `flatlaf::swing::option_pane`.
/// If there is no title, the title of the parent is used. In `buttons`, use `&` for mnemonics and `&&` for ampersands.
pub fn show_message_dialog(parent: isize, message_type: i32, title: Option<&str>, text: &str, default_button: usize, buttons: &[&str]) -> i32 {
    imp::show_message_dialog(parent, message_type, title, text, default_button, buttons)
}

/// Shows a message box. Only for use in a [`FileChooserCallback`].
/// See <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-messagebox> for `kind` and the result.
pub fn show_message_box(parent: isize, text: &str, caption: &str, kind: u32) -> i32 {
    imp::show_message_box(parent, text, caption, kind)
}

/// Wraps lines. `measure` returns the number of characters that fit into the maximum width,
/// and the width of the text. Returns the wrapped text, the width of the longest line and the number of lines.
#[cfg_attr(not(windows), allow(dead_code))]
fn wrap_text(text: &[u16], measure: impl Fn(&[u16]) -> (usize, i32)) -> (Vec<u16>, i32, i32) {
    const NEW_LINE: u16 = b'\n' as u16;
    let is_space = |c: u16| c == b' ' as u16 || c == b'\t' as u16;
    let (mut wrapped, mut width, mut count) = (Vec::new(), 0, 0);
    for mut line in text.split(|c| *c == NEW_LINE) {
        loop {
            if count > 0 {
                wrapped.push(NEW_LINE);
            }
            count += 1;
            let (fit, w) = measure(line);
            if fit >= line.len() {
                wrapped.extend_from_slice(line);
                width = width.max(w);
                break;
            }
            // wrap at space or break long word
            let (end, next) = match (1..fit).rev().find(|i| is_space(line[*i])) {
                Some(i) => (i, i + 1),
                None => (fit.max(1), fit.max(1)),
            };
            wrapped.extend_from_slice(&line[..end]);
            width = width.max(measure(&line[..end]).1);
            line = &line[next..];
        }
    }
    (wrapped, width, count)
}

#[cfg(windows)]
mod imp {
    use std::cell::RefCell;
    use std::ffi::{c_void, OsStr, OsString};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::PathBuf;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicU32, Ordering};

    use flatlaf::swing::option_pane;
    use windows_sys::core::{GUID, HRESULT, PCWSTR, PWSTR};
    use windows_sys::Win32::Foundation::{E_NOINTERFACE, HWND, LPARAM, RECT, SIZE, S_FALSE, S_OK, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateFontIndirectW, DeleteDC, DeleteObject, GetDC, GetDeviceCaps, GetTextExtentExPointW, GetTextMetricsW, ReleaseDC, SelectObject, HDC, LOGPIXELSY, TEXTMETRICW,
    };
    use windows_sys::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows_sys::Win32::UI::Shell::{Common::COMDLG_FILTERSPEC, FileOpenDialog, FileSaveDialog, SHCreateItemFromParsingName, SIGDN_FILESYSPATH};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DialogBoxIndirectParamW, EndDialog, EnumChildWindows, GetClientRect, GetSystemMetrics, GetWindowLongW, GetWindowTextW, MessageBoxW, SystemParametersInfoW, BS_DEFPUSHBUTTON, DS_MODALFRAME,
        DS_SETFONT, GWL_ID, GWL_STYLE, IDI_ERROR, IDI_INFORMATION, IDI_QUESTION, IDI_WARNING, NONCLIENTMETRICSW, SM_CXICON, SM_CYICON, SPI_GETNONCLIENTMETRICS, WM_COMMAND, WM_INITDIALOG, WS_BORDER,
        WS_CAPTION, WS_CHILD, WS_GROUP, WS_POPUP, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
    };

    use super::options::{FOS_ALLOWMULTISELECT, FOS_PICKFOLDERS};
    use super::{wrap_text, Chosen, FileChooserCallback, FileChooserParams};

    fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
        s.as_ref().encode_wide().filter(|c| *c != 0).chain([0]).collect()
    }

    //---- COM ----

    const IID_UNKNOWN: GUID = GUID::from_u128(0x00000000_0000_0000_c000_000000000046);
    const IID_OLE_WINDOW: GUID = GUID::from_u128(0x00000114_0000_0000_c000_000000000046);
    const IID_SHELL_ITEM: GUID = GUID::from_u128(0x43826d1e_e718_42ee_bc55_a1e261c37bfe);
    const IID_FILE_OPEN_DIALOG: GUID = GUID::from_u128(0xd57c7288_d4ad_4768_be02_9d969532d960);
    const IID_FILE_SAVE_DIALOG: GUID = GUID::from_u128(0x84bccd23_5fde_4cdb_aea4_af64b83d78ab);
    const IID_FILE_DIALOG_EVENTS: GUID = GUID::from_u128(0x973510db_7d7f_452b_8975_74a85828d354);

    // indices of functions
    const RELEASE: usize = 2;
    const SHELL_ITEM_GET_DISPLAY_NAME: usize = 5;
    const SHELL_ITEM_ARRAY_GET_COUNT: usize = 7;
    const SHELL_ITEM_ARRAY_GET_ITEM_AT: usize = 8;
    const OLE_WINDOW_GET_WINDOW: usize = 3;
    // IFileDialog
    const SHOW: usize = 3;
    const SET_FILE_TYPES: usize = 4;
    const SET_FILE_TYPE_INDEX: usize = 5;
    const GET_FILE_TYPE_INDEX: usize = 6;
    const ADVISE: usize = 7;
    const UNADVISE: usize = 8;
    const SET_OPTIONS: usize = 9;
    const GET_OPTIONS: usize = 10;
    const SET_DEFAULT_FOLDER: usize = 11;
    const SET_FOLDER: usize = 12;
    const SET_FILE_NAME: usize = 15;
    const SET_TITLE: usize = 17;
    const SET_OK_BUTTON_LABEL: usize = 18;
    const SET_FILE_NAME_LABEL: usize = 19;
    const GET_RESULT: usize = 20;
    const SET_DEFAULT_EXTENSION: usize = 22;
    /// IFileOpenDialog
    const GET_RESULTS: usize = 27;
    /// IFileSaveDialog
    const SET_SAVE_AS_ITEM: usize = 27;

    /// Invokes a function of a COM object. The types of the arguments must be the types of the parameters.
    macro_rules! com {
        ($object:expr, $index:expr $(, $arg:expr => $ty:ty)*) => {{
            let this = $object;
            let f = *(*this.cast::<*const *const c_void>()).add($index);
            std::mem::transmute::<*const c_void, unsafe extern "system" fn(*mut c_void $(, $ty)*) -> HRESULT>(f)(this $(, $arg)*)
        }};
    }

    /// Reference to a COM object.
    struct Object(*mut c_void);

    impl Drop for Object {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: the object is valid because it has a reference
                unsafe { com!(self.0, RELEASE) };
            }
        }
    }

    impl Object {
        fn new() -> Object {
            Object(null_mut())
        }
        fn shell_item(path: &Option<PathBuf>) -> Option<Object> {
            let mut o = Object::new();
            let path = wide(path.as_ref()?);
            // SAFETY: arguments are valid for the duration of the call
            unsafe { SHCreateItemFromParsingName(path.as_ptr(), null_mut(), &IID_SHELL_ITEM, &mut o.0) };
            (!o.0.is_null()).then_some(o)
        }
        /// # Safety
        /// Must be a shell item.
        unsafe fn path(&self) -> Option<PathBuf> {
            let mut p: PWSTR = null_mut();
            unsafe {
                check(com!(self.0, SHELL_ITEM_GET_DISPLAY_NAME, SIGDN_FILESYSPATH => i32, &mut p => *mut PWSTR))?;
                let len = (0..).take_while(|i| *p.add(*i) != 0).count();
                let path = OsString::from_wide(std::slice::from_raw_parts(p, len));
                CoTaskMemFree(p.cast());
                Some(path.into())
            }
        }
    }

    fn check(r: HRESULT) -> Option<()> {
        (r == S_OK).then_some(())
    }

    struct CoInitializer;
    impl CoInitializer {
        fn new() -> Option<CoInitializer> {
            // SAFETY: function has no preconditions
            let r = unsafe { CoInitializeEx(null(), (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32) };
            (r >= 0).then_some(CoInitializer)
        }
    }
    impl Drop for CoInitializer {
        fn drop(&mut self) {
            // SAFETY: was initialized on this thread
            unsafe { CoUninitialize() };
        }
    }

    //---- events ----

    type EventFn = unsafe extern "system" fn(*mut EventHandler, *mut c_void) -> HRESULT;
    type EventFn2 = unsafe extern "system" fn(*mut EventHandler, *mut c_void, *mut c_void) -> HRESULT;
    type EventFn3 = unsafe extern "system" fn(*mut EventHandler, *mut c_void, *mut c_void, *mut i32) -> HRESULT;

    /// Functions of `IFileDialogEvents`.
    #[repr(C)]
    struct EventHandlerFunctions {
        query_interface: unsafe extern "system" fn(*mut EventHandler, *const GUID, *mut *mut c_void) -> HRESULT,
        add_ref: unsafe extern "system" fn(*mut EventHandler) -> u32,
        release: unsafe extern "system" fn(*mut EventHandler) -> u32,
        on_file_ok: EventFn,
        on_folder_changing: EventFn2,
        on_folder_change: EventFn,
        on_selection_change: EventFn,
        on_share_violation: EventFn3,
        on_type_change: EventFn,
        on_overwrite: EventFn3,
    }

    #[repr(C)]
    struct EventHandler {
        functions: *const EventHandlerFunctions,
        references: AtomicU32,
        open: bool,
        callback: RefCell<Option<FileChooserCallback>>,
    }

    static EVENT_HANDLER_FUNCTIONS: EventHandlerFunctions = EventHandlerFunctions {
        query_interface,
        add_ref,
        release,
        on_file_ok,
        on_folder_changing: ignore2,
        on_folder_change: ignore,
        on_selection_change: ignore,
        on_share_violation: ignore3,
        on_type_change: ignore,
        on_overwrite: ignore3,
    };

    impl EventHandler {
        fn create(open: bool, callback: Option<FileChooserCallback>) -> Object {
            let h = EventHandler { functions: &EVENT_HANDLER_FUNCTIONS, references: AtomicU32::new(1), open, callback: RefCell::new(callback) };
            Object(Box::into_raw(Box::new(h)).cast())
        }
    }

    unsafe extern "system" fn query_interface(this: *mut EventHandler, id: *const GUID, result: *mut *mut c_void) -> HRESULT {
        // SAFETY: arguments are valid; same for functions below
        unsafe {
            let id = &*id;
            let is = |i: &GUID| (i.data1, i.data2, i.data3, i.data4) == (id.data1, id.data2, id.data3, id.data4);
            if !is(&IID_FILE_DIALOG_EVENTS) && !is(&IID_UNKNOWN) {
                *result = null_mut();
                return E_NOINTERFACE;
            }
            add_ref(this);
            *result = this.cast();
        }
        S_OK
    }
    unsafe extern "system" fn add_ref(this: *mut EventHandler) -> u32 {
        unsafe { (*this).references.fetch_add(1, Ordering::AcqRel) + 1 }
    }
    unsafe extern "system" fn release(this: *mut EventHandler) -> u32 {
        unsafe {
            let count = (*this).references.fetch_sub(1, Ordering::AcqRel) - 1;
            if count == 0 {
                drop(Box::from_raw(this));
            }
            count
        }
    }
    unsafe extern "system" fn on_file_ok(this: *mut EventHandler, dialog: *mut c_void) -> HRESULT {
        unsafe {
            let this = &*this;
            let Ok(mut callback) = this.callback.try_borrow_mut() else { return S_FALSE };
            let Some(callback) = callback.as_mut() else { return S_OK };
            let files = files(dialog, this.open).unwrap_or_default();
            let mut window = Object::new();
            let mut hwnd: HWND = null_mut();
            // query interface
            if com!(dialog, 0, &IID_OLE_WINDOW => *const GUID, &mut window.0 => *mut *mut c_void) >= 0 {
                com!(window.0, OLE_WINDOW_GET_WINDOW, &mut hwnd => *mut HWND);
            }
            if callback(&files, file_type_index(dialog), hwnd as isize) {
                S_OK
            } else {
                S_FALSE
            }
        }
    }
    unsafe extern "system" fn ignore(_this: *mut EventHandler, _dialog: *mut c_void) -> HRESULT {
        S_OK
    }
    unsafe extern "system" fn ignore2(_this: *mut EventHandler, _dialog: *mut c_void, _item: *mut c_void) -> HRESULT {
        S_OK
    }
    unsafe extern "system" fn ignore3(_this: *mut EventHandler, _dialog: *mut c_void, _item: *mut c_void, _response: *mut i32) -> HRESULT {
        S_OK
    }

    //---- file chooser ----

    /// # Safety
    /// `dialog` must be an `IFileDialog`.
    unsafe fn file_type_index(dialog: *mut c_void) -> i32 {
        let mut index = 0;
        if unsafe { com!(dialog, GET_FILE_TYPE_INDEX, &mut index => *mut u32) } == S_OK {
            index as i32 - 1
        } else {
            -1
        }
    }

    /// # Safety
    /// `dialog` must be an `IFileOpenDialog` or `IFileSaveDialog`.
    unsafe fn files(dialog: *mut c_void, open: bool) -> Option<Vec<PathBuf>> {
        let item = Object::new;
        unsafe {
            if !open {
                let mut i = item();
                check(com!(dialog, GET_RESULT, &mut i.0 => *mut *mut c_void))?;
                return Some(vec![i.path()?]);
            }
            let mut items = Object::new();
            let mut count = 0u32;
            check(com!(dialog, GET_RESULTS, &mut items.0 => *mut *mut c_void))?;
            check(com!(items.0, SHELL_ITEM_ARRAY_GET_COUNT, &mut count => *mut u32))?;
            (0..count)
                .map(|n| {
                    let mut i = item();
                    check(com!(items.0, SHELL_ITEM_ARRAY_GET_ITEM_AT, n => u32, &mut i.0 => *mut *mut c_void))?;
                    i.path()
                })
                .collect()
        }
    }

    pub fn show_file_chooser(mut p: FileChooserParams, callback: Option<FileChooserCallback>) -> Option<Chosen> {
        let _com = CoInitializer::new()?;

        // handle limitations (without this, some functions fail)
        if p.options_set & FOS_PICKFOLDERS != 0 {
            p.open = true;
            p.file_types.clear();
        }
        if !p.open {
            p.options_set &= !FOS_ALLOWMULTISELECT;
        }
        let open = p.open;

        // SAFETY: types of arguments match the declarations of the COM interfaces; strings live longer than the calls
        unsafe {
            let mut dialog = Object::new();
            let (class, id) = if open { (&FileOpenDialog, &IID_FILE_OPEN_DIALOG) } else { (&FileSaveDialog, &IID_FILE_SAVE_DIALOG) };
            check(CoCreateInstance(class, null_mut(), CLSCTX_INPROC_SERVER, id, &mut dialog.0))?;
            let d = dialog.0;

            // title, etc.
            for (index, s) in [
                (SET_TITLE, &p.title),
                (SET_OK_BUTTON_LABEL, &p.ok_button_label),
                (SET_FILE_NAME_LABEL, &p.file_name_label),
                (SET_FILE_NAME, &p.file_name),
                (SET_DEFAULT_EXTENSION, &p.default_extension),
            ] {
                if let Some(s) = s {
                    let s = wide(s);
                    check(com!(d, index, s.as_ptr() => PCWSTR))?;
                }
            }
            for (index, path) in [(SET_FOLDER, &p.folder), (SET_SAVE_AS_ITEM, &p.save_as_item), (SET_DEFAULT_FOLDER, &p.default_folder)] {
                if index == SET_SAVE_AS_ITEM && open {
                    continue;
                }
                if let Some(item) = Object::shell_item(path) {
                    check(com!(d, index, item.0 => *mut c_void))?;
                }
            }

            // options
            let mut options = 0u32;
            check(com!(d, GET_OPTIONS, &mut options => *mut u32))?;
            check(com!(d, SET_OPTIONS, options & !(p.options_clear as u32) | p.options_set as u32 => u32))?;

            // filter
            let types: Vec<_> = p.file_types.iter().map(|t| (wide(&t.name), wide(t.patterns.join(";")))).collect();
            let specs: Vec<_> = types.iter().map(|t| COMDLG_FILTERSPEC { pszName: t.0.as_ptr(), pszSpec: t.1.as_ptr() }).collect();
            if !specs.is_empty() {
                check(com!(d, SET_FILE_TYPES, specs.len() as u32 => u32, specs.as_ptr() => *const COMDLG_FILTERSPEC))?;
                if p.file_type_index > 0 {
                    check(com!(d, SET_FILE_TYPE_INDEX, (p.file_type_index + 1).min(specs.len()) as u32 => u32))?;
                }
            }

            // event handler
            let handler = EventHandler::create(open, callback);
            let mut cookie = 0u32;
            check(com!(d, ADVISE, handler.0 => *mut c_void, &mut cookie => *mut u32))?;

            // show dialog
            let r = com!(d, SHOW, p.owner.unwrap_or(0) as HWND => HWND);
            com!(d, UNADVISE, cookie => u32);

            let file_type_index = file_type_index(d);
            // HRESULT_FROM_WIN32( ERROR_CANCELLED )
            if r == 0x8007_04c7_u32 as i32 {
                return Some(Chosen { files: Vec::new(), file_type_index });
            }
            check(r)?;
            Some(Chosen { files: files(d, open)?, file_type_index })
        }
    }

    //---- message dialog ----

    const ID_BUTTON1: i32 = 101;

    // values in dialog units
    const INSETS_TOP: i32 = 12;
    const INSETS_LEFT: i32 = 12;
    const INSETS_RIGHT: i32 = 12;
    const INSETS_BOTTOM: i32 = 6;
    const ICON_TEXT_GAP: i32 = 8;
    const LABEL_MIN_WIDTH: i32 = 100;
    const LABEL_MAX_WIDTH: i32 = 250;
    const LABEL_HEIGHT: i32 = 8;
    const BUTTON_WIDTH: i32 = 50;
    const BUTTON_HEIGHT: i32 = 12;
    const BUTTON_GAP: i32 = 5;
    const BUTTON_TOP_GAP: i32 = 14;
    const BUTTON_LEFT_RIGHT_GAP: i32 = 8;

    // window classes
    const BUTTON: u16 = 0x0080;
    const STATIC: u16 = 0x0082;
    // styles of static controls
    const SS_ICON: u32 = 0x3;
    const SS_NOPREFIX: u32 = 0x80;
    const SS_EDITCONTROL: u32 = 0x2000;

    fn mul_div(a: i32, b: i32, c: i32) -> i32 {
        ((a as i64 * b as i64) as f64 / c.max(1) as f64).round() as i32
    }

    /// Font of messages.
    struct Font {
        dc: HDC,
        font: *mut c_void,
        face: Vec<u16>,
        points: i32,
        /// size of dialog units
        base: (i32, i32),
    }

    impl Drop for Font {
        fn drop(&mut self) {
            // SAFETY: were created in `new()`
            unsafe {
                DeleteDC(self.dc);
                DeleteObject(self.font);
            }
        }
    }

    impl Font {
        fn new(owner: HWND) -> Option<Font> {
            // SAFETY: arguments are valid for the duration of the calls
            unsafe {
                let mut m: NONCLIENTMETRICSW = std::mem::zeroed();
                m.cbSize = size_of::<NONCLIENTMETRICSW>() as u32;
                if SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, 0, (&raw mut m).cast(), 0) == 0 {
                    return None;
                }
                let f = m.lfMessageFont;
                let owner_dc = GetDC(owner);
                let dc = CreateCompatibleDC(owner_dc);
                ReleaseDC(owner, owner_dc);
                let mut font = Font { dc, font: CreateFontIndirectW(&f), face: f.lfFaceName.iter().copied().take_while(|c| *c != 0).collect(), points: f.lfHeight, base: (0, 0) };
                let mut tm: TEXTMETRICW = std::mem::zeroed();
                if dc.is_null() || font.font.is_null() || SelectObject(dc, font.font).is_null() || GetTextMetricsW(dc, &mut tm) == 0 {
                    return None;
                }
                font.base = (tm.tmAveCharWidth, tm.tmHeight);
                if f.lfHeight < 0 {
                    font.points = mul_div(-f.lfHeight, 72, GetDeviceCaps(dc, LOGPIXELSY as i32));
                }
                Some(font)
            }
        }
        fn dlu_x(&self, px: i32) -> i32 {
            mul_div(px, 4, self.base.0)
        }
        fn dlu_y(&self, px: i32) -> i32 {
            mul_div(px, 8, self.base.1)
        }
        /// Number of characters that fit into the maximum width of the label, and width in dialog units.
        fn measure(&self, s: &[u16]) -> (usize, i32) {
            let (mut fit, mut size) = (0, SIZE { cx: 0, cy: 0 });
            let max = mul_div(LABEL_MAX_WIDTH, self.base.0, 4);
            // SAFETY: arguments are valid for the duration of the call
            unsafe { GetTextExtentExPointW(self.dc, s.as_ptr(), s.len() as i32, max, &mut fit, null_mut(), &mut size) };
            (fit as usize, self.dlu_x(size.cx))
        }
    }

    /// Template of a dialog (<https://learn.microsoft.com/en-us/windows/win32/dlgbox/using-dialog-boxes#creating-a-template-in-memory>).
    #[derive(Default)]
    struct Template(Vec<u16>);

    impl Template {
        fn dword(&mut self, v: u32) {
            self.0.extend([v as u16, (v >> 16) as u16]);
        }
        fn words(&mut self, v: &[i32]) {
            self.0.extend(v.iter().map(|v| *v as u16));
        }
        fn string(&mut self, s: &[u16]) {
            self.0.extend_from_slice(s);
            self.0.push(0);
        }
        fn item(&mut self, style: u32, bounds: [i32; 4], id: i32, class: u16, text: &[u16]) {
            if !self.0.len().is_multiple_of(2) {
                self.0.push(0);
            }
            self.dword(style | WS_CHILD | WS_VISIBLE);
            self.dword(0);
            self.words(&bounds);
            self.words(&[id, 0xffff]);
            self.0.push(class);
            self.string(text);
            // creation data
            self.0.push(0);
        }
        /// Template with the necessary alignment.
        fn build(self) -> Vec<u32> {
            self.0.chunks(2).map(|c| c[0] as u32 | (c.get(1).copied().unwrap_or(0) as u32) << 16).collect()
        }
    }

    fn create_template(owner: HWND, message_type: i32, title: &[u16], text: &str, default_button: usize, buttons: &[Vec<u16>]) -> Option<Vec<u32>> {
        let font = Font::new(owner)?;

        // layout icon
        let icon = match message_type {
            option_pane::ERROR_MESSAGE => IDI_ERROR,
            option_pane::INFORMATION_MESSAGE => IDI_INFORMATION,
            option_pane::WARNING_MESSAGE => IDI_WARNING,
            option_pane::QUESTION_MESSAGE => IDI_QUESTION,
            _ => null(),
        };
        let (ix, iy) = (INSETS_LEFT, INSETS_TOP);
        // SAFETY: function has no preconditions
        let (iw, ih) = unsafe { (font.dlu_x(GetSystemMetrics(SM_CXICON)), font.dlu_y(GetSystemMetrics(SM_CYICON))) };

        // layout text
        let tx = ix + if icon.is_null() { 0 } else { iw + ICON_TEXT_GAP };
        let mut ty = iy;
        let text: Vec<u16> = text.encode_utf16().filter(|c| *c != 0).collect();
        let (text, tw, lines) = wrap_text(&text, |s| font.measure(s));
        let tw = tw.clamp(LABEL_MIN_WIDTH, LABEL_MAX_WIDTH);
        let th = lines * LABEL_HEIGHT;
        if !icon.is_null() && th < ih {
            // vertically center text
            ty += (ih - th) / 2;
        }

        // layout buttons
        let widths: Vec<i32> = buttons.iter().map(|b| (font.measure(b).1 + 16).max(BUTTON_WIDTH)).collect();
        let button_width = widths.iter().sum::<i32>() + BUTTON_GAP * (widths.len() as i32 - 1).max(0);

        // layout dialog
        let dw = (tx + tw + INSETS_RIGHT).max(button_width + BUTTON_LEFT_RIGHT_GAP * 2);
        let dh = (iy + ih).max(ty + th) + BUTTON_TOP_GAP + BUTTON_HEIGHT + INSETS_BOTTOM;
        // center dialog in owner
        let (mut dx, mut dy) = (0, 0);
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        // SAFETY: `r` is valid for the duration of the call
        if unsafe { GetClientRect(owner, &mut r) } != 0 {
            dx = (font.dlu_x(r.right - r.left) - dw) / 2;
            dy = (font.dlu_y(r.bottom - r.top) - dh) / 2;
        }

        // dialog
        let mut t = Template::default();
        t.dword(WS_POPUP | WS_BORDER | WS_SYSMENU | WS_CAPTION | (DS_MODALFRAME | DS_SETFONT) as u32);
        t.dword(0);
        t.words(&[1 + i32::from(!icon.is_null()) + buttons.len() as i32, dx, dy, dw, dh]);
        // no menu, default class
        t.words(&[0, 0]);
        t.string(title);
        t.words(&[font.points]);
        t.string(&font.face);

        // icon and text
        if !icon.is_null() {
            t.item(SS_ICON, [ix, iy, iw, ih], ID_BUTTON1 - 1, STATIC, &[0xffff]);
            // replace terminator of text with resource identifier
            let i = t.0.len() - 2;
            t.0[i] = icon as usize as u16;
        }
        t.item(SS_NOPREFIX | SS_EDITCONTROL, [tx, ty, tw, th], ID_BUTTON1 - 2, STATIC, &text);

        // buttons
        let mut bx = dw - button_width - BUTTON_LEFT_RIGHT_GAP;
        let by = dh - BUTTON_HEIGHT - INSETS_BOTTOM;
        for (i, (b, w)) in buttons.iter().zip(widths).enumerate() {
            let is_default = i == default_button.min(buttons.len() - 1);
            let style = WS_TABSTOP | if i == 0 { WS_GROUP } else { 0 } | if is_default { BS_DEFPUSHBUTTON as u32 } else { 0 };
            t.item(style, [bx, by, w, BUTTON_HEIGHT], ID_BUTTON1 + i as i32, BUTTON, b);
            bx += w + BUTTON_GAP;
        }
        Some(t.build())
    }

    unsafe extern "system" fn focus_default_button(hwnd: HWND, _l: LPARAM) -> i32 {
        // SAFETY: the window belongs to this thread
        unsafe {
            if GetWindowLongW(hwnd, GWL_ID) >= ID_BUTTON1 && GetWindowLongW(hwnd, GWL_STYLE) & BS_DEFPUSHBUTTON != 0 {
                SetFocus(hwnd);
                return 0;
            }
        }
        1
    }

    unsafe extern "system" fn dialog_proc(hwnd: HWND, msg: u32, w: WPARAM, _l: LPARAM) -> isize {
        // SAFETY: the window belongs to this thread
        unsafe {
            match msg {
                WM_INITDIALOG => {
                    EnumChildWindows(hwnd, Some(focus_default_button), 0);
                }
                WM_COMMAND => {
                    EndDialog(hwnd, w as isize);
                    return 1;
                }
                _ => {}
            }
        }
        0
    }

    pub fn show_message_dialog(parent: isize, message_type: i32, title: Option<&str>, text: &str, default_button: usize, buttons: &[&str]) -> i32 {
        let owner = parent as HWND;
        let title: Vec<u16> = match title {
            Some(t) => t.encode_utf16().collect(),
            None => {
                let mut t = [0u16; 100];
                // SAFETY: buffer has the specified size
                let len = if owner.is_null() { 0 } else { unsafe { GetWindowTextW(owner, t.as_mut_ptr(), 100) } };
                t[..len.max(0) as usize].to_vec()
            }
        };
        let buttons: Vec<Vec<u16>> = buttons.iter().map(|b| b.encode_utf16().filter(|c| *c != 0).collect()).collect();
        let Some(template) = create_template(owner, message_type, &title, text, default_button, &buttons) else { return -1 };
        // SAFETY: the template is valid and has the necessary alignment
        let r = unsafe { DialogBoxIndirectParamW(null_mut(), template.as_ptr().cast(), owner, Some(dialog_proc), 0) } as i32;
        // the high-order word is the notification code
        if r >= ID_BUTTON1 { r - ID_BUTTON1 } else { -1 }
    }

    pub fn show_message_box(parent: isize, text: &str, caption: &str, kind: u32) -> i32 {
        let (text, caption) = (wide(text), wide(caption));
        // SAFETY: strings are valid for the duration of the call
        unsafe { MessageBoxW(parent as HWND, text.as_ptr(), caption.as_ptr(), kind) }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{Chosen, FileChooserCallback, FileChooserParams};

    pub fn show_file_chooser(_p: FileChooserParams, _callback: Option<FileChooserCallback>) -> Option<Chosen> {
        None
    }
    pub fn show_message_dialog(_parent: isize, _message_type: i32, _title: Option<&str>, _text: &str, _default_button: usize, _buttons: &[&str]) -> i32 {
        -1
    }
    pub fn show_message_box(_parent: isize, _text: &str, _caption: &str, _kind: u32) -> i32 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::wrap_text;

    #[test]
    fn wrap() {
        // each character is one unit wide; maximum width is 10
        let wrap = |s: &str| {
            let s: Vec<u16> = s.encode_utf16().collect();
            let (s, w, n) = wrap_text(&s, |s| (s.len().min(10), s.len() as i32));
            (String::from_utf16(&s).unwrap(), w, n)
        };
        assert_eq!(wrap(""), (String::new(), 0, 1));
        assert_eq!(wrap("abc\n\ndef gh"), ("abc\n\ndef gh".to_string(), 6, 3));
        assert_eq!(wrap("some text that is long"), ("some text\nthat is\nlong".to_string(), 9, 3));
        assert_eq!(wrap("abcdefghijklmno pq"), ("abcdefghij\nklmno pq".to_string(), 10, 2));
    }
}
