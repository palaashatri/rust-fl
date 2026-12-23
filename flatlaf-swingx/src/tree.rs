//! Tree with additional features (`JXTree`).

use std::cell::RefCell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::renderer;
use flatlaf::swing::tree::{self, NodeId, TreeCellRenderer, TreeCellState, TreeModel};
use flatlaf::icons::Icon;
use flatlaf::{ui_manager, Component, Value};

use crate::highlighter::{ComponentAdapter, Highlighter, Highlighters};
use crate::renderer::{tree_context, ComponentProvider};
use crate::rollover::{self, Rollover};
use crate::table::format_value;

pub(crate) struct Data {
    highlighters: Highlighters,
    rollover: Rc<Rollover>,
    provider: RefCell<Option<Rc<dyn ComponentProvider>>>,
}

component_type! {
    /// A tree (`JXTree`) with highlighters. Nodes always have icons.
    JXTree, Data
}

impl JXTree {
    pub fn new(model: Rc<dyn TreeModel>) -> JXTree {
        let c = Component::tree(model);
        let rollover = Rollover::new(false);
        let t = JXTree::attach(c, Data { highlighters: Highlighters::default(), rollover: rollover.clone(), provider: RefCell::default() });
        c.set_tree_cell_decorator(Some(Rc::new(|c, r, st| {
            let Some(t) = JXTree::of(c) else { return };
            let Some(r) = r else { return t.data.highlighters.reset() };
            if renderer::is_default_renderer(r) {
                set_default_icon(r, st);
            }
            t.data.highlighters.apply(r, &t.adapter(st));
        })));
        rollover::install(
            c,
            rollover,
            |c, x, y| tree::closest_row(c, y).filter(|r| tree::row_bounds(c, *r).is_some_and(|b| b.contains(x, y))).map(|r| (r, 0)),
            |c, (row, _)| {
                let p = JXTree::of(c)?.data.provider.borrow().clone()?;
                let node = c.node_of_row(row)?;
                let m = c.tree_model();
                let st = TreeCellState { node, row, selected: c.is_node_selected(node), expanded: c.is_node_expanded(node), leaf: m.is_leaf(node), focused: false };
                Some((p, tree_context(c, &m.value(node), st)))
            },
        );
        crate::find::install(c);
        t
    }

    pub fn expand_all(&self) {
        expand_all(self.component);
    }
    pub fn collapse_all(&self) {
        collapse_all(self.component);
    }

    /// Uses a provider for the renderer components and the texts of nodes;
    /// `None` restores the default renderer.
    pub fn set_provider(&self, p: Option<Rc<dyn ComponentProvider>>) {
        self.component.set_tree_renderer(p.clone().map(crate::renderer::tree_renderer));
        *self.data.provider.borrow_mut() = p;
        self.component.tree_changed();
    }
    /// Text shown in a row.
    pub fn string_at(&self, row: usize) -> String {
        let v = self.component.node_of_row(row).map_or(Value::Null, |n| self.component.tree_model().value(n));
        match self.data.provider.borrow().as_ref() {
            Some(p) => p.string(&v),
            None => format_value(&v),
        }
    }

    fn set_icon(&self, prop: &'static str, icon: Option<Rc<dyn Icon>>) {
        self.component.set_prop(prop, icon.map_or(Value::Null, Value::Icon));
        self.component.tree_changed();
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

    pub fn set_highlighters(&self, highlighters: Vec<Highlighter>) {
        *self.data.highlighters.list.borrow_mut() = highlighters;
        self.component.tree_changed();
    }
    pub fn add_highlighter(&self, h: Highlighter) {
        self.data.highlighters.list.borrow_mut().push(h);
        self.component.tree_changed();
    }
    pub fn highlighters(&self) -> Vec<Highlighter> {
        self.data.highlighters.list.borrow().clone()
    }
    pub(crate) fn set_match_highlighter(&self, h: Option<Highlighter>) {
        *self.data.highlighters.found.borrow_mut() = h;
        self.component.repaint();
    }
    fn adapter(&self, st: TreeCellState) -> ComponentAdapter {
        let c = self.component;
        let m = c.tree_model();
        ComponentAdapter {
            component: c,
            row: st.row,
            column: 0,
            selected: st.selected,
            focused: st.focused,
            editable: c.prop_bool("editable"),
            hierarchical: true,
            leaf: st.leaf,
            expanded: st.expanded,
            depth: depth(&*m, st.node),
            rollover: self.data.rollover.cell(),
            value: m.value(st.node),
        }
    }

    /// Whether the row at the mouse location is available to highlighters, and links can be clicked.
    pub fn set_rollover_enabled(&self, enabled: bool) {
        self.data.rollover.set_enabled(self.component, enabled);
    }
    pub fn is_rollover_enabled(&self) -> bool {
        self.data.rollover.is_enabled()
    }
    /// Row at the mouse location.
    pub fn rollover_row(&self) -> Option<usize> {
        self.data.rollover.cell().map(|c| c.0)
    }
}

/// Renderer that shows an icon and the text of the node (`DefaultTreeRenderer`).
pub fn default_tree_renderer() -> TreeCellRenderer {
    Rc::new(|c, value, st| {
        let r = tree::configure_default_renderer(c, value, st);
        set_default_icon(r, st);
        r
    })
}

/// Sets the icon of the look and feel if there is no icon.
pub(crate) fn set_default_icon(r: Component, st: TreeCellState) {
    if r.icon().is_none() {
        r.set_icon(default_icon(st.leaf, st.expanded));
    }
}
/// Icon of the look and feel for nodes.
pub(crate) fn default_icon(leaf: bool, expanded: bool) -> Option<Rc<dyn Icon>> {
    ui_manager::get_icon(match (leaf, expanded) {
        (true, _) => "Tree.leafIcon",
        (_, true) => "Tree.openIcon",
        _ => "Tree.closedIcon",
    })
}

pub(crate) fn depth(m: &dyn TreeModel, node: NodeId) -> usize {
    std::iter::successors(m.parent(node), |n| m.parent(*n)).count()
}

pub(crate) fn expand_all(tree: Component) {
    let mut row = 0;
    if !tree.prop_bool("rootVisible") {
        tree.tree_model().root().into_iter().for_each(|n| tree.expand_node(n));
    }
    while row < tree.tree_rows().len() {
        tree.expand_row(row);
        row += 1;
    }
}
pub(crate) fn collapse_all(tree: Component) {
    for row in (0..tree.tree_rows().len()).rev() {
        tree.collapse_row(row);
    }
}
