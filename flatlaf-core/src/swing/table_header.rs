//! Table headers (`JTableHeader` and `BasicTableHeaderUI`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::constants::*;
use super::renderer::{self, value_text};
use super::table::{self, SortOrder, TableCellState, TableColumn, AUTO_RESIZE_OFF};
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::laf::input_maps;
use crate::ui::component::{Component, Cursor};
use crate::ui::event::{Event, KeyEventKind, MouseEvent, MouseEventKind};
use crate::util::geom::{Dimension, Rectangle};

/// State of a table header.
pub struct HeaderState {
    table: Component,
    resizing: RefCell<Option<Rc<TableColumn>>>,
    dragged: RefCell<Option<Rc<TableColumn>>>,
    dragged_distance: Cell<i32>,
    mouse_x_offset: Cell<i32>,
    rollover: Cell<Option<usize>>,
    /// selected column (keyboard navigation)
    selected: Cell<Option<usize>>,
    default_renderer: Cell<Option<Component>>,
    pub reordering_allowed: Cell<bool>,
    pub resizing_allowed: Cell<bool>,
    /// whether column was resized or moved since mouse has been pressed
    moved: Cell<bool>,
}

pub(crate) fn init(h: Component, table: Component) {
    h.set_model(Rc::new(HeaderState {
        table,
        resizing: RefCell::new(None),
        dragged: RefCell::new(None),
        dragged_distance: Cell::new(0),
        mouse_x_offset: Cell::new(0),
        rollover: Cell::new(None),
        selected: Cell::new(None),
        default_renderer: Cell::new(None),
        reordering_allowed: Cell::new(true),
        resizing_allowed: Cell::new(true),
        moved: Cell::new(false),
    }));
}

pub(crate) fn dispose(h: Component) {
    if let Some(r) = h.model::<HeaderState>().and_then(|s| s.default_renderer.take()) {
        r.dispose();
    }
}

/// Client property of the header: whether each click of a double click changes the sort order, instead of only the first one.
pub const RESORTS_ON_DOUBLE_CLICK: &str = "JTableHeader.resortsOnDoubleClick";

pub fn state(h: Component) -> Rc<HeaderState> {
    h.model::<HeaderState>().expect("table header state")
}

/// Table of a table header.
pub fn table(h: Component) -> Component {
    state(h).table
}

fn valid(h: Component, c: &RefCell<Option<Rc<TableColumn>>>) -> Option<Rc<TableColumn>> {
    let col = c.borrow().clone()?;
    if table(h).table_columns().iter().any(|c| Rc::ptr_eq(c, &col)) {
        Some(col)
    } else {
        // column was removed (`FlatTableHeaderUI.fixDraggedAndResizingColumns()`)
        *c.borrow_mut() = None;
        None
    }
}
pub fn resizing_column(h: Component) -> Option<Rc<TableColumn>> {
    valid(h, &state(h).resizing)
}
pub fn dragged_column(h: Component) -> Option<Rc<TableColumn>> {
    valid(h, &state(h).dragged)
}
/// View index of the dragged column.
pub fn dragged_index(h: Component) -> Option<usize> {
    let d = dragged_column(h)?;
    table(h).table_columns().iter().position(|c| Rc::ptr_eq(c, &d))
}
pub fn dragged_distance(h: Component) -> i32 {
    state(h).dragged_distance.get()
}
/// Starts dragging of a column (used by tests and tools).
pub fn set_dragged(h: Component, column: Option<usize>, distance: i32) {
    let s = state(h);
    *s.dragged.borrow_mut() = column.and_then(|c| table(h).table_column(c));
    s.dragged_distance.set(distance);
    repaint_all(h);
}
pub fn rollover_column(h: Component) -> Option<usize> {
    state(h).rollover.get()
}
pub fn set_rollover_column(h: Component, c: Option<usize>) {
    if state(h).rollover.replace(c) != c {
        h.repaint();
    }
}
/// Whether the column painted at `x` is the dragged one (`FlatTableHeaderBorder.isDraggedColumn()`).
pub fn is_dragged_column(h: Component, x: i32) -> bool {
    let d = dragged_distance(h);
    d != 0 && dragged_column(h).is_some() && (0..table(h).column_count()).any(|i| header_rect(h, i).x + d == x)
}

fn repaint_all(h: Component) {
    h.repaint();
    table(h).repaint();
}

/// Width used for right-to-left calculations.
fn rtl_width(h: Component) -> i32 {
    let t = table(h);
    if t.prop_int("autoResizeMode") != AUTO_RESIZE_OFF {
        t.width()
    } else {
        h.width()
    }
}

/// `JTableHeader.getHeaderRect()`
pub fn header_rect(h: Component, column: usize) -> Rectangle {
    let cols = table(h).table_columns();
    let ltr = h.is_left_to_right();
    let sum = |c: &[Rc<TableColumn>]| c.iter().map(|c| c.width.get()).sum::<i32>();
    if column >= cols.len() {
        return Rectangle::new(if ltr { h.width() } else { 0 }, 0, 0, h.height());
    }
    let x = if ltr { sum(&cols[..column]) } else { sum(&cols[column + 1..]) };
    Rectangle::new(x, 0, cols[column].width.get(), h.height())
}

pub fn column_at(h: Component, x: i32) -> Option<usize> {
    let x = if h.is_left_to_right() { x } else { rtl_width(h) - x - 1 };
    if x < 0 {
        return None;
    }
    let mut w = 0;
    table(h).table_columns().iter().position(|c| {
        w += c.width.get();
        x < w
    })
}

/// Returns the (configured) renderer of a header cell; the last value is whether it is the default renderer.
pub fn header_renderer(h: Component, column: usize) -> (Component, bool) {
    let t = table(h);
    let focused = h.has_focus() && state(h).selected.get() == Some(column);
    let col = t.table_column(column);
    let value = col.as_ref().map(|c| c.header_value.borrow().clone()).unwrap_or(Value::Null);
    let alignment = col.as_ref().and_then(|c| c.header_alignment.get());
    let custom = col.and_then(|c| c.header_renderer.borrow().clone());
    if let Some(f) = custom {
        let r = f(t, &value, TableCellState { row: None, column, selected: false, focused });
        renderer::attach(r, h);
        return (r, false);
    }
    let r = default_renderer(h);
    r.set_foreground(focused.then(|| ui_manager::get_color("TableHeader.focusCellForeground")).flatten().or(h.foreground()));
    r.set_background(focused.then(|| ui_manager::get_color("TableHeader.focusCellBackground")).flatten().or(h.background()));
    r.set_font(h.font());
    r.set_text(&value_text(&value));
    r.set_prop("horizontalAlignment", alignment.unwrap_or(CENTER));
    let icon = t.row_sorter().and_then(|_| {
        ui_manager::get_icon(match table::column_sort_order(t, column) {
            Some(SortOrder::Ascending) => "Table.ascendingSortIcon",
            Some(SortOrder::Descending) => "Table.descendingSortIcon",
            None => "Table.naturalSortIcon",
        })
    });
    r.set_icon(icon);
    r.set_prop("horizontalTextPosition", LEADING);
    let b = focused.then(|| ui_manager::get_border("TableHeader.focusCellBorder")).flatten();
    r.set_border(b.or_else(|| ui_manager::get_border("TableHeader.cellBorder")));
    (r, true)
}

fn default_renderer(h: Component) -> Component {
    let s = state(h);
    let r = s.default_renderer.get().unwrap_or_else(|| {
        let r = renderer::new_default_renderer();
        r.set_name(Some("TableHeader.renderer"));
        r.set_prop("horizontalAlignment", CENTER);
        r.set_opaque(true);
        s.default_renderer.set(Some(r));
        r
    });
    renderer::attach(r, h);
    r
}

pub fn preferred_size(h: Component) -> Dimension {
    let t = table(h);
    let mut height = 0;
    let mut accommodated = false;
    let mut width = 0;
    for (i, c) in t.table_columns().iter().enumerate() {
        width += c.preferred_width.get();
        let default = c.header_renderer.borrow().is_none();
        if default && accommodated {
            continue;
        }
        let (r, _) = header_renderer(h, i);
        let rh = r.preferred_size().height;
        height = height.max(rh);
        if default && rh > 0 && !value_text(&c.header_value.borrow()).is_empty() {
            accommodated = true;
        }
    }
    Dimension::new(width, height)
}

/// `BasicTableHeaderUI.getBaseline()`
pub fn baseline(h: Component, height: i32) -> i32 {
    let cols = table(h).table_columns();
    cols.iter().enumerate().map(|(i, c)| header_renderer(h, i).0.baseline(c.width.get(), height)).max().unwrap_or(-1)
}

/// Column that is resized if the mouse is pressed at `x`.
fn resizing_column_at(h: Component, x: i32) -> Option<Rc<TableColumn>> {
    let s = state(h);
    if !s.resizing_allowed.get() {
        return None;
    }
    let column = column_at(h, x)?;
    let r = header_rect(h, column);
    if x >= r.x + 3 && x < r.right() - 3 {
        return None;
    }
    let mid = r.x + r.width / 2;
    let index = if h.is_left_to_right() == (x < mid) { column.checked_sub(1)? } else { column };
    table(h).table_column(index).filter(|c| c.resizable.get())
}

fn update_cursor(h: Component, x: i32) {
    let mut resize = resizing_column_at(h, x).is_some();
    let t = table(h);
    if resize && t.prop_int("autoResizeMode") != AUTO_RESIZE_OFF {
        // do not show resize cursor on outer half of the last column because it can not be resized
        if let Some(c) = column_at(h, x).filter(|c| *c == t.column_count() - 1) {
            let r = header_rect(h, c);
            if (x >= r.x + r.width / 2) == h.is_left_to_right() {
                resize = false;
            }
        }
    }
    h.set_cursor(if resize { Cursor::ResizeE } else { Cursor::Default });
}

/// Sets the width while resizing.
fn change_width(h: Component, col: &Rc<TableColumn>, width: i32) {
    let t = table(h);
    let old = col.width.get();
    col.set_width(width);
    if col.width.get() == old {
        return;
    }
    if t.is_table_editing() && !t.stop_cell_editing() {
        t.cancel_cell_editing();
    }
    if t.prop_int("autoResizeMode") == AUTO_RESIZE_OFF {
        col.set_preferred_width(col.width.get());
    }
    if t.parent().is_none() {
        table::layout(t);
    }
    t.invalidate();
    t.revalidate();
    h.revalidate();
    // layout with resizing column distributes the difference to other columns
    t.root().validate();
    repaint_all(h);
}

fn handle_mouse(h: Component, m: &MouseEvent) -> bool {
    let s = state(h);
    let t = s.table;
    let inside = m.x >= 0 && m.y >= 0 && m.x < h.width() && m.y < h.height();
    let update_rollover = || {
        if dragged_column(h).is_none() {
            set_rollover_column(h, if inside { column_at(h, m.x) } else { None });
        }
    };
    match m.kind {
        MouseEventKind::Entered => update_rollover(),
        MouseEventKind::Exited => {
            if dragged_column(h).is_none() {
                set_rollover_column(h, None);
            }
        }
        MouseEventKind::Moved => {
            update_cursor(h, m.x);
            update_rollover();
        }
        MouseEventKind::Pressed if m.is_left() => {
            s.moved.set(false);
            s.dragged_distance.set(0);
            *s.dragged.borrow_mut() = None;
            *s.resizing.borrow_mut() = None;
            if let Some(c) = resizing_column_at(h, m.x) {
                let w = c.width.get();
                s.mouse_x_offset.set(if h.is_left_to_right() { m.x - w } else { m.x + w });
                *s.resizing.borrow_mut() = Some(c);
                s.moved.set(true);
            } else if s.reordering_allowed.get() {
                if let Some(c) = column_at(h, m.x).and_then(|c| t.table_column(c)) {
                    *s.dragged.borrow_mut() = Some(c);
                    s.mouse_x_offset.set(m.x);
                }
            }
            h.repaint();
        }
        MouseEventKind::Dragged => {
            let ltr = h.is_left_to_right();
            if let Some(c) = resizing_column(h) {
                let w = if ltr { m.x - s.mouse_x_offset.get() } else { s.mouse_x_offset.get() - m.x };
                change_width(h, &c, w);
            } else if let Some(i) = dragged_index(h) {
                let distance = m.x - s.mouse_x_offset.get();
                let dir = if distance < 0 { -1 } else { 1 };
                let new = i as i32 + if ltr { dir } else { -dir };
                let mut d = distance;
                if new >= 0 && new < t.column_count() as i32 {
                    let w = t.table_column(new as usize).map(|c| c.width.get()).unwrap_or(0);
                    if distance.abs() > w / 2 {
                        s.mouse_x_offset.set(s.mouse_x_offset.get() + dir * w);
                        d = distance - dir * w;
                        t.move_table_column(i, new as usize);
                    }
                }
                if d.abs() > 0 {
                    s.moved.set(true);
                }
                s.dragged_distance.set(d);
                repaint_all(h);
            }
        }
        MouseEventKind::Released => {
            let clicked = !s.moved.get() && inside && m.is_left();
            s.dragged_distance.set(0);
            *s.dragged.borrow_mut() = None;
            *s.resizing.borrow_mut() = None;
            update_rollover();
            repaint_all(h);
            if clicked && (m.click_count % 2 == 1 || h.client_property_bool(RESORTS_ON_DOUBLE_CLICK, false)) {
                if let Some(c) = column_at(h, m.x) {
                    table::toggle_sort_order(t, c);
                }
            }
        }
        _ => return false,
    }
    true
}

pub fn focus_header(h: Component) {
    let s = state(h);
    if s.selected.get().is_none() {
        s.selected.set(Some(table(h).column_selection().lead().unwrap_or(0)));
    }
    h.request_focus();
    h.repaint();
}

/// Performs an action of `TableHeader.ancestorInputMap`.
pub fn perform_action(h: Component, action: &str) -> bool {
    let s = state(h);
    let t = s.table;
    let n = t.column_count();
    let Some(sel) = s.selected.get().filter(|c| *c < n) else { return action == "focusTable" && focus_table(t) };
    let left = if h.is_left_to_right() { sel.checked_sub(1) } else { Some(sel + 1) }.filter(|c| *c < n);
    let right = if h.is_left_to_right() { Some(sel + 1) } else { sel.checked_sub(1) }.filter(|c| *c < n);
    let select = |c: Option<usize>| {
        if let Some(c) = c {
            s.selected.set(Some(c));
            super::scroll::scroll_rect_to_visible(h, header_rect(h, c));
            h.repaint();
        }
    };
    match action {
        "toggleSortOrder" => table::toggle_sort_order(t, sel),
        "selectColumnToLeft" => select(left),
        "selectColumnToRight" => select(right),
        "moveColumnLeft" | "moveColumnRight" => {
            if let Some(to) = if action == "moveColumnLeft" { left } else { right } {
                t.move_table_column(sel, to);
                select(Some(to));
            }
        }
        "resizeLeft" | "resizeRight" => {
            if let Some(c) = t.table_column(sel) {
                let d = if (action == "resizeRight") == h.is_left_to_right() { 1 } else { -1 };
                *s.resizing.borrow_mut() = Some(c.clone());
                change_width(h, &c, c.width.get() + d);
                *s.resizing.borrow_mut() = None;
            }
        }
        "focusTable" => return focus_table(t),
        _ => return false,
    }
    true
}

fn focus_table(t: Component) -> bool {
    t.request_focus();
    true
}

pub fn handle_event(h: Component, e: &Event) -> bool {
    if !h.is_enabled() || !table(h).is_alive() {
        return false;
    }
    match e {
        Event::Mouse(m) => handle_mouse(h, m),
        Event::Key(k) if k.kind == KeyEventKind::Pressed => input_maps::lookup_action("TableHeader.ancestorInputMap", &k.key_stroke()).is_some_and(|a| perform_action(h, &a)),
        Event::Focus(_) => {
            h.repaint();
            false
        }
        _ => false,
    }
}
