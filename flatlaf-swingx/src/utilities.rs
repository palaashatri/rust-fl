//! Small helpers (`WindowUtils`, `Utilities`, `Separator`, `CompoundFocusListener`, `TreeUtilities` and `SwingXUtilities`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::ui::timer::Timer;
use flatlaf::swing::tree::{NodeId, TreeModel};
use flatlaf::{Color, Component, Font, Point, Rectangle};

use flatlaf::swing::window;

/// Location that centers a window on its screen, or in its owner if it has one.
pub fn point_for_centering(w: Component) -> Point {
    let r = window::owner(w).map_or_else(|| usable_screen_bounds(Some(w)), |o| o.bounds());
    Point::new(r.x + (r.width - w.width()) / 2, r.y + (r.height - w.height()) / 2)
}
/// Location for a window that does not hide the title bar of another window.
pub fn point_for_staggering(w: Component) -> Point {
    let top = window::root_insets(w).top;
    Point::new(w.x() + top, w.y() + top)
}
/// Bounds of the screen that contains a window.
pub fn usable_screen_bounds(w: Option<Component>) -> Rectangle {
    window::screen_bounds(w)
}
/// All components in a container, parents first.
pub fn all_components(c: Component) -> Vec<Component> {
    let mut l = Vec::new();
    for x in c.children() {
        l.push(x);
        l.extend(all_components(x));
    }
    l
}

/// Breaks a text into lines that have at most `width` characters. Unless `remove_new_lines`
/// is set, the line breaks of the text are kept. Longer words are in lines of their own.
pub fn wrap_text(text: &str, width: usize, remove_new_lines: bool) -> Vec<String> {
    let joined;
    let text = if remove_new_lines {
        joined = text.replace('\n', " ");
        &joined
    } else {
        text
    };
    let mut lines = Vec::new();
    for l in text.split('\n') {
        let mut line = String::new();
        for w in l.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + w.chars().count() > width {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(w);
        }
        lines.push(line);
    }
    lines
}

/// Returns another value the first time (`Separator`), e.g. for lists: `"" "," ","`.
pub struct Separator<T> {
    first: Cell<Option<T>>,
    next: T,
}

impl<T: Clone> Separator<T> {
    pub fn new(first: T, next: T) -> Separator<T> {
        Separator { first: Cell::new(Some(first)), next }
    }
    pub fn next_value(&self) -> T {
        self.first.take().unwrap_or_else(|| self.next.clone())
    }
}

/// Informs whether a container or one of its descendants has the focus (`CompoundFocusListener`).
pub struct CompoundFocusListener {
    focused: Rc<Cell<bool>>,
    _timer: Timer,
}

impl CompoundFocusListener {
    /// `f` is invoked in the next 100 ms after the state has changed.
    pub fn new(root: Component, f: impl Fn(bool) + 'static) -> CompoundFocusListener {
        let is_in = move || flatlaf::ui::focus::focus_owner().is_some_and(|c| std::iter::successors(Some(c), |c| c.parent()).any(|c| c == root));
        let focused = Rc::new(Cell::new(is_in()));
        let timer = Timer::new();
        let state = focused.clone();
        timer.start(100, Some(100), move || {
            let v = is_in();
            if state.replace(v) != v {
                f(v);
            }
        });
        CompoundFocusListener { focused, _timer: timer }
    }
    pub fn is_focused(&self) -> bool {
        self.focused.get()
    }
}

fn for_tree(c: Component, f: &dyn Fn(Component)) {
    f(c);
    c.children().into_iter().for_each(|x| for_tree(x, f));
}
/// Enables or disables a component and all components in it.
pub fn set_tree_enabled(c: Component, enabled: bool) {
    for_tree(c, &|c| c.set_enabled(enabled));
}
pub fn set_tree_background(c: Component, color: Option<Color>) {
    for_tree(c, &|c| c.set_background(color));
}
pub fn set_tree_foreground(c: Component, color: Option<Color>) {
    for_tree(c, &|c| c.set_foreground(color));
}
pub fn set_tree_font(c: Component, font: Option<Font>) {
    for_tree(c, &|c| c.set_font(font.clone()));
}

/// Order of the nodes returned by [`tree_nodes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeOrder {
    /// parents before their children
    Preorder,
    /// parents after their children
    Postorder,
    /// level by level
    BreadthFirst,
}

/// All nodes of a tree model below (and including) a node; `None` for the root.
pub fn tree_nodes(m: &dyn TreeModel, from: Option<NodeId>, order: TreeOrder) -> Vec<NodeId> {
    fn visit(m: &dyn TreeModel, n: NodeId, pre: bool, l: &mut Vec<NodeId>) {
        if pre {
            l.push(n);
        }
        (0..m.child_count(n)).filter_map(|i| m.child(n, i)).for_each(|c| visit(m, c, pre, l));
        if !pre {
            l.push(n);
        }
    }
    let Some(start) = from.or_else(|| m.root()) else { return Vec::new() };
    let mut l = Vec::new();
    match order {
        TreeOrder::BreadthFirst => {
            l.push(start);
            let mut i = 0;
            while i < l.len() {
                l.extend((0..m.child_count(l[i])).filter_map(|k| m.child(l[i], k)).collect::<Vec<_>>());
                i += 1;
            }
        }
        _ => visit(m, start, order == TreeOrder::Preorder, &mut l),
    }
    l
}

/// Listeners that are removed when nothing else refers to them (`WeakEventListenerList`).
pub struct WeakListeners<T: ?Sized>(std::cell::RefCell<Vec<std::rc::Weak<T>>>);

impl<T: ?Sized> Default for WeakListeners<T> {
    fn default() -> Self {
        WeakListeners(Default::default())
    }
}
impl<T: ?Sized> WeakListeners<T> {
    pub fn add(&self, listener: &std::rc::Rc<T>) {
        self.0.borrow_mut().push(std::rc::Rc::downgrade(listener));
    }
    /// Removes a listener. If it was added several times, then it is removed once.
    pub fn remove(&self, listener: &std::rc::Rc<T>) {
        let weak = std::rc::Rc::downgrade(listener);
        let mut l = self.0.borrow_mut();
        if let Some(i) = l.iter().rposition(|x| x.ptr_eq(&weak)) {
            l.remove(i);
        }
    }
    /// The listeners that still exist, in the order in which they were added.
    pub fn listeners(&self) -> Vec<std::rc::Rc<T>> {
        self.0.borrow_mut().retain(|l| l.strong_count() > 0);
        self.0.borrow().iter().filter_map(|l| l.upgrade()).collect()
    }
}
