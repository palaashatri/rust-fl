//! Table with additional features (`JXTable`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::constants::{LEADING, RIGHT};
use flatlaf::swing::renderer::{self, value_text};
use flatlaf::swing::table_header::RESORTS_ON_DOUBLE_CLICK;
use flatlaf::ui::focus;
use flatlaf::swing::table::{self, ColumnClass, RowSorter, SortOrder, TableCellState, TableModel};
use flatlaf::{Component, Dimension, Value};

use crate::calendar::format_date;
use crate::column::{self, ColumnData, ColumnFactory, TableColumnExt};
use crate::column_control::{forget_columns, pack_column, set_column_control_visible, set_horizontal_scroll_enabled};
use crate::date_picker::DateCell;
use crate::filters::{RowEntry, RowFilter};
use crate::highlighter::{ComponentAdapter, Highlighter, Highlighters};
use crate::renderer::{table_context, table_renderer, ComponentProvider};
use crate::rollover::{self, Rollover};

const AUTO_STARTS_EDIT: &str = "JTable.autoStartsEdit";
pub(crate) const HIDE_ACTIONS: &str = "__flatlaf.swingx.hideColumnControlActions";

thread_local! {
    static FOCUS_LISTENER: Cell<bool> = const { Cell::new(false) };
}

/// Stops editing if the focus moves from an editor to a component outside the table, but in the same window.
fn install_focus_listener() {
    if FOCUS_LISTENER.replace(true) {
        return;
    }
    focus::add_focus_listener(Rc::new(|old, new| {
        let (Some(old), Some(new)) = (old.filter(|c| c.is_alive()), new) else { return };
        let mut c = Some(old);
        while let Some(x) = c {
            if let Some(t) = JXTable::of(x).filter(|t| t.is_table_editing()) {
                let outside = x != new && !x.is_ancestor_of(new) && x.window() == new.window();
                if outside && t.is_terminate_edit_on_focus_lost() && !t.stop_cell_editing() {
                    t.cancel_cell_editing();
                }
                return;
            }
            c = x.parent();
        }
    }));
}

pub(crate) struct Data {
    highlighters: Highlighters,
    rollover: Rc<Rollover>,
    /// additional properties of columns, by index in the model
    pub ext: RefCell<HashMap<usize, Rc<ColumnData>>>,
    providers: RefCell<HashMap<ColumnClass, Rc<dyn ComponentProvider>>>,
    factory: RefCell<Rc<dyn ColumnFactory>>,
    cycle: RefCell<Vec<Option<SortOrder>>>,
    filter: RefCell<Option<RowFilter>>,
    visible_rows: Cell<usize>,
    visible_columns: Cell<Option<usize>>,
    column_control: Cell<bool>,
    keep_order_on_updates: Cell<bool>,
    keep_editing_on_focus_lost: Cell<bool>,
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
        let rollover = Rollover::new(true);
        let t = JXTable::attach(
            c,
            Data {
                highlighters: Highlighters::default(),
                rollover: rollover.clone(),
                ext: RefCell::default(),
                providers: RefCell::default(),
                factory: RefCell::new(column::default_factory()),
                cycle: RefCell::default(),
                filter: RefCell::default(),
                visible_rows: Cell::new(20),
                visible_columns: Cell::new(None),
                column_control: Cell::new(false),
                keep_order_on_updates: Cell::new(false),
                keep_editing_on_focus_lost: Cell::new(false),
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
                let Some(r) = r else { return t.data.highlighters.reset() };
                let a = t.adapter(st);
                let ext = t.data.ext.borrow().get(&a.model_column()).cloned();
                let extra = ext.map(|e| e.highlighters.borrow().clone()).unwrap_or_default();
                t.data.highlighters.apply_with(r, &a, &extra);
            }
        })));
        c.set_table_scroll_pane_hook(Some(Rc::new(move |_| {
            if let Some(t) = JXTable::of(c).filter(|t| t.data.column_control.get()) {
                set_column_control_visible(t.component, true);
            }
        })));
        rollover::install(
            c,
            rollover,
            |c, x, y| table::cell_at(c, flatlaf::Point::new(x, y)),
            |c, (row, column)| {
                let p = JXTable::of(c)?.provider(column)?;
                let st = TableCellState { row: Some(row), column, selected: c.is_cell_selected(row, column), focused: false };
                Some((p, table_context(c, &c.cell_value(row, column), st)))
            },
        );
        crate::find::install(c);
        c.on_change(|c| {
            // a cell was edited
            if let Some(t) = JXTable::of(c).filter(|t| t.is_sorts_on_updates()) {
                t.sort();
            }
        });
        install_focus_listener();
        t.set_sortable(true);
        t.init_columns();
        t
    }

    /// Sets the model, creates the columns and initializes their widths.
    pub fn set_table_model(&self, m: Rc<dyn TableModel>) {
        self.component.set_table_model(m);
        self.init_columns();
    }
    fn init_columns(&self) {
        forget_columns(self.component);
        self.data.ext.borrow_mut().clear();
        self.data.filter.take();
        let f = self.data.factory.borrow().clone();
        for i in 0..self.component.table_model().column_count() {
            if let Some(c) = self.column_ext(i) {
                f.configure_column(self, &c);
            }
        }
        for (i, c) in self.component.table_columns().iter().enumerate() {
            let w = f.column_width(self, i);
            c.set_preferred_width(w);
        }
        self.update_viewport_size();
    }
    /// Configures columns and their widths. Existing columns are configured again.
    pub fn set_column_factory(&self, f: Rc<dyn ColumnFactory>) {
        *self.data.factory.borrow_mut() = f;
        self.init_columns();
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

    /// Additional properties of a column (index in the model), also if it is hidden.
    pub fn column_ext(&self, model_column: usize) -> Option<TableColumnExt> {
        TableColumnExt::new(self, model_column)
    }
    /// All columns including the hidden ones.
    pub fn columns_ext(&self) -> Vec<TableColumnExt> {
        crate::column_control::all_columns(self.component).iter().filter_map(|c| self.column_ext(c.model_index)).collect()
    }
    pub(crate) fn column_data(&self) -> &RefCell<HashMap<usize, Rc<ColumnData>>> {
        &self.data.ext
    }
    pub(crate) fn column_factory(&self) -> Rc<dyn ColumnFactory> {
        self.data.factory.borrow().clone()
    }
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
        let margin = self.data.factory.borrow().pack_margin();
        pack_column(self.component, column, margin);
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

    /// Changes the order of the columns. Columns whose title is not in the list are moved to the end.
    pub fn set_column_sequence(&self, titles: &[&str]) {
        let mut rest = self.component.table_columns();
        let mut columns = Vec::new();
        for t in titles {
            if let Some(i) = rest.iter().position(|c| renderer::value_text(&c.header_value.borrow()) == *t) {
                columns.push(rest.remove(i));
            }
        }
        columns.append(&mut rest);
        self.component.set_table_columns(columns);
    }
    /// Space between columns.
    pub fn column_margin(&self) -> i32 {
        self.component.prop("intercellSpacing").as_dimension().map_or(0, |d| d.width)
    }
    pub fn set_column_margin(&self, margin: i32) {
        let height = self.component.prop("intercellSpacing").as_dimension().map_or(0, |d| d.height);
        self.component.set_prop("intercellSpacing", Dimension::new(margin, height));
        self.component.revalidate();
        self.component.repaint();
    }
    /// Whether the menu of the column control contains actions, e.g. to pack columns, and not only the columns.
    pub fn is_column_control_actions_visible(&self) -> bool {
        !self.component.client_property_bool(HIDE_ACTIONS, false)
    }
    pub fn set_column_control_actions_visible(&self, visible: bool) {
        self.component.put_client_property(HIDE_ACTIONS, if visible { Value::Null } else { Value::Bool(true) });
    }

    //---- sorting ----

    /// Whether rows are sorted and filtered again if a cell was edited. Default is `true`.
    pub fn is_sorts_on_updates(&self) -> bool {
        !self.data.keep_order_on_updates.get()
    }
    pub fn set_sorts_on_updates(&self, v: bool) {
        self.data.keep_order_on_updates.set(!v);
    }
    /// Sorts and filters the rows again, e.g. after values in the model were changed.
    pub fn sort(&self) {
        if let Some(s) = self.component.row_sorter() {
            self.component.set_sort_keys(s.sort_keys());
        }
    }
    /// The (visible) column by which the rows are sorted first.
    pub fn sorted_column(&self) -> Option<usize> {
        (0..self.component.column_count()).find(|i| self.sort_order(*i).is_some())
    }
    /// Whether each click of a double click on a column header changes the sort order. By default, only the first one does.
    pub fn is_resorts_on_double_click(&self) -> bool {
        self.component.table_header().is_some_and(|h| h.client_property_bool(RESORTS_ON_DOUBLE_CLICK, false))
    }
    pub fn set_resorts_on_double_click(&self, v: bool) {
        if let Some(h) = self.component.table_header() {
            h.put_client_property(RESORTS_ON_DOUBLE_CLICK, v);
        }
    }

    /// Whether the user can sort rows. Disabling it restores the order of the model.
    pub fn set_sortable(&self, sortable: bool) {
        if sortable != self.is_sortable() {
            self.component.set_row_sorter(sortable.then(|| Rc::new(RowSorter::new())));
            if let Some(s) = self.component.row_sorter() {
                s.set_sort_order_cycle(&self.data.cycle.borrow());
                self.data.ext.borrow().iter().for_each(|(c, e)| e.configure_sorter(&s, *c));
            }
            self.update_filter();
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
    /// Sort orders used one after the other if a column header is clicked; `None` is unsorted.
    pub fn set_sort_order_cycle(&self, cycle: &[Option<SortOrder>]) {
        *self.data.cycle.borrow_mut() = cycle.to_vec();
        if let Some(s) = self.component.row_sorter() {
            s.set_sort_order_cycle(cycle);
        }
    }
    /// Shows only the rows accepted by a filter. Requires that rows can be sorted.
    pub fn set_row_filter(&self, f: Option<RowFilter>) {
        *self.data.filter.borrow_mut() = f;
        self.update_filter();
    }
    fn update_filter(&self) {
        let c = self.component;
        let f = self.data.filter.borrow().clone();
        c.set_row_filter(f.map(|f| {
            Rc::new(move |row: usize| {
                let Some(t) = JXTable::of(c) else { return true };
                let m = c.table_model();
                let value = |column: usize| m.value_at(row, column);
                f(&RowEntry { row, columns: m.column_count(), value: &value, text: &|column| t.model_text(row, column) })
            }) as Rc<dyn Fn(usize) -> bool>
        }));
    }
    /// Restores the order of the model.
    pub fn reset_sort_order(&self) {
        self.component.set_sort_keys(Vec::new());
    }

    //---- cells ----

    /// Whether typing starts editing of the focused cell. Default is `true`.
    pub fn is_auto_start_edit_on_keystroke(&self) -> bool {
        self.component.client_property_bool(AUTO_STARTS_EDIT, true)
    }
    pub fn set_auto_start_edit_on_keystroke(&self, v: bool) {
        self.component.put_client_property(AUTO_STARTS_EDIT, v);
    }
    /// Whether editing is stopped if the focus moves out of the table. An invalid value is discarded then. Default is `true`.
    pub fn is_terminate_edit_on_focus_lost(&self) -> bool {
        !self.data.keep_editing_on_focus_lost.get()
    }
    pub fn set_terminate_edit_on_focus_lost(&self, v: bool) {
        self.data.keep_editing_on_focus_lost.set(!v);
    }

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
    /// Text shown in a cell; empty for check boxes.
    pub fn string_at(&self, row: usize, column: usize) -> String {
        self.model_text(self.component.convert_row_to_model(row), self.component.convert_column_to_model(column))
    }
    fn model_text(&self, row: usize, column: usize) -> String {
        let m = self.component.table_model();
        let v = m.value_at(row, column);
        match (self.model_provider(column), m.column_class(column)) {
            (Some(p), _) => p.string(&v),
            (_, ColumnClass::Boolean) => String::new(),
            (_, class) => cell_text(&v, class),
        }
    }
    /// Uses a provider for the renderer components and the texts of cells in columns
    /// that have the given class and no own provider.
    pub fn set_default_provider(&self, class: ColumnClass, p: Rc<dyn ComponentProvider>) {
        self.component.set_default_table_renderer(class, Some(table_renderer(p.clone())));
        self.data.providers.borrow_mut().insert(class, p);
        self.component.repaint();
    }
    fn provider(&self, column: usize) -> Option<Rc<dyn ComponentProvider>> {
        self.model_provider(self.component.convert_column_to_model(column))
    }
    fn model_provider(&self, column: usize) -> Option<Rc<dyn ComponentProvider>> {
        let p = self.data.ext.borrow().get(&column).and_then(|e| e.provider.borrow().clone());
        p.or_else(|| self.data.providers.borrow().get(&self.component.table_model().column_class(column)).cloned())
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
    pub(crate) fn set_match_highlighter(&self, h: Option<Highlighter>) {
        *self.data.highlighters.found.borrow_mut() = h;
        self.component.repaint();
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
            rollover: self.data.rollover.cell(),
            value: c.cell_value(row, st.column),
        };
        let hook = self.data.adapter_hook.borrow().clone();
        if let Some(f) = hook {
            f(&mut a);
        }
        a
    }

    /// Whether the row and column at the mouse location are available to highlighters,
    /// and links can be clicked.
    pub fn set_rollover_enabled(&self, enabled: bool) {
        self.data.rollover.set_enabled(self.component, enabled);
    }
    pub fn is_rollover_enabled(&self) -> bool {
        self.data.rollover.is_enabled()
    }
    /// Row and column at the mouse location.
    pub fn rollover(&self) -> Option<(usize, usize)> {
        self.data.rollover.cell()
    }
    pub(crate) fn set_adapter_hook(&self, f: impl Fn(&mut ComponentAdapter) + 'static) {
        *self.data.adapter_hook.borrow_mut() = Some(Rc::new(f));
    }
}

/// Numbers in number columns have grouping separators, and dates use the medium format.
pub(crate) fn cell_text(value: &Value, class: ColumnClass) -> String {
    match class {
        ColumnClass::Number => format_number(value).unwrap_or_else(|| format_value(value)),
        _ => format_value(value),
    }
}
pub(crate) fn format_value(value: &Value) -> String {
    value.as_object::<DateCell>().map_or_else(|| value_text(value), |d| format_date("MMM d, yyyy", d.0))
}
/// `NumberFormat.getInstance()`: grouping separators and at most three fraction digits.
pub(crate) fn format_number(value: &Value) -> Option<String> {
    let f = match value {
        Value::Int(i) => return Some(group_digits(&i.to_string())),
        Value::Float(f) => *f as f64,
        v => *v.as_object::<f64>()?,
    };
    let s = format!("{f:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    let (i, frac) = s.split_once('.').map_or((s, None), |(i, f)| (i, Some(f)));
    Some(group_digits(i) + &frac.map(|f| format!(".{f}")).unwrap_or_default())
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
