//! Lists (`JList`, `DefaultListCellRenderer` and `BasicListUI`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use super::constants::*;
use super::renderer::{self, value_text};
use super::scroll::{self, Scrollable};
use super::selection::{SelectionMode, SelectionModel};
use crate::defaults::ui_manager;
use crate::defaults::value::{UIColor, Value};
use crate::laf::input_maps;
use crate::style_fields;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::{Event, KeyEventKind, MouseEventKind};
use crate::util::geom::{Dimension, Point, Rectangle};

/// Layout orientations.
pub const LAYOUT_VERTICAL: i32 = 0;
pub const LAYOUT_VERTICAL_WRAP: i32 = 1;
pub const LAYOUT_HORIZONTAL_WRAP: i32 = 2;

style_fields! {
    /// Properties of lists.
    pub struct ListProps {
        "visibleRowCount" visible_row_count: i32 = 8,
        "layoutOrientation" layout_orientation: i32 = LAYOUT_VERTICAL,
        "fixedCellWidth" fixed_cell_width: i32 = -1,
        "fixedCellHeight" fixed_cell_height: i32 = -1,
        "selectionBackground" selection_background: Option<UIColor> = None,
        "selectionForeground" selection_foreground: Option<UIColor> = None,
        "dragEnabled" drag_enabled: bool = false,
    }
}

/// State passed to cell renderers.
#[derive(Clone, Copy, Debug)]
pub struct CellState {
    pub index: usize,
    pub selected: bool,
    pub focused: bool,
}

/// Creates (or configures) a component for painting a cell.
pub type ListCellRenderer = Rc<dyn Fn(Component, &Value, CellState) -> Component>;

/// Drop location of a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropLocation {
    pub index: usize,
    /// insert before `index`, otherwise drop on `index`
    pub insert: bool,
}

#[derive(Clone, Debug, Default)]
struct Layout {
    cell_width: i32,
    /// height for all rows; -1 if rows have different heights
    cell_height: i32,
    heights: Vec<i32>,
    columns: usize,
    rows_per_column: usize,
    preferred_height: i32,
    list_size: Dimension,
}

/// Data model and state of a list.
pub struct ListModel {
    items: RefCell<Vec<Value>>,
    pub selection: Rc<SelectionModel>,
    renderer: RefCell<Option<ListCellRenderer>>,
    default_renderer: Cell<Option<Component>>,
    drop: Cell<Option<DropLocation>>,
    layout: RefCell<Option<Rc<Layout>>>,
    typed: RefCell<(String, Option<Instant>)>,
}

pub(crate) fn init(c: Component) {
    let selection = Rc::new(SelectionModel::new());
    selection.add_listener(move || {
        c.repaint();
        c.fire(ListenerKind::Selection);
    });
    c.set_model(Rc::new(ListModel {
        items: RefCell::default(),
        selection,
        renderer: RefCell::new(None),
        default_renderer: Cell::new(None),
        drop: Cell::new(None),
        layout: RefCell::new(None),
        typed: RefCell::default(),
    }));
}

pub(crate) fn dispose(c: Component) {
    if let Some(r) = c.model::<ListModel>().and_then(|m| m.default_renderer.take()) {
        r.dispose();
    }
}

fn model(c: Component) -> Rc<ListModel> {
    c.model::<ListModel>().expect("list model")
}

impl Component {
    /// Creates a list with items.
    pub fn list<T: Into<Value>>(items: impl IntoIterator<Item = T>) -> Component {
        let c = Component::new(Kind::List);
        c.set_list_items(items.into_iter().map(Into::into).collect());
        c
    }
    pub fn list_items(self) -> Vec<Value> {
        self.model::<ListModel>().map(|m| m.items.borrow().clone()).unwrap_or_default()
    }
    pub fn list_item(self, i: usize) -> Option<Value> {
        self.model::<ListModel>().and_then(|m| m.items.borrow().get(i).cloned())
    }
    pub fn list_len(self) -> usize {
        self.model::<ListModel>().map(|m| m.items.borrow().len()).unwrap_or(0)
    }
    pub fn set_list_items(self, items: Vec<Value>) {
        let m = model(self);
        *m.items.borrow_mut() = items;
        m.selection.clear();
        changed(self);
        self.fire_property_change("model", &Value::Null, &Value::Null);
    }
    pub fn insert_list_item(self, i: usize, v: impl Into<Value>) {
        let m = model(self);
        m.items.borrow_mut().insert(i, v.into());
        m.selection.insert_rows(i, 1);
        changed(self);
        self.fire_property_change("model", &Value::Null, &Value::Null);
    }
    pub fn remove_list_item(self, i: usize) {
        let m = model(self);
        m.items.borrow_mut().remove(i);
        m.selection.remove_rows(i, 1);
        changed(self);
        self.fire_property_change("model", &Value::Null, &Value::Null);
    }
    /// Sets the cell renderer; `None` uses the default renderer.
    pub fn set_list_renderer(self, r: Option<ListCellRenderer>) {
        *model(self).renderer.borrow_mut() = r;
        changed(self);
    }
    /// Selection model of a list.
    pub fn list_selection(self) -> Rc<SelectionModel> {
        model(self).selection.clone()
    }
    /// Selected index of lists and combo boxes.
    pub fn selected_index(self) -> Option<usize> {
        if self.kind() == Kind::ComboBox {
            return super::combo::selected_index(self);
        }
        self.model::<ListModel>().and_then(|m| m.selection.min())
    }
    pub fn set_selected_index(self, i: Option<usize>) {
        if self.kind() == Kind::ComboBox {
            return super::combo::set_selected_index(self, i);
        }
        match i {
            Some(i) if i < self.list_len() => model(self).selection.set_interval(i, i),
            Some(_) => {}
            None => model(self).selection.clear(),
        }
    }
    pub fn set_selection_mode(self, m: SelectionMode) {
        model(self).selection.set_mode(m);
    }
    /// Scrolls so that the cell is visible.
    pub fn ensure_index_is_visible(self, i: usize) {
        if let Some(r) = cell_bounds(self, i) {
            scroll::scroll_rect_to_visible(self, r);
        }
    }
    pub fn set_list_drop_location(self, d: Option<DropLocation>) {
        model(self).drop.set(d);
        self.repaint();
    }
}

fn changed(c: Component) {
    update_layout_state(c);
    c.revalidate();
    c.repaint();
}

/// Discards cached cell sizes.
pub fn update_layout_state(c: Component) {
    if let Some(m) = c.model::<ListModel>() {
        *m.layout.borrow_mut() = None;
    }
}

pub fn selected_count(l: Component) -> usize {
    l.model::<ListModel>().map(|m| m.selection.len()).unwrap_or(0)
}
/// Selected items as text, one line per item.
pub fn selected_text(l: Component) -> Option<String> {
    let t: Vec<String> = l.list_selection().indices().iter().filter_map(|i| l.list_item(*i)).map(|v| value_text(&v)).collect();
    (!t.is_empty()).then(|| t.join("\n"))
}
pub fn drop_location(l: Component) -> Option<DropLocation> {
    l.model::<ListModel>().and_then(|m| m.drop.get())
}

/// `DefaultListCellRenderer.getListCellRendererComponent()`
pub fn configure_default_renderer(r: Component, list: Component, value: &Value, st: CellState) {
    let mut selected = st.selected;
    let (mut bg, mut fg) = (None, None);
    if drop_location(list).is_some_and(|d| !d.insert && d.index == st.index) {
        bg = ui_manager::get_color("List.dropCellBackground");
        fg = ui_manager::get_color("List.dropCellForeground");
        selected = true;
    }
    let (sbg, sfg) = if selected { renderer::selection_colors(list) } else { (None, None) };
    r.set_left_to_right(list.is_left_to_right());
    if selected {
        r.set_background(bg.or(sbg));
        r.set_foreground(fg.or(sfg));
    } else {
        r.set_background(list.background());
        r.set_foreground(list.foreground());
    }
    match value {
        Value::Icon(i) => {
            r.set_icon(Some(i.clone()));
            r.set_text("");
        }
        v => {
            r.set_icon(None);
            r.set_text(&value_text(v));
        }
    }
    r.set_enabled(list.is_enabled());
    r.set_font(list.font());
    let border = if st.focused {
        selected.then(|| ui_manager::get_border("List.focusSelectedCellHighlightBorder")).flatten().or_else(|| ui_manager::get_border("List.focusCellHighlightBorder"))
    } else {
        ui_manager::get_border("List.cellNoFocusBorder")
    };
    r.set_border(border);
    // DefaultListCellRenderer.isOpaque()
    r.set_opaque(!(r.background() == list.background() && list.is_opaque()));
}

/// Component configured for painting a cell.
pub fn cell_renderer(c: Component, i: usize, value: &Value, selected: bool, focused: bool) -> Component {
    let m = model(c);
    let st = CellState { index: i, selected, focused };
    let custom = m.renderer.borrow().clone();
    let r = match custom {
        Some(f) => f(c, value, st),
        None => {
            let r = m.default_renderer.get().unwrap_or_else(|| {
                let r = renderer::new_default_renderer();
                m.default_renderer.set(Some(r));
                r
            });
            renderer::attach(r, c);
            configure_default_renderer(r, c, value, st);
            r
        }
    };
    renderer::attach(r, c);
    r
}

fn layout_state(c: Component) -> Rc<Layout> {
    let m = model(c);
    let orientation = c.prop_int("layoutOrientation");
    if let Some(l) = m.layout.borrow().as_ref() {
        if orientation == LAYOUT_VERTICAL || l.list_size == c.size() {
            return l.clone();
        }
    }
    // BasicListUI.updateLayoutState()
    let (fw, fh) = (c.prop_int("fixedCellWidth"), c.prop_int("fixedCellHeight"));
    let mut l = Layout { cell_width: fw, cell_height: fh, columns: 1, list_size: c.size(), ..Layout::default() };
    let items = c.list_items();
    if fw == -1 || fh == -1 {
        for (i, v) in items.iter().enumerate() {
            let d = renderer::renderer_size(cell_renderer(c, i, v, false, false), c);
            if fw == -1 {
                l.cell_width = l.cell_width.max(d.width);
            }
            if fh == -1 {
                l.heights.push(d.height);
            }
        }
    }
    if l.cell_width < 0 {
        l.cell_width = 0;
    }
    l.rows_per_column = items.len();
    if orientation != LAYOUT_VERTICAL {
        // BasicListUI.updateHorizontalLayoutState()
        let n = items.len();
        let ins = c.insets();
        let (lw, lh) = (c.width() - ins.width(), c.height() - ins.height());
        if n == 0 {
            l.rows_per_column = 0;
            l.columns = 0;
            l.preferred_height = ins.height();
        } else {
            if fh == -1 {
                l.cell_height = l.heights.iter().copied().max().unwrap_or(0);
                l.heights.clear();
            }
            let vis = c.prop_int("visibleRowCount");
            let div = |a: usize, b: usize| a.div_ceil(b).max(1);
            if vis > 0 {
                l.rows_per_column = vis as usize;
                l.columns = div(n, vis as usize);
                if orientation == LAYOUT_HORIZONTAL_WRAP {
                    l.rows_per_column = div(n, l.columns);
                }
            } else if orientation == LAYOUT_VERTICAL_WRAP && l.cell_height != 0 {
                l.rows_per_column = (lh / l.cell_height).max(1) as usize;
                l.columns = div(n, l.rows_per_column);
            } else if orientation == LAYOUT_HORIZONTAL_WRAP && l.cell_width > 0 && c.width() > 0 {
                l.columns = (lw / l.cell_width).max(1) as usize;
                l.rows_per_column = div(n, l.columns);
            }
            l.preferred_height = l.rows_per_column as i32 * l.cell_height + ins.height();
        }
    }
    let l = Rc::new(l);
    *m.layout.borrow_mut() = Some(l.clone());
    l
}

/// Row and column of an index.
fn row_col(l: &Layout, orientation: i32, i: usize) -> (usize, usize) {
    match orientation {
        LAYOUT_VERTICAL_WRAP => (i % l.rows_per_column.max(1), i / l.rows_per_column.max(1)),
        LAYOUT_HORIZONTAL_WRAP => (i / l.columns.max(1), i % l.columns.max(1)),
        _ => (i, 0),
    }
}

/// Bounds of a cell.
pub fn cell_bounds(c: Component, i: usize) -> Option<Rectangle> {
    let n = c.list_len();
    if i >= n {
        return None;
    }
    let l = layout_state(c);
    let ins = c.insets();
    let o = c.prop_int("layoutOrientation");
    let (row, col) = row_col(&l, o, i);
    if o != LAYOUT_VERTICAL {
        let x = if c.is_left_to_right() { ins.left + col as i32 * l.cell_width } else { c.width() - ins.right - (col as i32 + 1) * l.cell_width };
        return Some(Rectangle::new(x, ins.top + row as i32 * l.cell_height, l.cell_width, l.cell_height));
    }
    let (y, h) = if l.cell_height >= 0 { (l.cell_height * i as i32, l.cell_height) } else { (l.heights[..i].iter().sum(), l.heights[i]) };
    Some(Rectangle::new(ins.left, ins.top + y, c.width() - ins.width(), h))
}

/// Index of the cell closest to a location (`JList.locationToIndex()`).
pub fn location_to_index(c: Component, p: Point) -> Option<usize> {
    let n = c.list_len();
    if n == 0 {
        return None;
    }
    let l = layout_state(c);
    let ins = c.insets();
    let o = c.prop_int("layoutOrientation");
    let py = p.y - ins.top;
    if o == LAYOUT_VERTICAL {
        if l.cell_height > 0 {
            return Some((py / l.cell_height).clamp(0, n as i32 - 1) as usize);
        }
        let mut y = 0;
        for (i, h) in l.heights.iter().enumerate() {
            y += h;
            if py < y {
                return Some(i);
            }
        }
        return Some(n - 1);
    }
    let px = if c.is_left_to_right() { p.x - ins.left } else { c.width() - p.x - ins.right - 1 };
    let col = (if l.cell_width > 0 { px / l.cell_width } else { 0 }).clamp(0, l.columns as i32 - 1) as usize;
    let row = (if l.cell_height > 0 { py / l.cell_height } else { 0 }).max(0) as usize;
    let i = if o == LAYOUT_VERTICAL_WRAP {
        let in_col = (n - (col * l.rows_per_column).min(n)).min(l.rows_per_column);
        col * l.rows_per_column + row.min(in_col.saturating_sub(1))
    } else {
        // last cell is used for empty cells and below last row
        if row < l.rows_per_column { row * l.columns + col } else { n - 1 }
    };
    Some(i.min(n - 1))
}

/// Index of the cell at a location or `None` if no cell is at the location.
pub fn index_at(c: Component, p: Point) -> Option<usize> {
    location_to_index(c, p).filter(|i| cell_bounds(c, *i).is_some_and(|r| r.contains_point(p)))
}

/// `BasicListUI.getPreferredSize()`
pub fn preferred_size(c: Component) -> Dimension {
    let ins = c.insets();
    let n = c.list_len();
    if n == 0 {
        return Dimension::new(ins.width(), ins.height());
    }
    let l = layout_state(c);
    if c.prop_int("layoutOrientation") != LAYOUT_VERTICAL {
        return Dimension::new(l.cell_width * l.columns as i32 + ins.width(), l.preferred_height);
    }
    let h: i32 = if l.cell_height >= 0 { l.cell_height * n as i32 } else { l.heights.iter().sum() };
    Dimension::new(l.cell_width + ins.width(), h + ins.height())
}

pub fn baseline(c: Component) -> i32 {
    let r = renderer::new_default_renderer();
    renderer::attach(r, c);
    r.set_text("a");
    r.set_font(c.font());
    r.set_border(ui_manager::get_border("List.cellNoFocusBorder"));
    let mut h = c.prop_int("fixedCellHeight");
    if h == -1 {
        h = r.preferred_size().height;
    }
    let b = r.baseline(i16::MAX as i32, h) + c.insets().top;
    r.dispose();
    b
}

/// `Scrollable` implementation of lists.
pub struct ListScrollable;

impl Scrollable for ListScrollable {
    fn preferred_viewport_size(&self, c: Component) -> Dimension {
        if c.prop_int("layoutOrientation") != LAYOUT_VERTICAL {
            return c.preferred_size();
        }
        let ins = c.insets();
        let rows = c.prop_int("visibleRowCount");
        let (fw, fh) = (c.prop_int("fixedCellWidth"), c.prop_int("fixedCellHeight"));
        if fw > 0 && fh > 0 {
            Dimension::new(fw + ins.width(), rows * fh + ins.height())
        } else if let Some(r) = cell_bounds(c, 0) {
            Dimension::new(c.preferred_size().width, rows * r.height + ins.height())
        } else {
            Dimension::new(if fw > 0 { fw } else { 256 }, if fh > 0 { fh } else { 16 } * rows)
        }
    }
    fn unit_increment(&self, c: Component, visible: Rectangle, orientation: i32, direction: i32) -> i32 {
        let v = orientation == VERTICAL;
        if !v && c.prop_int("layoutOrientation") == LAYOUT_VERTICAL {
            return c.font().map(|f| f.size()).unwrap_or(1);
        }
        let Some(i) = location_to_index(c, visible.location()) else { return 0 };
        let Some(r) = cell_bounds(c, i) else { return 0 };
        let (rp, rs, vp) = if v { (r.y, r.height, visible.y) } else { (r.x, r.width, visible.x) };
        if direction > 0 {
            rs - (vp - rp)
        } else if rp == vp {
            let p = if v { Point::new(r.x, r.y - 1) } else { Point::new(r.x - 1, r.y) };
            match location_to_index(c, p).and_then(|i| cell_bounds(c, i)) {
                Some(q) if v && q.y < r.y => q.height,
                Some(q) if !v && q.x < r.x => q.width,
                _ => 0,
            }
        } else {
            vp - rp
        }
    }
    fn block_increment(&self, c: Component, visible: Rectangle, orientation: i32, direction: i32) -> i32 {
        if orientation != VERTICAL {
            return visible.width;
        }
        let n = c.list_len();
        let at = |x: i32, y: i32| location_to_index(c, Point::new(x, y)).and_then(|i| cell_bounds(c, i).map(|r| (i, r)));
        let mut inc = visible.height;
        if direction > 0 {
            if let Some((last, r)) = at(visible.x, visible.bottom() - 1) {
                inc = r.y - visible.y;
                if inc == 0 && last + 1 < n {
                    inc = r.height;
                }
            }
        } else if let (Some((mut i, mut nr)), Some((_, fr))) = (at(visible.x, visible.y - visible.height), at(visible.x, visible.y)) {
            while nr.y + visible.height < fr.y + fr.height && nr.y < fr.y {
                i += 1;
                match cell_bounds(c, i) {
                    Some(r) => nr = r,
                    None => break,
                }
            }
            inc = visible.y - nr.y;
            if inc <= 0 && nr.y > 0 && i > 0 {
                if let Some(r) = cell_bounds(c, i - 1) {
                    inc = visible.y - r.y;
                }
            }
        }
        inc
    }
    fn tracks_width(&self, c: Component, viewport: Dimension) -> bool {
        c.prop_int("layoutOrientation") == LAYOUT_HORIZONTAL_WRAP && c.prop_int("visibleRowCount") <= 0 || viewport.width > c.preferred_size().width
    }
    fn tracks_height(&self, c: Component, viewport: Dimension) -> bool {
        c.prop_int("layoutOrientation") == LAYOUT_VERTICAL_WRAP && c.prop_int("visibleRowCount") <= 0 || viewport.height > c.preferred_size().height
    }
}

/// Selects an index as if by keyboard or mouse.
fn select(c: Component, i: usize, extend: bool, change_lead: bool) {
    let s = c.list_selection();
    if extend {
        s.set_lead(i);
    } else if change_lead && s.mode() == SelectionMode::MultipleInterval {
        s.move_lead(i);
    } else {
        s.set_interval(i, i);
    }
    c.ensure_index_is_visible(i);
}

/// Performs an action of `List.focusInputMap`.
pub fn perform_action(c: Component, action: &str) -> bool {
    let n = c.list_len();
    let s = c.list_selection();
    match action {
        "selectAll" => {
            if n > 0 {
                let (a, l) = (s.anchor(), s.lead());
                if s.mode() == SelectionMode::Single {
                    s.set_interval(l.unwrap_or(0), l.unwrap_or(0));
                } else {
                    s.set_interval(0, n - 1);
                    if let (Some(a), Some(l)) = (a, l) {
                        s.set_anchor(a);
                        s.move_lead(l);
                    }
                }
            }
            return true;
        }
        "clearSelection" => {
            s.clear();
            return true;
        }
        "copy" => {
            if let Some(t) = selected_text(c) {
                super::clipboard::set_text(&t);
            }
            return true;
        }
        "cut" | "paste" => return true,
        "addToSelection" | "toggleAndAnchor" | "extendTo" | "moveSelectionTo" => {
            if let Some(l) = s.lead().filter(|l| *l < n) {
                match action {
                    "addToSelection" => {
                        if !s.is_selected(l) {
                            s.add_interval(l, l);
                        }
                    }
                    "toggleAndAnchor" => s.toggle(l),
                    "extendTo" => s.set_interval(s.anchor().unwrap_or(l), l),
                    _ => s.set_interval(l, l),
                }
            }
            return true;
        }
        _ => {}
    }
    let (base, extend, lead) = match action {
        a if a.ends_with("ExtendSelection") => (a.trim_end_matches("ExtendSelection"), true, false),
        a if a.ends_with("ChangeLead") => (a.trim_end_matches("ChangeLead"), false, true),
        a => (a, false, false),
    };
    if n == 0 {
        return matches!(base, "selectPreviousRow" | "selectNextRow" | "selectPreviousColumn" | "selectNextColumn" | "selectFirstRow" | "selectLastRow" | "scrollUp" | "scrollDown");
    }
    let o = c.prop_int("layoutOrientation");
    let l = layout_state(c);
    let cur = s.lead().filter(|l| *l < n);
    // BasicListUI.Actions.getNextIndex()
    let step = |amount: i32| -> usize {
        match cur {
            None => {
                if amount > 0 {
                    0
                } else {
                    n - 1
                }
            }
            Some(i) => {
                let j = i as i32 + amount;
                if j < 0 || j >= n as i32 {
                    i
                } else {
                    j as usize
                }
            }
        }
    };
    let row_step = if o == LAYOUT_HORIZONTAL_WRAP { l.columns as i32 } else { 1 };
    let next = match base {
        "selectPreviousRow" => step(-row_step),
        "selectNextRow" => step(row_step),
        "selectPreviousColumn" | "selectNextColumn" => {
            let d = if base == "selectNextColumn" { 1 } else { -1 };
            match (o, cur) {
                (LAYOUT_VERTICAL_WRAP, _) => step(d * l.rows_per_column as i32),
                (LAYOUT_HORIZONTAL_WRAP, Some(i)) => {
                    // stay in same row
                    let next = step(d);
                    if next / l.columns.max(1) == i / l.columns.max(1) { next } else { i }
                }
                (LAYOUT_HORIZONTAL_WRAP, None) => step(d),
                _ => return false,
            }
        }
        "selectFirstRow" => 0,
        "selectLastRow" => n - 1,
        "scrollUp" | "scrollDown" => {
            // BasicListUI.Actions.getNextPageIndex()
            let vis = scroll::visible_rect(c);
            let x = if c.is_left_to_right() { vis.x } else { vis.right() - 1 };
            let Some(lead) = cur else { return true };
            let lr = cell_bounds(c, lead).unwrap_or_default();
            let y = if base == "scrollUp" {
                let first = location_to_index(c, Point::new(x, vis.y)).unwrap_or(0);
                let first = cell_bounds(c, first).map_or(0, |r| r.y);
                if lr.y > first {
                    first
                } else {
                    (lr.bottom() - vis.height).max(0)
                }
            } else {
                let last = cell_bounds(c, location_to_index(c, Point::new(x, vis.bottom() - 1)).unwrap_or(n - 1)).unwrap_or_default();
                let last_full = if last.bottom() > vis.bottom() { last.y - 1 } else { last.bottom() - 1 };
                if lr.bottom() - 1 < last_full {
                    last_full
                } else {
                    lr.y + vis.height - 1
                }
            };
            location_to_index(c, Point::new(lr.x, y)).unwrap_or(lead)
        }
        _ => return false,
    };
    select(c, next, extend, lead);
    true
}

/// Time after which type-ahead starts a new prefix.
const TYPE_AHEAD_MILLIS: u128 = 1000;

/// Next item with a text prefix, searching from `start` (`JList.getNextMatch()`).
pub fn next_match(texts: &[String], prefix: &str, start: usize) -> Option<usize> {
    let n = texts.len();
    let p = prefix.to_uppercase();
    (0..n).map(|i| (start + i) % n).find(|i| texts[*i].to_uppercase().starts_with(&p))
}

/// Type-ahead state shared by lists and trees; returns prefix and start index.
pub(crate) fn type_ahead(state: &RefCell<(String, Option<Instant>)>, ch: char, lead: Option<usize>) -> (String, usize) {
    let mut st = state.borrow_mut();
    let now = Instant::now();
    let start = lead.map(|l| l + 1).unwrap_or(0);
    let recent = st.1.is_some_and(|t| now.duration_since(t).as_millis() < TYPE_AHEAD_MILLIS);
    st.1 = Some(now);
    if recent {
        let mut chars = st.0.chars();
        if chars.next() == Some(ch) && chars.next().is_none() {
            // subsequent same key presses move the keyboard focus to the next object that starts with the same letter
            return (st.0.clone(), start);
        }
        st.0.push(ch);
        return (st.0.clone(), lead.unwrap_or(0));
    }
    st.0 = ch.to_string();
    (st.0.clone(), start)
}

/// `BasicListUI.Handler`
pub fn handle_event(c: Component, e: &Event) -> bool {
    if !c.is_enabled() {
        return false;
    }
    match e {
        Event::Mouse(m) if m.is_left() => match m.kind {
            MouseEventKind::Pressed => {
                if !c.has_focus() {
                    c.request_focus();
                }
                let file_list = c.client_property_bool("List.isFileList", false);
                let row = if file_list { index_at(c, m.point()) } else { location_to_index(c, m.point()) };
                let menu = if crate::util::system_info::is_macos() { m.is_meta_down() } else { m.is_control_down() };
                if row.is_some() || file_list {
                    c.list_selection().adjust(row, menu, m.is_shift_down());
                }
                true
            }
            MouseEventKind::Dragged => {
                if !m.is_shift_down() && !m.is_control_down() && !c.prop_bool("dragEnabled") {
                    if let Some(i) = location_to_index(c, m.point()) {
                        c.ensure_index_is_visible(i);
                        c.list_selection().set_interval(i, i);
                    }
                }
                true
            }
            MouseEventKind::Clicked if m.click_count == 2 => {
                if index_at(c, m.point()).is_some() {
                    c.fire(ListenerKind::Action);
                }
                true
            }
            _ => false,
        },
        Event::Key(k) => {
            let a = if c.is_left_to_right() { None } else { input_maps::lookup_action("List.focusInputMap.RightToLeft", &k.key_stroke()) };
            if let Some(a) = a.or_else(|| input_maps::lookup_action("List.focusInputMap", &k.key_stroke())) {
                if perform_action(c, &a) {
                    return true;
                }
            }
            if let (KeyEventKind::Typed, Some(ch)) = (k.kind, k.ch) {
                use crate::ui::event::modifiers::*;
                if !ch.is_control() && k.modifiers & (CTRL | META | ALT) == 0 && !(ch == ' ' && model(c).typed.borrow().1.is_none()) {
                    let m = model(c);
                    let texts: Vec<String> = m.items.borrow().iter().map(value_text).collect();
                    if texts.is_empty() {
                        return false;
                    }
                    let (prefix, start) = type_ahead(&m.typed, ch, m.selection.lead());
                    if let Some(i) = next_match(&texts, &prefix, start) {
                        select(c, i, false, false);
                    }
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

/// Rectangle for painting the drop line (`BasicListUI.getDropLineRect()`).
pub fn drop_line_rect(c: Component, d: DropLocation) -> Rectangle {
    const T: i32 = 2;
    let n = c.list_len();
    let ins = c.insets();
    if n == 0 {
        return Rectangle::new(ins.left, ins.top, c.width() - ins.width(), T);
    }
    let o = c.prop_int("layoutOrientation");
    let mut i = d.index;
    let mut dec = false;
    if o == LAYOUT_HORIZONTAL_WRAP {
        if i == n {
            i -= 1;
            dec = true;
        } else if i > 0 {
            let (a, b) = (cell_bounds(c, i).unwrap_or_default(), cell_bounds(c, i - 1).unwrap_or_default());
            if a.y != b.y {
                // new row: show at start of the row
                dec = false;
            }
        }
        let mut r = cell_bounds(c, i).unwrap_or_default();
        let ltr = c.is_left_to_right();
        if dec == ltr {
            r.x += r.width;
        }
        r.x = if r.x >= c.width() { c.width() - T } else { (r.x - if r.x > 0 { T } else { 0 }).max(0) };
        r.width = T;
        return r;
    }
    if i == n {
        i -= 1;
        dec = true;
    }
    let mut r = cell_bounds(c, i).unwrap_or_default();
    if dec {
        r.y += r.height;
    }
    r.y = if r.y >= c.height() { c.height() - T } else { (r.y - if r.y > 0 { T } else { 0 }).max(0) };
    r.height = T;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_ahead_matches() {
        let t: Vec<String> = ["Apple", "avocado", "Banana", "blueberry"].iter().map(|s| s.to_string()).collect();
        assert_eq!(next_match(&t, "a", 1), Some(1));
        assert_eq!(next_match(&t, "a", 2), Some(0));
        assert_eq!(next_match(&t, "bl", 0), Some(3));
        assert_eq!(next_match(&t, "x", 0), None);
        let st = RefCell::default();
        assert_eq!(type_ahead(&st, 'b', Some(2)), ("b".into(), 3));
        assert_eq!(type_ahead(&st, 'b', Some(3)), ("b".into(), 4));
        assert_eq!(type_ahead(&st, 'a', Some(2)), ("ba".into(), 2));
    }
}
