//! File and message dialogs of macOS (`FlatNativeMacLibrary.showFileChooser()` and `showMessageDialog()`).

use std::path::PathBuf;

use super::{Chosen, FileType};

/// Options for file dialogs.
pub mod options {
    // NSOpenPanel
    /// Default.
    pub const FC_CAN_CHOOSE_FILES: i32 = 1 << 0;
    pub const FC_CAN_CHOOSE_DIRECTORIES: i32 = 1 << 1;
    /// Default.
    pub const FC_RESOLVES_ALIASES: i32 = 1 << 2;
    pub const FC_ALLOWS_MULTIPLE_SELECTION: i32 = 1 << 3;
    pub const FC_ACCESSORY_VIEW_DISCLOSED: i32 = 1 << 4;
    // NSSavePanel
    /// Default for "Save" dialogs.
    pub const FC_SHOWS_TAG_FIELD: i32 = 1 << 8;
    /// Default for "Save" dialogs.
    pub const FC_CAN_CREATE_DIRECTORIES: i32 = 1 << 9;
    pub const FC_CAN_SELECT_HIDDEN_EXTENSION: i32 = 1 << 10;
    pub const FC_SHOWS_HIDDEN_FILES: i32 = 1 << 11;
    pub const FC_EXTENSION_HIDDEN: i32 = 1 << 12;
    pub const FC_ALLOWS_OTHER_FILE_TYPES: i32 = 1 << 13;
    pub const FC_TREATS_FILE_PACKAGES_AS_DIRECTORIES: i32 = 1 << 14;
    /// Shows the combo box also if there is only one filter.
    pub const FC_SHOW_SINGLE_FILTER_FIELD: i32 = 1 << 24;
}

/// Describes a file dialog (<https://developer.apple.com/documentation/appkit/nsopenpanel> or
/// <https://developer.apple.com/documentation/appkit/nssavepanel>).
#[derive(Clone, Debug, Default)]
pub struct FileChooserParams {
    pub dark: Option<bool>,
    pub open: bool,
    /// Displayed at the top of "Save" dialogs.
    pub title: Option<String>,
    /// Text of the default button.
    pub prompt: Option<String>,
    /// Displayed at the top of dialogs.
    pub message: Option<String>,
    /// Displayed in front of the filter combo box.
    pub filter_field_label: Option<String>,
    /// Displayed in front of the filename text field in "Save" dialogs.
    pub name_field_label: Option<String>,
    /// File name shown in "Save" dialogs.
    pub name_field_string_value: Option<String>,
    pub directory: Option<PathBuf>,
    /// See [`options`].
    pub options_set: i32,
    pub options_clear: i32,
    pub file_type_index: usize,
    /// Patterns are file name extensions (e.g. `"txt"`) or `"*"`.
    pub file_types: Vec<FileType>,
}

/// Invoked on the main thread if the user approves files. The parameters are the files, the index of the
/// filter and the parent for [`show_message_dialog`]. If it returns `false`, the dialog stays open.
pub type FileChooserCallback = Box<dyn FnMut(&[PathBuf], i32, isize) -> bool>;

/// Shows a file dialog and waits until the user closes it. Returns `None` on failures.
///
/// Must be invoked on the main thread, but not while an event is processed (see [`run_on_main_loop`]).
pub fn show_file_chooser(params: FileChooserParams, callback: Option<FileChooserCallback>) -> Option<Chosen> {
    imp::show_file_chooser(params, callback)
}

/// Shows an alert (<https://developer.apple.com/documentation/appkit/nsalert>). Only for use in a [`FileChooserCallback`].
/// Returns the index of the pressed button. An "OK" button is shown if there are no buttons.
/// The constants for `message_type` are in `flatlaf::swing::option_pane`.
pub fn show_message_dialog(parent: isize, message_type: i32, message_text: &str, informative_text: Option<&str>, default_button: usize, buttons: &[&str]) -> i32 {
    imp::show_message_dialog(parent, message_type, message_text, informative_text, default_button, buttons)
}

/// Runs a function on the main thread after the current event was processed. The function may run a modal
/// event loop, in which the windows of the application are still painted. Must be invoked on the main thread.
pub fn run_on_main_loop(f: impl FnOnce() + 'static) -> bool {
    imp::run_on_main_loop(f)
}

#[cfg(target_os = "macos")]
mod imp {
    use std::cell::{Cell, RefCell};
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};

    use block2::RcBlock;
    use flatlaf::swing::option_pane;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, Bool, NSObjectProtocol, Sel};
    use objc2::{class, declare_class, msg_send, msg_send_id, mutability, sel, ClassType, DeclaredClass};
    use objc2_app_kit::{
        NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSEventModifierFlags, NSMenuItem,
        NSModalResponseOK, NSOpenPanel, NSPopUpButton, NSSavePanel, NSTextField, NSView, NSWindow,
    };
    use objc2_foundation::{MainThreadMarker, NSArray, NSError, NSNotification, NSObject, NSPoint, NSRect, NSRunLoop, NSSize, NSString, NSURL};

    use super::options::*;
    use super::{Chosen, FileChooserCallback, FileChooserParams, FileType};

    /// Edit commands that need a menu item in the main menu bar to work in file dialogs.
    fn edit_commands() -> [(&'static str, NSEventModifierFlags, Sel); 6] {
        let cmd = NSEventModifierFlags::NSEventModifierFlagCommand;
        [
            ("x", cmd, sel!(cut:)),
            ("c", cmd, sel!(copy:)),
            ("v", cmd, sel!(paste:)),
            ("a", cmd, sel!(selectAll:)),
            ("z", cmd, sel!(undo:)),
            ("z", cmd | NSEventModifierFlags::NSEventModifierFlagShift, sel!(redo:)),
        ]
    }
    /// Tag of invisible items that are added to the application menu.
    const EDIT_COMMAND_TAG: isize = 0x464c_4146;

    //---- delegate ----

    struct Vars {
        /// is alive as long as the delegate is used
        panel: *const NSSavePanel,
        filters: Vec<FileType>,
        filter_index: Cell<i32>,
        callback: RefCell<Option<FileChooserCallback>>,
        /// other files that will be validated
        remaining: RefCell<Vec<PathBuf>>,
        disabled_items: RefCell<Vec<Retained<NSMenuItem>>>,
    }

    declare_class!(
        struct FileChooserDelegate;

        // SAFETY: NSObject has no subclassing requirements, and the class does not implement `Drop`
        unsafe impl ClassType for FileChooserDelegate {
            type Super = NSObject;
            type Mutability = mutability::MainThreadOnly;
            const NAME: &'static str = "FlatLafFileChooserDelegate";
        }

        impl DeclaredClass for FileChooserDelegate {
            type Ivars = Vars;
        }

        unsafe impl NSObjectProtocol for FileChooserDelegate {}

        unsafe impl FileChooserDelegate {
            #[method(selectFormat:)]
            fn select_format(&self, sender: &NSPopUpButton) {
                // SAFETY: invoked on the main thread
                self.select_format_at(unsafe { sender.indexOfSelectedItem() } as i32);
            }

            // NSOpenSavePanelDelegate
            #[method(panel:validateURL:error:)]
            fn validate_url(&self, _sender: &AnyObject, url: &NSURL, _error: *mut *mut NSError) -> Bool {
                Bool::new(self.validate(path_of(url)))
            }

            // NSWindowDelegate
            #[method(windowDidBecomeMain:)]
            fn did_become_main(&self, _n: &NSNotification) {
                self.install_menu_items();
            }
            #[method(windowDidResignMain:)]
            fn did_resign_main(&self, _n: &NSNotification) {
                self.uninstall_menu_items();
            }
        }
    );

    impl FileChooserDelegate {
        fn new(mtm: MainThreadMarker, panel: &NSSavePanel, filters: Vec<FileType>, callback: Option<FileChooserCallback>) -> Retained<Self> {
            let this = mtm.alloc().set_ivars(Vars {
                panel,
                filters,
                filter_index: Cell::new(-1),
                callback: RefCell::new(callback),
                remaining: RefCell::default(),
                disabled_items: RefCell::default(),
            });
            // SAFETY: `init` of NSObject
            unsafe { msg_send_id![super(this), init] }
        }
        fn panel(&self) -> &NSSavePanel {
            // SAFETY: the panel lives longer than the delegate
            unsafe { &*self.ivars().panel }
        }

        fn init_filters(&self, mtm: MainThreadMarker, p: &FileChooserParams) {
            let filters = &self.ivars().filters;
            if filters.is_empty() {
                return;
            }
            // no combo box if there is only one filter
            if filters.len() <= 1 && p.options_set & FC_SHOW_SINGLE_FILTER_FIELD == 0 {
                self.select_format_at(0);
                return;
            }
            // SAFETY: invoked on the main thread; the target lives longer than the panel is shown
            unsafe {
                let zero = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0));
                let label: Retained<NSTextField> = NSTextField::initWithFrame(mtm.alloc(), zero);
                label.setStringValue(&NSString::from_str(p.filter_field_label.as_deref().unwrap_or("Format:")));
                label.setEditable(false);
                label.setBordered(false);
                label.setBezeled(false);
                label.setDrawsBackground(false);

                let combo_box = NSPopUpButton::initWithFrame_pullsDown(mtm.alloc(), zero, false);
                let names: Vec<_> = filters.iter().map(|f| NSString::from_str(&f.name)).collect();
                combo_box.addItemsWithTitles(&NSArray::from_vec(names));
                combo_box.selectItemAtIndex(p.file_type_index.min(filters.len() - 1) as isize);
                combo_box.setTarget(Some(self));
                combo_box.setAction(Some(sel!(selectFormat:)));

                let view: Retained<NSView> = NSView::initWithFrame(mtm.alloc(), zero);
                view.addSubview(&label);
                view.addSubview(&combo_box);

                // layout
                const GAP: f64 = 12.0;
                const MIN_WIDTH: f64 = 140.0;
                label.setTranslatesAutoresizingMaskIntoConstraints(false);
                combo_box.setTranslatesAutoresizingMaskIntoConstraints(false);
                let width = label.intrinsicContentSize().width + GAP + combo_box.intrinsicContentSize().width.max(MIN_WIDTH);
                view.addConstraints(&NSArray::from_vec(vec![
                    label.leadingAnchor().constraintEqualToAnchor_constant(&view.centerXAnchor(), -(width / 2.0).floor()),
                    combo_box.leadingAnchor().constraintEqualToAnchor_constant(&label.trailingAnchor(), GAP),
                    combo_box.widthAnchor().constraintGreaterThanOrEqualToConstant(MIN_WIDTH),
                    combo_box.topAnchor().constraintEqualToAnchor_constant(&view.topAnchor(), 8.0),
                    combo_box.bottomAnchor().constraintEqualToAnchor_constant(&view.bottomAnchor(), -8.0),
                    label.firstBaselineAnchor().constraintEqualToAnchor(&combo_box.firstBaselineAnchor()),
                ]));
                self.panel().setAccessoryView(Some(&view));
            }
            self.select_format_at(p.file_type_index as i32);
        }

        fn select_format_at(&self, index: i32) {
            let vars = self.ivars();
            let index = index.clamp(0, vars.filters.len() as i32 - 1);
            let types = &vars.filters[index as usize].patterns;
            let types = (!types.iter().any(|t| t == "*")).then(|| NSArray::from_vec(types.iter().map(|t| NSString::from_str(t)).collect()));
            // `allowedFileTypes` is deprecated, but the newer `allowedContentTypes` has some problems
            // SAFETY: types match the property; invoked on the main thread
            let () = unsafe { msg_send![self.panel(), setAllowedFileTypes: types.as_deref()] };
            vars.filter_index.set(index);
        }

        fn validate(&self, file: PathBuf) -> bool {
            let vars = self.ivars();
            let Ok(mut callback) = vars.callback.try_borrow_mut() else { return false };
            let Some(callback) = callback.as_mut() else { return true };
            let files = files_of(self.panel());

            // if multiple files are selected, this is invoked for each file, but the callback only for the first one
            if files.len() > 1 {
                let mut remaining = vars.remaining.borrow_mut();
                if remaining.is_empty() {
                    *remaining = files.iter().filter(|f| **f != file).cloned().collect();
                } else {
                    remaining.retain(|f| *f != file);
                    return true;
                }
            }
            let approved = callback(&files, vars.filter_index.get(), vars.panel as isize);
            if !approved {
                vars.remaining.borrow_mut().clear();
            }
            approved
        }

        fn install_menu_items(&self) {
            let mtm = MainThreadMarker::from(self);
            // SAFETY: invoked on the main thread
            unsafe {
                let Some(menu) = NSApplication::sharedApplication(mtm).mainMenu() else { return };
                // disable menus because the file dialog is modal
                let mut disabled = self.ivars().disabled_items.borrow_mut();
                for item in (1..menu.numberOfItems()).filter_map(|i| menu.itemAtIndex(i)).filter(|i| i.isEnabled()) {
                    item.setEnabled(false);
                    disabled.push(item);
                }
                // shortcuts (e.g. for "Paste") require a menu item with the corresponding selector
                let Some(menu) = menu.itemAtIndex(0).and_then(|i| i.submenu()) else { return };
                for (key, modifiers, action) in edit_commands() {
                    let item = NSMenuItem::new(mtm);
                    item.setKeyEquivalent(&NSString::from_str(key));
                    item.setKeyEquivalentModifierMask(modifiers);
                    item.setAction(Some(action));
                    item.setTag(EDIT_COMMAND_TAG);
                    let view: Retained<NSView> = NSView::initWithFrame(mtm.alloc(), NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)));
                    item.setView(Some(&view));
                    menu.addItem(&item);
                }
            }
        }
        fn uninstall_menu_items(&self) {
            // SAFETY: invoked on the main thread
            unsafe {
                for item in self.ivars().disabled_items.take() {
                    item.setEnabled(true);
                }
                let Some(menu) = NSApplication::sharedApplication(MainThreadMarker::from(self)).mainMenu() else { return };
                let Some(menu) = menu.itemAtIndex(0).and_then(|i| i.submenu()) else { return };
                for i in (0..menu.numberOfItems()).rev() {
                    if menu.itemAtIndex(i).is_some_and(|i| i.tag() == EDIT_COMMAND_TAG) {
                        menu.removeItemAtIndex(i);
                    }
                }
            }
        }
    }

    //---- helper ----

    fn path_of(url: &NSURL) -> PathBuf {
        // SAFETY: invoked on the main thread; the string is copied before the URL is released
        unsafe {
            let path: *const std::ffi::c_char = msg_send![url, fileSystemRepresentation];
            if path.is_null() {
                return PathBuf::new();
            }
            Path::new(OsStr::from_bytes(std::ffi::CStr::from_ptr(path).to_bytes())).to_path_buf()
        }
    }

    fn files_of(panel: &NSSavePanel) -> Vec<PathBuf> {
        // SAFETY: invoked on the main thread; the class is checked
        unsafe {
            let is_open: bool = msg_send![panel, isKindOfClass: class!(NSOpenPanel)];
            if is_open {
                let panel = &*(panel as *const NSSavePanel).cast::<NSOpenPanel>();
                panel.URLs().iter().map(path_of).collect()
            } else {
                panel.URL().map(|u| path_of(&u)).into_iter().collect()
            }
        }
    }

    //---- dialogs ----

    pub fn show_file_chooser(p: FileChooserParams, callback: Option<FileChooserCallback>) -> Option<Chosen> {
        let mtm = MainThreadMarker::new()?;
        let string = |s: &Option<String>| s.as_ref().map(|s| NSString::from_str(s));
        // value of an option if it is set or cleared
        let option = |o: i32| ((p.options_set | p.options_clear) & o != 0).then_some(p.options_set & o != 0);

        // SAFETY: invoked on the main thread
        unsafe {
            let open_panel = p.open.then(|| NSOpenPanel::openPanel(mtm));
            let panel: Retained<NSSavePanel> = match &open_panel {
                Some(o) => Retained::into_super(o.clone()),
                None => NSSavePanel::savePanel(mtm),
            };

            if let Some(dark) = p.dark {
                panel.setAppearance(NSAppearance::appearanceNamed(if dark { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua }).as_deref());
            }
            if let Some(s) = string(&p.title) {
                panel.setTitle(Some(&s));
            }
            if let Some(s) = string(&p.prompt) {
                panel.setPrompt(Some(&s));
            }
            if let Some(s) = string(&p.message) {
                panel.setMessage(Some(&s));
            }
            if let Some(s) = string(&p.name_field_label) {
                panel.setNameFieldLabel(Some(&s));
            }
            if let Some(s) = string(&p.name_field_string_value) {
                panel.setNameFieldStringValue(&s);
            }
            if let Some(d) = &p.directory {
                panel.setDirectoryURL(Some(&NSURL::fileURLWithPath_isDirectory(&NSString::from_str(&d.to_string_lossy()), true)));
            }

            // options
            if let Some(o) = &open_panel {
                let directories = p.options_set & FC_CAN_CHOOSE_DIRECTORIES != 0;
                o.setCanChooseFiles(p.options_set & FC_CAN_CHOOSE_FILES != 0 || !directories);
                o.setCanChooseDirectories(directories);
                if let Some(v) = option(FC_RESOLVES_ALIASES) {
                    o.setResolvesAliases(v);
                }
                if let Some(v) = option(FC_ALLOWS_MULTIPLE_SELECTION) {
                    o.setAllowsMultipleSelection(v);
                }
            }
            if let Some(v) = option(FC_SHOWS_TAG_FIELD) {
                panel.setShowsTagField(v);
            }
            if let Some(v) = option(FC_CAN_CREATE_DIRECTORIES) {
                panel.setCanCreateDirectories(v);
            }
            if let Some(v) = option(FC_CAN_SELECT_HIDDEN_EXTENSION) {
                panel.setCanSelectHiddenExtension(v);
            }
            if let Some(v) = option(FC_SHOWS_HIDDEN_FILES) {
                panel.setShowsHiddenFiles(v);
            }
            if let Some(v) = option(FC_EXTENSION_HIDDEN) {
                panel.setExtensionHidden(v);
            }
            if let Some(v) = option(FC_ALLOWS_OTHER_FILE_TYPES) {
                panel.setAllowsOtherFileTypes(v);
            }
            if let Some(v) = option(FC_TREATS_FILE_PACKAGES_AS_DIRECTORIES) {
                panel.setTreatsFilePackagesAsDirectories(v);
            }

            // filters without file types are ignored
            let filters: Vec<_> = p.file_types.iter().filter(|f| !f.patterns.is_empty()).cloned().collect();
            let has_filters = !filters.is_empty();
            let delegate = FileChooserDelegate::new(mtm, &panel, filters, callback);
            delegate.init_filters(mtm, &p);
            if let (Some(o), Some(v), true) = (&open_panel, option(FC_ACCESSORY_VIEW_DISCLOSED), has_filters) {
                o.setAccessoryViewDisclosed(v);
            }
            let () = msg_send![&panel, setDelegate: &*delegate];

            // show dialog
            let response = panel.runModal();
            let file_type_index = delegate.ivars().filter_index.get();
            delegate.uninstall_menu_items();
            // the panel may live longer than the delegate
            let () = msg_send![&panel, setDelegate: None::<&AnyObject>];

            let files = if response == NSModalResponseOK { files_of(&panel) } else { Vec::new() };
            Some(Chosen { files, file_type_index })
        }
    }

    pub fn show_message_dialog(parent: isize, message_type: i32, message_text: &str, informative_text: Option<&str>, default_button: usize, buttons: &[&str]) -> i32 {
        let Some(mtm) = MainThreadMarker::new() else { return -1 };
        // SAFETY: invoked on the main thread; `parent` is the panel that was passed to the callback
        unsafe {
            let alert = NSAlert::new(mtm);
            let window = alert.window();
            if let Some(parent) = (parent as *const NSWindow).as_ref() {
                window.setAppearance(parent.appearance().as_deref());
            }
            alert.setMessageText(&NSString::from_str(message_text));
            if let Some(s) = informative_text {
                alert.setInformativeText(&NSString::from_str(s));
            }
            alert.setAlertStyle(match message_type {
                option_pane::ERROR_MESSAGE => NSAlertStyle::Critical,
                option_pane::WARNING_MESSAGE => NSAlertStyle::Warning,
                _ => NSAlertStyle::Informational,
            });
            for (i, b) in buttons.iter().enumerate() {
                let button = alert.addButtonWithTitle(&NSString::from_str(b));
                if i == default_button {
                    let cell: Option<Retained<AnyObject>> = msg_send_id![&button, cell];
                    let () = msg_send![&window, setDefaultButtonCell: cell.as_deref()];
                }
            }
            // the response is 0 if there are no buttons
            (alert.runModal() - NSAlertFirstButtonReturn).max(0) as i32
        }
    }

    pub fn run_on_main_loop(f: impl FnOnce() + 'static) -> bool {
        if MainThreadMarker::new().is_none() {
            return false;
        }
        let f = Cell::new(Some(f));
        let block = RcBlock::new(move || {
            if let Some(f) = f.take() {
                f();
            }
        });
        // SAFETY: the block is retained by the run loop and invoked on this thread
        unsafe { NSRunLoop::mainRunLoop().performBlock(&block) };
        true
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::{Chosen, FileChooserCallback, FileChooserParams};

    pub fn show_file_chooser(_p: FileChooserParams, _callback: Option<FileChooserCallback>) -> Option<Chosen> {
        None
    }
    pub fn show_message_dialog(_parent: isize, _message_type: i32, _message_text: &str, _informative_text: Option<&str>, _default_button: usize, _buttons: &[&str]) -> i32 {
        -1
    }
    pub fn run_on_main_loop(_f: impl FnOnce() + 'static) -> bool {
        false
    }
}
