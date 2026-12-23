//! Behavior of split panes.
use flatlaf::graphics::Image;
use flatlaf::swing::split_pane::*;
use flatlaf::ui::event::MouseEventKind::*;
use flatlaf::ui::flat::split_pane::FlatSplitPaneUI;
use flatlaf::ui::{focus, with_ui, Component, Kind};
use flatlaf_testing::events::*;

fn setup(orientation: i32) -> (Component, Component) {
    flatlaf::laf::system_properties::set("flatlaf.animation", "false");
    flatlaf::laf::themes::FlatLightLaf::setup();
    let frame = Component::new_raw(Kind::Frame);
    frame.set_size(600, 400);
    frame.set_layout(None);
    let s = Component::split_pane(orientation, Component::button("Left"), Component::button("Right"));
    frame.add(s);
    s.set_bounds_xywh(0, 0, 300, 200);
    frame.validate();
    (frame, s)
}
fn divider(s: Component) -> Component {
    with_ui::<FlatSplitPaneUI, _>(s, |ui| ui.divider()).flatten().unwrap()
}
fn paint(c: Component) {
    Image::paint(c.width() as u32, c.height() as u32, |g| c.paint(g)).unwrap();
}
fn drag(d: Component, dx: i32, dy: i32) {
    mouse(d, Pressed, 2, 50);
    // events are relative to the current location of the divider
    let (x, y) = (d.x(), d.y());
    mouse(d, Dragged, 2 + dx, 50 + dy);
    let moved = (d.x() - x, d.y() - y);
    mouse(d, Released, 2 + dx - moved.0, 50 + dy - moved.1);
}

#[test]
fn dragging() {
    let (f, s) = setup(HORIZONTAL_SPLIT);
    s.set_divider_location(100);
    f.validate();
    let d = divider(s);
    assert_eq!((d.x(), d.width(), d.height()), (100, 5, 200));
    for continuous in [true, false] {
        s.set_prop("continuousLayout", continuous);
        drag(d, 40, 0);
        f.validate();
        assert_eq!((s.divider_location(), d.x()), (140, 140), "{continuous}");
        assert_eq!((s.left_component().unwrap().width(), s.right_component().unwrap().x()), (140, 145));
        drag(d, -40, 0);
        f.validate();
        assert_eq!(s.divider_location(), 100);
    }
    // limited by the minimum sizes
    drag(d, -400, 0);
    f.validate();
    assert_eq!(s.divider_location(), s.left_component().unwrap().minimum_size().width);
    drag(d, 900, 0);
    f.validate();
    assert_eq!(s.divider_location(), 300 - 5 - s.right_component().unwrap().minimum_size().width);
}

#[test]
fn keyboard() {
    let (f, s) = setup(VERTICAL_SPLIT);
    s.set_divider_location(80);
    f.validate();
    // F8 moves focus to the divider
    s.left_component().unwrap().request_focus();
    assert!(key(s, "F8"));
    assert_eq!(focus::focus_owner(), Some(s));
    key(s, "DOWN");
    f.validate();
    assert_eq!(s.divider_location(), 83);
    key(s, "UP");
    f.validate();
    key(s, "UP");
    f.validate();
    assert_eq!(s.divider_location(), 77);
    key(s, "HOME");
    f.validate();
    let min = s.divider_location();
    key(s, "END");
    f.validate();
    assert!(min < 77 && s.divider_location() > 100, "{min} {}", s.divider_location());
}

#[test]
fn one_touch_buttons() {
    let (f, s) = setup(HORIZONTAL_SPLIT);
    s.set_prop("oneTouchExpandable", true);
    s.set_divider_location(120);
    f.validate();
    let (l, r) = with_ui::<FlatSplitPaneUI, _>(s, |ui| ui.one_touch_buttons()).flatten().unwrap();
    let press = |b: Component| {
        click(b, 2, 2);
        f.validate();
    };
    press(l);
    assert_eq!((divider(s).x(), s.left_component().unwrap().width()), (0, 0));
    press(r);
    assert_eq!(divider(s).x(), 120);
    press(r);
    assert_eq!(divider(s).x(), 295);
    press(l);
    assert_eq!(divider(s).x(), 120);
}

#[test]
fn resizing() {
    for (weight, location) in [(0.0, 100), (0.5, 150), (1.0, 200)] {
        let (f, s) = setup(HORIZONTAL_SPLIT);
        s.set_resize_weight(weight);
        s.set_divider_location(100);
        f.validate();
        paint(s);
        s.set_size(400, 200);
        f.validate();
        assert_eq!(s.divider_location(), location, "{weight}");
    }
}

#[test]
fn replacing_components() {
    let (f, s) = setup(HORIZONTAL_SPLIT);
    let b = Component::button("New");
    s.set_right_component(Some(b));
    f.validate();
    assert_eq!((s.right_component(), s.child_count()), (Some(b), 3));
    assert!(b.width() > 100);
    s.set_right_component(None);
    f.validate();
    assert_eq!((s.right_component(), s.child_count()), (None, 2));
}

#[test]
fn switching_laf() {
    let (f, s) = setup(HORIZONTAL_SPLIT);
    s.set_divider_location(130);
    f.validate();
    flatlaf::laf::themes::FlatDarkLaf::setup();
    f.update_component_tree_ui();
    f.validate();
    assert_eq!((s.child_count(), s.divider_location(), divider(s).x()), (3, 130, 130));
    s.set_prop("orientation", VERTICAL_SPLIT);
    f.validate();
    assert_eq!((s.divider_location(), divider(s).y()), (130, 130));
}
