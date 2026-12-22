//! Tree with additional features (`JXTree`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::renderer;
use flatlaf::swing::tree::{self, NodeId, TreeCellRenderer, TreeCellState, TreeModel};
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::{ui_manager, Component};

use crate::highlighter::{ComponentAdapter, Highlighter, Highlighters};

pub(crate) struct Data {
    highlighters: Highlighters,
    rollover_enabled: Cell<bool>,
    rollover: Cell<Option<usize>>,
}

component_type! {
    /// A tree (`JXTree`) with highlighters. Nodes always have icons.
    JXTree, Data
}

impl JXTree {
    pub fn new(model: Rc<dyn TreeModel>) -> JXTree {
        let c = Component::tree(model);
        let t = JXTree::attach(c, Data { highlighters: Highlighters::default(), rollover_enabled: Cell::new(false), rollover: Cell::new(None) });
        c.set_tree_cell_decorator(Some(Rc::new(|c, r, st| {
            if renderer::is_default_renderer(r) {
                set_default_icon(r, st);
            }
            if let Some(t) = JXTree::of(c) {
                t.data.highlighters.apply(r, &t.adapter(st));
            }
        })));
        flatlaf::ui::add_event_handler(
            c,
            Rc::new(|c, e| {
                if let (Event::Mouse(m), Some(t)) = (e, JXTree::of(c)) {
                    let row = match m.kind {
                        MouseEventKind::Exited => None,
                        _ => tree::closest_row(c, m.y).filter(|r| tree::row_bounds(c, *r).is_some_and(|b| b.contains(m.x, m.y))),
                    };
                    t.set_rollover(row);
                }
                false
            }),
        );
        t
    }

    pub fn expand_all(&self) {
        expand_all(self.component);
    }
    pub fn collapse_all(&self) {
        collapse_all(self.component);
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
            rollover: self.data.rollover.get().map(|r| (r, 0)),
            value: m.value(st.node),
        }
    }

    /// Whether the row at the mouse location is available to highlighters.
    pub fn set_rollover_enabled(&self, enabled: bool) {
        self.data.rollover_enabled.set(enabled);
        self.set_rollover(None);
    }
    /// Row at the mouse location.
    pub fn rollover_row(&self) -> Option<usize> {
        self.data.rollover.get()
    }
    fn set_rollover(&self, row: Option<usize>) {
        let row = row.filter(|_| self.data.rollover_enabled.get());
        if self.data.rollover.replace(row) != row && !self.data.highlighters.list.borrow().is_empty() {
            self.component.repaint();
        }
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
        r.set_icon(ui_manager::get_icon(match (st.leaf, st.expanded) {
            (true, _) => "Tree.leafIcon",
            (_, true) => "Tree.openIcon",
            _ => "Tree.closedIcon",
        }));
    }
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
