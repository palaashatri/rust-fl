//! Keyboard focus management (replacement for `KeyboardFocusManager`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::ui::component::{Component, Kind};
use crate::ui::event::{Event, FocusEvent};

thread_local! {
    static CAPS_LOCK: Cell<bool> = const { Cell::new(false) };
    static FOCUS_OWNER: Cell<Option<Component>> = const { Cell::new(None) };
    static PERMANENT_FOCUS_OWNER: Cell<Option<Component>> = const { Cell::new(None) };
    static LISTENERS: RefCell<Vec<Rc<dyn Fn(Option<Component>, Option<Component>)>>> = const { RefCell::new(Vec::new()) };
}

/// Sets the state of the Caps Lock key (done by the windowing layer).
pub fn set_caps_lock_on(on: bool) {
    if CAPS_LOCK.with(|c| c.replace(on)) != on {
        if let Some(c) = focus_owner() {
            c.repaint();
        }
    }
}
pub fn is_caps_lock_on() -> bool {
    CAPS_LOCK.with(|c| c.get())
}

pub fn focus_owner() -> Option<Component> {
    FOCUS_OWNER.with(|f| f.get()).filter(|c| c.is_alive())
}

pub fn permanent_focus_owner() -> Option<Component> {
    PERMANENT_FOCUS_OWNER.with(|f| f.get()).filter(|c| c.is_alive())
}

/// Adds a listener for focus owner changes (old, new).
pub fn add_focus_listener(l: Rc<dyn Fn(Option<Component>, Option<Component>)>) {
    LISTENERS.with(|ls| ls.borrow_mut().push(l));
}

/// Moves the focus to `c` (if focusable, enabled and showing).
pub fn request_focus(c: Component) -> bool {
    if !c.is_focusable() || !c.is_enabled() || !c.is_showing() {
        return false;
    }
    set_focus_owner(Some(c), false);
    true
}

/// Clears the focus.
pub fn clear_focus() {
    set_focus_owner(None, false);
}

/// Sets the focus owner and dispatches focus events.
pub fn set_focus_owner(c: Option<Component>, temporary: bool) {
    let old = focus_owner();
    if old == c {
        return;
    }
    FOCUS_OWNER.with(|f| f.set(c));
    if !temporary {
        PERMANENT_FOCUS_OWNER.with(|f| f.set(c));
    }
    if let Some(o) = old {
        crate::ui::dispatch_event(o, &Event::Focus(FocusEvent { gained: false, temporary, opposite: c }));
        repaint_focus(o);
    }
    if let Some(n) = c {
        crate::ui::dispatch_event(n, &Event::Focus(FocusEvent { gained: true, temporary, opposite: old }));
        repaint_focus(n);
        if n.is_alive() {
            crate::ui::flat::tool_bar::focus_changed(n);
        }
    }
    let ls = LISTENERS.with(|ls| ls.borrow().clone());
    for l in ls {
        l(old, c);
    }
}

/// Repaints a component and its ancestors that paint focus for it (e.g. a
/// scroll pane or combo box around an editor).
fn repaint_focus(c: Component) {
    if !c.is_alive() {
        return;
    }
    c.repaint();
    let mut p = c.parent();
    let mut depth = 0;
    while let Some(x) = p {
        if depth > 3 {
            break;
        }
        x.repaint();
        p = x.parent();
        depth += 1;
    }
}

/// Focusable components of the window in traversal order.
pub fn focus_cycle(root: Component) -> Vec<Component> {
    let mut v = Vec::new();
    collect(root, &mut v);
    v
}

const TRAVERSAL_EXCLUDED: &str = "FlatLaf.internal.focusTraversalExcluded";

impl Component {
    /// Excludes the children of a container from focus traversal with the Tab key. They still can get the
    /// focus with the mouse (like a `FocusTraversalPolicyProvider` with a policy that has no components).
    pub fn set_focus_traversal_excluded(self, excluded: bool) {
        self.put_client_property(TRAVERSAL_EXCLUDED, excluded);
    }
}

fn collect(c: Component, v: &mut Vec<Component>) {
    if !c.is_visible() || c.client_property_bool(TRAVERSAL_EXCLUDED, false) {
        return;
    }
    // split panes get the focus only for resizing with the keyboard
    if c.is_focusable() && c.is_enabled() && c.kind() != Kind::SplitPane {
        v.push(c);
    }
    for ch in c.children() {
        collect(ch, v);
    }
}

/// Moves focus to the next (or previous) focusable component.
pub fn focus_next(forward: bool) {
    let Some(cur) = focus_owner() else { return };
    // internal frames have their own focus cycle
    let root = cur.ancestor_of_kind(Kind::InternalFrame).unwrap_or(cur.root());
    let mut cycle = focus_cycle(root);
    // buttons in tool bars are only accessible with arrow keys
    use crate::ui::flat::tool_bar;
    let current = tool_bar::traversal_tool_bar(cur);
    cycle.retain(|c| *c == cur || current.is_none() || tool_bar::traversal_tool_bar(*c) != current);
    if cycle.len() < 2 {
        return;
    }
    let i = cycle.iter().position(|c| *c == cur).unwrap_or(0);
    let n = cycle.len();
    let next = cycle[if forward { (i + 1) % n } else { (i + n - 1) % n }];
    request_focus(tool_bar::recent_component(next, cur).unwrap_or(next));
}
