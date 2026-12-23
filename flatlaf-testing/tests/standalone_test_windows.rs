//! Opens and paints the test windows that have their own frame.
//!
//! Set the environment variable `FLATLAF_TEST_WINDOWS_DIR` to store images of the windows in a folder.

use std::path::PathBuf;

use flatlaf::graphics::Image;
use flatlaf::laf::system_properties;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::window;
use flatlaf_testing::apps;

#[test]
fn standalone_test_windows() {
    let prefs = std::env::temp_dir().join(format!("flatlaf-standalone-test-windows-{}", std::process::id()));
    system_properties::set("flatlaf.prefs.dir", &prefs.to_string_lossy());
    for (name, open) in apps::STANDALONE_TESTS {
        let frame = open(&[FlatLightLaf::CLASS_NAME.to_string()]);
        window::set_active(Some(frame));
        frame.validate();
        let image = Image::paint(frame.width() as u32, frame.height() as u32, |g| frame.paint(g)).unwrap_or_else(|| panic!("{name}: {:?}", frame.bounds()));
        if let Some(dir) = std::env::var_os("FLATLAF_TEST_WINDOWS_DIR") {
            std::fs::write(PathBuf::from(dir).join(format!("{name}.png")), image.encode_png().unwrap()).unwrap();
        }
        window::request_close(frame);
        assert!(!frame.is_alive(), "{name}");
        assert!(window::windows().is_empty(), "{name}");
    }
    let _ = std::fs::remove_dir_all(prefs);
}
