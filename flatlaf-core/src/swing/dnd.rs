//! Drag and drop within the windows of the application
//! (counterpart of `javax.swing.TransferHandler` and `javax.swing.DropMode`).
//!
//! Dragging starts at a list, tree, table or text component if its property `dragEnabled` is `true`.
//! What is dragged and what happens when it is dropped is defined by the [`TransferHandler`]s
//! of the components. Components without own handler export their selection as text
//! and text components also import text.
//!
//! ```no_run
//! use flatlaf::swing::dnd::{DropMode, Transfer, TransferHandler};
//! use flatlaf::Component;
//! use std::rc::Rc;
//!
//! struct Handler;
//! impl TransferHandler for Handler {
//!     fn can_import(&self, t: &Transfer) -> bool {
//!         t.data.text.is_some()
//!     }
//!     fn import_data(&self, t: &Transfer) -> bool {
//!         println!("dropped at {:?}", t.location);
//!         true
//!     }
//! }
//!
//! let list = Component::list(["a", "b", "c"]);
//! list.set_prop("dragEnabled", true);
//! list.set_drop_mode(DropMode::OnOrInsert);
//! list.set_transfer_handler(Some(Rc::new(Handler)));
//! ```

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::{list, scroll, table, text, tree};
use crate::defaults::value::Value;
use crate::ui::component::{Component, Cursor, Kind};
use crate::ui::event::{modifiers, MouseEvent};
use crate::ui::popup;
use crate::util::geom::{Point, Rectangle};
use crate::util::system_info;

/// Where data may be dropped in lists, trees, tables and text components.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropMode {
    /// On items; the text caret shows the location in text components.
    #[default]
    UseSelection,
    /// On items.
    On,
    /// Between items.
    Insert,
    /// Between rows of tables.
    InsertRows,
    /// Between columns of tables.
    InsertCols,
    OnOrInsert,
    OnOrInsertRows,
    OnOrInsertCols,
}

impl DropMode {
    const NAMES: [(DropMode, &'static str); 8] = [
        (DropMode::UseSelection, "USE_SELECTION"),
        (DropMode::On, "ON"),
        (DropMode::Insert, "INSERT"),
        (DropMode::InsertRows, "INSERT_ROWS"),
        (DropMode::InsertCols, "INSERT_COLS"),
        (DropMode::OnOrInsert, "ON_OR_INSERT"),
        (DropMode::OnOrInsertRows, "ON_OR_INSERT_ROWS"),
        (DropMode::OnOrInsertCols, "ON_OR_INSERT_COLS"),
    ];
    /// Name used in styles (e.g. `dropMode: ON_OR_INSERT`).
    pub fn name(self) -> &'static str {
        Self::NAMES.iter().find(|(m, _)| *m == self).map_or("", |(_, n)| n)
    }
    pub fn from_name(name: &str) -> Option<DropMode> {
        Self::NAMES.iter().find(|(_, n)| *n == name).map(|(m, _)| *m)
    }
    fn on(self) -> bool {
        !matches!(self, DropMode::Insert | DropMode::InsertRows | DropMode::InsertCols)
    }
    fn insert(self) -> bool {
        !matches!(self, DropMode::UseSelection | DropMode::On)
    }
    fn insert_rows(self) -> bool {
        self.insert() && !matches!(self, DropMode::InsertCols | DropMode::OnOrInsertCols)
    }
    fn insert_cols(self) -> bool {
        self.insert() && !matches!(self, DropMode::InsertRows | DropMode::OnOrInsertRows)
    }
}

/// Location in a component where data is dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropLocation {
    List(list::DropLocation),
    Tree(tree::TreeDropLocation),
    Table(table::DropLocation),
    /// Offset in a text.
    Text(usize),
    /// Location in any other component, or at an empty location of a list, tree or table.
    Point(Point),
}

/// Data that is transferred.
#[derive(Clone, Default)]
pub struct TransferData {
    pub text: Option<String>,
    pub object: Option<Rc<dyn Any>>,
}

impl TransferData {
    pub fn text(s: impl Into<String>) -> TransferData {
        TransferData { text: Some(s.into()), object: None }
    }
    pub fn object(o: impl Any) -> TransferData {
        TransferData { text: None, object: Some(Rc::new(o)) }
    }
}

/// Data is moved over or dropped on a component.
pub struct Transfer {
    /// Component that receives the data.
    pub component: Component,
    /// Component where dragging has started.
    pub source: Component,
    pub location: DropLocation,
    /// The user wants to copy the data (e.g. holds the Ctrl key); otherwise data is moved
    /// if the source supports it.
    pub copy: bool,
    pub data: TransferData,
}

/// Exports data from and imports data into a component.
pub trait TransferHandler {
    /// Data to drag; `None` if there is nothing to drag.
    fn create_transferable(&self, c: Component) -> Option<TransferData> {
        selected_text(c).map(TransferData::text)
    }
    /// Whether the component supports removing data after it was moved.
    fn can_move(&self, _c: Component) -> bool {
        false
    }
    /// Whether data can be dropped at a location.
    fn can_import(&self, _t: &Transfer) -> bool {
        false
    }
    /// Data was dropped. Returns whether it was accepted.
    fn import_data(&self, _t: &Transfer) -> bool {
        false
    }
    /// Invoked for the source after data was dropped. If `moved` is `true`, then the data should be removed.
    fn export_done(&self, _source: Component, _data: &TransferData, _moved: bool) {}
}

/// Handler of components that have no own one.
struct DefaultTransferHandler;

impl TransferHandler for DefaultTransferHandler {
    fn can_move(&self, c: Component) -> bool {
        c.kind().is_text_component() && c.is_editable()
    }
    fn can_import(&self, t: &Transfer) -> bool {
        t.data.text.is_some() && t.component.kind().is_text_component() && t.component.is_editable() && t.component.is_enabled()
    }
    fn import_data(&self, t: &Transfer) -> bool {
        let (Some(s), DropLocation::Text(offset)) = (&t.data.text, t.location) else { return false };
        let c = t.component;
        if t.source == c {
            let (a, b) = (c.selection_start(), c.selection_end());
            if !t.copy {
                // move within the same text
                if offset >= a && offset <= b {
                    return false;
                }
                c.replace_selection("");
                let offset = if offset > b { offset - (b - a) } else { offset };
                c.select(offset, offset);
            } else {
                c.select(offset, offset);
            }
        } else {
            c.select(offset, offset);
        }
        c.replace_selection(s);
        let end = c.selection_end();
        c.select(end.saturating_sub(s.chars().count()), end);
        c.request_focus();
        true
    }
    fn export_done(&self, source: Component, _data: &TransferData, moved: bool) {
        if moved && source.kind().is_text_component() {
            source.replace_selection("");
        }
    }
}

/// Text of the selected items of a component.
pub fn selected_text(c: Component) -> Option<String> {
    match c.kind() {
        Kind::List => list::selected_text(c),
        Kind::Tree => tree::selected_text(c),
        Kind::Table => table::selected_text(c),
        Kind::PasswordField => None,
        k if k.is_text_component() => c.selected_text(),
        _ => None,
    }
    .filter(|s| !s.is_empty())
}

const HANDLER: &str = "JComponent.transferHandler";
const DROP_MODE: &str = "JComponent.dropMode";

struct HandlerRef(Rc<dyn TransferHandler>);

impl Component {
    /// Sets how data is dragged from and dropped on this component; `None` for the default behavior.
    pub fn set_transfer_handler(self, h: Option<Rc<dyn TransferHandler>>) {
        self.put_client_property(HANDLER, h.map_or(Value::Null, |h| Value::Object(Rc::new(HandlerRef(h)))));
    }
    pub fn transfer_handler(self) -> Option<Rc<dyn TransferHandler>> {
        self.client_property(HANDLER).as_object::<HandlerRef>().map(|h| h.0.clone())
    }
    pub fn set_drop_mode(self, m: DropMode) {
        self.put_client_property(DROP_MODE, Value::Object(Rc::new(m)));
    }
    pub fn drop_mode(self) -> DropMode {
        self.client_property(DROP_MODE).as_object::<DropMode>().copied().unwrap_or_default()
    }
}

fn handler(c: Component) -> Option<Rc<dyn TransferHandler>> {
    c.transfer_handler().or_else(|| (c.kind().is_text_component() || is_items(c)).then(|| Rc::new(DefaultTransferHandler) as Rc<dyn TransferHandler>))
}
fn is_items(c: Component) -> bool {
    matches!(c.kind(), Kind::List | Kind::Tree | Kind::Table)
}

//---- drop location ----

/// Part of an item: first, middle or last. There is no middle part if items cannot be dropped on it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Before,
    On,
    After,
}

fn section(pos: i32, start: i32, size: i32, mode_on: bool) -> Section {
    if !mode_on {
        return if pos < start + size / 2 { Section::Before } else { Section::After };
    }
    let edge = if size >= 30 { 10 } else { size / 3 };
    if pos < start + edge {
        Section::Before
    } else if pos >= start + size - edge {
        Section::After
    } else {
        Section::On
    }
}

/// Drop location for a mouse location in a component.
pub fn drop_location_for_point(c: Component, p: Point) -> DropLocation {
    let mode = c.drop_mode();
    let l = match c.kind() {
        Kind::List => list_location(c, p, mode).map(DropLocation::List),
        Kind::Tree => tree_location(c, p, mode).map(DropLocation::Tree),
        Kind::Table => table_location(c, p, mode).map(DropLocation::Table),
        k if k.is_text_component() => Some(DropLocation::Text(text::view_to_model(c, p.x, p.y))),
        _ => None,
    };
    l.unwrap_or(DropLocation::Point(p))
}

fn list_location(c: Component, p: Point, mode: DropMode) -> Option<list::DropLocation> {
    let on = |index| Some(list::DropLocation { index, insert: false });
    let insert = |index| Some(list::DropLocation { index, insert: true });
    if !mode.insert() {
        return on(list::index_at(c, p)?);
    }
    let Some(i) = list::location_to_index(c, p) else { return insert(c.list_len()) };
    let b = list::cell_bounds(c, i)?;
    let horizontal = c.prop_int("layoutOrientation") == list::LAYOUT_HORIZONTAL_WRAP;
    let s = if horizontal {
        match section(p.x, b.x, b.width, mode.on()) {
            Section::Before if !c.is_left_to_right() => Section::After,
            Section::After if !c.is_left_to_right() => Section::Before,
            s => s,
        }
    } else {
        section(p.y, b.y, b.height, mode.on())
    };
    match s {
        Section::Before => insert(i),
        Section::After => insert(i + 1),
        Section::On => on(i),
    }
}

fn tree_location(c: Component, p: Point, mode: DropMode) -> Option<tree::TreeDropLocation> {
    let m = c.tree_model();
    let on = |node| Some(tree::TreeDropLocation { node, index: None });
    let Some(row) = tree::closest_row(c, p.y) else {
        // empty tree or invisible root without children
        return m.root().filter(|_| mode.insert()).map(|node| tree::TreeDropLocation { node, index: Some(0) });
    };
    let b = tree::row_bounds(c, row)?;
    let node = c.tree_rows()[row].node;
    if !mode.insert() {
        return if p.y >= b.y && p.y < b.bottom() { on(node) } else { None };
    }
    let s = section(p.y, b.y, b.height, mode.on());
    if s == Section::On {
        return on(node);
    }
    let Some(parent) = m.parent(node) else {
        // before or after the root
        return if s == Section::After && (c.is_node_expanded(node) || !mode.on()) { Some(tree::TreeDropLocation { node, index: Some(0) }) } else { on(node).filter(|_| mode.on()) };
    };
    let index = (0..m.child_count(parent)).find(|&i| m.child(parent, i) == Some(node))?;
    if s == Section::After && c.is_node_expanded(node) && m.child_count(node) > 0 {
        return Some(tree::TreeDropLocation { node, index: Some(0) });
    }
    Some(tree::TreeDropLocation { node: parent, index: Some(if s == Section::After { index + 1 } else { index }) })
}

fn table_location(t: Component, p: Point, mode: DropMode) -> Option<table::DropLocation> {
    let (row, column) = (table::row_at(t, p.y), table::column_at(t, p.x));
    let loc = |row, column, insert_row, insert_column| Some(table::DropLocation { row, column, insert_row, insert_column });
    if !mode.insert() {
        return loc(row?, column?, false, false);
    }
    let (r, c) = (row.unwrap_or(t.row_count()), column.unwrap_or(t.column_count()));
    let (Some(row), Some(column)) = (row, column) else {
        // below the last row or beside the last column
        return if row.is_none() && mode.insert_rows() {
            loc(r, c.min(t.column_count().saturating_sub(1)), true, false)
        } else if column.is_none() && mode.insert_cols() {
            loc(r.min(t.row_count().saturating_sub(1)), c, false, true)
        } else {
            None
        };
    };
    let b = table::cell_rect(t, row, column, true);
    let h = if mode.insert_cols() { section(p.x, b.x, b.width, true) } else { Section::On };
    let v = if mode.insert_rows() { section(p.y, b.y, b.height, mode.on() || mode.insert_cols()) } else { Section::On };
    // prefer the nearest edge
    if h != Section::On && (v == Section::On || (p.x - b.x).min(b.right() - p.x) < (p.y - b.y).min(b.bottom() - p.y)) {
        let after = (h == Section::After) == t.is_left_to_right();
        return loc(row, column + usize::from(after), false, true);
    }
    match v {
        Section::Before => loc(row, column, true, false),
        Section::After => loc(row + 1, column, true, false),
        Section::On if mode.on() => loc(row, column, false, false),
        Section::On => {
            // only inserting is allowed
            let after = p.y >= b.y + b.height / 2;
            loc(row + usize::from(after && mode.insert_rows()), column, mode.insert_rows(), !mode.insert_rows())
        }
    }
}

/// Shows the drop location in a component.
fn show_location(c: Component, l: Option<DropLocation>) {
    if !c.is_alive() {
        return;
    }
    match c.kind() {
        Kind::List => c.set_list_drop_location(l.and_then(|l| if let DropLocation::List(l) = l { Some(l) } else { None })),
        Kind::Tree => c.set_tree_drop_location(l.and_then(|l| if let DropLocation::Tree(l) = l { Some(l) } else { None })),
        Kind::Table => c.set_table_drop_location(l.and_then(|l| if let DropLocation::Table(l) = l { Some(l) } else { None })),
        k if k.is_text_component() => text::set_drop_offset(c, l.and_then(|l| if let DropLocation::Text(o) = l { Some(o) } else { None })),
        _ => {}
    }
}

//---- drag gesture ----

/// Distance that the mouse must be moved until dragging starts.
const DRAG_THRESHOLD: i32 = 5;

#[derive(Clone)]
enum Phase {
    /// Mouse button is pressed on an item that may be dragged.
    Armed {
        /// Mouse pressed event was not yet dispatched because it would change the selection.
        deferred: Option<MouseEvent>,
    },
    Dragging { data: TransferData, handler: Rc<dyn TransferHandler> },
}

#[derive(Clone)]
struct Drag {
    source: Component,
    start: Point,
    phase: Phase,
}

thread_local! {
    static DRAG: RefCell<Option<Drag>> = const { RefCell::new(None) };
    static TARGET: Cell<Option<(Component, bool)>> = const { Cell::new(None) };
}

fn is_copy(mods: u32) -> bool {
    mods & if system_info::is_macos() { modifiers::ALT } else { modifiers::CTRL } != 0
}

/// Whether a mouse location is at a selected item (`Some(true)`), another item (`Some(false)`) or neither.
fn is_selected_item_at(c: Component, p: Point) -> Option<bool> {
    match c.kind() {
        Kind::List => list::index_at(c, p).map(|i| c.list_selection().is_selected(i)),
        Kind::Tree => {
            let row = tree::closest_row(c, p.y)?;
            let b = tree::row_bounds(c, row)?;
            let r = c.tree_rows()[row];
            let wide = crate::ui::flat::tree::is_wide_selection(c);
            if p.y < b.y || p.y >= b.bottom() || !wide && (p.x < b.x || p.x >= b.right()) || tree::is_in_expand_control(c, &r, p.x) {
                return None;
            }
            Some(c.is_node_selected(r.node))
        }
        Kind::Table => {
            let (r, col) = table::cell_at(c, p)?;
            Some(c.is_cell_selected(r, col))
        }
        Kind::PasswordField => None,
        k if k.is_text_component() => {
            let o = text::view_to_model(c, p.x, p.y);
            // no other items: dragging the mouse selects text
            (c.selection_start() < c.selection_end() && o >= c.selection_start() && o <= c.selection_end()).then_some(true)
        }
        _ => None,
    }
}

/// The left mouse button is pressed. Returns `true` if the event must not be dispatched (yet).
pub(crate) fn mouse_pressed(c: Component, e: &MouseEvent) -> bool {
    cancel();
    if !e.is_left() || e.click_count > 1 || !c.is_enabled() || !(c.kind().is_text_component() || is_items(c)) || !c.prop_bool("dragEnabled") {
        return false;
    }
    let Some(selected) = is_selected_item_at(c, e.point()) else { return false };
    if e.is_shift_down() && !selected {
        return false;
    }
    let deferred = selected.then(|| e.clone());
    if selected && !c.has_focus() {
        c.request_focus();
    }
    DRAG.set(Some(Drag { source: c, start: Point::new(e.window_x, e.window_y), phase: Phase::Armed { deferred } }));
    selected
}

/// The mouse was moved while a button is pressed. Returns `true` if the event was consumed.
pub(crate) fn mouse_dragged(w: Component, p: Point, mods: u32) -> bool {
    let Some(mut d) = DRAG.with_borrow(|d| d.clone()) else { return false };
    if !d.source.is_alive() {
        cancel();
        return false;
    }
    if let Phase::Armed { .. } = d.phase {
        if (p.x - d.start.x).abs() < DRAG_THRESHOLD && (p.y - d.start.y).abs() < DRAG_THRESHOLD {
            return true;
        }
        let Some(handler) = handler(d.source) else { return false };
        let Some(data) = handler.create_transferable(d.source) else {
            // nothing to drag
            DRAG.set(None);
            return true;
        };
        d.phase = Phase::Dragging { data, handler };
        DRAG.set(Some(d.clone()));
    }
    if let Phase::Dragging { data, handler } = &d.phase {
        let t = find_target(w, p, mods, &d, data, handler);
        update_target(t.as_ref().map(|t| (t.0.component, t.1, t.0.location)));
        if let Some((t, _)) = &t {
            auto_scroll(t.component, local(t.component, p));
        }
    }
    true
}

fn local(c: Component, p: Point) -> Point {
    let o = popup::to_window(c, Point::new(0, 0));
    Point::new(p.x - o.x, p.y - o.y)
}

/// Searches for the component that can receive the data.
fn find_target(w: Component, p: Point, mods: u32, d: &Drag, data: &TransferData, source_handler: &Rc<dyn TransferHandler>) -> Option<(Transfer, bool)> {
    // window below the mouse
    let (mut w, mut p) = (w, p);
    if !w.local_bounds().contains(p.x, p.y) {
        let screen = Point::new(w.x() + p.x, w.y() + p.y);
        w = super::window::windows().into_iter().filter(|x| *x != w && x.is_visible()).find(|x| x.bounds().contains(screen.x, screen.y))?;
        p = Point::new(screen.x - w.x(), screen.y - w.y());
    }
    let mut c = super::input::mouse_target(w, p);
    while let Some(x) = c {
        if x.is_enabled() && x.transfer_handler().is_some() || x.kind().is_text_component() || is_items(x) {
            let h = handler(x)?;
            let copy = is_copy(mods) || !source_handler.can_move(d.source);
            let t = Transfer { component: x, source: d.source, location: drop_location_for_point(x, local(x, p)), copy, data: data.clone() };
            let accepted = x.is_enabled() && h.can_import(&t);
            return Some((t, accepted));
        }
        c = x.parent();
    }
    None
}

fn update_target(t: Option<(Component, bool, DropLocation)>) {
    let old = TARGET.replace(t.map(|t| (t.0, t.1)));
    if let Some((c, _)) = old.filter(|o| t.is_none_or(|t| t.0 != o.0)) {
        show_location(c, None);
    }
    if let Some((c, accepted, l)) = t {
        show_location(c, accepted.then_some(l));
    }
}

/// Scrolls if the mouse is near to an edge of the visible area.
fn auto_scroll(c: Component, p: Point) {
    const EDGE: i32 = 12;
    if c.parent().is_none_or(|p| p.kind() != Kind::Viewport) {
        return;
    }
    let v = scroll::visible_rect(c);
    let step = c.font_metrics().height();
    let delta = |pos: i32, start: i32, size: i32| {
        if pos < start + EDGE {
            -step
        } else if pos >= start + size - EDGE {
            step
        } else {
            0
        }
    };
    let (dx, dy) = (delta(p.x, v.x, v.width), delta(p.y, v.y, v.height));
    if dx != 0 || dy != 0 {
        scroll::scroll_rect_to_visible(c, Rectangle::new(v.x + dx, v.y + dy, v.width, v.height));
    }
}

/// Result of releasing the mouse button.
pub(crate) enum Released {
    /// There is no drag gesture.
    No,
    /// Data was not dragged. The mouse pressed event must be dispatched now.
    Click(Component, Option<MouseEvent>),
    /// Data was dropped, or dragging was canceled.
    Dropped,
}

pub(crate) fn mouse_released(w: Component, p: Point, mods: u32) -> Released {
    let Some(d) = DRAG.take() else { return Released::No };
    match &d.phase {
        Phase::Armed { deferred } => Released::Click(d.source, deferred.clone()),
        Phase::Dragging { data, handler: source_handler } => {
            let t = d.source.is_alive().then(|| find_target(w, p, mods, &d, data, source_handler)).flatten();
            update_target(None);
            let mut moved = false;
            if let Some((t, true)) = &t {
                let accepted = handler(t.component).is_some_and(|h| h.import_data(t));
                // moving within a text component is already done
                moved = accepted && !t.copy && (t.source != t.component || t.component.transfer_handler().is_some());
            }
            if d.source.is_alive() {
                source_handler.export_done(d.source, data, moved);
            }
            Released::Dropped
        }
    }
}

/// Cancels dragging, e.g. if the user presses the Escape key. Returns `false` if nothing is dragged.
pub fn cancel() -> bool {
    let d = DRAG.take();
    update_target(None);
    matches!(d, Some(Drag { phase: Phase::Dragging { .. }, .. }))
}

pub fn is_dragging() -> bool {
    DRAG.with_borrow(|d| matches!(d, Some(Drag { phase: Phase::Dragging { .. }, .. })))
}

/// Mouse cursor while dragging.
pub(crate) fn cursor() -> Option<Cursor> {
    is_dragging().then(|| if TARGET.get().is_some_and(|t| t.1) { Cursor::Copy } else { Cursor::NoDrop })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laf::themes::FlatLightLaf;
    use crate::swing::layout::FlowLayout;
    use crate::swing::{input, window};
    use crate::ui::event::{KeyEvent, KeyEventKind, MouseButton};

    struct Recorder(Rc<RefCell<Vec<String>>>);
    impl TransferHandler for Recorder {
        fn can_import(&self, t: &Transfer) -> bool {
            t.data.text.is_some()
        }
        fn import_data(&self, t: &Transfer) -> bool {
            self.0.borrow_mut().push(format!("{} {:?}", t.data.text.as_deref().unwrap(), t.location));
            true
        }
    }

    fn drag(w: Component, from: Point, to: Point) {
        input::mouse_moved(w, from, 0);
        input::mouse_pressed(w, from, MouseButton::Left, 0);
        for i in 1..=10 {
            input::mouse_moved(w, Point::new(from.x + (to.x - from.x) * i / 10, from.y + (to.y - from.y) * i / 10), 0);
        }
    }
    fn at(c: Component, x: i32, y: i32) -> Point {
        let l = c.location_in_root();
        Point::new(l.x + x, l.y + y)
    }

    fn show(c: &[Component]) -> Component {
        let w = window::frame("");
        window::content_pane(w).set_layout(Some(FlowLayout::centered()));
        for c in c {
            window::content_pane(w).add(*c);
        }
        window::pack(w);
        window::show(w);
        w.validate();
        w
    }

    #[test]
    fn lists() {
        FlatLightLaf::setup();
        let (a, b) = (Component::list(["a", "b", "c"]), Component::list(["x", "y", "z"]));
        let w = show(&[a, b]);
        let log = Rc::new(RefCell::new(Vec::new()));
        b.set_transfer_handler(Some(Rc::new(Recorder(log.clone()))));
        b.set_drop_mode(DropMode::OnOrInsert);
        a.set_prop("dragEnabled", true);
        let h = list::cell_bounds(b, 0).unwrap().height;

        // on second item
        drag(w, at(a, 3, 3), at(b, 3, h + h / 2));
        assert!(is_dragging());
        assert_eq!(list::drop_location(b), Some(list::DropLocation { index: 1, insert: false }));
        assert_eq!(input::cursor(w), Cursor::Copy);
        input::mouse_released(w, at(b, 3, h + h / 2), MouseButton::Left, 0);
        assert!(!is_dragging());
        assert_eq!(list::drop_location(b), None);
        assert_eq!(log.borrow_mut().pop().as_deref(), Some("a List(DropLocation { index: 1, insert: false })"));

        // after last item
        a.list_selection().set_interval(0, 1);
        drag(w, at(a, 3, 3), at(b, 3, 3 * h - 1));
        input::mouse_released(w, at(b, 3, 3 * h - 1), MouseButton::Left, 0);
        assert_eq!(log.borrow_mut().pop().as_deref(), Some("a\nb List(DropLocation { index: 3, insert: true })"));
        assert_eq!(a.list_selection().indices(), [0, 1]);

        // lists do not accept data by default; canceling
        drag(w, at(a, 3, 3), at(a, 3, 2 * h + 3));
        assert_eq!(input::cursor(w), Cursor::NoDrop);
        input::key_event(w, &KeyEvent { kind: KeyEventKind::Pressed, key: "ESCAPE".into(), ch: None, modifiers: 0, consumed: false });
        assert!(!is_dragging());
        input::mouse_released(w, at(a, 3, 3), MouseButton::Left, 0);

        // clicking a selected item selects only this item
        input::mouse_pressed(w, at(a, 3, h + 3), MouseButton::Left, 0);
        assert_eq!(a.list_selection().indices(), [0, 1]);
        input::mouse_released(w, at(a, 3, h + 3), MouseButton::Left, 0);
        assert_eq!(a.list_selection().indices(), [1]);
        window::request_close(w);
    }

    #[test]
    fn move_and_copy_text() {
        // Alt key is used on macOS
        system_info::set_platform_override(Some(system_info::Platform::Linux));
        FlatLightLaf::setup();
        let (a, b) = (Component::text_field("one two", 10), Component::text_field("x", 10));
        let w = show(&[a, b]);
        a.set_prop("dragEnabled", true);
        let start = |c, i| {
            let r = text::model_to_view(c, i);
            at(c, r.x + 1, r.y + 3)
        };
        a.select(4, 7);
        drag(w, start(a, 5), start(b, 1));
        input::mouse_released(w, start(b, 1), MouseButton::Left, 0);
        assert_eq!((a.text(), b.text()), ("one ".to_string(), "xtwo".to_string()));
        assert_eq!(b.selected_text().as_deref(), Some("two"));

        // within a text field
        a.set_text("one two");
        a.select(0, 4);
        drag(w, start(a, 1), start(a, 7));
        input::mouse_released(w, start(a, 7), MouseButton::Left, 0);
        assert_eq!(a.text(), "twoone ");

        a.select(0, 3);
        drag(w, start(a, 1), start(a, 6));
        input::mouse_released(w, start(a, 6), MouseButton::Left, modifiers::CTRL);
        assert_eq!(a.text(), "twoonetwo ");
        window::request_close(w);
    }

    #[test]
    fn trees_and_tables() {
        FlatLightLaf::setup();
        let tree = Component::tree(Rc::new(tree::DefaultTreeModel::sample()));
        let model = table::DefaultTableModel::new(&["1", "2"], vec![vec!["a".into(), "b".into()], vec!["c".into(), "d".into()]]);
        let table = Component::table(Rc::new(model));
        let w = show(&[tree, table]);
        tree.set_drop_mode(DropMode::OnOrInsert);
        let row = |r| tree::row_bounds(tree, r).unwrap();
        let loc = |x, y| match drop_location_for_point(tree, Point::new(x, y)) {
            DropLocation::Tree(l) => (l.node, l.index),
            l => panic!("{l:?}"),
        };
        let root = tree.tree_model().root().unwrap();
        let r = row(1);
        assert_eq!(loc(r.x, r.y + r.height / 2), (tree.node_of_row(1).unwrap(), None));
        assert_eq!(loc(r.x, r.y), (root, Some(0)));
        assert_eq!(loc(r.x, r.bottom() - 1), (root, Some(1)));

        let cell = table::cell_rect(table, 1, 1, true);
        let loc = |x, y| match drop_location_for_point(table, Point::new(x, y)) {
            DropLocation::Table(l) => (l.row, l.column, l.insert_row, l.insert_column),
            l => panic!("{l:?}"),
        };
        let center = (cell.x + cell.width / 2, cell.y + cell.height / 2);
        assert_eq!(loc(center.0, center.1), (1, 1, false, false));
        table.set_drop_mode(DropMode::InsertRows);
        assert_eq!(loc(center.0, cell.y), (1, 1, true, false));
        assert_eq!(loc(center.0, cell.bottom() - 1), (2, 1, true, false));
        table.set_drop_mode(DropMode::OnOrInsertCols);
        assert_eq!(loc(center.0, center.1), (1, 1, false, false));
        assert_eq!(loc(cell.right() - 1, center.1), (1, 2, false, true));
        window::request_close(w);
    }
}
