//! Bundles many popular open-source 3rd party themes for IntelliJ Platform based IDEs
//! (port of `flatlaf-intellij-themes`).
//!
//! Choose a theme and invoke its `setup` function:
//!
//! ```
//! flatlaf_intellij_themes::FlatArcOrangeIJTheme::setup();
//! ```
//!
//! [`FLAT_ALL_IJ_THEMES`] lists all themes. The licenses of the themes are in folder `themes`.

use flatlaf::laf::intellij_theme::IntelliJTheme;
use flatlaf::laf::{self, FlatLaf, LookAndFeel};
use std::rc::Rc;

mod themes;
pub use themes::*;

/// Information about a theme (port of `FlatAllIJThemes.FlatIJLookAndFeelInfo`).
#[derive(Clone, Copy, Debug)]
pub struct FlatIJLookAndFeelInfo {
    pub name: &'static str,
    /// Java class name of the theme.
    pub class_name: &'static str,
    pub dark: bool,
    /// Creates the look and feel.
    pub create: fn() -> FlatLaf,
}

/// Creates a bundled theme.
fn create(name: &str, class_name: &str, json: &str) -> FlatLaf {
    let theme = IntelliJTheme::parse(json).expect("bundled theme");
    let simple = class_name.rsplit('.').next().unwrap_or(class_name);
    theme.create_laf_with_class(name, class_name, &[simple])
}

fn install(name: &str, class_name: &str, factory: fn() -> Rc<dyn LookAndFeel>) {
    laf::install_laf_info(name, class_name, factory);
}

/// Adds all themes to the set of available look and feels.
pub fn install_all_laf_infos() {
    for install in INSTALL {
        install();
    }
}

/// Creates a theme by its Java class name, simple class name or theme name.
pub fn create_by_name(name: &str) -> Option<FlatLaf> {
    FLAT_ALL_IJ_THEMES.iter().find(|i| i.name == name || i.class_name == name || i.class_name.rsplit('.').next() == Some(name)).map(|i| (i.create)())
}

macro_rules! ij_themes {
    ($($ty:ident, $name:literal, $class:literal, $dark:literal, $file:literal;)*) => {
        $(
            #[doc = concat!("Theme \"", $name, "\" (`", $class, "`).")]
            pub struct $ty;

            impl $ty {
                pub const NAME: &'static str = $name;
                pub const CLASS_NAME: &'static str = $class;

                /// Creates a new instance of this look and feel.
                #[allow(clippy::new_ret_no_self)]
                pub fn new() -> flatlaf::laf::FlatLaf {
                    crate::create($name, $class, include_str!(concat!("../themes/", $file)))
                }

                /// Sets this look and feel as the current one.
                pub fn setup() -> bool {
                    $ty::new().setup()
                }

                /// Adds this look and feel to the set of available look and feels.
                pub fn install_laf_info() {
                    crate::install($name, $class, || std::rc::Rc::new($ty::new()));
                }
            }
        )*

        /// All themes (port of `FlatAllIJThemes.INFOS`).
        pub static FLAT_ALL_IJ_THEMES: &[crate::FlatIJLookAndFeelInfo] = &[
            $(crate::FlatIJLookAndFeelInfo { name: $name, class_name: $class, dark: $dark, create: $ty::new },)*
        ];
        pub(crate) static INSTALL: &[fn()] = &[$($ty::install_laf_info,)*];
    };
}
pub(crate) use ij_themes;
