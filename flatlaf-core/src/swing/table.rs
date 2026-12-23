//! Tables (`JTable`, `DefaultTableModel`, `TableRowSorter` and `BasicTableUI`).

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

use super::constants::*;
use super::renderer::{self, value_text};
use super::scroll::{self, Scrollable};
use super::selection::{SelectionMode, SelectionModel};
use super::table_header;
use crate::defaults::ui_manager;
use crate::defaults::value::{UIColor, Value};
use crate::icons::Icon;
use crate::laf::input_maps;
use crate::style_fields;
use crate::ui::border::LineBorder;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::{Event, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind};
use crate::util::color::Color;
use crate::util::geom::{Dimension, Point, Rectangle};

/// Auto resize modes (`JTable.AUTO_RESIZE_...`).
pub const AUTO_RESIZE_OFF: i32 = 0;
pub const AUTO_RESIZE_NEXT_COLUMN: i32 = 1;
pub const AUTO_RESIZE_SUBSEQUENT_COLUMNS: i32 = 2;
pub const AUTO_RESIZE_LAST_COLUMN: i32 = 3;
pub const AUTO_RESIZE_ALL_COLUMNS: i32 = 4;

style_fields! {
    /// Properties of tables.
    pub struct TableProps {
        "rowHeight" row_height: i32 = 16,
        "intercellSpacing" intercell_spacing: Dimension = Dimension::new(1, 1),
        "showHorizontalLines" show_horizontal_lines: bool = true,
        "showVerticalLines" show_vertical_lines: bool = true,
        "gridColor" grid_color: Option<UIColor> = None,
        "autoResizeMode" auto_resize_mode: i32 = AUTO_RESIZE_SUBSEQUENT_COLUMNS,
        "rowSelectionAllowed" row_selection_allowed: bool = true,
        "columnSelectionAllowed" column_selection_allowed: bool = false,
        "selectionBackground" selection_background: Option<UIColor> = None,
        "selectionForeground" selection_foreground: Option<UIColor> = None,
        "fillsViewportHeight" fills_viewport_height: bool = false,
        "dragEnabled" drag_enabled: bool = false,
        "surrendersFocusOnKeystroke" surrenders_focus_on_keystroke: bool = false,
    }
}

/// Class of the values in a column; selects default renderer, editor and comparator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColumnClass {
    #[default]
    Object,
    Number,
    Boolean,
    Icon,
}

/// `TableModel`
pub trait TableModel {
    fn row_count(&self) -> usize;
    fn column_count(&self) -> usize;
    fn column_name(&self, column: usize) -> String {
        // AbstractTableModel.getColumnName(): A, B, ... Z, AA, AB, ...
        let mut s = String::new();
        let mut c = column as i32;
        while c >= 0 {
            s.insert(0, (b'A' + (c % 26) as u8) as char);
            c = c / 26 - 1;
        }
        s
    }
    fn column_class(&self, _column: usize) -> ColumnClass {
        ColumnClass::Object
    }
    fn value_at(&self, row: usize, column: usize) -> Value;
    fn is_cell_editable(&self, _row: usize, _column: usize) -> bool {
        false
    }
    fn set_value_at(&self, _value: Value, _row: usize, _column: usize) {}
}

/// Table model that stores the values (`DefaultTableModel`).
#[derive(Default)]
pub struct DefaultTableModel {
    names: RefCell<Vec<String>>,
    classes: RefCell<Vec<ColumnClass>>,
    rows: RefCell<Vec<Vec<Value>>>,
    editable: RefCell<Option<Vec<bool>>>,
}

impl DefaultTableModel {
    pub fn new(names: &[&str], rows: Vec<Vec<Value>>) -> DefaultTableModel {
        DefaultTableModel { names: RefCell::new(names.iter().map(|s| s.to_string()).collect()), rows: RefCell::new(rows), ..Default::default() }
    }
    pub fn with_classes(self, classes: &[ColumnClass]) -> DefaultTableModel {
        *self.classes.borrow_mut() = classes.to_vec();
        self
    }
    /// Specifies which columns are editable (default is all).
    pub fn with_editable(self, editable: &[bool]) -> DefaultTableModel {
        *self.editable.borrow_mut() = Some(editable.to_vec());
        self
    }
    pub fn insert_row(&self, i: usize, row: Vec<Value>) {
        self.rows.borrow_mut().insert(i, row);
    }
    pub fn remove_row(&self, i: usize) {
        self.rows.borrow_mut().remove(i);
    }
}

impl TableModel for DefaultTableModel {
    fn row_count(&self) -> usize {
        self.rows.borrow().len()
    }
    fn column_count(&self) -> usize {
        self.names.borrow().len()
    }
    fn column_name(&self, column: usize) -> String {
        self.names.borrow().get(column).cloned().unwrap_or_default()
    }
    fn column_class(&self, column: usize) -> ColumnClass {
        self.classes.borrow().get(column).copied().unwrap_or_default()
    }
    fn value_at(&self, row: usize, column: usize) -> Value {
        self.rows.borrow().get(row).and_then(|r| r.get(column).cloned()).unwrap_or(Value::Null)
    }
    fn is_cell_editable(&self, _row: usize, column: usize) -> bool {
        self.editable.borrow().as_ref().is_none_or(|e| e.get(column).copied().unwrap_or(false))
    }
    fn set_value_at(&self, value: Value, row: usize, column: usize) {
        if let Some(r) = self.rows.borrow_mut().get_mut(row) {
            if r.len() <= column {
                r.resize(column + 1, Value::Null);
            }
            r[column] = value;
        }
    }
}

/// State passed to cell renderers.
#[derive(Clone, Copy, Debug)]
pub struct TableCellState {
    /// Row in the view; `None` for the table header.
    pub row: Option<usize>,
    /// Column in the view.
    pub column: usize,
    pub selected: bool,
    pub focused: bool,
}

/// Creates (or configures) a component for painting a cell.
pub type TableCellRenderer = Rc<dyn Fn(Component, &Value, TableCellState) -> Component>;

/// Modifies the renderer component of a cell before it is painted or measured.
/// Parameters are the table, the renderer component and the state of the cell. Also invoked before
/// the renderer, without component, for undoing the modifications for the previous cell.
pub type TableCellDecorator = Rc<dyn Fn(Component, Option<Component>, TableCellState)>;

/// `TableCellEditor`
pub trait TableCellEditor {
    /// Returns the component configured for editing a value.
    fn component(&self, table: Component, value: &Value, row: usize, column: usize) -> Component;
    /// Edited value; `None` if it is invalid.
    fn value(&self) -> Option<Value>;
    /// Component that gets the focus if it is not the editor component itself.
    fn focus_component(&self) -> Option<Component> {
        None
    }
    /// Number of clicks needed to start editing.
    fn click_count_to_start(&self) -> i32 {
        2
    }
    fn dispose(&self) {}
}

/// `DefaultCellEditor`: uses a text field, check box or combo box.
pub struct DefaultCellEditor {
    component: Component,
    class: ColumnClass,
}

impl DefaultCellEditor {
    pub fn new(component: Component) -> DefaultCellEditor {
        DefaultCellEditor { component, class: ColumnClass::Object }
    }
    fn for_class(class: ColumnClass) -> DefaultCellEditor {
        let c = match class {
            ColumnClass::Boolean => {
                let c = Component::new(Kind::CheckBox);
                c.set_prop("horizontalAlignment", CENTER);
                c
            }
            _ => {
                let c = Component::new(Kind::TextField);
                if class == ColumnClass::Number {
                    c.set_prop("horizontalAlignment", RIGHT);
                }
                c.set_name(Some("Table.editor"));
                c
            }
        };
        DefaultCellEditor { component: c, class }
    }
}

impl TableCellEditor for DefaultCellEditor {
    fn component(&self, table: Component, value: &Value, _row: usize, _column: usize) -> Component {
        let c = self.component;
        match c.kind() {
            Kind::CheckBox => {
                c.set_selected(value.as_bool().unwrap_or(false));
                let (bg, fg) = renderer::selection_colors(table);
                c.set_background(bg);
                c.set_foreground(fg);
            }
            Kind::ComboBox => {
                c.put_client_property("JComboBox.isTableCellEditor", Value::Bool(true));
                c.set_selected_item(value.clone());
            }
            _ => {
                if c.name().as_deref() == Some("Table.editor") {
                    c.set_border(Some(Rc::new(LineBorder::new(Color::BLACK, 1))));
                }
                c.set_text(&value_text(value));
            }
        }
        c
    }
    fn value(&self) -> Option<Value> {
        let c = self.component;
        Some(match c.kind() {
            Kind::CheckBox => Value::Bool(c.is_selected()),
            Kind::ComboBox => {
                if c.prop_bool("editable") {
                    c.combo_editor_item()
                } else {
                    c.selected_item()
                }
            }
            _ => {
                let t = c.text();
                if self.class == ColumnClass::Number {
                    if t.is_empty() {
                        return Some(Value::Null);
                    }
                    match t.parse::<i32>() {
                        Ok(i) => Value::Int(i),
                        Err(_) => match t.parse::<f32>() {
                            Ok(f) => Value::Float(f),
                            Err(_) => {
                                // GenericEditor.stopCellEditing()
                                c.set_border(Some(Rc::new(LineBorder::new(Color::RED, 1))));
                                return None;
                            }
                        },
                    }
                } else {
                    Value::str(&t)
                }
            }
        })
    }
    fn click_count_to_start(&self) -> i32 {
        if self.component.kind().is_text_component() {
            2
        } else {
            1
        }
    }
    fn dispose(&self) {
        self.component.dispose();
    }
}

/// `TableColumn`
pub struct TableColumn {
    pub model_index: usize,
    pub width: Cell<i32>,
    pub preferred_width: Cell<i32>,
    pub min_width: Cell<i32>,
    pub max_width: Cell<i32>,
    pub resizable: Cell<bool>,
    /// Whether cells are editable if the table and its model allow it.
    pub editable: Cell<bool>,
    pub header_value: RefCell<Value>,
    /// Horizontal alignment used by the default header renderer.
    pub header_alignment: Cell<Option<i32>>,
    pub renderer: RefCell<Option<TableCellRenderer>>,
    pub header_renderer: RefCell<Option<TableCellRenderer>>,
    pub editor: RefCell<Option<Rc<dyn TableCellEditor>>>,
}

impl TableColumn {
    pub fn new(model_index: usize, title: &str) -> TableColumn {
        TableColumn {
            model_index,
            width: Cell::new(75),
            preferred_width: Cell::new(75),
            min_width: Cell::new(15),
            max_width: Cell::new(i32::MAX),
            resizable: Cell::new(true),
            editable: Cell::new(true),
            header_value: RefCell::new(Value::str(title)),
            header_alignment: Cell::new(None),
            renderer: RefCell::new(None),
            header_renderer: RefCell::new(None),
            editor: RefCell::new(None),
        }
    }
    pub fn set_width(&self, w: i32) {
        self.width.set(w.max(self.min_width.get()).min(self.max_width.get()));
    }
    pub fn set_preferred_width(&self, w: i32) {
        self.preferred_width.set(w.max(self.min_width.get()).min(self.max_width.get()));
    }
    pub fn set_min_width(&self, w: i32) {
        self.min_width.set(w.max(0).min(self.max_width.get()));
        self.set_width(self.width.get());
        self.set_preferred_width(self.preferred_width.get());
    }
    pub fn set_max_width(&self, w: i32) {
        self.max_width.set(w.max(self.min_width.get()));
        self.set_width(self.width.get());
        self.set_preferred_width(self.preferred_width.get());
    }
}

/// Sort order of a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

/// Compares two values.
pub type Comparator = Rc<dyn Fn(&Value, &Value) -> Ordering>;

/// `TableRowSorter`
#[derive(Default)]
pub struct RowSorter {
    keys: RefCell<Vec<(usize, SortOrder)>>,
    comparators: RefCell<HashMap<usize, Comparator>>,
    not_sortable: RefCell<Vec<usize>>,
    /// sort orders used by `toggle_sort_order()`; empty for ascending and descending
    cycle: RefCell<Vec<Option<SortOrder>>>,
    filter: RefCell<Option<Rc<dyn Fn(usize) -> bool>>>,
    group: RefCell<Option<Rc<dyn Fn(usize) -> i32>>>,
    /// view row to model row
    rows: RefCell<Vec<usize>>,
}

impl RowSorter {
    pub fn new() -> RowSorter {
        RowSorter::default()
    }
    /// Sort columns (model index) and orders.
    pub fn sort_keys(&self) -> Vec<(usize, SortOrder)> {
        self.keys.borrow().clone()
    }
    pub fn set_comparator(&self, column: usize, c: Comparator) {
        self.comparators.borrow_mut().insert(column, c);
    }
    /// Rows are first sorted by group (always ascending) and then by the sort columns.
    /// The function gets the row in the model.
    pub fn set_row_group(&self, f: Option<Rc<dyn Fn(usize) -> i32>>) {
        *self.group.borrow_mut() = f;
    }
    pub fn is_sortable(&self, column: usize) -> bool {
        !self.not_sortable.borrow().contains(&column)
    }
    /// Sort orders used one after the other if a column header is clicked; `None` is unsorted.
    pub fn set_sort_order_cycle(&self, cycle: &[Option<SortOrder>]) {
        *self.cycle.borrow_mut() = cycle.to_vec();
    }
    pub fn sort_order_cycle(&self) -> Vec<Option<SortOrder>> {
        let c = self.cycle.borrow();
        if c.is_empty() { vec![Some(SortOrder::Ascending), Some(SortOrder::Descending)] } else { c.clone() }
    }
    pub fn set_sortable(&self, column: usize, sortable: bool) {
        let mut n = self.not_sortable.borrow_mut();
        n.retain(|c| *c != column);
        if !sortable {
            n.push(column);
        }
    }
    fn sort(&self, m: &dyn TableModel) {
        let mut rows: Vec<usize> = (0..m.row_count()).collect();
        if let Some(f) = self.filter.borrow().as_ref() {
            rows.retain(|r| f(*r));
        }
        let keys = self.keys.borrow();
        if !keys.is_empty() {
            let comparators = self.comparators.borrow();
            let group = self.group.borrow();
            rows.sort_by(|a, b| {
                if let Some(g) = group.as_ref() {
                    let r = g(*a).cmp(&g(*b));
                    if r != Ordering::Equal {
                        return r;
                    }
                }
                for (c, o) in keys.iter() {
                    let (x, y) = (m.value_at(*a, *c), m.value_at(*b, *c));
                    let r = match comparators.get(c) {
                        Some(f) => f(&x, &y),
                        None => compare(&x, &y),
                    };
                    if r != Ordering::Equal {
                        return if *o == SortOrder::Ascending { r } else { r.reverse() };
                    }
                }
                a.cmp(b)
            });
        }
        *self.rows.borrow_mut() = rows;
    }
}

/// Default comparator: numbers are compared by value, other values by text (`Collator`).
pub fn compare(a: &Value, b: &Value) -> Ordering {
    let num = |v: &Value| match v {
        Value::Int(i) => Some(*i as f64),
        Value::Float(f) => Some(*f as f64),
        Value::Bool(b) => Some(*b as i32 as f64),
        v => v.as_object::<f64>().copied(),
    };
    match (a.is_null(), b.is_null()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {}
    }
    if let (Some(x), Some(y)) = (num(a), num(b)) {
        return x.partial_cmp(&y).unwrap_or(Ordering::Equal);
    }
    let (x, y) = (value_text(a), value_text(b));
    // lower case letters are before upper case letters if otherwise equal
    x.to_lowercase().cmp(&y.to_lowercase()).then_with(|| y.cmp(&x))
}

/// Drop location of a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropLocation {
    pub row: usize,
    pub column: usize,
    pub insert_row: bool,
    pub insert_column: bool,
}

/// Cell that is edited.
#[derive(Clone)]
struct Editing {
    row: usize,
    column: usize,
    editor: Rc<dyn TableCellEditor>,
    component: Component,
}

/// Data and state of a table.
pub struct TableState {
    model: RefCell<Rc<dyn TableModel>>,
    pub(crate) columns: RefCell<Vec<Rc<TableColumn>>>,
    rows_selection: Rc<SelectionModel>,
    columns_selection: Rc<SelectionModel>,
    row_heights: RefCell<HashMap<usize, i32>>,
    sorter: RefCell<Option<Rc<RowSorter>>>,
    renderers: RefCell<HashMap<ColumnClass, TableCellRenderer>>,
    default_renderers: RefCell<HashMap<ColumnClass, Component>>,
    editors: RefCell<HashMap<ColumnClass, Rc<dyn TableCellEditor>>>,
    header: Cell<Option<Component>>,
    editing: RefCell<Option<Editing>>,
    drop: Cell<Option<DropLocation>>,
    viewport_size: Cell<Dimension>,
    boolean_icons: RefCell<Option<[Rc<dyn Icon>; 2]>>,
    decorator: RefCell<Option<TableCellDecorator>>,
    scroll_pane_hook: RefCell<Option<Rc<dyn Fn(Component)>>>,
    editable: Cell<bool>,
    fill_width: Cell<bool>,
}

pub(crate) fn init(c: Component) {
    let sel = || {
        let s = Rc::new(SelectionModel::new());
        s.add_listener(move || {
            c.repaint();
            c.fire(ListenerKind::Selection);
        });
        s
    };
    let header = Component::new_raw(Kind::TableHeader);
    c.set_model(Rc::new(TableState {
        model: RefCell::new(Rc::new(DefaultTableModel::default())),
        columns: RefCell::default(),
        rows_selection: sel(),
        columns_selection: sel(),
        row_heights: RefCell::default(),
        sorter: RefCell::new(None),
        renderers: RefCell::default(),
        default_renderers: RefCell::default(),
        editors: RefCell::default(),
        header: Cell::new(Some(header)),
        editing: RefCell::new(None),
        drop: Cell::new(None),
        viewport_size: Cell::new(Dimension::new(450, 400)),
        boolean_icons: RefCell::new(None),
        decorator: RefCell::new(None),
        scroll_pane_hook: RefCell::new(None),
        editable: Cell::new(true),
        fill_width: Cell::new(false),
    }));
    table_header::init(header, c);
    super::init_component(header);
    header.update_ui();
}

pub(crate) fn dispose(c: Component) {
    let Some(s) = c.model::<TableState>() else { return };
    s.editing.borrow_mut().take();
    for (_, e) in s.editors.borrow_mut().drain() {
        e.dispose();
    }
    for col in s.columns.borrow().iter() {
        if let Some(e) = col.editor.borrow_mut().take() {
            e.dispose();
        }
    }
    reset_renderers(c);
    if let Some(h) = s.header.take() {
        h.dispose();
    }
}

/// Discards cached default renderers (after look and feel has changed).
pub(crate) fn reset_renderers(c: Component) {
    if let Some(s) = c.model::<TableState>() {
        s.boolean_icons.borrow_mut().take();
        for (_, r) in s.default_renderers.borrow_mut().drain() {
            r.dispose();
        }
    }
}

pub(crate) fn state(c: Component) -> Rc<TableState> {
    c.model::<TableState>().expect("table state")
}

impl Component {
    /// Creates a table.
    pub fn table(model: Rc<dyn TableModel>) -> Component {
        let c = Component::new(Kind::Table);
        c.set_table_model(model);
        c
    }
    pub fn table_model(self) -> Rc<dyn TableModel> {
        state(self).model.borrow().clone()
    }
    /// Sets the model and creates the columns.
    pub fn set_table_model(self, m: Rc<dyn TableModel>) {
        let s = state(self);
        self.cancel_cell_editing();
        *s.columns.borrow_mut() = (0..m.column_count()).map(|i| Rc::new(TableColumn::new(i, &m.column_name(i)))).collect();
        *s.model.borrow_mut() = m;
        self.table_data_changed();
    }
    /// Must be invoked after rows of the model have been added, removed or changed.
    pub fn table_data_changed(self) {
        let s = state(self);
        s.row_heights.borrow_mut().clear();
        s.rows_selection.clear();
        s.columns_selection.clear();
        if let Some(sorter) = s.sorter.borrow().as_ref() {
            sorter.sort(&*self.table_model());
        }
        structure_changed(self);
        self.fire_property_change("model", &Value::Null, &Value::Null);
    }
    pub fn table_columns(self) -> Vec<Rc<TableColumn>> {
        state(self).columns.borrow().clone()
    }
    pub fn table_column(self, i: usize) -> Option<Rc<TableColumn>> {
        state(self).columns.borrow().get(i).cloned()
    }
    pub fn set_table_columns(self, columns: Vec<Rc<TableColumn>>) {
        *state(self).columns.borrow_mut() = columns;
        structure_changed(self);
    }
    /// Moves a column (`TableColumnModel.moveColumn()`).
    pub fn move_table_column(self, from: usize, to: usize) {
        let s = state(self);
        if from != to {
            self.stop_cell_editing();
            let mut cols = s.columns.borrow_mut();
            let c = cols.remove(from);
            cols.insert(to, c);
            drop(cols);
            let cs = &s.columns_selection;
            let (f, t) = (cs.is_selected(from), cs.is_selected(to));
            if f != t {
                cs.toggle(from);
                cs.toggle(to);
            }
        }
        self.repaint();
        if let Some(h) = self.table_header() {
            h.repaint();
        }
    }
    /// Number of rows shown.
    pub fn row_count(self) -> usize {
        let s = state(self);
        let n = s.sorter.borrow().as_ref().map(|s| s.rows.borrow().len());
        n.unwrap_or_else(|| s.model.borrow().row_count())
    }
    pub fn column_count(self) -> usize {
        state(self).columns.borrow().len()
    }
    pub fn convert_row_to_model(self, row: usize) -> usize {
        let s = state(self);
        let r = s.sorter.borrow().as_ref().and_then(|s| s.rows.borrow().get(row).copied());
        r.unwrap_or(row)
    }
    pub fn convert_row_to_view(self, row: usize) -> Option<usize> {
        let s = state(self);
        let v = match s.sorter.borrow().as_ref() {
            Some(s) => s.rows.borrow().iter().position(|r| *r == row),
            None => Some(row),
        };
        v
    }
    pub fn convert_column_to_model(self, column: usize) -> usize {
        self.table_column(column).map(|c| c.model_index).unwrap_or(column)
    }
    /// Value of a cell (view coordinates).
    pub fn cell_value(self, row: usize, column: usize) -> Value {
        self.table_model().value_at(self.convert_row_to_model(row), self.convert_column_to_model(column))
    }
    pub fn set_cell_value(self, v: Value, row: usize, column: usize) {
        let (mr, mc) = (self.convert_row_to_model(row), self.convert_column_to_model(column));
        self.table_model().set_value_at(v, mr, mc);
        self.fire(ListenerKind::Change);
        self.repaint();
    }
    pub fn is_cell_editable(self, row: usize, column: usize) -> bool {
        state(self).editable.get() && self.table_column(column).is_none_or(|c| c.editable.get()) && self.table_model().is_cell_editable(self.convert_row_to_model(row), self.convert_column_to_model(column))
    }
    pub fn row_selection(self) -> Rc<SelectionModel> {
        state(self).rows_selection.clone()
    }
    pub fn column_selection(self) -> Rc<SelectionModel> {
        state(self).columns_selection.clone()
    }
    pub fn is_cell_selected(self, row: usize, column: usize) -> bool {
        let s = state(self);
        let (r, c) = (self.prop_bool("rowSelectionAllowed"), self.prop_bool("columnSelectionAllowed"));
        (r || c) && (!r || s.rows_selection.is_selected(row)) && (!c || s.columns_selection.is_selected(column))
    }
    pub fn set_table_selection_mode(self, m: SelectionMode) {
        let s = state(self);
        s.rows_selection.set_mode(m);
        s.columns_selection.set_mode(m);
    }
    pub fn table_header(self) -> Option<Component> {
        state(self).header.get()
    }
    /// Sets the height of a row.
    pub fn set_row_height(self, row: usize, height: i32) {
        state(self).row_heights.borrow_mut().insert(row, height);
        self.revalidate();
        self.repaint();
    }
    pub fn row_height(self, row: usize) -> i32 {
        state(self).row_heights.borrow().get(&row).copied().unwrap_or_else(|| self.prop_int("rowHeight"))
    }
    /// Sets the renderer for a column class; `None` uses the default renderer.
    pub fn set_default_table_renderer(self, class: ColumnClass, r: Option<TableCellRenderer>) {
        let s = state(self);
        match r {
            Some(r) => s.renderers.borrow_mut().insert(class, r),
            None => s.renderers.borrow_mut().remove(&class),
        };
        self.repaint();
    }
    /// Sets a function that modifies the renderer components of all cells.
    pub fn set_table_cell_decorator(self, d: Option<TableCellDecorator>) {
        *state(self).decorator.borrow_mut() = d;
        self.repaint();
    }
    /// Sets a function that is invoked (with the scroll pane) after the table was added to a scroll pane.
    pub fn set_table_scroll_pane_hook(self, f: Option<Rc<dyn Fn(Component)>>) {
        *state(self).scroll_pane_hook.borrow_mut() = f;
    }
    /// If set to `false`, no cell is editable, whatever the model says.
    pub fn set_table_editable(self, editable: bool) {
        state(self).editable.set(editable);
    }
    pub fn is_table_editable(self) -> bool {
        state(self).editable.get()
    }
    /// Whether columns are widened to fill the viewport if [`AUTO_RESIZE_OFF`] is used and there is space left.
    pub fn set_table_fills_viewport_width(self, fill: bool) {
        state(self).fill_width.set(fill);
        self.revalidate();
        self.repaint();
    }
    pub fn set_default_table_editor(self, class: ColumnClass, e: Rc<dyn TableCellEditor>) {
        if let Some(o) = state(self).editors.borrow_mut().insert(class, e) {
            o.dispose();
        }
    }
    pub fn set_preferred_scrollable_viewport_size(self, d: Dimension) {
        state(self).viewport_size.set(d);
    }
    pub fn row_sorter(self) -> Option<Rc<RowSorter>> {
        state(self).sorter.borrow().clone()
    }
    /// Enables sorting and filtering.
    pub fn set_row_sorter(self, sorter: Option<Rc<RowSorter>>) {
        *state(self).sorter.borrow_mut() = sorter;
        self.table_data_changed();
    }
    /// Sets the sort columns (model index) and orders.
    pub fn set_sort_keys(self, keys: Vec<(usize, SortOrder)>) {
        let Some(sorter) = self.row_sorter() else { return };
        *sorter.keys.borrow_mut() = keys;
        resort(self);
    }
    /// Shows only (model) rows for which the filter returns `true`.
    pub fn set_row_filter(self, f: Option<Rc<dyn Fn(usize) -> bool>>) {
        let Some(sorter) = self.row_sorter() else { return };
        *sorter.filter.borrow_mut() = f;
        resort(self);
        self.revalidate();
    }
    pub fn set_table_drop_location(self, d: Option<DropLocation>) {
        state(self).drop.set(d);
        self.repaint();
    }

    //---- editing ----

    pub fn is_table_editing(self) -> bool {
        self.model::<TableState>().is_some_and(|s| s.editing.borrow().is_some())
    }
    /// Cell that is edited.
    pub fn editing_cell(self) -> Option<(usize, usize)> {
        state(self).editing.borrow().as_ref().map(|e| (e.row, e.column))
    }
    pub fn table_editor_component(self) -> Option<Component> {
        state(self).editing.borrow().as_ref().map(|e| e.component)
    }
    /// `JTable.editCellAt()`
    pub fn edit_cell_at(self, row: usize, column: usize) -> bool {
        if self.is_table_editing() && !self.stop_cell_editing() {
            return false;
        }
        if row >= self.row_count() || column >= self.column_count() || !self.is_cell_editable(row, column) {
            return false;
        }
        let editor = cell_editor(self, column);
        start_editing(self, row, column, editor);
        true
    }
    /// Stores the edited value; returns `false` if it is invalid.
    pub fn stop_cell_editing(self) -> bool {
        let Some(e) = state(self).editing.borrow().clone() else { return true };
        let Some(v) = e.editor.value() else { return false };
        // remove editor before changing value
        remove_editor(self);
        self.set_cell_value(v, e.row, e.column);
        true
    }
    pub fn cancel_cell_editing(self) {
        if self.is_table_editing() {
            remove_editor(self);
        }
    }
}

fn structure_changed(c: Component) {
    c.revalidate();
    c.repaint();
    if let Some(h) = c.table_header() {
        h.revalidate();
        h.repaint();
    }
}

/// Sorts again and keeps the selection.
fn resort(c: Component) {
    let s = state(c);
    c.stop_cell_editing();
    let sel: Vec<usize> = s.rows_selection.indices().into_iter().map(|r| c.convert_row_to_model(r)).collect();
    let lead = s.rows_selection.lead().map(|r| c.convert_row_to_model(r));
    if let Some(sorter) = s.sorter.borrow().as_ref() {
        sorter.sort(&*c.table_model());
    }
    let rs = &s.rows_selection;
    rs.clear();
    let single = rs.mode() == SelectionMode::Single;
    for r in sel.into_iter().filter_map(|r| c.convert_row_to_view(r)) {
        if single {
            rs.set_interval(r, r);
        } else {
            rs.add_interval(r, r);
        }
    }
    if let Some(l) = lead.and_then(|l| c.convert_row_to_view(l)).filter(|_| !single) {
        rs.set_anchor(l);
        rs.move_lead(l);
    }
    structure_changed(c);
}

/// `DefaultRowSorter.toggleSortOrder()` for a view column.
pub fn toggle_sort_order(c: Component, column: usize) {
    const MAX_SORT_KEYS: usize = 3;
    let (Some(sorter), Some(col)) = (c.row_sorter(), c.table_column(column)) else { return };
    let mc = col.model_index;
    if !sorter.is_sortable(mc) {
        return;
    }
    let mut keys = sorter.sort_keys();
    let cycle = sorter.sort_order_cycle();
    let i = keys.iter().position(|k| k.0 == mc);
    // the order starts again if the rows were not sorted by this column first
    let old = (i == Some(0)).then(|| keys[0].1);
    let next = match (i, cycle.iter().position(|o| *o == old)) {
        (Some(0), Some(p)) => cycle[(p + 1) % cycle.len()],
        (None, Some(p)) => cycle[(p + 1) % cycle.len()],
        _ => cycle[0],
    };
    keys.retain(|k| k.0 != mc);
    if let Some(o) = next {
        keys.insert(0, (mc, o));
    }
    keys.truncate(MAX_SORT_KEYS);
    c.set_sort_keys(keys);
}

/// Sort order of a view column if it is the primary sort column.
pub fn column_sort_order(c: Component, column: usize) -> Option<SortOrder> {
    let k = c.row_sorter()?.sort_keys();
    let (mc, o) = k.first()?;
    (*mc == c.convert_column_to_model(column)).then_some(*o)
}

//---- renderers and editors ----

/// `DefaultTableCellRenderer.getTableCellRendererComponent()`
pub fn configure_default_renderer(r: Component, t: Component, value: &Value, st: TableCellState, class: ColumnClass) {
    let row = st.row.unwrap_or(0);
    let mut selected = st.selected;
    let (mut fg, mut bg) = (None, None);
    if state(t).drop.get().is_some_and(|d| !d.insert_row && !d.insert_column && d.row == row && d.column == st.column) {
        fg = ui_manager::get_color("Table.dropCellForeground");
        bg = ui_manager::get_color("Table.dropCellBackground");
        selected = true;
    }
    if selected {
        let (sbg, sfg) = renderer::selection_colors(t);
        r.set_foreground(fg.or(sfg));
        r.set_background(bg.or(sbg));
    } else {
        let mut background = t.background();
        if t.background_prop().is_replaceable() || crate::ui::styling::is_styled(t, "background") {
            if let Some(c) = ui_manager::get_color("Table.alternateRowColor").filter(|_| !row.is_multiple_of(2)) {
                background = Some(c);
            }
        }
        r.set_foreground(t.foreground());
        r.set_background(background);
    }
    r.set_font(t.font());
    if st.focused {
        let b = selected.then(|| ui_manager::get_border("Table.focusSelectedCellHighlightBorder")).flatten();
        r.set_border(b.or_else(|| ui_manager::get_border("Table.focusCellHighlightBorder")));
        if !selected && t.is_cell_editable(row, st.column) {
            if let Some(c) = ui_manager::get_color("Table.focusCellForeground") {
                r.set_foreground(Some(c));
            }
            if let Some(c) = ui_manager::get_color("Table.focusCellBackground") {
                r.set_background(Some(c));
            }
        }
    } else {
        r.set_border(ui_manager::get_border("Table.cellNoFocusBorder"));
    }
    match (class, value) {
        (ColumnClass::Boolean, v) => {
            let s = state(t);
            let mut icons = s.boolean_icons.borrow_mut();
            let icons = icons.get_or_insert_with(|| [false, true].map(crate::icons::boolean_renderer_icon));
            r.set_icon(Some(icons[v.as_bool().unwrap_or(false) as usize].clone()));
            r.set_text("");
        }
        (ColumnClass::Icon, v) => {
            r.set_icon(v.as_icon());
            r.set_text("");
        }
        (_, v) => {
            r.set_icon(None);
            r.set_text(&value_text(v));
        }
    }
    // DefaultTableCellRenderer.isOpaque()
    r.set_opaque(!(r.background() == t.background() && t.is_opaque()));
}

/// `JTable.prepareRenderer()`
pub fn prepare_renderer(t: Component, row: usize, column: usize) -> Component {
    let selected = t.is_cell_selected(row, column);
    let focused = t.row_selection().lead() == Some(row) && t.column_selection().lead() == Some(column) && t.has_focus();
    let st = TableCellState { row: Some(row), column, selected, focused };
    let value = t.cell_value(row, column);
    let decorator = state(t).decorator.borrow().clone();
    if let Some(d) = &decorator {
        d(t, None, st);
    }
    let r = cell_renderer(t, &value, st);
    renderer::attach(r, t);
    if let Some(d) = decorator {
        d(t, Some(r), st);
    }
    r
}

/// Renderer component of a column for any value (not selected).
pub fn renderer_for_value(t: Component, column: usize, value: &Value) -> Component {
    let r = cell_renderer(t, value, TableCellState { row: Some(0), column, selected: false, focused: false });
    renderer::attach(r, t);
    r
}

fn cell_renderer(t: Component, value: &Value, st: TableCellState) -> Component {
    let s = state(t);
    let Some(col) = t.table_column(st.column) else { return default_renderer(&s, ColumnClass::Object) };
    let custom = col.renderer.borrow().clone();
    if let Some(f) = custom {
        return f(t, value, st);
    }
    let class = t.table_model().column_class(col.model_index);
    let custom = s.renderers.borrow().get(&class).cloned();
    if let Some(f) = custom {
        return f(t, value, st);
    }
    let r = default_renderer(&s, class);
    renderer::attach(r, t);
    configure_default_renderer(r, t, value, st, class);
    r
}

fn default_renderer(s: &TableState, class: ColumnClass) -> Component {
    if let Some(r) = s.default_renderers.borrow().get(&class) {
        return *r;
    }
    let r = renderer::new_default_renderer();
    r.set_name(Some("Table.cellRenderer"));
    r.set_prop(
        "horizontalAlignment",
        match class {
            ColumnClass::Number => RIGHT,
            ColumnClass::Boolean | ColumnClass::Icon => CENTER,
            ColumnClass::Object => LEADING,
        },
    );
    s.default_renderers.borrow_mut().insert(class, r);
    r
}

fn cell_editor(t: Component, column: usize) -> Rc<dyn TableCellEditor> {
    let s = state(t);
    let col = t.table_column(column);
    if let Some(e) = col.as_ref().and_then(|c| c.editor.borrow().clone()) {
        return e;
    }
    let class = col.map(|c| t.table_model().column_class(c.model_index)).unwrap_or_default();
    let e = s.editors.borrow().get(&class).cloned();
    e.unwrap_or_else(|| {
        let e: Rc<dyn TableCellEditor> = Rc::new(DefaultCellEditor::for_class(class));
        s.editors.borrow_mut().insert(class, e.clone());
        e
    })
}

const EDITOR_COMPONENT: &str = "__flatlaf.editorComponent";
const EDITOR_LISTENERS: &str = "__flatlaf.tableEditorListeners";

fn start_editing(t: Component, row: usize, column: usize, editor: Rc<dyn TableCellEditor>) {
    let c = editor.component(t, &t.cell_value(row, column), row, column);
    if c.font_prop().is_replaceable() {
        c.set_font_ex(t.font(), true);
    }
    t.put_client_property(EDITOR_COMPONENT, Value::Object(Rc::new(c)));
    if !c.client_property_bool(EDITOR_LISTENERS, false) {
        c.put_client_property(EDITOR_LISTENERS, Value::Bool(true));
        c.on_action(|c| {
            if let Some(t) = c.parent().filter(|p| p.kind() == Kind::Table) {
                t.stop_cell_editing();
            }
        });
    }
    *state(t).editing.borrow_mut() = Some(Editing { row, column, editor, component: c });
    t.add(c);
    c.set_bounds(cell_rect(t, row, column, false));
    c.validate();
    c.repaint();
}

fn remove_editor(t: Component) {
    let Some(e) = state(t).editing.borrow_mut().take() else { return };
    let focus = e.component.has_focus() || e.component.has_focus_within();
    t.put_client_property(EDITOR_COMPONENT, Value::Null);
    if e.component.is_alive() {
        t.remove(e.component);
    }
    if focus {
        t.request_focus();
    }
    t.repaint();
}

/// `BasicTableUI.getBaseline()`
pub fn baseline(t: Component) -> i32 {
    let r = default_renderer(&state(t), ColumnClass::Object);
    renderer::attach(r, t);
    configure_default_renderer(r, t, &Value::str("a"), TableCellState { row: None, column: usize::MAX, selected: false, focused: false }, ColumnClass::Object);
    let m = spacing(t).height;
    r.baseline(i16::MAX as i32, t.prop_int("rowHeight") - m) + m / 2
}

//---- geometry ----

pub fn total_width(t: Component) -> i32 {
    state(t).columns.borrow().iter().map(|c| c.width.get()).sum()
}

fn row_y(t: Component, row: usize) -> i32 {
    let h = t.prop_int("rowHeight");
    let s = state(t);
    let extra: i32 = s.row_heights.borrow().iter().filter(|(r, _)| **r < row).map(|(_, x)| x - h).sum();
    h * row as i32 + extra
}

/// Bounds of a cell (`JTable.getCellRect()`).
pub fn cell_rect(t: Component, row: usize, column: usize, include_spacing: bool) -> Rectangle {
    let mut r = Rectangle::default();
    let mut valid = true;
    if row >= t.row_count() {
        r.y = t.height();
        valid = false;
    } else {
        r.y = row_y(t, row);
        r.height = t.row_height(row);
    }
    let cols = t.table_columns();
    let ltr = t.is_left_to_right();
    if column >= cols.len() {
        if ltr {
            r.x = t.width();
        }
        valid = false;
    } else {
        r.width = cols[column].width.get();
        r.x = if ltr { &cols[..column] } else { &cols[column + 1..] }.iter().map(|c| c.width.get()).sum();
    }
    if valid && !include_spacing {
        let sp = spacing(t);
        let (rm, cm) = (sp.height.min(r.height), sp.width.min(r.width));
        r = Rectangle::new(r.x + cm / 2, r.y + rm / 2, r.width - cm, r.height - rm);
    }
    r
}

pub fn spacing(t: Component) -> Dimension {
    t.props::<TableProps>().map(|p| p.intercell_spacing.get()).unwrap_or_default()
}

pub fn row_at(t: Component, y: i32) -> Option<usize> {
    if y < 0 {
        return None;
    }
    let n = t.row_count();
    let mut row = if state(t).row_heights.borrow().is_empty() {
        (y / t.prop_int("rowHeight").max(1)) as usize
    } else {
        let mut h = 0;
        (0..n)
            .find(|r| {
                h += t.row_height(*r);
                y < h
            })
            .unwrap_or(n)
    };
    if row >= n {
        row = usize::MAX;
    }
    (row != usize::MAX).then_some(row)
}

pub fn column_at(t: Component, x: i32) -> Option<usize> {
    let x = if t.is_left_to_right() { x } else { t.width() - x - 1 };
    if x < 0 {
        return None;
    }
    let mut w = 0;
    t.table_columns().iter().position(|c| {
        w += c.width.get();
        x < w
    })
}

pub fn preferred_size(t: Component) -> Dimension {
    let w: i32 = t.table_columns().iter().map(|c| c.preferred_width.get()).sum();
    Dimension::new(w, row_y(t, t.row_count()))
}
pub fn minimum_size(t: Component) -> Dimension {
    let w: i32 = t.table_columns().iter().map(|c| c.min_width.get()).sum();
    Dimension::new(w, row_y(t, t.row_count()))
}

/// Distributes `target` to elements with `(lower, preferred, upper)` sizes (`JTable.adjustSizes()`).
fn adjust_sizes(target: i64, sizes: &[(i32, i32, i32)], inverse: bool) -> Vec<i32> {
    let total: i64 = sizes.iter().map(|s| s.1 as i64).sum();
    let bounds: Vec<(i64, i64)> = if (target < total) == !inverse { sizes.iter().map(|s| (s.0 as i64, s.1 as i64)).collect() } else { sizes.iter().map(|s| (s.1 as i64, s.2 as i64)).collect() };
    let mut lower: i64 = bounds.iter().map(|b| b.0).sum();
    let mut upper: i64 = bounds.iter().map(|b| b.1).sum();
    let mut target = if !inverse { target.max(lower).min(upper) } else { target };
    bounds
        .iter()
        .map(|(l, u)| {
            let size = if lower == upper {
                *l
            } else {
                let f = (target - lower) as f64 / (upper - lower) as f64;
                (*l as f64 + f * (u - l) as f64 + 0.5).floor() as i64
            };
            target -= size;
            lower -= l;
            upper -= u;
            size as i32
        })
        .collect()
}

fn widths_from_preferred(t: Component, inverse: bool) {
    let cols = t.table_columns();
    let target = if inverse { cols.iter().map(|c| c.preferred_width.get()).sum() } else { t.width() };
    let sizes: Vec<_> = cols.iter().map(|c| (c.min_width.get(), if inverse { c.width.get() } else { c.preferred_width.get() }, c.max_width.get())).collect();
    for (c, w) in cols.iter().zip(adjust_sizes(target as i64, &sizes, inverse)) {
        if inverse {
            c.set_preferred_width(w);
        } else {
            c.set_width(w);
        }
    }
}

/// `JTable.doLayout()`
pub fn layout(t: Component) {
    let resizing = t.table_header().and_then(table_header::resizing_column);
    let index = resizing.as_ref().and_then(|r| t.table_columns().iter().position(|c| Rc::ptr_eq(c, r)));
    match (resizing, index) {
        (Some(col), Some(i)) => {
            let delta = t.width() - total_width(t);
            accommodate_delta(t, i, delta);
            // if the delta cannot be completely accommodated, then the resizing column will have to take any remainder
            let delta = t.width() - total_width(t);
            if delta != 0 {
                col.set_width(col.width.get() + delta);
            }
            // at this point the resizing column has its final width: store widths as preferred widths
            widths_from_preferred(t, true);
        }
        _ => {
            if t.prop_int("autoResizeMode") == AUTO_RESIZE_OFF && !(state(t).fill_width.get() && t.width() > preferred_size(t).width) {
                for c in t.table_columns() {
                    c.set_width(c.preferred_width.get());
                }
            } else {
                widths_from_preferred(t, false);
            }
        }
    }
    if let Some(e) = state(t).editing.borrow().clone() {
        e.component.set_bounds(cell_rect(t, e.row, e.column, false));
    }
}

fn accommodate_delta(t: Component, resizing: usize, delta: i32) {
    let cols = t.table_columns();
    let n = cols.len();
    let (from, to) = match t.prop_int("autoResizeMode") {
        AUTO_RESIZE_NEXT_COLUMN => (resizing + 1, (resizing + 2).min(n)),
        AUTO_RESIZE_SUBSEQUENT_COLUMNS => (resizing + 1, n),
        AUTO_RESIZE_LAST_COLUMN => (n - 1, n),
        AUTO_RESIZE_ALL_COLUMNS => (0, n),
        _ => return,
    };
    if from >= to {
        return;
    }
    let part = &cols[from..to];
    let sizes: Vec<_> = part.iter().map(|c| (c.min_width.get(), c.width.get(), c.max_width.get())).collect();
    let total: i64 = part.iter().map(|c| c.width.get() as i64).sum();
    for (c, w) in part.iter().zip(adjust_sizes(total + delta as i64, &sizes, false)) {
        c.set_width(w);
    }
}

pub fn drop_location(t: Component) -> Option<DropLocation> {
    state(t).drop.get()
}

/// `FlatTableCellBorder.Selected.shouldShowCellFocusIndicator()`
pub fn should_show_cell_focus_indicator(t: Component) -> bool {
    const MAX_CHECK_CELLS_EDITABLE: usize = 50;
    let (r, c) = (t.prop_bool("rowSelectionAllowed"), t.prop_bool("columnSelectionAllowed"));
    if r && c {
        return false;
    }
    if r {
        // do not show for multiple selected rows
        let rs = t.row_selection();
        if rs.len() != 1 {
            return false;
        }
        // show always if there are too many columns to check
        let n = t.column_count();
        // check whether at least one selected cell is editable
        n > MAX_CHECK_CELLS_EDITABLE || rs.min().is_some_and(|row| (0..n).any(|c| t.is_cell_editable(row, c)))
    } else if c {
        let cs = t.column_selection();
        if cs.len() != 1 {
            return false;
        }
        let n = t.row_count();
        n > MAX_CHECK_CELLS_EDITABLE || cs.min().is_some_and(|col| (0..n).any(|r| t.is_cell_editable(r, col)))
    } else {
        false
    }
}

pub use super::table_header::is_dragged_column;

/// `JTable.configureEnclosingScrollPane()`: shows the table header in the scroll pane.
pub fn configure_enclosing_scroll_pane(sp: Component, view: Option<Component>) {
    let Some(t) = view.filter(|v| v.kind() == Kind::Table) else { return };
    if let Some(h) = t.table_header() {
        sp.set_header_view("COLUMN_HEADER", Some(h));
    }
    if sp.border().is_none() || sp.border_prop().is_replaceable() {
        if let Some(b) = ui_manager::get_border("Table.scrollPaneBorder") {
            sp.set_border_ex(Some(b), true);
        }
    }
    let hook = state(t).scroll_pane_hook.borrow().clone();
    if let Some(f) = hook {
        f(sp);
    }
}

/// `JTable.unconfigureEnclosingScrollPane()`: removes the header of a table that was removed.
pub fn unconfigure_enclosing_scroll_pane(sp: Component, old_view: Component) {
    if old_view.kind() != Kind::Table {
        return;
    }
    let header = old_view.table_header();
    if header.is_some() && sp.scroll_part("COLUMN_HEADER").and_then(|vp| vp.child(0)) == header {
        sp.set_header_view("COLUMN_HEADER", None);
    }
}

/// `Scrollable` implementation of tables.
pub struct TableScrollable;

impl Scrollable for TableScrollable {
    fn preferred_viewport_size(&self, c: Component) -> Dimension {
        state(c).viewport_size.get()
    }
    fn unit_increment(&self, c: Component, visible: Rectangle, orientation: i32, direction: i32) -> i32 {
        let v = orientation == VERTICAL;
        if v {
            let Some(row) = row_at(c, visible.y) else { return 0 };
            let r = cell_rect(c, row, 0, true);
            if direction > 0 {
                r.bottom() - visible.y
            } else if r.y == visible.y {
                row.checked_sub(1).map(|r| c.row_height(r)).unwrap_or(0)
            } else {
                visible.y - r.y
            }
        } else {
            let Some(col) = column_at(c, visible.x) else { return 0 };
            let r = cell_rect(c, 0, col, true);
            if direction > 0 {
                r.right() - visible.x
            } else if r.x == visible.x {
                column_at(c, visible.x - 1).map(|i| cell_rect(c, 0, i, true).width).unwrap_or(0)
            } else {
                visible.x - r.x
            }
        }
    }
    fn block_increment(&self, c: Component, visible: Rectangle, orientation: i32, direction: i32) -> i32 {
        if orientation != VERTICAL {
            return visible.width;
        }
        // scroll so that the last (partly) visible row becomes the first one
        if direction > 0 {
            if let Some(r) = row_at(c, visible.bottom() - 1).map(|r| cell_rect(c, r, 0, true)) {
                if r.y > visible.y {
                    return r.y - visible.y;
                }
            }
            visible.height
        } else {
            let y = (visible.y - visible.height).max(0);
            if let Some(r) = row_at(c, y).map(|r| cell_rect(c, r, 0, true)) {
                let top = if r.y < y { r.bottom() } else { r.y };
                if top < visible.y {
                    return visible.y - top;
                }
            }
            visible.height
        }
    }
    fn tracks_width(&self, c: Component, viewport: Dimension) -> bool {
        c.prop_int("autoResizeMode") != AUTO_RESIZE_OFF || state(c).fill_width.get() && viewport.width > c.preferred_size().width
    }
    fn tracks_height(&self, c: Component, viewport: Dimension) -> bool {
        c.prop_bool("fillsViewportHeight") && viewport.height > c.preferred_size().height
    }
}

//---- selection ----

/// `JTable.changeSelection()`
pub fn change_selection(t: Component, row: usize, column: usize, toggle: bool, extend: bool) {
    let (rs, cs) = (t.row_selection(), t.column_selection());
    let adj = |a: Option<usize>, n: usize| a.filter(|a| *a < n);
    let ar = adj(rs.anchor(), t.row_count());
    let ac = adj(cs.anchor(), t.column_count());
    let mut anchor_selected = ar.is_some() && ac.is_some();
    let (ar, ac) = (ar.unwrap_or(0), ac.unwrap_or(0));
    // check the selection here rather than in each selection model
    let selected = t.is_cell_selected(row, column);
    anchor_selected = anchor_selected && t.is_cell_selected(ar, ac);
    let change = |sm: &SelectionModel, i: usize, anchor: usize| match (extend, toggle) {
        (true, true) => {
            if anchor_selected {
                sm.add_interval(anchor, i);
            } else {
                sm.remove_interval(anchor, i);
            }
        }
        (true, false) => sm.set_interval(anchor, i),
        (false, true) => {
            if selected {
                sm.remove_interval(i, i);
            } else {
                sm.add_interval(i, i);
            }
        }
        (false, false) => sm.set_interval(i, i),
    };
    change(&cs, column, ac);
    change(&rs, row, ar);
    scroll::scroll_rect_to_visible(t, cell_rect(t, row, column, false));
}

/// Moves the lead without changing the selection.
fn move_lead(t: Component, row: usize, column: usize) {
    let (rs, cs) = (t.row_selection(), t.column_selection());
    rs.move_lead(row);
    cs.move_lead(column);
    scroll::scroll_rect_to_visible(t, cell_rect(t, row, column, false));
}

/// Performs an action of `Table.ancestorInputMap`.
pub fn perform_action(t: Component, action: &str) -> bool {
    let (rows, cols) = (t.row_count(), t.column_count());
    let (rs, cs) = (t.row_selection(), t.column_selection());
    match action {
        "cancel" => {
            if !t.is_table_editing() {
                return false;
            }
            t.cancel_cell_editing();
            return true;
        }
        "selectAll" => {
            if t.is_table_editing() {
                t.stop_cell_editing();
            }
            if rows > 0 && cols > 0 {
                for (s, n) in [(&rs, rows), (&cs, cols)] {
                    let (a, l) = (s.anchor(), s.lead());
                    s.set_interval(0, n - 1);
                    if let (Some(a), Some(l)) = (a, l) {
                        s.set_anchor(a);
                        s.move_lead(l);
                    }
                }
            }
            return true;
        }
        "clearSelection" => {
            rs.clear();
            cs.clear();
            return true;
        }
        "startEditing" => {
            if !t.has_focus() {
                if t.is_table_editing() && !t.stop_cell_editing() {
                    return true;
                }
                t.request_focus();
                return true;
            }
            if let (Some(r), Some(c)) = (rs.lead(), cs.lead()) {
                if t.edit_cell_at(r, c) {
                    start_edit_focus(t);
                }
            }
            return true;
        }
        "focusHeader" => {
            if let Some(h) = t.table_header() {
                table_header::focus_header(h);
            }
            return true;
        }
        "copy" => {
            copy(t);
            return true;
        }
        "cut" | "paste" => return true,
        "addToSelection" | "toggleAndAnchor" | "extendTo" | "moveSelectionTo" => {
            let (Some(r), Some(c)) = (rs.lead(), cs.lead()) else { return true };
            match action {
                "addToSelection" => {
                    if !t.is_cell_selected(r, c) {
                        rs.add_interval(r, r);
                        cs.add_interval(c, c);
                    }
                }
                "toggleAndAnchor" => change_selection(t, r, c, true, false),
                "extendTo" => change_selection(t, r, c, false, true),
                _ => change_selection(t, r, c, false, false),
            }
            return true;
        }
        _ => {}
    }
    if rows == 0 || cols == 0 {
        return false;
    }
    let strip = |a: &str| -> Option<(String, u8)> {
        for (s, m) in [("ExtendSelection", 1), ("ChangeSelection", 0), ("ChangeLead", 2), ("Cell", 3)] {
            if let Some(b) = a.strip_suffix(s) {
                return Some((b.to_string(), m));
            }
        }
        Some((a.to_string(), 0))
    };
    let Some((base, mode)) = strip(action) else { return false };
    let (lr, lc) = (rs.lead().filter(|r| *r < rows), cs.lead().filter(|c| *c < cols));
    let clip = |i: Option<usize>, d: i32, n: usize| match i {
        Some(i) => (i as i32 + d).clamp(0, n as i32 - 1) as usize,
        None => 0,
    };
    let (mut r, mut c) = (lr.unwrap_or(0), lc.unwrap_or(0));
    if t.is_table_editing() && !t.stop_cell_editing() {
        return true;
    }
    if mode == 3 {
        // navigate within the selection or the whole table (TAB and ENTER)
        let (dr, dc): (i32, i32) = match base.as_str() {
            "selectNextColumn" => (0, 1),
            "selectPreviousColumn" => (0, -1),
            "selectNextRow" => (1, 0),
            _ => (-1, 0),
        };
        return next_cell(t, r, c, dr, dc);
    }
    match base.as_str() {
        "selectNextRow" => r = clip(lr, 1, rows),
        "selectPreviousRow" => r = clip(lr, -1, rows),
        "selectNextColumn" => c = clip(lc, 1, cols),
        "selectPreviousColumn" => c = clip(lc, -1, cols),
        "selectFirstRow" => r = 0,
        "selectLastRow" => r = rows - 1,
        "selectFirstColumn" => c = 0,
        "selectLastColumn" => c = cols - 1,
        "scrollUp" | "scrollDown" => {
            let vis = scroll::visible_rect(t);
            let lead = cell_rect(t, r, c, true);
            r = if base == "scrollUp" { row_at(t, (lead.y - vis.height).max(0)).unwrap_or(0) } else { row_at(t, lead.y + vis.height - 1).unwrap_or(rows - 1) };
        }
        "scrollLeft" | "scrollRight" => {
            let vis = scroll::visible_rect(t);
            let lead = cell_rect(t, r, c, true);
            let x = if base == "scrollLeft" { (lead.x - vis.width).max(0) } else { (lead.x + vis.width).min(t.width() - 1) };
            c = column_at(t, x).unwrap_or(c);
        }
        _ => return false,
    }
    match mode {
        1 => change_selection(t, r, c, false, true),
        2 if rs.mode() == SelectionMode::MultipleInterval => move_lead(t, r, c),
        _ => change_selection(t, r, c, false, false),
    }
    true
}

/// `BasicTableUI.Actions.moveWithinSelectedRange()` for TAB and ENTER.
fn next_cell(t: Component, r: usize, c: usize, dr: i32, dc: i32) -> bool {
    let (rs, cs) = (t.row_selection(), t.column_selection());
    let (ra, ca) = (t.prop_bool("rowSelectionAllowed"), t.prop_bool("columnSelectionAllowed"));
    // find selected range
    let total = match (ra, ca) {
        (true, true) => rs.len() * cs.len(),
        (true, false) => rs.len() * t.column_count(),
        (false, true) => cs.len() * t.row_count(),
        _ => 0,
    };
    let one = match (ra, ca) {
        (true, true) => total <= 1,
        (true, false) => rs.len() <= 1,
        (false, true) => cs.len() <= 1,
        _ => true,
    };
    let (rows, cols): (Vec<usize>, Vec<usize>) = if one {
        ((0..t.row_count()).collect(), (0..t.column_count()).collect())
    } else {
        (if ra { rs.indices() } else { (0..t.row_count()).collect() }, if ca { cs.indices() } else { (0..t.column_count()).collect() })
    };
    let mut ri = rows.iter().position(|x| *x >= r).unwrap_or(0) as i32 + dr;
    let mut ci = cols.iter().position(|x| *x >= c).unwrap_or(0) as i32 + dc;
    let (nr, nc) = (rows.len() as i32, cols.len() as i32);
    if ci >= nc {
        ci = 0;
        ri += 1;
    } else if ci < 0 {
        ci = nc - 1;
        ri -= 1;
    }
    if ri >= nr {
        ri = 0;
        if dr != 0 {
            ci = (ci + 1) % nc;
        }
    } else if ri < 0 {
        ri = nr - 1;
        if dr != 0 {
            ci = (ci - 1).rem_euclid(nc);
        }
    }
    let (r, c) = (rows[ri as usize], cols[ci as usize]);
    if one {
        change_selection(t, r, c, false, false);
    } else {
        rs.set_anchor(r);
        cs.set_anchor(c);
        move_lead(t, r, c);
    }
    true
}

/// Selected cells as tab separated text.
pub fn selected_text(t: Component) -> Option<String> {
    let (ra, ca) = (t.prop_bool("rowSelectionAllowed"), t.prop_bool("columnSelectionAllowed"));
    if !ra && !ca {
        return None;
    }
    let rows = if ra { t.row_selection().indices() } else { (0..t.row_count()).collect() };
    let cols = if ca { t.column_selection().indices() } else { (0..t.column_count()).collect() };
    if rows.is_empty() || cols.is_empty() {
        return None;
    }
    let text: Vec<String> = rows.iter().map(|r| cols.iter().map(|c| value_text(&t.cell_value(*r, *c))).collect::<Vec<_>>().join("\t")).collect();
    Some(text.join("\n"))
}

/// Copies the selected cells as tab separated text.
fn copy(t: Component) {
    if let Some(s) = selected_text(t) {
        super::clipboard::set_text(&s);
    }
}

/// Component that gets the focus when editing.
fn editor_focus_component(t: Component) -> Option<Component> {
    state(t).editing.borrow().as_ref().map(|e| e.editor.focus_component().unwrap_or(e.component))
}

/// Moves focus to the editor component (F2).
fn start_edit_focus(t: Component) {
    if let Some(e) = editor_focus_component(t) {
        e.request_focus();
        if e.kind().is_text_field() && ui_manager::get_bool("Table.editorSelectAllOnStartEditing") {
            e.select_all();
        }
    }
}

//---- events ----

fn handle_mouse(t: Component, m: &MouseEvent) -> bool {
    let menu = if crate::util::system_info::is_macos() { m.is_meta_down() } else { m.is_control_down() };
    match m.kind {
        MouseEventKind::Pressed if m.is_left() => {
            if t.is_table_editing() && !t.stop_cell_editing() {
                if let Some(e) = editor_focus_component(t) {
                    e.request_focus();
                }
                return true;
            }
            let file_list = t.client_property_bool("Table.isFileList", false);
            let (Some(r), Some(c)) = (row_at(t, m.y), column_at(t, m.x)) else {
                if file_list && !m.is_shift_down() && !menu {
                    t.row_selection().clear();
                }
                return true;
            };
            let editor = t.is_cell_editable(r, c).then(|| cell_editor(t, c)).filter(|e| m.click_count >= e.click_count_to_start());
            match editor {
                Some(_) if t.edit_cell_at(r, c) => {
                    change_selection(t, r, c, menu, m.is_shift_down());
                    // forward event to editor
                    if let Some(e) = t.table_editor_component() {
                        let l = e.location();
                        editor_focus_component(t).unwrap_or(e).request_focus();
                        crate::ui::dispatch_event(e, &Event::Mouse(MouseEvent { click_count: 1, ..m.translated(-l.x, -l.y) }));
                    }
                }
                _ => {
                    if !t.has_focus() {
                        t.request_focus();
                    }
                    change_selection(t, r, c, menu, m.is_shift_down());
                }
            }
            true
        }
        MouseEventKind::Dragged if m.is_left() => {
            if let Some(e) = t.table_editor_component() {
                let l = e.location();
                crate::ui::dispatch_event(e, &Event::Mouse(m.translated(-l.x, -l.y)));
                return true;
            }
            if t.prop_bool("dragEnabled") {
                return true;
            }
            if let (Some(r), Some(c)) = (row_at(t, m.y), column_at(t, m.x)) {
                change_selection(t, r, c, menu, true);
            }
            true
        }
        MouseEventKind::Released => {
            if let Some(e) = t.table_editor_component() {
                let l = e.location();
                crate::ui::dispatch_event(e, &Event::Mouse(m.translated(-l.x, -l.y)));
            }
            true
        }
        _ => false,
    }
}

fn handle_key(t: Component, k: &KeyEvent) -> bool {
    match k.kind {
        KeyEventKind::Pressed => {
            // while editing with focus in the table, keys are forwarded to the editor (JTable.processKeyBinding())
            let ks = k.key_stroke();
            let action = if t.is_left_to_right() { None } else { input_maps::lookup_action("Table.ancestorInputMap.RightToLeft", &ks) }.or_else(|| input_maps::lookup_action("Table.ancestorInputMap", &ks));
            if let Some(e) = t.table_editor_component().filter(|e| t.has_focus() && !e.has_focus_within()) {
                if crate::ui::dispatch_event(e, &Event::Key(k.clone())) {
                    return true;
                }
            }
            action.is_some_and(|a| perform_action(t, &a))
        }
        KeyEventKind::Typed => {
            use crate::ui::event::modifiers::*;
            let Some(ch) = k.ch else { return false };
            if ch.is_control() || k.modifiers & (CTRL | META | ALT) != 0 || !t.has_focus() || t.client_property("JTable.autoStartsEdit").as_bool() == Some(false) {
                return false;
            }
            if !t.is_table_editing() {
                let (Some(r), Some(c)) = (t.row_selection().lead(), t.column_selection().lead()) else { return false };
                if !t.edit_cell_at(r, c) {
                    return false;
                }
                if t.prop_bool("surrendersFocusOnKeystroke") {
                    start_edit_focus(t);
                }
            }
            t.table_editor_component().is_some_and(|e| crate::ui::dispatch_event(e, &Event::Key(k.clone())))
        }
        _ => false,
    }
}

/// `BasicTableUI.Handler`
pub fn handle_event(t: Component, e: &Event) -> bool {
    if !t.is_enabled() {
        return false;
    }
    match e {
        Event::Mouse(m) => handle_mouse(t, m),
        Event::Key(k) => handle_key(t, k),
        Event::Focus(_) => {
            t.repaint();
            false
        }
        _ => false,
    }
}

/// Drop line rectangles for row and column.
pub fn drop_line_rects(t: Component, d: DropLocation) -> (Option<Rectangle>, Option<Rectangle>) {
    let h = d.insert_row.then(|| {
        let row = d.row;
        let y = if row >= t.row_count() {
            t.row_count().checked_sub(1).map(|r| cell_rect(t, r, d.column.min(t.column_count().saturating_sub(1)), true).bottom()).unwrap_or(0)
        } else {
            cell_rect(t, row, 0, true).y
        };
        let y = if y == 0 { -1 } else { y - 2 };
        Rectangle::new(0, y, total_width(t), 3)
    });
    let v = d.insert_column.then(|| {
        let ltr = t.is_left_to_right();
        let x = if d.column >= t.column_count() {
            let r = cell_rect(t, 0, t.column_count().saturating_sub(1), true);
            if ltr {
                r.right()
            } else {
                r.x
            }
        } else {
            let r = cell_rect(t, 0, d.column, true);
            if ltr {
                r.x
            } else {
                r.right()
            }
        };
        let x = if x == 0 { -1 } else { x - 2 };
        Rectangle::new(x, 0, 3, row_y(t, t.row_count()))
    });
    (h, v)
}

/// Location of a cell that contains a point.
pub fn cell_at(t: Component, p: Point) -> Option<(usize, usize)> {
    Some((row_at(t, p.y)?, column_at(t, p.x)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(adjust_sizes(200, &[(15, 75, i32::MAX), (15, 75, i32::MAX)], false), vec![100, 100]);
        assert_eq!(adjust_sizes(100, &[(15, 75, i32::MAX), (15, 75, i32::MAX)], false), vec![50, 50]);
        assert_eq!(adjust_sizes(300, &[(15, 75, 75), (15, 75, 1000)], false), vec![75, 225]);
        assert_eq!(DefaultTableModel::default().column_count(), 0);
    }

    #[test]
    fn sorting() {
        assert_eq!(compare(&Value::Int(10), &Value::Int(9)), Ordering::Greater);
        assert_eq!(compare(&Value::from("b"), &Value::from("A")), Ordering::Greater);
        assert_eq!(compare(&Value::from("a"), &Value::from("A")), Ordering::Less);
        assert_eq!(compare(&Value::Null, &Value::from("A")), Ordering::Less);
    }
}
