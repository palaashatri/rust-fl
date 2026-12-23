//! Table that shows a tree in one of its columns (`JXTreeTable`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::icons::{with_tree_icon_color, Icon};
use flatlaf::swing::renderer;
use flatlaf::swing::table::{self, ColumnClass, DefaultCellEditor, TableCellEditor, TableModel};
use flatlaf::swing::tree::{self, DefaultTreeModel, NodeId, TreeCellRenderer, TreeCellState, TreeModel};
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::{ComponentUI, Kind, LayoutManager};
use flatlaf::{Component, Dimension, Rectangle, Value};

use crate::date_picker::date_cell;
use crate::table::{cell_text, group_digits, JXTable};
use crate::tree::{depth, set_default_icon};

/// Model of a tree table; the structure of the tree is defined by [`TreeModel`].
pub trait TreeTableModel: TreeModel {
    fn column_count(&self) -> usize;
    fn column_name(&self, column: usize) -> String;
    fn column_class(&self, _column: usize) -> ColumnClass {
        ColumnClass::Object
    }
    fn value_at(&self, node: NodeId, column: usize) -> Value;
    fn set_value_at(&self, _value: Value, _node: NodeId, _column: usize) {}
    fn is_cell_editable(&self, _node: NodeId, _column: usize) -> bool {
        false
    }
    /// Column that shows the tree.
    fn hierarchical_column(&self) -> usize {
        0
    }
}

/// Model that stores nodes with a value for each column (`DefaultTreeTableModel`).
pub struct DefaultTreeTableModel {
    columns: RefCell<Vec<String>>,
    tree: DefaultTreeModel,
    rows: RefCell<Vec<(NodeId, Vec<Value>)>>,
    editable: bool,
}

impl DefaultTreeTableModel {
    /// Creates a model with a root node (which has ID 0).
    pub fn new(columns: &[&str], root: Vec<Value>) -> DefaultTreeTableModel {
        DefaultTreeTableModel { columns: RefCell::new(columns.iter().map(|c| c.to_string()).collect()), tree: DefaultTreeModel::new(""), rows: RefCell::new(vec![(0, root)]), editable: true }
    }
    /// Whether cells can be edited; a cell is editable if the node has a value for its column.
    pub fn with_editable(self, editable: bool) -> DefaultTreeTableModel {
        DefaultTreeTableModel { editable, ..self }
    }
    pub fn set_column_names(&self, columns: &[&str]) {
        *self.columns.borrow_mut() = columns.iter().map(|c| c.to_string()).collect();
    }
    /// Adds a node; [`JXTreeTable::tree_table_changed`] must be invoked if the model is already shown.
    pub fn add(&self, parent: NodeId, values: Vec<Value>) -> NodeId {
        self.insert(parent, self.tree.child_count(parent), values)
    }
    pub fn insert(&self, parent: NodeId, index: usize, values: Vec<Value>) -> NodeId {
        let n = self.tree.insert(parent, index, "");
        self.rows.borrow_mut().push((n, values));
        n
    }
    /// Marks a node as folder, even if it has no children.
    pub fn set_allows_children(&self, node: NodeId, v: bool) {
        self.tree.set_allows_children(node, v);
    }
    /// The nodes from the root to the given one.
    pub fn path_to_root(&self, node: NodeId) -> Vec<NodeId> {
        let mut v: Vec<NodeId> = std::iter::successors(Some(node), |n| self.tree.parent(*n)).collect();
        v.reverse();
        v
    }
    /// Removes a node and all its descendants.
    pub fn remove(&self, node: NodeId) {
        for i in (0..self.tree.child_count(node)).rev() {
            if let Some(c) = self.tree.child(node, i) {
                self.remove(c);
            }
        }
        self.tree.remove(node);
        self.rows.borrow_mut().retain(|r| r.0 != node);
    }
}

impl TreeModel for DefaultTreeTableModel {
    fn root(&self) -> Option<NodeId> {
        self.tree.root()
    }
    fn parent(&self, node: NodeId) -> Option<NodeId> {
        self.tree.parent(node)
    }
    fn child_count(&self, node: NodeId) -> usize {
        self.tree.child_count(node)
    }
    fn child(&self, node: NodeId, index: usize) -> Option<NodeId> {
        self.tree.child(node, index)
    }
    fn is_leaf(&self, node: NodeId) -> bool {
        self.tree.is_leaf(node)
    }
    fn value(&self, node: NodeId) -> Value {
        self.value_at(node, 0)
    }
}

impl TreeTableModel for DefaultTreeTableModel {
    fn column_count(&self) -> usize {
        self.columns.borrow().len()
    }
    fn column_name(&self, column: usize) -> String {
        self.columns.borrow().get(column).cloned().unwrap_or_default()
    }
    fn value_at(&self, node: NodeId, column: usize) -> Value {
        self.rows.borrow().iter().find(|r| r.0 == node).and_then(|r| r.1.get(column).cloned()).unwrap_or(Value::Null)
    }
    fn set_value_at(&self, value: Value, node: NodeId, column: usize) {
        if let Some(v) = self.rows.borrow_mut().iter_mut().find(|r| r.0 == node).and_then(|r| r.1.get_mut(column)) {
            *v = value;
        }
    }
    fn is_cell_editable(&self, node: NodeId, column: usize) -> bool {
        self.editable && self.rows.borrow().iter().any(|r| r.0 == node && column < r.1.len())
    }
}

struct FileNode {
    path: PathBuf,
    parent: Option<NodeId>,
    directory: bool,
    size: u64,
    modified: Option<std::time::SystemTime>,
    /// read when needed
    children: Option<Vec<NodeId>>,
}

/// Shows the files of a directory (`FileSystemModel`). Directories are read when they are expanded.
pub struct FileSystemModel {
    nodes: RefCell<Vec<FileNode>>,
}

impl FileSystemModel {
    pub fn new(root: impl AsRef<Path>) -> FileSystemModel {
        FileSystemModel { nodes: RefCell::new(vec![FileSystemModel::node(root.as_ref().to_path_buf(), None)]) }
    }
    fn node(path: PathBuf, parent: Option<NodeId>) -> FileNode {
        let m = std::fs::metadata(&path).ok();
        let directory = m.as_ref().is_some_and(|m| m.is_dir());
        FileNode { directory, size: m.as_ref().filter(|m| m.is_file()).map_or(0, |m| m.len()), modified: m.and_then(|m| m.modified().ok()), path, parent, children: None }
    }
    pub fn path(&self, node: NodeId) -> Option<PathBuf> {
        self.nodes.borrow().get(node).map(|n| n.path.clone())
    }
    fn with_children<R>(&self, node: NodeId, f: impl FnOnce(&[NodeId]) -> R) -> R {
        let unread = self.nodes.borrow().get(node).filter(|n| n.directory && n.children.is_none()).map(|n| n.path.clone());
        if let Some(dir) = unread {
            let mut files: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
            files.sort();
            let mut nodes = self.nodes.borrow_mut();
            let first = nodes.len();
            nodes.extend(files.into_iter().map(|p| FileSystemModel::node(p, Some(node))));
            nodes[node].children = Some((first..nodes.len()).collect());
        }
        f(self.nodes.borrow().get(node).and_then(|n| n.children.as_deref()).unwrap_or_default())
    }
}

impl TreeModel for FileSystemModel {
    fn root(&self) -> Option<NodeId> {
        Some(0)
    }
    fn parent(&self, node: NodeId) -> Option<NodeId> {
        self.nodes.borrow().get(node)?.parent
    }
    fn child_count(&self, node: NodeId) -> usize {
        self.with_children(node, |c| c.len())
    }
    fn child(&self, node: NodeId, index: usize) -> Option<NodeId> {
        self.with_children(node, |c| c.get(index).copied())
    }
    fn is_leaf(&self, node: NodeId) -> bool {
        !self.nodes.borrow().get(node).is_some_and(|n| n.directory)
    }
    fn value(&self, node: NodeId) -> Value {
        self.value_at(node, 0)
    }
}

impl TreeTableModel for FileSystemModel {
    fn column_count(&self) -> usize {
        4
    }
    fn column_name(&self, column: usize) -> String {
        ["Name", "Size", "Directory", "Modification Date"].get(column).map(|s| s.to_string()).unwrap_or_default()
    }
    fn column_class(&self, column: usize) -> ColumnClass {
        match column {
            1 => ColumnClass::Number,
            2 => ColumnClass::Boolean,
            _ => ColumnClass::Object,
        }
    }
    fn value_at(&self, node: NodeId, column: usize) -> Value {
        let nodes = self.nodes.borrow();
        let Some(n) = nodes.get(node) else { return Value::Null };
        match column {
            0 => Value::str(&n.path.file_name().unwrap_or(n.path.as_os_str()).to_string_lossy()),
            1 => i32::try_from(n.size).map_or_else(|_| Value::str(&group_digits(&n.size.to_string())), Value::Int),
            2 => Value::Bool(n.directory),
            3 => date_cell(n.modified.map(|t| chrono::DateTime::<chrono::Local>::from(t).date_naive())),
            _ => Value::Null,
        }
    }
}

/// Table model for the visible rows of the tree.
struct Adapter {
    model: Rc<dyn TreeTableModel>,
    tree: Component,
}

impl TableModel for Adapter {
    fn row_count(&self) -> usize {
        self.tree.tree_rows().len()
    }
    fn column_count(&self) -> usize {
        self.model.column_count()
    }
    fn column_name(&self, column: usize) -> String {
        self.model.column_name(column)
    }
    fn column_class(&self, column: usize) -> ColumnClass {
        self.model.column_class(column)
    }
    fn value_at(&self, row: usize, column: usize) -> Value {
        self.tree.node_of_row(row).map_or(Value::Null, |n| self.model.value_at(n, column))
    }
    fn set_value_at(&self, value: Value, row: usize, column: usize) {
        if let Some(n) = self.tree.node_of_row(row) {
            self.model.set_value_at(value, n, column);
        }
    }
    fn is_cell_editable(&self, row: usize, column: usize) -> bool {
        self.tree.node_of_row(row).is_some_and(|n| self.model.is_cell_editable(n, column))
    }
}

pub(crate) struct Data {
    table: JXTable,
    model: RefCell<Rc<dyn TreeTableModel>>,
    /// Holds expanded nodes and calculates locations. It is not shown.
    tree: Component,
}

component_type! {
    /// A table (`JXTreeTable`) that shows the nodes of a tree. Rows can not be sorted.
    JXTreeTable, Data
}

impl JXTreeTable {
    pub fn new(model: Rc<dyn TreeTableModel>) -> JXTreeTable {
        let tree = Component::tree(model.clone());
        renderer::as_renderer(tree);
        tree.set_prop("rootVisible", false);
        tree.set_prop("showsRootHandles", true);
        tree.set_visible(false);
        let table = JXTable::new(Rc::new(Adapter { model: model.clone(), tree }));
        table.set_sortable(false);
        let c = table.component();
        // receives changes of the look and feel and is disposed together with the table
        c.add(tree);
        table.set_adapter_hook(move |a| {
            let m = tree.tree_model();
            a.hierarchical = JXTreeTable::of(c).is_some_and(|t| t.is_hierarchical(a.column));
            if let Some(n) = tree.node_of_row(a.row) {
                (a.leaf, a.expanded, a.depth) = (m.is_leaf(n), tree.is_node_expanded(n), depth(&*m, n));
            }
        });
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| JXTreeTable::of(c).is_some_and(|t| t.handle_event(e))));
        let t = JXTreeTable::attach(c, Data { table, model: RefCell::new(model), tree });
        t.init_column();
        t
    }
    /// The features of the table.
    pub fn table(&self) -> &JXTable {
        &self.data.table
    }
    pub fn tree_table_model(&self) -> Rc<dyn TreeTableModel> {
        self.data.model.borrow().clone()
    }
    pub fn set_tree_table_model(&self, model: Rc<dyn TreeTableModel>) {
        self.component.cancel_cell_editing();
        *self.data.model.borrow_mut() = model.clone();
        self.data.tree.set_tree_model(model.clone());
        self.data.table.set_table_model(Rc::new(Adapter { model, tree: self.data.tree }));
        self.init_column();
    }
    /// Must be invoked after nodes of the model have been added, removed or changed.
    pub fn tree_table_changed(&self) {
        self.change_rows(|tree| tree.tree_changed());
    }
    /// Sets renderer and editor of the column that shows the tree.
    fn init_column(&self) {
        let h = self.tree_table_model().hierarchical_column();
        let Some(col) = self.component.table_columns().into_iter().find(|c| c.model_index == h) else { return };
        let tree = self.data.tree;
        let r = renderer::new_default_renderer();
        let row = Rc::new(Cell::new(0));
        let ui_row = row.clone();
        r.set_ui_factory(move |_| Rc::new(TreeCellUI { tree, row: ui_row.clone(), text: true }));
        self.component.on_dispose(move || r.dispose());
        *col.renderer.borrow_mut() = Some(Rc::new(move |t, value, st| {
            table::configure_default_renderer(r, t, value, st, ColumnClass::Object);
            r.set_text(&cell_text(value, ColumnClass::Object));
            row.set(st.row.unwrap_or(0));
            r
        }));
        *col.editor.borrow_mut() = Some(Rc::new(TreeCellEditor::new(tree)));
    }
    fn is_hierarchical(&self, column: usize) -> bool {
        self.component.convert_column_to_model(column) == self.tree_table_model().hierarchical_column()
    }

    /// Changes the visible rows and keeps the selection.
    fn change_rows(&self, f: impl FnOnce(Component)) {
        let (c, tree) = (self.component, self.data.tree);
        c.stop_cell_editing();
        let columns = c.column_selection().indices();
        let lead = c.column_selection().lead();
        tree.set_selected_nodes(&self.selected_nodes());
        f(tree);
        let nodes = tree.selected_nodes();
        c.table_data_changed();
        for r in nodes.iter().filter_map(|n| tree.row_of_node(*n)) {
            c.row_selection().add_interval(r, r);
        }
        columns.iter().for_each(|i| c.column_selection().add_interval(*i, *i));
        lead.into_iter().for_each(|i| c.column_selection().move_lead(i));
    }

    //---- nodes ----

    pub fn node_of_row(&self, row: usize) -> Option<NodeId> {
        self.data.tree.node_of_row(row)
    }
    pub fn row_of_node(&self, node: NodeId) -> Option<usize> {
        self.data.tree.row_of_node(node)
    }
    pub fn selected_nodes(&self) -> Vec<NodeId> {
        self.component.row_selection().indices().into_iter().filter_map(|r| self.node_of_row(r)).collect()
    }
    pub fn is_expanded(&self, node: NodeId) -> bool {
        self.data.tree.is_node_expanded(node)
    }
    pub fn expand_node(&self, node: NodeId) {
        self.change_rows(|t| t.expand_node(node));
    }
    /// If a descendant is selected, then the collapsed node becomes selected.
    pub fn collapse_node(&self, node: NodeId) {
        self.change_rows(|t| t.collapse_node(node));
    }
    pub fn expand_all(&self) {
        self.change_rows(crate::tree::expand_all);
    }
    pub fn collapse_all(&self) {
        self.change_rows(crate::tree::collapse_all);
    }
    pub fn is_row_expanded(&self, row: usize) -> bool {
        self.node_of_row(row).is_some_and(|n| self.is_expanded(n))
    }
    pub fn expand_row(&self, row: usize) {
        self.node_of_row(row).into_iter().for_each(|n| self.expand_node(n));
    }
    pub fn collapse_row(&self, row: usize) {
        self.node_of_row(row).into_iter().for_each(|n| self.collapse_node(n));
    }
    /// Whether all ancestors of a node are expanded.
    pub fn is_node_visible(&self, node: NodeId) -> bool {
        self.tree_table_model().parent(node).is_none_or(|p| self.is_expanded(p))
    }
    /// Expands the ancestors of a node and scrolls to its row.
    pub fn scroll_node_to_visible(&self, node: NodeId) {
        if let Some(p) = self.tree_table_model().parent(node).filter(|p| !self.is_expanded(*p)) {
            self.expand_node(p);
        }
        if let Some(r) = self.row_of_node(node) {
            let c = self.component;
            flatlaf::swing::scroll::scroll_rect_to_visible(c, table::cell_rect(c, r, 0, true));
        }
    }
    /// Node at a location in the table.
    pub fn node_at(&self, x: i32, y: i32) -> Option<NodeId> {
        self.node_of_row(table::cell_at(self.component, flatlaf::Point::new(x, y))?.0)
    }
    /// Adds a function that can prevent that nodes are expanded (`true`) or collapsed (`false`).
    pub fn on_will_expand(&self, f: impl Fn(&JXTreeTable, NodeId, bool) -> bool + 'static) {
        let c = self.component;
        self.data.tree.on_tree_will_expand(move |_, n, expand| JXTreeTable::of(c).is_none_or(|t| f(&t, n, expand)));
    }
    /// Adds a function that is invoked after a node was expanded (`true`) or collapsed (`false`).
    pub fn on_expansion(&self, f: impl Fn(&JXTreeTable, NodeId, bool) + 'static) {
        let c = self.component;
        self.data.tree.on_tree_expansion(move |_, n, expanded| JXTreeTable::of(c).into_iter().for_each(|t| f(&t, n, expanded)));
    }
    /// Sets the renderer for the nodes, which gets the text of the cell as value.
    pub fn set_tree_renderer(&self, r: Option<TreeCellRenderer>) {
        self.data.tree.set_tree_renderer(r);
        self.component.repaint();
    }
    fn set_icon(&self, prop: &'static str, icon: Option<Rc<dyn Icon>>) {
        self.data.tree.set_prop(prop, icon.map_or(Value::Null, Value::Icon));
        self.component.repaint();
    }
    /// Icon of the control of expanded nodes; `None` for that of the look and feel.
    pub fn set_expanded_icon(&self, icon: Option<Rc<dyn Icon>>) {
        self.set_icon("expandedIcon", icon);
    }
    pub fn set_collapsed_icon(&self, icon: Option<Rc<dyn Icon>>) {
        self.set_icon("collapsedIcon", icon);
    }
    /// Icon of expanded nodes; `None` for that of the look and feel.
    pub fn set_open_icon(&self, icon: Option<Rc<dyn Icon>>) {
        self.set_icon("openIcon", icon);
    }
    pub fn set_closed_icon(&self, icon: Option<Rc<dyn Icon>>) {
        self.set_icon("closedIcon", icon);
    }
    pub fn set_leaf_icon(&self, icon: Option<Rc<dyn Icon>>) {
        self.set_icon("leafIcon", icon);
    }
    pub fn is_root_visible(&self) -> bool {
        self.data.tree.prop_bool("rootVisible")
    }
    pub fn shows_root_handles(&self) -> bool {
        self.data.tree.prop_bool("showsRootHandles")
    }
    /// The root node is not visible by default.
    pub fn set_root_visible(&self, visible: bool) {
        self.change_rows(|t| t.set_prop("rootVisible", visible));
    }
    pub fn set_shows_root_handles(&self, visible: bool) {
        self.change_rows(|t| t.set_prop("showsRootHandles", visible));
    }

    /// Expands or collapses a node if its arrow is clicked.
    fn handle_event(&self, e: &Event) -> bool {
        let Event::Mouse(m) = e else { return false };
        let (c, tree) = (self.component, self.data.tree);
        if m.kind != MouseEventKind::Pressed || !m.is_left() || !c.is_enabled() {
            return false;
        }
        let Some((row, column)) = table::cell_at(c, m.point()).filter(|p| self.is_hierarchical(p.1)) else { return false };
        let cell = table::cell_rect(c, row, column, false);
        tree.set_bounds(Rectangle::new(0, 0, cell.width, 0));
        let Some(r) = tree.tree_rows().get(row).copied() else { return false };
        if !tree::is_in_expand_control(tree, &r, m.x - cell.x) {
            return false;
        }
        if !c.has_focus() {
            c.request_focus();
        }
        if self.is_expanded(r.node) {
            self.collapse_node(r.node);
        } else {
            self.expand_node(r.node);
        }
        true
    }
}

/// Paints arrow, icon and text of a node in a cell of a table. The renderer component is a label.
struct TreeCellUI {
    tree: Component,
    row: Rc<Cell<usize>>,
    text: bool,
}

impl TreeCellUI {
    /// Renderer component and bounds of a node in a cell with the given size.
    fn node(&self, c: Component, width: i32, height: i32) -> Option<(tree::Row, Component, Rectangle)> {
        let tree = self.tree;
        tree.set_left_to_right(c.is_left_to_right());
        tree.set_enabled(c.parent().is_none_or(|p| p.is_enabled()));
        tree.set_bounds(Rectangle::new(0, 0, width, 0));
        let row = self.row.get();
        let r = tree.tree_rows().get(row).copied()?;
        let i = tree.insets();
        let x = tree::row_x(tree, r.depth);
        let m = tree.tree_model();
        let st = TreeCellState { node: r.node, row, selected: false, expanded: tree.is_node_expanded(r.node), leaf: m.is_leaf(r.node), focused: false };
        let l = tree::render(tree, &Value::str(&c.text()), st);
        set_default_icon(l, st);
        l.set_font(c.font());
        l.set_foreground(c.foreground());
        renderer::attach(l, tree);
        // text is truncated if it does not fit
        let b = if c.is_left_to_right() { Rectangle::new(i.left + x, 0, width - i.width() - x, height) } else { Rectangle::new(i.left, 0, width - i.width() - x, height) };
        Some((r, l, b))
    }
}

impl ComponentUI for TreeCellUI {
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some((r, l, b)) = self.node(c, c.width(), c.height()) else { return };
        let tree = self.tree;
        let selection = c.parent().and_then(|t| renderer::selection_colors(t).0);
        let icon_color = (selection.is_some() && c.background() == selection).then(|| c.foreground()).flatten();
        if tree::paints_expand_control(tree, &r) {
            let (_, right) = tree::child_indent();
            let x = if c.is_left_to_right() { b.x - right + 1 } else { b.right() + right - 1 };
            if let Some(i) = tree::expand_control_icon(tree, r.node) {
                with_tree_icon_color(icon_color, || i.paint_icon(Some(tree), g, tree::centered_x(tree, x, i.icon_width()), (c.height() - i.icon_height()) / 2));
            }
        }
        if !self.text {
            l.set_text("");
        }
        with_tree_icon_color(icon_color, || renderer::paint_renderer(g, l, tree, b));
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let (_, l, b) = self.node(c, i16::MAX as i32, 0)?;
        let d = l.preferred_size();
        Some(Dimension::new(i16::MAX as i32 - b.width + d.width, d.height))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Editor with a text field at the location of the text; arrow and icon are still visible.
struct TreeCellEditor {
    panel: Component,
    row: Rc<Cell<usize>>,
    editor: DefaultCellEditor,
    field: Component,
}

impl TreeCellEditor {
    fn new(tree: Component) -> TreeCellEditor {
        let field = Component::new(Kind::TextField);
        field.set_name(Some("Table.editor"));
        let row = Rc::new(Cell::new(0));
        let panel = Component::panel(Rc::new(EditorLayout { tree, row: row.clone() }));
        let ui_row = row.clone();
        panel.set_ui_factory(move |_| Rc::new(TreeCellUI { tree, row: ui_row.clone(), text: false }));
        panel.set_opaque(true);
        panel.add(field);
        field.on_action(move |_| panel.fire(flatlaf::ui::component::ListenerKind::Action));
        flatlaf::ui::add_event_handler(panel, Rc::new(move |_, e| matches!(e, Event::Key(_)) && flatlaf::ui::dispatch_event(field, e)));
        TreeCellEditor { panel, row, editor: DefaultCellEditor::new(field), field }
    }
}

impl TableCellEditor for TreeCellEditor {
    fn component(&self, table: Component, value: &Value, row: usize, column: usize) -> Component {
        self.row.set(row);
        self.editor.component(table, value, row, column);
        self.field.set_font(table.font());
        let (bg, fg) = if table.is_cell_selected(row, column) { renderer::selection_colors(table) } else { (table.background(), table.foreground()) };
        self.panel.set_background(bg);
        self.panel.set_foreground(fg);
        self.panel
    }
    fn value(&self) -> Option<Value> {
        self.editor.value()
    }
    fn focus_component(&self) -> Option<Component> {
        Some(self.field)
    }
    fn dispose(&self) {
        self.panel.dispose();
    }
}

struct EditorLayout {
    tree: Component,
    row: Rc<Cell<usize>>,
}

impl LayoutManager for EditorLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        parent.child(0).map(|c| c.preferred_size()).unwrap_or_default()
    }
    fn layout_container(&self, parent: Component) {
        let ui = TreeCellUI { tree: self.tree, row: self.row.clone(), text: false };
        let (Some(field), Some((_, l, b))) = (parent.child(0), ui.node(parent, parent.width(), parent.height())) else { return };
        let icon = l.icon().map_or(0, |i| i.icon_width() + l.prop_int("iconTextGap"));
        let x = if parent.is_left_to_right() { b.x + icon } else { b.x };
        field.set_bounds(Rectangle::new(x, 0, b.width - icon, b.height));
    }
}
