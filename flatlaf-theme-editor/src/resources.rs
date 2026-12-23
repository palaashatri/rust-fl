//! Icons and themes that are included into the executable.

use std::collections::HashMap;

use flatlaf::laf;

macro_rules! resources {
    ($($name:literal,)*) => {
        [$((concat!("com/formdev/flatlaf/themeeditor/", $name), include_bytes!(concat!("../resources/", $name)) as &'static [u8])),*]
    };
}

/// Keys that are listed in the completion popup.
pub const UI_KEYS: &str = include_str!("../resources/FlatLafUIKeys.txt");

/// Makes the icons and the custom defaults of the theme editor available.
pub fn install() {
    flatlaf_extras::resources::register_all(resources![
        "FlatLaf.svg",
        "icons/add.svg",
        "icons/close.svg",
        "icons/findAndShowNextMatches.svg",
        "icons/findAndShowPrevMatches.svg",
        "icons/matchCase.svg",
        "icons/menu-open.svg",
        "icons/menu-saveall.svg",
        "icons/preview/regex.svg",
        "icons/preview/regexHovered.svg",
        "icons/preview/regexSelected.svg",
        "icons/preview/words.svg",
        "icons/preview/wordsHovered.svg",
        "icons/preview/wordsSelected.svg",
        "icons/regex.svg",
        "icons/words.svg",
    ]);
    let themes = HashMap::from([
        ("FlatLightLaf".to_string(), include_str!("../resources/FlatLightLaf.properties").to_string()),
        ("FlatDarkLaf".to_string(), include_str!("../resources/FlatDarkLaf.properties").to_string()),
    ]);
    laf::register_custom_defaults_source_map("com.formdev.flatlaf.themeeditor", themes);
}
