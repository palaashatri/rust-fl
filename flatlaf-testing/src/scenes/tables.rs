use super::range::sized;
use super::*;
use flatlaf::swing::table::*;
use flatlaf::swing::table_header;
use flatlaf::util::geom::{Dimension, Rectangle};

/// Creates a table with example data.
pub fn table(rows: usize) -> Component {
    let data = (0..rows)
        .map(|i| vec![Value::str(format!("Item {i}").as_str()), Value::Int((i * 37 % 50) as i32), Value::Bool(i % 2 == 0), Value::str(format!("Text {}", (b'A' + (i % 26) as u8) as char).as_str())])
        .collect();
    let m = DefaultTableModel::new(&["Name", "Count", "Flag", "Description"], data).with_classes(&[ColumnClass::Object, ColumnClass::Number, ColumnClass::Boolean, ColumnClass::Object]);
    Component::table(Rc::new(m))
}
fn tsp(t: Component, w: i32, h: i32) -> Component {
    sized(Component::scroll_pane(t), w, h)
}
fn select(t: Component, a: usize, b: usize) {
    t.row_selection().set_interval(a, b);
}
fn select_cols(t: Component, a: usize, b: usize) {
    t.column_selection().set_interval(a, b);
}
fn grid(t: Component, h: bool, v: bool) {
    t.set_prop("showHorizontalLines", h);
    t.set_prop("showVerticalLines", v);
    if h && v {
        t.set_prop("intercellSpacing", Value::Dimension(Dimension::new(1, 1)));
    }
}
fn cells(t: Component) {
    t.set_prop("columnSelectionAllowed", true);
}
pub fn rtl(c: Component) {
    c.set_left_to_right(false);
}

pub fn add(s: &mut Scenes) {
    s.put("table", table(4));
    s.put("table-empty", table(0));
    let t = table(5);
    select(t, 1, 2);
    s.put("table-sel", t);
    let t = table(5);
    select(t, 1, 2);
    select_cols(t, 1, 1);
    focus(t);
    s.put("table-sel-focused", t);
    let t = table(5);
    select(t, 1, 1);
    select_cols(t, 1, 1);
    focus(t);
    s.put("table-one", t);
    let t = table(5);
    grid(t, true, true);
    select(t, 1, 2);
    focus(t);
    s.put("table-grid", t);
    let t = table(5);
    grid(t, true, true);
    s.put("table-grid-sp", tsp(t, 300, 200));
    let t = table(20);
    grid(t, false, true);
    s.put("table-vlines-sp", tsp(t, 300, 150));
    let t = table(5);
    grid(t, true, false);
    rtl(t);
    rtl(t.table_header().unwrap());
    let p = tsp(t, 300, 150);
    rtl(p);
    s.put("table-rtl", p);
    let t = table(5);
    t.set_enabled(false);
    select(t, 1, 2);
    s.put("table-disabled", t);
    let t = table(6);
    style(t, "selectionArc:10; selectionInsets:1,2,1,2");
    select(t, 1, 3);
    focus(t);
    s.put("table-arc", t);
    let t = table(6);
    style(t, "selectionArc:10");
    cells(t);
    select(t, 1, 3);
    select_cols(t, 1, 2);
    focus(t);
    s.put("table-arc-cells", t);
    let t = table(6);
    style(t, "selectionArc:10; selectionInsets:0,1,0,1");
    cells(t);
    t.set_prop("rowSelectionAllowed", false);
    select_cols(t, 1, 2);
    s.put("table-arc-cols", t);
    let t = table(6);
    style(t, "selectionArc:10; selectionInsets:1,1,1,1");
    cells(t);
    select(t, 1, 3);
    select_cols(t, 1, 2);
    rtl(t);
    s.put("table-arc-rtl", t);
    let t = table(5);
    select(t, 1, 2);
    s.put("table-alt", tsp(t, 300, 250));
    let t = table(5);
    style(t, "selectionArc:16; selectionInsets:1,3,1,3");
    select(t, 3, 3);
    focus(t);
    s.put("table-alt-arc", tsp(t, 300, 250));
    let t = table(5);
    style(t, "rowHeight:30; cellMargins:2,10,2,10; showHorizontalLines:true; showVerticalLines:true; gridColor:#f00; intercellSpacing:3,3; selectionBackground:#0f0; selectionInactiveBackground:#0ff; selectionForeground:#00f; font:+4 bold; showTrailingVerticalLine:true; background:#ffd");
    select(t, 1, 2);
    s.put("table-styled", tsp(t, 300, 220));
    let t = table(5);
    t.set_row_sorter(Some(Rc::new(RowSorter::new())));
    toggle_sort_order(t, 1);
    s.put("table-sorted", tsp(t, 300, 150));
    for x in ["left", "top", "bottom"] {
        let t = table(3);
        t.set_row_sorter(Some(Rc::new(RowSorter::new())));
        toggle_sort_order(t, 0);
        toggle_sort_order(t, 0);
        style(t.table_header().unwrap(), &format!("sortIconPosition:{x}"));
        s.put(&format!("table-sorted-{x}"), tsp(t, 300, 120));
    }
    let t = table(5);
    t.set_row_sorter(Some(Rc::new(RowSorter::new())));
    toggle_sort_order(t, 1);
    style(t.table_header().unwrap(), "height:40; cellMargins:1,10,1,10; separatorColor:#f00; bottomSeparatorColor:#00f; showTrailingVerticalLine:true; sortIconColor:#0a0; arrowType:triangle; background:#ffe; foreground:#090; font:bold");
    s.put("table-header-styled", tsp(t, 300, 150));
    let t = table(5);
    t.set_prop("autoResizeMode", AUTO_RESIZE_OFF);
    t.table_column(0).unwrap().set_preferred_width(40);
    s.put("table-off", tsp(t, 320, 150));
    let t = table(5);
    t.set_prop("autoResizeMode", AUTO_RESIZE_OFF);
    rtl(t);
    rtl(t.table_header().unwrap());
    let p = tsp(t, 320, 150);
    rtl(p);
    s.put("table-off-rtl", p);
    let t = table(5);
    t.set_row_height(1, 40);
    t.set_row_height(3, 10);
    select(t, 3, 3);
    s.put("table-heights", t);
    let t = table(5);
    grid(t, true, true);
    let p = tsp(t, 300, 150);
    p.set_bounds(Rectangle::new(0, 0, 300, 150));
    p.validate();
    table_header::set_dragged(t.table_header().unwrap(), Some(1), 20);
    s.put("table-dragged", p);
    let t = table(5);
    t.table_column(1).unwrap().set_max_width(50);
    t.table_column(2).unwrap().set_preferred_width(150);
    s.put("table-widths", tsp(t, 320, 150));
    let t = table(5);
    t.set_prop("fillsViewportHeight", true);
    let p = tsp(t, 300, 200);
    style(p, "arc:20");
    s.put("table-sp-arc", p);
    let p = tsp(table(3), 200, 150);
    p.set_header_view("COLUMN_HEADER", None);
    s.put("table-nohdr", p);
}
