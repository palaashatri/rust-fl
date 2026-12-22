//! Trees (port of `FlatTreeUI`).

use std::any::Any;

use crate::defaults::value::Value;
use crate::graphics::{Graphics2D, Shape};
use crate::icons::with_tree_icon_color;
use crate::laf::client_properties::*;
use crate::swing::renderer;
use crate::swing::tree::{self, *};
use crate::ui::component::Component;
use crate::ui::event::Event;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::FlatTreeUIStyle;
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::{install_border, install_colors_and_font, install_opaque, with_ui, ComponentUI};
use crate::ui_manager;
use crate::util::color::Color;
use crate::util::geom::{Dimension, Rectangle};
use crate::util::ui_scale::{scale, scale_f, scale_insets};

/// Delegate for trees.
pub struct FlatTreeUI {
    pub s: FlatTreeUIStyle,
}

fn client_bool(c: Component, key: &str, default: bool) -> bool {
    fuu::client_property_boolean_strict(c, key).unwrap_or(default)
}

/// Whether the selection of a tree is painted over the whole width.
pub fn is_wide_selection(c: Component) -> bool {
    with_ui::<FlatTreeUI, _>(c, |ui| ui.is_wide_selection(c)).unwrap_or(false)
}

impl FlatTreeUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatTreeUI {
        FlatTreeUI { s: FlatTreeUIStyle::new() }
    }
    fn is_wide_selection(&self, c: Component) -> bool {
        client_bool(c, TREE_WIDE_SELECTION, self.s.wide_selection.get())
    }
    fn is_wide_cell_renderer(&self, c: Component) -> bool {
        client_bool(c, TREE_WIDE_CELL_RENDERER, self.s.wide_cell_renderer.get())
    }
    fn is_paint_selection(&self, c: Component) -> bool {
        client_bool(c, TREE_PAINT_SELECTION, self.s.paint_selection.get())
    }
    fn use_united_rounded_selection(&self) -> bool {
        self.s.selection_arc.get() > 0 && self.s.selection_insets.get().is_none_or(|i| i.top == 0 && i.bottom == 0)
    }
    fn insets(&self) -> Option<crate::util::geom::Insets> {
        self.s.selection_insets.get().map(scale_insets)
    }

    /// Paints a row and returns the color used for icons if a wide selection is painted.
    fn paint_row(&self, g: &mut Graphics2D, c: Component, row: usize, r: &Row, mut b: Rectangle) -> Option<Color> {
        let editing = editing_node(c) == Some(r.node);
        let selected = c.is_node_selected(r.node);
        let drop_row = drop_location(c).is_some_and(|d| d.index.is_none() && d.node == r.node);

        // paint alternating row background
        if let Some(col) = self.s.alternate_row_color.color().filter(|_| !row.is_multiple_of(2)) {
            g.set_color(col);
            let arc = scale_f(self.s.selection_arc.get() as f32 / 2.0);
            fuu::paint_selection(g, 0, b.y, c.width(), b.height, self.insets(), arc, arc, arc, arc, 0);
        }

        // update bounds for wide cell renderer
        let wide = self.is_wide_selection(c);
        if wide && self.is_wide_cell_renderer(c) {
            let i = c.insets();
            if c.is_left_to_right() {
                b.width = c.width() - b.x - i.right;
            } else {
                b.width = b.right() - i.left;
                b.x = i.left;
            }
        }

        // do not paint row if editing
        if editing {
            // paint wide selection
            // (do this only if the row is selected, but not if editing on tree without selection)
            if selected && wide {
                if let Some(col) = self.s.selection_inactive_background.color() {
                    g.set_color(col);
                    self.paint_wide_selection(g, c, b, row, false);
                }
            }
            return None;
        }

        let focused = fuu::is_permanent_focus_owner(c);
        let cell_focused = focused && c.lead_row() == Some(row);
        // colors depend on whether tree is focused
        let (sel_bg, sel_fg) = renderer::selection_colors_for(c, focused);
        let rc = cell_renderer(c, row, cell_focused);
        let mut border = self.s.selection_border_color.color();
        if selected && focused && (!self.s.show_cell_focus_indicator.get() || c.selected_nodes().len() <= 1) {
            // do not paint cell focus indicator
            border = None;
        }

        let mut icon_color = None;
        if self.is_paint_selection(c) {
            if selected {
                if let Some(col) = rc.client_property(tree::BACKGROUND_SELECTION_COLOR).as_color().or(sel_bg) {
                    g.set_color(col);
                    self.paint_row_selection(g, c, rc, b, row, false);
                }
                if wide {
                    icon_color = sel_fg;
                }
            }
        }
        if !(selected && self.is_paint_selection(c)) {
            if let Some(col) = rc.client_property(tree::BACKGROUND_NON_SELECTION_COLOR).as_color() {
                let image_offset = label_start(rc);
                g.set_color(col);
                g.fill_rect(b.x + if rc.is_left_to_right() { image_offset } else { 0 }, b.y, b.width - image_offset, b.height);
            }
        }
        if self.is_paint_selection(c) {
            if drop_row {
                if let Some(col) = ui_manager::get_color("Tree.dropCellBackground") {
                    g.set_color(col);
                    self.paint_row_selection(g, c, rc, b, row, true);
                }
            }
        }

        // focus indicator (DefaultTreeCellRenderer.paintFocus())
        if let Some(col) = border.filter(|_| cell_focused && renderer::is_default_renderer(rc)) {
            let start = if ui_manager::get_bool("Tree.drawsFocusBorderAroundIcon") { 0 } else { label_start(rc) };
            let x = if c.is_left_to_right() { b.x + start } else { b.x };
            g.set_color(col);
            g.draw_rect(x, b.y, b.width - start - 1, b.height - 1);
        }
        with_tree_icon_color(icon_color, || renderer::paint_renderer(g, rc, c, b));
        icon_color
    }

    fn paint_row_selection(&self, g: &mut Graphics2D, c: Component, rc: Component, b: Rectangle, row: usize, drop: bool) {
        if self.is_wide_selection(c) {
            // wide selection
            self.paint_wide_selection(g, c, b, row, drop);
        } else {
            // non-wide selection
            self.paint_cell_background(g, c, rc, b, row, drop);
        }
    }

    fn paint_wide_selection(&self, g: &mut Graphics2D, c: Component, b: Rectangle, row: usize, drop: bool) {
        let arc = scale_f(self.s.selection_arc.get() as f32 / 2.0);
        let (mut top, mut bottom) = (arc, arc);
        if self.use_united_rounded_selection() && !drop {
            if row > 0 && c.is_row_selected(row - 1) {
                top = 0.0;
            }
            if c.is_row_selected(row + 1) {
                bottom = 0.0;
            }
        }
        fuu::paint_selection(g, 0, b.y, c.width(), b.height, self.insets(), top, top, bottom, bottom, 0);
    }

    fn paint_cell_background(&self, g: &mut Graphics2D, c: Component, rc: Component, b: Rectangle, row: usize, drop: bool) {
        let image_offset = label_start(rc);
        let x_offset = if rc.is_left_to_right() { image_offset } else { 0 };
        let arc = scale_f(self.s.selection_arc.get() as f32 / 2.0);
        let (mut tl, mut tr, mut bl, mut br) = (arc, arc, arc, arc);
        if self.use_united_rounded_selection() && !drop {
            if let Some(r) = row.checked_sub(1).filter(|r| c.is_row_selected(*r)).and_then(|r| row_bounds(c, r)) {
                tl = tl.min((r.x - b.x) as f32);
                tr = tr.min((b.right() - r.right()) as f32);
            }
            if let Some(r) = row_bounds(c, row + 1).filter(|_| c.is_row_selected(row + 1)) {
                bl = bl.min((r.x - b.x) as f32);
                br = br.min((b.right() - r.right()) as f32);
            }
        }
        fuu::paint_selection(g, b.x + x_offset, b.y, b.width - image_offset, b.height, self.insets(), tl, tr, bl, br, 0);
    }

    fn paint_expand_control(&self, g: &mut Graphics2D, c: Component, r: &Row, b: Rectangle, color: Option<Color>) {
        if !paints_expand_control(c, r) {
            return;
        }
        let (_, right) = child_indent();
        let x = if c.is_left_to_right() { b.x - right + 1 } else { b.right() + right - 1 };
        let y = b.y + b.height / 2;
        let key = if c.is_node_expanded(r.node) { "Tree.expandedIcon" } else { "Tree.collapsedIcon" };
        if let Some(i) = ui_manager::get_icon(key) {
            with_tree_icon_color(color, || i.paint_icon(Some(c), g, centered_x(c, x, i.icon_width()), y - i.icon_height() / 2));
        }
    }

    /// Paints horizontal and vertical lines between nodes.
    fn paint_lines(&self, g: &mut Graphics2D, c: Component, visible: &[(usize, Row, Rectangle)]) {
        let Some(color) = ui_manager::get_color("Tree.hash") else { return };
        let (_, right) = child_indent();
        let ltr = c.is_left_to_right();
        let (root_visible, handles) = (c.prop_bool("rootVisible"), c.prop_bool("showsRootHandles"));
        let lw = scale_f(1.0);
        let m = c.tree_model();
        g.save();
        fuu::set_rendering_hints(g);
        g.set_color(color);
        let mut parents = Vec::new();
        for (_, r, b) in visible {
            for p in std::iter::successors(m.parent(r.node), |p| m.parent(*p)) {
                if !parents.contains(&p) {
                    parents.push(p);
                }
            }
            // horizontal line
            if (r.depth == 0 || r.depth == 1 && !root_visible) && !handles {
                continue;
            }
            let (x1, x2) = if ltr { (b.x - right, b.x) } else { (b.right(), b.right() + right) };
            g.fill(&Shape::rect(x1 as f32, (b.y + b.height / 2) as f32, (x2 - 1 - x1) as f32, lw));
        }
        // vertical lines
        let i = c.insets();
        let clip = g.clip_bounds().unwrap_or(c.local_bounds());
        for p in parents {
            let depth = std::iter::successors(m.parent(p), |p| m.parent(*p)).count();
            if depth == 0 && !handles && !root_visible {
                continue;
            }
            let mut x = row_x(c, depth + 1);
            x = if ltr { x - right + i.left } else { c.width() - x - i.right + right - 1 };
            let Some(last) = m.child(p, m.child_count(p).saturating_sub(1)).and_then(|l| node_bounds(c, l)) else { continue };
            let mut top = match node_bounds(c, p) {
                Some(b) => b.bottom(),
                None => i.top,
            };
            if depth == 0 && !root_visible {
                if let Some(b) = m.child(p, 0).and_then(|f| node_bounds(c, f)) {
                    top = i.top.max(b.y + b.height / 2);
                }
            }
            let (top, bottom) = (top.max(clip.y), (last.y + last.height / 2).min(clip.bottom()));
            if top <= bottom {
                g.fill(&Shape::rect(x as f32, top as f32, lw, (bottom - top) as f32));
            }
        }
        g.restore();
    }
}

impl ComponentUI for FlatTreeUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "Tree.");
        install_border(c, "Tree.");
        install_opaque(c, true);
        // zero uses preferred heights of renderers
        c.install_prop("rowHeight", scale(ui_manager::get_int("Tree.rowHeight")));
        c.install_prop("scrollsOnExpand", ui_manager::get_bool("Tree.scrollsOnExpand"));
        if let Some(b) = ui_manager::get("Tree.showsRootHandles").as_bool() {
            c.install_prop("showsRootHandles", b);
        }
    }
    fn uninstall_ui(&self, c: Component) {
        tree::reset_renderer(c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let clip = g.clip_bounds().unwrap_or(c.local_bounds());
        let rows = c.tree_rows();
        let first = closest_row(c, clip.y).unwrap_or(0);
        let lines = ui_manager::get_bool("Tree.paintLines");
        let mut later = Vec::new();
        let mut visible = Vec::new();
        for (i, r) in rows.iter().enumerate().skip(first) {
            let Some(b) = row_bounds(c, i) else { break };
            let color = self.paint_row(g, c, i, r, b);
            if lines {
                visible.push((i, *r, b));
                later.push(color);
            } else {
                self.paint_expand_control(g, c, r, b, color);
            }
            if b.bottom() >= clip.bottom() {
                break;
            }
        }
        if lines {
            self.paint_lines(g, c, &visible);
            for ((_, r, b), color) in visible.iter().zip(later) {
                self.paint_expand_control(g, c, r, *b, color);
            }
        }
        // drop line
        if let Some(mut r) = drop_location(c).and_then(|d| drop_line_rect(c, d)) {
            if let Some(col) = ui_manager::get_color("Tree.dropLineColor") {
                if self.is_wide_selection(c) {
                    r.x = 0;
                    r.width = c.width();
                }
                g.set_color(col);
                g.fill_rect(r.x, r.y, r.width, r.height);
            }
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        Some(tree::preferred_size(c))
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::default())
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        Some(c.preferred_size())
    }
    fn baseline(&self, c: Component, _w: i32, _h: i32) -> i32 {
        tree::baseline(c)
    }
    fn layout(&self, c: Component) -> bool {
        tree::layout_editor(c);
        true
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            "font" | "rowHeight" | "rootVisible" | "showsRootHandles" | "leafIcon" | "openIcon" | "closedIcon" | "enabled" | "border" => c.tree_changed(),
            COMPONENT_FOCUS_OWNER | TREE_WIDE_SELECTION | TREE_WIDE_CELL_RENDERER | TREE_PAINT_SELECTION => c.repaint(),
            _ => {}
        }
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        tree::perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        tree::handle_event(c, e)
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("Tree".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        match (key, value) {
            ("rowHeight", Value::Int(i)) => styling::apply_to_fields_or_component(&[&self.s], c, key, &Value::Int(scale(*i))),
            _ => styling::apply_to_fields_or_component(&[&self.s], c, key, value),
        }
    }
    fn style_applied(&self, c: Component) {
        c.tree_changed();
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
