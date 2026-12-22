//! Shows frames that are maximized before/after their size is set and checks
//! whether they are maximized (port of `FlatWindowMaximizeTest`).
//!
//! Usage: `window_maximize [<index of first test>]`

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::laf::themes::FlatDarkLaf;
use flatlaf::swing::window;
use flatlaf::ui::timer;
use flatlaf::Component;

/// Steps before the frame is shown.
const TESTS: [&str; 12] = [
    "MAX",
    "pack MAX",
    "size MAX",
    "MAX pack",
    "MAX size",
    "pack size MAX",
    "size pack MAX",
    "pack MAX size",
    "size MAX pack",
    "MAX size pack",
    "MAX pack size",
    "MAX dialog.pack",
];

fn test(index: usize, failed: Rc<Cell<usize>>) {
    let Some(name) = TESTS.get(index).copied() else {
        flatlaf_winit::exit();
        return;
    };
    let frame = window::frame("test");
    window::content_pane(frame).add(Component::button(name));
    frame.set_location(100, 50);
    for step in name.split(' ') {
        match step {
            "MAX" => window::set_maximized(frame, true),
            "pack" => window::pack(frame),
            "size" => frame.set_size(1000, 500),
            _ => window::pack(window::dialog(Some(frame), "", false)),
        }
    }
    window::show(frame);
    timer::start(1000, None, move || {
        let screen = window::screen_bounds(Some(frame));
        // the maximized window must use most of the screen
        let ok = window::is_maximized(frame) && frame.width() > screen.width * 9 / 10 && frame.height() > screen.height * 8 / 10;
        println!("    {name:<15}: {} {:?} {}", window::is_maximized(frame), frame.size(), if ok { "" } else { "  FAILED" });
        failed.set(failed.get() + usize::from(!ok));

        // restore
        window::set_maximized(frame, false);
        let failed = failed.clone();
        timer::start(500, None, move || {
            let ok = !window::is_maximized(frame) && (frame.width() < screen.width * 9 / 10 || frame.height() < screen.height * 8 / 10);
            println!("    {:<15}: {} {:?} {}", "  restored", window::is_maximized(frame), frame.size(), if ok { "" } else { "  FAILED" });
            failed.set(failed.get() + usize::from(!ok));
            test(index + 1, failed.clone());
            window::close(frame);
        });
    });
}

fn main() {
    let first = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(0);
    let failed = Rc::new(Cell::new(0));
    let f = failed.clone();
    flatlaf_winit::run(move || {
        FlatDarkLaf::setup();
        test(first, f);
    })
    .unwrap();
    std::process::exit(i32::from(failed.get() > 0));
}
