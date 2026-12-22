//! Shows file dialogs of the operating system and closes them with the keyboard (used by CI).
//!
//! The "Save" dialog has a callback that shows a message; the dialog must stay open if "No" was chosen.
//! Usage: `file_dialogs [<folder for screenshots>]`

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::{exit, Command};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::option_pane::QUESTION_MESSAGE;
use flatlaf::swing::system_file_chooser::{FileFilter, SystemFileChooser};
use flatlaf::swing::window;
use flatlaf::{Component, Rectangle};

/// Presses a key in the active window.
fn press(key: &str) {
    println!("press {key}");
    let status = if cfg!(windows) {
        let keys = match key {
            "Return" => "{ENTER}",
            "Escape" => "{ESC}",
            "Right" => "{RIGHT}",
            k => k,
        };
        Command::new("powershell").args(["-NoProfile", "-Command", &format!("(New-Object -ComObject WScript.Shell).SendKeys('{keys}')")]).status()
    } else if cfg!(target_os = "macos") {
        let code = match key {
            "Return" => "36",
            "Escape" => "53",
            _ => "124",
        };
        Command::new("osascript").args(["-e", &format!("tell application \"System Events\" to key code {code}")]).status()
    } else {
        Command::new("xdotool").args(["key", key]).status()
    };
    if !status.as_ref().is_ok_and(|s| s.success()) {
        println!("failed to press key: {status:?}");
    }
}

fn wait(seconds: f32) {
    std::thread::sleep(Duration::from_secs_f32(seconds));
}

/// Number of dialogs that were closed or approved.
static STEP: AtomicUsize = AtomicUsize::new(0);

fn next_step() {
    STEP.fetch_add(1, Ordering::SeqCst);
}

/// Presses a key until the dialog has reacted. A key is lost if the dialog is not yet open (e.g. on slow computers).
fn press_until_next_step(key: &str) {
    let step = STEP.load(Ordering::SeqCst);
    for _ in 0..5 {
        press(key);
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(8) {
            if STEP.load(Ordering::SeqCst) != step {
                // time to open the next dialog
                wait(2.0);
                return;
            }
            wait(0.1);
        }
    }
    println!("timeout");
    exit(2);
}

fn screenshot(folder: &Option<PathBuf>, name: &'static str) {
    let folder = folder.clone();
    UI.get().unwrap().invoke_later(move || {
        let Some(s) = flatlaf_winit::capture_screen(None) else {
            println!("no screenshot");
            return;
        };
        if let (Some(d), Some(png)) = (folder, s.image.encode_png()) {
            std::fs::create_dir_all(&d).and_then(|_| std::fs::write(d.join(format!("file-dialogs-{name}.png")), png)).unwrap();
        }
    });
    wait(1.5);
}

static UI: std::sync::OnceLock<flatlaf_winit::UiThread> = std::sync::OnceLock::new();

fn finish(ok: bool, what: &str) {
    println!("{what}: {}", if ok { "OK" } else { "FAILED" });
    if !ok {
        exit(1);
    }
}

fn save(frame: Component, dir: &Path) {
    let c = SystemFileChooser::new();
    c.set_dialog_title(Some("Save test"));
    c.set_selected_file(Some(&dir.join("test.txt")));
    c.add_choosable_file_filter(FileFilter::extensions("Text Files", &["txt"]));
    let count = Rc::new(Cell::new(0));
    let (n, expected) = (count.clone(), dir.join("test.txt"));
    c.set_approve_callback(Some(Rc::new(move |files, context| {
        n.set(n.get() + 1);
        println!("approve {} {files:?}", n.get());
        // directories may be symbolic links
        finish(files.len() == 1 && files[0].file_name() == expected.file_name(), "approved file");
        next_step();
        let (context2, first) = (context.clone(), n.get() == 1);
        // the default is "No" for the first time
        context.show_message_dialog(QUESTION_MESSAGE, "Use this file?", Some("This is a test."), usize::from(first), &["_Yes", "_No"], move |b| {
            println!("message closed: {b}");
            next_step();
            if b == 0 {
                context2.approve();
            }
        });
        false
    })));
    c.show_save_dialog(Some(frame), move |c, approved| {
        println!("saved: {approved} {:?} filter {:?}", c.selected_file(), c.file_filter().map(|f| f.description()));
        finish(approved && count.get() == 2, "save dialog");
        next_step();
        let result = Rc::new(RefCell::new(None));
        let c = SystemFileChooser::new();
        c.show_open_dialog(Some(frame), move |c, approved| {
            result.replace(Some(approved));
            finish(!approved && c.selected_file().is_none(), "canceled open dialog");
            exit(0);
        });
    });
}

fn main() {
    let folder = std::env::args().nth(1).map(PathBuf::from);
    let dir = std::env::temp_dir().join(format!("flatlaf-file-dialogs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::thread::spawn(move || {
        wait(6.0);
        for name in ["save", "message", "still-open", "message2"] {
            screenshot(&folder, name);
            press_until_next_step("Return");
        }
        wait(3.0);
        screenshot(&folder, "open");
        press_until_next_step("Escape");
    });
    let result = flatlaf_winit::run(move || {
        let _ = UI.set(flatlaf_winit::ui_thread().unwrap());
        FlatLightLaf::setup();
        let f = window::frame("File dialogs");
        f.set_bounds(Rectangle::new(100, 100, 500, 400));
        window::show(f);
        flatlaf::ui::timer::start(1500, None, move || save(f, &dir));
    });
    if let Err(e) = result {
        eprintln!("{e}");
        exit(1);
    }
}
