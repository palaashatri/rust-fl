//! Uses the test windows for features of other libraries and of the platform.
//! This is a single test because custom defaults sources are used by all threads.

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::laf::{self, system_properties};
use flatlaf::swing::table::SortOrder::{self, Ascending, Descending};
use flatlaf::swing::{table_header, window};
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::{Event, MouseButton, MouseEvent, MouseEventKind};
use flatlaf::{Color, Component};
use flatlaf_testing::apps;

fn for_each_component(c: Component, f: &mut dyn FnMut(Component)) {
    f(c);
    for child in c.children() {
        for_each_component(child, f);
    }
}

fn find(root: Component, kind: Kind, text: &str) -> Component {
    let mut found = None;
    for_each_component(root, &mut |c| {
        if c.kind() == kind && (text.is_empty() || c.text() == text) && found.is_none() {
            found = Some(c);
        }
    });
    found.unwrap_or_else(|| panic!("{kind:?} {text}"))
}

fn open(name: &str) -> Component {
    let frame = apps::STANDALONE_TESTS.iter().find(|t| t.0 == name).unwrap().1(&[]);
    frame.validate();
    frame
}

fn mouse(c: Component, kind: MouseEventKind, button: MouseButton, x: i32, y: i32, click_count: i32) {
    let l = c.location_in_root();
    let e = MouseEvent { kind, x, y, window_x: l.x + x, window_y: l.y + y, button, modifiers: 0, click_count, popup_trigger: false };
    flatlaf::ui::dispatch_event(c, &Event::Mouse(e));
}

fn awt() {
    let frame = open("FlatAWTTest");
    let button = find(frame, Kind::Button, "text");
    let list = find(frame, Kind::List, "");
    let (enabled, colors, background) = (find(frame, Kind::CheckBox, "enabled"), find(frame, Kind::CheckBox, "explicit colors"), find(frame, Kind::CheckBox, "background color"));

    enabled.do_click();
    assert!(!button.is_enabled() && !list.is_enabled() && enabled.is_enabled() && colors.is_enabled());
    enabled.do_click();
    assert!(button.is_enabled() && list.is_enabled());

    let old = (button.background(), button.foreground(), list.background());
    colors.do_click();
    assert_eq!((button.background(), button.foreground(), list.background()), (Some(Color::GREEN), Some(Color::RED), Some(Color::GREEN)));
    colors.do_click();
    assert_eq!((button.background(), button.foreground(), list.background()), old);

    let content_pane = window::content_pane(frame);
    let old = content_pane.background();
    background.do_click();
    assert_eq!(content_pane.background(), Some(Color::ORANGE));
    background.do_click();
    assert_eq!(content_pane.background(), old);

    mouse(list, MouseEventKind::Pressed, MouseButton::Right, 5, 5, 1);
    assert_eq!(flatlaf::swing::menu::selected_path().len(), 1);
    window::request_close(frame);
    assert!(flatlaf::swing::menu::selected_path().is_empty());
}

fn modular_app() {
    let frame = open("FlatModularAppTest");
    let label = find(frame, Kind::Label, "Hello World");
    // from "themes" and "themes2"
    assert_eq!(label.foreground(), Some(Color::rgb(255, 0, 0)));
    assert_eq!(window::content_pane(frame).background(), Some(Color::rgb(0xee, 0xff, 0xee)));
    // from "themes3"
    assert_eq!(flatlaf::defaults::ui_manager::get_string("ButtonUI").as_deref(), Some("com.formdev.flatlaf.testing.modular.app.plaf.MyButtonUI"));
    assert!(find(frame, Kind::Button, "Hello").icon().is_some());
    window::request_close(frame);

    assert!(laf::custom_defaults_sources().is_empty());
    FlatLightLaf::setup();
    assert_ne!(Component::label("").foreground(), Some(Color::rgb(255, 0, 0)));
}

fn glazed_lists() {
    let prefs = std::env::temp_dir().join(format!("flatlaf-library-test-windows-{}", std::process::id()));
    system_properties::set("flatlaf.prefs.dir", &prefs.to_string_lossy());
    apps::init(&[FlatLightLaf::CLASS_NAME.to_string()]);
    let frame = apps::FlatTestFrame::new("FlatGlazedListsTest");
    apps::TESTS.iter().find(|t| t.0 == "FlatGlazedListsTest").unwrap().1(&frame);
    frame.show();
    frame.this.validate();
    let table = find(frame.this, Kind::Table, "");
    let header = table.table_header().unwrap();
    let click = |column: usize, count: i32| -> Vec<(usize, SortOrder)> {
        let r = table_header::header_rect(header, column);
        for kind in [MouseEventKind::Pressed, MouseEventKind::Released, MouseEventKind::Clicked] {
            mouse(header, kind, MouseButton::Left, r.x + r.width / 2, r.y + r.height / 2, count);
        }
        table.row_sorter().unwrap().sort_keys()
    };
    assert_eq!(click(4, 1), [(0, Ascending), (4, Ascending)]);
    assert_eq!(click(0, 1), [(0, Descending), (4, Ascending)]);
    assert_eq!(table.convert_row_to_model(0), 8, "item 9");
    click(4, 1);
    assert_eq!(click(4, 2), [(4, Ascending)]);
    window::request_close(frame.this);
    let _ = std::fs::remove_dir_all(prefs);
}

#[test]
fn library_test_windows() {
    awt();
    modular_app();
    glazed_lists();
    assert!(window::windows().is_empty());
}
