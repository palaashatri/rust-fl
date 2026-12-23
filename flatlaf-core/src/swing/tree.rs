//! Trees (`JTree`, `DefaultTreeModel`, `VariableHeightLayoutCache` and `BasicTreeUI`).

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Instant;

use super::constants::*;
use super::list;
use super::renderer::{self, value_text};
use super::scroll::{self, Scrollable};
use super::selection::SelectionMode;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::icons::Icon;
use crate::laf::input_maps;
use crate::style_fields;
use crate::ui::border::EmptyBorder;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::{Event, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind};
use crate::util::geom::{Dimension, Rectangle};
use crate::util::ui_scale::scale;

style_fields! {
    /// Properties of trees.
    pub struct TreeProps {
        "rootVisible" root_visible: bool = true,
        "showsRootHandles" shows_root_handles: bool = false,
        "rowHeight" row_height: i32 = 16,
        "visibleRowCount" visible_row_count: i32 = 20,
        "toggleClickCount" toggle_click_count: i32 = 2,
        "scrollsOnExpand" scrolls_on_expand: bool = true,
        "editable" editable: bool = false,
        "dragEnabled" drag_enabled: bool = false,
        "leafIcon" leaf_icon: Option<Rc<dyn Icon>> = None,
        "openIcon" open_icon: Option<Rc<dyn Icon>> = None,
        "closedIcon" closed_icon: Option<Rc<dyn Icon>> = None,
        "expandedIcon" expanded_icon: Option<Rc<dyn Icon>> = None,
        "collapsedIcon" collapsed_icon: Option<Rc<dyn Icon>> = None,
        "selectionBackground" selection_background: Option<crate::defaults::value::UIColor> = None,
        "selectionForeground" selection_foreground: Option<crate::defaults::value::UIColor> = None,
    }
}

/// Identifies a node in a tree model.
pub type NodeId = usize;

/// `TreeModel`; every node is identified by a number.
pub trait TreeModel {
    fn root(&self) -> Option<NodeId>;
    fn parent(&self, node: NodeId) -> Option<NodeId>;
    fn child_count(&self, node: NodeId) -> usize;
    fn child(&self, node: NodeId, index: usize) -> Option<NodeId>;
    fn is_leaf(&self, node: NodeId) -> bool {
        self.child_count(node) == 0
    }
    fn value(&self, node: NodeId) -> Value;
    fn set_value(&self, _node: NodeId, _value: Value) {}
}

struct Node {
    value: Value,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    allows_children: bool,
}

/// Tree model that stores the nodes (`DefaultTreeModel`).
#[derive(Default)]
pub struct DefaultTreeModel {
    nodes: RefCell<Vec<Option<Node>>>,
}

impl DefaultTreeModel {
    /// Creates a model with a root node (which has ID 0).
    pub fn new(root: impl Into<Value>) -> DefaultTreeModel {
        let m = DefaultTreeModel::default();
        m.nodes.borrow_mut().push(Some(Node { value: root.into(), parent: None, children: Vec::new(), allows_children: false }));
        m
    }
    /// Appends a child node.
    pub fn add(&self, parent: NodeId, value: impl Into<Value>) -> NodeId {
        let n = self.child_count(parent);
        self.insert(parent, n, value)
    }
    pub fn insert(&self, parent: NodeId, index: usize, value: impl Into<Value>) -> NodeId {
        let mut nodes = self.nodes.borrow_mut();
        let id = nodes.len();
        nodes.push(Some(Node { value: value.into(), parent: Some(parent), children: Vec::new(), allows_children: false }));
        if let Some(Some(p)) = nodes.get_mut(parent) {
            p.children.insert(index, id);
        }
        id
    }
    /// Removes a node and its children.
    pub fn remove(&self, node: NodeId) {
        let mut nodes = self.nodes.borrow_mut();
        let Some(n) = nodes.get_mut(node).and_then(|n| n.take()) else { return };
        if let Some(Some(p)) = n.parent.and_then(|p| nodes.get_mut(p)) {
            p.children.retain(|c| *c != node);
        }
        let mut stack = n.children;
        while let Some(i) = stack.pop() {
            if let Some(n) = nodes[i].take() {
                stack.extend(n.children);
            }
        }
    }
    /// Marks a node as folder, even if it has no children.
    pub fn set_allows_children(&self, node: NodeId, v: bool) {
        if let Some(Some(n)) = self.nodes.borrow_mut().get_mut(node) {
            n.allows_children = v;
        }
    }
    /// Sample model used by trees created without a model.
    pub fn sample() -> DefaultTreeModel {
        let m = DefaultTreeModel::new("JTree");
        for (name, children) in [
            ("colors", ["blue", "violet", "red", "yellow"]),
            ("sports", ["basketball", "soccer", "football", "hockey"]),
            ("food", ["hot dogs", "pizza", "ravioli", "bananas"]),
        ] {
            let p = m.add(0, name);
            for c in children {
                m.add(p, c);
            }
        }
        m
    }
}

impl TreeModel for DefaultTreeModel {
    fn root(&self) -> Option<NodeId> {
        self.nodes.borrow().first().is_some_and(|n| n.is_some()).then_some(0)
    }
    fn parent(&self, node: NodeId) -> Option<NodeId> {
        self.nodes.borrow().get(node)?.as_ref()?.parent
    }
    fn child_count(&self, node: NodeId) -> usize {
        self.nodes.borrow().get(node).and_then(|n| n.as_ref().map(|n| n.children.len())).unwrap_or(0)
    }
    fn child(&self, node: NodeId, index: usize) -> Option<NodeId> {
        self.nodes.borrow().get(node)?.as_ref()?.children.get(index).copied()
    }
    fn is_leaf(&self, node: NodeId) -> bool {
        self.nodes.borrow().get(node).and_then(|n| n.as_ref().map(|n| n.children.is_empty() && !n.allows_children)).unwrap_or(true)
    }
    fn value(&self, node: NodeId) -> Value {
        self.nodes.borrow().get(node).and_then(|n| n.as_ref().map(|n| n.value.clone())).unwrap_or(Value::Null)
    }
    fn set_value(&self, node: NodeId, value: Value) {
        if let Some(Some(n)) = self.nodes.borrow_mut().get_mut(node) {
            n.value = value;
        }
    }
}

/// State passed to cell renderers.
#[derive(Clone, Copy, Debug)]
pub struct TreeCellState {
    pub node: NodeId,
    pub row: usize,
    pub selected: bool,
    pub expanded: bool,
    pub leaf: bool,
    pub focused: bool,
}

/// Creates (or configures) a component for painting a node.
pub type TreeCellRenderer = Rc<dyn Fn(Component, &Value, TreeCellState) -> Component>;

/// Modifies the renderer component of a node before it is painted or measured.
/// Parameters are the tree, the renderer component and the state of the node. Also invoked before
/// the renderer, without component, for undoing the modifications for the previous node.
pub type TreeCellDecorator = Rc<dyn Fn(Component, Option<Component>, TreeCellState)>;

/// A visible row.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub node: NodeId,
    pub depth: usize,
    /// Bounds without insets of the tree in left-to-right orientation.
    bounds: Rectangle,
}

/// Drop location of a tree; `index` is `None` if dropped on a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeDropLocation {
    pub node: NodeId,
    pub index: Option<usize>,
}

/// Invoked before a node is expanded (`true`) or collapsed (`false`); returns whether to do so.
pub type TreeWillExpandListener = Rc<dyn Fn(Component, NodeId, bool) -> bool>;
/// Invoked after a node was expanded (`true`) or collapsed (`false`).
pub type TreeExpansionListener = Rc<dyn Fn(Component, NodeId, bool)>;

/// Data and state of a tree.
pub struct TreeState {
    model: RefCell<Rc<dyn TreeModel>>,
    expanded: RefCell<HashSet<NodeId>>,
    has_been_expanded: RefCell<HashSet<NodeId>>,
    rows: RefCell<Option<Rc<Vec<Row>>>>,
    selection: RefCell<Vec<NodeId>>,
    mode: Cell<SelectionMode>,
    lead: Cell<Option<NodeId>>,
    anchor: Cell<Option<NodeId>>,
    renderer: RefCell<Option<TreeCellRenderer>>,
    decorator: RefCell<Option<TreeCellDecorator>>,
    default_renderer: Cell<Option<Component>>,
    drop: Cell<Option<TreeDropLocation>>,
    editing: Cell<Option<NodeId>>,
    editor: Cell<Option<Component>>,
    typed: RefCell<(String, Option<Instant>)>,
    will_expand: RefCell<Vec<TreeWillExpandListener>>,
    expansion: RefCell<Vec<TreeExpansionListener>>,
}

pub(crate) fn init(c: Component) {
    c.set_model(Rc::new(TreeState {
        model: RefCell::new(Rc::new(DefaultTreeModel::sample())),
        expanded: RefCell::new(HashSet::from([0])),
        has_been_expanded: RefCell::new(HashSet::from([0])),
        rows: RefCell::new(None),
        selection: RefCell::default(),
        mode: Cell::new(SelectionMode::MultipleInterval),
        lead: Cell::new(None),
        anchor: Cell::new(None),
        renderer: RefCell::new(None),
        decorator: RefCell::new(None),
        default_renderer: Cell::new(None),
        drop: Cell::new(None),
        editing: Cell::new(None),
        editor: Cell::new(None),
        typed: RefCell::default(),
        will_expand: RefCell::default(),
        expansion: RefCell::default(),
    }));
}

pub(crate) fn dispose(c: Component) {
    reset_renderer(c);
}
/// Discards the default renderer (after look and feel has changed).
pub(crate) fn reset_renderer(c: Component) {
    if let Some(s) = c.model::<TreeState>() {
        s.rows.borrow_mut().take();
        if let Some(r) = s.default_renderer.take() {
            r.dispose();
        }
    }
}

pub(crate) fn state(c: Component) -> Rc<TreeState> {
    c.model::<TreeState>().expect("tree state")
}

impl Component {
    /// Creates a tree.
    pub fn tree(model: Rc<dyn TreeModel>) -> Component {
        let c = Component::new(Kind::Tree);
        c.set_tree_model(model);
        c
    }
    pub fn tree_model(self) -> Rc<dyn TreeModel> {
        state(self).model.borrow().clone()
    }
    pub fn set_tree_model(self, m: Rc<dyn TreeModel>) {
        let s = state(self);
        self.cancel_tree_editing();
        *s.selection.borrow_mut() = Vec::new();
        s.lead.set(None);
        s.anchor.set(None);
        let root: HashSet<NodeId> = m.root().into_iter().collect();
        *s.expanded.borrow_mut() = root.clone();
        *s.has_been_expanded.borrow_mut() = root;
        *s.model.borrow_mut() = m;
        self.tree_changed();
    }
    /// Must be invoked after nodes of the model have been added, removed or changed.
    pub fn tree_changed(self) {
        let s = state(self);
        s.rows.borrow_mut().take();
        self.revalidate();
        self.repaint();
        self.fire_property_change("model", &Value::Null, &Value::Null);
    }
    pub fn set_tree_renderer(self, r: Option<TreeCellRenderer>) {
        *state(self).renderer.borrow_mut() = r;
        self.tree_changed();
    }
    /// Sets a function that modifies the renderer components of all nodes.
    pub fn set_tree_cell_decorator(self, d: Option<TreeCellDecorator>) {
        *state(self).decorator.borrow_mut() = d;
        self.tree_changed();
    }
    /// Visible rows.
    pub fn tree_rows(self) -> Rc<Vec<Row>> {
        let s = state(self);
        if let Some(r) = s.rows.borrow().as_ref() {
            return r.clone();
        }
        let r = Rc::new(build_rows(self));
        *s.rows.borrow_mut() = Some(r.clone());
        r
    }
    pub fn row_of_node(self, node: NodeId) -> Option<usize> {
        self.tree_rows().iter().position(|r| r.node == node)
    }
    pub fn node_of_row(self, row: usize) -> Option<NodeId> {
        self.tree_rows().get(row).map(|r| r.node)
    }
    pub fn is_node_expanded(self, node: NodeId) -> bool {
        // all ancestors must be expanded as well
        let s = state(self);
        let m = self.tree_model();
        let e = s.expanded.borrow();
        let mut n = Some(node);
        while let Some(i) = n {
            if !e.contains(&i) {
                return false;
            }
            n = m.parent(i);
        }
        true
    }
    /// Adds a function that can prevent that nodes are expanded or collapsed.
    pub fn on_tree_will_expand(self, f: impl Fn(Component, NodeId, bool) -> bool + 'static) {
        state(self).will_expand.borrow_mut().push(Rc::new(f));
    }
    /// Adds a function that is invoked after a node was expanded or collapsed.
    pub fn on_tree_expansion(self, f: impl Fn(Component, NodeId, bool) + 'static) {
        state(self).expansion.borrow_mut().push(Rc::new(f));
    }
    fn tree_will_expand(self, node: NodeId, expand: bool) -> bool {
        let listeners = state(self).will_expand.borrow().clone();
        listeners.iter().all(|l| l(self, node, expand))
    }
    fn tree_expansion_changed(self, node: NodeId, expanded: bool) {
        self.fire(ListenerKind::Change);
        let listeners = state(self).expansion.borrow().clone();
        listeners.iter().for_each(|l| l(self, node, expanded));
    }
    /// Expands a node and all its ancestors. Fires change listeners.
    pub fn expand_node(self, node: NodeId) {
        let m = self.tree_model();
        if m.is_leaf(node) || self.is_node_expanded(node) {
            return;
        }
        let s = state(self);
        let mut closed: Vec<NodeId> = std::iter::successors(Some(node), |n| m.parent(*n)).filter(|n| !s.expanded.borrow().contains(n)).collect();
        closed.reverse();
        // ancestors first
        if !closed.iter().all(|n| self.tree_will_expand(*n, true)) {
            return;
        }
        let mut n = Some(node);
        while let Some(i) = n {
            s.expanded.borrow_mut().insert(i);
            s.has_been_expanded.borrow_mut().insert(i);
            n = m.parent(i);
        }
        self.tree_changed();
        closed.into_iter().for_each(|n| self.tree_expansion_changed(n, true));
    }
    pub fn collapse_node(self, node: NodeId) {
        let s = state(self);
        if !s.expanded.borrow().contains(&node) || !self.tree_will_expand(node, false) {
            return;
        }
        s.expanded.borrow_mut().remove(&node);
        // remove selected descendants from selection and select collapsed node instead
        let m = self.tree_model();
        let is_descendant = |n: NodeId| std::iter::successors(m.parent(n), |p| m.parent(*p)).any(|p| p == node);
        let n = s.selection.borrow().len();
        let mut sel: Vec<NodeId> = s.selection.borrow().iter().copied().filter(|n| !is_descendant(*n)).collect();
        let changed = sel.len() != n;
        if changed && !sel.contains(&node) {
            sel.push(node);
        }
        for l in [&s.lead, &s.anchor] {
            if l.get().is_some_and(is_descendant) {
                l.set(Some(node));
            }
        }
        if s.editing.get().is_some_and(is_descendant) {
            self.cancel_tree_editing();
        }
        self.tree_changed();
        if changed {
            *s.selection.borrow_mut() = sel;
            self.fire(ListenerKind::Selection);
        }
        self.tree_expansion_changed(node, false);
    }
    pub fn expand_row(self, row: usize) {
        if let Some(n) = self.node_of_row(row) {
            self.expand_node(n);
        }
    }
    pub fn collapse_row(self, row: usize) {
        if let Some(n) = self.node_of_row(row) {
            self.collapse_node(n);
        }
    }

    //---- selection ----

    pub fn set_tree_selection_mode(self, m: SelectionMode) {
        state(self).mode.set(m);
    }
    pub fn selected_nodes(self) -> Vec<NodeId> {
        state(self).selection.borrow().clone()
    }
    pub fn selected_node(self) -> Option<NodeId> {
        state(self).selection.borrow().first().copied()
    }
    pub fn is_node_selected(self, node: NodeId) -> bool {
        state(self).selection.borrow().contains(&node)
    }
    pub fn is_row_selected(self, row: usize) -> bool {
        self.node_of_row(row).is_some_and(|n| self.is_node_selected(n))
    }
    /// Sets the selected nodes; expands their ancestors.
    pub fn set_selected_nodes(self, nodes: &[NodeId]) {
        let s = state(self);
        let mut sel: Vec<NodeId> = Vec::new();
        for n in nodes {
            if !sel.contains(n) {
                sel.push(*n);
            }
        }
        if s.mode.get() == SelectionMode::Single {
            sel.truncate(1);
        }
        for n in &sel {
            if let Some(p) = self.tree_model().parent(*n) {
                self.expand_node(p);
            }
        }
        s.lead.set(sel.last().copied());
        s.anchor.set(sel.last().copied());
        self.update_selection(sel);
    }
    fn update_selection(self, sel: Vec<NodeId>) {
        let s = state(self);
        let old = s.selection.replace(sel);
        self.repaint();
        if old != *s.selection.borrow() {
            self.fire(ListenerKind::Selection);
        }
    }
    pub fn set_selected_rows(self, from: usize, to: usize) {
        self.set_row_interval(from, to);
    }
    fn set_row_interval(self, anchor: usize, lead: usize) {
        let rows = self.tree_rows();
        if anchor >= rows.len() || lead >= rows.len() {
            return;
        }
        let s = state(self);
        let single = s.mode.get() == SelectionMode::Single;
        let (a, b) = if single { (lead, lead) } else { (anchor.min(lead), anchor.max(lead)) };
        s.lead.set(Some(rows[lead].node));
        s.anchor.set(Some(rows[if single { lead } else { anchor }].node));
        self.update_selection((a..=b).map(|r| rows[r].node).collect());
    }
    pub fn add_selected_node(self, node: NodeId) {
        let s = state(self);
        if s.mode.get() == SelectionMode::Single {
            return self.set_selected_nodes(&[node]);
        }
        let mut sel = self.selected_nodes();
        if !sel.contains(&node) {
            sel.push(node);
        }
        s.lead.set(Some(node));
        if s.anchor.get().is_none() {
            s.anchor.set(Some(node));
        }
        self.update_selection(sel);
    }
    pub fn remove_selected_node(self, node: NodeId) {
        let sel = self.selected_nodes().into_iter().filter(|n| *n != node).collect();
        self.update_selection(sel);
    }
    pub fn clear_tree_selection(self) {
        self.update_selection(Vec::new());
    }
    /// Row where the last selection was started.
    pub fn anchor_row(self) -> Option<usize> {
        state(self).anchor.get().and_then(|n| self.row_of_node(n))
    }
    /// Row that has the keyboard focus.
    pub fn lead_row(self) -> Option<usize> {
        state(self).lead.get().and_then(|n| self.row_of_node(n))
    }
    pub fn set_tree_drop_location(self, d: Option<TreeDropLocation>) {
        state(self).drop.set(d);
        self.repaint();
    }
    pub fn scroll_node_to_visible(self, node: NodeId) {
        if let Some(p) = self.tree_model().parent(node) {
            self.expand_node(p);
        }
        if let Some(r) = self.row_of_node(node) {
            scroll_row_to_visible(self, r);
        }
    }

    //---- editing ----

    pub fn is_tree_editing(self) -> bool {
        self.model::<TreeState>().is_some_and(|s| s.editing.get().is_some())
    }
    pub fn tree_editor_component(self) -> Option<Component> {
        state(self).editor.get()
    }
    /// Starts editing a node.
    pub fn edit_node(self, node: NodeId) -> bool {
        if !self.prop_bool("editable") {
            return false;
        }
        if let Some(p) = self.tree_model().parent(node) {
            self.expand_node(p);
        }
        if self.is_tree_editing() {
            self.stop_tree_editing();
        }
        let Some(row) = self.row_of_node(node) else { return false };
        let s = state(self);
        let e = Component::new(Kind::TextField);
        e.set_name(Some("Tree.cellEditor"));
        e.set_border(ui_manager::get_border("Tree.editorBorder"));
        e.set_font_ex(self.font(), true);
        e.set_text(&value_text(&self.tree_model().value(node)));
        e.on_action(|e| {
            if let Some(t) = e.parent().filter(|p| p.kind() == Kind::Tree) {
                t.stop_tree_editing();
            }
        });
        s.editing.set(Some(node));
        s.editor.set(Some(e));
        self.add(e);
        layout_editor(self);
        e.select_all();
        e.request_focus();
        scroll_row_to_visible(self, row);
        self.repaint();
        true
    }
    pub fn stop_tree_editing(self) {
        let s = state(self);
        let (Some(n), Some(e)) = (s.editing.get(), s.editor.get()) else { return };
        let v = Value::str(e.text().as_str());
        self.cancel_tree_editing();
        self.tree_model().set_value(n, v);
        self.tree_changed();
        self.fire(ListenerKind::Change);
    }
    pub fn cancel_tree_editing(self) {
        let s = state(self);
        s.editing.set(None);
        if let Some(e) = s.editor.take() {
            let focus = e.has_focus();
            if e.is_alive() {
                e.dispose();
            }
            if focus {
                self.request_focus();
            }
            self.repaint();
        }
    }
}

/// Node that is edited.
pub fn editing_node(c: Component) -> Option<NodeId> {
    state(c).editing.get()
}

/// Places the editor component beside of the icon (`DefaultTreeCellEditor.EditorContainer`).
pub fn layout_editor(c: Component) {
    let s = state(c);
    let (Some(n), Some(e)) = (s.editing.get(), s.editor.get()) else { return };
    let Some(row) = c.row_of_node(n) else { return };
    let Some(b) = row_bounds(c, row) else { return };
    let r = cell_renderer(c, row, false);
    let offset = r.prop_int("iconTextGap") + r.icon().map(|i| i.icon_width()).unwrap_or(0);
    let d = e.preferred_size();
    let w = d.width.max(b.width - offset) + 5;
    let h = d.height.max(b.height);
    let x = if c.is_left_to_right() { b.x + offset } else { b.right() - offset - w };
    e.set_bounds_xywh(x, b.y + (b.height - h) / 2, w, h);
    e.validate();
}

//---- layout ----

/// Indentation of children.
pub fn child_indent() -> (i32, i32) {
    (scale(ui_manager::get_int("Tree.leftChildIndent")), scale(ui_manager::get_int("Tree.rightChildIndent")))
}

/// `BasicTreeUI.getRowX()`
pub fn row_x(c: Component, depth: usize) -> i32 {
    let (l, r) = child_indent();
    let offset = match (c.prop_bool("rootVisible"), c.prop_bool("showsRootHandles")) {
        (true, true) => 1,
        (true, false) | (false, true) => 0,
        (false, false) => -1,
    };
    (l + r) * (depth as i32 + offset)
}

fn build_rows(c: Component) -> Vec<Row> {
    let m = c.tree_model();
    let mut rows = Vec::new();
    fn add(c: Component, m: &dyn TreeModel, node: NodeId, depth: usize, visible: bool, rows: &mut Vec<Row>) {
        if visible {
            rows.push(Row { node, depth, bounds: Rectangle::default() });
        }
        if !m.is_leaf(node) && state(c).expanded.borrow().contains(&node) {
            for i in 0..m.child_count(node) {
                if let Some(ch) = m.child(node, i) {
                    add(c, m, ch, depth + 1, true, rows);
                }
            }
        }
    }
    if let Some(root) = m.root() {
        add(c, &*m, root, 0, c.prop_bool("rootVisible"), &mut rows);
    }
    // measure
    let row_height = c.prop_int("rowHeight");
    let mut y = 0;
    for (i, r) in rows.iter_mut().enumerate() {
        let st = TreeCellState { node: r.node, row: i, selected: c.is_node_selected(r.node), expanded: c.is_node_expanded(r.node), leaf: m.is_leaf(r.node), focused: false };
        let rc = render(c, &m.value(r.node), st);
        let d = renderer::renderer_size(rc, c);
        let w = d.width + if renderer::is_default_renderer(rc) { 3 } else { 0 };
        let h = if row_height > 0 { row_height } else { d.height };
        r.bounds = Rectangle::new(row_x(c, r.depth), y, w, h);
        y += h;
    }
    rows
}

/// Bounds of a row in the tree.
pub fn row_bounds(c: Component, row: usize) -> Option<Rectangle> {
    let rows = c.tree_rows();
    let mut b = rows.get(row)?.bounds;
    let i = c.insets();
    b.x = if c.is_left_to_right() { b.x + i.left } else { c.width() - i.right - b.right() };
    b.y += i.top;
    Some(b)
}
pub fn node_bounds(c: Component, node: NodeId) -> Option<Rectangle> {
    row_bounds(c, c.row_of_node(node)?)
}

/// `BasicTreeUI.getClosestPathForLocation()`
pub fn closest_row(c: Component, y: i32) -> Option<usize> {
    let rows = c.tree_rows();
    if rows.is_empty() {
        return None;
    }
    let y = y - c.insets().top;
    Some(rows.partition_point(|r| r.bounds.bottom() <= y).min(rows.len() - 1))
}

pub fn preferred_size(c: Component) -> Dimension {
    let rows = c.tree_rows();
    let i = c.insets();
    let w = rows.iter().map(|r| r.bounds.right()).max().unwrap_or(0);
    let h = rows.last().map(|r| r.bounds.bottom()).unwrap_or(0);
    Dimension::new(w + i.width(), h + i.height())
}

/// `BasicTreeUI.getBaseline()`
pub fn baseline(c: Component) -> i32 {
    let r = render(c, &Value::str("a"), TreeCellState { node: usize::MAX, row: usize::MAX, selected: false, expanded: false, leaf: false, focused: false });
    let mut h = c.prop_int("rowHeight");
    if h <= 0 {
        h = renderer::renderer_size(r, c).height;
    }
    r.baseline(i16::MAX as i32, h) + c.insets().top
}

fn scroll_row_to_visible(c: Component, row: usize) {
    if let Some(mut b) = row_bounds(c, row) {
        b.x = 0;
        b.width = c.width().min(scroll::visible_rect(c).width);
        if let Some(r) = row_bounds(c, row) {
            // show start of the text if possible
            let vis = scroll::visible_rect(c);
            b.x = if r.x < vis.x || r.x >= vis.right() { r.x } else { vis.x };
        }
        scroll::scroll_rect_to_visible(c, b);
    }
}

//---- renderer ----

/// Invokes the renderer for a node.
pub fn render(c: Component, value: &Value, st: TreeCellState) -> Component {
    let decorator = state(c).decorator.borrow().clone();
    if let Some(d) = &decorator {
        d(c, None, st);
    }
    let custom = state(c).renderer.borrow().clone();
    let r = match custom {
        Some(f) => f(c, value, st),
        None => configure_default_renderer(c, value, st),
    };
    if let Some(d) = decorator {
        d(c, Some(r), st);
    }
    r
}
/// Renderer component of a row.
pub fn cell_renderer(c: Component, row: usize, focused: bool) -> Component {
    let rows = c.tree_rows();
    let m = c.tree_model();
    let node = rows.get(row).map(|r| r.node).unwrap_or(usize::MAX);
    let st = TreeCellState { node, row, selected: c.is_node_selected(node), expanded: c.is_node_expanded(node), leaf: m.is_leaf(node), focused };
    let r = render(c, &m.value(node), st);
    renderer::attach(r, c);
    r
}

/// Client property of the default renderer component: background color of selected nodes
/// (`DefaultTreeCellRenderer.setBackgroundSelectionColor()`). May be set by custom renderers.
pub const BACKGROUND_SELECTION_COLOR: &str = "backgroundSelectionColor";
/// Client property of the default renderer component: background color of nodes that are not selected
/// (`DefaultTreeCellRenderer.setBackgroundNonSelectionColor()`). May be set by custom renderers.
pub const BACKGROUND_NON_SELECTION_COLOR: &str = "backgroundNonSelectionColor";

/// `DefaultTreeCellRenderer.getTreeCellRendererComponent()`; may be used by custom renderers.
/// Renderer colors ([`BACKGROUND_SELECTION_COLOR`] and [`BACKGROUND_NON_SELECTION_COLOR`]) are reset.
pub fn configure_default_renderer(c: Component, value: &Value, st: TreeCellState) -> Component {
    let s = state(c);
    let r = s.default_renderer.get().unwrap_or_else(|| {
        let r = renderer::new_default_renderer();
        r.set_name(Some("Tree.cellRenderer"));
        r.set_prop("horizontalAlignment", LEADING);
        if let Some(m) = ui_manager::get_insets("Tree.rendererMargins") {
            r.set_border(Some(Rc::new(EmptyBorder::new(m))));
        }
        s.default_renderer.set(Some(r));
        r
    });
    renderer::attach(r, c);
    r.put_client_property(BACKGROUND_SELECTION_COLOR, Value::Null);
    r.put_client_property(BACKGROUND_NON_SELECTION_COLOR, Value::Null);
    r.set_text(&value_text(value));
    r.set_font(c.font());
    let fg = if s.drop.get().is_some_and(|d| d.index.is_none() && d.node == st.node) {
        ui_manager::get_color("Tree.dropCellForeground").or(renderer::selection_colors(c).1)
    } else if st.selected {
        renderer::selection_colors(c).1
    } else {
        ui_manager::get_color("Tree.textForeground")
    };
    r.set_foreground(fg);
    let (prop, key) = if st.leaf {
        ("leafIcon", "Tree.leafIcon")
    } else if st.expanded {
        ("openIcon", "Tree.openIcon")
    } else {
        ("closedIcon", "Tree.closedIcon")
    };
    let mut icon = c.prop(prop).as_icon();
    if icon.is_none() && ui_manager::get_bool("Tree.showDefaultIcons") {
        icon = ui_manager::get_icon(key);
    }
    r.set_icon(icon);
    r.set_enabled(c.is_enabled());
    r.set_left_to_right(c.is_left_to_right());
    r
}

/// Space used by the icon (`DefaultTreeCellRenderer.getLabelStart()`).
pub fn label_start(r: Component) -> i32 {
    match r.icon() {
        Some(i) if r.kind() == Kind::Label => i.icon_width() + (r.prop_int("iconTextGap") - 1).max(0),
        _ => 0,
    }
}

//---- expand control ----

/// Icon of the expand control of a node.
pub fn expand_control_icon(c: Component, node: NodeId) -> Option<Rc<dyn Icon>> {
    let (prop, key) = if c.is_node_expanded(node) { ("expandedIcon", "Tree.expandedIcon") } else { ("collapsedIcon", "Tree.collapsedIcon") };
    c.prop(prop).as_icon().or_else(|| ui_manager::get_icon(key))
}

pub fn has_expand_control(c: Component, row: &Row) -> bool {
    let m = c.tree_model();
    if m.is_leaf(row.node) {
        return false;
    }
    !((row.depth == 0 || row.depth == 1 && !c.prop_bool("rootVisible")) && !c.prop_bool("showsRootHandles"))
}
/// Whether the expand control is painted.
pub fn paints_expand_control(c: Component, row: &Row) -> bool {
    has_expand_control(c, row) && (!state(c).has_been_expanded.borrow().contains(&row.node) || c.tree_model().child_count(row.node) > 0)
}
/// `BasicTreeUI.findCenteredX()`
pub fn centered_x(c: Component, x: i32, icon_width: i32) -> i32 {
    if c.is_left_to_right() {
        x - (icon_width + 1) / 2
    } else {
        x - icon_width / 2
    }
}
pub fn is_in_expand_control(c: Component, row: &Row, x: i32) -> bool {
    if c.tree_model().is_leaf(row.node) || !has_expand_control(c, row) {
        return false;
    }
    let w = ui_manager::get_icon("Tree.expandedIcon").map(|i| i.icon_width()).unwrap_or(8);
    let (_, right) = child_indent();
    let i = c.insets();
    let rx = row_x(c, row.depth);
    let bx = if c.is_left_to_right() { rx + i.left - right + 1 } else { c.width() - rx - i.right + right - 1 };
    let bx = centered_x(c, bx, w);
    x >= bx && x < bx + w
}

/// `BasicTreeUI.toggleExpandState()`
pub fn toggle_expand_state(c: Component, node: NodeId) {
    if c.is_node_expanded(node) {
        c.collapse_node(node);
        return;
    }
    let row = c.row_of_node(node);
    c.expand_node(node);
    if let Some(row) = row.filter(|_| c.prop_bool("scrollsOnExpand")) {
        let rows = c.tree_rows();
        let depth = rows[row].depth;
        let n = rows[row + 1..].iter().take_while(|r| r.depth > depth).count();
        ensure_rows_visible(c, row, row + n);
    }
}

fn ensure_rows_visible(c: Component, begin: usize, end: usize) {
    let (Some(a), Some(b)) = (row_bounds(c, begin), row_bounds(c, end)) else { return };
    c.root().validate();
    let vis = scroll::visible_rect(c);
    let height = (b.bottom() - a.y).min(vis.height);
    scroll::scroll_rect_to_visible(c, Rectangle::new(vis.x, a.y, 1, height));
}

/// Selected nodes as text, one line per node.
pub fn selected_text(c: Component) -> Option<String> {
    let m = c.tree_model();
    let t: Vec<String> = c.tree_rows().iter().filter(|r| c.is_node_selected(r.node)).map(|r| value_text(&m.value(r.node))).collect();
    (!t.is_empty()).then(|| t.join("\n"))
}

//---- drop ----

pub fn drop_location(c: Component) -> Option<TreeDropLocation> {
    state(c).drop.get()
}

/// `BasicTreeUI.getDropLineRect()`
pub fn drop_line_rect(c: Component, d: TreeDropLocation) -> Option<Rectangle> {
    let index = d.index?;
    let m = c.tree_model();
    let i = c.insets();
    let rows = c.tree_rows();
    let mut r;
    if rows.is_empty() {
        r = Rectangle::new(i.left, i.top, c.width() - i.width(), 0);
    } else if m.root() == Some(d.node) && index >= m.child_count(d.node) {
        r = row_bounds(c, rows.len() - 1)?;
        r.y = r.bottom();
        let n = m.child_count(d.node);
        let x = if !c.prop_bool("rootVisible") {
            row_bounds(c, 0)?
        } else if n == 0 {
            let (l, rt) = child_indent();
            let mut x = row_bounds(c, 0)?;
            x.x += l + rt;
            x.width -= 2 * (l + rt);
            x
        } else {
            node_bounds(c, m.child(d.node, n - 1)?)?
        };
        r.x = x.x;
        r.width = x.width;
    } else {
        r = node_bounds(c, m.child(d.node, index)?)?;
    }
    if r.y != 0 {
        r.y -= 1;
    }
    if !c.is_left_to_right() {
        r.x += r.width - 100;
    }
    r.width = 100;
    r.height = 2;
    Some(r)
}

/// `Scrollable` implementation of trees.
pub struct TreeScrollable;

impl Scrollable for TreeScrollable {
    fn preferred_viewport_size(&self, c: Component) -> Dimension {
        let n = c.prop_int("visibleRowCount");
        let rh = c.prop_int("rowHeight");
        let rows = c.tree_rows();
        let bounds = |r: usize| row_bounds(c, r).unwrap_or_default();
        let h = if rh > 0 {
            n * rh
        } else if n > 0 && rows.len() >= n as usize {
            bounds(n as usize - 1).bottom()
        } else if !rows.is_empty() {
            bounds(0).height * n
        } else {
            16 * n
        };
        Dimension::new(c.preferred_size().width, h)
    }
    fn unit_increment(&self, c: Component, visible: Rectangle, orientation: i32, direction: i32) -> i32 {
        if orientation != VERTICAL {
            return 4;
        }
        let Some(row) = closest_row(c, visible.y) else { return 0 };
        let r = row_bounds(c, row).unwrap_or_default();
        if direction < 0 {
            if r.y != visible.y {
                visible.y - r.y
            } else {
                row.checked_sub(1).and_then(|r| row_bounds(c, r)).map(|r| r.height).unwrap_or(0)
            }
        } else {
            r.bottom() - visible.y
        }
    }
    fn tracks_width(&self, c: Component, viewport: Dimension) -> bool {
        viewport.width > c.preferred_size().width
    }
    fn tracks_height(&self, c: Component, viewport: Dimension) -> bool {
        viewport.height > c.preferred_size().height
    }
}

//---- actions ----

/// Moves the lead to a row; `mode` is 0 = change selection, 1 = extend selection, 2 = change lead.
fn go(c: Component, row: usize, mode: u8) {
    let s = state(c);
    match mode {
        1 => {
            let a = s.anchor.get().and_then(|n| c.row_of_node(n)).unwrap_or(0);
            extend(c, a, row);
        }
        2 if s.mode.get() == SelectionMode::MultipleInterval => {
            s.lead.set(c.node_of_row(row));
            c.repaint();
        }
        _ => c.set_row_interval(row, row),
    }
    scroll_row_to_visible(c, row);
}
fn extend(c: Component, anchor: usize, row: usize) {
    c.set_row_interval(anchor, row);
}

/// Performs an action of `Tree.focusInputMap`.
pub fn perform_action(c: Component, action: &str) -> bool {
    let s = state(c);
    let rows = c.tree_rows();
    let m = c.tree_model();
    let lead = c.lead_row();
    match action {
        "cancel" => {
            if !c.is_tree_editing() {
                return false;
            }
            c.cancel_tree_editing();
        }
        "startEditing" => {
            if let Some(n) = s.lead.get() {
                return c.edit_node(n);
            }
        }
        "selectAll" => {
            if s.mode.get() == SelectionMode::Single {
                return true;
            }
            let (l, a) = (s.lead.get(), s.anchor.get());
            if let Some(last) = rows.len().checked_sub(1) {
                c.set_row_interval(0, last);
                s.lead.set(l.or(s.lead.get()));
                s.anchor.set(a.or(s.anchor.get()));
            }
        }
        "clearSelection" => c.clear_tree_selection(),
        "copy" => {
            if let Some(t) = selected_text(c) {
                super::clipboard::set_text(&t);
            }
        }
        "cut" | "paste" => {}
        "toggle" | "expand" | "collapse" => {
            if let Some(n) = s.lead.get() {
                if action == "toggle" || c.is_node_expanded(n) == (action == "collapse") {
                    toggle_expand_state(c, n);
                }
            }
        }
        "addToSelection" => {
            if let Some(n) = s.lead.get().filter(|n| !c.is_node_selected(*n)) {
                let a = s.anchor.get();
                c.add_selected_node(n);
                s.anchor.set(a);
            }
        }
        "toggleAndAnchor" => {
            if let Some(n) = s.lead.get() {
                if c.is_node_selected(n) {
                    c.remove_selected_node(n);
                } else {
                    c.add_selected_node(n);
                }
                s.anchor.set(Some(n));
                s.lead.set(Some(n));
            }
        }
        "extendTo" => {
            if let Some(l) = lead {
                go(c, l, 1);
            }
        }
        "moveSelectionTo" => {
            if let Some(l) = lead {
                go(c, l, 0);
            }
        }
        "selectParent" | "selectChild" | "selectParentChangeLead" | "selectChildChangeLead" => {
            let Some(l) = lead else { return rows.is_empty() || go_first(c) };
            let n = rows[l].node;
            let mode = if action.ends_with("ChangeLead") { 2 } else { 0 };
            if action.starts_with("selectChild") {
                if !m.is_leaf(n) && !c.is_node_expanded(n) {
                    toggle_expand_state(c, n);
                } else if rows.get(l + 1).is_some_and(|r| m.parent(r.node) == Some(n)) {
                    go(c, l + 1, mode);
                }
            } else if !m.is_leaf(n) && c.is_node_expanded(n) {
                toggle_expand_state(c, n);
            } else if let Some(p) = m.parent(n).and_then(|p| c.row_of_node(p)) {
                go(c, p, mode);
            }
        }
        "moveSelectionToParent" => {
            if let Some(p) = lead.and_then(|l| m.parent(rows[l].node)).and_then(|p| c.row_of_node(p)) {
                go(c, p, 0);
            }
        }
        "scrollLeft" | "scrollRight" => {
            let vis = scroll::visible_rect(c);
            let x = if action == "scrollLeft" { vis.x - 10 } else { vis.x + 10 };
            let x = x.min(c.width() - vis.width).max(0);
            scroll::scroll_rect_to_visible(c, Rectangle::new(x, vis.y, vis.width, vis.height));
        }
        _ => {
            if rows.is_empty() {
                return true;
            }
            let (base, mode) = [("ExtendSelection", 1), ("ChangeSelection", 0), ("ChangeLead", 2)].iter().find_map(|(s, m)| action.strip_suffix(s).map(|b| (b, *m))).unwrap_or((action, 0));
            let last = rows.len() - 1;
            let row = match base {
                "selectNext" => lead.map(|l| (l + 1).min(last)).unwrap_or(0),
                "selectPrevious" => lead.map(|l| l.saturating_sub(1)).unwrap_or(last),
                "selectFirst" => 0,
                "selectLast" => last,
                // lead moves to first or last visible row
                "scrollLeft" | "scrollRight" => {
                    let vis = scroll::visible_rect(c);
                    closest_row(c, if base == "scrollLeft" { vis.y } else { vis.bottom() - 1 }).unwrap_or(0)
                }
                "scrollUp" | "scrollDown" => {
                    let vis = scroll::visible_rect(c);
                    let up = base == "scrollUp";
                    let edge = closest_row(c, if up { vis.y } else { vis.bottom() - 1 }).unwrap_or(0);
                    match lead {
                        None => edge,
                        Some(l) if l != edge => edge,
                        Some(l) => {
                            let y = row_bounds(c, l).map(|r| r.y).unwrap_or(0);
                            closest_row(c, if up { y - vis.height } else { y + vis.height }).unwrap_or(l)
                        }
                    }
                }
                _ => return false,
            };
            go(c, row, mode);
        }
    }
    true
}
fn go_first(c: Component) -> bool {
    go(c, 0, 0);
    true
}

//---- events ----

fn handle_mouse(c: Component, m: &MouseEvent) -> bool {
    if m.kind != MouseEventKind::Pressed || !m.is_left() {
        return matches!(m.kind, MouseEventKind::Released | MouseEventKind::Dragged);
    }
    if c.is_tree_editing() {
        c.stop_tree_editing();
    }
    c.request_focus();
    let Some(row) = closest_row(c, m.y) else { return true };
    let Some(b) = row_bounds(c, row) else { return true };
    if m.y >= b.bottom() {
        return true;
    }
    let r = c.tree_rows()[row];
    if is_in_expand_control(c, &r, m.x) {
        toggle_expand_state(c, r.node);
        return true;
    }
    // FlatTreeUI.handleWideMouseEvent()
    let wide = crate::ui::flat::tree::is_wide_selection(c) && m.y >= b.y;
    if !wide && (m.x < b.x || m.x >= b.right()) {
        return true;
    }
    let s = state(c);
    let menu = if crate::util::system_info::is_macos() { m.is_meta_down() } else { m.is_control_down() };
    if m.is_shift_down() && s.mode.get() != SelectionMode::Single {
        let a = s.anchor.get().and_then(|a| c.row_of_node(a)).unwrap_or(row);
        extend(c, a, row);
    } else if menu {
        if c.is_node_selected(r.node) {
            c.remove_selected_node(r.node);
        } else {
            c.add_selected_node(r.node);
        }
        s.lead.set(Some(r.node));
        s.anchor.set(Some(r.node));
    } else {
        c.set_row_interval(row, row);
        let n = c.prop_int("toggleClickCount");
        if n > 0 && m.click_count % n == 0 && !c.tree_model().is_leaf(r.node) {
            toggle_expand_state(c, r.node);
        }
    }
    true
}

fn handle_key(c: Component, k: &KeyEvent) -> bool {
    match k.kind {
        KeyEventKind::Pressed => {
            let ks = k.key_stroke();
            let action = if c.is_left_to_right() { None } else { input_maps::lookup_action("Tree.focusInputMap.RightToLeft", &ks) }
                .or_else(|| input_maps::lookup_action("Tree.focusInputMap", &ks).filter(|_| c.has_focus()))
                .or_else(|| input_maps::lookup_action("Tree.ancestorInputMap", &ks));
            action.is_some_and(|a| perform_action(c, &a))
        }
        KeyEventKind::Typed => {
            use crate::ui::event::modifiers::*;
            let Some(ch) = k.ch.filter(|_| k.modifiers & (CTRL | META | ALT) == 0 && c.has_focus()) else { return false };
            let s = state(c);
            if ch.is_control() || ch == ' ' && s.typed.borrow().1.is_none() {
                return false;
            }
            let m = c.tree_model();
            let texts: Vec<String> = c.tree_rows().iter().map(|r| value_text(&m.value(r.node))).collect();
            let (prefix, start) = list::type_ahead(&s.typed, ch, c.lead_row());
            if let Some(i) = list::next_match(&texts, &prefix, start) {
                go(c, i, 0);
            }
            true
        }
        _ => false,
    }
}

/// `BasicTreeUI.Handler`
pub fn handle_event(c: Component, e: &Event) -> bool {
    if !c.is_enabled() {
        return false;
    }
    match e {
        Event::Mouse(m) => handle_mouse(c, m),
        Event::Key(k) => handle_key(c, k),
        Event::Focus(_) => {
            c.repaint();
            false
        }
        _ => false,
    }
}

/// Sets the row that has the keyboard focus without changing the selection.
pub fn set_lead_row(c: Component, row: usize) {
    state(c).lead.set(c.node_of_row(row));
    c.repaint();
}
