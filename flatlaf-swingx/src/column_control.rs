//! Button that controls the visible columns of a table (`ColumnControlButton`).

use std::cell::RefCell;
use std::rc::Rc;

use flatlaf::swing::constants::HORIZONTAL;
use flatlaf::swing::renderer::value_text;
use flatlaf::swing::scroll::{ALWAYS, AS_NEEDED, UPPER_LEFT_CORNER, UPPER_RIGHT_CORNER};
use flatlaf::swing::table::{self, TableColumn, AUTO_RESIZE_OFF};
use flatlaf::swing::table_header;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::{ui_manager, Component, Insets, Value};

const HANDLER_KEY: &str = "__flatlaf.swingx.columnControl";

/// Columns of a table including the invisible ones.
struct Columns {
    table: Component,
    all: RefCell<Vec<Rc<TableColumn>>>,
    /// index in the model of columns that the user can not hide
    not_hideable: RefCell<Vec<usize>>,
}

const COLUMNS_KEY: &str = "__flatlaf.swingx.columns";

fn columns(table: Component) -> Rc<Columns> {
    if let Value::Object(o) = table.client_property(COLUMNS_KEY) {
        if let Ok(c) = o.downcast::<Columns>() {
            c.sync();
            return c;
        }
    }
    let c = Rc::new(Columns { table, all: RefCell::new(table.table_columns()), not_hideable: RefCell::default() });
    table.put_client_property(COLUMNS_KEY, Value::Object(c.clone()));
    c
}
/// Must be invoked after columns were created for another model.
pub(crate) fn forget_columns(table: Component) {
    table.put_client_property(COLUMNS_KEY, Value::Null);
}
/// All columns including the hidden ones.
pub(crate) fn all_columns(table: Component) -> Vec<Rc<TableColumn>> {
    columns(table).all.borrow().clone()
}
pub(crate) fn is_column_visible(table: Component, c: &Rc<TableColumn>) -> bool {
    columns(table).is_visible(c)
}
pub(crate) fn set_column_visible(table: Component, c: &Rc<TableColumn>, visible: bool) {
    columns(table).set_visible(c, visible);
}
pub(crate) fn is_column_hideable(table: Component, model_column: usize) -> bool {
    !columns(table).not_hideable.borrow().contains(&model_column)
}
pub(crate) fn set_column_hideable(table: Component, model_column: usize, hideable: bool) {
    let c = columns(table);
    let mut n = c.not_hideable.borrow_mut();
    n.retain(|i| *i != model_column);
    if !hideable {
        n.push(model_column);
    }
}

impl Columns {
    /// Takes over added, removed and moved columns.
    fn sync(&self) {
        let visible = self.table.table_columns();
        let mut all = self.all.borrow_mut();
        for c in &visible {
            if !all.iter().any(|x| Rc::ptr_eq(x, c)) {
                all.push(c.clone());
            }
        }
        // use order of visible columns
        let mut it = visible.iter();
        for c in all.iter_mut() {
            if visible.iter().any(|x| Rc::ptr_eq(x, c)) {
                if let Some(v) = it.next() {
                    *c = v.clone();
                }
            }
        }
    }
    fn is_visible(&self, c: &Rc<TableColumn>) -> bool {
        self.table.table_columns().iter().any(|x| Rc::ptr_eq(x, c))
    }
    fn set_visible(&self, c: &Rc<TableColumn>, visible: bool) {
        self.sync();
        let columns: Vec<_> = self.all.borrow().iter().filter(|x| if Rc::ptr_eq(x, c) { visible } else { self.is_visible(x) }).cloned().collect();
        // the last column can not be hidden
        if !columns.is_empty() {
            self.table.set_table_columns(columns);
        }
    }
    fn pack(&self, column: usize) {
        pack_column(self.table, column, PACK_MARGIN);
    }
    fn popup(self: &Rc<Self>) -> Component {
        self.sync();
        let text = |key: &str, default: &str| ui_manager::get_string(key).unwrap_or_else(|| default.to_string());
        let popup = Component::new_popup_menu();
        let not_hideable = self.not_hideable.borrow().clone();
        for c in self.all.borrow().iter().filter(|c| !not_hideable.contains(&c.model_index)) {
            let item = Component::check_box_menu_item(&value_text(&c.header_value.borrow()), self.is_visible(c));
            let (this, c) = (self.clone(), c.clone());
            item.on_action(move |i| this.set_visible(&c, i.is_selected()));
            popup.add(item);
        }
        if self.table.client_property_bool(crate::table::HIDE_ACTIONS, false) {
            popup.set_left_to_right_tree(self.table.is_left_to_right());
            return popup;
        }
        popup.add(Component::separator(HORIZONTAL));

        let scroll = Component::check_box_menu_item(&text("JXTable.column.horizontalScroll", "Horizontal Scroll"), self.table.prop_int("autoResizeMode") == AUTO_RESIZE_OFF);
        let this = self.clone();
        scroll.on_action(move |i| set_horizontal_scroll_enabled(this.table, i.is_selected()));
        popup.add(scroll);

        let pack_all = Component::menu_item(&text("JXTable.column.packAll", "Pack All Columns"));
        let this = self.clone();
        pack_all.on_action(move |_| (0..this.table.table_columns().len()).for_each(|i| this.pack(i)));
        popup.add(pack_all);

        let selected = self.table.column_selection().lead().filter(|_| self.table.row_selection().lead().is_some());
        let pack = Component::menu_item(&text("JXTable.column.packSelected", "Pack Selected Column"));
        pack.set_enabled(selected.is_some());
        let this = self.clone();
        pack.on_action(move |_| {
            if let Some(i) = selected {
                this.pack(i);
            }
        });
        popup.add(pack);
        popup.set_left_to_right_tree(self.table.is_left_to_right());
        popup
    }
}

pub(crate) const PACK_MARGIN: i32 = 4;
const RESIZE_MODE_KEY: &str = "__flatlaf.swingx.resizeMode";

/// Whether the table is as wide as its columns and can be scrolled horizontally.
/// Columns are widened if there is space left.
pub(crate) fn set_horizontal_scroll_enabled(t: Component, enabled: bool) {
    let mode = t.prop_int("autoResizeMode");
    if enabled == (mode == AUTO_RESIZE_OFF) {
        return;
    }
    if enabled {
        t.put_client_property(RESIZE_MODE_KEY, mode);
        t.set_prop("autoResizeMode", AUTO_RESIZE_OFF);
    } else {
        t.set_prop("autoResizeMode", t.client_property(RESIZE_MODE_KEY).as_int().unwrap_or(table::AUTO_RESIZE_SUBSEQUENT_COLUMNS));
    }
    t.set_table_fills_viewport_width(enabled);
}

/// Sets the width of a column to the largest preferred width of its cells and its header.
/// The unscaled margin is added at both sides.
pub(crate) fn pack_column(t: Component, column: usize, margin: i32) {
    if let Some(c) = t.table_column(column) {
        let mut w = t.table_header().map_or(0, |h| table_header::header_renderer(h, column).0.preferred_size().width);
        for row in 0..t.row_count() {
            w = w.max(table::prepare_renderer(t, row, column).preferred_size().width);
        }
        let w = w + flatlaf::util::ui_scale::scale(2 * margin);
        c.set_preferred_width(w);
        c.set_width(w);
        t.revalidate();
        t.repaint();
    }
}

/// Shows or removes a button, in the upper trailing corner of the scroll pane of a table, that
/// opens a popup menu to show or hide columns (`JXTable.setColumnControlVisible()`).
pub fn set_column_control_visible(table: Component, visible: bool) {
    let Some(sp) = table.parent().and_then(|vp| vp.parent()) else { return };
    let corner = if table.is_left_to_right() { UPPER_RIGHT_CORNER } else { UPPER_LEFT_CORNER };
    if !visible {
        sp.set_corner(corner, None);
        sp.set_prop("verticalScrollBarPolicy", AS_NEEDED);
        table.put_client_property(HANDLER_KEY, Value::Null);
        return;
    }
    if !table.client_property(HANDLER_KEY).is_null() {
        return;
    }
    table.put_client_property(HANDLER_KEY, true);

    let button = Component::button("");
    button.set_icon(ui_manager::get_icon("ColumnControlButton.actionIcon"));
    button.set_name(Some("ColumnControlButton"));
    button.set_prop("margin", Insets::new(1, 2, 2, 1));
    button.set_focusable(false);
    flatlaf::ui::add_event_handler(
        button,
        Rc::new(move |b, e| {
            if let Event::Mouse(e) = e {
                if e.kind == MouseEventKind::Pressed && e.is_left() && b.is_enabled() {
                    let popup = columns(table).popup();
                    let w = popup.preferred_size().width;
                    popup.show_popup(b, if b.is_left_to_right() { b.width() - w } else { 0 }, b.height());
                }
            }
            false
        }),
    );
    sp.set_prop("verticalScrollBarPolicy", ALWAYS);
    sp.set_corner(corner, Some(button));
}
