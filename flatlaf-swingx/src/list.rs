//! List with additional features (`JXList`).

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::list::{self, CellState, ListCellRenderer};
use flatlaf::swing::renderer;
use flatlaf::swing::table::{compare, SortOrder};
use flatlaf::ui::Kind;
use flatlaf::{Component, Point, Value};

use crate::highlighter::{ComponentAdapter, Highlighter, Highlighters};
use crate::renderer::{list_context, ComponentProvider, StringValue};
use crate::rollover::{self, Rollover};
use crate::table::format_value;

type Compare = Rc<dyn Fn(&Value, &Value) -> Ordering>;
type Filter = Rc<dyn Fn(usize, &Value) -> bool>;

pub(crate) struct Data {
    highlighters: Highlighters,
    rollover: Rc<Rollover>,
    /// items of the model
    items: RefCell<Vec<Value>>,
    /// index in the view to index in the model
    rows: RefCell<Vec<usize>>,
    sortable: Cell<bool>,
    order: Cell<Option<SortOrder>>,
    cycle: RefCell<Vec<Option<SortOrder>>>,
    comparator: RefCell<Option<Compare>>,
    filter: RefCell<Option<Filter>>,
    provider: RefCell<Option<Rc<dyn ComponentProvider>>>,
    renderer: RefCell<Option<ListCellRenderer>>,
}

component_type! {
    /// A list (`JXList`) with highlighters, sorting, filtering and rollover.
    ///
    /// The items of the component are the visible (sorted and filtered) ones.
    /// Use [`set_items`](JXList::set_items) to change the items.
    JXList, Data
}

impl JXList {
    /// Items can be sorted if `sortable` is `true`, but are not sorted initially.
    pub fn new(items: Vec<Value>, sortable: bool) -> JXList {
        let c = Component::list(items.clone());
        let rollover = Rollover::new(false);
        let l = JXList::attach(
            c,
            Data {
                highlighters: Highlighters::default(),
                rollover: rollover.clone(),
                rows: RefCell::new((0..items.len()).collect()),
                items: RefCell::new(items),
                sortable: Cell::new(sortable),
                order: Cell::new(None),
                cycle: RefCell::new(vec![Some(SortOrder::Ascending), Some(SortOrder::Descending)]),
                comparator: RefCell::default(),
                filter: RefCell::default(),
                provider: RefCell::default(),
                renderer: RefCell::default(),
            },
        );
        let label = renderer::new_default_renderer();
        label.set_name(Some("List.cellRenderer"));
        c.set_list_renderer(Some(Rc::new(move |c, value, st| {
            let Some(l) = JXList::of(c) else { return label };
            l.data.highlighters.reset();
            let custom = l.data.renderer.borrow().clone();
            let provider = l.data.provider.borrow().clone();
            let r = match (provider, custom) {
                (Some(p), _) => p.component(&list_context(c, value, st)),
                (_, Some(f)) => f(c, value, st),
                _ => {
                    list::configure_default_renderer(label, c, value, st);
                    if value.as_icon().is_none() {
                        label.set_text(&format_value(value));
                    }
                    label
                }
            };
            l.data.highlighters.apply(r, &l.adapter(st));
            r
        })));
        c.on_dispose(move || label.dispose());
        rollover::install(
            c,
            rollover,
            |c, x, y| list::index_at(c, Point::new(x, y)).map(|i| (i, 0)),
            |c, (row, _)| {
                let l = JXList::of(c)?;
                let p = l.data.provider.borrow().clone()?;
                let st = CellState { index: row, selected: c.list_selection().is_selected(row), focused: false };
                Some((p, list_context(c, &c.list_item(row)?, st)))
            },
        );
        crate::find::install(c);
        l
    }

    //---- items ----

    /// Replaces the items of the model. The selection is cleared.
    pub fn set_items(&self, items: Vec<Value>) {
        *self.data.items.borrow_mut() = items;
        self.component.list_selection().clear();
        self.update();
    }
    /// All items in the order of the model.
    pub fn items(&self) -> Vec<Value> {
        self.data.items.borrow().clone()
    }
    /// Number of visible items.
    pub fn element_count(&self) -> usize {
        self.data.rows.borrow().len()
    }
    pub fn convert_index_to_model(&self, i: usize) -> usize {
        self.data.rows.borrow()[i]
    }
    /// `None` if the item is hidden by a filter.
    pub fn convert_index_to_view(&self, i: usize) -> Option<usize> {
        self.data.rows.borrow().iter().position(|r| *r == i)
    }
    fn update(&self) {
        let sel = self.component.list_selection();
        let old = self.data.rows.borrow().clone();
        let items = self.data.items.borrow().clone();
        let selected: Vec<usize> = old.iter().enumerate().filter(|(i, r)| sel.is_selected(*i) && **r < items.len()).map(|(_, r)| *r).collect();
        let mut rows: Vec<usize> = (0..items.len()).collect();
        if let Some(f) = self.data.filter.borrow().as_ref() {
            rows.retain(|i| f(*i, &items[*i]));
        }
        if let Some(order) = self.data.order.get().filter(|_| self.data.sortable.get()) {
            let cmp = self.data.comparator.borrow().clone().unwrap_or_else(|| Rc::new(compare));
            rows.sort_by(|a, b| {
                let r = cmp(&items[*a], &items[*b]);
                if order == SortOrder::Ascending { r } else { r.reverse() }
            });
        }
        self.component.set_list_items(rows.iter().map(|i| items[*i].clone()).collect());
        for (i, r) in rows.iter().enumerate() {
            if selected.contains(r) {
                sel.add_interval(i, i);
            }
        }
        *self.data.rows.borrow_mut() = rows;
    }

    //---- sorting and filtering ----

    pub fn is_sortable(&self) -> bool {
        self.data.sortable.get()
    }
    /// Whether items can be sorted. Disabling it restores the order of the model.
    pub fn set_sortable(&self, sortable: bool) {
        if self.data.sortable.replace(sortable) != sortable {
            self.update();
        }
    }
    /// `None` if the items are not sorted.
    pub fn sort_order(&self) -> Option<SortOrder> {
        self.data.order.get().filter(|_| self.is_sortable())
    }
    pub fn set_sort_order(&self, order: Option<SortOrder>) {
        if self.is_sortable() && self.data.order.replace(order) != order {
            self.update();
        }
    }
    /// Uses the next order of the cycle.
    pub fn toggle_sort_order(&self) {
        let cycle = self.data.cycle.borrow().clone();
        let next = cycle.iter().position(|o| *o == self.sort_order()).map_or(0, |i| (i + 1) % cycle.len().max(1));
        if let Some(o) = cycle.get(next) {
            self.set_sort_order(*o);
        }
    }
    pub fn reset_sort_order(&self) {
        self.set_sort_order(None);
    }
    /// Sort orders used by [`toggle_sort_order`](Self::toggle_sort_order); `None` is unsorted.
    pub fn set_sort_order_cycle(&self, cycle: &[Option<SortOrder>]) {
        *self.data.cycle.borrow_mut() = cycle.to_vec();
    }
    pub fn set_comparator(&self, f: Option<impl Fn(&Value, &Value) -> Ordering + 'static>) {
        *self.data.comparator.borrow_mut() = f.map(|f| Rc::new(f) as Compare);
        self.update();
    }
    /// Shows only items for which the function (with parameters index in the model and item) returns `true`.
    pub fn set_filter(&self, f: Option<impl Fn(usize, &Value) -> bool + 'static>) {
        *self.data.filter.borrow_mut() = f.map(|f| Rc::new(f) as Filter);
        self.update();
    }

    //---- renderer ----

    /// Sets the renderer that is modified by the highlighters; `None` uses the default renderer.
    pub fn set_renderer(&self, r: Option<ListCellRenderer>) {
        *self.data.provider.borrow_mut() = None;
        *self.data.renderer.borrow_mut() = r;
        self.changed();
    }
    /// Uses a provider for the renderer components and the texts of items.
    pub fn set_provider(&self, p: Option<Rc<dyn ComponentProvider>>) {
        *self.data.provider.borrow_mut() = p;
        self.changed();
    }
    /// Shows texts created by a function.
    pub fn set_string_value(&self, s: StringValue) {
        self.set_provider(Some(Rc::new(crate::renderer::LabelProvider::new(s))));
    }
    /// Text of the item at the given index of the view.
    pub fn string_at(&self, i: usize) -> String {
        let v = self.component.list_item(i).unwrap_or(Value::Null);
        match self.data.provider.borrow().as_ref() {
            Some(p) => p.string(&v),
            None => format_value(&v),
        }
    }
    fn changed(&self) {
        self.component.revalidate();
        self.component.repaint();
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
    fn adapter(&self, st: CellState) -> ComponentAdapter {
        debug_assert!(self.component.kind() == Kind::List);
        ComponentAdapter {
            component: self.component,
            row: st.index,
            column: 0,
            selected: st.selected,
            focused: st.focused,
            editable: false,
            hierarchical: false,
            leaf: true,
            expanded: false,
            depth: 0,
            rollover: self.data.rollover.cell(),
            value: self.component.list_item(st.index).unwrap_or(Value::Null),
        }
    }

    /// Whether the row at the mouse location is available to highlighters, and links can be clicked.
    pub fn set_rollover_enabled(&self, enabled: bool) {
        self.data.rollover.set_enabled(self.component, enabled);
    }
    pub fn is_rollover_enabled(&self) -> bool {
        self.data.rollover.is_enabled()
    }
    /// Index at the mouse location.
    pub fn rollover_row(&self) -> Option<usize> {
        self.data.rollover.cell().map(|c| c.0)
    }
}
