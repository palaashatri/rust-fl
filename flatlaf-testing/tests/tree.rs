//! Behavior of trees.
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::tree::*;
use flatlaf::ui::event::{modifiers, Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind::*};
use flatlaf::ui::{dispatch_event, Component, Kind};
use std::rc::Rc;

fn key(c: Component, k: &str) -> bool {
    let ks = KeyStroke::parse(k).unwrap();
    dispatch_event(c, &Event::Key(KeyEvent { kind: KeyEventKind::Pressed, key: ks.key, ch: None, modifiers: ks.modifiers, consumed: false }))
}
fn typed(c: Component, ch: char) {
    dispatch_event(c, &Event::Key(KeyEvent { kind: KeyEventKind::Typed, key: String::new(), ch: Some(ch), modifiers: 0, consumed: false }));
}
fn press(c: Component, x: i32, y: i32, modifiers: u32, click_count: i32) {
    let l = c.location_in_root();
    let e = MouseEvent { kind: Pressed, x, y, window_x: l.x + x, window_y: l.y + y, button: MouseButton::Left, modifiers, click_count, popup_trigger: false };
    dispatch_event(c, &Event::Mouse(e));
}
fn setup() -> Component {
    // shortcuts are different on macOS
    flatlaf::util::system_info::set_platform_override(Some(flatlaf::util::system_info::Platform::Linux));
    flatlaf::laf::themes::FlatLightLaf::setup();
    let w = Component::new_raw(Kind::Frame);
    w.set_size(300, 300);
    w.set_layout(None);
    let t = Component::new(Kind::Tree);
    w.add(t);
    t.set_bounds_xywh(0, 0, 200, 250);
    w.validate();
    t.request_focus();
    t
}
fn sel(t: Component) -> Vec<usize> {
    (0..t.tree_rows().len()).filter(|r| t.is_row_selected(*r)).collect()
}

#[test]
fn mouse() {
    let t = setup();
    assert_eq!(t.tree_rows().len(), 4);
    let mid = |r| {
        let b = row_bounds(t, r).unwrap();
        (b.x, b.y + b.height / 2)
    };
    // expand control
    let (x, y) = mid(1);
    press(t, x - 10, y, 0, 1);
    assert_eq!(t.tree_rows().len(), 8);
    assert!(sel(t).is_empty());
    // wide selection
    press(t, 190, mid(2).1, 0, 1);
    assert_eq!(sel(t), [2]);
    press(t, 190, mid(4).1, modifiers::SHIFT, 1);
    assert_eq!(sel(t), [2, 3, 4]);
    press(t, 190, mid(3).1, modifiers::CTRL, 1);
    assert_eq!(sel(t), [2, 4]);
    // collapsing moves selection to parent
    press(t, x - 10, y, 0, 1);
    assert_eq!(sel(t), [1]);
    // double click
    press(t, x + 2, y, 0, 2);
    assert_eq!(t.tree_rows().len(), 8);
}

#[test]
fn keyboard() {
    let t = setup();
    key(t, "DOWN");
    assert_eq!(sel(t), [0]);
    key(t, "DOWN");
    key(t, "RIGHT");
    assert_eq!((sel(t), t.tree_rows().len()), (vec![1], 8));
    key(t, "RIGHT");
    assert_eq!(sel(t), [2]);
    key(t, "shift DOWN");
    assert_eq!(sel(t), [2, 3]);
    key(t, "LEFT");
    assert_eq!(sel(t), [1]);
    key(t, "LEFT");
    assert_eq!(t.tree_rows().len(), 4);
    typed(t, 'f');
    assert_eq!(sel(t), [3]);
    key(t, "HOME");
    key(t, "ctrl A");
    assert_eq!(sel(t).len(), 4);
}

#[test]
fn model_and_editing() {
    let t = setup();
    let m = Rc::new(DefaultTreeModel::new("root"));
    let a = m.add(0, "a");
    let b = m.add(a, "b");
    let c = m.add(b, "c");
    t.set_tree_model(m.clone());
    assert_eq!(t.tree_rows().len(), 2);
    t.set_selected_nodes(&[c]);
    assert_eq!((t.tree_rows().len(), t.lead_row()), (4, Some(3)));
    assert!(!t.edit_node(c));
    t.set_prop("editable", true);
    key(t, "F2");
    let e = t.tree_editor_component().unwrap();
    assert!(e.has_focus());
    e.set_text("renamed");
    key(e, "ENTER");
    assert_eq!(m.value(c).as_str(), Some("renamed"));
    assert!(t.has_focus());
    m.remove(b);
    t.tree_changed();
    assert_eq!(t.tree_rows().len(), 2);
}
