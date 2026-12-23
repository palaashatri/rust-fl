//! Tables (port of `FlatTableUI`).

use std::any::Any;

use crate::defaults::value::Value;
use crate::graphics::{Graphics2D, Shape};
use crate::laf::client_properties::COMPONENT_FOCUS_OWNER;
use crate::swing::table::{self, *};
use crate::swing::{renderer, table_header};
use crate::ui::component::{Component, Kind};
use crate::ui::event::Event;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::FlatTableUIStyle;
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::{install_colors_and_font, install_opaque, with_ui, ComponentUI};
use crate::ui_manager;
use crate::util::geom::{Dimension, Rectangle};
use crate::util::ui_scale::{scale, scale_f, scale_insets};

/// Delegate for tables.
pub struct FlatTableUI {
    pub s: FlatTableUIStyle,
}

fn is_file_list(t: Component) -> bool {
    t.client_property_bool("Table.isFileList", false)
}

/// Additional device pixel needed to fill the gap between cells at fractional scale factors.
fn extra_pixel(g: &Graphics2D) -> f32 {
    let s = g.scale_factor();
    if s == s.trunc() {
        0.0
    } else {
        1.0 - (1.0 / s) * s.trunc()
    }
}

impl FlatTableUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatTableUI {
        FlatTableUI { s: FlatTableUIStyle::new() }
    }

    fn use_rounded_selection(&self, t: Component) -> bool {
        (self.s.selection_arc.get() > 0 || self.s.selection_insets.get().is_some_and(|i| !fuu::is_insets_empty(i))) && !is_file_list(t)
    }

    /// Hide last vertical line if table is in a scroll pane and fills the viewport.
    fn hide_last_vertical_line(&self, t: Component) -> bool {
        if self.s.show_trailing_vertical_line.get() {
            return false;
        }
        // do not hide if table is not a child of a scroll pane
        let Some(viewport) = t.parent() else { return false };
        let Some(sp) = viewport.parent().filter(|p| p.kind() == Kind::ScrollPane) else { return false };
        // do not hide if table is smaller than viewport
        if t.x() + t.width() < viewport.width() {
            return false;
        }
        // in left-to-right: do not hide for row header; in right-to-left: hide for row header only (if there is one)
        let row_header = sp.scroll_part("ROW_HEADER");
        if sp.is_left_to_right() {
            row_header != Some(viewport)
        } else {
            row_header == Some(viewport) || row_header.is_none()
        }
    }

    fn paint_grid(&self, g: &mut Graphics2D, t: Component, rows: (usize, usize), cols: (usize, usize)) {
        let Some(color) = t.prop("gridColor").as_color() else { return };
        g.set_color(color);
        let damaged = cell_rect(t, rows.0, cols.0, true).union(&cell_rect(t, rows.1, cols.1, true));
        let s = g.scale_factor();
        let thickness = (1.0 / s) * s.trunc().max(1.0);
        let offset = (1.0 - thickness) + 0.05;
        let mut line = |x: i32, y: i32, w: i32, h: i32, horizontal: bool| {
            if thickness == 1.0 {
                g.fill_rect(x, y, w, h);
            } else if horizontal {
                g.fill(&Shape::rect(x as f32, y as f32 + offset, w as f32, thickness));
            } else {
                g.fill(&Shape::rect(x as f32 + offset, y as f32, thickness, h as f32));
            }
        };
        if t.prop_bool("showHorizontalLines") {
            let mut y = damaged.y;
            for r in rows.0..=rows.1 {
                y += t.row_height(r);
                line(damaged.x, y - 1, damaged.width, 1, true);
            }
        }
        if t.prop_bool("showVerticalLines") {
            let hide_last = self.hide_last_vertical_line(t);
            let table_width = t.width();
            for c in cols.0..=cols.1 {
                let x = cell_rect(t, rows.0, c, true).right() - 1;
                if !(hide_last && x == table_width - 1) {
                    line(x, 0, 1, damaged.bottom(), false);
                }
            }
        }
    }

    /// Paints background for alternate rows. `cell` is `None` for rows outside of the table.
    fn paint_alternate_row_background(&self, g: &mut Graphics2D, t: Component, column: Option<usize>, r: Rectangle, flags: i32) {
        let mut insets = self.s.selection_insets.get();
        let arc = scale_f(self.s.selection_arc.get() as f32 / 2.0);
        let (mut left, mut right) = (arc, arc);
        if let Some(c) = column {
            // selection arcs and insets only at outer edges of the row
            let ltr = t.is_left_to_right();
            if c > 0 {
                if let Some(i) = insets.as_mut() {
                    i.left = 0;
                }
                *if ltr { &mut left } else { &mut right } = 0.0;
            }
            if c + 1 < t.column_count() {
                if let Some(i) = insets.as_mut() {
                    i.right = 0;
                }
                *if ltr { &mut right } else { &mut left } = 0.0;
            }
        }
        // insets are scaled twice in Java
        let insets = insets.map(|i| scale_insets(scale_insets(i)));
        fuu::paint_selection(g, r.x, r.y, r.width, r.height, insets, left, right, left, right, flags);
    }

    fn paint_cell_selection(&self, g: &mut Graphics2D, t: Component, row: usize, column: usize, r: Rectangle, flags: i32) {
        let (rows, cols) = (t.prop_bool("rowSelectionAllowed"), t.prop_bool("columnSelectionAllowed"));
        let row_only = rows && !cols;
        let col_only = cols && !rows;
        let cell_only = rows && cols;

        // get selection state of surrounding cells
        let mut left_selected = column > 0 && (row_only || t.is_cell_selected(row, column - 1));
        let top_selected = row > 0 && (col_only || t.is_cell_selected(row - 1, column));
        let mut right_selected = column + 1 < t.column_count() && (row_only || t.is_cell_selected(row, column + 1));
        let bottom_selected = row + 1 < t.row_count() && (col_only || t.is_cell_selected(row + 1, column));
        if !t.is_left_to_right() {
            std::mem::swap(&mut left_selected, &mut right_selected);
        }

        // insets
        let mut insets = self.s.selection_insets.get();
        if let Some(i) = insets.as_mut() {
            // selection insets are only used at outer edges
            if row_only && left_selected {
                i.left = 0;
            }
            if row_only && right_selected {
                i.right = 0;
            }
            if col_only && top_selected {
                i.top = 0;
            }
            if col_only && bottom_selected {
                i.bottom = 0;
            }
        }

        // arcs
        let arc = scale_f(self.s.selection_arc.get() as f32 / 2.0);
        let (mut tl, mut tr, mut bl, mut br) = (arc, arc, arc, arc);
        if self.s.selection_arc.get() > 0 {
            // note that intercellSpacing is not considered as a gap because grid lines are usually painted there
            let row_gap = (row_only || cell_only) && insets.is_some_and(|i| i.top != 0 || i.bottom != 0);
            let col_gap = (col_only || cell_only) && insets.is_some_and(|i| i.left != 0 || i.right != 0);
            if left_selected && !col_gap {
                tl = 0.0;
                bl = 0.0;
            }
            if right_selected && !col_gap {
                tr = 0.0;
                br = 0.0;
            }
            if top_selected && !row_gap {
                tl = 0.0;
                tr = 0.0;
            }
            if bottom_selected && !row_gap {
                bl = 0.0;
                br = 0.0;
            }
        }
        // insets are scaled twice in Java
        let insets = insets.map(|i| scale_insets(scale_insets(i)));
        fuu::paint_selection(g, r.x, r.y, r.width, r.height, insets, tl, tr, bl, br, flags);
    }

    fn paint_cell(&self, g: &mut Graphics2D, t: Component, row: usize, column: usize, r: Rectangle) {
        if t.editing_cell() == Some((row, column)) {
            if let Some(e) = t.table_editor_component() {
                if e.bounds() != r {
                    e.set_bounds(r);
                    e.validate();
                }
            }
            return;
        }
        let rc = prepare_renderer(t, row, column);
        let sp = spacing(t);
        let extra = extra_pixel(g);
        let (ew, eh) = (if sp.width > 0 { extra } else { 0.0 }, if sp.height > 0 { extra } else { 0.0 });
        if let Some(bg) = rc.background().filter(|_| rc.is_opaque() && renderer::is_default_renderer(rc)) {
            g.set_color(bg);
            let rounded = self.use_rounded_selection(t);
            // fill gap between cells at fractional scale factors
            let flags = if ew > 0.0 { fuu::FLAG_EXTRA_HPIXEL } else { 0 } | if eh > 0.0 { fuu::FLAG_EXTRA_VPIXEL } else { 0 };
            if rounded && Some(bg) == renderer::selection_colors(t).0 {
                self.paint_cell_selection(g, t, row, column, r, flags);
                rc.set_opaque(false);
            } else if rounded && ui_manager::get_color("Table.alternateRowColor") == Some(bg) {
                self.paint_alternate_row_background(g, t, Some(column), r, flags);
                rc.set_opaque(false);
            } else if extra > 0.0 {
                g.fill(&Shape::rect(r.x as f32, r.y as f32, r.width as f32 + ew, r.height as f32 + eh));
                rc.set_opaque(false);
            }
        }
        renderer::paint_renderer(g, rc, t, r);
    }

    fn paint_dragged_area(&self, g: &mut Graphics2D, t: Component, rows: (usize, usize), column: usize, distance: i32) {
        let mut vacated = cell_rect(t, rows.0, column, true).union(&cell_rect(t, rows.1, column, true));
        // paint a gray well in place of the moving column
        if let Some(c) = t.parent().and_then(|p| p.background()) {
            g.set_color(c);
            g.fill_rect(vacated.x, vacated.y, vacated.width, vacated.height);
        }
        // move to the where the cell has been moved
        vacated.x += distance;
        if let Some(c) = t.background() {
            g.set_color(c);
            g.fill_rect(vacated.x, vacated.y, vacated.width, vacated.height);
        }
        let grid = t.prop("gridColor").as_color();
        let s = g.scale_factor();
        let thickness = (1.0 / s) * s.trunc().max(1.0);
        if let Some(c) = grid.filter(|_| t.prop_bool("showVerticalLines")) {
            g.set_color(c);
            for x in [vacated.x - 1, vacated.right() - 1] {
                g.fill(&Shape::rect(x as f32, vacated.y as f32, thickness, vacated.height as f32));
            }
        }
        for row in rows.0..=rows.1 {
            let mut r = cell_rect(t, row, column, false);
            r.x += distance;
            self.paint_cell(g, t, row, column, r);
            if let Some(c) = grid.filter(|_| t.prop_bool("showHorizontalLines")) {
                g.set_color(c);
                let r = cell_rect(t, row, column, true);
                g.fill(&Shape::rect((r.x + distance) as f32, (r.bottom() - 1) as f32, r.width as f32, thickness));
            }
        }
    }
}

/// Paints the cell selection of a table (for custom cell renderers).
pub fn paint_cell_selection(t: Component, g: &mut Graphics2D, row: usize, column: usize, r: Rectangle) {
    with_ui::<FlatTableUI, _>(t, |ui| ui.paint_cell_selection(g, t, row, column, r, 0));
}

impl ComponentUI for FlatTableUI {
    fn install_ui(&self, t: Component) {
        install_colors_and_font(t, "Table.");
        install_opaque(t, true);
        t.install_prop("gridColor", ui_manager::get("Table.gridColor"));
        let row_height = fuu::ui_int("Table.rowHeight", 16);
        if row_height > 0 {
            t.install_prop("rowHeight", scale(row_height));
        }
        t.install_prop("showHorizontalLines", ui_manager::get_bool("Table.showHorizontalLines"));
        t.install_prop("showVerticalLines", ui_manager::get_bool("Table.showVerticalLines"));
        if let Some(d) = ui_manager::get_dimension("Table.intercellSpacing") {
            t.install_prop("intercellSpacing", Value::Dimension(d));
        }
    }
    fn uninstall_ui(&self, t: Component) {
        table::reset_renderers(t);
    }
    fn paint(&self, g: &mut Graphics2D, t: Component) {
        let (rows, cols) = (t.row_count(), t.column_count());
        let clip = g.clip_bounds().unwrap_or(t.local_bounds());
        if rows > 0 && cols > 0 && t.local_bounds().intersects(&clip) {
            let r_min = row_at(t, clip.y.max(0)).unwrap_or(0);
            let r_max = row_at(t, clip.bottom() - 1).unwrap_or(rows - 1);
            let visible: Vec<usize> = (0..cols)
                .filter(|c| {
                    let r = cell_rect(t, 0, *c, true);
                    r.x < clip.right() && r.right() > clip.x
                })
                .collect();
            let (c_min, c_max) = (visible.first().copied().unwrap_or(0), visible.last().copied().unwrap_or(cols - 1));
            self.paint_grid(g, t, (r_min, r_max), (c_min, c_max));
            let header = t.table_header();
            let dragged = header.and_then(table_header::dragged_index);
            for row in r_min..=r_max {
                for c in visible.iter().copied().filter(|c| Some(*c) != dragged) {
                    self.paint_cell(g, t, row, c, cell_rect(t, row, c, false));
                }
            }
            if let (Some(h), Some(c)) = (header, dragged) {
                self.paint_dragged_area(g, t, (r_min, r_max), c, table_header::dragged_distance(h));
            }
        }
        // drop lines
        if let Some(d) = drop_location(t) {
            let (color, short) = (ui_manager::get_color("Table.dropLineColor"), ui_manager::get_color("Table.dropLineShortColor"));
            if color.is_none() && short.is_none() {
                return;
            }
            let (h, v) = drop_line_rects(t, d);
            for (r, horizontal) in h.map(|r| (r, true)).into_iter().chain(v.map(|r| (r, false))) {
                if let Some(c) = color {
                    g.set_color(c);
                    g.fill_rect(r.x, r.y, r.width, r.height);
                }
                if let Some(c) = short {
                    let last = if horizontal { d.column < cols } else { d.row < rows };
                    if last {
                        g.set_color(c);
                        let b = cell_rect(t, d.row.min(rows.saturating_sub(1)), d.column.min(cols.saturating_sub(1)), true);
                        if horizontal {
                            g.fill_rect(b.x, r.y, b.width, r.height);
                        } else {
                            g.fill_rect(r.x, b.y, r.width, b.height);
                        }
                    }
                }
            }
        }
    }
    fn paint_viewport(&self, g: &mut Graphics2D, t: Component, vp: Component) {
        let (vw, vh) = (vp.width(), vp.height());
        // fill background with table background
        if vp.is_opaque() {
            if let Some(c) = t.background() {
                g.set_color(c);
                g.fill_rect(0, 0, vw, vh);
            }
        }
        // paint alternating empty rows
        if !ui_manager::get_bool("Table.paintOutsideAlternateRows") {
            return;
        }
        let Some(c) = ui_manager::get_color("Table.alternateRowColor") else { return };
        let (w, h, rh) = (t.width(), t.height(), t.prop_int("rowHeight"));
        if h >= vh || rh <= 0 {
            return;
        }
        g.set_color(c);
        let x = if vp.is_left_to_right() { 0 } else { vw - w };
        let mut row = t.row_count();
        let mut y = h;
        while y < vh {
            if !row.is_multiple_of(2) {
                let r = Rectangle::new(x, y, w, rh);
                if is_file_list(t) {
                    g.fill_rect(r.x, r.y, r.width, r.height);
                } else {
                    self.paint_alternate_row_background(g, t, None, r, 0);
                }
            }
            row += 1;
            y += rh;
        }
    }
    fn preferred_size(&self, t: Component) -> Option<Dimension> {
        Some(table::preferred_size(t))
    }
    fn minimum_size(&self, t: Component) -> Option<Dimension> {
        Some(table::minimum_size(t))
    }
    fn maximum_size(&self, t: Component) -> Option<Dimension> {
        Some(Dimension::new(i32::MAX, table::preferred_size(t).height))
    }
    fn baseline(&self, t: Component, _w: i32, _h: i32) -> i32 {
        table::baseline(t)
    }
    fn layout(&self, t: Component) -> bool {
        table::layout(t);
        true
    }
    fn property_change(&self, t: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            "font" | "rowHeight" | "autoResizeMode" | "fillsViewportHeight" => t.revalidate(),
            "enabled" | "componentOrientation" => {
                if let Some(h) = t.table_header() {
                    h.repaint();
                }
            }
            COMPONENT_FOCUS_OWNER => t.repaint(),
            _ => {}
        }
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        table::perform_action(c, action)
    }
    fn handle_event(&self, t: Component, e: &Event) -> bool {
        table::handle_event(t, e)
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("Table".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, t: Component, key: &str, value: &Value) -> StyleResult {
        match (key, value) {
            ("rowHeight", Value::Int(i)) => styling::apply_to_fields_or_component(&[&self.s], t, key, &Value::Int(scale(*i))),
            _ => styling::apply_to_fields_or_component(&[&self.s], t, key, value),
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
