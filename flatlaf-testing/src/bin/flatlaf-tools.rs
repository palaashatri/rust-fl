//! Development tools (see `flatlaf_testing::tools`).

use std::path::{Path, PathBuf};

use flatlaf_testing::tools::{self, desktop_properties, ij_themes, screen_info, ui_defaults_dump, ui_defaults_keys};
use flatlaf_testing::{styleable_infos, test_laf::FlatTestLaf};

const HELP: &str = "\
usage: flatlaf-tools <tool>

Dumps (written to folder `dumps` in the current folder):
    ui-defaults                     UI defaults of the core themes on all platforms
    ui-defaults-intellij            UI defaults, colors and properties of the IntelliJ themes
    styleable-infos                 styling properties of all components
    desktop-properties              settings of the desktop that influence the look and feel

Information:
    screen-info                     screens connected to this computer

Tools that change or check files in the source code:
    ui-defaults-keys                adds new keys to FlatLafUIKeys.txt of the theme editor
    generate-intellij-themes        creates the list of IntelliJ themes from themes.json
    check-intellij-themes           checks for duplicate names in the IntelliJ themes
    update-intellij-themes [--git]  downloads the IntelliJ themes (--git: with git instead of curl)
";

fn print_files(files: Vec<PathBuf>) {
    for f in files {
        println!("{}", f.display());
    }
}

/// Runs a function when information about screens is available.
fn on_ui_thread(f: impl FnOnce() -> Result<(), String> + 'static) -> Result<(), String> {
    flatlaf_winit::run(move || {
        if let Err(e) = f() {
            eprintln!("{e}");
            std::process::exit(1);
        }
        flatlaf_winit::exit();
    })
    .map_err(|e| e.to_string())
}

fn run(tool: &str, option: Option<&str>) -> Result<(), String> {
    match tool {
        "ui-defaults" => print_files(ui_defaults_dump::dump_core_themes(Path::new("dumps/uidefaults"))?),
        "ui-defaults-intellij" => print_files(ui_defaults_dump::dump_intellij_themes(Path::new("dumps/uidefaults"))?),
        "ui-defaults-keys" => print_files(vec![ui_defaults_keys::dump()?]),
        "styleable-infos" => {
            FlatTestLaf::install_addons();
            flatlaf::laf::themes::FlatLightLaf::setup();
            let file = PathBuf::from("dumps/styleable-infos.txt");
            tools::write_file(&file, &styleable_infos::dump(styleable_infos::collect()))?;
            print_files(vec![file]);
        }
        "desktop-properties" => on_ui_thread(|| desktop_properties::dump().map(|f| print_files(vec![f])))?,
        "screen-info" => on_ui_thread(|| {
            print!("{}", screen_info::screen_info());
            Ok(())
        })?,
        "generate-intellij-themes" => {
            let (code, table) = ij_themes::generate();
            tools::write_file(&ij_themes::generated_file(), &code)?;
            println!("{table}");
        }
        "check-intellij-themes" => {
            for name in ij_themes::duplicate_names()? {
                println!("Duplicate name '{name}'");
            }
        }
        "update-intellij-themes" => {
            let source = match option {
                None => ij_themes::Source::Download,
                Some("--git") => ij_themes::Source::Git,
                Some(o) => return Err(format!("unknown option '{o}'")),
            };
            if !ij_themes::update(source) {
                return Err("some themes were not updated".into());
            }
        }
        "-h" | "--help" | "help" => print!("{HELP}"),
        _ => return Err(format!("unknown tool '{tool}'\n\n{HELP}")),
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(args.first().map_or("", |a| a), args.get(1).map(String::as_str)) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
