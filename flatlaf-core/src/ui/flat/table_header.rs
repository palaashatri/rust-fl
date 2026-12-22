//! Table headers (port of `FlatTableHeaderUI`).

use std::any::Any;

use crate::defaults::value::Value;
use crate::graphics::{Graphics2D, Shape};
use crate::swing::constants::*;
use crate::swing::table_header::{self, *};
use crate::swing::{renderer, table};
use crate::ui::component::{Component, Kind};
use crate::ui::event::Event;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::FlatTableHeaderUIStyle;
use crate::ui::styling::StyleFields;
use crate::ui::{install_colors_and_font, install_opaque, ComponentUI};
use crate::util::geom::{Dimension, Rectangle};
use crate::util::ui_scale::{scale, scale_f, user_scale_factor};

/// Delegate for table headers.
pub struct FlatTableHeaderUI {
    pub s: FlatTableHeaderUIStyle,
}

impl FlatTableHeaderUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatTableHeaderUI {
        FlatTableHeaderUI { s: FlatTableHeaderUIStyle::new() }
    }

    fn sort_icon_position(&self) -> i32 {
        match self.s.sort_icon_position.get().as_deref() {
            Some("left") => LEFT,
            Some("top") => TOP,
            Some("bottom") => BOTTOM,
            _ => RIGHT,
        }
    }

    fn paint_cell(&self, g: &mut Graphics2D, h: Component, column: usize, r: Rectangle) {
        let (l, _) = header_renderer(h, column);
        if l.kind() != Kind::Label {
            renderer::paint_renderer(g, l, h, r);
            return;
        }

        // hover and pressed background/foreground
        let (background, foreground) = if dragged_column(h).is_some() && dragged_index(h) == Some(column) {
            (self.s.pressed_background.get(), self.s.pressed_foreground.get())
        } else if dragged_column(h).is_none() && rollover_column(h) == Some(column) {
            (self.s.hover_background.get(), self.s.hover_foreground.get())
        } else {
            (None, None)
        };
        let (old_background, old_foreground) = (l.background(), l.foreground());
        if background.is_some() {
            let bg = fuu::derive_color(background.as_ref(), h.background());
            l.set_background(bg);
            // fill background if renderer is not opaque
            if let Some(bg) = bg.filter(|_| !l.is_opaque()) {
                g.set_color(bg);
                g.fill_rect(r.x, r.y, r.width, r.height);
            }
        }
        if foreground.is_some() {
            l.set_foreground(fuu::derive_color(foreground.as_ref(), h.foreground()));
        }

        // sort icon position
        let icon = l.icon();
        let is_sort_icon = icon.is_some() && table::column_sort_order(table_header::table(h), column).is_some();
        let pos = self.sort_icon_position();
        let old_text_position = l.prop_int("horizontalTextPosition");
        let vertical = matches!(pos, TOP | BOTTOM);
        if is_sort_icon {
            if pos == LEFT {
                l.set_prop("horizontalTextPosition", RIGHT);
            } else if vertical {
                l.set_icon(None);
            }
        }
        renderer::paint_renderer(g, l, h, r);
        if let Some(icon) = icon.filter(|_| is_sort_icon && vertical) {
            let xi = r.x + (r.width - icon.icon_width()) / 2;
            let yi = if pos == TOP {
                r.y + scale(1)
            } else {
                // for gap; `height` is the styled height in Java as well
                r.y + self.s.height.get() - icon.icon_height() - 1 - user_scale_factor() as i32
            };
            icon.paint_icon(Some(l), g, xi, yi);
            l.set_icon(Some(icon));
        }
        l.set_prop("horizontalTextPosition", old_text_position);
        l.set_background(old_background);
        l.set_foreground(old_foreground);
    }
}

impl ComponentUI for FlatTableHeaderUI {
    fn install_ui(&self, h: Component) {
        install_colors_and_font(h, "TableHeader.");
        install_opaque(h, true);
    }
    fn paint(&self, g: &mut Graphics2D, h: Component) {
        let t = table_header::table(h);
        if !t.is_alive() {
            return;
        }
        let cols = t.table_columns();
        if cols.is_empty() {
            return;
        }

        // paint separator beside the last column if columns are narrower than the header
        let total = table::total_width(t);
        if total < h.width() && cols.iter().any(|c| c.header_renderer.borrow().is_none()) {
            let w = h.width() - total;
            let x = if h.is_left_to_right() { total } else { 0 };
            if let Some(c) = self.s.bottom_separator_color.color() {
                let lw = scale_f(1.0);
                g.save();
                fuu::set_rendering_hints(g);
                g.set_color(c);
                g.fill(&Shape::rect(x as f32, h.height() as f32 - lw, w as f32, lw));
                g.restore();
            }
        }

        let clip = g.clip_bounds().unwrap_or(h.local_bounds());
        let dragged = dragged_index(h);
        for i in 0..cols.len() {
            let r = header_rect(h, i);
            if Some(i) != dragged && r.intersects(&clip) {
                self.paint_cell(g, h, i, r);
            }
        }
        if let Some(i) = dragged {
            let mut r = header_rect(h, i);
            // draw a gray well in place of the moving column
            if let Some(c) = h.parent().and_then(|p| p.background()) {
                g.set_color(c);
                g.fill_rect(r.x, r.y, r.width, r.height);
            }
            r.x += dragged_distance(h);
            if let Some(c) = h.background() {
                g.set_color(c);
                g.fill_rect(r.x, r.y, r.width, r.height);
            }
            self.paint_cell(g, h, i, r);
        }
    }
    fn preferred_size(&self, h: Component) -> Option<Dimension> {
        let mut d = table_header::preferred_size(h);
        if d.height > 0 {
            d.height = d.height.max(scale(self.s.height.get()));
        }
        Some(d)
    }
    fn baseline(&self, h: Component, _w: i32, height: i32) -> i32 {
        table_header::baseline(h, height)
    }
    fn property_change(&self, h: Component, name: &str, _old: &Value, _new: &Value) {
        if name == "font" {
            h.revalidate();
        }
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        table_header::perform_action(c, action)
    }
    fn handle_event(&self, h: Component, e: &Event) -> bool {
        table_header::handle_event(h, e)
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("TableHeader".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
