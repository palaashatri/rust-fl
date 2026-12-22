//! File dialogs of the operating system.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::path::PathBuf;
use std::pin::pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

use flatlaf::swing::system_file_chooser::{self, FileDialogType, FileFilter, FileSelectionMode, Request, Response, SystemFileChooserProvider};
use rfd::{AsyncFileDialog, FileHandle};

use crate::{host, ui_thread};

pub fn install() {
    system_file_chooser::set_provider(Some(Rc::new(Provider)));
}
pub fn uninstall() {
    system_file_chooser::set_provider(None);
    PENDING.with(|p| p.borrow_mut().clear());
}

type OnClose = Rc<dyn Fn(Response)>;

thread_local! {
    /// Functions of dialogs that are shown.
    static PENDING: RefCell<Vec<(u64, OnClose)>> = const { RefCell::new(Vec::new()) };
    static NEXT_ID: Cell<u64> = const { Cell::new(0) };
}

struct Provider;

impl SystemFileChooserProvider for Provider {
    fn show_dialog(&self, r: &Request, on_close: OnClose) -> bool {
        // files and directories in the same dialog are not supported
        if r.mode == FileSelectionMode::FilesAndDirectories && cfg!(target_os = "macos") || !is_available() {
            return false;
        }
        let Some(ui) = ui_thread() else { return false };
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

        let id = NEXT_ID.with(|n| n.replace(n.get() + 1));
        PENDING.with(|p| p.borrow_mut().push((id, on_close)));
        let done = move |files: Vec<PathBuf>| {
            ui.invoke_later(move || {
                let f = PENDING.with(|p| {
                    let mut p = p.borrow_mut();
                    p.iter().position(|x| x.0 == id).map(|i| p.remove(i).1)
                });
                if let Some(f) = f {
                    f(Response { files, filter_index: None });
                }
            });
        };
        let one = |f: Option<FileHandle>| f.map(|f| f.path().to_path_buf()).into_iter().collect::<Vec<_>>();
        let many = |f: Option<Vec<FileHandle>>| f.unwrap_or_default().iter().map(|f| f.path().to_path_buf()).collect::<Vec<_>>();
        // the futures are created on the UI thread, which is required on macOS
        match (r.mode == FileSelectionMode::DirectoriesOnly, r.dialog_type == FileDialogType::Save, r.multi_selection) {
            (true, _, false) => wait(d.pick_folder(), move |f| done(one(f))),
            (true, _, true) => wait(d.pick_folders(), move |f| done(many(f))),
            (false, true, _) => wait(d.save_file(), move |f| done(one(f))),
            (false, false, false) => wait(d.pick_file(), move |f| done(one(f))),
            (false, false, true) => wait(d.pick_files(), move |f| done(many(f))),
        }
        true
    }
}

/// Extensions of a filter; `None` if the filter has patterns that are not supported.
fn extensions(f: &FileFilter) -> Option<Vec<String>> {
    match f {
        FileFilter::Extensions { extensions, .. } => Some(ignore_case(extensions.iter().map(String::as_str))),
        FileFilter::Patterns { patterns, .. } => {
            let e: Option<Vec<&str>> = patterns.iter().map(|p| p.strip_prefix("*.").filter(|e| !e.contains(['*', '?', '[']))).collect();
            Some(ignore_case(e?.into_iter()))
        }
        FileFilter::AcceptAll => Some(vec!["*".to_string()]),
    }
}

/// File dialogs on Linux distinguish between upper and lower case.
fn ignore_case<'a>(extensions: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut v = Vec::new();
    for e in extensions {
        let mut add = |e: String| {
            if !v.contains(&e) {
                v.push(e);
            }
        };
        add(e.to_string());
        if cfg!(not(any(windows, target_os = "macos"))) {
            add(e.to_lowercase());
            add(e.to_uppercase());
        }
    }
    v
}

/// Waits in another thread until the future is ready.
fn wait<T>(f: impl Future<Output = T> + Send + 'static, done: impl FnOnce(T) + Send + 'static) {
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
#[cfg(any(windows, target_os = "macos"))]
fn is_available() -> bool {
    true
}
#[cfg(not(any(windows, target_os = "macos")))]
fn is_available() -> bool {
    use std::env::{split_paths, var_os};

    let zenity = var_os("PATH").is_some_and(|p| split_paths(&p).any(|d| d.join("zenity").is_file()));
    let bus = var_os("DBUS_SESSION_BUS_ADDRESS").is_some() || var_os("XDG_RUNTIME_DIR").is_some_and(|d| PathBuf::from(d).join("bus").exists());
    let data = var_os("XDG_DATA_DIRS").filter(|d| !d.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    // desktop portals that implement file choosers
    let portal = || {
        split_paths(&data).filter_map(|d| d.join("xdg-desktop-portal/portals").read_dir().ok()).flatten().flatten().any(|f| {
            f.path().extension().is_some_and(|e| e == "portal")
                && std::fs::read_to_string(f.path()).is_ok_and(|s| s.contains("org.freedesktop.impl.portal.FileChooser"))
        })
    };
    // sandboxed applications can not see the portals of the host
    zenity || bus && (portal() || PathBuf::from("/.flatpak-info").exists())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_extensions() {
        let e = extensions(&FileFilter::extensions("", &["Txt"])).unwrap();
        assert_eq!(e[0], "Txt");
        assert_eq!(e.contains(&"TXT".to_string()), cfg!(not(any(windows, target_os = "macos"))));
        assert!(extensions(&FileFilter::patterns("", &["*.txt"])).is_some());
        assert!(extensions(&FileFilter::patterns("", &["*.txt", "a*.txt"])).is_none());
    }

    #[test]
    fn wait_for_future() {
        let (tx, rx) = std::sync::mpsc::channel();
        wait(async { 5 }, move |v| tx.send(v).unwrap());
        assert_eq!(rx.recv(), Ok(5));
    }
}
