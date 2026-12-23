//! Scroll panes and viewports (port of `FlatScrollPaneUI` and `FlatViewportUI`).

use std::any::Any;

use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::laf::client_properties::{OUTLINE, SCROLL_BAR_SHOW_BUTTONS, SCROLL_PANE_SMOOTH_SCROLLING};
use crate::laf::input_maps;
use crate::swing::scroll::{self, *};
use crate::ui::border::FlatEmptyBorder;
use crate::ui::component::{Component, Kind};
use crate::ui::event::Event;
use crate::ui::flat_border::FlatBorder;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::FlatScrollPaneUIStyle;
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::{install_border, install_colors_and_font, install_opaque, ComponentUI};
use crate::ui_manager;
use crate::util::geom::{Dimension, Rectangle};
use crate::util::ui_scale::scale_f;

/// Delegate for scroll panes.
pub struct FlatScrollPaneUI {
    pub s: FlatScrollPaneUIStyle,
}

fn with_border<R>(c: Component, f: impl FnOnce(&FlatBorder) -> R) -> Option<R> {
    c.border().and_then(|b| b.as_any().downcast_ref::<FlatBorder>().filter(|b| b.is_scroll_pane_border()).map(f))
}
fn border_arc(c: Component) -> f32 {
    with_border(c, |b| scale_f(b.arc(c) as f32)).unwrap_or(0.0)
}
fn left_right_padding(c: Component) -> i32 {
    with_border(c, |b| b.left_right_padding(c)).unwrap_or(0)
}

/// `FlatScrollPaneLayout.canIncreaseViewportWidth()`
fn can_increase_viewport_width(c: Component) -> bool {
    let visible = |k: &str| c.scroll_part(k).is_some_and(|x| x.width() > 0 && x.height() > 0 && x.is_visible());
    if c.is_left_to_right() {
        !visible(UPPER_RIGHT_CORNER) && !visible(LOWER_RIGHT_CORNER)
    } else {
        !visible(UPPER_LEFT_CORNER) && !visible(LOWER_LEFT_CORNER)
    }
}

/// `FlatScrollPaneLayout.layoutContainer()`: moves the vertical scroll bar into
/// the area between the round corners and uses the space for the viewport.
fn adjust_layout(c: Component) {
    let padding = left_right_padding(c);
    let Some(vsb) = c.vertical_scroll_bar().filter(|b| b.is_visible()) else { return };
    if padding <= 0 {
        return;
    }
    let ltr = c.is_left_to_right();
    let mut extra_height = 0;
    let resize = |x: Option<Component>, ew: i32, eh: i32| {
        if let Some(x) = x {
            let r = x.bounds();
            x.set_bounds_xywh(r.x - if ltr { 0 } else { ew }, r.y, r.width + ew, r.height + eh);
        }
    };
    if can_increase_viewport_width(c) {
        let extra_width = padding.min(vsb.width());
        let hsb = c.horizontal_scroll_bar();
        if let (Some(vp), Some(hsb)) = (c.viewport(), hsb.filter(|b| b.is_visible() && c.prop_int("horizontalScrollBarPolicy") == AS_NEEDED)) {
            // hide horizontal scroll bar if no longer needed with increased viewport width
            let w = vp.width() + extra_width;
            let needed = vp.child(0).is_some_and(|v| !scrollable(v).is_some_and(|s| s.tracks_width(v, vp.size())) && v.preferred_size().width > w);
            if !needed {
                hsb.with_mut(|d| d.visible = false);
                extra_height = hsb.height();
                resize(c.scroll_part(ROW_HEADER), 0, extra_height);
            }
        }
        resize(c.viewport(), extra_width, extra_height);
        resize(c.scroll_part(COLUMN_HEADER), extra_width, 0);
        resize(hsb, extra_width, 0);
    }
    // move vertical scroll bar to trailing edge and reduce height
    let i = c.insets();
    let r = vsb.bounds();
    let y = r.y.max(i.top + padding);
    let y2 = (r.y + r.height + extra_height).min(c.height() - i.bottom - padding);
    vsb.set_bounds_xywh(r.x + if ltr { padding } else { -padding }, y, r.width, y2 - y);
}

impl FlatScrollPaneUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatScrollPaneUI {
        FlatScrollPaneUI { s: FlatScrollPaneUIStyle::new() }
    }
    fn is_smooth_scrolling(c: Component) -> bool {
        match c.client_property(SCROLL_PANE_SMOOTH_SCROLLING) {
            Value::Bool(b) => b,
            _ => ui_manager::get_bool("ScrollPane.smoothScrolling"),
        }
    }
}

impl ComponentUI for FlatScrollPaneUI {
    fn install_ui(&self, c: Component) {
        install_border(c, "ScrollPane.");
        install_colors_and_font(c, "ScrollPane.");
        install_opaque(c, ui_manager::get_int("Component.focusWidth") == 0 && ui_manager::get_int("ScrollPane.arc") == 0);
        if c.prop("viewportBorder").is_null() {
            c.install_prop("viewportBorder", ui_manager::get("ScrollPane.viewportBorder"));
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            fuu::paint_parent_background(g, c);
            // fill background, but not under the border
            if let Some(bg) = c.background() {
                let r = c.local_bounds().inset(c.insets());
                g.set_color(bg);
                g.fill_rect(r.x, r.y, r.width, r.height);
            }
        }
        // if view has round border, fill round background with view background
        // to avoid that background of scroll pane is visible in the corners
        let arc = border_arc(c);
        if arc > 0.0 {
            if let Some(bg) = c.view().and_then(|v| v.background()) {
                g.set_color(bg);
                let old = fuu::set_rendering_hints(g);
                fuu::paint_component_background(g, 0, 0, c.width(), c.height(), fuu::border_focus_width(c), arc);
                fuu::reset_rendering_hints(g, old);
            }
        }
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(b) = c.prop("viewportBorder").as_border() else { return };
        let Some(vp) = c.viewport() else { return };
        let i = b.border_insets(c);
        let v = vp.bounds();
        b.paint_border(c, g, v.x - i.left, v.y - i.top, v.width + i.width(), v.height + i.height());
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        // custom layout managers replace the default layout
        Some(c.layout().map_or_else(|| scroll::preferred_size(c), |l| l.preferred_layout_size(c)))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        Some(c.layout().map_or_else(|| scroll::minimum_size(c), |l| l.minimum_layout_size(c)))
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i16::MAX as i32, i16::MAX as i32))
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        // BasicScrollPaneUI.getBaseline()
        let Some(vp) = c.viewport() else { return -1 };
        let i = c.insets();
        let mut y = i.top;
        let mut h = h - i.height();
        let w = w - i.width();
        if let Some(ch) = c.scroll_part(COLUMN_HEADER).filter(|h| h.is_visible()) {
            let p = ch.preferred_size();
            if let Some(b) = ch.child(0).map(|v| v.baseline(p.width, p.height)).filter(|b| *b >= 0) {
                return y + b;
            }
            y += p.height;
            h -= p.height;
        }
        let vi = c.prop("viewportBorder").as_border().map(|b| b.border_insets(c)).unwrap_or_default();
        y += vi.top;
        h -= vi.height();
        let w = w - vi.width();
        // only for views with constant ascent
        let Some(v) = vp.child(0).filter(|v| matches!(v.kind(), Kind::List | Kind::Table | Kind::Tree | Kind::TextArea)) else { return -1 };
        if w > 0 && h > 0 {
            let p = v.preferred_size();
            let b = v.baseline(w.max(p.width), h.max(p.height));
            if b > 0 {
                return y + b;
            }
        }
        -1
    }
    fn layout(&self, c: Component) -> bool {
        match c.layout() {
            Some(l) => l.layout_container(c),
            None => {
                scroll::layout(c);
                adjust_layout(c);
            }
        }
        for k in [VIEWPORT, ROW_HEADER, COLUMN_HEADER] {
            if let Some(v) = c.scroll_part(k) {
                scroll::layout_viewport(v);
            }
        }
        scroll::keep_leading_position(c);
        scroll::sync_scroll_pane(c);
        true
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, new: &Value) {
        match name {
            SCROLL_BAR_SHOW_BUTTONS => {
                for b in [c.vertical_scroll_bar(), c.horizontal_scroll_bar()].into_iter().flatten() {
                    b.revalidate();
                    b.repaint();
                }
            }
            LOWER_LEFT_CORNER | LOWER_RIGHT_CORNER | UPPER_LEFT_CORNER | UPPER_RIGHT_CORNER => {
                // remove border from buttons added to corners
                if let Some(b) = new.as_object::<Component>().filter(|b| b.is_alive() && b.kind() == Kind::Button) {
                    let flat = b.border().is_some_and(|x| x.as_any().is::<FlatBorder>());
                    if flat && c.view().is_some_and(|v| v.kind() == Kind::Table) {
                        b.set_border(Some(std::rc::Rc::new(FlatEmptyBorder::new(Default::default()))));
                        b.set_focusable(false);
                    }
                }
            }
            OUTLINE => c.repaint(),
            _ => {}
        }
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        scroll::perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Wheel(w) => scroll::handle_wheel(c, w, FlatScrollPaneUI::is_smooth_scrolling(c)),
            Event::Key(k) => {
                let ks = k.key_stroke();
                let a = if c.is_left_to_right() { None } else { input_maps::lookup_action("ScrollPane.ancestorInputMap.RightToLeft", &ks) };
                a.or_else(|| input_maps::lookup_action("ScrollPane.ancestorInputMap", &ks)).is_some_and(|a| scroll::perform_action(c, &a))
            }
            _ => false,
        }
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("ScrollPane".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        if key == "focusWidth" || key == "arc" {
            let fw = value.as_int().unwrap_or_else(|| ui_manager::get_int("Component.focusWidth"));
            let arc = value.as_int().unwrap_or_else(|| ui_manager::get_int("ScrollPane.arc"));
            install_opaque(c, fw == 0 && arc == 0);
        }
        styling::apply_to_fields_or_border(&self.style_fields(), c, key, value)
    }
    fn styleable_infos(&self, c: Component) -> Vec<(String, &'static str)> {
        let mut v = styling::infos_chain(&self.style_fields());
        styling::add_border_infos(&mut v, c);
        v
    }
    fn styleable_value(&self, c: Component, key: &str) -> Option<Value> {
        styling::value_chain(&self.style_fields(), key).or_else(|| c.border().and_then(|b| b.styleable_value(key)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Delegate for viewports.
pub struct FlatViewportUI;

impl ComponentUI for FlatViewportUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "Viewport.");
        install_opaque(c, true);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        if let Some(v) = c.child(0) {
            if let Some(ui) = v.ui() {
                ui.paint_viewport(g, v, c);
            }
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        Some(scroll::viewport_preferred_size(c))
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(4, 4))
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i16::MAX as i32, i16::MAX as i32))
    }
    fn layout(&self, c: Component) -> bool {
        scroll::layout_viewport(c);
        true
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Bounds of the viewport border (`JScrollPane.getViewportBorderBounds()`).
pub fn viewport_border_bounds(c: Component) -> Rectangle {
    let i = c.prop("viewportBorder").as_border().map(|b| b.border_insets(c)).unwrap_or_default();
    let v = c.viewport().map(|v| v.bounds()).unwrap_or_default();
    Rectangle::new(v.x - i.left, v.y - i.top, v.width + i.width(), v.height + i.height())
}
