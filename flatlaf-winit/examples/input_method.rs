//! Prints the text of text components while using an input method (e.g. for Chinese or Japanese).
//!
//! With `check [<folder for screenshots>]`, "nihao" is typed with the Pinyin input method of the
//! operating system, which has to be activated before (used by CI).

use std::cell::Cell;
use std::path::PathBuf;
use std::process::{exit, Command};
use std::rc::Rc;
use std::time::Duration;

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::{mig_layout::MigLayout, text, window};
use flatlaf::Component;

/// Types a letter or a space in the active window.
fn type_key(key: char) {
    let status = if cfg!(windows) {
        Command::new("powershell").args(["-NoProfile", "-Command", &format!("(New-Object -ComObject WScript.Shell).SendKeys('{key}')")]).status()
    } else if cfg!(target_os = "macos") {
        // virtual key codes
        let code = match key {
            'n' => 45,
            'i' => 34,
            'h' => 4,
            'a' => 0,
            'o' => 31,
            _ => 49,
        };
        Command::new("osascript").args(["-e", &format!("tell application \"System Events\" to key code {code}")]).status()
    } else {
        Command::new("xdotool").args(["key", &if key == ' ' { "space".into() } else { key.to_string() }]).status()
    };
    if !status.as_ref().is_ok_and(|s| s.success()) {
        println!("failed to type key: {status:?}");
    }
}

fn screenshot(folder: &Option<PathBuf>) {
    match (folder, flatlaf_winit::capture_screen(None).and_then(|s| s.image.encode_png())) {
        (Some(d), Some(png)) => std::fs::create_dir_all(d).and_then(|_| std::fs::write(d.join("input-method.png"), png)).unwrap(),
        (_, None) => println!("no screenshot"),
        _ => {}
    }
}

fn check(ui: flatlaf_winit::UiThread, field: Component, folder: Option<PathBuf>) {
    let was_composed = Rc::new(Cell::new(false));
    let was_composed2 = was_composed.clone();
    field.on_text_change(move |c| was_composed2.set(was_composed2.get() || text::composed_text(c).is_some()));
    flatlaf::ui::timer::start(500, Some(500), move || {
        if field.text() == "\u{4f60}\u{597d}" && text::composed_text(field).is_none() {
            println!("composed text shown: {}", was_composed.get());
            exit(i32::from(!was_composed.get()));
        }
    });

    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(6));
        for key in "nihao".chars() {
            type_key(key);
            std::thread::sleep(Duration::from_millis(500));
        }
        std::thread::sleep(Duration::from_secs(2));
        ui.invoke_later(move || screenshot(&folder));
        std::thread::sleep(Duration::from_secs(2));
        type_key(' ');
        std::thread::sleep(Duration::from_secs(4));
        println!("FAILED: the text was not converted");
        exit(1);
    });
}

fn main() -> Result<(), flatlaf_winit::EventLoopError> {
    let mut args = std::env::args().skip(1);
    let is_check = args.next().is_some_and(|a| a == "check");
    let folder = args.next().map(PathBuf::from);
    flatlaf_winit::run(move || {
        FlatLightLaf::setup();
        let frame = window::frame("Input method");
        let panel = window::content_pane(frame);
        panel.set_layout(Some(MigLayout::new("insets 20,wrap", "[grow,fill]", "[][grow,fill]")));
        let field = Component::text_field("", 30);
        for (name, c) in [("field", field), ("area", Component::text_area("", 5, 30))] {
            c.on_text_change(move |c| println!("{name}: {:?} composed {:?}", c.text(), text::composed_text(c)));
            panel.add(c);
        }
        window::pack(frame);
        window::show(frame);
        if is_check {
            check(flatlaf_winit::ui_thread().unwrap(), field, folder);
        }
    })
}
