//! Opens a test window (see `flatlaf_testing::apps`).

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    flatlaf_testing::apps::prepare(&args);
    let started = flatlaf_winit::run(move || {
        if let Err(e) = flatlaf_testing::apps::start(&args) {
            eprintln!("{e}");
            std::process::exit(2);
        }
    });
    if let Err(e) = started {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
