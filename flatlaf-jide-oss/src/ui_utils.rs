//! Functions for working with components (`JideSwingUtilities`, `JideCursors`, `FontUtils`, `PortingUtils`).

use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Stroke};
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::window;
use flatlaf::ui::component::{Cursor, Kind};
use flatlaf::ui::{focus, popup, LayoutManager};
use flatlaf::{Color, Component, Dimension, Font, Point, Rectangle, Value};

fn side_panel(c: Component, side: &str) -> Component {
    let p = Component::panel(BorderLayout::new(0, 0));
    p.set_opaque(false);
    p.add_to(c, side);
    p
}
/// Panel that keeps the preferred width of a component and places it at the left side.
pub fn create_left_panel(c: impl Into<Component>) -> Component {
    side_panel(c.into(), "Before")
}
pub fn create_right_panel(c: impl Into<Component>) -> Component {
    side_panel(c.into(), "After")
}
pub fn create_top_panel(c: impl Into<Component>) -> Component {
    side_panel(c.into(), "North")
}
pub fn create_bottom_panel(c: impl Into<Component>) -> Component {
    side_panel(c.into(), "South")
}
struct CenterLayout;

impl LayoutManager for CenterLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        parent.child(0).map(|c| c.preferred_size()).unwrap_or_default()
    }
    fn layout_container(&self, parent: Component) {
        if let Some(c) = parent.child(0) {
            let d = c.preferred_size();
            let (w, h) = (d.width.min(parent.width()), d.height.min(parent.height()));
            c.set_bounds_xywh((parent.width() - w) / 2, (parent.height() - h) / 2, w, h);
        }
    }
}

/// Panel that shows a component with its preferred size in the center.
pub fn create_center_panel(c: impl Into<Component>) -> Component {
    let p = Component::panel(Rc::new(CenterLayout));
    p.set_opaque(false);
    p.add(c.into());
    p
}
/// Panel with a label at a side (`North`, `West` etc.) of a component. The label gets the mnemonics for the component.
pub fn create_labeled_component(label: Component, c: impl Into<Component>, side: &str) -> Component {
    let p = side_panel(label, side);
    let c = c.into();
    p.set_layout(Some(BorderLayout::new(3, 3)));
    p.add_to(c, "Center");
    label.set_label_for(Some(c));
    p
}

/// Centers a window on the screen, or in its owner.
pub fn center_window(w: Component) {
    window::set_location_relative_to(w, window::owner(w));
}
/// Centers a window on the screen.
pub fn global_center_window(w: Component) {
    window::set_location_relative_to(w, None);
}
/// Moves (and if necessary shrinks) a rectangle so that it is inside of the screen of a component.
pub fn ensure_on_screen(c: Component, r: Rectangle) -> Rectangle {
    let s = popup::screen_bounds(c);
    let (w, h) = (r.width.min(s.width), r.height.min(s.height));
    Rectangle::new(r.x.min(s.x + s.width - w).max(s.x), r.y.min(s.y + s.height - h).max(s.y), w, h)
}

/// The slave scrolls with the master. Both are viewports or scroll panes.
pub fn synchronize_view(master: Component, slave: Component, horizontal: bool, vertical: bool) {
    let (Some(m), Some(s)) = (viewport_of(master), viewport_of(slave)) else { return };
    unsynchronize_view(m, s);
    let mut slaves = synchronized_views(m);
    slaves.push((s, horizontal, vertical));
    let first = !m.client_property_bool(SYNCHRONIZED, false);
    m.put_client_property(SLAVES, Value::Object(Rc::new(slaves)));
    if first {
        m.put_client_property(SYNCHRONIZED, true);
        m.on_change(update_synchronized);
    }
    update_synchronized(m);
}
/// Reverts [`synchronize_view`].
pub fn unsynchronize_view(master: Component, slave: Component) {
    let (Some(m), Some(s)) = (viewport_of(master), viewport_of(slave)) else { return };
    let mut slaves = synchronized_views(m);
    slaves.retain(|x| x.0 != s);
    m.put_client_property(SLAVES, Value::Object(Rc::new(slaves)));
}
const SLAVES: &str = "synchronizeViewSlaves";
const SYNCHRONIZED: &str = "synchronizeViewInstalled";

fn viewport_of(c: Component) -> Option<Component> {
    if c.kind() == Kind::ScrollPane { c.viewport() } else { Some(c) }
}
fn synchronized_views(viewport: Component) -> Vec<(Component, bool, bool)> {
    viewport.client_property(SLAVES).as_object::<Vec<(Component, bool, bool)>>().cloned().unwrap_or_default()
}
fn update_synchronized(m: Component) {
    let p = m.view_position();
    // views that are synchronized in both directions do not cause endless loops, because
    // change events are only fired if the position has changed
    for (s, horizontal, vertical) in synchronized_views(m).into_iter().filter(|s| s.0.is_alive()) {
        let old = s.view_position();
        s.set_view_position(Point::new(if horizontal { p.x } else { old.x }, if vertical { p.y } else { old.y }));
    }
}

/// Invokes a function for a component and all its descendants.
pub fn for_each_recursively(c: Component, f: &mut dyn FnMut(Component)) {
    f(c);
    for child in c.children() {
        for_each_recursively(child, f);
    }
}
/// Finds the first component in the tree (including `c`) that is accepted by a function.
pub fn find_first(c: Component, f: &dyn Fn(Component) -> bool) -> Option<Component> {
    if f(c) {
        return Some(c);
    }
    c.children().into_iter().find_map(|c| find_first(c, f))
}
pub fn find_first_by_kind(c: Component, kind: Kind) -> Option<Component> {
    find_first(c, &|c| c.kind() == kind)
}
pub fn find_first_by_name(c: Component, name: &str) -> Option<Component> {
    find_first(c, &|c| c.name().as_deref() == Some(name))
}
/// Enables or disables all components in a tree. If enabled again, components that were already
/// disabled stay disabled.
pub fn set_enabled_recursively(c: Component, enabled: bool) {
    const DISABLED: &str = "setEnabledRecursively.disabled";
    for_each_recursively(c, &mut |c| {
        if !enabled {
            if c.is_enabled() {
                c.set_enabled(false);
            } else if !c.client_property_bool(DISABLED, false) {
                c.put_client_property(DISABLED, true);
            }
        } else if c.client_property_bool(DISABLED, false) {
            c.put_client_property(DISABLED, Value::Null);
        } else {
            c.set_enabled(true);
        }
    });
}
pub fn put_client_property_recursively(c: Component, key: &str, value: &Value) {
    for_each_recursively(c, &mut |c| c.put_client_property(key, value.clone()));
}
pub fn set_opaque_recursively(c: Component, opaque: bool) {
    for_each_recursively(c, &mut |c| {
        if !c.client_property_bool("setOpaqueRecursively.excluded", false) {
            c.set_opaque(opaque);
        }
    });
}
pub fn set_focusable_recursively(c: Component, focusable: bool) {
    for_each_recursively(c, &mut |c| c.set_focusable(focusable));
}
/// Whether clicking on the components in a tree moves the focus to them.
pub fn set_request_focus_enabled_recursively(c: Component, enabled: bool) {
    for_each_recursively(c, &mut |c| c.put_client_property("requestFocusEnabled", enabled));
}
/// Whether a component is, or contains, the focused component.
pub fn is_ancestor_of_focus_owner(c: Component) -> bool {
    focus::focus_owner().is_some_and(|f| f == c || c.is_ancestor_of(f))
}
/// First component in the tree that can get the focus.
pub fn find_something_focusable(c: Component) -> Option<Component> {
    let cycle = focus::focus_cycle(popup::top_level(c));
    cycle.into_iter().find(|x| *x == c || c.is_ancestor_of(*x))
}
/// Focuses the first component in the tree that can get the focus. Returns `false` if there is none.
pub fn composite_request_focus(c: Component) -> bool {
    match find_something_focusable(c) {
        Some(f) => {
            f.request_focus();
            true
        }
        None => false,
    }
}
/// Index of the character that is underlined for a mnemonic. The case is ignored.
pub fn find_displayed_mnemonic_index(text: &str, mnemonic: char) -> Option<usize> {
    text.chars().position(|c| c.eq_ignore_ascii_case(&mnemonic))
}
/// Scrolls so that a row of a table is visible.
pub fn ensure_row_visible(table: Component, row: usize) {
    let mut r = flatlaf::swing::table::cell_rect(table, row, 0, true);
    let visible = flatlaf::swing::scroll::visible_rect(table);
    (r.x, r.width) = (visible.x, visible.width);
    flatlaf::swing::scroll::scroll_rect_to_visible(table, r);
}
/// Whether all characters of a font have the same width.
pub fn is_fixed_width_font(f: &Font) -> bool {
    let fm = flatlaf::graphics::FontMetrics::new(f);
    let w = fm.char_width('W');
    ['i', 'l', '.', 'm'].iter().all(|c| fm.char_width(*c) == w)
}
/// Whether a rectangle in window coordinates is at least partly on the screen of a component, and its visible part.
pub fn overlap_with_screen_bounds(c: Component, r: Rectangle) -> Option<Rectangle> {
    let o = popup::screen_bounds(c).intersection(&r);
    (!o.is_empty()).then_some(o)
}
/// Switches between left-to-right and right-to-left.
pub fn toggle_orientation(c: Component) {
    c.set_left_to_right_tree(!c.is_left_to_right());
}
/// Removes a component from its parent. If it contains the focus, then the focus moves to the next component.
pub fn remove_from_parent_with_focus_transfer(c: Component) {
    if focus::focus_owner().is_some_and(|o| o == c || c.is_ancestor_of(o)) {
        let cycle = focus::focus_cycle(popup::top_level(c));
        let inside = |x: Component| x == c || c.is_ancestor_of(x);
        let last = cycle.iter().rposition(|x| inside(*x)).unwrap_or(0);
        let next = cycle.iter().cycle().skip(last + 1).take(cycle.len()).find(|x| !inside(**x));
        match next {
            Some(n) => n.request_focus(),
            None => focus::clear_focus(),
        }
    }
    if let Some(p) = c.parent() {
        p.remove(c);
        p.revalidate();
        p.repaint();
    }
}

/// Height of a line of text.
pub fn line_height(c: Component, default: i32) -> i32 {
    match c.font_metrics().height() {
        0 => default,
        h => h,
    }
}

/// Adds a separator to a popup menu, except if the menu is empty or its last item is a separator.
pub fn add_separator_if_necessary(popup: Component) {
    if popup.children().last().is_some_and(|c| c.kind() != Kind::PopupMenuSeparator) {
        popup.add_separator();
    }
}
/// Removes separators at start and end of a popup menu, and separators that follow another separator.
pub fn remove_extra_separators(popup: Component) {
    let mut after_separator = true;
    let mut last = None;
    for c in popup.children() {
        let separator = c.kind() == Kind::PopupMenuSeparator;
        if separator && after_separator {
            popup.remove(c);
            continue;
        }
        if !c.is_visible() {
            continue;
        }
        after_separator = separator;
        last = Some(c);
    }
    if let Some(c) = last.filter(|c| c.kind() == Kind::PopupMenuSeparator) {
        popup.remove(c);
    }
}

/// Paints a filled triangle. Its long side has `width` pixels.
/// It points down if `horizontal` is `true`, otherwise to the right.
pub fn paint_arrow(g: &mut Graphics2D, color: Color, x: i32, y: i32, width: i32, horizontal: bool) {
    g.set_color(color);
    let mut i = 0;
    while width - 2 * i > 0 {
        let length = width - 2 * i;
        if horizontal {
            g.fill_rect(x + i, y + i, length, 1);
        } else {
            g.fill_rect(x + i, y + i, 1, length);
        }
        i += 1;
    }
}
/// Paints a cross.
pub fn paint_cross(g: &mut Graphics2D, color: Color, center_x: i32, center_y: i32, size: i32, width: i32) {
    g.set_color(color);
    paint_cross_shape(g, center_x, center_y, size, width);
}
pub(crate) fn paint_cross_shape(g: &mut Graphics2D, center_x: i32, center_y: i32, size: i32, width: i32) {
    let (x, y, s) = (center_x as f32, center_y as f32, size as f32);
    g.save();
    g.set_antialiasing(true);
    g.set_stroke(Stroke::new(width as f32));
    g.draw_line_f(x - s, y - s, x + s, y + s);
    g.draw_line_f(x + s, y - s, x - s, y + s);
    g.restore();
}

/// Font with another style and size difference (`FontUtils`).
pub fn derive_font(f: &Font, style: i32, size_difference: f32) -> Font {
    f.derive_style(style).derive_size(f.size2d() + size_difference)
}

/// Purposes of cursors (`JideCursors`). The system cursors are used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JideCursor {
    HorizontalSplit,
    VerticalSplit,
    Drag,
    DragStop,
    North,
    South,
    East,
    West,
    Tab,
    Float,
    Vertical,
    Horizontal,
    Delete,
    DragText,
    DragTextStop,
    Percentage,
    MoveEast,
    MoveWest,
}

impl JideCursor {
    pub fn cursor(self) -> Cursor {
        use JideCursor::*;
        match self {
            HorizontalSplit | Horizontal | Percentage => Cursor::ResizeEW,
            VerticalSplit | Vertical => Cursor::ResizeNS,
            Drag | Tab | Float => Cursor::Move,
            DragStop | DragTextStop | Delete => Cursor::NoDrop,
            DragText => Cursor::Copy,
            North => Cursor::ResizeN,
            South => Cursor::ResizeS,
            East | MoveEast => Cursor::ResizeE,
            West | MoveWest => Cursor::ResizeW,
        }
    }
}
