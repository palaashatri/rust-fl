//! Behavior of tabbed panes.
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use flatlaf::swing::constants::*;
use flatlaf::swing::tabbed_pane::*;
use flatlaf::ui::event::{KeyEvent, KeyEventKind, MouseEventKind::*};
use flatlaf::ui::flat::tabbed_pane::more_tabs_button;
use flatlaf::ui::{popup, timer, Component, Kind};
use flatlaf::Value;
use flatlaf_testing::events::*;

fn setup(n: usize, policy: i32, w: i32, h: i32) -> (Component, Component) {
    flatlaf::laf::system_properties::set("flatlaf.animation", "false");
    flatlaf::laf::themes::FlatLightLaf::setup();
    let frame = Component::new_raw(Kind::Frame);
    frame.set_size(600, 400);
    frame.set_layout(None);
    let t = Component::tabbed_pane();
    for i in 0..n {
        t.add_tab(&format!("Tab number {}", i + 1), Component::label(&format!("Content {}", i + 1)));
    }
    t.set_tab_layout_policy(policy);
    frame.add(t);
    t.set_bounds_xywh(0, 0, w, h);
    frame.validate();
    t.request_focus();
    while timer::run_due(Instant::now()) {}
    (frame, t)
}
fn center(t: Component, i: usize) -> (i32, i32) {
    let b = t.tab_bounds(i).unwrap();
    (b.x + b.width / 2, b.y + b.height / 2)
}

#[test]
fn selection_with_mouse() {
    let (_, t) = setup(4, WRAP_TAB_LAYOUT, 500, 200);
    let changes = Rc::new(Cell::new(0));
    let n = changes.clone();
    t.on_change(move |_| n.set(n.get() + 1));
    assert_eq!(t.selected_tab(), Some(0));
    let (x, y) = center(t, 2);
    click(t, x, y);
    assert_eq!((t.selected_tab(), changes.get()), (Some(2), 1));
    assert!(t.selected_component().unwrap().is_visible() && !t.tab_component(0).unwrap().is_visible());
    t.set_tab_enabled_at(1, false);
    let (x, y) = center(t, 1);
    click(t, x, y);
    assert_eq!((t.selected_tab(), changes.get()), (Some(2), 1));
    // nothing below tab area
    assert_eq!(t.tab_at(x, y + 60), None);
}

#[test]
fn removing_tabs() {
    let (_, t) = setup(4, WRAP_TAB_LAYOUT, 500, 200);
    t.set_selected_tab(Some(2));
    t.remove_tab(0);
    assert_eq!((t.tab_count(), t.selected_tab()), (3, Some(1)));
    assert_eq!(t.tab(1).unwrap().title.as_deref(), Some("Tab number 3"));
    t.remove_tab(1);
    assert_eq!(t.selected_tab(), Some(1));
    t.remove_tab(1);
    assert_eq!(t.selected_tab(), Some(0));
    t.remove_all_tabs();
    assert_eq!((t.tab_count(), t.selected_tab()), (0, None));
}

#[test]
fn keyboard() {
    let (_, t) = setup(4, WRAP_TAB_LAYOUT, 500, 200);
    key(t, "RIGHT");
    assert_eq!(t.selected_tab(), Some(1));
    t.set_tab_enabled_at(2, false);
    key(t, "RIGHT");
    assert_eq!(t.selected_tab(), Some(3));
    key(t, "RIGHT");
    assert_eq!(t.selected_tab(), Some(0));
    key(t, "LEFT");
    assert_eq!(t.selected_tab(), Some(3));
    // vertical tabs
    t.set_tab_placement(LEFT);
    key(t, "UP");
    assert_eq!(t.selected_tab(), Some(1));
}

#[test]
fn keyboard_across_runs() {
    let (_, t) = setup(6, WRAP_TAB_LAYOUT, 230, 200);
    let y = |i| t.tab_bounds(i).unwrap().y;
    assert_ne!(y(0), y(3));
    let run_of_first = y(0);
    key(t, "UP");
    let s = t.selected_tab().unwrap();
    assert_ne!(s, 0);
    // the run of the selected tab is moved next to the content
    assert_eq!(y(s), run_of_first);
}

#[test]
fn mnemonics() {
    let (frame, t) = setup(3, WRAP_TAB_LAYOUT, 500, 200);
    t.set_tab_mnemonic_at(2, Some('B'));
    let e = |k: &str| KeyEvent { kind: KeyEventKind::Pressed, key: k.into(), ch: None, modifiers: 0, consumed: false };
    assert!(!process_mnemonic(frame, &e("X")));
    assert!(process_mnemonic(frame, &e("B")));
    assert_eq!(t.selected_tab(), Some(2));
}

fn tip(t: Component, x: i32, y: i32) -> Option<String> {
    t.ui().unwrap().tooltip_text(t, x, y)
}

#[test]
fn close_button() {
    let (_, t) = setup(3, WRAP_TAB_LAYOUT, 500, 200);
    t.put_client_property("JTabbedPane.tabClosable", Value::Bool(true));
    t.put_client_property("JTabbedPane.tabCloseToolTipText", Value::str("Close"));
    let closed = Rc::new(RefCell::new(vec![]));
    let c = closed.clone();
    t.set_tab_close_callback(move |t, i| {
        c.borrow_mut().push(i);
        t.remove_tab(i);
    });
    t.validate();
    let b = t.tab_bounds(1).unwrap();
    let (x, y) = (b.x + b.width - 14, b.y + b.height / 2);
    assert_eq!(tip(t, x, y).as_deref(), Some("Close"));
    assert_eq!(tip(t, b.x + 10, y), None);
    // released outside
    mouse(t, Moved, x, y);
    mouse(t, Pressed, x, y);
    mouse(t, Dragged, b.x + 10, y);
    mouse(t, Released, b.x + 10, y);
    assert!(closed.borrow().is_empty());
    click(t, x, y);
    assert_eq!(*closed.borrow(), [1]);
    assert_eq!((t.tab_count(), t.selected_tab()), (2, Some(0)));
}

#[test]
fn scrolling() {
    let (_, t) = setup(12, SCROLL_TAB_LAYOUT, 400, 200);
    let first = t.tab_bounds(0).unwrap();
    let (x, y) = (first.x + 20, first.y + 10);
    assert_eq!(t.tab_at(x, y), Some(0));
    wheel(t, x, y, 1.0);
    while timer::run_due(Instant::now()) {}
    assert!(t.tab_bounds(0).unwrap().x < first.x);
    // selecting a tab scrolls it into the visible area
    t.set_selected_tab(Some(11));
    while timer::run_due(Instant::now()) {}
    let last = t.tab_bounds(11).unwrap();
    assert!(last.x > 0 && last.x + last.width <= 400, "{last:?}");
    t.set_selected_tab(Some(0));
    while timer::run_due(Instant::now()) {}
    assert_eq!(t.tab_bounds(0).unwrap(), first);
}

#[test]
fn hidden_tabs_popup() {
    let (frame, t) = setup(12, SCROLL_TAB_LAYOUT, 400, 200);
    let b = more_tabs_button(t).unwrap();
    assert!(b.is_visible());
    click(b, 5, 5);
    let p = popup::popups(frame);
    assert_eq!(p.len(), 1);
    let items: Vec<Component> = descendants(p[0].contents()).into_iter().filter(|c| c.kind() == Kind::MenuItem).collect();
    assert_eq!(items.last().unwrap().text(), "Tab number 12");
    items.last().unwrap().do_click();
    assert_eq!(t.selected_tab(), Some(11));
}

#[test]
fn custom_components() {
    let (_, t) = setup(3, SCROLL_TAB_LAYOUT, 500, 200);
    let l = Component::label("custom");
    t.set_tab_component_at(1, Some(l));
    t.put_client_property("JTabbedPane.trailingComponent", Value::Object(Rc::new(Component::button("More"))));
    t.validate();
    assert_eq!(t.index_of_tab_component(l), Some(1));
    let (tab, p) = (t.tab_bounds(1).unwrap(), l.location_in_root());
    assert!(tab.contains(p.x, p.y) && l.width() > 0);
    t.set_tab_component_at(1, None);
    assert!(l.parent().is_none());
}

#[test]
fn switch_laf() {
    for policy in [WRAP_TAB_LAYOUT, SCROLL_TAB_LAYOUT] {
        let (frame, t) = setup(12, policy, 400, 200);
        t.set_selected_tab(Some(4));
        let n = t.children().len();
        flatlaf::laf::themes::FlatDarkLaf::setup();
        frame.update_component_tree_ui();
        frame.validate();
        assert_eq!(t.children().len(), n);
        assert_eq!(t.selected_tab(), Some(4));
        key(t, "RIGHT");
        assert_eq!(t.selected_tab(), Some(5));
        // hidden buttons and the tab area panel are removed when changing the layout
        t.set_tab_layout_policy(if policy == WRAP_TAB_LAYOUT { SCROLL_TAB_LAYOUT } else { WRAP_TAB_LAYOUT });
        frame.validate();
        assert_eq!(more_tabs_button(t).is_some(), policy == WRAP_TAB_LAYOUT);
    }
}
