//! Behavior of components and windows that has no counterpart in the tests of upstream.

mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::laf::client_properties::*;
use flatlaf::swing::file_chooser::FileFilter;
use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::swing::window;
use flatlaf::ui::{focus, popup, Component};
use flatlaf::util::geom::{Dimension, Rectangle};
use flatlaf::{Color, Value};

fn count_color(c: Component, color: Color) -> usize {
    let (w, h) = (c.width() as u32, c.height() as u32);
    let img = flatlaf::graphics::Image::paint(w, h, |g| c.paint(g)).unwrap();
    (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|(x, y)| img.pixel(*x, *y) == Some(color)).count()
}

#[test]
fn perform_action_by_name() {
    let _lock = common::setup(false);
    let list = Component::list(vec![Value::str("a"), Value::str("b"), Value::str("c")]);
    assert!(list.perform_action("selectAll"));
    assert_eq!(list.list_selection().indices(), [0, 1, 2]);
    assert!(!list.perform_action("unknown"));

    let text = Component::text_field("hello", 10);
    assert!(text.perform_action("select-all"));
    assert_eq!(text.selected_text().as_deref(), Some("hello"));
}

#[test]
fn changing_layout_constraints() {
    let _lock = common::setup(false);
    let p = Component::panel(MigLayout::new("insets 0, gap 0", "", ""));
    let label = Component::label("x");
    p.add_to(label, "cell 0 0, width 100!, height 20!");
    assert_eq!(p.preferred_size(), Dimension::new(100, 20));

    label.set_layout_constraints(Some(Value::str("cell 0 0, width 50!, height 30!")));
    assert_eq!(p.preferred_size(), Dimension::new(50, 30));
}

#[test]
fn focus_traversal_exclusion() {
    let _lock = common::setup(false);
    let p = Component::panel(MigLayout::new("", "", ""));
    let inner = Component::panel(MigLayout::new("", "", ""));
    let (a, b, c) = (Component::button("a"), Component::button("b"), Component::button("c"));
    p.add(a);
    p.add(inner);
    inner.add(b);
    p.add(c);
    assert_eq!(focus::focus_cycle(p), [a, b, c]);
    inner.set_focus_traversal_excluded(true);
    assert_eq!(focus::focus_cycle(p), [a, c]);
}

#[test]
fn maximized_bounds() {
    let _lock = common::setup(false);
    let f = window::frame("f");
    f.set_bounds(Rectangle::new(10, 20, 300, 200));

    let changes = Rc::new(Cell::new(0));
    let n = changes.clone();
    f.add_property_listener(Rc::new(move |_, name, old, new| {
        if name == "bounds" {
            assert_ne!(old.as_object::<Rectangle>(), new.as_object::<Rectangle>());
            n.set(n.get() + 1);
        }
    }));

    window::set_maximized_bounds(f, Some(Rectangle::new(50, 100, 1000, 700)));
    assert_eq!(f.bounds(), Rectangle::new(10, 20, 300, 200));
    window::set_maximized(f, true);
    assert_eq!(f.bounds(), Rectangle::new(50, 100, 1000, 700));
    assert_eq!(changes.get(), 1);
    window::set_maximized(f, false);
    assert_eq!(f.bounds(), Rectangle::new(10, 20, 300, 200));
    assert_eq!(changes.get(), 2);
    f.dispose();
}

#[test]
fn replacing_root_pane() {
    let _lock = common::setup(false);
    let f = window::frame("f");
    let button = Component::button("old");
    window::content_pane(f).add(button);

    let new = window::new_root_pane();
    let old = window::set_root_pane(f, new).unwrap();
    assert_eq!(window::root_pane(f), Some(new));
    // the old root pane still can be used
    assert!(button.is_alive() && button.window().is_none());
    assert_eq!(button.root(), old);

    let button = Component::button("new");
    window::content_pane(f).add(button);
    assert_eq!(button.window(), Some(f));
    f.dispose();
    old.dispose();
}

#[test]
fn menu_bar_in_full_window_content_mode() {
    let _lock = common::setup(false);
    for show_rectangles in [false, true] {
        ui_manager::put("FlatLaf.debug.titlebar.showRectangles", show_rectangles);
        let f = window::frame("f");
        window::set_decorated(f, true);
        let menu_bar = Component::menu_bar();
        menu_bar.add(Component::menu("File"));
        window::set_menu_bar(f, Some(menu_bar));
        window::root_pane(f).unwrap().put_client_property(FULL_WINDOW_CONTENT, true);
        f.set_bounds(Rectangle::new(0, 0, 600, 400));
        f.validate();
        let buttons = window::root_pane(f).unwrap().client_property(FULL_WINDOW_CONTENT_BUTTONS_BOUNDS);
        let buttons = *buttons.as_object::<Rectangle>().expect("buttons bounds");
        // the menu bar does not overlap the buttons
        assert!(menu_bar.width() > 300, "{show_rectangles}: {}", menu_bar.width());
        assert!(menu_bar.location_in_root().x + menu_bar.width() <= buttons.x, "{show_rectangles}");
        f.dispose();
    }
}

#[test]
fn debug_placeholder() {
    let _lock = common::setup(false);
    let p = Component::panel(MigLayout::new("", "", ""));
    p.put_client_property(FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER, "win");
    p.set_size(50, 30);
    assert_eq!(count_color(p, Color::RED), 0);
    ui_manager::put("FlatLaf.debug.panel.showPlaceholders", true);
    assert!(count_color(p, Color::RED) >= 2 * (50 + 28));
}

#[test]
fn native_popup_border() {
    let _lock = common::setup(false);
    ui_manager::put("Popup.borderCornerRadius", 8);
    ui_manager::put("PopupMenu.borderCornerRadius", 8);
    let f = window::frame("f");
    f.set_bounds(Rectangle::new(0, 0, 400, 300));
    f.validate();
    let menu = Component::new_popup_menu();
    menu.add(Component::menu_item("item"));
    let p = popup::show(Some(window::content_pane(f)), menu, 10, 10);
    p.set_native(true);
    assert_eq!(p.border_corner_radius(), 8);
    let color = p.border_color().unwrap();
    let count = || {
        let img = flatlaf::graphics::Image::paint(400, 300, |g| p.paint(g)).unwrap();
        (0..300).flat_map(|y| (0..400).map(move |x| (x, y))).filter(|(x, y)| img.pixel(*x, *y) == Some(color)).count()
    };
    let painted = count();
    assert!(painted > 0);
    // border is painted by the window system
    p.set_native_border(true);
    assert!(count() < painted);
    p.hide();
    f.dispose();
}

#[test]
fn file_chooser_filters() {
    let _lock = common::setup(false);
    let c = Component::file_chooser(None);
    let names = || c.choosable_file_filters().iter().map(|f| f.description.to_string()).collect::<Vec<_>>();
    let all = names();
    assert_eq!(all.len(), 1);
    c.add_choosable_file_filter(FileFilter::extensions("Images", &["png"]));
    assert_eq!(names(), [all[0].as_str(), "Images"]);
    c.remove_choosable_file_filter("Images");
    assert_eq!(names(), all);

    let events = Rc::new(RefCell::new(Vec::new()));
    let e = events.clone();
    c.on_file_chooser_closed(move |_, approved| e.borrow_mut().push(approved));
    c.cancel_file_selection();
    assert_eq!(*events.borrow(), [false]);
}

#[test]
fn option_pane_icon() {
    use flatlaf::swing::option_pane::{DEFAULT_OPTION, PLAIN_MESSAGE};
    let _lock = common::setup(false);
    let p = Component::option_pane("message", PLAIN_MESSAGE, DEFAULT_OPTION);
    assert!(p.icon().is_none());
    p.set_icon(flatlaf::defaults::ui_manager::get_icon("Tree.leafIcon"));
    assert!(p.icon().is_some());
}

/// The menu bar uses no space in the window if it is shown at the top of the screen (macOS).
#[test]
fn screen_menu_bar() {
    use flatlaf::laf::system_properties as sp;
    use flatlaf::swing::{menu, window};
    use flatlaf::ui::event::{KeyEvent, KeyEventKind};
    let _lock = common::setup(false);
    let frame = window::frame("");
    let bar = Component::menu_bar();
    let file = Component::menu("File");
    let open = Component::menu_item("Open");
    open.set_accelerator("meta O");
    let clicked = std::rc::Rc::new(std::cell::Cell::new(0));
    let c = clicked.clone();
    open.on_action(move |_| c.set(c.get() + 1));
    file.add(open);
    bar.add(file);
    window::set_menu_bar(frame, Some(bar));
    let layout = || {
        frame.set_bounds(Rectangle::new(0, 0, 300, 200));
        frame.invalidate_tree();
        frame.validate();
        (window::content_pane(frame).y(), bar.height())
    };
    let (y, height) = layout();
    assert!(y > 0 && height > 0);

    window::set_screen_menu_bar_supported(true);
    assert_eq!(layout(), (y, height), "system property is not set");
    sp::set(sp::APPLE_USE_SCREEN_MENU_BAR, "true");
    assert!(window::is_screen_menu_bar(bar));
    assert_eq!(layout(), (y - height, 0));
    // accelerators still work, but the menu is not opened in the window
    let press = |key: &str, modifiers| menu::process_menu_bar_key_event(bar, &KeyEvent { kind: KeyEventKind::Pressed, key: key.into(), ch: None, modifiers, consumed: false });
    assert!(press("O", flatlaf::laf::input_maps::KeyStroke::META));
    assert_eq!(clicked.get(), 1);
    assert!(!press("F10", 0));

    sp::clear(sp::APPLE_USE_SCREEN_MENU_BAR);
    window::set_screen_menu_bar_supported(false);
    window::close(frame);
}

/// Text must not be truncated on screens with fractional scale factors.
#[test]
fn text_width_on_scaled_screens() {
    let _lock = common::setup(false);
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
        flatlaf::graphics::set_device_scale(scale);
        for text in ["medium", "monospaced", "Window decorations", "iiiiiiii", "WWWWWWWW", "mmmmmmmm", "nnnnnnnnnnnn", "Close", "00000000", "llllllllllll"] {
            // painting a child clips it at its bounds
            let panel = Component::new(flatlaf::ui::Kind::Panel);
            panel.set_layout(None);
            let label = Component::label(text);
            panel.add(label);
            let size = label.preferred_size();
            panel.set_bounds(Rectangle::new(0, 0, size.width + 20, size.height));
            let paint = |width: i32| {
                label.set_bounds(Rectangle::new(0, 0, width, size.height));
                let (w, h) = (((size.width + 20) as f32 * scale) as u32, (size.height as f32 * scale) as u32);
                flatlaf::graphics::Image::paint(w, h, |g| {
                    g.scale(scale, scale);
                    panel.paint(g);
                })
                .unwrap()
            };
            let (exact, wide) = (paint(size.width), paint(size.width + 20));
            let columns = (0..wide.width()).filter(|x| (0..wide.height()).any(|y| exact.pixel(*x, y) != wide.pixel(*x, y))).count();
            // antialiased edges of glyphs may be wider than the advance
            assert!(columns <= 1, "{text:?} is truncated by {columns} pixels at scale factor {scale}");
        }
    }
    flatlaf::graphics::set_device_scale(1.0);
}

#[test]
fn component_by_name() {
    let (outer, inner, label) = (Component::new(flatlaf::ui::Kind::Panel), Component::new(flatlaf::ui::Kind::Panel), Component::label("text"));
    outer.add(Component::label("other"));
    outer.add(inner);
    inner.add(label);
    label.set_name(Some("label"));
    assert_eq!(outer.component_by_name("label"), Some(label));
    assert_eq!(outer.component_by_name("text"), None);
}
