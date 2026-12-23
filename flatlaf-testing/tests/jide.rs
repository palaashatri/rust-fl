//! Behavior of the JIDE components.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::swing::layout::{FlowAlign, FlowLayout};
use flatlaf::swing::{input, window};
use flatlaf::ui::event::{KeyEvent, KeyEventKind, MouseButton, MouseButton::Left};
use flatlaf::ui::{focus, timer};
use flatlaf::util::geom::{Point, Rectangle};
use flatlaf::{ui_manager, Component, Dimension};
use flatlaf_jide_oss::*;

fn setup() {
    flatlaf_jide_oss::install();
    FlatLightLaf::setup();
}
fn click_with(w: Component, p: Point, b: MouseButton) {
    input::mouse_moved(w, p, 0);
    input::mouse_pressed(w, p, b, 0);
    input::mouse_released(w, p, b, 0);
}
fn click_at(w: Component, p: Point) {
    click_with(w, p, Left);
}
fn key(w: Component, k: &str) {
    let ks = KeyStroke::parse(k).unwrap();
    for kind in [KeyEventKind::Pressed, KeyEventKind::Released] {
        input::key_event(w, &KeyEvent { kind, key: ks.key.clone(), ch: None, modifiers: ks.modifiers, consumed: false });
    }
}
fn show(c: Component) -> Component {
    let f = window::frame("Test");
    let p = window::content_pane(f);
    p.set_layout(Some(FlowLayout::new(FlowAlign::Left, 5, 5)));
    p.add(c);
    f.set_size(600, 500);
    window::show(f);
    window::set_active(Some(f));
    f.validate();
    f
}
/// Location in the window of a point relative to a component.
fn at(c: Component, x: i32, y: i32) -> Point {
    let p = c.location_in_root();
    Point::new(p.x + x, p.y + y)
}
fn center(r: Rectangle) -> (i32, i32) {
    (r.x + r.width / 2, r.y + r.height / 2)
}

fn pane(count: usize, width: i32) -> (JideTabbedPane, Component) {
    let t = JideTabbedPane::new();
    for i in 0..count {
        t.add_tab(&format!("Tab {}", i + 1), Component::label(&format!("content {}", i + 1)));
    }
    t.set_preferred_size(Some(Dimension::new(width, 120)));
    let w = show(t.component());
    (t, w)
}
/// Location in the window of a point in a tab, relative to the center of the tab.
fn in_tab(t: &JideTabbedPane, index: usize, dx: i32) -> Point {
    let (x, y) = center(t.tab_bounds(index).unwrap());
    at(t.component(), x + dx, y)
}
/// Location of the close button of a tab.
fn close_button(t: &JideTabbedPane, index: usize) -> Point {
    let r = t.tab_bounds(index).unwrap();
    at(t.component(), r.right() - 16, r.y + r.height / 2)
}

#[test]
fn delegates_are_created_from_ui_defaults() {
    setup();
    let (b, t) = (JideButton::new("a"), JideTabbedPane::new());
    assert!(b.ui().unwrap().type_name().ends_with("FlatJideButtonUI"));
    assert!(t.ui().unwrap().type_name().ends_with("FlatJideTabbedPaneUI"));
    let light = t.background();
    FlatDarkLaf::setup();
    for c in [b.component(), t.component()] {
        c.update_component_tree_ui();
    }
    assert!(t.ui().unwrap().type_name().ends_with("FlatJideTabbedPaneUI"));
    assert_ne!(t.background(), light);
    assert_eq!(b.background(), ui_manager::get_color("JideButton.background"));
}

#[test]
fn tabs_are_selected_with_mouse_and_keyboard() {
    setup();
    let (t, w) = pane(4, 400);
    t.set_tab_enabled_at(2, false);
    w.validate();
    assert_eq!(t.tab_at(center(t.tab_bounds(1).unwrap()).0, 10), Some(1));
    click_at(w, in_tab(&t, 1, 0));
    assert_eq!(t.selected_tab(), Some(1));
    assert!(t.tab_component(1).unwrap().is_visible());
    assert!(!t.tab_component(0).unwrap().is_visible());
    // disabled tab
    click_at(w, in_tab(&t, 2, 0));
    assert_eq!(t.selected_tab(), Some(1));
    t.request_focus();
    key(w, "RIGHT");
    assert_eq!(t.selected_tab(), Some(3));
    key(w, "LEFT");
    assert_eq!(t.selected_tab(), Some(1));
}

#[test]
fn tabs_are_closed() {
    setup();
    let (t, w) = pane(5, 500);
    t.set_show_close_button(true);
    t.set_show_close_button_on_tab(true);
    t.set_tab_closable_at(1, false);
    w.validate();
    click_at(w, close_button(&t, 0));
    assert_eq!(t.tab_count(), 4);
    assert_eq!(t.index_of_tab_title("Tab 1"), None);
    // now the first tab is the one that can not be closed
    click_at(w, close_button(&t, 0));
    assert_eq!(t.tab_count(), 4);

    // middle mouse button
    click_with(w, in_tab(&t, 1, -10), MouseButton::Middle);
    assert_eq!(t.tab_count(), 4);
    t.set_close_tab_on_middle_button(true);
    click_with(w, in_tab(&t, 1, -10), MouseButton::Middle);
    assert_eq!(t.tab_count(), 3);
    assert_eq!(t.index_of_tab_title("Tab 3"), None);

    // the application decides
    let closed = Rc::new(RefCell::new(Vec::new()));
    let c = closed.clone();
    t.set_close_action(move |_, i| c.borrow_mut().push(i));
    w.validate();
    click_at(w, close_button(&t, 2));
    assert_eq!((t.tab_count(), closed.borrow().clone()), (3, vec![2]));
}

#[test]
fn titles_are_edited() {
    setup();
    let (t, w) = pane(3, 400);
    let edited = Rc::new(Cell::new(None));
    let e = edited.clone();
    t.on_tab_title_edited(move |_, i| e.set(Some(i)));
    let double_click = || (0..2).for_each(|_| click_at(w, in_tab(&t, 1, 0)));
    double_click();
    assert!(!t.is_tab_editing(), "editing is not allowed by default");
    t.set_tab_editing_allowed(true);
    // so that the next click is not the third one
    click_at(w, in_tab(&t, 2, 0));
    double_click();
    assert!(t.is_tab_editing());
    let field = focus::focus_owner().unwrap();
    field.set_text("New title");
    key(w, "ENTER");
    timer::run_due(std::time::Instant::now());
    assert!(!t.is_tab_editing());
    assert_eq!(t.tab_title_at(1).as_deref(), Some("New title"));
    assert_eq!(edited.get(), Some(1));

    t.edit_tab(0);
    focus::focus_owner().unwrap().set_text("unwanted");
    key(w, "ESCAPE");
    timer::run_due(std::time::Instant::now());
    assert!(!t.is_tab_editing());
    assert_eq!(t.tab_title_at(0).as_deref(), Some("Tab 1"));
}

#[test]
fn selected_tab_is_scrolled_to_visible_area() {
    setup();
    let (t, w) = pane(20, 300);
    let first = t.tab_bounds(0).unwrap();
    assert!(first.x >= 0);
    t.set_selected_tab(Some(19));
    w.validate();
    assert!(t.tab_bounds(0).unwrap().x < 0);
    let last = t.tab_bounds(19).unwrap();
    assert!(last.x >= 0 && last.right() <= 300, "{last:?}");
    t.set_selected_tab(Some(0));
    w.validate();
    assert_eq!(t.tab_bounds(0).unwrap(), first);
}

#[test]
fn tab_area_is_hidden() {
    setup();
    let (t, w) = pane(2, 300);
    let content_y = |i| t.tab_component(i).unwrap().y();
    assert!(content_y(0) >= 30);
    t.set_hide_one_tab(true);
    assert!(t.is_tab_shown());
    t.remove_tab(1);
    w.validate();
    assert!(!t.is_tab_shown());
    assert!(content_y(0) < 5);
    t.set_hide_one_tab(false);
    t.set_show_tab_area(false);
    w.validate();
    assert!(content_y(0) < 5);
}

#[test]
fn split_button_has_two_parts() {
    setup();
    let b = JideSplitButton::toggle("Button");
    b.add_item(Component::menu_item("Item"));
    let count = Rc::new(Cell::new(0));
    let n = count.clone();
    b.on_action(move |_| n.set(n.get() + 1));
    let w = show(b.component());
    let (width, height) = (b.width(), b.height());
    click_at(w, at(b.component(), 10, height / 2));
    assert_eq!((count.get(), b.is_button_selected(), b.is_menu_visible()), (1, true, false));
    click_at(w, at(b.component(), width - 5, height / 2));
    assert_eq!((count.get(), b.is_button_selected(), b.is_menu_visible()), (1, true, true));
    b.hide_menu();
    assert!(!b.is_menu_visible());
    b.set_always_dropdown(true);
    click_at(w, at(b.component(), 10, height / 2));
    assert_eq!((count.get(), b.is_menu_visible()), (1, true));
}

#[test]
fn tristate_check_box_cycles_through_states() {
    setup();
    let c = TristateCheckBox::new("three states");
    let w = show(c.component());
    let mut states = vec![c.state()];
    for _ in 0..3 {
        click_at(w, at(c.component(), 8, c.height() / 2));
        states.push(c.state());
    }
    use TristateState::{Mixed, Selected, Unselected};
    assert_eq!(states, [Unselected, Selected, Mixed, Unselected]);
    c.set_mixed(true);
    assert_eq!(c.state(), Mixed);
}

#[test]
fn range_slider_thumbs_are_dragged() {
    setup();
    let s = RangeSlider::new(0, 100, 20, 60);
    let w = show(s.component());
    let y = s.height() / 2;
    let track = s.width() - 12;
    let x = |v: i32| 6 + v * track / 100;
    let drag = |from: i32, to: i32| {
        let (a, b) = (at(s.component(), x(from), y), at(s.component(), x(to), y));
        input::mouse_moved(w, a, 0);
        input::mouse_pressed(w, a, Left, 0);
        input::mouse_moved(w, b, 0);
        input::mouse_released(w, b, Left, 0);
    };
    let near = |a: i32, b: i32| (a - b).abs() <= 2;
    drag(20, 40);
    assert!(near(s.low_value(), 40) && s.high_value() == 60, "{}..{}", s.low_value(), s.high_value());
    drag(60, 80);
    assert!(near(s.low_value(), 40) && near(s.high_value(), 80), "{}..{}", s.low_value(), s.high_value());
    // dragging between the thumbs moves both
    let length = s.high_value() - s.low_value();
    drag(60, 50);
    assert!(near(s.low_value(), 30), "{}", s.low_value());
    assert!(near(s.high_value() - s.low_value(), length));
    s.set_range(10, 90);
    assert_eq!((s.low_value(), s.high_value()), (10, 90));
}

#[test]
fn check_box_tree() {
    setup();
    // nodes: 0 root; 1 colors with 2..=5; 6 sports with 7..=10; 11 food with 12..=15
    let t = CheckBoxTree::new(Rc::new(flatlaf::swing::tree::DefaultTreeModel::sample()));
    t.expand_node(1);
    let w = show(t.component());
    let events = Rc::new(Cell::new(0));
    let n = events.clone();
    t.on_check(move |_| n.set(n.get() + 1));
    use TristateState::{Mixed, Selected, Unselected};
    let row_height = flatlaf::swing::tree::row_bounds(t.component(), 0).unwrap().height;
    assert_eq!(row_height, 19);
    let click = |node: usize, dx: i32| {
        let b = flatlaf::swing::tree::row_bounds(t.component(), t.row_of_node(node).unwrap()).unwrap();
        click_at(w, at(t.component(), b.x + dx, b.y + b.height / 2));
    };

    // a click on the check box does not select the node
    click(2, 5);
    assert_eq!((t.check_state(2), t.check_state(1), t.check_state(0), t.check_state(3)), (Selected, Mixed, Mixed, Unselected));
    assert!(t.component().selected_nodes().is_empty());
    assert_eq!(events.get(), 1);
    // a click on the text only selects it
    click(3, 25);
    assert_eq!((t.component().selected_nodes(), t.is_checked(3)), (vec![3], false));
    // space toggles the check box of selected nodes
    key(w, "SPACE");
    assert_eq!(t.checked_nodes(), [2, 3]);

    // partially checked nodes become checked
    click(1, 5);
    assert_eq!((t.checked_nodes(), t.check_state(4)), (vec![1], Selected));
    // unchecking a child keeps its siblings checked
    click(4, 5);
    assert_eq!((t.checked_nodes(), t.check_state(1)), (vec![2, 3, 5], Mixed));
    // checking the last child checks the parent
    click(4, 5);
    assert_eq!(t.checked_nodes(), [1]);
    t.set_checked_nodes(&[1, 6, 11]);
    assert_eq!((t.checked_nodes(), t.check_state(0)), (vec![0], Selected));
    t.set_checked(13, false);
    assert_eq!(t.checked_nodes(), [1, 6, 12, 14, 15]);
    t.set_select_partial_on_toggling(false);
    click(0, 5);
    assert!(t.checked_nodes().is_empty());

    // independent nodes
    t.set_dig_in(false);
    click(1, 5);
    assert_eq!((t.checked_nodes(), t.check_state(2), t.check_state(0)), (vec![1], Unselected, Unselected));

    // text also toggles
    t.set_click_in_check_box_only(false);
    click(5, 25);
    assert_eq!((t.checked_nodes(), t.component().selected_nodes()), (vec![1, 5], vec![5]));

    // disabled check boxes
    t.set_node_check_box_enabled(Some(Rc::new(|n| n != 2)));
    click(2, 5);
    assert!(!t.is_checked(2));
    t.set_check_box_enabled(false);
    click(3, 5);
    assert!(!t.is_checked(3));

    // renderer is updated together with the tree
    FlatDarkLaf::setup();
    w.update_component_tree_ui();
    w.validate();
    assert_eq!(flatlaf::swing::tree::row_bounds(t.component(), 0).unwrap().height, 19);
    w.dispose();
}

#[test]
fn check_box_list() {
    setup();
    let l = CheckBoxList::new(["one", "two", "three"]);
    let w = show(l.component());
    let click = |i: usize, dx: i32| {
        let b = flatlaf::swing::list::cell_bounds(l.component(), i).unwrap();
        click_at(w, at(l.component(), b.x + dx, b.y + b.height / 2));
    };
    // rows are as high as those of a normal list, or as the check box (15 + 2 + 2) if the font is small
    let height = |l: Component| flatlaf::swing::list::cell_bounds(l, 0).unwrap().height;
    assert_eq!(height(l.component()), height(Component::list(["one"])).max(19));
    click(1, 5);
    assert_eq!((l.checked_indices(), l.selected_index()), (vec![1], None));
    click(2, 30);
    assert_eq!((l.checked_indices(), l.selected_index()), (vec![1], Some(2)));
    l.component().list_selection().set_interval(1, 2);
    key(w, "SPACE");
    assert_eq!(l.checked_indices(), [2]);
    // checked items are kept if other items are inserted or removed
    l.insert_item(0, "zero");
    assert_eq!(l.checked_values().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>(), ["three"]);
    l.remove_item(1);
    assert_eq!(l.checked_indices(), [2]);
    l.select_all();
    assert_eq!(l.checked_indices(), [0, 1, 2]);

    // item that checks all items
    l.set_items([ALL_ENTRY, "a", "b"]);
    assert!(l.checked_indices().is_empty());
    click(0, 5);
    assert_eq!((l.checked_indices(), l.is_checked(0)), (vec![1, 2], true));
    click(1, 5);
    assert_eq!((l.checked_indices(), l.is_checked(0)), (vec![2], false));
    click(1, 5);
    assert!(l.is_checked(0));
    l.set_click_in_check_box_only(false);
    click(0, 30);
    assert_eq!((l.checked_indices(), l.selected_index()), (vec![], Some(0)));
}
