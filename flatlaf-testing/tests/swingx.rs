//! Behavior of the SwingX components.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::swing::layout::{FlowAlign, FlowLayout};
use flatlaf::swing::{input, window};
use flatlaf::ui::event::{KeyEvent, KeyEventKind, MouseButton::Left};
use flatlaf::util::geom::Point;
use flatlaf::{ui_manager, Component};
use flatlaf_swingx::*;

fn d(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}
fn click_at(w: Component, p: Point) {
    input::mouse_moved(w, p, 0);
    input::mouse_pressed(w, p, Left, 0);
    input::mouse_released(w, p, Left, 0);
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
fn setup() {
    flatlaf_swingx::install();
    FlatLightLaf::setup();
}

#[test]
fn delegates_are_created_from_ui_defaults() {
    setup();
    let p = JXTaskPane::new("Title");
    assert!(p.ui().unwrap().type_name().ends_with("FlatTaskPaneUI"));
    assert_eq!(p.content_pane().background(), ui_manager::get_color("TaskPane.background"));
    // colors are replaced when switching the look and feel, except if set by the application
    let (l1, l2) = (JXHyperlink::new("a"), JXHyperlink::new("b"));
    l2.set_unclicked_color(flatlaf::Color::rgb(1, 2, 3));
    let light = l1.foreground();
    FlatDarkLaf::setup();
    for c in [p.component(), l1.component(), l2.component()] {
        c.update_component_tree_ui();
    }
    assert_eq!(l1.foreground(), ui_manager::get_color("Hyperlink.linkColor"));
    assert_ne!(l1.foreground(), light);
    assert_eq!(l2.foreground(), Some(flatlaf::Color::rgb(1, 2, 3)));
    assert_eq!(p.content_pane().background(), ui_manager::get_color("TaskPane.background"));
}

#[test]
fn hyperlink_is_visited_after_click() {
    setup();
    let l = JXHyperlink::new("Link");
    let w = show(l.component());
    let p = l.location_in_root();
    click_at(w, Point::new(p.x + 5, p.y + 5));
    assert!(l.is_clicked());
    assert_eq!(l.foreground(), ui_manager::get_color("Hyperlink.visitedColor"));
}

#[test]
fn date_picker() {
    setup();
    let p = JXDatePicker::new(Some(d(2024, 3, 15)));
    let actions = Rc::new(Cell::new(0));
    let a = actions.clone();
    p.on_action(move |_| a.set(a.get() + 1));
    let w = show(p.component());
    assert_eq!(p.editor().text(), "Fri 03/15/2024");
    p.editor().request_focus();

    // popup
    key(w, "alt DOWN");
    assert!(p.is_popup_visible());
    let m = p.month_view();
    assert_eq!(m.first_displayed_day(), d(2024, 3, 1));
    key(w, "RIGHT");
    key(w, "DOWN");
    key(w, "DOWN");
    key(w, "DOWN");
    assert_eq!(m.selection_date(), Some(d(2024, 4, 6)));
    assert_eq!(m.first_displayed_day(), d(2024, 4, 1));
    // not yet accepted
    assert_eq!((p.date(), actions.get()), (Some(d(2024, 3, 15)), 0));
    key(w, "ENTER");
    assert!(!p.is_popup_visible());
    assert_eq!((p.date(), actions.get()), (Some(d(2024, 4, 6)), 1));
    assert_eq!(p.editor().text(), "Sat 04/06/2024");
    assert!(p.editor().has_focus());

    // cancel
    key(w, "alt DOWN");
    key(w, "LEFT");
    key(w, "ESCAPE");
    assert!(!p.is_popup_visible());
    assert_eq!((p.date(), actions.get()), (Some(d(2024, 4, 6)), 1));

    // typed text
    p.editor().set_text("12/24/2023");
    key(w, "ENTER");
    assert_eq!((p.date(), actions.get()), (Some(d(2023, 12, 24)), 2));
    assert_eq!(p.editor().text(), "Sun 12/24/2023");

    // today
    p.set_link_day(d(2025, 1, 2));
    key(w, "F5");
    assert_eq!(p.date(), Some(d(2025, 1, 2)));

    // no popup if not editable
    p.set_editable(false);
    key(w, "alt DOWN");
    assert!(!p.is_popup_visible());
}

#[test]
fn month_view_selection() {
    setup();
    let m = JXMonthView::new();
    m.set_first_displayed_day(d(2024, 3, 7));
    m.set_traversable(true);
    m.set_unselectable_dates([d(2024, 3, 6)]);
    let w = show(m.component());
    let o = m.location_in_root();
    let at = |x: i32, y: i32| Point::new(o.x + x, o.y + y);
    let center = |day: NaiveDate| {
        let c = (0..m.height()).flat_map(|y| (0..m.width()).map(move |x| (x, y))).find(|(x, y)| m.day_at(*x, *y) == Some(day)).unwrap();
        at(c.0 + 5, c.1 + 5)
    };
    click_at(w, center(d(2024, 3, 5)));
    assert_eq!(m.selection_date(), Some(d(2024, 3, 5)));
    // unselectable days are skipped
    click_at(w, center(d(2024, 3, 6)));
    assert_eq!(m.selection_date(), Some(d(2024, 3, 5)));
    key(w, "RIGHT");
    assert_eq!(m.selection_date(), Some(d(2024, 3, 7)));
    // next and previous month
    click_at(w, at(m.width() - 10, 14));
    assert_eq!(m.first_displayed_day(), d(2024, 4, 1));
    click_at(w, at(10, 14));
    click_at(w, at(10, 14));
    assert_eq!(m.first_displayed_day(), d(2024, 2, 1));

    // intervals
    m.set_selection_mode(SelectionMode::MultipleInterval);
    assert!(m.selection().is_empty());
    m.set_selection_interval(d(2024, 3, 5), d(2024, 3, 8));
    m.add_selection_interval(d(2024, 3, 20), d(2024, 3, 20));
    assert_eq!(m.selection().into_iter().collect::<Vec<_>>(), [d(2024, 3, 5), d(2024, 3, 7), d(2024, 3, 8), d(2024, 3, 20)]);
    // unselectable days are also left out of a single interval
    m.set_selection_mode(SelectionMode::SingleInterval);
    m.set_selection_interval(d(2024, 3, 5), d(2024, 3, 8));
    assert_eq!(m.selection().into_iter().collect::<Vec<_>>(), [d(2024, 3, 5), d(2024, 3, 7), d(2024, 3, 8)]);
}

#[test]
fn task_pane_toggle() {
    setup();
    let p = JXTaskPane::new("Title");
    p.set_animated(false);
    let clicked = Rc::new(Cell::new(false));
    let c = clicked.clone();
    let link = p.add_action("Action", None, move || c.set(true));
    let w = show(p.component());
    let (h, o) = (p.preferred_size().height, p.location_in_root());
    click_at(w, Point::new(o.x + 20, o.y + 10));
    w.validate();
    assert!(p.is_collapsed() && p.preferred_size().height < h);
    assert!(!link.is_showing());
    assert!(p.has_focus());
    key(w, "SPACE");
    w.validate();
    assert!(!p.is_collapsed());
    assert_eq!(p.height(), h);
    let l = link.location_in_root();
    click_at(w, Point::new(l.x + 5, l.y + 5));
    assert!(clicked.get());
}

#[test]
fn tips() {
    setup();
    let t = JXTipOfTheDay::new(vec![Tip::new("a", "first"), Tip::new("b", "<html>second"), Tip::with_component("c", || Component::label("third"))]);
    let result = Rc::new(RefCell::new(None));
    let r = result.clone();
    let dialog = t.show_dialog(None, true, move |show| *r.borrow_mut() = Some(show));
    t.next_tip();
    t.next_tip();
    assert_eq!(t.current_tip(), 2);
    t.next_tip();
    assert_eq!(t.current_tip(), 0);
    t.previous_tip();
    assert_eq!(t.current_tip(), 2);
    window::close(dialog);
    assert_eq!(*result.borrow(), Some(true));
    // the component can be reused
    assert!(t.is_alive());
}

#[test]
fn search_field() {
    setup();
    let f = JXSearchField::new("Search");
    f.set_recent_searches(Some(vec!["old".into()]));
    let searches = Rc::new(RefCell::new(Vec::new()));
    let s = searches.clone();
    f.on_search(move |t| s.borrow_mut().push(t.to_string()));
    let w = show(f.component());
    f.component().request_focus();
    f.set_text("abc");
    key(w, "ENTER");
    key(w, "ENTER");
    assert_eq!(f.recent_searches().unwrap(), ["abc", "old"]);
    key(w, "ESCAPE");
    assert_eq!(f.text(), "");
    assert_eq!(*searches.borrow(), ["abc", ""]);
}
