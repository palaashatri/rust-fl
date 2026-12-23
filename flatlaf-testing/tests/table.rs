//! Behavior of tables and table headers.
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::table::{self, *};
use flatlaf::swing::table_header;
use flatlaf::ui::event::{modifiers, Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind::*};
use flatlaf::ui::{dispatch_event, Component, Kind};
use flatlaf::Value;
use flatlaf_testing::scenes::tables;
use std::rc::Rc;

fn key(c: Component, k: &str) -> bool {
    let ks = KeyStroke::parse(k).unwrap();
    dispatch_event(c, &Event::Key(KeyEvent { kind: KeyEventKind::Pressed, key: ks.key, ch: None, modifiers: ks.modifiers, consumed: false }))
}
fn mouse(c: Component, kind: flatlaf::ui::event::MouseEventKind, x: i32, y: i32, modifiers: u32, click_count: i32) {
    let l = c.location_in_root();
    let e = MouseEvent { kind, x, y, window_x: l.x + x, window_y: l.y + y, button: MouseButton::Left, modifiers, click_count, popup_trigger: false };
    dispatch_event(c, &Event::Mouse(e));
}
fn setup() -> (Component, Component) {
    // shortcuts are different on macOS
    flatlaf::util::system_info::set_platform_override(Some(flatlaf::util::system_info::Platform::Linux));
    flatlaf::laf::themes::FlatLightLaf::setup();
    let w = Component::new_raw(Kind::Frame);
    w.set_size(400, 300);
    w.set_layout(None);
    let t = tables::table(20);
    let sp = Component::scroll_pane(t);
    w.add(sp);
    sp.set_bounds_xywh(0, 0, 320, 150);
    w.validate();
    t.request_focus();
    (sp, t)
}
fn sel(t: Component) -> Vec<usize> {
    t.row_selection().indices()
}

#[test]
fn selection() {
    let (_, t) = setup();
    assert_eq!(t.row_height(0), 20);
    mouse(t, Pressed, 5, 45, 0, 1);
    assert_eq!(sel(t), [2]);
    mouse(t, Pressed, 5, 85, modifiers::SHIFT, 1);
    assert_eq!(sel(t), [2, 3, 4]);
    mouse(t, Pressed, 5, 65, modifiers::CTRL, 1);
    assert_eq!(sel(t), [2, 4]);
    mouse(t, Pressed, 5, 5, 0, 1);
    mouse(t, Dragged, 5, 45, 0, 1);
    assert_eq!(sel(t), [0, 1, 2]);
    assert!(key(t, "DOWN"));
    assert_eq!(sel(t), [3]);
    key(t, "shift DOWN");
    assert_eq!(sel(t), [3, 4]);
    key(t, "END");
    assert_eq!(sel(t), [19]);
    assert!(t.parent().unwrap().view_position().y > 0);
    key(t, "ctrl A");
    assert_eq!(sel(t).len(), 20);
    key(t, "HOME");
    key(t, "TAB");
    assert_eq!((t.row_selection().lead(), t.column_selection().lead()), (Some(0), Some(1)));
    key(t, "ENTER");
    assert_eq!((t.row_selection().lead(), t.column_selection().lead()), (Some(1), Some(1)));
}

#[test]
fn editing() {
    let (_, t) = setup();
    mouse(t, Pressed, 5, 5, 0, 1);
    assert!(!t.is_table_editing());
    mouse(t, Pressed, 5, 5, 0, 2);
    assert_eq!(t.editing_cell(), Some((0, 0)));
    let e = t.table_editor_component().unwrap();
    assert_eq!(e.text(), "Item 0");
    e.set_text("changed");
    key(e, "ENTER");
    assert_eq!(t.cell_value(0, 0).as_str(), Some("changed"));
    assert!(!t.is_table_editing());
    // F2 selects all, ESC cancels
    mouse(t, Pressed, 5, 5, 0, 1);
    key(t, "F2");
    let e = t.table_editor_component().unwrap();
    assert_eq!(e.selected_text().as_deref(), Some("changed"));
    e.set_text("other");
    key(t, "ESCAPE");
    assert_eq!(t.cell_value(0, 0).as_str(), Some("changed"));
    // typing starts editing
    dispatch_event(t, &Event::Key(KeyEvent { kind: KeyEventKind::Typed, key: String::new(), ch: Some('x'), modifiers: 0, consumed: false }));
    assert_eq!(t.table_editor_component().unwrap().text(), "changedx");
    assert!(t.has_focus());
    t.stop_cell_editing();
    // booleans toggle with one click
    assert_eq!(t.cell_value(1, 2).as_bool(), Some(false));
    let r = table::cell_rect(t, 1, 2, true);
    mouse(t, Pressed, r.x + r.width / 2, r.y + 10, 0, 1);
    mouse(t, Released, r.x + r.width / 2, r.y + 10, 0, 1);
    assert_eq!(t.cell_value(1, 2).as_bool(), Some(true));
    // invalid numbers are not accepted
    assert!(t.edit_cell_at(1, 1));
    t.table_editor_component().unwrap().set_text("abc");
    assert!(!t.stop_cell_editing());
    t.cancel_cell_editing();
}

#[test]
fn header() {
    let (_, t) = setup();
    t.set_row_sorter(Some(Rc::new(RowSorter::new())));
    let h = t.table_header().unwrap();
    let cw = t.table_column(0).unwrap().width.get();
    let click = |x: i32| {
        mouse(h, Pressed, x, 5, 0, 1);
        mouse(h, Released, x, 5, 0, 1);
    };
    t.row_selection().set_interval(0, 0);
    click(cw + 20);
    assert_eq!(table::column_sort_order(t, 1), Some(SortOrder::Ascending));
    let v: Vec<i32> = (0..20).filter_map(|r| t.cell_value(r, 1).as_int()).collect();
    assert!(v.is_sorted());
    click(cw + 20);
    assert_eq!(table::column_sort_order(t, 1), Some(SortOrder::Descending));
    assert_eq!(t.convert_row_to_model(sel(t)[0]), 0);
    t.set_row_filter(Some(Rc::new(|r| r < 5)));
    assert_eq!(t.row_count(), 5);
    // resize
    h.root().validate();
    let cw = t.table_column(0).unwrap().width.get();
    let total = table::total_width(t);
    mouse(h, Moved, cw, 5, 0, 0);
    assert_eq!(h.cursor(), flatlaf::ui::component::Cursor::ResizeE);
    mouse(h, Pressed, cw, 5, 0, 1);
    mouse(h, Dragged, cw + 25, 5, 0, 1);
    mouse(h, Released, cw + 25, 5, 0, 1);
    assert_eq!(t.table_column(0).unwrap().width.get(), cw + 25);
    assert_eq!(table::total_width(t), total);
    // reorder
    let w = |i| t.table_column(i).unwrap().width.get();
    let x = w(0) + w(1) + 10;
    mouse(h, Pressed, 20, 5, 0, 1);
    mouse(h, Dragged, 20 + w(1) / 2 + 2, 5, 0, 1);
    assert!(table_header::dragged_column(h).is_some());
    mouse(h, Dragged, x, 5, 0, 1);
    mouse(h, Released, x, 5, 0, 1);
    assert_eq!(t.table_column(1).unwrap().model_index.max(t.table_column(2).unwrap().model_index), 2);
    assert_ne!(t.table_column(0).unwrap().model_index, 0);
    assert_eq!(t.table_model().value_at(0, 0).as_str(), Some("Item 0"));
    let _: Value = t.cell_value(0, 0);
}
