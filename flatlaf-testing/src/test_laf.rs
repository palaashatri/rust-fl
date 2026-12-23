use std::sync::Arc;

use flatlaf::laf::addons::{register_addon, FlatDefaultsAddon};
use flatlaf::laf::{self, FlatLaf};

/// A FlatLaf theme that has a test color scheme.
/// Each UI default has a different, clearly distinguishable color.
pub struct FlatTestLaf;

impl FlatTestLaf {
    pub const NAME: &'static str = "FlatLaf Test";
    pub const CLASS_NAME: &'static str = "com.formdev.flatlaf.testing.FlatTestLaf";

    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> FlatLaf {
        FlatLaf::custom(Self::NAME, Self::CLASS_NAME, false, include_str!("../resources/FlatTestLaf.properties"))
    }
    pub fn setup() -> bool {
        Self::install_addons();
        Self::new().setup()
    }
    pub fn install_laf_info() {
        Self::install_addons();
        laf::install_laf_info(Self::NAME, Self::CLASS_NAME, || std::rc::Rc::new(Self::new()));
    }
    /// Adds the test colors of SwingX and JIDE components.
    pub fn install_addons() {
        register_addon(Arc::new(TestAddon("com.formdev.flatlaf.testing.swingx", include_str!("../resources/swingx/FlatTestLaf.properties"))));
        register_addon(Arc::new(TestAddon("com.formdev.flatlaf.testing.jideoss", include_str!("../resources/jideoss/FlatTestLaf.properties"))));
    }
}

struct TestAddon(&'static str, &'static str);

impl FlatDefaultsAddon for TestAddon {
    fn id(&self) -> &str {
        self.0
    }
    fn get_defaults(&self, laf_class: &str) -> Option<String> {
        (laf_class == "FlatTestLaf").then(|| self.1.to_string())
    }
}
