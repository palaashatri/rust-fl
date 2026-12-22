//! Behavior of tool bars.
use flatlaf::laf::client_properties::STYLE;
use flatlaf::swing::constants::*;
use flatlaf::swing::layout::*;
use flatlaf::ui::event::MouseEventKind::*;
use flatlaf::ui::{focus, popup, Component, Kind};
use flatlaf::Value;
use flatlaf_testing::events::*;

fn setup() -> (Component, Component, Vec<Component>) {
    flatlaf::laf::system_properties::set("flatlaf.animation", "false");
    flatlaf::laf::themes::FlatLightLaf::setup();
    let frame = Component::new_raw(Kind::Frame);
    frame.set_size(400, 300);
    frame.set_layout(Some(BorderLayout::new(0, 0)));
    let t = Component::tool_bar(HORIZONTAL);
    let v: Vec<Component> = (0..3).map(|i| Component::button(&format!("B{i}"))).collect();
    v.iter().for_each(|b| t.add(*b));
    frame.add_with(t, Value::str(NORTH));
    frame.add(Component::button("Center"));
    frame.validate();
    (frame, t, v)
}

#[test]
fn focusable_buttons() {
    let (_, t, v) = setup();
    assert!(v.iter().all(|b| !b.is_focusable()));
    // buttons are focusable again after they were removed
    t.remove(v[0]);
    assert!(v[0].is_focusable());
    t.add(v[0]);
    assert!(!v[0].is_focusable());
    t.put_client_property(STYLE, Value::str("focusableButtons: true"));
    assert!(v.iter().all(|b| b.is_focusable()));
    t.put_client_property(STYLE, Value::Null);
    assert!(v.iter().all(|b| !b.is_focusable()));
}

#[test]
fn arrow_keys() {
    let (f, t, v) = setup();
    t.put_client_property(STYLE, Value::str("focusableButtons: true"));
    v[0].request_focus();
    key(t, "RIGHT");
    assert_eq!(focus::focus_owner(), Some(v[1]));
    v[2].set_enabled(false);
    key(t, "RIGHT");
    assert_eq!(focus::focus_owner(), Some(v[0]));
    key(t, "LEFT");
    assert_eq!(focus::focus_owner(), Some(v[1]));
    // TAB leaves the tool bar and returns to the last focused button
    let center = f.children()[1];
    focus::focus_next(true);
    assert_eq!(focus::focus_owner(), Some(center));
    focus::focus_next(true);
    assert_eq!(focus::focus_owner(), Some(v[1]));
    focus::focus_next(false);
    assert_eq!(focus::focus_owner(), Some(center));
}

#[test]
fn orientation() {
    let (f, t, _) = setup();
    t.add_separator();
    let s = t.children()[3];
    assert_eq!(s.prop_int("orientation"), VERTICAL);
    t.set_prop("orientation", VERTICAL);
    assert_eq!(s.prop_int("orientation"), HORIZONTAL);
    f.validate();
    assert!(t.children().windows(2).all(|w| w[0].y() < w[1].y()));
}

#[test]
fn docking() {
    let (f, t, _) = setup();
    let h = t.height();
    let drag = |x: i32, y: i32| {
        mouse(t, Pressed, 3, 5);
        mouse(t, Dragged, x - t.x(), y - t.y());
        assert_eq!(popup::popups(f).len(), t.prop_bool("floatable") as usize);
        mouse(t, Released, x - t.x(), y - t.y());
        assert!(popup::popups(f).is_empty());
        f.validate();
    };
    // not floatable by default
    drag(3, 200);
    assert_eq!(t.bounds().height, h);

    t.set_floatable(true);
    f.validate();
    drag(3, 200);
    assert_eq!((t.prop_int("orientation"), (t.x(), t.y()), t.height()), (VERTICAL, (0, 0), 300));
    drag(200, 298);
    assert_eq!((t.prop_int("orientation"), t.y() + t.height(), t.width()), (HORIZONTAL, 300, 400));

    // float in its own window and dock again
    drag(200, 150);
    let w = t.floating_window().unwrap();
    assert_eq!((t.window(), f.child_count()), (Some(w), 1));
    flatlaf::swing::tool_bar::dock(t, None);
    f.validate();
    assert_eq!((t.window(), t.y() + t.height(), t.floating_window()), (Some(f), 300, None));
}
