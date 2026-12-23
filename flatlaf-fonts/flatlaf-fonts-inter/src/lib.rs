//! The Inter font family (port of `com.formdev.flatlaf.fonts.inter.FlatInterFont`).
//!
//! Font home page: <https://rsms.me/inter/>, project: <https://github.com/rsms/inter>.
//! License of the font: `fonts/LICENSE.txt`.
//!
//! Install the font and use it as application font (before setting up FlatLaf):
//!
//! ```
//! use flatlaf::laf::{self, themes::FlatLightLaf};
//!
//! flatlaf_fonts_inter::install_lazy();
//! laf::set_preferred_font_family(Some(flatlaf_fonts_inter::FAMILY));
//! laf::set_preferred_light_font_family(Some(flatlaf_fonts_inter::FAMILY_LIGHT));
//! laf::set_preferred_semibold_font_family(Some(flatlaf_fonts_inter::FAMILY_SEMIBOLD));
//! FlatLightLaf::setup();
//! ```

use flatlaf::fonts;

/// Family name for basic styles (regular, italic and bold).
pub const FAMILY: &str = "Inter";
/// Family name for light styles.
pub const FAMILY_LIGHT: &str = "Inter Light";
/// Family name for semibold styles.
pub const FAMILY_SEMIBOLD: &str = "Inter SemiBold";

pub const STYLE_REGULAR: &[u8] = include_bytes!("../fonts/Inter-Regular.otf");
pub const STYLE_ITALIC: &[u8] = include_bytes!("../fonts/Inter-Italic.otf");
pub const STYLE_BOLD: &[u8] = include_bytes!("../fonts/Inter-Bold.otf");
pub const STYLE_BOLD_ITALIC: &[u8] = include_bytes!("../fonts/Inter-BoldItalic.otf");
pub const STYLE_LIGHT: &[u8] = include_bytes!("../fonts/Inter-Light.otf");
pub const STYLE_LIGHT_ITALIC: &[u8] = include_bytes!("../fonts/Inter-LightItalic.otf");
pub const STYLE_SEMIBOLD: &[u8] = include_bytes!("../fonts/Inter-SemiBold.otf");
pub const STYLE_SEMIBOLD_ITALIC: &[u8] = include_bytes!("../fonts/Inter-SemiBoldItalic.otf");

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
