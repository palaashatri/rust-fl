//! Opens all test windows without a windowing system and uses them with several themes and settings.
//!
//! Set the environment variable `FLATLAF_TEST_WINDOWS_DIR` to store images of the windows in a folder.

use std::path::PathBuf;
use std::rc::Rc;

use flatlaf::graphics::Image;
use flatlaf::laf::themes::*;
use flatlaf::laf::{self, system_properties};
use flatlaf::swing::window;
use flatlaf_testing::apps::{self, FlatTestFrame};
use flatlaf_testing::test_laf::FlatTestLaf;

fn paint(frame: &FlatTestFrame, name: &str) {
    let w = frame.this;
    w.validate();
    let image = Image::paint(w.width() as u32, w.height() as u32, |g| w.paint(g)).unwrap_or_else(|| panic!("{name}: {:?}", w.bounds()));
    if let Some(dir) = std::env::var_os("FLATLAF_TEST_WINDOWS_DIR") {
        std::fs::write(PathBuf::from(dir).join(format!("{name}.png")), image.encode_png().unwrap()).unwrap();
    }
}

fn store_content_image(frame: &FlatTestFrame, name: &str) {
    let c = frame.content();
    window::content_pane(frame.this).remove_all();
    window::set_content_pane(frame.this, c);
    window::pack(frame.this);
    window::show(frame.this);
    paint(frame, name);
}

#[test]
fn all_test_windows() {
    let prefs = std::env::temp_dir().join(format!("flatlaf-test-windows-{}", std::process::id()));
    system_properties::set("flatlaf.prefs.dir", &prefs.to_string_lossy());
    apps::init(&[FlatLightLaf::CLASS_NAME.to_string()]);
    FlatTestLaf::install_addons();
    let only = std::env::var("FLATLAF_TEST_WINDOW").ok();

    for &(name, add_content) in apps::TESTS {
        if only.as_ref().is_some_and(|o| o != name) {
            continue;
        }
        println!("{name}");
        laf::setup(Rc::new(FlatLightLaf::new()));
        let frame = FlatTestFrame::new(name);
        add_content(&frame);
        if std::env::var_os("FLATLAF_TEST_WINDOWS_CONTENT").is_some() {
            // only store image of the content (for comparing it with the Java version)
            store_content_image(&frame, name);
            window::close(frame.this);
            continue;
        }
        frame.show();
        let size = frame.content().size();
        assert!(size.width > 50 && size.height > 20, "{name}: {size:?}");
        paint(&frame, &format!("{name}-light"));

        for (suffix, laf) in [("dark", FlatDarkLaf::new()), ("mac", FlatMacLightLaf::new()), ("test", FlatTestLaf::new())] {
            laf::setup(Rc::new(laf));
            laf::update_ui();
            window::pack(frame.this);
            paint(&frame, &format!("{name}-{suffix}"));
        }
        laf::setup(Rc::new(FlatLightLaf::new()));
        laf::update_ui();

        frame.set_left_to_right(false);
        paint(&frame, &format!("{name}-rtl"));
        frame.set_left_to_right(true);

        frame.enabled_check_box.do_click();
        paint(&frame, &format!("{name}-disabled"));

        window::request_close(frame.this);
        assert!(!frame.this.is_alive());
        assert!(window::windows().is_empty(), "{name}");
    }
    let _ = std::fs::remove_dir_all(prefs);
}
