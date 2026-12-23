//! Labels and panels (port of `FlatLabelUI` and `FlatPanelUI`).

use std::any::Any;
use std::rc::Rc;

use crate::swing::html::HtmlView;
use crate::graphics::Graphics2D;
use crate::icons::Icon;
use crate::laf;
use crate::laf::client_properties::FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER;
use crate::swing::button::{self as model, LabelLayout, LabeledProps};
use crate::ui::border::FlatLineBorder;
use crate::ui::component::Component;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::{FlatLabelUIStyle, FlatPanelUIStyle};
use crate::ui::styling::StyleFields;
use crate::ui::{install_border, install_colors_and_font, install_opaque, ComponentUI};
use crate::util::font::Font;
use crate::util::geom::{Dimension, Rectangle};
use crate::util::ui_scale::{scale, scale_f};

/// `FlatPanelUI.fillRoundedBackground()`
pub fn fill_rounded_background(g: &mut Graphics2D, c: Component, arc: i32) {
    let mut arc = arc;
    if arc < 0 {
        arc = fuu::outside_border(c).and_then(|b| b.as_any().downcast_ref::<FlatLineBorder>().map(|b| b.arc())).unwrap_or(0);
    }
    // fill background
    let Some(bg) = c.background() else { return };
    if c.is_opaque() {
        if arc > 0 {
            // fill background with parent color to avoid garbage in rounded corners
            fuu::paint_parent_background(g, c);
        } else {
            g.set_color(bg);
            g.fill_rect(0, 0, c.width(), c.height());
        }
    }
    // paint rounded background
    if arc > 0 {
        g.set_color(bg);
        let old = fuu::set_rendering_hints(g);
        fuu::paint_component_background(g, 0, 0, c.width(), c.height(), 0.0, scale_f(arc as f32));
        fuu::reset_rendering_hints(g, old);
    }
}

/// Delegate for labels.
pub struct FlatLabelUI {
    pub s: FlatLabelUIStyle,
    /// Replacement for the label layout (parameters are label, icon and inner bounds).
    pub(crate) custom_layout: Option<CustomLabelLayout>,
    /// Font to use instead of `Label.font`.
    pub(crate) custom_font: Option<Font>,
}

pub(crate) type CustomLabelLayout = Box<dyn Fn(Component, Option<&Rc<dyn Icon>>, Rectangle) -> LabelLayout>;

impl FlatLabelUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatLabelUI {
        FlatLabelUI { s: FlatLabelUIStyle::new(), custom_layout: None, custom_font: None }
    }
    fn layout(&self, c: Component, w: i32, h: i32) -> LabelLayout {
        let i = c.insets();
        let icon = state_icon(c);
        let view = Rectangle::new(i.left, i.top, w - i.width(), h - i.height());
        if let Some(l) = &self.custom_layout {
            return l(c, icon.as_ref(), view);
        }
        model::layout_labeled(c, &c.font_metrics(), icon.as_ref(), scale(c.prop_int("iconTextGap")), view)
    }
}

/// The icon for the enabled state of the label.
pub fn state_icon(c: Component) -> Option<Rc<dyn Icon>> {
    if c.is_enabled() {
        return c.icon();
    }
    c.props::<LabeledProps>().and_then(|p| p.disabled_icon.get()).or_else(|| c.icon().and_then(|i| crate::icons::disabled_icon(c, i)))
}

impl ComponentUI for FlatLabelUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "Label.");
        if let Some(f) = self.custom_font.as_ref().filter(|_| c.font_prop().is_replaceable()) {
            c.set_font_ex(Some(f.clone()), true);
        }
        install_border(c, "Label.");
        install_opaque(c, false);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        fill_rounded_background(g, c, self.s.arc.get());
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let enabled = c.is_enabled();
        let l = self.layout(c, c.width(), c.height());
        if let Some(icon) = state_icon(c) {
            icon.paint_icon(Some(c), g, l.icon_rect.x, l.icon_rect.y);
        }
        if !l.text.is_empty() {
            let mnemonic = if laf::is_show_mnemonics() { c.prop_int("displayedMnemonicIndex") } else { -1 };
            if let Some(col) = if enabled { c.foreground() } else { self.s.disabled_foreground.color() } {
                g.set_color(col);
            }
            if HtmlView::paint_text(g, c, &l.text, &c.font_or_default(), l.text_rect) {
                return;
            }
            fuu::draw_string_underline_char_at(Some(c), g, &l.text, mnemonic, l.text_rect.x, l.text_rect.y + c.font_metrics().ascent());
        }
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        HtmlView::minimum_size(c, self.preferred_size(c))
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let icon = state_icon(c);
        Some(fuu::add_insets_dim(model::preferred_labeled_size(c, icon.as_ref(), scale(c.prop_int("iconTextGap"))), c.insets()))
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        if c.text().is_empty() {
            return -1;
        }
        let y = self.layout(c, w, h).text_rect.y;
        y + HtmlView::for_component(c, &c.text()).map_or(c.font_metrics().ascent(), |v| v.baseline())
    }
    fn border_arc(&self) -> i32 {
        self.s.arc.get()
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("Label".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Delegate for panels.
pub struct FlatPanelUI {
    pub s: FlatPanelUIStyle,
}

impl FlatPanelUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatPanelUI {
        FlatPanelUI { s: FlatPanelUIStyle::new() }
    }
}

impl ComponentUI for FlatPanelUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "Panel.");
        install_border(c, "Panel.");
        install_opaque(c, c.client_property(FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER).is_null());
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        c.border().map_or(-1, |b| b.baseline(c, w, h))
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        fill_rounded_background(g, c, self.s.arc.get());
        self.paint(g, c);
        super::title_pane::debug_paint_placeholder(g, c);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        super::title_pane::placeholder_size(c)
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn border_arc(&self) -> i32 {
        self.s.arc.get()
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("Panel".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
