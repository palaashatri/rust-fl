//! Separators (port of `FlatSeparatorUI`, `FlatPopupMenuSeparatorUI` and `FlatToolBarSeparatorUI`).

use std::any::Any;

use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::ui::component::{Component, Kind};
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::{FlatSeparatorUIStyle, FlatToolBarSeparatorUIStyle};
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::{install_opaque, ComponentUI};
use crate::util::color_functions::java_round;
use crate::util::geom::Dimension;
use crate::util::ui_scale::{scale, scale_f};

/// Delegate for separators (prefix `Separator` or `PopupMenuSeparator`).
pub struct FlatSeparatorUI {
    pub s: FlatSeparatorUIStyle,
    prefix: &'static str,
}

impl FlatSeparatorUI {
    pub fn new(prefix: &'static str) -> FlatSeparatorUI {
        FlatSeparatorUI { s: FlatSeparatorUIStyle::new(prefix), prefix }
    }
}

fn install_separator_defaults(c: Component) {
    if c.background_prop().is_replaceable() {
        c.set_background_ex(crate::ui_manager::get_color("Separator.background"), true);
    }
    if c.foreground_prop().is_replaceable() {
        c.set_foreground_ex(crate::ui_manager::get_color("Separator.foreground"), true);
    }
    install_opaque(c, false);
}

impl ComponentUI for FlatSeparatorUI {
    fn install_ui(&self, c: Component) {
        install_separator_defaults(c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(fg) = c.foreground() else { return };
        g.save();
        fuu::set_rendering_hints(g);
        g.set_color(fg);
        let width = scale_f(self.s.stripe_width.get() as f32);
        let indent = scale_f(self.s.stripe_indent.get() as f32);
        if c.is_horizontal() {
            g.fill_rect_f(0.0, indent, c.width() as f32, width);
        } else {
            g.fill_rect_f(indent, 0.0, width, c.height() as f32);
        }
        g.restore();
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let h = scale(self.s.height.get());
        Some(if c.is_horizontal() { Dimension::new(0, h) } else { Dimension::new(h, 0) })
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some(self.prefix.into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

const LINE_WIDTH: i32 = 1;

/// Delegate for tool bar separators.
pub struct FlatToolBarSeparatorUI {
    pub s: FlatToolBarSeparatorUIStyle,
}

impl FlatToolBarSeparatorUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatToolBarSeparatorUI {
        FlatToolBarSeparatorUI { s: FlatToolBarSeparatorUIStyle::new() }
    }
}

fn tool_bar(c: Component) -> Option<Component> {
    c.parent().filter(|p| p.kind() == Kind::ToolBar)
}

impl ComponentUI for FlatToolBarSeparatorUI {
    fn install_ui(&self, c: Component) {
        install_separator_defaults(c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let (width, height) = (c.width() as f32, c.height() as f32);
        let line_width = scale_f(1.0);
        let offset = scale_f(2.0);
        // get color from tool bar (if styled)
        let color = tool_bar(c)
            .and_then(|t| styling::styleable_value(t, "separatorColor"))
            .and_then(|v| v.as_color())
            .or_else(|| self.s.separator_color.color());
        let Some(color) = color else { return };
        let old = fuu::set_rendering_hints(g);
        g.set_color(color);
        if !c.is_horizontal() {
            g.fill_rect_f(java_round((width - line_width) / 2.0) as f32, offset, line_width, height - offset * 2.0);
        } else {
            g.fill_rect_f(offset, java_round((height - line_width) / 2.0) as f32, width - offset * 2.0, line_width);
        }
        fuu::reset_rendering_hints(g, old);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        if let Some(d) = c.prop("separatorSize").as_dimension() {
            return Some(d);
        }
        // get separator width from tool bar (if styled)
        let sw = tool_bar(c)
            .and_then(|t| styling::styleable_value(t, "separatorWidth"))
            .and_then(|v| v.as_int())
            .unwrap_or_else(|| self.s.separator_width.get());
        // make sure that gap on left and right side of line have same size
        let w = scale((sw - LINE_WIDTH) / 2) * 2 + scale(LINE_WIDTH);
        Some(if c.is_horizontal() { Dimension::new(0, w) } else { Dimension::new(w, 0) })
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        c.prop("separatorSize").as_dimension()
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        if let Some(d) = c.prop("separatorSize").as_dimension() {
            return Some(d);
        }
        let d = c.preferred_size();
        Some(if c.is_horizontal() { Dimension::new(i16::MAX as i32, d.height) } else { Dimension::new(d.width, i16::MAX as i32) })
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("ToolBarSeparator".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, _c: Component, key: &str, value: &Value) -> StyleResult {
        styling::apply_chain(&self.style_fields(), key, value)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
