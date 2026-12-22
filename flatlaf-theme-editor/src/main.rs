#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = flatlaf_winit::run(move || flatlaf_theme_editor::start(&args)) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
