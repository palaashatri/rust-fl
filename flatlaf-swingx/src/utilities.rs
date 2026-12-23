//! Small helpers (`WindowUtils`, `Utilities`, `Separator` and `CompoundFocusListener`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::ui::timer::Timer;
use flatlaf::{Component, Point, Rectangle};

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
