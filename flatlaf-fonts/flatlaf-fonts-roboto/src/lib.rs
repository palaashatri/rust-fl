//! The Roboto font family (port of `com.formdev.flatlaf.fonts.roboto.FlatRobotoFont`).
//!
//! Font home page: <https://fonts.google.com/specimen/Roboto>, project: <https://github.com/googlefonts/roboto>.
//! License of the font: `fonts/LICENSE.txt`.
//!
//! Install the font and use it as application font (before setting up FlatLaf):
//!
//! ```
//! use flatlaf::laf::{self, themes::FlatLightLaf};
//!
//! flatlaf_fonts_roboto::install_lazy();
//! laf::set_preferred_font_family(Some(flatlaf_fonts_roboto::FAMILY));
//! laf::set_preferred_light_font_family(Some(flatlaf_fonts_roboto::FAMILY_LIGHT));
//! laf::set_preferred_semibold_font_family(Some(flatlaf_fonts_roboto::FAMILY_SEMIBOLD));
//! FlatLightLaf::setup();
//! ```

use flatlaf::fonts;

/// Family name for basic styles (regular, italic and bold).
pub const FAMILY: &str = "Roboto";
/// Family name for light styles.
pub const FAMILY_LIGHT: &str = "Roboto Light";
/// Family name for semibold styles.
pub const FAMILY_SEMIBOLD: &str = "Roboto Medium";

pub const STYLE_REGULAR: &[u8] = include_bytes!("../fonts/Roboto-Regular.ttf");
pub const STYLE_ITALIC: &[u8] = include_bytes!("../fonts/Roboto-Italic.ttf");
pub const STYLE_BOLD: &[u8] = include_bytes!("../fonts/Roboto-Bold.ttf");
pub const STYLE_BOLD_ITALIC: &[u8] = include_bytes!("../fonts/Roboto-BoldItalic.ttf");
pub const STYLE_LIGHT: &[u8] = include_bytes!("../fonts/Roboto-Light.ttf");
pub const STYLE_LIGHT_ITALIC: &[u8] = include_bytes!("../fonts/Roboto-LightItalic.ttf");
pub const STYLE_SEMIBOLD: &[u8] = include_bytes!("../fonts/Roboto-Medium.ttf");
pub const STYLE_SEMIBOLD_ITALIC: &[u8] = include_bytes!("../fonts/Roboto-MediumItalic.ttf");

/// Registers the fonts for lazy loading. They are loaded when used for the first time.
pub fn install_lazy() {
    fonts::register_font_family_loader(FAMILY, install_basic);
    fonts::register_font_family_loader(FAMILY_LIGHT, install_light);
    fonts::register_font_family_loader(FAMILY_SEMIBOLD, install_semibold);
}

/// Registers the fonts for all styles.
pub fn install() {
    install_basic();
    install_light();
    install_semibold();
}

/// Registers the fonts for basic styles (regular, italic and bold).
pub fn install_basic() {
    for style in [STYLE_REGULAR, STYLE_ITALIC, STYLE_BOLD, STYLE_BOLD_ITALIC] {
        install_style(style);
    }
}

/// Registers the fonts for light styles.
pub fn install_light() {
    for style in [STYLE_LIGHT, STYLE_LIGHT_ITALIC] {
        install_style(style);
    }
}

/// Registers the fonts for semibold styles.
pub fn install_semibold() {
    for style in [STYLE_SEMIBOLD, STYLE_SEMIBOLD_ITALIC] {
        install_style(style);
    }
}

/// Registers the font for the given style. See `STYLE_` constants.
pub fn install_style(style: &'static [u8]) -> bool {
    fonts::register_static_font_data(style)
}
