//! Core FlatLaf themes (ports of `FlatLightLaf`, `FlatDarkLaf`, `FlatIntelliJLaf`,
//! `FlatDarculaLaf`, `FlatMacLightLaf` and `FlatMacDarkLaf`).

use super::{FlatLaf, LookAndFeel};
use std::rc::Rc;

macro_rules! core_theme {
    ($(#[$doc:meta])* $ty:ident, $name:expr, $class:expr, $dark:expr, [$($chain:expr),*]) => {
        $(#[$doc])*
        pub struct $ty;

        impl $ty {
            pub const NAME: &'static str = $name;
            pub const CLASS_NAME: &'static str = $class;

            /// Creates a new instance of this look and feel.
            #[allow(clippy::new_ret_no_self)]
            pub fn new() -> FlatLaf {
                FlatLaf::new_core($name, $class, $dark, &[$($chain),*])
            }

            /// Sets this look and feel as the current one.
            pub fn setup() -> bool {
                $ty::new().setup()
            }

            /// Adds this look and feel to the set of available look and feels.
            pub fn install_laf_info() {
                super::install_laf_info($name, $class, || Rc::new($ty::new()) as Rc<dyn LookAndFeel>);
            }
        }
    };
}

core_theme!(
    /// FlatLaf Light (`com.formdev.flatlaf.FlatLightLaf`).
    FlatLightLaf, "FlatLaf Light", "com.formdev.flatlaf.FlatLightLaf", false, ["FlatLaf", "FlatLightLaf"]
);
core_theme!(
    /// FlatLaf Dark (`com.formdev.flatlaf.FlatDarkLaf`).
    FlatDarkLaf, "FlatLaf Dark", "com.formdev.flatlaf.FlatDarkLaf", true, ["FlatLaf", "FlatDarkLaf"]
);
core_theme!(
    /// FlatLaf IntelliJ (`com.formdev.flatlaf.FlatIntelliJLaf`), looks like IntelliJ IDEA "IntelliJ" theme.
    FlatIntelliJLaf, "FlatLaf IntelliJ", "com.formdev.flatlaf.FlatIntelliJLaf", false, ["FlatLaf", "FlatLightLaf", "FlatIntelliJLaf"]
);
core_theme!(
    /// FlatLaf Darcula (`com.formdev.flatlaf.FlatDarculaLaf`), looks like IntelliJ IDEA "Darcula" theme.
    FlatDarculaLaf, "FlatLaf Darcula", "com.formdev.flatlaf.FlatDarculaLaf", true, ["FlatLaf", "FlatDarkLaf", "FlatDarculaLaf"]
);
core_theme!(
    /// FlatLaf macOS Light (`com.formdev.flatlaf.themes.FlatMacLightLaf`).
    FlatMacLightLaf, "FlatLaf macOS Light", "com.formdev.flatlaf.themes.FlatMacLightLaf", false, ["FlatLaf", "FlatLightLaf", "FlatMacLightLaf"]
);
core_theme!(
    /// FlatLaf macOS Dark (`com.formdev.flatlaf.themes.FlatMacDarkLaf`).
    FlatMacDarkLaf, "FlatLaf macOS Dark", "com.formdev.flatlaf.themes.FlatMacDarkLaf", true, ["FlatLaf", "FlatDarkLaf", "FlatMacDarkLaf"]
);

/// Installs look and feel infos of all core themes.
pub fn install_all_core_laf_infos() {
    FlatLightLaf::install_laf_info();
    FlatDarkLaf::install_laf_info();
    FlatIntelliJLaf::install_laf_info();
    FlatDarculaLaf::install_laf_info();
    FlatMacLightLaf::install_laf_info();
    FlatMacDarkLaf::install_laf_info();
}

/// Creates a core theme by its Java class name or simple class name.
pub fn create_core_laf(class_name: &str) -> Option<FlatLaf> {
    let simple = class_name.rsplit('.').next().unwrap_or(class_name);
    Some(match simple {
        "FlatLightLaf" => FlatLightLaf::new(),
        "FlatDarkLaf" => FlatDarkLaf::new(),
        "FlatIntelliJLaf" => FlatIntelliJLaf::new(),
        "FlatDarculaLaf" => FlatDarculaLaf::new(),
        "FlatMacLightLaf" => FlatMacLightLaf::new(),
        "FlatMacDarkLaf" => FlatMacDarkLaf::new(),
        _ => return None,
    })
}
