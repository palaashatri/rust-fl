//! Split panes with any number of components and nested rows and columns
//! (`MultiSplitLayout`, `JXMultiSplitPane`).

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::{Rc, Weak};

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::ui::component::{Cursor, ListenerKind};
use flatlaf::ui::event::{Event, KeyEventKind, MouseButton, MouseEventKind};
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::LayoutManager;
use flatlaf::util::ui_scale::scale;
use flatlaf::{Color, Component, Dimension, Rectangle, Value};

use crate::paintable::set_background_painter;
use crate::painter::Painter;

//---- model ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// Arranges the children beside each other.
    Row,
    /// Arranges the children below each other.
    Column,
    /// Area for one component.
    Leaf,
    /// Area between two other nodes, which can be moved with the mouse.
    Divider,
}

type SavedSizes = Vec<(SplitNode, i32)>;

struct NodeData {
    kind: Cell<NodeKind>,
    name: RefCell<String>,
    weight: Cell<f64>,
    visible: Cell<bool>,
    bounds: Cell<Rectangle>,
    parent: RefCell<Weak<NodeData>>,
    children: RefCell<Vec<SplitNode>>,
    /// sizes of the children before some of them were hidden
    saved: RefCell<Option<SavedSizes>>,
}

/// Row, column, leaf or divider of a [`MultiSplitLayout`]. Clones refer to the same node.
#[derive(Clone)]
pub struct SplitNode(Rc<NodeData>);

impl PartialEq for SplitNode {
    fn eq(&self, other: &SplitNode) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl SplitNode {
    fn new(kind: NodeKind, name: &str) -> SplitNode {
        SplitNode(Rc::new(NodeData {
            kind: Cell::new(kind),
            name: RefCell::new(name.to_string()),
            weight: Cell::new(0.0),
            visible: Cell::new(true),
            bounds: Cell::default(),
            parent: RefCell::default(),
            children: RefCell::default(),
            saved: RefCell::default(),
        }))
    }
    /// Area for the component that was added with this name.
    pub fn leaf(name: &str) -> SplitNode {
        SplitNode::new(NodeKind::Leaf, name)
    }
    pub fn divider() -> SplitNode {
        SplitNode::new(NodeKind::Divider, "")
    }
    /// Dividers are inserted between the children if they are missing.
    pub fn row(children: Vec<SplitNode>) -> SplitNode {
        let n = SplitNode::new(NodeKind::Row, "");
        n.set_children(children);
        n
    }
    pub fn column(children: Vec<SplitNode>) -> SplitNode {
        let n = SplitNode::new(NodeKind::Column, "");
        n.set_children(children);
        n
    }
    /// Part of the additional space (0-1) that is used for this node.
    pub fn with_weight(self, weight: f64) -> SplitNode {
        self.set_weight(weight);
        self
    }
    pub fn with_name(self, name: &str) -> SplitNode {
        *self.0.name.borrow_mut() = name.to_string();
        self
    }

    pub fn kind(&self) -> NodeKind {
        self.0.kind.get()
    }
    pub fn is_split(&self) -> bool {
        matches!(self.kind(), NodeKind::Row | NodeKind::Column)
    }
    pub fn is_divider(&self) -> bool {
        self.kind() == NodeKind::Divider
    }
    /// Switches between row and column.
    pub fn set_row_layout(&self, row: bool) {
        if self.is_split() {
            self.0.kind.set(if row { NodeKind::Row } else { NodeKind::Column });
        }
    }
    pub fn name(&self) -> String {
        self.0.name.borrow().clone()
    }
    pub fn weight(&self) -> f64 {
        self.0.weight.get()
    }
    /// Dividers have no weight.
    pub fn set_weight(&self, weight: f64) {
        if !self.is_divider() {
            self.0.weight.set(weight.clamp(0.0, 1.0));
        }
    }
    /// Rows and columns are visible if they have a visible child.
    pub fn is_visible(&self) -> bool {
        let visible = self.0.visible.get();
        visible && (!self.is_split() || self.0.children.borrow().iter().any(|c| !c.is_divider() && c.is_visible()))
    }
    /// Shows or hides the node. The other nodes get their former sizes back when showing it again.
    pub fn set_visible(&self, visible: bool) {
        if self.is_visible() == visible {
            return;
        }
        let parent = self.parent();
        if let (Some(p), false) = (&parent, visible) {
            let row = p.kind() == NodeKind::Row;
            p.0.saved.borrow_mut().get_or_insert_with(|| p.children().into_iter().filter(|c| c.is_visible()).map(|c| (c.clone(), c.size(row))).collect());
        }
        self.0.visible.set(visible);
        if let Some(p) = parent {
            p.update_dividers();
        }
    }
    pub fn bounds(&self) -> Rectangle {
        self.0.bounds.get()
    }
    pub fn set_bounds(&self, r: Rectangle) {
        self.0.bounds.set(r);
    }
    fn size(&self, row: bool) -> i32 {
        let b = self.bounds();
        if row {
            b.width
        } else {
            b.height
        }
    }
    pub fn parent(&self) -> Option<SplitNode> {
        self.0.parent.borrow().upgrade().map(SplitNode)
    }
    pub fn children(&self) -> Vec<SplitNode> {
        self.0.children.borrow().clone()
    }
    pub fn set_children(&self, children: Vec<SplitNode>) {
        let mut list: Vec<SplitNode> = Vec::new();
        for c in children {
            if !c.is_divider() && list.last().is_some_and(|l| !l.is_divider()) {
                list.push(SplitNode::divider());
            }
            list.push(c);
        }
        for c in &list {
            *c.0.parent.borrow_mut() = Rc::downgrade(&self.0);
        }
        *self.0.children.borrow_mut() = list;
        self.0.saved.take();
        self.update_dividers();
    }
    fn sibling(&self, offset: isize) -> Option<SplitNode> {
        let children = self.parent()?.children();
        let i = children.iter().position(|c| c == self)?;
        children.get(i.checked_add_signed(offset)?).cloned()
    }
    pub fn next_sibling(&self) -> Option<SplitNode> {
        self.sibling(1)
    }
    pub fn previous_sibling(&self) -> Option<SplitNode> {
        self.sibling(-1)
    }
    /// Removes a child and a divider beside it. A row or column with a single child is replaced
    /// by that child.
    pub fn remove(&self, node: &SplitNode) {
        let mut list = self.children();
        let Some(i) = list.iter().position(|c| c == node) else { return };
        list.remove(i);
        if i < list.len() && list[i].is_divider() {
            list.remove(i);
        } else if i > 0 && list[i - 1].is_divider() {
            list.remove(i - 1);
        }
        self.set_children(list.clone());
        if let (Some(p), [only]) = (self.parent(), &list[..]) {
            only.set_weight(self.weight());
            p.replace(self, only);
        }
    }
    /// Replaces a child.
    pub fn replace(&self, node: &SplitNode, by: &SplitNode) {
        let list = self.children().into_iter().map(|c| if c == *node { by.clone() } else { c }).collect();
        self.set_children(list);
        by.set_bounds(node.bounds());
    }
    /// Shows dividers between visible children only.
    fn update_dividers(&self) {
        let list = self.children();
        for (i, d) in list.iter().enumerate().filter(|c| c.1.is_divider()) {
            let shown = |n: &SplitNode| !n.is_divider() && n.is_visible();
            // the divider directly before the next visible node
            let after = list[i + 1..].iter().find(|c| !c.is_divider()).is_some_and(shown);
            d.0.visible.set(after && list[..i].iter().any(shown));
        }
    }
    /// Searches in this node and its children.
    pub fn find(&self, f: &dyn Fn(&SplitNode) -> bool) -> Option<SplitNode> {
        if f(self) {
            return Some(self.clone());
        }
        self.children().iter().find_map(|c| c.find(f))
    }
    pub fn node_for_name(&self, name: &str) -> Option<SplitNode> {
        self.find(&|n| !n.is_divider() && !name.is_empty() && *n.0.name.borrow() == name)
    }

    /// Parses a model, for example
    /// `(ROW (LEAF name=left weight=0.2) (COLUMN weight=0.8 top bottom) right)`.
    pub fn parse(s: &str) -> Result<SplitNode, String> {
        let spaced = s.replace('(', " ( ").replace(')', " ) ").replace('=', " = ");
        let tokens: Vec<&str> = spaced.split_whitespace().collect();
        let mut p = Parser { tokens, pos: 0 };
        let n = p.node()?;
        match p.next() {
            Some(t) => Err(format!("unexpected '{t}' after end of model")),
            None => Ok(n),
        }
    }
}

struct Parser<'a> {
    tokens: Vec<&'a str>,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn next(&mut self) -> Option<&'a str> {
        self.pos += 1;
        self.tokens.get(self.pos - 1).copied()
    }
    fn peek(&self, offset: usize) -> Option<&'a str> {
        self.tokens.get(self.pos + offset).copied()
    }
    fn node(&mut self) -> Result<SplitNode, String> {
        let first = self.next().ok_or("missing node")?;
        if first == ")" || first == "=" {
            return Err(format!("unexpected '{first}'"));
        }
        if first != "(" {
            return Ok(SplitNode::leaf(first));
        }
        let kind = match self.next().unwrap_or("").to_uppercase().as_str() {
            "ROW" => NodeKind::Row,
            "COLUMN" => NodeKind::Column,
            "LEAF" => NodeKind::Leaf,
            k => return Err(format!("unknown node type '{k}'")),
        };
        let node = SplitNode::new(kind, "");
        let mut children = Vec::new();
        loop {
            match self.peek(0) {
                None => return Err("missing ')'".into()),
                Some(")") => {
                    self.pos += 1;
                    break;
                }
                Some(key) if self.peek(1) == Some("=") => {
                    self.pos += 2;
                    let value = self.next().unwrap_or("");
                    match key.to_lowercase().as_str() {
                        "name" => *node.0.name.borrow_mut() = value.to_string(),
                        "weight" => node.set_weight(value.parse().map_err(|_| format!("invalid weight '{value}'"))?),
                        _ => return Err(format!("unknown attribute '{key}'")),
                    }
                }
                Some(t) if kind == NodeKind::Leaf => return Err(format!("unexpected '{t}' in leaf")),
                Some(_) => children.push(self.node()?),
            }
        }
        if node.is_split() {
            node.set_children(children);
        }
        Ok(node)
    }
}

/// Writes the format that is supported by [`SplitNode::parse`].
impl fmt::Display for SplitNode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = self.name();
        match self.kind() {
            NodeKind::Divider => return Ok(()),
            NodeKind::Leaf if self.weight() == 0.0 => return f.write_str(&name),
            NodeKind::Leaf => write!(f, "(LEAF")?,
            NodeKind::Row => write!(f, "(ROW")?,
            NodeKind::Column => write!(f, "(COLUMN")?,
        }
        if !name.is_empty() {
            write!(f, " name={name}")?;
        }
        if self.weight() != 0.0 {
            write!(f, " weight={}", self.weight())?;
        }
        for c in self.children().iter().filter(|c| !c.is_divider()) {
            write!(f, " {c}")?;
        }
        f.write_str(")")
    }
}
impl fmt::Debug for SplitNode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

//---- layout ----

/// Limits for the size of components when moving dividers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MinimumSizeMode {
    /// Minimum size of the components.
    #[default]
    Component,
    /// No limit.
    None,
    /// The same size for all components.
    Fixed(i32),
}

/// Arranges components as described by a tree of rows, columns and leaves (`MultiSplitLayout`).
/// Components are added with the name of a leaf as constraint.
pub struct MultiSplitLayout {
    model: RefCell<SplitNode>,
    divider_size: Cell<i32>,
    floating_dividers: Cell<bool>,
    layout_by_weight: Cell<bool>,
    remove_dividers: Cell<bool>,
    minimum: Cell<MinimumSizeMode>,
}

/// Names of the leaves in [`MultiSplitLayout::default_model`].
pub mod default_model {
    pub const LEFT: &str = "left";
    pub const TOP: &str = "top";
    pub const BOTTOM: &str = "bottom";
}

impl MultiSplitLayout {
    pub fn new(model: SplitNode) -> Rc<MultiSplitLayout> {
        Rc::new(MultiSplitLayout {
            model: RefCell::new(model),
            divider_size: Cell::new(5),
            floating_dividers: Cell::new(true),
            layout_by_weight: Cell::new(false),
            remove_dividers: Cell::new(true),
            minimum: Cell::default(),
        })
    }
    /// One component at the left side and two components at the right side (`DefaultSplitPaneModel`).
    pub fn default_model() -> SplitNode {
        let column = SplitNode::column(vec![SplitNode::leaf(default_model::TOP), SplitNode::leaf(default_model::BOTTOM)]);
        SplitNode::row(vec![SplitNode::leaf(default_model::LEFT), column])
    }
    pub fn model(&self) -> SplitNode {
        self.model.borrow().clone()
    }
    pub fn set_model(&self, model: SplitNode) {
        *self.model.borrow_mut() = model;
        self.floating_dividers.set(true);
    }
    pub fn divider_size(&self) -> i32 {
        self.divider_size.get()
    }
    pub fn set_divider_size(&self, v: i32) {
        self.divider_size.set(v.max(0));
    }
    /// Whether the location of the dividers depends on the preferred sizes of the components
    /// (default). Otherwise the current location is used. Changed to false if a divider is moved.
    pub fn is_floating_dividers(&self) -> bool {
        self.floating_dividers.get()
    }
    pub fn set_floating_dividers(&self, v: bool) {
        self.floating_dividers.set(v);
    }
    /// Whether the weights are used for the whole space instead of the additional space.
    pub fn is_layout_by_weight(&self) -> bool {
        self.layout_by_weight.get()
    }
    pub fn set_layout_by_weight(&self, v: bool) {
        self.layout_by_weight.set(v);
    }
    /// Whether the divider beside a hidden node is hidden too (default).
    pub fn is_remove_dividers(&self) -> bool {
        self.remove_dividers.get()
    }
    pub fn set_remove_dividers(&self, v: bool) {
        self.remove_dividers.set(v);
    }
    pub fn minimum_size_mode(&self) -> MinimumSizeMode {
        self.minimum.get()
    }
    pub fn set_minimum_size_mode(&self, m: MinimumSizeMode) {
        self.minimum.set(m);
    }

    /// Shows or hides a node with all its children. The component must be revalidated afterwards.
    pub fn display_node(&self, name: &str, visible: bool) {
        if let Some(n) = self.model().node_for_name(name) {
            n.set_visible(visible);
        }
    }
    /// Removes a leaf, row or column.
    pub fn remove_node(&self, name: &str) {
        let Some(n) = self.model().node_for_name(name) else { return };
        if let Some(p) = n.parent() {
            p.remove(&n);
        }
    }
    pub fn component_for_node(&self, parent: Component, node: &SplitNode) -> Option<Component> {
        let name = node.name();
        parent.children().into_iter().find(|c| constraint(*c).as_deref() == Some(&name))
    }
    pub fn node_for_component(&self, c: Component) -> Option<SplitNode> {
        self.model().node_for_name(&constraint(c)?)
    }
    /// The visible divider at a location.
    pub fn divider_at(&self, x: i32, y: i32) -> Option<SplitNode> {
        self.dividers_that_overlap(Rectangle::new(x, y, 1, 1)).into_iter().next()
    }
    pub fn dividers_that_overlap(&self, r: Rectangle) -> Vec<SplitNode> {
        fn collect(n: &SplitNode, r: Rectangle, list: &mut Vec<SplitNode>) {
            for c in n.children().iter().filter(|c| c.is_visible()) {
                if c.is_divider() && c.bounds().intersects(&r) {
                    list.push(c.clone());
                }
                collect(c, r, list);
            }
        }
        let mut list = Vec::new();
        collect(&self.model(), r, &mut list);
        list
    }

    fn shown(&self, n: &SplitNode) -> Vec<SplitNode> {
        let list = n.children();
        if self.remove_dividers.get() {
            return list.into_iter().filter(|c| c.is_visible()).collect();
        }
        list.into_iter().filter(|c| c.is_divider() || c.is_visible()).collect()
    }
    fn node_size(&self, parent: Component, n: &SplitNode, f: &dyn Fn(Component) -> Dimension) -> Dimension {
        let row = n.kind() == NodeKind::Row;
        match n.kind() {
            NodeKind::Divider => Dimension::new(scale(self.divider_size.get()), scale(self.divider_size.get())),
            NodeKind::Leaf => self.component_for_node(parent, n).map(f).unwrap_or_default(),
            _ => {
                let mut d = Dimension::default();
                for c in self.shown(n) {
                    let s = self.node_size(parent, &c, f);
                    if c.is_divider() {
                        if row {
                            d.width += s.width;
                        } else {
                            d.height += s.height;
                        }
                    } else if row {
                        d = Dimension::new(d.width + s.width, d.height.max(s.height));
                    } else {
                        d = Dimension::new(d.width.max(s.width), d.height + s.height);
                    }
                }
                d
            }
        }
    }
    pub fn preferred_node_size(&self, parent: Component, n: &SplitNode) -> Dimension {
        self.node_size(parent, n, &|c| c.preferred_size())
    }
    pub fn minimum_node_size(&self, parent: Component, n: &SplitNode) -> Dimension {
        self.node_size(parent, n, &|c| match self.minimum.get() {
            MinimumSizeMode::Component => c.minimum_size(),
            MinimumSizeMode::None => Dimension::default(),
            MinimumSizeMode::Fixed(v) => Dimension::new(scale(v), scale(v)),
        })
    }

    fn layout_node(&self, parent: Component, n: &SplitNode, r: Rectangle) {
        n.set_bounds(r);
        if n.kind() == NodeKind::Leaf {
            if let Some(c) = self.component_for_node(parent, n) {
                c.set_bounds(r);
            }
            return;
        }
        let row = n.kind() == NodeKind::Row;
        let (total, divider) = (if row { r.width } else { r.height }, scale(self.divider_size.get()));
        let shown = self.shown(n);
        let nodes: Vec<SplitNode> = shown.iter().filter(|c| !c.is_divider()).cloned().collect();
        if nodes.is_empty() {
            return;
        }
        let available = (total - divider * (shown.len() - nodes.len()) as i32).max(0);
        let sizes = self.child_sizes(parent, n, &nodes, available, row);

        let mut pos = if row { r.x } else { r.y };
        let mut sizes = sizes.into_iter();
        for c in &shown {
            let size = if c.is_divider() { divider } else { sizes.next().unwrap_or(0) };
            let b = if row { Rectangle::new(pos, r.y, size, r.height) } else { Rectangle::new(r.x, pos, r.width, size) };
            if c.is_divider() {
                c.set_bounds(b);
            } else {
                self.layout_node(parent, c, b);
            }
            pos += size;
        }
    }
    /// Sizes of the visible children (without dividers) of a row or column.
    fn child_sizes(&self, parent: Component, n: &SplitNode, nodes: &[SplitNode], available: i32, row: bool) -> Vec<i32> {
        let along = |d: Dimension| if row { d.width } else { d.height };
        let mut sizes: Vec<i32> = if self.layout_by_weight.get() && self.floating_dividers.get() {
            vec![0; nodes.len()]
        } else if self.floating_dividers.get() {
            nodes.iter().map(|c| along(self.preferred_node_size(parent, c))).collect()
        } else {
            nodes.iter().map(|c| c.size(row)).collect()
        };
        if nodes.len() == n.children().iter().filter(|c| !c.is_divider()).count() {
            // all children are visible again
            if let Some(saved) = n.0.saved.take().filter(|_| !self.floating_dividers.get()) {
                sizes = nodes.iter().zip(sizes).map(|(n, s)| saved.iter().find(|x| x.0 == *n).map_or(s, |x| x.1)).collect();
            }
        }

        // nodes that change their size: those with weight, otherwise the last one
        let sum: f64 = nodes.iter().map(|c| c.weight()).sum();
        let weights: Vec<f64> = match sum {
            0.0 => (0..nodes.len()).map(|i| if i == nodes.len() - 1 { 1.0 } else { 0.0 }).collect(),
            _ => nodes.iter().map(|c| c.weight() / sum).collect(),
        };
        let last = weights.iter().rposition(|w| *w > 0.0).unwrap_or(0);
        let missing = sizes.iter().sum::<i32>() - available;
        if missing <= 0 {
            // rounded down, the last node gets the remaining space
            for (s, w) in sizes.iter_mut().zip(&weights) {
                *s += (-missing as f64 * w) as i32;
            }
        } else {
            if !self.floating_dividers.get() {
                for (i, s) in sizes.iter_mut().enumerate() {
                    let min = along(self.minimum_node_size(parent, &nodes[i])).min(*s);
                    *s = (*s - (missing as f64 * weights[i]).ceil() as i32).max(min);
                }
            }
            let sum: i32 = sizes.iter().sum();
            if sum > available {
                sizes.iter_mut().for_each(|s| *s = (*s as i64 * available as i64 / sum.max(1) as i64) as i32);
            }
        }
        sizes[last] += available - sizes.iter().sum::<i32>();
        sizes
    }

    /// Moves a divider, as far as the minimum sizes of the nodes beside it permit that.
    /// Returns whether it was moved.
    pub fn move_divider(&self, parent: Component, divider: &SplitNode, delta: i32) -> bool {
        let Some((before, after, row)) = self.neighbors(divider) else { return false };
        let delta = self.limit(parent, divider, delta);
        if delta == 0 {
            return false;
        }
        self.floating_dividers.set(false);
        let resize = |n: &SplitNode, delta: i32| {
            let mut b = n.bounds();
            *(if row { &mut b.width } else { &mut b.height }) += delta;
            n.set_bounds(b);
        };
        resize(&before, delta);
        resize(&after, -delta);
        if let Some(p) = divider.parent() {
            p.0.saved.take();
        }
        parent.do_layout();
        true
    }
    /// Visible nodes beside a divider, and whether they are in a row.
    fn neighbors(&self, divider: &SplitNode) -> Option<(SplitNode, SplitNode, bool)> {
        let p = divider.parent()?;
        let list = p.children();
        let i = list.iter().position(|c| c == divider)?;
        let shown = |n: &&SplitNode| !n.is_divider() && n.is_visible();
        Some((list[..i].iter().rev().find(shown)?.clone(), list[i + 1..].iter().find(shown)?.clone(), p.kind() == NodeKind::Row))
    }
    fn limit(&self, parent: Component, divider: &SplitNode, delta: i32) -> i32 {
        let Some((before, after, row)) = self.neighbors(divider) else { return 0 };
        let free = |n: &SplitNode| {
            let d = self.minimum_node_size(parent, n);
            (n.size(row) - if row { d.width } else { d.height }).max(0)
        };
        delta.clamp(-free(&before), free(&after))
    }
}

fn constraint(c: Component) -> Option<String> {
    match c.layout_constraints()? {
        Value::Str(s) => Some(s.to_string()),
        _ => None,
    }
}

impl LayoutManager for MultiSplitLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        fuu::add_insets_dim(self.preferred_node_size(parent, &self.model()), parent.insets())
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        fuu::add_insets_dim(self.minimum_node_size(parent, &self.model()), parent.insets())
    }
    fn layout_container(&self, parent: Component) {
        let model = self.model();
        self.layout_node(parent, &model, fuu::subtract_insets(parent.local_bounds(), parent.insets()));
        for c in parent.children() {
            let shown = |mut n: SplitNode| loop {
                if !n.is_visible() {
                    return false;
                }
                match n.parent() {
                    Some(p) => n = p,
                    None => return true,
                }
            };
            if !self.node_for_component(c).is_some_and(shown) {
                c.set_bounds(Rectangle::default());
            }
        }
    }
}

//---- component ----

/// Paints a divider: graphics (origin at the divider), component, divider, whether it is dragged.
pub type DividerPainter = Rc<dyn Fn(&mut Graphics2D, Component, &SplitNode, bool)>;

struct Drag {
    divider: SplitNode,
    /// mouse location (horizontal or vertical) when the button was pressed
    start: i32,
    /// distance to the original location of the divider
    offset: i32,
}

struct Data {
    layout: Rc<MultiSplitLayout>,
    continuous: Cell<bool>,
    painter: RefCell<DividerPainter>,
    drag: RefCell<Option<Drag>>,
}

component_type! {
    /// Shows components in rows and columns with dividers that can be moved (`JXMultiSplitPane`).
    ///
    /// Fires [change listeners](Component::on_change) if a divider was moved with the mouse.
    JXMultiSplitPane, Data
}

impl JXMultiSplitPane {
    pub fn new(model: SplitNode) -> JXMultiSplitPane {
        JXMultiSplitPane::with_layout(MultiSplitLayout::new(model))
    }
    pub fn with_layout(layout: Rc<MultiSplitLayout>) -> JXMultiSplitPane {
        let c = Component::panel(layout.clone());
        // a line at the location where the divider will be moved to
        let painter: DividerPainter = Rc::new(|g, c, d, active| {
            let moved_later = JXMultiSplitPane::of(c).is_some_and(|p| !p.is_continuous_layout());
            if active && moved_later {
                g.set_color(c.foreground().unwrap_or(Color::rgb(0, 0, 0)));
                g.fill_rect(0, 0, d.bounds().width, d.bounds().height);
            }
        });
        let p = JXMultiSplitPane::attach(c, Data { layout, continuous: Cell::new(true), painter: RefCell::new(painter), drag: RefCell::default() });
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| JXMultiSplitPane::of(c).is_some_and(|p| p.handle_event(e))));
        // dividers are painted above the children while they are moved
        c.set_paint_filter(Some(Rc::new(|g, c, paint| {
            paint(g);
            if let Some(p) = JXMultiSplitPane::of(c) {
                p.paint_dividers(g);
            }
        })));
        p
    }
    pub fn layout_manager(&self) -> Rc<MultiSplitLayout> {
        self.data.layout.clone()
    }
    pub fn model(&self) -> SplitNode {
        self.data.layout.model()
    }
    pub fn set_model(&self, model: SplitNode) {
        self.data.layout.set_model(model);
        self.update();
    }
    /// Adds a component for the leaf with the given name.
    pub fn add(&self, c: impl Into<Component>, name: &str) {
        self.component.add_with(c.into(), name);
    }
    pub fn display_node(&self, name: &str, visible: bool) {
        self.data.layout.display_node(name, visible);
        self.update();
    }
    fn update(&self) {
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn divider_size(&self) -> i32 {
        self.data.layout.divider_size()
    }
    pub fn set_divider_size(&self, v: i32) {
        self.data.layout.set_divider_size(v);
        self.update();
    }
    /// Whether the components are resized while a divider is moved (default).
    pub fn is_continuous_layout(&self) -> bool {
        self.data.continuous.get()
    }
    pub fn set_continuous_layout(&self, v: bool) {
        self.data.continuous.set(v);
    }
    pub fn set_divider_painter(&self, p: DividerPainter) {
        *self.data.painter.borrow_mut() = p;
        self.component.repaint();
    }
    pub fn set_background_painter(&self, p: Option<Rc<dyn Painter>>) {
        set_background_painter(self.component, p);
    }
    /// The divider that is currently moved.
    pub fn active_divider(&self) -> Option<SplitNode> {
        self.data.drag.borrow().as_ref().map(|d| d.divider.clone())
    }

    fn paint_dividers(&self, g: &mut Graphics2D) {
        let painter = self.data.painter.borrow().clone();
        for d in self.data.layout.dividers_that_overlap(self.component.local_bounds()) {
            let mut b = d.bounds();
            let offset = self.data.drag.borrow().as_ref().filter(|x| x.divider == d).map(|x| x.offset);
            if let Some(o) = offset.filter(|_| !self.is_continuous_layout()) {
                if is_vertical(&d) {
                    b.x += o;
                } else {
                    b.y += o;
                }
            }
            g.with_saved(|g| {
                g.translate_i(b.x, b.y);
                g.clip_rect_i(0, 0, b.width, b.height);
                painter(g, self.component, &d, offset.is_some());
            });
        }
    }

    fn handle_event(&self, e: &Event) -> bool {
        let c = self.component;
        let layout = &self.data.layout;
        match e {
            Event::Mouse(m) => {
                let pos = |d: &SplitNode| if is_vertical(d) { m.x } else { m.y };
                match m.kind {
                    MouseEventKind::Pressed if m.button == MouseButton::Left => {
                        let Some(divider) = layout.divider_at(m.x, m.y).filter(|_| c.is_enabled()) else { return false };
                        *self.data.drag.borrow_mut() = Some(Drag { start: pos(&divider), offset: 0, divider });
                        c.request_focus();
                        c.repaint();
                        true
                    }
                    MouseEventKind::Dragged => {
                        let Some((d, start)) = self.data.drag.borrow().as_ref().map(|d| (d.divider.clone(), d.start)) else { return false };
                        if self.is_continuous_layout() {
                            self.drag_to(&d, pos(&d) - start);
                        } else if let Some(x) = self.data.drag.borrow_mut().as_mut() {
                            x.offset = layout.limit(c, &d, pos(&d) - start);
                        }
                        c.repaint();
                        true
                    }
                    MouseEventKind::Released => {
                        let Some(d) = self.data.drag.take() else { return false };
                        if !self.is_continuous_layout() {
                            layout.move_divider(c, &d.divider, d.offset);
                        }
                        c.repaint();
                        if d.offset != 0 {
                            c.fire(ListenerKind::Change);
                        }
                        true
                    }
                    MouseEventKind::Moved | MouseEventKind::Exited => {
                        let d = layout.divider_at(m.x, m.y).filter(|_| m.kind == MouseEventKind::Moved && c.is_enabled());
                        c.set_cursor(match d {
                            Some(d) if is_vertical(&d) => Cursor::ResizeEW,
                            Some(_) => Cursor::ResizeNS,
                            None => Cursor::Default,
                        });
                        false
                    }
                    _ => false,
                }
            }
            Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key == "ESCAPE" => {
                let Some(d) = self.data.drag.take() else { return false };
                if self.is_continuous_layout() {
                    layout.move_divider(c, &d.divider, -d.offset);
                }
                c.repaint();
                true
            }
            _ => false,
        }
    }
    /// Moves a divider relative to its location when dragging was started.
    fn drag_to(&self, divider: &SplitNode, offset: i32) {
        let old = self.data.drag.borrow().as_ref().map_or(0, |d| d.offset);
        let b = divider.bounds();
        self.data.layout.move_divider(self.component, divider, offset - old);
        let n = divider.bounds();
        if let Some(d) = self.data.drag.borrow_mut().as_mut() {
            d.offset += if is_vertical(divider) { n.x - b.x } else { n.y - b.y };
        }
    }
}

/// Whether the divider can be moved to the left and right.
fn is_vertical(d: &SplitNode) -> bool {
    d.parent().is_some_and(|p| p.kind() == NodeKind::Row)
}
