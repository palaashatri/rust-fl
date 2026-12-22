//! Moves the mouse over the maximize button of the FlatLaf title bar and checks whether
//! Windows 11 shows the menu with the snap layouts (used by CI).
//!
//! The same is done with a window that has native decorations. If the menu is not shown there, Windows does not support it
//! (e.g. if the screen is too small).
//! Usage: `snap_layouts [<folder for screenshots>]`

use std::path::PathBuf;
use std::process::{exit, Command};
use std::rc::Rc;

use flatlaf::laf::client_properties::USE_WINDOW_DECORATIONS;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::window;
use flatlaf::ui::flat::root_pane::title_pane;
use flatlaf::ui::timer;
use flatlaf::util::system_info;
use flatlaf::{Color, Component, Rectangle};

const FRAME_COLOR: Color = Color::rgb(255, 0, 200);

/// Moves the mouse to a location on the screen, in small steps like a user.
fn move_mouse(x: i32, y: i32) {
    // `mouse_event()` creates real input, unlike `SetCursorPos()`
    let script = format!(
        "$u = Add-Type -PassThru -Name U -Namespace W -MemberDefinition '\
         [DllImport(\"user32.dll\")] public static extern bool SetCursorPos(int x, int y); \
         [DllImport(\"user32.dll\")] public static extern void mouse_event(uint f, int x, int y, uint d, System.UIntPtr e);'; \
         $u::SetCursorPos({x} - 40, {y} + 4) | Out-Null; foreach ($i in 1..40) {{ $u::mouse_event(1, 1, $(if ($i % 10) {{ 0 }} else {{ -1 }}), 0, [UIntPtr]::Zero); \
         Start-Sleep -Milliseconds 20 }}; $u::SetCursorPos({x}, {y}) | Out-Null; $u::mouse_event(1, 1, 0, 0, [UIntPtr]::Zero)"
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

fn test(native: bool, folder: Option<PathBuf>, done: impl Fn(bool) + 'static) {
    let name = if native { "native" } else { "flatlaf" };
    let frame = window::frame("Snap layouts");
    window::root_pane(frame).unwrap().put_client_property(USE_WINDOW_DECORATIONS, !native);
    let c = Component::label("");
    c.set_opaque(true);
    c.set_background(Some(FRAME_COLOR));
    window::content_pane(frame).add(c);
    frame.set_bounds(Rectangle::new(100, 100, 700, 500));
    window::show(frame);

    let done = Rc::new(done);
    timer::start(4000, None, move || {
        let before = visible_pixels(&folder, &format!("{name}-before"), frame);
        let (f, scale) = (frame.bounds(), window::scale_factor(frame));
        let p = match window::root_pane(frame).and_then(title_pane) {
            Some(t) => {
                let (b, l) = (t.maximize_button, t.maximize_button.location_in_root());
                (l.x + b.width() / 2, l.y + b.height() / 2)
            }
            // buttons have a width of 46
            None => (f.width - 8 - 46 - 23, 15),
        };
        let (x, y) = (((f.x + p.0) as f32 * scale) as i32, ((f.y + p.1) as f32 * scale) as i32);
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            move_mouse(x, y);
            let _ = sender.send(());
        });
        // the thread is finished then
        let (folder, done) = (folder.clone(), done.clone());
        timer::start(8000, None, move || {
            let moved = receiver.try_recv().is_ok();
            // the menu is above the frame
            let ok = moved && before > 1000 && visible_pixels(&folder, &format!("{name}-after"), frame) < before * 95 / 100;
            println!("snap layouts ({name}): {ok}");
            std::thread::spawn(|| move_mouse(1200, 900));
            let done = done.clone();
            timer::start(3000, None, move || {
                done(ok);
                window::close(frame);
            });
        });
    });
}

fn main() -> Result<(), flatlaf_winit::EventLoopError> {
    let folder = std::env::args().nth(1).map(PathBuf::from);
    if !system_info::is_windows_11_or_later() {
        println!("requires Windows 11");
        return Ok(());
    }
    // the menu must not be open at the beginning
    move_mouse(1200, 900);
    flatlaf_winit::run(move || {
        FlatLightLaf::setup();
        test(true, folder.clone(), move |native| {
            test(false, folder.clone(), move |flatlaf| {
                if !native {
                    println!("not supported by this computer");
                }
                exit(i32::from(native && !flatlaf));
            });
        });
    })
}
