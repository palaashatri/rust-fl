//! Lists (port of `FlatListUI`).

use std::any::Any;

use crate::graphics::Graphics2D;
use crate::laf::client_properties::COMPONENT_FOCUS_OWNER;
use crate::defaults::value::Value;
use crate::swing::list::{self, *};
use crate::swing::renderer;
use crate::ui::component::Component;
use crate::ui::event::Event;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::FlatListUIStyle;
use crate::ui::styling::StyleFields;
use crate::ui::{install_border, install_colors_and_font, install_opaque, with_ui, ComponentUI};
use crate::ui_manager;
use crate::util::geom::{Dimension, Point, Rectangle};
use crate::util::ui_scale::{scale_f, scale_insets};

/// Delegate for lists.
pub struct FlatListUI {
    pub s: FlatListUIStyle,
}

impl FlatListUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatListUI {
        FlatListUI { s: FlatListUIStyle::new() }
    }

    /// Whether selections of adjacent cells are united.
    fn use_united_rounded_selection(&self, vertical: bool, horizontal: bool) -> bool {
        let i = self.s.selection_insets.get();
        self.s.selection_arc.get() > 0 && i.is_none_or(|i| vertical && i.top == 0 && i.bottom == 0 || horizontal && i.left == 0 && i.right == 0)
    }

    /// Paints the (rounded) selection of a cell with the current color.
    pub fn paint_cell_selection(&self, g: &mut Graphics2D, c: Component, row: usize, r: Rectangle) {
        let arc = scale_f(self.s.selection_arc.get() as f32 / 2.0);
        let (mut tl, mut tr, mut bl, mut br) = (arc, arc, arc, arc);
        let sel = c.list_selection();
        let selected = |i: Option<usize>| i.is_some_and(|i| i != row && sel.is_selected(i));
        if c.prop_int("layoutOrientation") == LAYOUT_VERTICAL {
            // layout orientation: VERTICAL
            if self.use_united_rounded_selection(true, false) {
                if row > 0 && sel.is_selected(row - 1) {
                    tl = 0.0;
                    tr = 0.0;
                }
                if sel.is_selected(row + 1) {
                    bl = 0.0;
                    br = 0.0;
                }
            }
        } else {
            // layout orientation: VERTICAL_WRAP or HORIZONTAL_WRAP
            let b = cell_bounds(c, row).unwrap_or(r);
            let at = |x: i32, y: i32| location_to_index(c, Point::new(x, y));
            if self.use_united_rounded_selection(true, false) {
                // vertical: check whether cells above or below are selected
                if selected(at(b.x, b.y - 1)) {
                    tl = 0.0;
                    tr = 0.0;
                }
                if selected(at(b.x, b.bottom())) {
                    bl = 0.0;
                    br = 0.0;
                }
            }
            if self.use_united_rounded_selection(false, true) {
                // horizontal: check whether cells left or right are selected
                let mut left = at(b.x - 1, b.y);
                let mut right = at(b.right(), b.y);
                // special handling for the case that last column contains less cells than the other columns
                let ltr = c.is_left_to_right();
                if !ltr && left.is_some() && left != Some(row) && left == at(b.x - 1, b.y - 1) {
                    left = None;
                }
                if ltr && right.is_some() && right != Some(row) && right == at(b.right(), b.y - 1) {
                    right = None;
                }
                if selected(left) {
                    tl = 0.0;
                    bl = 0.0;
                }
                if selected(right) {
                    tr = 0.0;
                    br = 0.0;
                }
            }
        }
        fuu::paint_selection(g, r.x, r.y, r.width, r.height, self.s.selection_insets.get().map(scale_insets), tl, tr, bl, br, 0);
    }

    fn paint_cell(&self, g: &mut Graphics2D, c: Component, row: usize, value: &Value, r: Rectangle) {
        let sel = c.list_selection();
        let selected = sel.is_selected(row);
        let drop_row = drop_location(c).is_some_and(|d| !d.insert && d.index == row);
        let arc = scale_f(self.s.selection_arc.get() as f32 / 2.0);
        let insets = self.s.selection_insets.get().map(scale_insets);
        // paint alternating rows
        if let Some(col) = self.s.alternate_row_color.color() {
            if !row.is_multiple_of(2) && c.name().as_deref() != Some("ComboBox.list") {
                g.set_color(col);
                fuu::paint_selection(g, r.x, r.y, r.width, r.height, insets, arc, arc, arc, arc, 0);
            }
        }
        // get renderer component
        let rc = cell_renderer(c, row, value, selected, fuu::is_permanent_focus_owner(c) && sel.lead() == Some(row));
        // use smaller cell width if list is used in JFileChooser
        let mut cr = r;
        let file_list = c.client_property_bool("List.isFileList", false);
        if file_list {
            let w = r.width.min(rc.preferred_size().width + 4);
            if !c.is_left_to_right() {
                cr.x += r.width - w;
            }
            cr.width = w;
        }
        // rounded selection or selection insets
        if (selected || drop_row) && !file_list && renderer::is_default_renderer(rc) && rc.is_opaque() && (self.s.selection_arc.get() > 0 || self.s.selection_insets.get().is_some_and(|i| !fuu::is_insets_empty(i))) {
            if drop_row {
                if selected {
                    if let Some(bg) = renderer::selection_colors(c).0 {
                        g.set_color(bg);
                        self.paint_cell_selection(g, c, row, r);
                    }
                }
                if let Some(bg) = rc.background() {
                    g.set_color(bg);
                    fuu::paint_selection(g, r.x, r.y, r.width, r.height, insets, arc, arc, arc, arc, 0);
                }
            } else if let Some(bg) = rc.background() {
                g.set_color(bg);
                self.paint_cell_selection(g, c, row, r);
            }
            rc.set_opaque(false);
        }
        renderer::paint_renderer(g, rc, c, cr);
    }
}

/// Paints the cell selection of a list (for custom cell renderers).
pub fn paint_cell_selection(c: Component, g: &mut Graphics2D, row: usize, r: Rectangle) {
    with_ui::<FlatListUI, _>(c, |ui| ui.paint_cell_selection(g, c, row, r));
}

impl ComponentUI for FlatListUI {
    fn install_ui(&self, c: Component) {
        install_border(c, "List.");
        install_colors_and_font(c, "List.");
        install_opaque(c, true);
        update_layout_state(c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let clip = g.clip_bounds().unwrap_or(c.local_bounds());
        for (i, v) in c.list_items().iter().enumerate() {
            let Some(r) = cell_bounds(c, i) else { break };
            if r.intersects(&clip) && r.width > 0 && r.height > 0 {
                self.paint_cell(g, c, i, v, r);
            }
        }
        if let Some(d) = drop_location(c).filter(|d| d.insert) {
            if let Some(col) = ui_manager::get_color("List.dropLineColor") {
                let r = drop_line_rect(c, d);
                g.set_color(col);
                g.fill_rect(r.x, r.y, r.width, r.height);
            }
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        Some(list::preferred_size(c))
    }
    fn baseline(&self, c: Component, _w: i32, _h: i32) -> i32 {
        list::baseline(c)
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            "font" | "fixedCellWidth" | "fixedCellHeight" | "layoutOrientation" | "visibleRowCount" | "border" => update_layout_state(c),
            COMPONENT_FOCUS_OWNER => c.repaint(),
            _ => {}
        }
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        list::perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        list::handle_event(c, e)
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("List".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn style_applied(&self, c: Component) {
        update_layout_state(c);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

