//! Behavior of menus and popups.
use std::cell::Cell;
use std::rc::Rc;

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::menu;
use flatlaf::ui::event::{self, Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use flatlaf::ui::{dispatch_event, popup, timer, Component, Kind};
use flatlaf::util::geom::Point;

fn key(k: &str) -> KeyEvent {
    let ks = KeyStroke::parse(k).unwrap();
    KeyEvent { kind: KeyEventKind::Pressed, key: ks.key, ch: None, modifiers: ks.modifiers, consumed: false }
}

fn mouse(w: Component, c: Component, kind: MouseEventKind) {
    let l = c.location_in_root();
    let (x, y) = (c.width() / 2, c.height() / 2);
    event::set_mouse_location(Some((w, Point::new(l.x + x, l.y + y))));
    let e = MouseEvent { kind, x, y, window_x: l.x + x, window_y: l.y + y, button: MouseButton::Left, modifiers: 0, click_count: 1, popup_trigger: false };
    dispatch_event(c, &Event::Mouse(e));
}

fn setup() -> (Component, Component, Vec<Component>, Rc<Cell<i32>>) {
    // shortcuts are different on macOS
    flatlaf::util::system_info::set_platform_override(Some(flatlaf::util::system_info::Platform::Linux));
    flatlaf::laf::themes::FlatLightLaf::setup();
    let w = Component::new_raw(Kind::Frame);
    w.set_size(600, 400);
    let mb = Component::new(Kind::MenuBar);
    w.add(mb);
    let clicked = Rc::new(Cell::new(0));
    let mut menus = Vec::new();
    for t in ["File", "Edit"] {
        let m = Component::menu(t);
        m.set_mnemonic(t.chars().next().unwrap());
        for (i, n) in ["One", "Two", "Three"].iter().enumerate() {
            let it = Component::menu_item(n);
            it.set_mnemonic(n.chars().next().unwrap());
            let c = clicked.clone();
            it.on_action(move |_| c.set(i as i32 + 1));
            m.add(it);
        }
        let sub = Component::menu("Sub");
        sub.add(Component::menu_item("Sub item"));
        m.add(sub);
        mb.add(m);
        menus.push(m);
    }
    menus[0].popup_menu().child(1).unwrap().set_accelerator("ctrl T");
    let s = mb.preferred_size();
    mb.set_bounds_xywh(0, 0, 600, s.height);
    mb.validate();
    (w, mb, menus, clicked)
}

#[test]
fn mouse_and_keyboard() {
    let (w, mb, menus, clicked) = setup();
    // open menu with mouse
    mouse(w, menus[0], MouseEventKind::Pressed);
    let pm = menus[0].popup_menu();
    assert_eq!(menu::selected_path(), vec![mb, menus[0], pm]);
    assert!(pm.is_popup_visible() && menus[0].is_selected());
    let p = pm.popup().unwrap();
    assert_eq!((p.bounds().x, p.bounds().y), (0, menus[0].height()));
    assert_eq!(pm.window(), Some(w));
    assert_eq!(popup::component_at(w, 20, menus[0].height() + 20), pm.child(0));
    // move to other top level menu
    mouse(w, menus[1], MouseEventKind::Entered);
    assert!(!pm.is_popup_visible() && menus[1].popup_menu().is_popup_visible());
    // select with keyboard
    assert!(menu::process_key_event(&key("LEFT")));
    assert!(pm.is_popup_visible());
    menu::process_key_event(&key("DOWN"));
    assert!(pm.child(0).unwrap().is_armed());
    menu::process_key_event(&key("UP"));
    let sub = pm.child(3).unwrap();
    assert!(sub.is_selected());
    menu::process_key_event(&key("RIGHT"));
    assert!(sub.popup_menu().is_popup_visible());
    assert_eq!(menu::selected_path().len(), 6);
    assert_eq!(popup::popups(w).len(), 2);
    menu::process_key_event(&key("LEFT"));
    assert!(!sub.popup_menu().is_popup_visible());
    // click item
    let item = pm.child(2).unwrap();
    mouse(w, item, MouseEventKind::Entered);
    assert!(item.is_armed());
    mouse(w, item, MouseEventKind::Released);
    assert_eq!(clicked.get(), 3);
    assert!(menu::selected_path().is_empty() && popup::popups(w).is_empty());
    // mnemonics and accelerators
    assert!(menu::process_menu_bar_key_event(mb, &key("ctrl T")));
    assert_eq!(clicked.get(), 2);
    assert!(menu::process_menu_bar_key_event(mb, &key("alt F")));
    assert!(pm.is_popup_visible());
    assert!(menu::process_key_event(&key("O")));
    assert_eq!(clicked.get(), 1);
    assert!(!pm.is_popup_visible());
    // submenu opens with delay
    mouse(w, menus[0], MouseEventKind::Pressed);
    mouse(w, sub, MouseEventKind::Entered);
    assert!(sub.is_selected() && !sub.popup_menu().is_popup_visible());
    timer::run_due(std::time::Instant::now() + std::time::Duration::from_millis(300));
    assert!(sub.popup_menu().is_popup_visible());
    // safe triangle
    let l = sub.location_in_root();
    let from = Point::new(l.x + sub.width() / 2, l.y + sub.height() / 2);
    assert!(menu::filter_mouse_move(w, Point::new(from.x + 30, from.y + 5), || {}));
    assert!(!menu::filter_mouse_move(w, Point::new(from.x - 10, from.y - 40), || {}));
    // press outside
    assert!(!menu::mouse_pressed(Some(w)));
    assert!(menu::selected_path().is_empty());
}

#[test]
fn popup_scroller() {
    flatlaf::laf::themes::FlatLightLaf::setup();
    let w = Component::new_raw(Kind::Frame);
    w.set_size(300, 200);
    let p = Component::new(Kind::PopupMenu);
    for i in 0..30 {
        p.add(Component::menu_item(&format!("Item {i}")));
    }
    p.show_popup(w, 10, 50);
    let b = popup::popups(w)[0].bounds();
    assert_eq!((b.y, b.height), (0, 200));
    assert!(p.border().is_none());
    menu::process_key_event(&key("UP"));
    let last = p.child(29).unwrap();
    assert!(last.is_armed());
    let l = last.location_in_root();
    assert!(l.y >= 0 && l.y + last.height() <= 200, "{l:?}");
    menu::process_key_event(&key("ESCAPE"));
    assert!(popup::popups(w).is_empty());
    assert!(p.border().is_some() && p.parent().is_none());
}

/// Actions of the action maps (paths as in Java).
#[test]
fn menu_actions() {
    let (_, mb, menus, clicked) = setup();
    let pm = menus[1].popup_menu();
    assert!(menus[1].perform_action("doClick"));
    assert_eq!(menu::selected_path(), vec![mb, menus[1], pm]);
    assert!(menus[1].perform_action("selectMenu"));
    assert_eq!(menu::selected_path(), vec![mb, menus[1], pm, pm.child(0).unwrap()]);
    assert!(pm.child(2).unwrap().perform_action("doClick"));
    assert_eq!(clicked.get(), 3);
    assert!(menu::selected_path().is_empty());
    let sub = pm.child(3).unwrap();
    assert!(sub.perform_action("doClick"));
    assert_eq!(menu::selected_path(), vec![mb, menus[1], pm, sub, sub.popup_menu()]);
    assert!(mb.perform_action("takeFocus"));
    assert_eq!(menu::selected_path(), vec![mb, menus[0], menus[0].popup_menu()]);
    menu::clear_selected_path();
}
