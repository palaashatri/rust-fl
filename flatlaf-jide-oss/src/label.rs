//! Labels that support vertical orientation (port of `FlatJideLabelUI`).

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::icons::Icon;
use flatlaf::swing::button::{self, LabeledProps};
use flatlaf::swing::constants::{HORIZONTAL, VERTICAL};
use flatlaf::ui::flat::button::paint_text;
use flatlaf::ui::{install_border, install_colors_and_font, install_opaque, set_ui_class, ComponentUI};
use flatlaf::{ui_manager, Color, Component, Dimension, Rectangle};

use crate::button::{paint_oriented, rotate_insets};

pub(crate) struct LabelData {
    orientation: Cell<i32>,
    clockwise: Cell<bool>,
}

component_type! {
    /// A label (`JideLabel`) that supports vertical orientation.
    JideLabel, LabelData
}

impl JideLabel {
    pub fn new(text: &str) -> JideLabel {
        let c = Component::label(text);
        let l = JideLabel::attach(c, LabelData { orientation: Cell::new(HORIZONTAL), clockwise: Cell::new(true) });
        set_ui_class(c, "JideLabelUI", |_| Rc::new(FlatJideLabelUI::new()));
        l
    }
    /// `HORIZONTAL` or `VERTICAL`
    pub fn orientation(&self) -> i32 {
        self.data.orientation.get()
    }
    pub fn set_orientation(&self, orientation: i32) {
        self.data.orientation.set(orientation);
        self.component.revalidate();
        self.component.repaint();
    }
    /// Whether vertical text is rotated clockwise.
    pub fn is_clockwise(&self) -> bool {
        self.data.clockwise.get()
    }
    pub fn set_clockwise(&self, clockwise: bool) {
        self.data.clockwise.set(clockwise);
        self.component.repaint();
    }
}

/// Delegate for [`JideLabel`]s.
pub struct FlatJideLabelUI {
    disabled_foreground: Option<Color>,
}

fn icon(c: Component) -> Option<Rc<dyn Icon>> {
    if c.is_enabled() {
        return c.icon();
    }
    c.props::<LabeledProps>().and_then(|p| p.disabled_icon.get()).or_else(|| c.icon().and_then(|i| flatlaf::icons::disabled_icon(c, i)))
}

/// orientation is vertical, clockwise
fn orientation(c: Component) -> (bool, bool) {
    JideLabel::of(c).map_or((false, true), |l| (l.orientation() == VERTICAL, l.is_clockwise()))
}

impl FlatJideLabelUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatJideLabelUI {
        FlatJideLabelUI { disabled_foreground: ui_manager::get_color("JideLabel.disabledForeground") }
    }
}

impl ComponentUI for FlatJideLabelUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "JideLabel.");
        if c.font().is_none() {
            c.set_font_ex(ui_manager::get_font("Label.font"), true);
        }
        install_border(c, "JideLabel.");
        install_opaque(c, false);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let (vertical, clockwise) = orientation(c);
        paint_oriented(g, c, vertical, clockwise, |g, w, h| {
            let icon = icon(c);
            let i = rotate_insets(c.insets(), vertical);
            let view = Rectangle::new(i.left, i.top, w - i.width(), h - i.height());
            let l = button::layout_labeled(c, &c.font_metrics(), icon.as_ref(), c.prop_int("iconTextGap"), view);
            if let Some(icon) = icon {
                icon.paint_icon(Some(c), g, l.icon_rect.x, l.icon_rect.y);
            }
            if !l.text.is_empty() {
                paint_text(g, c, l.text_rect, &l.text, if c.is_enabled() { c.foreground() } else { self.disabled_foreground });
            }
        });
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let (vertical, _) = orientation(c);
        let i = rotate_insets(c.insets(), vertical);
        let d = button::preferred_labeled_size(c, icon(c).as_ref(), c.prop_int("iconTextGap"));
        let (w, h) = (d.width + i.width(), d.height + i.height());
        Some(if vertical { Dimension::new(h, w) } else { Dimension::new(w, h) })
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        if c.text().is_empty() || orientation(c).0 {
            return -1;
        }
        let i = c.insets();
        let fm = c.font_metrics();
        let view = Rectangle::new(i.left, i.top, w - i.width(), h - i.height());
        button::layout_labeled(c, &fm, icon(c).as_ref(), c.prop_int("iconTextGap"), view).text_rect.y + fm.ascent()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
