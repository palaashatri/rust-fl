//! Table with additional features (`JXTable`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::constants::{LEADING, RIGHT};
use flatlaf::swing::renderer::{self, value_text};
use flatlaf::swing::table::{self, ColumnClass, RowSorter, SortOrder, TableCellState, TableModel};
use flatlaf::swing::table_header;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::{Component, Dimension, Value};

use crate::calendar::format_date;
use crate::column_control::{pack_column, set_column_control_visible, set_horizontal_scroll_enabled};
use crate::date_picker::DateCell;
use crate::highlighter::{ComponentAdapter, Highlighter, Highlighters};

pub(crate) struct Data {
    highlighters: Highlighters,
    rollover_enabled: Cell<bool>,
    rollover: Cell<Option<(usize, usize)>>,
    visible_rows: Cell<usize>,
    visible_columns: Cell<Option<usize>>,
    column_control: Cell<bool>,
    /// sets fields of the adapter for nodes of a tree table
    #[allow(clippy::type_complexity)]
    pub adapter_hook: RefCell<Option<Rc<dyn Fn(&mut ComponentAdapter)>>>,
}

component_type! {
    /// A table (`JXTable`) with highlighters, a button to show and hide columns, and
    /// better initial column widths. Rows can be sorted by default.
    JXTable, Data
}

impl JXTable {
    pub fn new(model: Rc<dyn TableModel>) -> JXTable {
        let c = Component::table(model);
        c.set_prop("fillsViewportHeight", true);
        let t = JXTable::attach(
            c,
            Data {
                highlighters: Highlighters::default(),
                rollover_enabled: Cell::new(true),
                rollover: Cell::new(None),
                visible_rows: Cell::new(20),
                visible_columns: Cell::new(None),
                column_control: Cell::new(false),
                adapter_hook: RefCell::new(None),
            },
        );
        for (class, alignment) in [(ColumnClass::Object, LEADING), (ColumnClass::Number, RIGHT)] {
            let r = renderer::new_default_renderer();
            r.set_prop("horizontalAlignment", alignment);
            c.set_default_table_renderer(
                class,
                Some(Rc::new(move |t, value, st| {
                    table::configure_default_renderer(r, t, value, st, class);
                    r.set_text(&cell_text(value, class));
                    r
                })),
            );
            c.on_dispose(move || r.dispose());
        }
        c.set_table_cell_decorator(Some(Rc::new(|c, r, st| {
            if let Some(t) = JXTable::of(c) {
                t.data.highlighters.apply(r, &t.adapter(st));
            }
        })));
        c.set_table_scroll_pane_hook(Some(Rc::new(move |_| {
            if let Some(t) = JXTable::of(c).filter(|t| t.data.column_control.get()) {
                set_column_control_visible(t.component, true);
            }
        })));
        flatlaf::ui::add_event_handler(
            c,
            Rc::new(|c, e| {
                if let (Event::Mouse(m), Some(t)) = (e, JXTable::of(c)) {
                    let cell = match m.kind {
                        MouseEventKind::Exited => None,
                        _ => table::cell_at(c, flatlaf::Point::new(m.x, m.y)),
                    };
                    t.set_rollover(cell);
                }
                false
            }),
        );
        t.set_sortable(true);
        t.init_columns();
        t
    }

    /// Sets the model, creates the columns and initializes their widths.
    pub fn set_table_model(&self, m: Rc<dyn TableModel>) {
        self.component.set_table_model(m);
        self.init_columns();
    }
    /// `ColumnFactory.configureColumnWidths()`
    fn init_columns(&self) {
        if let Some(h) = self.component.table_header() {
            for (i, c) in self.component.table_columns().iter().enumerate() {
                c.set_preferred_width(table_header::header_renderer(h, i).0.preferred_size().width.max(75));
            }
        }
        self.update_viewport_size();
    }
    fn update_viewport_size(&self) {
        let n = self.data.visible_columns.get().unwrap_or(usize::MAX);
        let w = self.component.table_columns().iter().take(n).map(|c| c.preferred_width.get()).sum();
        let h = self.data.visible_rows.get() as i32 * self.component.prop_int("rowHeight");
        self.component.set_preferred_scrollable_viewport_size(Dimension::new(w, h));
    }
    /// Number of rows used for the preferred size of an enclosing scroll pane.
    pub fn set_visible_row_count(&self, rows: usize) {
        self.data.visible_rows.set(rows);
        self.update_viewport_size();
        self.component.revalidate();
    }
    /// Number of columns used for the preferred size of an enclosing scroll pane; `None` for all.
    pub fn set_visible_column_count(&self, columns: Option<usize>) {
        self.data.visible_columns.set(columns);
        self.update_viewport_size();
        self.component.revalidate();
    }

    //---- columns ----

    /// Shows a button, above the vertical scroll bar, that opens a popup menu to show or hide columns.
    pub fn set_column_control_visible(&self, visible: bool) {
        self.data.column_control.set(visible);
        set_column_control_visible(self.component, visible);
    }
    pub fn is_column_control_visible(&self) -> bool {
        self.data.column_control.get()
    }
    /// Shows a horizontal scroll bar if the columns do not fit into the viewport.
    pub fn set_horizontal_scroll_enabled(&self, enabled: bool) {
        set_horizontal_scroll_enabled(self.component, enabled);
    }
    pub fn is_horizontal_scroll_enabled(&self) -> bool {
        self.component.prop_int("autoResizeMode") == table::AUTO_RESIZE_OFF
    }
    /// Sets the width of a column so that its header and all its cells fit.
    pub fn pack_column(&self, column: usize) {
        pack_column(self.component, column);
        self.update_viewport_size();
    }
    pub fn pack_all(&self) {
        (0..self.component.column_count()).for_each(|i| self.pack_column(i));
    }
    /// Packs the column that has the focus.
    pub fn pack_selected(&self) {
        if let Some(i) = self.component.column_selection().lead() {
            self.pack_column(i);
        }
    }

    //---- sorting ----

    /// Whether the user can sort rows. Disabling it restores the order of the model.
    pub fn set_sortable(&self, sortable: bool) {
        if sortable != self.is_sortable() {
            self.component.set_row_sorter(sortable.then(|| Rc::new(RowSorter::new())));
        }
    }
    pub fn is_sortable(&self) -> bool {
        self.component.row_sorter().is_some()
    }
    pub fn set_sort_order(&self, column: usize, order: SortOrder) {
        self.component.set_sort_keys(vec![(self.component.convert_column_to_model(column), order)]);
    }
    /// Sort order of a column; `None` if the rows are not sorted by the column.
    pub fn sort_order(&self, column: usize) -> Option<SortOrder> {
        table::column_sort_order(self.component, column)
    }
    pub fn toggle_sort_order(&self, column: usize) {
        table::toggle_sort_order(self.component, column);
    }
    /// Restores the order of the model.
    pub fn reset_sort_order(&self) {
        self.component.set_sort_keys(Vec::new());
    }

    //---- cells ----

    pub fn set_editable(&self, editable: bool) {
        self.component.set_table_editable(editable);
    }
    pub fn is_editable(&self) -> bool {
        self.component.is_table_editable()
    }
    pub fn set_show_grid(&self, horizontal_lines: bool, vertical_lines: bool) {
        self.component.set_prop("showHorizontalLines", horizontal_lines);
        self.component.set_prop("showVerticalLines", vertical_lines);
    }
    /// Text shown in a cell.
    pub fn string_at(&self, row: usize, column: usize) -> String {
        let class = self.component.table_model().column_class(self.component.convert_column_to_model(column));
        cell_text(&self.component.cell_value(row, column), class)
    }

    //---- highlighters ----

    pub fn set_highlighters(&self, highlighters: Vec<Highlighter>) {
        *self.data.highlighters.list.borrow_mut() = highlighters;
        self.component.repaint();
    }
    pub fn add_highlighter(&self, h: Highlighter) {
        self.data.highlighters.list.borrow_mut().push(h);
        self.component.repaint();
    }
    pub fn highlighters(&self) -> Vec<Highlighter> {
        self.data.highlighters.list.borrow().clone()
    }
    fn adapter(&self, st: TableCellState) -> ComponentAdapter {
        let c = self.component;
        let row = st.row.unwrap_or(0);
        let mut a = ComponentAdapter {
            component: c,
            row,
            column: st.column,
            selected: st.selected,
            focused: st.focused,
            editable: c.is_cell_editable(row, st.column),
            hierarchical: false,
            leaf: true,
            expanded: false,
            depth: 0,
            rollover: self.data.rollover.get(),
            value: c.cell_value(row, st.column),
        };
        let hook = self.data.adapter_hook.borrow().clone();
        if let Some(f) = hook {
            f(&mut a);
        }
        a
    }

    /// Whether the row and column at the mouse location are available to highlighters.
    pub fn set_rollover_enabled(&self, enabled: bool) {
        self.data.rollover_enabled.set(enabled);
        self.set_rollover(None);
    }
    /// Row and column at the mouse location.
    pub fn rollover(&self) -> Option<(usize, usize)> {
        self.data.rollover.get()
    }
    fn set_rollover(&self, cell: Option<(usize, usize)>) {
        let cell = cell.filter(|_| self.data.rollover_enabled.get());
        if self.data.rollover.replace(cell) != cell && !self.data.highlighters.list.borrow().is_empty() {
            self.component.repaint();
        }
    }
    pub(crate) fn set_adapter_hook(&self, f: impl Fn(&mut ComponentAdapter) + 'static) {
        *self.data.adapter_hook.borrow_mut() = Some(Rc::new(f));
    }
}

/// Numbers have grouping separators and dates use the medium format.
pub(crate) fn cell_text(value: &Value, class: ColumnClass) -> String {
    if let Some(d) = value.as_object::<DateCell>() {
        return format_date("MMM d, yyyy", d.0);
    }
    match (class, value) {
        (ColumnClass::Number, Value::Int(i)) => group_digits(&i.to_string()),
        (ColumnClass::Number, Value::Float(f)) => {
            // at most 3 fraction digits
            let s = format!("{f:.3}");
            let s = s.trim_end_matches('0').trim_end_matches('.');
            let (i, frac) = s.split_once('.').map_or((s, None), |(i, f)| (i, Some(f)));
            group_digits(i) + &frac.map(|f| format!(".{f}")).unwrap_or_default()
        }
        _ => value_text(value),
    }
}

/// Inserts separators between groups of three digits.
pub(crate) fn group_digits(s: &str) -> String {
    let (sign, digits) = s.strip_prefix('-').map_or(("", s), |d| ("-", d));
    let mut r = String::from(sign);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            r.push(',');
        }
        r.push(c);
    }
    r
}
