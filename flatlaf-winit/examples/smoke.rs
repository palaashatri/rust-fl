//! Checks whether windows are really visible on the screen (used by CI).
//!
//! Shows a frame, a popup and a dialog, takes screenshots and searches for the colors of components in them.
//! Usage: `smoke [<folder for screenshots>]`

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::laf::{self, client_properties::FULL_WINDOW_CONTENT_BUTTONS_BOUNDS};
use flatlaf::swing::{mig_layout::MigLayout, window};
use flatlaf::ui::{popup, timer};
use flatlaf::util::system_info;
use flatlaf::{Color, Component, Value};

const FRAME_COLOR: Color = Color::rgb(255, 0, 200);
const POPUP_COLOR: Color = Color::rgb(0, 200, 60);
const DIALOG_COLOR: Color = Color::rgb(0, 90, 255);

fn colored(color: Color) -> Component {
    let c = Component::label("");
    c.set_opaque(true);
    c.set_background(Some(color));
    c
}

/// Takes a screenshot and checks that at least `count` pixels nearly have the color.
/// The tolerance is large because macOS converts colors to the color space of the display.
fn check(folder: &Option<PathBuf>, name: &str, frame: Component, expected: &[(&str, Color, usize)]) -> Vec<String> {
    let Some(s) = flatlaf_winit::capture_screen(Some(frame)) else { return vec![format!("{name}: no screenshot")] };
    let (w, h) = (s.image.width(), s.image.height());
    println!("{name}: screen {w}x{h}, scale factor {}, frame {:?}", window::scale_factor(frame), frame.bounds());
    if let (Some(f), Some(png)) = (folder, s.image.encode_png()) {
        std::fs::create_dir_all(f).and_then(|_| std::fs::write(f.join(format!("{name}.png")), png)).unwrap();
    }
    let near = |a: i32, b: i32| (a - b).abs() < 70;
    let scale = window::scale_factor(frame);
    let mut errors = Vec::new();
    for (what, c, count) in expected {
        let n = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter_map(|(x, y)| s.image.pixel(x, y));
        let n = n.filter(|p| near(p.red(), c.red()) && near(p.green(), c.green()) && near(p.blue(), c.blue())).count();
        let min = (*count as f32 * scale * scale * 0.9) as usize;
        println!("{name}: {what}: {n} pixels (at least {min})");
        if n < min {
            errors.push(format!("{name}: {what} not visible"));
        }
    }
    errors
}

/// Opens a menu of the screen menu bar (if allowed by the system), takes a screenshot and exits.
fn screenshot_of_screen_menu(file: PathBuf) {
    use std::process::Command;
    let ui = flatlaf_winit::ui_thread().unwrap();
    // timers do not run while the menu is open
    std::thread::spawn(move || {
        let sleep = |s| std::thread::sleep(std::time::Duration::from_secs(s));
        let events = |script: &str| Command::new("osascript").args(["-e", &format!("tell application \"System Events\" to {script}")]).spawn();
        let click = events(&format!("click menu bar item \"File\" of menu bar 1 of (first process whose unix id is {})", std::process::id()));
        sleep(3);
        println!("menu screenshot: {:?}", Command::new("screencapture").arg("-x").arg(&file).status());
        println!("escape: {:?}", events("key code 53").and_then(|mut c| c.wait()));
        if let Ok(mut c) = click {
            println!("menu opened: {:?}", c.try_wait());
            let _ = c.kill();
        }
        ui.invoke_later(flatlaf_winit::exit);
        // the menu may still be open
        sleep(5);
        std::process::exit(0);
    });
}

fn main() {
    use flatlaf::laf::system_properties;
    system_properties::set(system_properties::APPLE_USE_SCREEN_MENU_BAR, "true");
    system_properties::set(system_properties::APPLE_APPLICATION_NAME, "Smoke Test");
    let folder = std::env::args().nth(1).map(PathBuf::from);
    let errors: Rc<RefCell<Vec<String>>> = Rc::default();
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(60));
        eprintln!("timeout");
        std::process::exit(2);
    });

    let errors2 = errors.clone();
    let result = flatlaf_winit::run(move || {
        FlatLightLaf::setup();
        let frame = window::frame("Smoke Test");
        let menu_bar = Component::menu_bar();
        let clicked = Rc::new(Cell::new(false));
        let file = Component::menu("File");
        let open = Component::menu_item("Open...");
        open.set_accelerator(if system_info::is_macos() { "meta O" } else { "ctrl O" });
        let c = clicked.clone();
        open.on_action(move |_| c.set(true));
        let recent = Component::menu("Recent");
        recent.add(Component::menu_item("some file"));
        let option = Component::check_box_menu_item("Option", true);
        option.set_accelerator("shift F5");
        let disabled = Component::menu_item("Disabled");
        disabled.set_enabled(false);
        file.add(open);
        file.add(recent);
        file.add_separator();
        file.add(option);
        file.add(disabled);
        menu_bar.add(file);
        for t in ["Edit", "Help"] {
            menu_bar.add(Component::menu(t));
        }
        window::set_menu_bar(frame, Some(menu_bar));

        let combo = Component::combo_box(["one", "two", "three"].map(Value::str).to_vec());
        let p = Component::panel(MigLayout::new("insets dialog", "[][grow,fill]", ""));
        p.add_to(Component::label("Name:"), "");
        p.add_to(Component::text_field("some text", 20), "wrap");
        p.add_to(Component::label("Choice:"), "");
        p.add_to(combo, "wrap");
        p.add_to(Component::check_box("check box"), "skip,split 2,growx 0");
        p.add_to(Component::button("Button"), "growx 0,wrap");
        p.add_to(colored(FRAME_COLOR), "span,width 200!,height 100!,gaptop 100");
        window::content_pane(frame).add(p);
        frame.set_bounds(flatlaf::Rectangle::new(60, 60, 480, 400));
        window::show(frame);

        timer::start(2000, None, move || {
            window::set_active(Some(frame));
            let contents = Component::panel(MigLayout::new("insets 4", "", ""));
            contents.add_to(colored(POPUP_COLOR), "width 100!,height 60!");
            // a part of the popup is outside of the frame
            popup::show(Some(window::content_pane(frame)), contents, 420, 200);
        });
        let (e, f) = (errors2.clone(), folder.clone());
        timer::start(4000, None, move || {
            e.borrow_mut().extend(check(&f, "frame", frame, &[("frame", FRAME_COLOR, 200 * 100), ("popup", POPUP_COLOR, 100 * 60)]));
            popup::popups(frame).iter().for_each(|p| p.hide());

            FlatDarkLaf::setup();
            laf::update_ui();
            let d = window::dialog(Some(frame), "Dialog", true);
            window::content_pane(d).add(colored(DIALOG_COLOR));
            d.set_bounds(flatlaf::Rectangle::new(320, 120, 300, 200));
            window::show(d);
        });
        let (e, f) = (errors2.clone(), folder.clone());
        timer::start(6000, None, move || {
            e.borrow_mut().extend(check(&f, "dialog", frame, &[("frame", FRAME_COLOR, 200 * 100), ("dialog", DIALOG_COLOR, 250 * 150)]));

            // title bar painted by FlatLaf, or native title bar buttons on macOS
            for w in window::windows().into_iter().filter(|w| *w != frame) {
                window::close(w);
            }
            if system_info::is_macos() {
                let rp = window::root_pane(frame).unwrap();
                rp.put_client_property(laf::client_properties::APPLE_FULL_WINDOW_CONTENT, true);
                rp.put_client_property(laf::client_properties::APPLE_TRANSPARENT_TITLE_BAR, true);
                rp.put_client_property(laf::client_properties::APPLE_WINDOW_TITLE_VISIBLE, false);
            } else {
                window::set_decorated(frame, true);
            }
        });
        let (e, f) = (errors2.clone(), folder.clone());
        timer::start(8000, None, move || {
            e.borrow_mut().extend(check(&f, "decorations", frame, &[("frame", FRAME_COLOR, 200 * 100)]));
            let rp = window::root_pane(frame).unwrap();
            println!("buttons bounds: {:?}", rp.client_property(FULL_WINDOW_CONTENT_BUTTONS_BOUNDS).as_object::<flatlaf::Rectangle>());
            if system_info::is_macos() {
                let native = flatlaf_winit::native::macos::window_buttons_bounds(frame);
                println!("native buttons bounds: {native:?}");
                if native.is_none() {
                    e.borrow_mut().push("no native buttons bounds".into());
                }
                if !flatlaf_winit::native::macos::click_screen_menu_item(&["File", "Open..."]) {
                    e.borrow_mut().push("no screen menu bar".into());
                }
            } else if !window::has_window_decorations(rp) {
                e.borrow_mut().push("no title bar".into());
            }
            window::set_maximized(frame, true);
        });
        let (e, f) = (errors2.clone(), folder.clone());
        timer::start(10000, None, move || {
            e.borrow_mut().extend(check(&f, "maximized", frame, &[("frame", FRAME_COLOR, 200 * 100)]));
            if system_info::is_macos() && !clicked.get() {
                e.borrow_mut().push("menu item not clicked".into());
            }
            match &f {
                Some(f) if system_info::is_macos() => screenshot_of_screen_menu(f.join("menu.png")),
                _ => flatlaf_winit::exit(),
            }
        });
    });
    if let Err(e) = result {
        errors.borrow_mut().push(e.to_string());
    }
    for e in errors.borrow().iter() {
        eprintln!("ERROR: {e}");
    }
    std::process::exit(if errors.borrow().is_empty() { 0 } else { 1 });
}
