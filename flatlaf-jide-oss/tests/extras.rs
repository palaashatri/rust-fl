//! Tests for popups, icons, spinners, renderers, tab editing and split button groups.

mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::*;
use flatlaf::graphics::Image;
use flatlaf::icons::{FlatIcon, Icon};
use flatlaf::swing::input;
use flatlaf::swing::layout::{BorderLayout, FlowAlign, FlowLayout};
use flatlaf::swing::menu::PopupMenuEvent;
use flatlaf::swing::spinner::{self, DateTime, NumberModel};
use flatlaf::swing::text::Formatter;
use flatlaf::ui::event::MouseButton;
use flatlaf::ui::focus;
use flatlaf::{Color, Component, Font, Insets, Point};
use flatlaf_jide_oss::icons::*;
use flatlaf_jide_oss::spinner::{install_mouse_wheel_support, uninstall_mouse_wheel_support, PointField, PointFormatter};
use flatlaf_jide_oss::*;

fn pixels(i: &Image) -> Vec<u32> {
    i.to_argb()
}

#[test]
fn image_filters() {
    // compared with JIDE
    let i = Image::from_argb(4, 1, &[0xff000000, 0xff6496c8, 0xffffffff, 0xff808080]).unwrap();
    assert_eq!(pixels(&brighter_image(&i, 30)), [0xff4c4c4c, 0xff92b5d8, 0xffffffff, 0xffa6a6a6]);
    assert_eq!(pixels(&brighter_image(&i, 50))[..3], [0xff7f7f7f, 0xffb1cae3, 0xffffffff]);
    assert_eq!(pixels(&darker_image(&i, 50))[..2], [0xff000000, 0xff324b64]);
    assert_eq!(pixels(&mask_image(&i, Color::WHITE, Color::rgb(0, 255, 0)))[1..3], [0xff6496c8, 0xff00ff00]);
    assert_eq!(pixels(&negative_image(&i))[..2], [0xffffffff, 0xff6496c8]);
    assert_eq!(pixels(&tinted_image(&i, Color::rgb(100, 50, 200), Insets::default()))[..2], [0xff000000, 0xffc8e1ff]);
    assert_eq!(pixels(&tinted_image(&i, Color::WHITE, Insets::new(0, 1, 0, 2))), [0xff000000, 0xffffffff, 0xffffffff, 0xff808080]);
    assert_eq!(pixels(&gray_image(&i))[..3], [0xff808080, 0xff979797, 0xffaaaaaa]);
}

fn icon(w: i32, h: i32, color: Color) -> Rc<dyn Icon> {
    Rc::new(FlatIcon::new("test", w, h, Some(color), move |_, g| g.fill_rect(0, 0, w, h)))
}

#[test]
fn icon_functions() {
    setup();
    let (big, small) = (icon(16, 16, Color::BLUE), icon(8, 4, Color::RED));
    let size = |i: &Rc<dyn Icon>| (i.icon_width(), i.icon_height());
    let image = |i: &Rc<dyn Icon>| icon_to_image(None, &**i).unwrap();
    assert_eq!(size(&combined_icon(big.clone(), small.clone(), true, 3)), (27, 16));
    assert_eq!(size(&combined_icon(big.clone(), small.clone(), false, 3)), (16, 23));
    let rotated = rotated_icon(small.clone(), 90.0);
    assert_eq!(size(&rotated), (4, 8));
    assert_pixel(&image(&rotated), 3, 7, 0xff0000);
    assert_eq!(size(&scaled_icon(big.clone(), 8, 4)), (8, 4));

    // location, and a pixel that is only red for this location
    for (location, x, y) in [(0, 8, 8), (1, 8, 0), (2, 15, 0), (3, 15, 8), (4, 15, 15), (5, 8, 15), (6, 0, 15), (7, 0, 8), (8, 0, 0)] {
        let i = image(&overlay_icons(big.clone(), small.clone(), location, Insets::default()));
        assert_pixel(&i, x, y, 0xff0000);
        assert_eq!(pixels(&i).iter().filter(|p| **p == 0xffff0000).count(), 32, "{location}");
    }
    let part = icon_part(overlay_icons(big.clone(), small.clone(), 4, Insets::default()), 8, 12, 4, 4);
    assert_pixel(&image(&part), 0, 0, 0xff0000);
    let gray = image(&filtered_icon(small.clone(), gray_image));
    assert_pixel(&gray, 2, 2, 0x8c8c8c);

    let mut m = IconSetManager::new();
    m.add("blue", &[32, 16], |name, size| (name == "open").then(|| icon(size, size, Color::BLUE)));
    m.add("red", &[16], |_, size| Some(icon(size, size, Color::RED)));
    assert_eq!(m.active_set(), Some("blue"));
    assert_eq!(size(&m.icon("open", 24).unwrap()), (24, 24));
    assert!(m.icon("missing", 16).is_none());
    m.set_active_set("red");
    m.set_active_set("other");
    assert_pixel(&image(&m.icon("missing", 48).unwrap()), 47, 47, 0xff0000);
    m.remove("red");
    assert!(m.active_set().is_none());

    let c = Component::label("");
    c.set_opaque(true);
    c.set_background(Some(Color::RED));
    c.set_size(200, 100);
    let t = thumbnail(c, 50, 50).unwrap();
    assert_eq!((t.width(), t.height()), (50, 25));
    assert_pixel(&t, 25, 12, 0xff0000);
    let _ = expand_icon(true);
}

#[test]
fn point_spinner() {
    setup();
    let f = PointFormatter;
    let parse = |s: &str| f.string_to_value(s).and_then(|v| v.as_object::<Point>().copied());
    assert_eq!(parse("1,2"), Some(Point::new(1, 2)));
    assert_eq!(parse("( 5 ,-6)"), Some(Point::new(5, -6)));
    assert_eq!((parse("1"), parse("a,b"), parse("1,2,3")), (None, None, None));

    let s = PointSpinner::new(Point::new(3, -4));
    let w = show(s.component(), 150, 30);
    let e = spinner::editor_text_field(s.component()).unwrap();
    assert_eq!(e.text(), "(3, -4)");
    e.request_focus();
    e.select(1, 1);
    key(w, "UP");
    assert_eq!((s.point(), e.selected_text().as_deref()), (Point::new(4, -4), Some("4")));
    e.select(5, 5);
    key(w, "DOWN");
    assert_eq!((s.point(), e.selected_text().as_deref()), (Point::new(4, -5), Some("-5")));
    assert_eq!(s.model().field(), PointField::Y);
    s.set_point(Point::new(10, 20));
    assert_eq!(e.text(), "(10, 20)");
    e.select_all();
    type_text(w, "7,8");
    key(w, "ENTER");
    assert_eq!((s.point(), e.text().as_str()), (Point::new(7, 8), "(7, 8)"));
}

#[test]
fn date_spinner() {
    setup();
    let d = DateTime { year: 2024, month: 1, day: 31, hour: 9, minute: 5, second: 0 };
    let s = DateSpinner::new("yyyy/MM/dd HH:mm", d);
    let w = show(s.component(), 200, 30);
    let editor = || spinner::editor_text_field(s.component()).unwrap();
    let e = editor();
    assert_eq!(e.text(), "2024/01/31 09:05");
    e.request_focus();
    e.select(0, 0);
    key(w, "UP");
    assert_eq!((s.date().year, e.selected_text().as_deref()), (2025, Some("2025")));
    // typing replaces characters, skips separators and sets the value
    let n = Rc::new(Cell::new(0));
    let m = n.clone();
    s.on_change(move |_| m.set(m.get() + 1));
    e.select(3, 3);
    type_text(w, "3");
    assert_eq!((e.text().as_str(), s.date().year, e.caret_position()), ("2023/01/31 09:05", 2023, 4));
    assert!(n.get() > 0);
    // there is no November 31
    type_text(w, "1");
    assert_eq!(e.text(), "2023/01/31 09:05");
    s.set_date(DateTime { day: 5, ..d });
    e.select(5, 5);
    type_text(w, "12");
    assert_eq!((e.text().as_str(), s.date().month), ("2024/12/05 09:05", 12));
    // invalid
    e.select(11, 11);
    type_text(w, "3");
    assert_eq!(e.text(), "2024/12/05 09:05");
    key(w, "BACK_SPACE");
    assert_eq!(e.text(), "2024/12/05 09:05");

    s.set_range(None, Some(DateTime { year: 2024, month: 12, day: 6, hour: 0, minute: 0, second: 0 }));
    assert!(s.spinner_model().next_value().is_none());
    s.set_range(None, None);
    s.set_overwrite_mode(false);
    s.set_allows_invalid(true);
    s.set_commits_on_valid_edit(false);
    s.set_format("d.M.yyyy");
    let e = editor();
    assert_eq!(e.text(), "5.12.2024");
    e.request_focus();
    e.select(0, 0);
    type_text(w, "1");
    assert_eq!((e.text().as_str(), s.date().day), ("15.12.2024", 5));
    key(w, "ENTER");
    assert_eq!(s.date().day, 15);
    s.set_lenient(true);
    assert!(s.is_lenient() && !s.is_overwrite_mode() && s.is_allows_invalid() && !s.is_commits_on_valid_edit());
}

#[test]
fn spinner_wheel() {
    setup();
    let s = Component::spinner(Rc::new(NumberModel::int(5, Some(0), Some(10), 1)));
    let w = show(s, 100, 30);
    install_mouse_wheel_support(s);
    install_mouse_wheel_support(s);
    let rotate = |d: f64| {
        input::mouse_wheel(w, Point::new(10, 10), 0.0, d, false, 0);
        s.spinner_value().as_int().unwrap()
    };
    assert_eq!([rotate(-1.0), rotate(1.0), rotate(1.0), rotate(-3.0)], [6, 5, 4, 5]);
    uninstall_mouse_wheel_support(s);
    assert_eq!(rotate(1.0), 5);
}

#[test]
fn styled_renderers() {
    setup();
    let l = Component::list(["alpha", "beta", "gamma"]);
    l.set_list_renderer(Some(styled_list_renderer(|label, _, v, st| {
        if v.as_str() == Some("beta") {
            label.set_text("beta {0}");
            label.add_style_range(StyleRange::new(0, 4).font_style(Font::BOLD));
        }
        if !st.selected {
            label.add_style_range(StyleRange::new(0, 1).color(Color::RED));
        }
    })));
    l.set_selected_index(Some(2));
    let t = Component::tree(Rc::new(flatlaf::swing::tree::DefaultTreeModel::sample()));
    t.set_tree_renderer(Some(styled_tree_renderer(|label, _, _, st| {
        if !st.leaf {
            label.add_style_range(StyleRange::new(0, 100).style(StyleRange::UNDERLINED).color(Color::BLUE));
        }
    })));
    t.set_selected_rows(1, 1);
    let p = Component::panel(BorderLayout::new(5, 5));
    p.add_to(l, "West");
    p.add_to(t, "Center");
    let w = show(p, 220, 100);
    let i = shot(w, "jide-styled-renderers");
    let count = |c: u32| pixels(&i).iter().filter(|p| **p == c).count();
    assert!(count(0xffff0000) > 0);
    assert!(count(0xff0000ff) > 0);
}

#[test]
fn tab_editing() {
    setup();
    let t = JideTabbedPane::new();
    for s in ["One", "Two", "Three"] {
        t.add_tab(s, Component::label(s));
    }
    let events = Rc::new(RefCell::new(Vec::new()));
    let ev = events.clone();
    t.add_tab_editing_listener(move |_, i, e| ev.borrow_mut().push((i, e)));
    t.set_tab_editing_start_validator(|_, i| i != 1);
    let alerts = Rc::new(Cell::new(0));
    let a = alerts.clone();
    t.set_tab_title_validator(move |_, _, s| {
        a.set(a.get() + s.is_empty() as i32);
        !s.is_empty()
    });
    let w = show(t.component(), 300, 100);
    t.edit_tab(1);
    assert!(!t.is_tab_editing());
    t.edit_tab(0);
    key(w, "DELETE");
    key(w, "ENTER");
    wait(2);
    assert!(t.is_tab_editing() && alerts.get() == 1);
    type_text(w, "New");
    key(w, "ENTER");
    wait(2);
    assert_eq!((t.is_tab_editing(), t.tab_title_at(0).as_deref()), (false, Some("New")));
    t.edit_tab(2);
    key(w, "DELETE");
    t.stop_tab_editing(true);
    assert_eq!(t.tab_title_at(2).as_deref(), Some("Three"));
    t.edit_tab(2);
    type_text(w, "x");
    key(w, "ESCAPE");
    wait(2);
    assert_eq!(t.tab_title_at(2).as_deref(), Some("Three"));
    use TabEditingEvent::*;
    assert_eq!(*events.borrow(), [(0, Started), (0, Stopped), (2, Started), (2, Canceled), (2, Started), (2, Canceled)]);
}

#[test]
fn split_button_group() {
    setup();
    let (a, b) = (JideSplitButton::toggle("a"), JideSplitButton::toggle("b"));
    let c = Component::toggle_button("c");
    a.set_button_selected(true);
    b.set_button_selected(true);
    let g = SplitButtonGroup::new();
    g.add(&a);
    g.add(&b);
    g.add_toggle_button(c);
    let state = || (a.is_button_selected(), b.is_button_selected(), c.is_selected());
    assert_eq!(state(), (true, false, false));
    b.click();
    assert_eq!(state(), (false, true, false));
    // does not deselect
    b.click();
    assert_eq!(state(), (false, true, false));
    c.do_click();
    assert_eq!(state(), (false, false, true));
    c.do_click();
    assert_eq!((state(), g.selection()), ((false, false, true), Some(c)));
    g.clear_selection();
    assert_eq!((state(), g.selection()), ((false, false, false), None));
    g.remove(c);
    a.click();
    c.do_click();
    assert_eq!(state(), (true, false, true));
}

#[test]
fn jide_popup() {
    setup();
    let (owner, other) = (Component::button("owner"), Component::button("other"));
    let p = Component::panel(FlowLayout::new(FlowAlign::Leading, 10, 10));
    p.add(owner);
    p.add(other);
    let w = show(p, 400, 300);
    owner.request_focus();

    let popup = JidePopup::new();
    let field = Component::text_field("text", 10);
    popup.content_pane().add(field);
    popup.set_movable(true);
    popup.set_resizable(true);
    popup.set_default_focus_component(Some(field));
    let events = Rc::new(RefCell::new(Vec::new()));
    let ev = events.clone();
    popup.add_popup_menu_listener(move |_, e| ev.borrow_mut().push(e));
    popup.show_popup(owner);
    let b = popup.popup_bounds().unwrap();
    assert_eq!((b.x, b.y), (owner.x(), owner.y() + owner.height()));
    assert_eq!(focus::focus_owner(), Some(field));
    shot(w, "jide-popup");
    // clicks in the popup, on the owner and on excluded components
    click_at(w, flatlaf::ui::popup::to_window(field, Point::new(5, 5)));
    assert!(popup.is_popup_visible());
    popup.add_excluded_component(other);
    click_at(w, center(other));
    click_at(w, center(owner));
    assert!(popup.is_popup_visible());

    // move
    let grip = Point::new(b.x + 20, b.y + 4);
    drag(w, grip, Point::new(grip.x + 100, grip.y + 80));
    assert_eq!(popup.popup_bounds().unwrap().x, b.x + 100);
    assert!(popup.is_detached());
    // resize
    let r = popup.popup_bounds().unwrap();
    let corner = Point::new(r.right() - 2, r.bottom() - 2);
    drag(w, corner, Point::new(corner.x + 30, corner.y + 20));
    let r2 = popup.popup_bounds().unwrap();
    assert_eq!((r2.x, r2.y, r2.width, r2.height), (r.x, r.y, r.width + 30, r.height + 20));
    // back to the owner
    let grip = Point::new(r2.x + 20, r2.y + 4);
    drag(w, grip, Point::new(b.x + 25, b.y + 7));
    let r3 = popup.popup_bounds().unwrap();
    assert_eq!((r3.x, r3.y, popup.is_detached()), (b.x, b.y, false));

    field.request_focus();
    key(w, "ESCAPE");
    assert!(!popup.is_popup_visible());
    use PopupMenuEvent::*;
    assert_eq!(*events.borrow(), [WillBecomeVisible, Canceled, WillBecomeInvisible]);

    // the size is kept
    popup.show_popup(owner);
    assert_eq!(popup.popup_bounds().unwrap().width, r2.width);
    popup.remove_excluded_component(other);
    click_at(w, center(other));
    assert!(!popup.is_popup_visible());

    // the owner is moved
    popup.set_move_operation(MoveOperation::Move);
    popup.show_popup(owner);
    owner.set_bounds_xywh(owner.x() + 30, owner.y() + 10, owner.width(), owner.height());
    wait(60);
    let r = popup.popup_bounds().unwrap();
    assert_eq!((r.x, r.y), (b.x + 30, b.y + 10));
    popup.set_move_operation(MoveOperation::Hide);
    owner.set_bounds_xywh(owner.x() + 30, owner.y(), owner.width(), owner.height());
    wait(60);
    assert!(!popup.is_popup_visible());

    // timeout; not while the mouse is over the popup
    popup.set_transient(false);
    popup.set_timeout(30);
    popup.show_popup_in(p, flatlaf::ui::flat_ui_utils::SOUTH);
    let r = popup.popup_bounds().unwrap();
    assert_eq!(r.bottom(), p.height());
    input::mouse_moved(w, Point::new(r.x + 20, r.y + 20), 0);
    wait(60);
    assert!(popup.is_popup_visible());
    input::mouse_moved(w, Point::new(1, 1), 0);
    input::mouse_pressed(w, Point::new(1, 1), MouseButton::Left, 0);
    input::mouse_released(w, Point::new(1, 1), MouseButton::Left, 0);
    assert!(popup.is_popup_visible());
    wait(60);
    assert!(!popup.is_popup_visible());
}

#[test]
fn tab_options() {
    setup();
    let t = JideTabbedPane::new();
    for s in ["a", "bb", "ccc", "dddd"] {
        t.add_tab(s, Component::label(s));
    }
    show(t.component(), 500, 100);
    let width = |i| t.tab_bounds(i).unwrap().width;
    let old = width(1);
    t.set_title_converter(Some(Rc::new(|s| s.repeat(4))));
    t.component().validate();
    assert_eq!((t.display_title_at(1).as_deref(), t.tab_title_at(1).as_deref()), (Some("bbbbbbbb"), Some("bb")));
    assert!(width(1) > old, "{old}");
    t.set_title_converter(None);
    t.component().validate();
    assert_eq!(width(1), old);

    t.set_tab_icon_at(1, Some(icon(16, 16, Color::BLUE)));
    t.component().validate();
    assert!(width(1) >= old + 16);
    t.set_show_icons_on_tab(false);
    t.component().validate();
    assert_eq!(width(1), old);

    let first = width(0);
    t.set_selected_tab_font(Some(t.font_or_default().derive_size(30.0)));
    t.component().validate();
    assert!(width(0) > first && width(1) == old);

    // same as in Java
    t.move_selected_tab_to(2);
    let titles = |t: &JideTabbedPane| (0..4).filter_map(|i| t.tab_title_at(i)).collect::<Vec<_>>().join(",");
    assert_eq!((titles(&t).as_str(), t.selected_tab()), ("bb,ccc,a,dddd", Some(2)));
    t.move_selected_tab_to(9);
    t.move_selected_tab_to(0);
    assert_eq!((titles(&t).as_str(), t.selected_tab()), ("a,bb,ccc,dddd", Some(0)));

    let r = t.tab_bounds(3).unwrap();
    let press = |t: &JideTabbedPane| {
        let (w, o) = (t.window().unwrap(), t.location_in_root());
        let p = Point::new(o.x + r.x + 5, o.y + r.y + 5);
        input::mouse_moved(w, p, 0);
        input::mouse_pressed(w, p, MouseButton::Right, 0);
        input::mouse_released(w, p, MouseButton::Right, 0);
    };
    press(&t);
    assert_eq!(t.selected_tab(), Some(0));
    t.set_right_click_select(true);
    press(&t);
    assert_eq!(t.selected_tab(), Some(3));
}
