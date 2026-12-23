//! Behavior of combo boxes.
use std::cell::Cell;
use std::rc::Rc;

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use flatlaf::ui::{dispatch_event, popup, Component, Kind};
use flatlaf::Value;

fn key(c: Component, k: &str) -> bool {
    let ks = KeyStroke::parse(k).unwrap();
    dispatch_event(c, &Event::Key(KeyEvent { kind: KeyEventKind::Pressed, key: ks.key, ch: None, modifiers: ks.modifiers, consumed: false }))
}
fn typed(c: Component, ch: char) -> bool {
    dispatch_event(c, &Event::Key(KeyEvent { kind: KeyEventKind::Typed, key: String::new(), ch: Some(ch), modifiers: 0, consumed: false }))
}
fn mouse(c: Component, kind: MouseEventKind, x: i32, y: i32) {
    let l = c.location_in_root();
    let e = MouseEvent { kind, x, y, window_x: l.x + x, window_y: l.y + y, button: MouseButton::Left, modifiers: 0, click_count: 1, popup_trigger: false };
    dispatch_event(c, &Event::Mouse(e));
}

fn setup(n: usize, y: i32) -> (Component, Component, Rc<Cell<i32>>) {
    // shortcuts are different on macOS
    flatlaf::util::system_info::set_platform_override(Some(flatlaf::util::system_info::Platform::Linux));
    flatlaf::laf::themes::FlatLightLaf::setup();
    let w = Component::new_raw(Kind::Frame);
    w.set_size(400, 300);
    let c = Component::combo_box((0..n).map(|i| format!("{}{i}", ["alpha", "beta", "gamma", "delta"][i % 4]).as_str().into()).collect::<Vec<Value>>());
    w.add(c);
    let s = c.preferred_size();
    c.set_bounds_xywh(10, y, s.width, s.height);
    c.validate();
    let actions = Rc::new(Cell::new(0));
    let a = actions.clone();
    c.on_action(move |_| a.set(a.get() + 1));
    (w, c, actions)
}

#[test]
fn popup_with_mouse() {
    let (w, c, actions) = setup(4, 20);
    assert_eq!(c.selected_index(), Some(0));
    mouse(c, MouseEventKind::Pressed, 5, 5);
    assert!(c.is_combo_popup_visible());
    mouse(c, MouseEventKind::Released, 5, 5);
    let b = popup::popups(w)[0].bounds();
    assert_eq!((b.x, b.y), (10, 20 + c.height()));
    assert_eq!(b.width, c.width().max(b.width));
    let list = c.combo_popup().unwrap().list;
    let row = list.height() / 4;
    mouse(list, MouseEventKind::Moved, 5, row * 2 + 2);
    assert_eq!((list.selected_index(), c.selected_index()), (Some(2), Some(0)));
    mouse(list, MouseEventKind::Released, 5, row * 2 + 2);
    assert_eq!(c.selected_index(), Some(2));
    assert_eq!(actions.get(), 1);
    assert!(!c.is_combo_popup_visible() && popup::popups(w).is_empty());
    // press, drag and release
    mouse(c, MouseEventKind::Pressed, 5, 5);
    mouse(c, MouseEventKind::Dragged, 5, c.height() + 4);
    assert_eq!(list.selected_index(), Some(0));
    mouse(c, MouseEventKind::Released, 5, c.height() + 4);
    assert_eq!(c.selected_index(), Some(0));
    assert!(!c.is_combo_popup_visible());
}

#[test]
fn popup_above() {
    let (w, c, _) = setup(4, 260);
    c.set_combo_popup_visible(true);
    let b = popup::popups(w)[0].bounds();
    assert_eq!(b.y + b.height, 260);
}

#[test]
fn keyboard() {
    let (_w, c, actions) = setup(40, 20);
    assert!(key(c, "DOWN"));
    assert_eq!((c.selected_index(), actions.get(), c.is_combo_popup_visible()), (Some(1), 1, false));
    // enter is for default button
    assert!(!key(c, "ENTER"));
    key(c, "alt DOWN");
    assert!(c.is_combo_popup_visible());
    key(c, "PAGE_DOWN");
    assert_eq!(c.selected_index(), Some(16));
    key(c, "END");
    let p = c.combo_popup().unwrap();
    assert_eq!(p.list.selected_index(), Some(39));
    assert!(p.scroll_pane.view_position().y > 0);
    assert!(key(c, "ESCAPE") && !c.is_combo_popup_visible());
    assert!(!key(c, "ESCAPE"));
    key(c, "HOME");
    typed(c, 'g');
    assert_eq!(c.selected_index(), Some(2));
    c.dispose();
}

#[test]
fn space_opens_popup() {
    let (_w, c, _) = setup(4, 20);
    assert!(typed(c, ' '));
    assert!(c.is_combo_popup_visible());
}

#[test]
fn editable() {
    let (_w, c, actions) = setup(4, 20);
    c.set_prop("editable", true);
    let e = c.combo_editor().unwrap();
    assert_eq!(e.text(), "alpha0");
    c.set_selected_index(Some(1));
    assert_eq!(e.text(), "beta1");
    e.set_text("other");
    assert_eq!(c.selected_item(), Value::from("beta1"));
    key(e, "ENTER");
    assert_eq!((c.selected_item(), c.selected_index()), (Value::from("other"), None));
    assert_eq!(actions.get(), 2);
    c.update_ui();
    assert_eq!(c.combo_editor().unwrap().text(), "other");
    c.set_prop("editable", false);
    assert!(c.combo_editor().is_none());
}
