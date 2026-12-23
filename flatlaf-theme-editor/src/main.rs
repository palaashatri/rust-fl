#![cfg_attr(windows, windows_subsystem = "windows")]

use flatlaf::laf::system_properties;

fn main() {
    // macOS  (see https://www.formdev.com/flatlaf/macos/)
    // moves menu bar from window to top of screen
    system_properties::set(system_properties::APPLE_USE_SCREEN_MENU_BAR, "true");
    // application name used in screen menu bar
    system_properties::set(system_properties::APPLE_APPLICATION_NAME, "FlatLaf Theme Editor");

    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = flatlaf_winit::run(move || flatlaf_theme_editor::start(&args)) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
