//! Hyperlinks (port of `FlatHyperlinkUI`).

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::ui::set_ui_class;
use flatlaf::defaults::value::UIColor;
use flatlaf::graphics::Graphics2D;
use flatlaf::style_fields;
use flatlaf::swing::button::{self, LabelLayout};
use flatlaf::swing::constants::LEADING;
use flatlaf::ui::border::EmptyBorder;
use flatlaf::ui::component::Cursor;
use flatlaf::ui::event::Event;
use flatlaf::ui::flat::button::paint_text;
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::styling::{self, StyleFields, StyleResult};
use flatlaf::ui::{install_opaque, ComponentUI};
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::{ui_manager, Color, Component, Dimension, Insets, Rectangle, Value};

use crate::util::{draw_dotted_rect, UiProps};

style_fields! {
    struct Colors {
        "unclickedColor" unclicked: Option<UIColor> = None,
        "clickedColor" clicked: Option<UIColor> = None,
    }
}

struct Data {
    colors: UiProps<Colors>,
    clicked: Cell<bool>,
    override_foreground: Cell<Option<Color>>,
}

component_type! {
    /// A button that looks like a hyperlink (`JXHyperlink`).
    JXHyperlink, Data
}

impl JXHyperlink {
    pub fn new(text: &str) -> JXHyperlink {
        let c = Component::button(text);
        let colors = UiProps::new(Colors::new(), &[("unclickedColor", "Hyperlink.linkColor"), ("clickedColor", "Hyperlink.visitedColor")]);
        let link = JXHyperlink::attach(c, Data { colors, clicked: Cell::new(false), override_foreground: Cell::new(None) });
        c.set_prop("horizontalAlignment", LEADING);
        set_ui_class(c, "HyperlinkUI", |_| Rc::new(FlatHyperlinkUI::new()));
        c.on_action(|c| {
            if let Some(l) = JXHyperlink::of(c) {
                l.set_clicked(true);
            }
        });
        link
    }

    /// Whether the link was already visited.
    pub fn is_clicked(&self) -> bool {
        self.data.clicked.get()
    }
    pub fn set_clicked(&self, clicked: bool) {
        self.data.clicked.set(clicked);
        self.update_foreground();
    }
    pub fn unclicked_color(&self) -> Option<Color> {
        self.data.colors.fields.unclicked.color()
    }
    pub fn set_unclicked_color(&self, color: Color) {
        self.data.colors.set("unclickedColor", Value::color(color));
        self.update_foreground();
    }
    pub fn clicked_color(&self) -> Option<Color> {
        self.data.colors.fields.clicked.color()
    }
    pub fn set_clicked_color(&self, color: Color) {
        self.data.colors.set("clickedColor", Value::color(color));
        self.update_foreground();
    }

    /// Color used by a parent component instead of the link colors.
    pub(crate) fn set_override_foreground(&self, color: Option<Color>) {
        self.data.override_foreground.set(color);
        self.update_foreground();
    }
    fn update_foreground(&self) {
        if self.component.foreground_prop().is_replaceable() {
            let c = if self.is_clicked() { self.clicked_color() } else { self.unclicked_color() };
            self.component.set_foreground_ex(self.data.override_foreground.get().or(c), true);
        }
    }
}

style_fields! {
    pub struct FlatHyperlinkUIStyle {
        "disabledText" disabled_text: Option<UIColor> = ui_manager::get_ui_color("Hyperlink.disabledText"),
    }
}

/// Delegate for hyperlinks.
pub struct FlatHyperlinkUI {
    pub s: FlatHyperlinkUIStyle,
}

impl FlatHyperlinkUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatHyperlinkUI {
        FlatHyperlinkUI { s: FlatHyperlinkUIStyle::new() }
    }
    fn layout(&self, c: Component, w: i32, h: i32) -> LabelLayout {
        let i = c.insets();
        let icon = button::icon_for_state(c);
        button::layout_labeled(c, &c.font_metrics(), icon.as_ref(), scale(c.prop_int("iconTextGap")), Rectangle::new(i.left, i.top, w - i.width(), h - i.height()))
    }
}

impl ComponentUI for FlatHyperlinkUI {
    fn install_ui(&self, c: Component) {
        if c.font_prop().is_replaceable() {
            c.set_font_ex(ui_manager::get_font("Button.font"), true);
        }
        if c.border_prop().is_replaceable() {
            c.set_border_ex(Some(Rc::new(EmptyBorder::new(Insets::new(0, 1, 0, 0)))), true);
        }
        install_opaque(c, false);
        c.set_focusable(true);
        c.set_cursor(Cursor::Hand);
        if let Some(l) = JXHyperlink::of(c) {
            l.data.colors.install();
            l.update_foreground();
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            if let Some(bg) = c.background() {
                g.set_color(bg);
                g.fill_rect(0, 0, c.width(), c.height());
            }
        }
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let l = self.layout(c, c.width(), c.height());
        if let Some(icon) = button::icon_for_state(c) {
            icon.paint_icon(Some(c), g, l.icon_rect.x, l.icon_rect.y);
        }
        if !l.text.is_empty() {
            let r = l.text_rect;
            paint_text(g, c, r, &l.text, if c.is_enabled() { c.foreground() } else { self.s.disabled_text.color() });
            if c.is_rollover() {
                // paint underline
                let old = fuu::set_rendering_hints(g);
                let descent = c.font_metrics().descent();
                g.fill_rect_f(r.x as f32, (r.y + r.height - descent) as f32 + scale_f(1.0), r.width as f32, scale_f(1.0));
                fuu::reset_rendering_hints(g, old);
            }
        }
        if c.has_focus() && fuu::is_in_active_window(c) && flatlaf::ui::flat::button::is_focus_painted(c) {
            if let Some(fg) = c.foreground() {
                g.set_color(fg);
                draw_dotted_rect(g, 0, 0, c.width(), c.height());
            }
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let icon = button::icon_for_state(c);
        Some(fuu::add_insets_dim(button::preferred_labeled_size(c, icon.as_ref(), scale(c.prop_int("iconTextGap"))), c.insets()))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        if c.text().is_empty() {
            return -1;
        }
        self.layout(c, w, h).text_rect.y + c.font_metrics().ascent()
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        button::handle_button_event(c, e)
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("JXHyperlink".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        match JXHyperlink::of(c) {
            Some(l) => {
                let r = styling::apply_to_fields_or_component(&[&self.s, &l.data.colors.fields], c, key, value);
                l.update_foreground();
                r
            }
            None => styling::unknown(key),
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
