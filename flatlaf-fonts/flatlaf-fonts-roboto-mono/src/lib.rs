//! The Roboto Mono font family (port of `com.formdev.flatlaf.fonts.roboto_mono.FlatRobotoMonoFont`).
//!
//! Font home page: <https://fonts.google.com/specimen/Roboto+Mono>, project: <https://github.com/googlefonts/RobotoMono>.
//! License of the font: `fonts/LICENSE.txt`.
//!
//! Install the font and use it as application font (before setting up FlatLaf):
//!
//! ```
//! use flatlaf::laf::{self, themes::FlatLightLaf};
//!
//! flatlaf_fonts_roboto_mono::install_lazy();
//! laf::set_preferred_monospaced_font_family(Some(flatlaf_fonts_roboto_mono::FAMILY));
//! FlatLightLaf::setup();
//! ```

use flatlaf::fonts;

/// Family name for basic styles (regular, italic and bold).
pub const FAMILY: &str = "Roboto Mono";

pub const STYLE_REGULAR: &[u8] = include_bytes!("../fonts/RobotoMono-Regular.ttf");
pub const STYLE_ITALIC: &[u8] = include_bytes!("../fonts/RobotoMono-Italic.ttf");
pub const STYLE_BOLD: &[u8] = include_bytes!("../fonts/RobotoMono-Bold.ttf");
pub const STYLE_BOLD_ITALIC: &[u8] = include_bytes!("../fonts/RobotoMono-BoldItalic.ttf");

/// Registers the fonts for lazy loading. They are loaded when used for the first time.
pub fn install_lazy() {
    fonts::register_font_family_loader(FAMILY, install);
}

/// Registers the fonts for all styles.
pub fn install() {
    for style in [STYLE_REGULAR, STYLE_ITALIC, STYLE_BOLD, STYLE_BOLD_ITALIC] {
        install_style(style);
    }
}

/// Registers the font for the given style. See `STYLE_` constants.
pub fn install_style(style: &'static [u8]) -> bool {
    fonts::register_static_font_data(style)
}
