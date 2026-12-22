//! Editor for FlatLaf themes (port of `flatlaf-theme-editor`).

pub mod color_function_preview;
pub mod color_pipette;
pub mod completion;
pub mod completion_provider;
pub mod error_strip;
pub mod find_replace_bar;
pub mod gutter;
pub mod prefs;
pub mod prelude;
pub mod properties_base_manager;
pub mod properties_support;
pub mod resources;
pub mod search;
pub mod syntax_text_area;
pub mod test_states;
pub mod text_area_actions;
pub mod theme_editor_overlay;
pub mod theme_editor_pane;
pub mod theme_file_editor;
pub mod theme_preview;
pub mod theme_preview_all;
pub mod theme_preview_buttons;
pub mod theme_preview_fonts;
pub mod theme_preview_switches;
pub mod token_maker;

use std::path::PathBuf;
use std::rc::Rc;

/// Stores the state of file choosers in the preferences of the theme editor.
struct ChooserState;

impl flatlaf::swing::system_file_chooser::StateStore for ChooserState {
    fn get(&self, key: &str) -> Option<String> {
        prefs::state().get(&format!("fileChooser.{key}"))
    }
    fn put(&self, key: &str, value: Option<&str>) {
        prefs::put_string(&format!("fileChooser.{key}"), value);
    }
}

/// Starts the theme editor. The first argument is the directory that contains the properties files.
/// Must be invoked in the user interface thread.
pub fn start(args: &[String]) {
    flatlaf::swing::system_file_chooser::set_state_store(Some(Rc::new(ChooserState)));

    // install fonts for lazy loading
    flatlaf_fonts_inter::install_lazy();
    flatlaf_fonts_jetbrains_mono::install_lazy();
    flatlaf_fonts_roboto::install_lazy();
    flatlaf_fonts_roboto_mono::install_lazy();

    // icons and custom UI defaults
    resources::install();

    // set look and feel
    theme_file_editor::set_look_and_feel(&prefs::state().get_or(theme_file_editor::KEY_LAF, ""));

    // used to pick colors from the screen
    color_pipette::set_screen_capture(flatlaf_winit::capture_screen);

    // install inspectors
    flatlaf_extras::inspector::install("ctrl alt shift X");
    flatlaf_extras::ui_defaults_inspector::install("ctrl shift alt Y");

    // create and show frame
    let editor = theme_file_editor::FlatThemeFileEditor::new(args.first().map(PathBuf::from));
    flatlaf::swing::window::show(editor.this);
}
