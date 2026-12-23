//! Checks whether windows with translucent background or reduced opacity are blended with the windows below (used by CI).
//!
//! Shows such windows above an opaque window, takes a screenshot and checks the colors.
//! Usage: `translucent [<folder for screenshots>]`

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::window;
use flatlaf::ui::timer;
use flatlaf::{Color, Component, Rectangle};

fn window(bounds: Rectangle, background: Color) -> Component {
    let w = window::frame("");
    window::set_undecorated(w, true);
    w.set_background(Some(background));
    window::content_pane(w).set_opaque(false);
    w.set_bounds(bounds);
    window::show(w);
    w
}

fn main() {
    let folder = std::env::args().nth(1).map(PathBuf::from);
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(60));
        eprintln!("timeout");
        #[cfg(target_os = "macos")]
        {
            // stack traces of this process
            let _ = std::process::Command::new("/usr/bin/sample").args([&std::process::id().to_string(), "1"]).status();
        }
        std::process::exit(2);
    });
    let failed = Rc::new(Cell::new(false));
    let f = failed.clone();
    let result = flatlaf_winit::run(move || {
        FlatLightLaf::setup();
        println!("window below");
        let below = window(Rectangle::new(100, 100, 600, 300), Color::WHITE);
        // changes after the window was shown must also work
        let (background, opacity) = (Rc::new(Cell::new(None)), Rc::new(Cell::new(None)));
        let (b, o) = (background.clone(), opacity.clone());
        timer::start(1500, None, move || {
            println!("windows above");
            let w = window(Rectangle::new(150, 150, 200, 200), Color::RED);
            let label = Component::label("");
            label.set_opaque(true);
            label.set_background(Some(Color::rgb(0, 160, 0)));
            label.set_preferred_size(Some(flatlaf::Dimension::new(200, 100)));
            window::content_pane(w).add_to(label, flatlaf::swing::layout::SOUTH);
            b.set(Some(w));
            o.set(Some(window(Rectangle::new(450, 150, 200, 200), Color::BLUE)));
        });
        let (b, o) = (background.clone(), opacity.clone());
        timer::start(3000, None, move || {
            println!("translucent background and opacity");
            b.get().unwrap().set_background(Some(Color::rgba(255, 0, 0, 128)));
            window::set_opacity(o.get().unwrap(), 0.5);
        });
        timer::start(5500, None, move || {
            println!("screenshot");
            let Some(s) = flatlaf_winit::capture_screen(Some(below)) else {
                println!("no screenshot");
                f.set(true);
                flatlaf_winit::exit();
                return;
            };
            if let (Some(d), Some(png)) = (&folder, s.image.encode_png()) {
                std::fs::create_dir_all(d).and_then(|_| std::fs::write(d.join("translucent.png"), png)).unwrap();
            }
            let scale = s.image.width() as f32 / s.bounds.width as f32;
            let (wb, wo) = (background.get().unwrap().bounds(), opacity.get().unwrap().bounds());
            for (name, x, y, expected) in [
                ("window below", below.x() + 25, below.y() + 25, Color::WHITE),
                ("translucent background", wb.x + 100, wb.y + 50, Color::rgb(255, 127, 127)),
                ("opaque component", wb.x + 100, wb.y + 150, Color::rgb(0, 160, 0)),
                ("opacity", wo.x + 100, wo.y + 100, Color::rgb(127, 127, 255)),
            ] {
                let c = s.image.pixel(((x - s.bounds.x) as f32 * scale) as u32, ((y - s.bounds.y) as f32 * scale) as u32);
                // the tolerance is large because macOS converts colors to the color space of the display
                let ok = c.is_some_and(|c| [(c.red(), expected.red()), (c.green(), expected.green()), (c.blue(), expected.blue())].iter().all(|(a, b)| (a - b).abs() < 60));
                println!("{name}: {c:?} {}", if ok { "" } else { "  FAILED" });
                if !ok {
                    f.set(true);
                }
            }
            flatlaf_winit::exit();
        });
    });
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
    std::process::exit(i32::from(failed.get()));
}
