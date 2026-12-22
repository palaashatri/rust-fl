//! Images and custom defaults that are used by the test windows.

use std::collections::HashMap;

use flatlaf::laf;

const PACKAGE: &str = "com/formdev/flatlaf/testing/";

macro_rules! resources {
    ($($name:literal,)*) => {
        &[$(($name, include_bytes!(concat!("../../resources/", $name)))),*]
    };
}

const IMAGES: &[(&str, &[u8])] = resources![
    "animated-spinner16.gif",
    "animated-spinner24.gif",
    "animated-spinner32.gif",
    "animated-spinner48.gif",
    "disabled_icons_test/intellij-menu-cut.png",
    "disabled_icons_test/intellij-menu-cut@2x.png",
    "disabled_icons_test/intellij-menu-cut_dark.png",
    "disabled_icons_test/intellij-menu-cut_dark@2x.png",
    "disabled_icons_test/intellij-menu-paste.png",
    "disabled_icons_test/intellij-menu-paste@2x.png",
    "disabled_icons_test/intellij-menu-paste_dark.png",
    "disabled_icons_test/intellij-menu-paste_dark@2x.png",
    "disabled_icons_test/intellij-search.png",
    "disabled_icons_test/intellij-search@2x.png",
    "disabled_icons_test/intellij-search_dark.png",
    "disabled_icons_test/intellij-search_dark@2x.png",
    "disabled_icons_test/intellij-show.png",
    "disabled_icons_test/intellij-show@2x.png",
    "disabled_icons_test/intellij-showReadAccess.png",
    "disabled_icons_test/intellij-showReadAccess@2x.png",
    "disabled_icons_test/intellij-showReadAccess_dark.png",
    "disabled_icons_test/intellij-showReadAccess_dark@2x.png",
    "disabled_icons_test/intellij-showWriteAccess.png",
    "disabled_icons_test/intellij-showWriteAccess@2x.png",
    "disabled_icons_test/intellij-showWriteAccess_dark.png",
    "disabled_icons_test/intellij-showWriteAccess_dark@2x.png",
    "disabled_icons_test/intellij-show_dark.png",
    "disabled_icons_test/intellij-show_dark@2x.png",
    "disabled_icons_test/netbeans-copy24.gif",
    "disabled_icons_test/netbeans-cut24.gif",
    "disabled_icons_test/netbeans-find24.gif",
    "disabled_icons_test/netbeans-paste24.gif",
    "disabled_icons_test/netbeans-redo24.gif",
    "disabled_icons_test/netbeans-undo24.gif",
    "disabled_icons_test/zip128.png",
    "extras/jsvg/gradientText0.svg",
    "extras/jsvg/gradientText1.svg",
    "extras/jsvg/gradientText2.svg",
    "extras/jsvg/linearGradient.svg",
    "extras/jsvg/stripes.svg",
    "test128.png",
    "test16.png",
    "test24.png",
    "test32.png",
    "test48.png",
    "test64.png",
];

/// Returns the content of an image file.
pub fn get(name: &str) -> Option<&'static [u8]> {
    IMAGES.iter().find(|(n, _)| *n == name).map(|&(_, data)| data)
}

/// Makes the images and the custom defaults of the test windows available.
pub fn install() {
    for (name, data) in IMAGES {
        flatlaf_extras::resources::register(&format!("{PACKAGE}{name}"), *data);
    }

    // test loading custom defaults
    let defaults = [
        ("FlatLaf.properties", include_str!("../../resources/customdefaults/FlatLaf.properties")),
        ("FlatLightLaf.properties", include_str!("../../resources/customdefaults/FlatLightLaf.properties")),
        ("FlatDarkLaf.properties", include_str!("../../resources/customdefaults/FlatDarkLaf.properties")),
    ];
    let files: HashMap<String, String> = defaults.iter().map(|(name, content)| (name.to_string(), content.to_string())).collect();
    laf::register_custom_defaults_source_map("com.formdev.flatlaf.testing.customdefaults", files);
}
