//! Moves the mouse over the maximize button of the FlatLaf title bar and checks whether
//! Windows 11 shows the menu with the snap layouts (used by CI).
//!
//! Usage: `snap_layouts [<folder for screenshots>]`

use std::path::PathBuf;
use std::process::{exit, Command};
use std::time::Duration;

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::window;
use flatlaf::ui::flat::root_pane::title_pane;
use flatlaf::ui::timer;
use flatlaf::util::system_info;
use flatlaf::{Color, Component, Rectangle};

const FRAME_COLOR: Color = Color::rgb(255, 0, 200);

/// Moves the mouse to a location on the screen, in small steps like a user.
fn move_mouse(x: i32, y: i32) {
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; foreach ($i in 40..0) {{ \
         [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point(({x} - $i), ({y} + [int]($i / 10))); Start-Sleep -Milliseconds 20 }}"
    );
    let status = Command::new("powershell").args(["-NoProfile", "-Command", &script]).status();
    println!("mouse moved to {x},{y}: {status:?}");
}

/// Takes a screenshot and returns the number of pixels of the frame that are visible.
fn visible_pixels(folder: &Option<PathBuf>, name: &str, frame: Component) -> usize {
    let Some(s) = flatlaf_winit::capture_screen(Some(frame)) else {
        println!("no screenshot");
        exit(1);
    };
    if let (Some(d), Some(png)) = (folder, s.image.encode_png()) {
        std::fs::create_dir_all(d).and_then(|_| std::fs::write(d.join(format!("snap-layouts-{name}.png")), png)).unwrap();
    }
    let (w, h) = (s.image.width(), s.image.height());
    let pixels = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|(x, y)| s.image.pixel(*x, *y) == Some(FRAME_COLOR)).count();
    println!("{name}: {pixels} pixels of the frame visible");
    pixels
}

fn main() -> Result<(), flatlaf_winit::EventLoopError> {
    let folder = std::env::args().nth(1).map(PathBuf::from);
    if !system_info::is_windows_11_or_later() {
        println!("requires Windows 11");
        return Ok(());
    }
    flatlaf_winit::run(move || {
        FlatLightLaf::setup();
        let frame = window::frame("Snap layouts");
        let c = Component::label("");
        c.set_opaque(true);
        c.set_background(Some(FRAME_COLOR));
        window::content_pane(frame).add(c);
        frame.set_bounds(Rectangle::new(100, 100, 700, 500));
        window::show(frame);

        timer::start(4000, None, move || {
            let before = visible_pixels(&folder, "before", frame);
            let button = window::root_pane(frame).and_then(title_pane).expect("title pane").maximize_button;
            let (l, f, scale) = (button.location_in_root(), frame.bounds(), window::scale_factor(frame));
            let center = |p: i32, size: i32| ((p + size / 2) as f32 * scale) as i32;
            let (x, y) = (center(f.x + l.x, button.width()), center(f.y + l.y, button.height()));
            let ui = flatlaf_winit::ui_thread().unwrap();
            let folder = folder.clone();
            std::thread::spawn(move || {
                move_mouse(x, y);
                std::thread::sleep(Duration::from_secs(4));
                ui.invoke_later(move || {
                    // the menu is above the frame
                    let ok = before > 1000 && visible_pixels(&folder, "after", frame) < before * 95 / 100;
                    println!("snap layouts: {}", if ok { "OK" } else { "FAILED" });
                    exit(i32::from(!ok));
                });
            });
        });
    })
}
