//! Additional properties of table columns (`org.jdesktop.swingx.table`).

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::rc::Rc;

use flatlaf::swing::renderer::value_text;
use flatlaf::swing::table::{self, Comparator, RowSorter, TableColumn};
use flatlaf::swing::table_header;
use flatlaf::{Component, Value};

use crate::column_control::{all_columns, is_column_hideable, is_column_visible, set_column_hideable, set_column_visible, PACK_MARGIN};
use crate::highlighter::Highlighter;
use crate::renderer::{table_renderer, ComponentProvider};
use crate::JXTable;

pub(crate) struct ColumnData {
    pub highlighters: RefCell<Vec<Highlighter>>,
    pub provider: RefCell<Option<Rc<dyn ComponentProvider>>>,
    prototype: RefCell<Option<Value>>,
    tool_tip: RefCell<Option<String>>,
    sortable: Cell<bool>,
    comparator: RefCell<Option<Comparator>>,
}

impl ColumnData {
    pub fn configure_sorter(&self, s: &RowSorter, column: usize) {
        s.set_sortable(column, self.sortable.get());
        if let Some(c) = self.comparator.borrow().clone() {
            s.set_comparator(column, c);
        }
    }
}

/// A column of a [`JXTable`] (`TableColumnExt`).
#[derive(Clone)]
pub struct TableColumnExt {
    table: Component,
    column: Rc<TableColumn>,
    data: Rc<ColumnData>,
}

impl TableColumnExt {
    pub(crate) fn new(t: &JXTable, model_column: usize) -> Option<TableColumnExt> {
        let table = t.component();
        let column = all_columns(table).into_iter().find(|c| c.model_index == model_column)?;
        let data = t
            .column_data()
            .borrow_mut()
            .entry(model_column)
            .or_insert_with(|| {
                Rc::new(ColumnData {
                    highlighters: RefCell::default(),
                    provider: RefCell::default(),
                    prototype: RefCell::default(),
                    tool_tip: RefCell::default(),
                    sortable: Cell::new(true),
                    comparator: RefCell::default(),
                })
            })
            .clone();
        Some(TableColumnExt { table, column, data })
    }

    /// The basic properties.
    pub fn column(&self) -> &Rc<TableColumn> {
        &self.column
    }
    pub fn model_index(&self) -> usize {
        self.column.model_index
    }
    pub fn title(&self) -> String {
        value_text(&self.column.header_value.borrow())
    }
    pub fn set_title(&self, title: &str) {
        *self.column.header_value.borrow_mut() = Value::str(title);
        self.changed();
    }
    pub fn is_visible(&self) -> bool {
        is_column_visible(self.table, &self.column)
    }
    /// Shows or hides the column. The last visible column can not be hidden.
    pub fn set_visible(&self, visible: bool) {
        if visible != self.is_visible() {
            set_column_visible(self.table, &self.column, visible);
        }
    }
    /// Whether the column is in the popup menu of the column control.
    pub fn is_hideable(&self) -> bool {
        is_column_hideable(self.table, self.model_index())
    }
    pub fn set_hideable(&self, hideable: bool) {
        set_column_hideable(self.table, self.model_index(), hideable);
    }
    pub fn is_editable(&self) -> bool {
        self.column.editable.get()
    }
    pub fn set_editable(&self, editable: bool) {
        self.column.editable.set(editable);
        self.changed();
    }
    pub fn is_sortable(&self) -> bool {
        self.data.sortable.get()
    }
    /// Whether the user can sort rows by this column.
    pub fn set_sortable(&self, sortable: bool) {
        self.data.sortable.set(sortable);
        self.configure_sorter();
    }
    pub fn set_comparator(&self, f: impl Fn(&Value, &Value) -> Ordering + 'static) {
        *self.data.comparator.borrow_mut() = Some(Rc::new(f));
        self.configure_sorter();
    }
    fn configure_sorter(&self) {
        if let Some(s) = self.table.row_sorter() {
            self.data.configure_sorter(&s, self.model_index());
            self.table.set_sort_keys(s.sort_keys());
        }
    }
    /// Tool tip of the column header.
    pub fn tool_tip_text(&self) -> Option<String> {
        self.data.tool_tip.borrow().clone()
    }
    pub fn set_tool_tip_text(&self, text: Option<&str>) {
        *self.data.tool_tip.borrow_mut() = text.map(Into::into);
        let table = self.table;
        if let Some(h) = table.table_header() {
            h.set_tooltip_provider(move |_, p| {
                let t = JXTable::of(table)?;
                let i = table_header::column_at(h, p.x)?;
                t.column_ext(table.convert_column_to_model(i))?.tool_tip_text()
            });
        }
    }
    pub fn prototype_value(&self) -> Option<Value> {
        self.data.prototype.borrow().clone()
    }
    /// Value used to calculate the width of the column.
    pub fn set_prototype_value(&self, v: Option<Value>) {
        *self.data.prototype.borrow_mut() = v;
        if let (Some(t), Some(i)) = (JXTable::of(self.table), self.view_index()) {
            self.column.set_preferred_width(t.column_factory().column_width(&t, i));
            self.changed();
        }
    }
    fn view_index(&self) -> Option<usize> {
        self.table.table_columns().iter().position(|c| Rc::ptr_eq(c, &self.column))
    }
    pub fn highlighters(&self) -> Vec<Highlighter> {
        self.data.highlighters.borrow().clone()
    }
    /// Highlighters applied after the ones of the table.
    pub fn set_highlighters(&self, h: Vec<Highlighter>) {
        *self.data.highlighters.borrow_mut() = h;
        self.table.repaint();
    }
    pub fn add_highlighter(&self, h: Highlighter) {
        self.data.highlighters.borrow_mut().push(h);
        self.table.repaint();
    }
    /// Uses a provider for the renderer components and texts.
    pub fn set_provider(&self, p: Option<Rc<dyn ComponentProvider>>) {
        *self.column.renderer.borrow_mut() = p.clone().map(table_renderer);
        *self.data.provider.borrow_mut() = p;
        self.changed();
    }
    fn changed(&self) {
        if let Some(h) = self.table.table_header() {
            h.repaint();
        }
        self.table.revalidate();
        self.table.repaint();
    }
}

/// Configures the columns of tables (`ColumnFactory`).
pub trait ColumnFactory {
    /// Invoked for every column after the model was set.
    fn configure_column(&self, _table: &JXTable, _column: &TableColumnExt) {}
    /// Initial width of a column (index in the view).
    fn column_width(&self, table: &JXTable, column: usize) -> i32 {
        default_column_width(table, column)
    }
    /// Space at both sides of the content of a packed column.
    fn pack_margin(&self) -> i32 {
        PACK_MARGIN
    }
}

/// Width of the header and the prototype value; at least 75 without prototype value.
pub fn default_column_width(table: &JXTable, column: usize) -> i32 {
    let c = table.component();
    let header = c.table_header().map_or(0, |h| table_header::header_renderer(h, column).0.preferred_size().width);
    match table.column_ext(c.convert_column_to_model(column)).and_then(|c| c.prototype_value()) {
        Some(v) => header.max(table::renderer_for_value(c, column, &v).preferred_size().width + c.prop("intercellSpacing").as_dimension().map_or(0, |d| d.width)),
        None => header.max(75),
    }
}

struct DefaultColumnFactory;
impl ColumnFactory for DefaultColumnFactory {}

thread_local! {
    static FACTORY: RefCell<Rc<dyn ColumnFactory>> = RefCell::new(Rc::new(DefaultColumnFactory));
}

pub(crate) fn default_factory() -> Rc<dyn ColumnFactory> {
    FACTORY.with(|f| f.borrow().clone())
}
/// Sets the factory used for new tables (`ColumnFactory.setInstance()`).
pub fn set_default_column_factory(f: Rc<dyn ColumnFactory>) {
    FACTORY.with(|x| *x.borrow_mut() = f);
}
