//! An overlay layer that paints additional information about line content on the right side (port of `FlatThemeEditorOverlay`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::graphics::{FontMetrics, Graphics2D};
use flatlaf::swing::text;
use flatlaf::util::{color_functions, hsl, ui_scale};
use flatlaf::{Color, Value};

use crate::syntax_text_area::FlatSyntaxTextArea;
use crate::token_maker::TokenType;

const COLOR_PREVIEW_WIDTH: i32 = 100;

thread_local! {
    pub static SHOW_HSL: Cell<bool> = const { Cell::new(true) };
    pub static SHOW_RGB: Cell<bool> = const { Cell::new(false) };
    pub static SHOW_LUMA: Cell<bool> = const { Cell::new(false) };
}

/// Text that describes a color.
pub fn color_text(color: Color, show_hsl: bool, show_rgb: bool, show_luma: bool) -> String {
    let mut parts = Vec::new();
    let translucent = color.alpha() != 255;
    if show_hsl {
        let [h, s, l] = hsl::from_rgb(color).map(|v| v.round() as i32);
        let alpha = (color.alpha() as f32 / 255.0 * 100.0).round() as i32;
        parts.push(if translucent { format!("HSLA {h:3} {s:3} {l:3} {alpha:3}") } else { format!("HSL {h:3} {s:3} {l:3}") });
    }
    if show_rgb {
        parts.push(if translucent { format!("#{:06x}{:02x}", color.rgb_u32(), color.alpha()) } else { format!("#{:06x}", color.rgb_u32()) });
    }
    if show_luma {
        parts.push(format!("{:3}", (color_functions::luma(color) * 100.0).round() as i32));
    }
    parts.join("  ")
}

pub(crate) fn paint(g: &mut Graphics2D, t: &FlatSyntaxTextArea) {
    let clip = g.clip_bounds().unwrap_or(t.local_bounds());
    // determine first and last visible lines
    let first = t.line_of_offset(text::view_to_model(t.component(), 0, clip.y));
    let last = t.line_of_offset(text::view_to_model(t.component(), 0, clip.y + clip.height));

    let base_font = t.font_or_default();
    let font = base_font.derive_size((base_font.size() as f32 * 0.8).round().max(8.0));
    let (show_hsl, show_rgb, show_luma) = (SHOW_HSL.get(), SHOW_RGB.get(), SHOW_LUMA.get());
    let show_text = show_hsl || show_rgb || show_luma;
    let fm = FontMetrics::new(&font);
    let max_text_width = fm.string_width(&color_text(Color::WHITE, show_hsl, show_rgb, show_luma).replacen("HSL   0   0 100", "HSL 360 100 100", 1));
    let text_height = fm.ascent() - fm.leading();

    let width = t.width();
    let preview_width = ui_scale::scale(COLOR_PREVIEW_WIDTH);
    let gap = ui_scale::scale(4);
    let text_gap = if show_text { ui_scale::scale(6) } else { 0 };

    // check whether preview is outside of clip bounds
    if clip.x + clip.width < width - preview_width - max_text_width - gap - text_gap {
        return;
    }

    g.set_font(&font);
    for line in first..=last {
        let Some(color) = color_in_line(t, line) else { continue };

        // paint color preview
        let r = text::model_to_view(t.component(), t.line_range(line).end);
        let pw = (width - r.x - gap).min(preview_width);
        let px = width - pw;
        g.set_color(color);
        g.fill_rect(px, r.y, pw, r.height);

        // if color is semi-transparent paint also none-transparent color
        if color.alpha() != 255 && pw > r.height * 2 {
            g.set_color(Color::from_rgb_u32(color.rgb_u32()));
            g.fill_rect(px + pw - r.height, r.y, r.height, r.height);
        }

        // paint text
        let mut text_x = px - text_gap - max_text_width;
        if show_text && text_x > r.x + gap {
            let s = color_text(color, show_hsl, show_rgb, show_luma);
            text_x -= (fm.string_width(&s) - max_text_width).max(0);
            g.set_color(t.foreground().unwrap_or(Color::BLACK));
            g.draw_string_i(&s, text_x, r.y + (r.height - text_height) / 2 + text_height);
        }
    }
}

/// Resolves a lazy value with the properties of a text area.
pub fn resolve_lazy_value(t: &FlatSyntaxTextArea, value: Value) -> Value {
    let Value::Lazy(lazy) = &value else { return value };
    let support = Rc::downgrade(t.support());
    ui_manager::run_with_ui_defaults_getter(move |key| support.upgrade()?.parsed_property(key), || ui_manager::create_lazy_value(lazy))
}

pub fn color_in_line(t: &FlatSyntaxTextArea, line: usize) -> Option<Color> {
    let value = t.support().parsed_value_at_line(line).map(|v| resolve_lazy_value(t, v));
    if let Some(Value::Color(c)) = value {
        return Some(c.color);
    }
    let start = t.line_range(line).start;
    let token = t.tokens().get(line)?.iter().find(|t| t.token_type == TokenType::Color)?.range.clone();
    flatlaf::defaults::loader::parse_color(&t.text_range(start + token.start..start + token.end)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts() {
        assert_eq!(color_text(Color::RED, true, true, true), "HSL   0 100  50  #ff0000   21");
        assert_eq!(color_text(Color::rgba(0, 0, 255, 51), true, true, false), "HSLA 240 100  50  20  #0000ff33");
    }

    #[test]
    fn colors() {
        let t = FlatSyntaxTextArea::new();
        t.set_text("a = #f00\nb = lazy(a)\nc = foo #0f0\nd = lighten(@x,1%)\ne = 1");
        assert_eq!(color_in_line(&t, 0), Some(Color::RED));
        assert_eq!(color_in_line(&t, 1), Some(Color::RED));
        assert_eq!(color_in_line(&t, 2), Some(Color::GREEN));
        assert_eq!(color_in_line(&t, 3), None);
        assert_eq!(color_in_line(&t, 4), None);
    }
}
