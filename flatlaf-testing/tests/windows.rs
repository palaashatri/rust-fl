//! Behavior of windows, title panes, dialogs, option panes and internal frames.

use flatlaf::defaults::value::Value;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::internal_frame as frames;
use flatlaf::swing::layout::{FlowAlign, FlowLayout, CENTER, NORTH};
use flatlaf::swing::window::{self, CloseOperation};
use flatlaf::swing::{button, input, option_pane};
use flatlaf::ui::component::Cursor;
use flatlaf::ui::event::{KeyEvent, KeyEventKind, MouseButton::{Left, Right}};
use flatlaf::ui::flat::{internal_frame, root_pane, title_pane::FlatTitlePane};
use flatlaf::ui::{focus, popup, timer, Component, Kind};
use flatlaf::util::geom::{Point, Rectangle};
use flatlaf::util::system_info::{set_platform_override, Platform};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

fn setup() {
    set_platform_override(Some(Platform::Linux));
    FlatLightLaf::new().setup();
    window::set_default_frame_decorated(true);
    window::set_default_dialog_decorated(true);
}

fn center(c: Component) -> Point {
    let l = c.location_in_root();
    Point::new(l.x + c.width() / 2, l.y + c.height() / 2)
}
fn press(w: Component, p: Point) {
    input::mouse_moved(w, p, 0);
    input::mouse_pressed(w, p, Left, 0);
}
fn click_at(w: Component, p: Point) {
    press(w, p);
    input::mouse_released(w, p, Left, 0);
}
fn click(w: Component, c: Component) {
    click_at(w, center(c));
}
fn drag(w: Component, from: Point, to: Point) {
    press(w, from);
    input::mouse_moved(w, to, 0);
    input::mouse_released(w, to, Left, 0);
}
fn key_kind(w: Component, k: &str, kind: KeyEventKind) -> bool {
    let ks = KeyStroke::parse(k).unwrap();
    input::key_event(w, &KeyEvent { kind, key: ks.key, ch: None, modifiers: ks.modifiers, consumed: false })
}
fn key(w: Component, k: &str) -> bool {
    let c = key_kind(w, k, KeyEventKind::Pressed);
    key_kind(w, k, KeyEventKind::Released) || c
}

fn frame() -> (Component, Rc<FlatTitlePane>) {
    setup();
    let f = window::frame("Title");
    f.set_bounds_xywh(100, 100, 400, 300);
    window::show(f);
    window::set_active(Some(f));
    (f, root_pane::title_pane(window::root_pane(f).unwrap()).unwrap())
}

#[test]
fn title_pane_buttons() {
    let (f, t) = frame();
    assert!(t.maximize_button.is_visible() && !t.restore_button.is_visible());
    click(f, t.maximize_button);
    assert!(window::is_maximized(f));
    assert_eq!(f.bounds(), Rectangle::new(0, 0, 1920, 1080));
    f.validate();
    assert!(!t.maximize_button.is_visible() && t.restore_button.is_visible());
    click(f, t.restore_button);
    assert_eq!(f.bounds(), Rectangle::new(100, 100, 400, 300));
    f.validate();
    click(f, t.iconify_button);
    assert!(f.prop_bool("iconified"));

    // application can prevent closing
    let asked = Rc::new(Cell::new(0));
    let a = asked.clone();
    window::on_closing(f, move |_| {
        a.set(a.get() + 1);
        a.get() > 1
    });
    window::set_close_operation(f, CloseOperation::Dispose);
    click(f, t.close_button);
    assert!(f.is_visible());
    click(f, t.close_button);
    assert!(!f.is_alive());
    assert_eq!(asked.get(), 2);
}

#[test]
fn right_click_shows_window_menu() {
    struct Host(Rc<Cell<i32>>);
    impl window::WindowHost for Host {
        fn window_shown(&self, _w: Component) {}
        fn window_hidden(&self, _w: Component) {}
        fn show_window_menu(&self, _w: Component, _p: Point) {
            self.0.set(self.0.get() + 1);
        }
    }

    let (f, t) = frame();
    let count = Rc::new(Cell::new(0));
    window::set_window_host(Some(Rc::new(Host(count.clone()))));
    let p = center(t.title_label);
    // Windows shows popup menus when releasing the button, others when pressing it
    for (platform, pressed, released) in [(Platform::Linux, 1, 0), (Platform::Windows, 0, 1)] {
        set_platform_override(Some(platform));
        count.set(0);
        input::mouse_moved(f, p, 0);
        input::mouse_pressed(f, p, Right, 0);
        assert_eq!(count.get(), pressed);
        input::mouse_released(f, p, Right, 0);
        assert_eq!(count.get(), pressed + released);
    }
    window::set_window_host(None);
    window::close(f);
}

#[test]
fn title_pane_moves_and_maximizes_window() {
    let (f, t) = frame();
    let p = center(t.title_label);
    drag(f, p, Point::new(p.x + 30, p.y - 20));
    assert_eq!(f.location(), Point::new(130, 80));
    // double-click
    click_at(f, p);
    click_at(f, p);
    assert!(window::is_maximized(f));
    f.validate();
    // dragging a maximized window restores it
    press(f, Point::new(1000, 10));
    input::mouse_moved(f, Point::new(1000, 60), 0);
    assert!(!window::is_maximized(f));
    assert_eq!(f.bounds(), Rectangle::new(800, 50, 400, 300));
    input::mouse_released(f, Point::new(200, 10), Left, 0);
    // non-resizable windows can not be maximized
    f.set_prop("resizable", false);
    f.validate();
    assert!(!t.maximize_button.is_visible());
    std::thread::sleep(Duration::from_millis(510));
    click_at(f, p);
    click_at(f, p);
    assert!(!window::is_maximized(f));
}

#[test]
fn resize_window_at_border() {
    let (f, _) = frame();
    input::mouse_moved(f, Point::new(398, 150), 0);
    assert_eq!(input::cursor(f), Cursor::ResizeE);
    drag(f, Point::new(398, 150), Point::new(448, 170));
    assert_eq!(f.bounds(), Rectangle::new(100, 100, 450, 300));
    f.validate();
    // top left corner
    drag(f, Point::new(1, 1), Point::new(21, 31));
    assert_eq!(f.bounds(), Rectangle::new(120, 130, 430, 270));
    f.validate();
    // minimum size
    drag(f, Point::new(1, 150), Point::new(400, 150));
    assert_eq!(f.bounds(), Rectangle::new(400, 130, 150, 270));
    // not possible if not resizable
    f.set_prop("resizable", false);
    f.validate();
    drag(f, Point::new(148, 150), Point::new(248, 150));
    assert_eq!(f.width(), 150);
}

#[test]
fn full_window_content() {
    let (f, t) = frame();
    window::root_pane(f).unwrap().put_client_property("FlatLaf.fullWindowContent", Value::Bool(true));
    let content = window::content_pane(f);
    let bar = Component::tool_bar(flatlaf::swing::constants::HORIZONTAL);
    let b = Component::button("Button");
    bar.add(b);
    content.add_to(bar, NORTH);
    let clicked = Rc::new(Cell::new(0));
    let c = clicked.clone();
    b.on_action(move |_| c.set(c.get() + 1));
    f.validate();
    // below border of root pane
    assert_eq!(bar.location_in_root().y, 1);
    click(f, b);
    assert_eq!(clicked.get(), 1);
    // empty area of the tool bar moves the window
    let x = b.location_in_root().x + b.width() + 50;
    drag(f, Point::new(x, 12), Point::new(x + 10, 22));
    assert_eq!(f.location(), Point::new(110, 110));
    // title pane buttons are above the content
    click(f, t.maximize_button);
    assert!(window::is_maximized(f));
}

#[test]
fn focus_traversal_mnemonics_and_default_button() {
    let (f, _) = frame();
    let p = Component::panel(FlowLayout::new(FlowAlign::Center, 5, 5));
    let log = Rc::new(RefCell::new(Vec::new()));
    let text = Component::text_field("", 10);
    let label = Component::label("Name");
    label.set_mnemonic('N');
    label.set_label_for(Some(text));
    p.add(label);
    p.add(text);
    let mut v = Vec::new();
    for s in ["One", "Two", "OK"] {
        let b = Component::button(s);
        let l = log.clone();
        b.on_action(move |_| l.borrow_mut().push(s));
        b.set_mnemonic(s.chars().next().unwrap());
        p.add(b);
        v.push(b);
    }
    window::content_pane(f).add_to(p, CENTER);
    button::set_default_button(window::root_pane(f).unwrap(), Some(v[2]));
    f.validate();

    assert!(key(f, "TAB"));
    assert_eq!(focus::focus_owner(), Some(text));
    key(f, "TAB");
    assert_eq!(focus::focus_owner(), Some(v[0]));
    key(f, "shift TAB");
    key(f, "shift TAB");
    assert_eq!(focus::focus_owner(), Some(v[2]));
    key(f, "alt N");
    assert_eq!(focus::focus_owner(), Some(text));
    key(f, "alt T");
    assert_eq!(*log.borrow(), ["Two"]);
    // on Linux, Enter presses the focused button
    focus::request_focus(text);
    assert!(key(f, "ENTER"));
    assert_eq!(*log.borrow(), ["Two", "OK"]);
    focus::request_focus(v[0]);
    key(f, "SPACE");
    assert_eq!(*log.borrow(), ["Two", "OK", "One"]);
}

#[test]
fn window_events_and_menus() {
    let (f, _) = frame();
    let mb = Component::new(Kind::MenuBar);
    let m = Component::menu("File");
    m.set_mnemonic('F');
    let i = Component::menu_item("Open");
    i.set_accelerator("ctrl O");
    let count = Rc::new(Cell::new(0));
    let c = count.clone();
    i.on_action(move |_| c.set(c.get() + 1));
    m.add(i);
    mb.add(m);
    window::set_menu_bar(f, Some(mb));
    f.validate();
    assert!(key(f, "ctrl O"));
    assert_eq!(count.get(), 1);
    // menu bar is embedded into title pane
    click(f, m);
    assert!(m.popup_menu().is_popup_visible());
    click(f, i);
    assert_eq!(count.get(), 2);
    assert!(!m.popup_menu().is_popup_visible());
    key(f, "alt F");
    assert!(m.popup_menu().is_popup_visible());
    // click outside closes menu
    click_at(f, Point::new(200, 200));
    assert!(!m.popup_menu().is_popup_visible());
}

#[test]
fn option_dialog() {
    let (f, _) = frame();
    let result = Rc::new(Cell::new(None));
    let r = result.clone();
    let pane = Component::option_pane("Continue?", option_pane::QUESTION_MESSAGE, option_pane::YES_NO_CANCEL_OPTION);
    let d = option_pane::show_dialog(pane, Some(f), "Question", move |_, v| r.set(Some(v)));
    window::set_active(Some(d));
    assert!(d.is_visible() && !d.prop_bool("resizable"));
    // centered above frame
    assert_eq!(d.x() + d.width() / 2, 300);
    // owner is blocked
    assert_eq!(window::modal_blocker(f), Some(d));
    assert_eq!(window::modal_blocker(d), None);
    let t = root_pane::title_pane(window::root_pane(f).unwrap()).unwrap();
    click(f, t.maximize_button);
    assert!(!window::is_maximized(f));
    // Enter presses the first button, which is the default button
    assert_eq!(focus::focus_owner().map(|b| b.text()).as_deref(), Some("Yes"));
    key(d, "ENTER");
    assert_eq!(result.get(), Some(option_pane::YES_OPTION));
    assert!(!d.is_alive());
    assert_eq!(window::modal_blocker(f), None);

    // Escape and close button
    for escape in [true, false] {
        let r = result.clone();
        let d = option_pane::show_confirm_dialog(Some(f), "Continue?", None, option_pane::YES_NO_OPTION, option_pane::WARNING_MESSAGE, move |v| r.set(Some(v)));
        window::set_active(Some(d));
        result.set(None);
        if escape {
            key(d, "ESCAPE");
        } else {
            let t = root_pane::title_pane(window::root_pane(d).unwrap()).unwrap();
            click(d, t.close_button);
        }
        assert_eq!(result.get(), Some(option_pane::CLOSED_OPTION), "{escape}");
        assert!(!d.is_alive());
    }
}

#[test]
fn input_dialog() {
    let (f, _) = frame();
    let result = Rc::new(RefCell::new(None));
    let r = result.clone();
    let d = option_pane::show_input_dialog(Some(f), "Name", None, option_pane::QUESTION_MESSAGE, None, Value::str("abc"), move |v| *r.borrow_mut() = v);
    window::set_active(Some(d));
    let text = focus::focus_owner().unwrap();
    assert_eq!(text.kind(), Kind::TextField);
    // initial value is selected
    input::key_event(d, &KeyEvent { kind: KeyEventKind::Typed, key: String::new(), ch: Some('x'), modifiers: 0, consumed: false });
    key(d, "ENTER");
    assert_eq!(result.borrow().as_ref().and_then(|v| v.as_str().map(str::to_string)).as_deref(), Some("x"));
    assert!(!d.is_alive());
}

fn desktop() -> (Component, Component, Vec<Component>) {
    let (f, _) = frame();
    f.set_size(800, 600);
    let d = Component::desktop_pane();
    window::content_pane(f).add_to(d, CENTER);
    let v = (0..3)
        .map(|n| {
            let i = Component::internal_frame(&format!("Frame {n}"), true, true, true, true);
            window::content_pane(i).add_to(Component::text_field("", 5), NORTH);
            i.set_bounds_xywh(20 + 100 * n, 20 + 100 * n, 300, 200);
            d.add(i);
            i.set_visible(true);
            i
        })
        .collect();
    f.validate();
    (f, d, v)
}

#[test]
fn internal_frame_selection() {
    let (f, d, v) = desktop();
    assert_eq!(frames::selected_frame(d), Some(v[2]));
    assert_eq!(d.child(0), Some(v[2]));
    // click selects frame and moves it to front
    let text = window::content_pane(v[0]).child(0).unwrap();
    click(f, text);
    assert_eq!(frames::selected_frame(d), Some(v[0]));
    assert_eq!(d.child(0), Some(v[0]));
    assert_eq!(focus::focus_owner(), Some(text));
    assert!(!v[2].prop_bool("selected"));
    assert_eq!(frames::select_next_frame(d, true), Some(v[1]));
    assert_eq!(frames::select_next_frame(d, false), Some(v[0]));
    assert_eq!(focus::focus_owner(), Some(text));
    // focus stays in frame
    key(f, "TAB");
    assert!(v[0].is_ancestor_of(focus::focus_owner().unwrap()));
    // keyboard
    key(f, "ctrl TAB");
    assert_eq!(frames::selected_frame(d), Some(v[1]));
    key(f, "ctrl F4");
    assert!(!v[1].is_alive());
    assert_eq!(frames::all_frames(d), vec![v[0], v[2]]);
    assert!(frames::selected_frame(d).is_some());
}

#[test]
fn internal_frame_move_resize_and_maximize() {
    let (f, d, v) = desktop();
    let i = v[2];
    let t = internal_frame::title_pane(i).unwrap();
    let p = center(t.title_label);
    drag(f, p, Point::new(p.x - 30, p.y + 10));
    assert_eq!(i.location(), Point::new(190, 230));
    f.validate();
    // resize at right border
    let l = i.location_in_root();
    drag(f, Point::new(l.x + 298, l.y + 100), Point::new(l.x + 318, l.y + 100));
    assert_eq!(i.bounds(), Rectangle::new(190, 230, 320, 200));
    f.validate();
    click(f, t.max_button);
    assert!(i.prop_bool("maximum"));
    assert_eq!(i.bounds(), d.local_bounds());
    f.validate();
    // maximized frames can not be moved, but follow the size of the desktop
    let p = center(t.title_label);
    drag(f, p, Point::new(p.x - 30, p.y + 10));
    assert_eq!(i.location(), Point::new(0, 0));
    f.set_size(900, 700);
    f.validate();
    assert_eq!(i.bounds(), d.local_bounds());
    // double-click restores
    std::thread::sleep(Duration::from_millis(510));
    let p = center(t.title_label);
    click_at(f, p);
    click_at(f, p);
    assert_eq!(i.bounds(), Rectangle::new(190, 230, 320, 200));
}

#[test]
fn internal_frame_iconify() {
    let (f, d, v) = desktop();
    let t = internal_frame::title_pane(v[2]).unwrap();
    click(f, t.icon_button);
    timer::run_due(Instant::now());
    f.validate();
    let icon = frames::desktop_icon(v[2]);
    assert_eq!(icon.parent(), Some(d));
    assert_eq!(v[2].parent(), None);
    assert_eq!(icon.bounds(), Rectangle::new(0, d.height() - 64, 64, 64));
    // icon shows preview of frame
    let preview = icon.child(1).unwrap().icon().unwrap();
    assert_eq!((preview.icon_width(), preview.icon_height()), (56, 37));
    // next frame is selected
    assert_eq!(frames::selected_frame(d), Some(v[0]));
    // close button is visible if mouse is over icon
    let close = icon.child(0).unwrap();
    assert!(!close.is_visible());
    input::mouse_moved(f, center(icon), 0);
    assert!(close.is_visible());
    input::mouse_moved(f, center(close), 0);
    assert!(close.is_visible());
    input::mouse_moved(f, Point::new(400, 300), 0);
    assert!(!close.is_visible());
    // click restores
    click(f, icon);
    assert_eq!(v[2].parent(), Some(d));
    assert_eq!(icon.parent(), None);
    assert_eq!(v[2].bounds(), Rectangle::new(220, 220, 300, 200));
    assert_eq!(frames::selected_frame(d), Some(v[2]));

    // close iconified frame
    frames::set_icon(v[2], true);
    f.validate();
    input::mouse_moved(f, center(icon), 0);
    click(f, close);
    assert!(!v[2].is_alive() && !icon.is_alive());
}

#[test]
fn look_and_feel_switch_keeps_windows() {
    let (f, d, v) = desktop();
    frames::set_icon(v[0], true);
    timer::run_due(Instant::now());
    flatlaf::laf::themes::FlatDarkLaf::new().setup();
    f.update_component_tree_ui();
    f.validate();
    timer::run_due(Instant::now());
    let t = root_pane::title_pane(window::root_pane(f).unwrap()).unwrap();
    assert_eq!(t.background(), flatlaf::ui_manager::get_color("Panel.background"));
    assert!(internal_frame::title_pane(v[1]).is_some());
    assert_eq!(frames::all_frames(d).len(), 3);
    click(f, t.maximize_button);
    assert!(window::is_maximized(f));
}

#[test]
fn open_menu_after_dialog() {
    let (f, _) = frame();
    let mb = Component::menu_bar();
    let m = Component::menu("File");
    let i = Component::menu_item("Open");
    let n = Rc::new(Cell::new(0));
    let (n2, dialog) = (n.clone(), Rc::new(Cell::new(None)));
    let d2 = dialog.clone();
    i.on_action(move |_| {
        n2.set(n2.get() + 1);
        let d = window::dialog(Some(f), "Dialog", true);
        d.set_bounds_xywh(100, 100, 200, 200);
        window::show(d);
        d2.set(Some(d));
    });
    m.add(i);
    mb.add(m);
    window::set_menu_bar(f, Some(mb));
    f.validate();
    for k in 1..3 {
        window::set_active(Some(f));
        click(f, m);
        assert!(m.popup_menu().is_showing(), "{k}");
        click_at(f, popup::to_window(i, Point::new(10, 5)));
        assert_eq!(n.get(), k);
        let d = dialog.take().unwrap();
        window::set_active(Some(d));
        window::close(d);
        d.dispose();
    }
}

#[test]
fn context_menu_key() {
    let (f, _) = frame();
    let content = window::content_pane(f);
    let b = Component::button("b");
    content.add(b);
    f.validate();
    b.request_focus();
    assert!(!key(f, "shift F10"));
    // popup menu of an ancestor is used, too
    let m = Component::new(Kind::PopupMenu);
    m.add(Component::menu_item("item"));
    content.set_component_popup_menu(Some(m));
    for k in ["shift F10", "CONTEXT_MENU"] {
        assert!(key(f, k), "{k}");
        assert!(m.is_popup_visible());
        assert_eq!(m.invoker(), Some(b));
        m.hide_popup();
    }
    content.set_component_popup_menu(None);
    window::close(f);
}

#[test]
fn root_pane_actions() {
    let (f, _) = frame();
    let r = window::root_pane(f).unwrap();
    let b = Component::button("b");
    window::content_pane(f).add(b);
    let n = Rc::new(Cell::new(0));
    b.on_action({
        let n = n.clone();
        move |_| n.set(n.get() + 1)
    });
    assert!(r.perform_action("press"));
    assert_eq!(n.get(), 0);
    flatlaf::swing::button::set_default_button(r, Some(b));
    assert!(r.perform_action("press") && r.perform_action("release"));
    assert_eq!(n.get(), 1);
    window::close(f);
}
