//! Layouts, split pane, scroll panes. Most of the expected values are from JIDE Common Layer 3.7.15.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::*;
use flatlaf::swing::constants::{HORIZONTAL, VERTICAL};
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::scroll::*;
use flatlaf::ui::border::EmptyBorder;
use flatlaf::ui::component::Cursor;
use flatlaf::ui::flat_ui_utils::{EAST, NORTH, SOUTH, WEST};
use flatlaf::ui::LayoutManager;
use flatlaf::graphics::Image;
use flatlaf::{Color, Component, Dimension, Insets, Point, Value};
use flatlaf_jide_oss::*;

fn block(w: i32, h: i32, mw: i32, mh: i32) -> Component {
    let p = Component::panel(BorderLayout::new(0, 0));
    p.set_preferred_size(Some(Dimension::new(w, h)));
    p.set_minimum_size(Some(Dimension::new(mw, mh)));
    p
}
fn rect(c: Component) -> String {
    format!("{},{} {}x{}", c.x(), c.y(), c.width(), c.height())
}
fn lay(c: Component, w: i32, h: i32) -> String {
    c.set_size(w, h);
    c.validate();
    c.children().into_iter().filter(|c| c.is_visible()).map(rect).collect::<Vec<_>>().join(" | ")
}
fn size(d: Dimension) -> String {
    format!("{}x{}", d.width, d.height)
}

#[test]
fn box_layout() {
    for (axis, constraints, pref, min, expected) in [
        (HORIZONTAL, [FIX, FLEXIBLE, VARY], "206x44", "106x14", ["2,1 50x96 | 57,1 80x96 | 142,1 154x96", "2,1 50x96 | 57,1 80x96 | 142,1 55x96", "2,1 50x96 | 57,1 74x96 | 136,1 10x96", "2,1 50x96 | 57,1 14x96 | 76,1 10x96"]),
        (HORIZONTAL, [FLEXIBLE, FLEXIBLE, FIX], "206x44", "126x14", ["2,1 86x96 | 93,1 138x96 | 236,1 60x96", "2,1 48x96 | 55,1 77x96 | 137,1 60x96", "2,1 29x96 | 36,1 45x96 | 86,1 60x96", "2,1 6x96 | 13,1 30x96 | 48,1 60x96"]),
        (HORIZONTAL, [FLEXIBLE, FIX, FLEXIBLE], "206x44", "126x14", ["2,1 92x96 | 99,1 80x96 | 184,1 112x96", "2,1 48x96 | 55,1 80x96 | 140,1 57x96", "2,1 29x96 | 36,1 80x96 | 121,1 25x96", "2,1 6x96 | 13,1 80x96 | 98,1 10x96"]),
        (HORIZONTAL, ["", "", ""], "206x44", "76x14", ["2,1 74x96 | 81,1 119x96 | 205,1 91x96", "2,1 48x96 | 55,1 78x96 | 138,1 59x96", "2,1 37x96 | 44,1 58x96 | 107,1 39x96", "2,1 23x96 | 30,1 35x96 | 70,1 16x96"]),
        (VERTICAL, [FIX, FLEXIBLE, VARY], "86x104", "36x54", ["2,1 294x20 | 2,26 294x30 | 2,61 294x36", "2,1 195x20 | 2,26 195x30 | 2,61 195x36", "2,1 144x20 | 2,26 144x30 | 2,61 144x36", "2,1 84x20 | 2,26 84x30 | 2,61 84x36"]),
    ] {
        let p = Component::panel(JideBoxLayout::new(axis, 5));
        p.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(1, 2, 3, 4)))));
        for (c, k) in [block(50, 20, 20, 10), block(80, 30, 30, 10), block(60, 40, 10, 10)].into_iter().zip(constraints) {
            p.add_with(c, k);
        }
        assert_eq!((size(p.preferred_size()).as_str(), size(p.minimum_size()).as_str()), (pref, min), "{constraints:?}");
        for (w, e) in [300, 201, 150, 90].into_iter().zip(expected) {
            assert_eq!(lay(p, w, 100), e, "{constraints:?} {w}");
        }
        p.child(1).unwrap().set_visible(false);
        assert!(p.preferred_size().width <= 121);
    }
    let l = JideBoxLayout::horizontal(5);
    let p = Component::panel(l.clone());
    p.add_with(block(50, 20, 1, 1), FIX);
    p.add_with(block(80, 20, 1, 1), VARY);
    p.set_left_to_right(false);
    assert_eq!(lay(p, 300, 100), "250,0 50x100 | 0,0 245x100");
    l.set_gap(0);
    l.set_axis(VERTICAL);
    assert_eq!((l.gap(), l.axis(), l.preferred_layout_size(p)), (0, VERTICAL, Dimension::new(80, 40)));

    let p = Component::panel(JideBorderLayout::new(3, 4));
    for (k, w, h) in [("North", 50, 10), ("South", 60, 12), ("East", 20, 30), ("West", 25, 35), ("Center", 40, 45)] {
        p.add_with(block(w, h, w / 2, h / 2), k);
    }
    assert_eq!((size(p.preferred_size()).as_str(), size(p.minimum_size()).as_str()), ("111x75", "58x41"));
    assert_eq!(lay(p, 200, 150), "28,0 149x10 | 28,138 149x12 | 180,14 20x120 | 0,14 25x120 | 28,14 149x120");
}

#[test]
fn split_pane() {
    setup();
    let p = JideSplitPane::new(HORIZONTAL);
    for (w, h, m) in [(100, 50, 20), (200, 50, 30), (100, 80, 40)] {
        p.add_pane(block(w, h, m, 10));
    }
    assert_eq!((p.pane_count(), p.divider_size(), p.is_continuous_layout(), p.proportions()), (3, 3, false, None));
    assert_eq!((size(p.preferred_size()).as_str(), size(p.minimum_size()).as_str()), ("406x80", "96x10"));
    let c = p.component();
    assert_eq!(lay(c, 500, 300), "0,0 123x300 | 123,0 3x300 | 126,0 247x300 | 373,0 3x300 | 376,0 124x300");
    assert_eq!(p.divider_locations(), [123, 373]);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    c.add_property_listener(Rc::new(move |_, name, old, new| {
        if name == "dividerLocation" {
            l.borrow_mut().push((old.as_int().unwrap(), new.as_int().unwrap()));
        }
    }));
    p.set_divider_location(0, 150);
    assert_eq!(lay(c, 500, 300), "0,0 150x300 | 150,0 3x300 | 153,0 220x300 | 373,0 3x300 | 376,0 124x300");
    p.set_divider_location(1, 10);
    assert_eq!(lay(c, 500, 300), "0,0 20x300 | 20,0 3x300 | 23,0 30x300 | 53,0 3x300 | 56,0 444x300");
    assert_eq!(*log.borrow(), [(123, 150), (373, 53)]);
    assert_eq!(lay(c, 600, 300), "0,0 24x300 | 24,0 3x300 | 27,0 36x300 | 63,0 3x300 | 66,0 534x300");
    p.reset_to_preferred_sizes();
    assert_eq!(p.divider_locations(), [148, 448]);
    lay(c, 500, 300);
    p.reset_to_preferred_sizes();
    let middle = p.pane_at(1).unwrap();
    middle.set_visible(false);
    assert_eq!(lay(c, 500, 300), "0,0 248x300 | 248,0 3x300 | 251,0 249x300");
    middle.set_visible(true);
    let first = p.pane_at(0).unwrap();
    // components may also be removed directly
    c.remove(first);
    assert_eq!((p.pane_count(), c.child_count(), p.index_of_pane(first), p.divider_at(1)), (2, 3, None, None));
    p.insert_pane(first, Some(FIX), 1);
    assert_eq!((p.index_of_pane(first), c.child_count()), (Some(1), 5));
    p.set_pane_at(Component::label("x"), None, 0);
    assert_eq!((p.pane_count(), p.pane_at(2).map(|c| c.preferred_size().height)), (3, Some(80)));

    let p = JideSplitPane::new(VERTICAL);
    for (w, h) in [(100, 50), (200, 50), (100, 80)] {
        p.add_pane(block(w, h, 40, 10));
    }
    assert_eq!((size(p.preferred_size()).as_str(), size(p.minimum_size()).as_str()), ("200x186", "40x36"));
    assert_eq!(lay(p.component(), 500, 300), "0,0 500x81 | 0,81 500x3 | 0,84 500x81 | 0,165 500x3 | 0,168 500x132");
    p.set_orientation(HORIZONTAL);
    assert_eq!(size(p.preferred_size()), "406x80");
}

#[test]
fn split_pane_proportions() {
    setup();
    let p = JideSplitPane::new(HORIZONTAL);
    p.set_proportional_layout(true);
    for i in 1..=3 {
        p.add_pane(block(100 * i, 50, 20, 10));
    }
    let c = p.component();
    assert_eq!(lay(c, 612, 100), "0,0 202x100 | 202,0 3x100 | 205,0 202x100 | 407,0 3x100 | 410,0 202x100");
    p.set_divider_location(0, 100);
    let round = || p.proportions().unwrap().iter().map(|v| (v * 1e4).round() as i32).collect::<Vec<_>>();
    assert_eq!(round(), [1650, 5017]);
    assert_eq!(lay(c, 306, 100), "0,0 50x100 | 50,0 3x100 | 53,0 150x100 | 203,0 3x100 | 206,0 100x100");
    p.add_pane(block(10, 10, 1, 1));
    assert_eq!(round(), [1238, 3762, 2500]);
    let second = p.pane_at(1).unwrap();
    p.remove_pane(second);
    assert_eq!(round(), [1984, 4008]);
    assert_eq!(lay(c, 612, 100), "0,0 120x100 | 120,0 3x100 | 123,0 243x100 | 366,0 3x100 | 369,0 243x100");
    assert!(p.set_proportions(Some(&[0.5])).is_err() && p.set_proportions(Some(&[0.8, 0.5])).is_err());
    p.set_proportions(Some(&[0.5, 0.25])).unwrap();
    assert_eq!(p.divider_locations(), [303, 458]);

    let p = JideSplitPane::new(HORIZONTAL);
    p.set_proportional_layout(true);
    p.set_initially_even(false);
    for i in 1..=3 {
        p.add_pane(block(100 * i, 50, 20, 10));
    }
    assert_eq!(lay(p.component(), 612, 100), "0,0 101x100 | 101,0 3x100 | 104,0 202x100 | 306,0 3x100 | 309,0 303x100");
    assert_eq!(p.proportions(), None);
}

#[test]
fn split_pane_dividers() {
    setup();
    let p = JideSplitPane::new(HORIZONTAL);
    p.set_one_touch_expandable(true);
    p.set_show_gripper(true);
    for (i, k) in [FIX, FLEXIBLE, VARY].into_iter().enumerate() {
        let l = Component::label(["fix", "flexible", "vary"][i]);
        l.set_preferred_size(Some(Dimension::new(100, 50)));
        l.set_minimum_size(Some(Dimension::new(20, 10)));
        p.add_pane_with(l, k);
    }
    let w = show(p.component(), 500, 100);
    assert_eq!(p.divider_locations(), [100, 208]);
    assert_eq!((p.divider_size(), p.divider_at(0).unwrap().cursor(), p.divider_range(0)), (8, Cursor::ResizeEW, (20, 180)));
    p.collapse(0);
    assert_eq!((p.divider_locations(), p.divider_state(0)), (vec![0, 208], DividerState::FirstCollapsed));
    p.expand(0);
    assert_eq!((p.divider_locations(), p.divider_state(0)), (vec![100, 208], DividerState::Normal));
    p.expand(0);
    assert_eq!((p.divider_locations(), p.divider_state(0)), (vec![200, 208], DividerState::SecondCollapsed));
    click(p.divider_at(0).unwrap().child(0).unwrap());
    assert_eq!(p.divider_locations(), [100, 208]);

    // icon instead of the first arrow
    let red = flatlaf::icons::FlatIcon::new("red", 4, 4, Some(Color::RED), |_, g| g.fill_rect(0, 0, 4, 4));
    let buttons = || [0, 1].map(|n| {
        let b = p.divider_at(0).unwrap().child(n).unwrap();
        let i = Image::paint(b.width() as u32, b.height() as u32, |g| b.paint(g)).unwrap();
        i.to_argb().iter().filter(|c| **c == 0xffff0000).count()
    });
    p.set_one_touch_icons(Some(Rc::new(red)), None);
    assert_eq!(buttons(), [16, 0]);
    p.set_one_touch_icons(None, None);
    assert_eq!(buttons(), [0, 0]);
    p.component().validate();

    // released at 60 + 4 (the mouse was pressed at 4); limited by the minimum sizes
    let y = p.location_in_root().y;
    drag(w, Point::new(104, y + 70), Point::new(64, y + 70));
    assert_eq!(p.divider_locations(), [60, 208]);
    drag(w, Point::new(64, y + 70), Point::new(400, y + 70));
    assert_eq!(p.divider_locations(), [180, 208]);
    p.set_continuous_layout(true);
    p.set_divider_step_size(50);
    drag(w, Point::new(184, y + 70), Point::new(114, y + 70));
    assert_eq!(p.divider_locations(), [130, 208]);
    shot(w, "jide_split_pane");
    p.set_drag_resizable(false);
    drag(w, Point::new(134, y + 70), Point::new(64, y + 70));
    assert_eq!(p.divider_locations(), [130, 208]);
}

fn scroll_pane() -> JideScrollPane {
    let sp = JideScrollPane::new(block(400, 300, 10, 10));
    sp.set_border(None);
    sp.set_header_view(ROW_HEADER, Some(block(30, 300, 1, 1)));
    sp.set_header_view(COLUMN_HEADER, Some(block(400, 20, 1, 1)));
    sp.set_row_footer_view(Some(block(25, 300, 1, 1)));
    sp.set_column_footer_view(Some(block(400, 15, 1, 1)));
    for k in [UPPER_LEFT_CORNER, UPPER_RIGHT_CORNER, LOWER_LEFT_CORNER, LOWER_RIGHT_CORNER] {
        sp.set_corner(k, Some(block(7, 7, 3, 3)));
    }
    sp
}
fn parts(sp: Component, w: i32, h: i32, keys: &[&str]) -> String {
    sp.set_size(w, h);
    sp.validate();
    keys.iter().map(|k| sp.scroll_part(k).filter(|c| c.is_visible()).map_or("-".into(), rect)).collect::<Vec<_>>().join(" | ")
}

#[test]
fn jide_scroll_pane() {
    setup();
    let all = [VIEWPORT, VERTICAL_SCROLLBAR, HORIZONTAL_SCROLLBAR, ROW_HEADER, ROW_FOOTER, COLUMN_HEADER, COLUMN_FOOTER, UPPER_LEFT_CORNER, UPPER_RIGHT_CORNER, LOWER_LEFT_CORNER, LOWER_RIGHT_CORNER];
    let sp = scroll_pane();
    assert_eq!(size(sp.preferred_size()), "455x335");
    assert_eq!(
        parts(sp.component(), 200, 150, &all),
        "30,20 135x105 | 190,20 10x105 | 30,140 135x10 | 0,20 30x105 | 165,20 25x105 | 30,0 135x20 | 30,125 135x15 | 0,13 30x7 | 165,13 25x7 | 0,125 30x7 | 165,125 25x7"
    );
    sp.set_view_position(Point::new(50, 60));
    assert_eq!([ROW_HEADER, ROW_FOOTER, COLUMN_HEADER, COLUMN_FOOTER].map(|k| sp.scroll_part(k).unwrap().view_position()), [Point::new(0, 60), Point::new(0, 60), Point::new(50, 0), Point::new(50, 0)]);
    assert_eq!(parts(sp.component(), 600, 500, &all[..5]), "30,20 545x465 | - | - | 0,20 30x465 | 575,20 25x465");
    sp.set_horizontal_scroll_bar_covers_whole_width(true);
    sp.set_vertical_scroll_bar_covers_whole_height(true);
    assert_eq!(parts(sp.component(), 200, 150, &all[..3]), "30,20 135x105 | 190,0 10x150 | 0,140 190x10");

    let sp = scroll_pane();
    sp.set_sub_column_header_view(Some(block(400, 12, 1, 1)));
    let bars = [VIEWPORT, VERTICAL_SCROLLBAR, HORIZONTAL_SCROLLBAR, SUB_COLUMN_HEADER, UPPER_LEFT_CORNER];
    assert_eq!(parts(sp.component(), 200, 150, &bars), "30,32 135x93 | 190,32 10x93 | 30,140 135x10 | 30,20 135x12 | 0,13 30x7");
    for (k, w, h) in [(HORIZONTAL_LEFT, 22, 5), (HORIZONTAL_RIGHT, 23, 5), (VERTICAL_TOP, 5, 24), (VERTICAL_BOTTOM, 5, 25)] {
        sp.set_scroll_bar_corner(k, Some(block(w, h, 1, 1)));
    }
    sp.set_column_headers_height_unified(true);
    sp.set_keep_corner_visible(true);
    let corners = [HORIZONTAL_LEFT, HORIZONTAL_RIGHT, VERTICAL_TOP, VERTICAL_BOTTOM];
    assert_eq!(parts(sp.component(), 200, 150, &bars), "30,32 135x93 | 190,32 10x93 | 52,140 90x10 | 30,20 135x12 | 0,0 30x20");
    assert_eq!(parts(sp.component(), 200, 150, &corners), "30,140 22x10 | 142,140 23x10 | 190,0 10x24 | 190,125 10x25");
    assert_eq!(parts(sp.component(), 600, 500, &bars[..3]), "30,32 535x443 | - | -");
    assert_eq!(parts(sp.component(), 600, 500, &corners), "30,490 22x10 | 542,490 23x10 | 590,0 10x24 | 590,475 10x25");
    sp.set_flat_layout(true);
    assert_eq!((size(sp.minimum_size()).as_str(), parts(sp.component(), 200, 150, &bars[..3])), ("455x347", "30,32 145x103 | - | -".into()));
}

#[test]
fn simple_scroll_pane() {
    setup();
    let sp = SimpleScrollPane::new(Component::list((1..40).map(|i| format!("An item in a list with a long text {i}")).collect::<Vec<_>>()));
    let w = show(sp.component(), 200, 150);
    let visible = || [NORTH, SOUTH, WEST, EAST].map(|d| sp.scroll_button(d).unwrap().is_visible());
    assert_eq!((visible(), sp.unit_increments(), sp.repeat_delay()), ([false, true, false, true], (10, 10), 50));
    assert!(sp.scroll(SOUTH));
    assert_eq!((sp.view_position(), visible()), (Point::new(0, 10), [true, true, false, true]));
    shot(w, "simple_scroll_pane");
    sp.set_scroll_on_rollover(false);
    click(sp.scroll_button(EAST).unwrap());
    assert_eq!((sp.view_position(), visible()), (Point::new(10, 10), [true; 4]));
    while sp.scroll(SOUTH) || sp.scroll(EAST) {}
    assert_eq!(visible(), [true, false, true, false]);
    let (vp, view) = (sp.viewport().unwrap(), sp.view().unwrap());
    assert_eq!(sp.view_position(), Point::new(view.width() - vp.width(), view.height() - vp.height()));
    while sp.scroll(NORTH) || sp.scroll(WEST) {}
    assert_eq!((sp.view_position(), visible()), (Point::new(0, 0), [false, true, false, true]));
    w.set_size(600, 900);
    w.validate();
    assert_eq!(visible(), [false; 4]);
}

#[test]
fn resizable() {
    setup();
    let r = resizable_panel(BorderLayout::new(0, 0));
    assert_eq!((r.resizable_corners(), r.resize_corner_size(), r.resize_insets(), r.snap_grid_size()), (corner::ALL, 16, Insets::new(4, 4, 4, 4), 1));
    r.set_minimum_size(Some(Dimension::new(30, 30)));
    let parent = Component::panel(BorderLayout::new(0, 0));
    parent.set_layout(None);
    parent.add(r.component());
    let w = show(parent, 400, 400);
    let reset = || r.set_bounds_xywh(50, 50, 100, 80);
    reset();
    let at = |x, y| {
        let l = r.location_in_root();
        Point::new(l.x + x, l.y + y)
    };
    use Cursor::*;
    for (x, y, c) in [(0, 0, ResizeNW), (50, 1, ResizeN), (99, 1, ResizeNE), (98, 40, ResizeE), (98, 78, ResizeSE), (50, 78, ResizeS), (1, 78, ResizeSW), (1, 40, ResizeW), (12, 2, ResizeNW), (17, 2, ResizeN), (50, 40, Default)] {
        flatlaf::swing::input::mouse_moved(w, at(x, y), 0);
        assert_eq!(r.cursor(), c, "{x},{y}");
    }
    for (x, y, pref, bounds) in [(0, 0, "80x70", "70,60 80x70"), (98, 40, "120x80", "50,50 120x80"), (98, 78, "120x90", "50,50 120x90"), (1, 40, "80x80", "70,50 80x80")] {
        reset();
        drag(w, at(x, y), at(x + 20, y + 10));
        assert_eq!((size(r.preferred_size()).as_str(), rect(r.component()).as_str()), (pref, bounds));
    }
    reset();
    drag(w, at(0, 0), at(90, 90));
    assert_eq!(rect(r.component()), "120,100 30x30");
    r.set_snap_grid_size(15);
    r.set_resizable_corners(corner::RIGHT);
    reset();
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    r.add_property_listener(Rc::new(move |_, n, _, v: &Value| if n.ends_with("Resizing") { l.borrow_mut().push((n.to_string(), v.as_int())) }));
    drag(w, at(98, 40), at(118, 40));
    drag(w, at(50, 1), at(50, 20));
    assert_eq!((rect(r.component()).as_str(), log.borrow().len(), log.borrow()[0].1), ("50,50 115x80", 2, Some(corner::RIGHT)));

    let d = flatlaf::swing::window::dialog(Some(w), "Dialog", false);
    make_window_resizable(d).unwrap();
    flatlaf::swing::window::content_pane(d).add(Component::label("text"));
    d.set_bounds_xywh(10, 10, 200, 100);
    flatlaf::swing::window::show(d);
    drag(d, Point::new(199, 99), Point::new(249, 119));
    assert_eq!(rect(d), "10,10 250x120");
    shot(d, "resizable_dialog");
}
