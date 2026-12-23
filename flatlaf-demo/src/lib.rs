//! Demo application of FlatLaf (port of `flatlaf-demo`).
//!
//! Most panels are translations of the JFormDesigner forms of the original application.

use std::rc::Rc;

pub mod basic_components_panel;
pub mod control_bar;
pub mod data_components_panel;
pub mod demo_frame;
pub mod demo_prefs;
pub mod extras_panel;
pub mod hint_manager;
pub mod intellijthemes;
pub mod look_and_feels_combo_box;
pub mod more_components_panel;
pub mod new_dialog;
pub mod option_pane_panel;
pub mod prelude;
pub mod resources;
pub mod scrollable_panel;
pub mod tabs_panel;

pub const PREFS_ROOT_PATH: &str = "flatlaf-demo";
pub const KEY_TAB: &str = "tab";

/// Stores the state of file choosers in the preferences of the demo.
struct ChooserState;

impl flatlaf::swing::system_file_chooser::StateStore for ChooserState {
    fn get(&self, key: &str) -> Option<String> {
        demo_prefs::state().get(&format!("fileChooser.{key}"))
    }
    fn put(&self, key: &str, value: Option<&str>) {
        demo_prefs::state().put_or_remove(&format!("fileChooser.{key}"), value.unwrap_or(""), "");
    }
}

/// Starts the demo. Must be invoked in the user interface thread.
pub fn start(args: &[String]) {
    use flatlaf::swing::{system_file_chooser, window};

    // on Linux, use title bars painted by FlatLaf
    if flatlaf::util::system_info::is_linux() {
        // enable custom window decorations
        window::set_default_frame_decorated(true);
        window::set_default_dialog_decorated(true);
    }

    demo_prefs::init(PREFS_ROOT_PATH);
    demo_prefs::init_system_scale();
    system_file_chooser::set_state_store(Some(Rc::new(ChooserState)));

    // install fonts for lazy loading
    flatlaf_fonts_inter::install_lazy();
    flatlaf_fonts_jetbrains_mono::install_lazy();
    flatlaf_fonts_roboto::install_lazy();
    flatlaf_fonts_roboto_mono::install_lazy();

    // application specific UI defaults
    resources::install();

    // set look and feel
    demo_prefs::setup_laf(args);

    // install inspectors
    flatlaf_extras::inspector::install("ctrl shift alt X");
    flatlaf_extras::ui_defaults_inspector::install("ctrl shift alt Y");

    // create and show frame
    let frame = demo_frame::DemoFrame::new();
    window::pack(frame.this);
    window::set_location_relative_to(frame.this, None);
    window::show(frame.this);
}
