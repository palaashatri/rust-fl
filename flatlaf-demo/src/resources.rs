//! Icons and themes that are included into the executable.

use std::collections::HashMap;
use std::rc::Rc;

use flatlaf::graphics::Image;
use flatlaf::icons::{Icon, ImageIcon};
use flatlaf::laf;

macro_rules! resources {
    ($($name:literal,)*) => {
        [$((concat!("com/formdev/flatlaf/demo/", $name), include_bytes!(concat!("../resources/", $name)) as &'static [u8])),*]
    };
}

/// Makes the icons and the custom defaults of the demo available.
pub fn install() {
    flatlaf_extras::resources::register_all(resources![
        "FlatLaf.svg",
        "extras/svg/actions/colors.svg",
        "extras/svg/actions/copy.svg",
        "extras/svg/actions/execute.svg",
        "extras/svg/actions/intentionBulb.svg",
        "extras/svg/actions/quickfixOffBulb.svg",
        "extras/svg/actions/suspend.svg",
        "extras/svg/errorDialog.svg",
        "extras/svg/informationDialog.svg",
        "extras/svg/objects/abstractClass.svg",
        "extras/svg/objects/abstractMethod.svg",
        "extras/svg/objects/annotationtype.svg",
        "extras/svg/objects/css.svg",
        "extras/svg/objects/javaScript.svg",
        "extras/svg/objects/xhtml.svg",
        "extras/svg/warningDialog.svg",
        "icons/DataTables.svg",
        "icons/RecentlyUsed.svg",
        "icons/back.svg",
        "icons/bookmarkGroup.svg",
        "icons/buildLoadChanges.svg",
        "icons/collapse.svg",
        "icons/commit.svg",
        "icons/copy.svg",
        "icons/diff.svg",
        "icons/expand.svg",
        "icons/favorite.svg",
        "icons/forward.svg",
        "icons/github.svg",
        "icons/github_dark.svg",
        "icons/intellij-showWriteAccess.png",
        "icons/intellij-showWriteAccess@2x.png",
        "icons/listFiles.svg",
        "icons/matchCase.svg",
        "icons/matchCaseHovered.svg",
        "icons/matchCaseSelected.svg",
        "icons/menu-cut.svg",
        "icons/menu-paste.svg",
        "icons/plugin.svg",
        "icons/plugin_dark.svg",
        "icons/project.svg",
        "icons/redo.svg",
        "icons/refresh.svg",
        "icons/regex.svg",
        "icons/regexHovered.svg",
        "icons/regexSelected.svg",
        "icons/search.svg",
        "icons/show.svg",
        "icons/undo.svg",
        "icons/user.svg",
        "icons/users.svg",
        "icons/words.svg",
        "icons/wordsHovered.svg",
        "icons/wordsSelected.svg",
    ]);
    let themes = HashMap::from([
        ("FlatLightLaf".to_string(), include_str!("../resources/FlatLightLaf.properties").to_string()),
        ("FlatDarkLaf".to_string(), include_str!("../resources/FlatDarkLaf.properties").to_string()),
    ]);
    laf::register_custom_defaults_source_map("com.formdev.flatlaf.demo", themes);
}

/// Loads a PNG image.
pub fn image_icon(name: &str) -> Option<Rc<dyn Icon>> {
    let data = flatlaf_extras::resources::get(&format!("com/formdev/flatlaf/demo/{name}"))?;
    Some(Rc::new(ImageIcon::new(Image::decode_png(&data)?)))
}
