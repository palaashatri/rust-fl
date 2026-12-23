//! Tool tips (port of `FlatToolTipUI`).

use std::any::Any;

use crate::swing::html::HtmlView;
use crate::graphics::Graphics2D;
use crate::ui::component::Component;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::{install_border, install_colors_and_font, ComponentUI};
use crate::util::geom::{Dimension, Rectangle};

pub struct FlatToolTipUI;

impl ComponentUI for FlatToolTipUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "ToolTip.");
        install_border(c, "ToolTip.");
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let text = c.prop_str("tipText").unwrap_or_default();
        if text.is_empty() {
            return Some(Dimension::default());
        }
        let fm = c.font_metrics();
        let i = c.insets();
        if let Some(v) = HtmlView::for_component(c, &text) {
            return Some(Dimension::new(i.width() + v.width + 6, i.height() + v.height));
        }
        let w = text.split('\n').map(|l| fm.string_width(l)).max().unwrap_or(0);
        let n = text.split('\n').count() as i32;
        Some(Dimension::new(i.left + w + i.right + 6, i.top + fm.height() * n + i.bottom))
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let text = c.prop_str("tipText").unwrap_or_default();
        let fm = c.font_metrics();
        let i = c.insets();
        let x = i.left + 3;
        let x2 = c.width() - i.right - 3;
        let ltr = c.is_left_to_right();
        if let Some(fg) = c.foreground() {
            g.set_color(fg);
        }
        let r = Rectangle::new(x, i.top, x2 - x, c.height() - i.height());
        if HtmlView::paint_text(g, c, &text, fm.font(), r) {
            return;
        }
        if !text.contains('\n') {
            return fuu::draw_string(Some(c), g, &text, x, i.top + fm.ascent());
        }
        let mut y = i.top - fm.descent();
        for l in text.split('\n') {
            y += fm.height();
            fuu::draw_string(Some(c), g, l, if ltr { x } else { x2 - fm.string_width(l) }, y);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
