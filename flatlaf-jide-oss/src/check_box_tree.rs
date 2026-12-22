//! Tree with a check box for each node.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::layout::{BorderLayout, CENTER, LINE_START};
use flatlaf::swing::renderer::SharedRenderer;
use flatlaf::swing::tree::{self, NodeId, TreeCellRenderer, TreeModel};
use flatlaf::ui::border::EmptyBorder;
use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
use flatlaf::{ui_manager, Component, Dimension};

use crate::{TristateCheckBox, TristateState};

type Listener = Rc<dyn Fn(&CheckBoxTree)>;
type NodePredicate = Rc<dyn Fn(NodeId) -> bool>;

pub(crate) struct Data {
    /// Checked nodes. If "dig in" is enabled, descendants of checked nodes are not included.
    checked: RefCell<HashSet<NodeId>>,
    dig_in: Cell<bool>,
    click_in_check_box_only: Cell<bool>,
    select_partial_on_toggling: Cell<bool>,
    check_box_enabled: Cell<bool>,
    node_enabled: RefCell<Option<NodePredicate>>,
    node_visible: RefCell<Option<NodePredicate>>,
    listeners: RefCell<Vec<Listener>>,
}

component_type! {
    /// A tree (`CheckBoxTree`) with a check box for each node. Checked nodes are independent
    /// of the selected nodes.
    CheckBoxTree, Data
}

impl CheckBoxTree {
    pub fn new(model: Rc<dyn TreeModel>) -> CheckBoxTree {
        let c = Component::tree(model);
        let t = CheckBoxTree::attach(
            c,
            Data {
                checked: RefCell::default(),
                dig_in: Cell::new(true),
                click_in_check_box_only: Cell::new(true),
                select_partial_on_toggling: Cell::new(true),
                check_box_enabled: Cell::new(true),
                node_enabled: RefCell::new(None),
                node_visible: RefCell::new(None),
                listeners: RefCell::default(),
            },
        );
        t.set_actual_renderer(None);
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| CheckBoxTree::of(c).is_some_and(|t| t.handle_event(e))));
        t
    }
    /// Sets the renderer that is shown right to the check box; `None` for the default renderer.
    pub fn set_actual_renderer(&self, actual: Option<TreeCellRenderer>) {
        self.component.set_tree_renderer(Some(check_box_renderer(actual, false)));
    }

    //---- checked nodes ----

    /// State of the check box of a node.
    pub fn check_state(&self, node: NodeId) -> TristateState {
        let checked = self.data.checked.borrow();
        if checked.contains(&node) {
            return TristateState::Selected;
        }
        if self.data.dig_in.get() {
            let m = self.component.tree_model();
            if ancestors(&*m, node).any(|n| checked.contains(&n)) {
                return TristateState::Selected;
            }
            if checked.iter().any(|n| ancestors(&*m, *n).any(|a| a == node)) {
                return TristateState::Mixed;
            }
        }
        TristateState::Unselected
    }
    pub fn is_checked(&self, node: NodeId) -> bool {
        self.check_state(node) == TristateState::Selected
    }
    /// The checked nodes. If "dig in" is enabled and all descendants of a node
    /// are checked, then only that node is included.
    pub fn checked_nodes(&self) -> Vec<NodeId> {
        let mut v: Vec<NodeId> = self.data.checked.borrow().iter().copied().collect();
        v.sort_unstable();
        v
    }
    pub fn set_checked_nodes(&self, nodes: &[NodeId]) {
        self.data.checked.borrow_mut().clear();
        nodes.iter().for_each(|n| self.check(*n));
        self.changed();
    }
    pub fn clear_checked_nodes(&self) {
        self.set_checked_nodes(&[]);
    }
    pub fn set_checked(&self, node: NodeId, checked: bool) {
        if checked {
            self.check(node);
        } else {
            self.uncheck(node);
        }
        self.changed();
    }
    fn check(&self, node: NodeId) {
        if self.is_checked(node) {
            return;
        }
        let mut checked = self.data.checked.borrow_mut();
        if self.data.dig_in.get() {
            let m = self.component.tree_model();
            let mut node = node;
            loop {
                checked.retain(|n| !ancestors(&*m, *n).any(|a| a == node));
                checked.insert(node);
                // check parent if all its children are checked
                match m.parent(node) {
                    Some(p) if (0..m.child_count(p)).filter_map(|i| m.child(p, i)).all(|c| checked.contains(&c)) => node = p,
                    _ => break,
                }
            }
        } else {
            checked.insert(node);
        }
    }
    fn uncheck(&self, node: NodeId) {
        let mut checked = self.data.checked.borrow_mut();
        checked.remove(&node);
        if self.data.dig_in.get() {
            let m = self.component.tree_model();
            checked.retain(|n| !ancestors(&*m, *n).any(|a| a == node));
            // replace checked ancestor with the nodes that are still checked
            let top = ancestors(&*m, node).find(|n| checked.contains(n));
            if let Some(top) = top {
                checked.remove(&top);
                let mut n = node;
                while n != top {
                    let Some(p) = m.parent(n) else { break };
                    checked.extend((0..m.child_count(p)).filter_map(|i| m.child(p, i)).filter(|c| *c != n));
                    n = p;
                }
            }
        }
    }
    /// Invoked when the user clicks a check box.
    fn toggle(&self, node: NodeId) {
        let check = match self.check_state(node) {
            TristateState::Unselected => true,
            TristateState::Mixed => self.data.select_partial_on_toggling.get(),
            TristateState::Selected => false,
        };
        self.set_checked(node, check);
    }
    /// Adds a function that is invoked after nodes have been checked or unchecked.
    pub fn on_check(&self, f: impl Fn(&CheckBoxTree) + 'static) {
        self.data.listeners.borrow_mut().push(Rc::new(f));
    }
    fn changed(&self) {
        self.component.repaint();
        let listeners = self.data.listeners.borrow().clone();
        listeners.iter().for_each(|l| l(self));
    }

    //---- options ----

    /// Whether checking a node also checks its descendants (enabled by default). Unchecks all nodes.
    pub fn set_dig_in(&self, dig_in: bool) {
        if self.data.dig_in.replace(dig_in) != dig_in {
            self.clear_checked_nodes();
        }
    }
    pub fn is_dig_in(&self) -> bool {
        self.data.dig_in.get()
    }
    /// If disabled, a click on the text also toggles the check box.
    pub fn set_click_in_check_box_only(&self, v: bool) {
        self.data.click_in_check_box_only.set(v);
    }
    pub fn is_click_in_check_box_only(&self) -> bool {
        self.data.click_in_check_box_only.get()
    }
    /// Whether clicking the check box of a partially checked node checks (default) or unchecks it.
    pub fn set_select_partial_on_toggling(&self, v: bool) {
        self.data.select_partial_on_toggling.set(v);
    }
    pub fn is_select_partial_on_toggling(&self) -> bool {
        self.data.select_partial_on_toggling.get()
    }
    /// Whether the user can change check boxes.
    pub fn set_check_box_enabled(&self, enabled: bool) {
        self.data.check_box_enabled.set(enabled);
        self.component.repaint();
    }
    pub fn is_check_box_enabled(&self) -> bool {
        self.data.check_box_enabled.get()
    }
    /// Enables or disables check boxes of individual nodes (`CheckBoxTree.isCheckBoxEnabled(TreePath)`).
    pub fn set_node_check_box_enabled(&self, f: Option<Rc<dyn Fn(NodeId) -> bool>>) {
        *self.data.node_enabled.borrow_mut() = f;
        self.component.repaint();
    }
    /// Shows or hides check boxes of individual nodes (`CheckBoxTree.isCheckBoxVisible(TreePath)`).
    pub fn set_node_check_box_visible(&self, f: Option<Rc<dyn Fn(NodeId) -> bool>>) {
        *self.data.node_visible.borrow_mut() = f;
        self.component.tree_changed();
    }
    fn is_enabled_at(&self, node: NodeId) -> bool {
        self.data.check_box_enabled.get() && self.data.node_enabled.borrow().as_ref().is_none_or(|f| f(node))
    }
    fn is_visible_at(&self, node: NodeId) -> bool {
        self.data.node_visible.borrow().as_ref().is_none_or(|f| f(node))
    }

    fn handle_event(&self, e: &Event) -> bool {
        let c = self.component;
        if !c.is_enabled() {
            return false;
        }
        match e {
            Event::Mouse(m) if m.kind == MouseEventKind::Pressed && m.is_left() => {
                let Some(row) = tree::closest_row(c, m.y) else { return false };
                let (Some(mut b), Some(node)) = (tree::row_bounds(c, row), c.node_of_row(row)) else { return false };
                if !self.is_visible_at(node) || !self.is_enabled_at(node) {
                    return false;
                }
                let only = self.data.click_in_check_box_only.get();
                if only {
                    let w = check_box_width().min(b.width);
                    if !c.is_left_to_right() {
                        b.x += b.width - w;
                    }
                    b.width = w;
                }
                if !b.contains(m.x, m.y) {
                    return false;
                }
                self.toggle(node);
                // select node if clicked on text
                only
            }
            Event::Key(k) if k.kind == KeyEventKind::Pressed && !c.is_tree_editing() && Some(k.key_stroke()) == KeyStroke::parse("SPACE") => {
                let nodes: Vec<_> = c.selected_nodes().into_iter().filter(|n| self.is_visible_at(*n) && self.is_enabled_at(*n)).collect();
                nodes.iter().for_each(|n| self.toggle(*n));
                !nodes.is_empty()
            }
            _ => false,
        }
    }
}

fn ancestors(m: &dyn TreeModel, node: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    std::iter::successors(m.parent(node), |n| m.parent(*n))
}

pub(crate) fn check_box_width() -> i32 {
    let c = Component::check_box("");
    let w = c.preferred_size().width;
    c.dispose();
    w
}

/// Renderer that shows a check box and another renderer (`CheckBoxTreeCellRenderer`).
/// `None` uses the default renderer. If the tree is not a [`CheckBoxTree`], no node is checked.
pub fn check_box_tree_cell_renderer(actual: Option<TreeCellRenderer>) -> TreeCellRenderer {
    check_box_renderer(actual, true)
}

fn check_box_renderer(actual: Option<TreeCellRenderer>, margins: bool) -> TreeCellRenderer {
    let r = CheckBoxRenderer::new();
    let label = Component::label("");
    if actual.is_none() {
        r.set_content(label);
    }
    Rc::new(move |c, value, st| {
        let panel = r.shared.attach(c);
        panel.set_opaque(false);
        panel.set_border(ui_manager::get_insets("Tree.rendererMargins").filter(|_| margins).map(|i| Rc::new(EmptyBorder::new(i)) as _));
        let t = CheckBoxTree::of(c);
        let b = &r.check_box;
        b.set_visible(t.as_ref().is_none_or(|t| t.is_visible_at(st.node)));
        b.set_enabled(c.is_enabled() && t.as_ref().is_none_or(|t| t.is_enabled_at(st.node)));
        b.set_state(t.map_or(TristateState::Unselected, |t| t.check_state(st.node)));
        match &actual {
            Some(f) => r.set_content(f(c, value, st)),
            None => {
                let d = tree::configure_default_renderer(c, value, st);
                label.set_text(&d.text());
                label.set_icon(d.icon().or_else(|| {
                    ui_manager::get_icon(match (st.leaf, st.expanded) {
                        (true, _) => "Tree.leafIcon",
                        (_, true) => "Tree.openIcon",
                        _ => "Tree.closedIcon",
                    })
                }));
                label.set_font(d.font());
                label.set_foreground(d.foreground());
                label.set_enabled(c.is_enabled());
                // DefaultTreeCellRenderer adds 3 pixels
                label.set_preferred_size(None);
                let s = label.preferred_size();
                label.set_preferred_size(Some(Dimension::new(s.width + 3, s.height)));
            }
        }
        panel.set_left_to_right_tree(c.is_left_to_right());
        panel.invalidate();
        panel
    })
}

/// Panel with a check box and another component.
pub(crate) struct CheckBoxRenderer {
    pub shared: SharedRenderer,
    pub check_box: TristateCheckBox,
    content: Component,
}

impl CheckBoxRenderer {
    pub fn new() -> CheckBoxRenderer {
        let panel = Component::panel(BorderLayout::new(0, 0));
        let check_box = TristateCheckBox::new("");
        check_box.set_opaque(false);
        panel.add_to(check_box.component(), LINE_START);
        let content = Component::panel(BorderLayout::new(0, 0));
        content.set_opaque(false);
        panel.add_to(content, CENTER);
        CheckBoxRenderer { shared: SharedRenderer::new(panel), check_box, content }
    }
    pub fn set_content(&self, c: Component) {
        if self.content.child(0) != Some(c) {
            self.content.remove_all();
            self.content.add(c);
        }
    }
}
