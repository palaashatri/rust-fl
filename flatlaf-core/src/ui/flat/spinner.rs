//! Spinners (port of `FlatSpinnerUI`).

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use super::arrow_button::{with_arrow, ArrowStyle, FlatArrowButtonUI, DEFAULT_ARROW_WIDTH};
use crate::defaults::value::Value;
use crate::graphics::{Graphics2D, Paint};
use crate::laf::client_properties::*;
use crate::laf::input_maps;
use crate::swing::spinner::{self, EDITOR};
use crate::ui::border::EmptyBorder;
use crate::ui::component::Component;
use crate::ui::event::Event;
use crate::ui::flat_ui_utils::{self as fuu, NORTH, SOUTH};
use crate::ui::styles::FlatSpinnerUIStyle;
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::{install_border, install_colors_and_font, install_opaque, timer, ComponentUI};
use crate::util::color::Color;
use crate::util::color_functions::java_round;
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::ui_scale::{scale, scale_f, scale_insets};

const NEXT: &str = "Next";
const PREVIOUS: &str = "Previous";
const MAC_STEPPER_WIDTH: i32 = 15;
const MAC_STEPPER_GAP: i32 = 3;

/// Delegate for spinners.
pub struct FlatSpinnerUI {
    pub s: FlatSpinnerUIStyle,
    next_button: Cell<Option<Component>>,
    previous_button: Cell<Option<Component>>,
}

/// Starts auto-repeat while an arrow button is pressed.
fn auto_repeat(b: Component, timer: &Rc<Cell<Option<u64>>>, pressed: bool, f: impl Fn() + 'static) {
    if let Some(t) = timer.take() {
        timer::stop(t);
    }
    if pressed {
        f();
        let t2 = timer.clone();
        timer.set(Some(timer::start(300, Some(60), move || {
            if b.is_alive() && with_arrow(b, |a| a.pressed.get()) == Some(true) {
                f();
            } else if let Some(t) = t2.take() {
                timer::stop(t);
            }
        })));
    }
}

impl FlatSpinnerUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatSpinnerUI {
        FlatSpinnerUI { s: FlatSpinnerUIStyle::new(), next_button: Cell::new(None), previous_button: Cell::new(None) }
    }
    fn is_mac_style(&self) -> bool {
        self.s.button_style.get().as_deref() == Some("mac")
    }
    fn button(&self) -> Option<Component> {
        self.next_button.get().or(self.previous_button.get())
    }

    fn create_arrow_button(&self, c: Component, direction: i32) {
        let ui = FlatArrowButtonUI::new(direction, ArrowStyle::default());
        let next = direction == NORTH;
        let timer: Rc<Cell<Option<u64>>> = Rc::default();
        *ui.on_press.borrow_mut() = Some(Rc::new(move |b, pressed| {
            if pressed {
                // focus editor
                if let Some(e) = spinner::editor_text_field(c).filter(|e| !e.has_focus()) {
                    e.request_focus();
                }
            }
            auto_repeat(b, &timer, pressed, move || {
                if c.is_alive() {
                    spinner::step(c, next);
                }
            });
        }));
        let b = ui.into_component();
        b.set_name(Some(if next { "Spinner.nextButton" } else { "Spinner.previousButton" }));
        b.set_enabled(c.is_enabled());
        c.add_with(b, Value::str(if next { NEXT } else { PREVIOUS }));
        if next { &self.next_button } else { &self.previous_button }.set(Some(b));
    }

    fn update_arrow_buttons_style(&self) {
        let mac = self.is_mac_style();
        for b in [self.next_button.get(), self.previous_button.get()].into_iter().flatten() {
            with_arrow(b, |a| {
                *a.style.borrow_mut() = ArrowStyle {
                    arrow_type: self.s.arrow_type.get(),
                    foreground: self.s.button_arrow_color.get(),
                    disabled_foreground: self.s.button_disabled_arrow_color.get(),
                    hover_foreground: self.s.button_hover_arrow_color.get(),
                    pressed_foreground: self.s.button_pressed_arrow_color.get(),
                    ..ArrowStyle::default()
                };
                a.arrow_width.set(if mac { 7 } else { DEFAULT_ARROW_WIDTH });
                a.arrow_thickness.set(if mac { 1.5 } else { 1.0 });
                a.y_offset.set(if mac {
                    0.0
                } else if a.direction.get() == NORTH {
                    1.25
                } else {
                    -1.25
                });
                a.round_border_auto_x_offset.set(!mac);
            });
        }
    }

    fn update_editor(&self, c: Component) {
        if let Some(e) = c.spinner_editor() {
            e.set_opaque(false);
        }
        let Some(tf) = spinner::editor_text_field(c) else { return };
        tf.set_opaque(false);
        // remove border from text field
        // (use non-UIResource border to avoid that it is replaced when updating UI of editor)
        if tf.border_prop().ui_resource && !crate::ui_manager::get_bool("Spinner.editorBorderPainted") {
            tf.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
        }
        // update alignment
        if let Some(a) = crate::ui_manager::get("Spinner.editorAlignment").as_int() {
            tf.set_prop("horizontalAlignment", a);
        }
        // update padding
        tf.put_client_property(TEXT_FIELD_PADDING, self.s.padding.get().map(Value::Insets).unwrap_or(Value::Null));
        // update colors: use non-UIResource colors because otherwise text field may use its own colors
        tf.set_foreground(self.foreground(c, true));
        tf.set_prop("disabledTextColor", self.foreground(c, false).map(Value::color).unwrap_or(Value::Null));
    }

    fn background(&self, c: Component, enabled: bool) -> Option<Color> {
        if !enabled {
            return self.s.disabled_background.color();
        }
        // always use background color explicitly set by application
        let bg = c.background_prop();
        if bg.value.is_some() && !bg.ui_resource && !styling::is_styled(c, "background") {
            return bg.value;
        }
        if self.s.focused_background.is_some() && is_permanent_focus_owner(c) {
            return self.s.focused_background.color();
        }
        c.background()
    }
    fn foreground(&self, c: Component, enabled: bool) -> Option<Color> {
        if enabled {
            c.foreground()
        } else {
            self.s.disabled_foreground.color()
        }
    }
}

/// `FlatSpinnerUI.isPermanentFocusOwner()`
pub fn is_permanent_focus_owner(c: Component) -> bool {
    fuu::is_permanent_focus_owner(c) || spinner::editor_text_field(c).is_some_and(fuu::is_permanent_focus_owner)
}

impl ComponentUI for FlatSpinnerUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "Spinner.");
        install_border(c, "Spinner.");
        install_opaque(c, false);
        self.create_arrow_button(c, NORTH);
        self.create_arrow_button(c, SOUTH);
        spinner::create_editor(c);
        self.update_editor(c);
        self.update_arrow_buttons_style();
    }
    fn uninstall_ui(&self, _c: Component) {
        for b in [self.next_button.take(), self.previous_button.take()].into_iter().flatten() {
            b.dispose();
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        let focus_width = fuu::border_focus_width(c);
        let arc = fuu::border_arc(c);
        // fill background if opaque to avoid garbage if user sets opaque to true
        if c.is_opaque() && (focus_width > 0.0 || arc > 0.0) {
            fuu::paint_parent_background(g, c);
        }
        let old = fuu::set_rendering_hints(g);
        let (width, height) = (c.width(), c.height());
        let enabled = c.is_enabled();
        let ltr = c.is_left_to_right();
        let mac = self.is_mac_style();
        let mac_width = self.mac_style_buttons_width(c).unwrap_or(0);
        // paint background
        if let Some(bg) = self.background(c, enabled) {
            g.set_color(bg);
            fuu::paint_component_background(g, if ltr { 0 } else { mac_width }, 0, width - mac_width, height, focus_width, arc);
        }
        // paint arrow buttons background
        let button = self.button().filter(|_| self.s.button_style.get().as_deref() != Some("none"));
        if let Some(b) = button {
            let (arrow_x, arrow_width) = (b.x(), b.width());
            let sep = if enabled { self.s.button_separator_color.color() } else { self.s.button_disabled_separator_color.color() };
            let lw = scale_f(self.s.button_separator_width.get());
            if mac {
                let i = c.insets();
                let line = java_round(fuu::border_line_width(c));
                let (bx, by) = (arrow_x, i.top - line);
                let (bw, bh) = (arrow_width, height - i.height() + line * 2);
                // buttons border and background
                fuu::paint_outlined_component(g, bx, by, bw, bh, 0.0, 0.0, 0.0, lw, scale_f(12.0), None, sep.map(Paint::Color), self.s.button_background.color().map(Paint::Color));
                // separator between buttons
                if let Some(sep) = sep {
                    let t = scale(1);
                    g.set_color(sep);
                    g.fill_rect_f(bx as f32 + lw, by as f32 + (bh - t) as f32 / 2.0, bw as f32 - lw * 2.0, t as f32);
                }
            } else {
                // paint buttons background
                if let Some(bg) = self.s.button_background.color().filter(|_| enabled) {
                    g.save();
                    g.set_color(bg);
                    if ltr {
                        g.clip_rect_i(arrow_x, 0, width - arrow_x, height);
                    } else {
                        g.clip_rect_i(0, 0, arrow_x + arrow_width, height);
                    }
                    fuu::paint_component_background(g, 0, 0, width, height, focus_width, arc);
                    g.restore();
                }
                // paint vertical line between value and arrow buttons
                if let Some(sep) = sep.filter(|_| lw > 0.0) {
                    g.set_color(sep);
                    let lx = if ltr { arrow_x as f32 } else { (arrow_x + arrow_width) as f32 - lw };
                    g.fill_rect_f(lx, focus_width, lw, height as f32 - 1.0 - focus_width * 2.0);
                }
            }
        }
        self.paint(g, c);
        fuu::reset_rendering_hints(g, old);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let i = c.insets();
        let p = self.s.padding.get().map(scale_insets).unwrap_or_default();
        let e = c.spinner_editor().map(|e| e.preferred_size()).unwrap_or_default();
        // the arrows width is the same as the inner height so that the arrows area is square
        let min = fuu::minimum_width(c, self.s.minimum_width.get());
        let inner = e.height + p.height();
        let fw = fuu::border_focus_width(c);
        Some(Dimension::new((i.width() + e.width + p.width() + inner).max(scale(min) + java_round(fw * 2.0)), i.height() + inner))
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        let i = c.insets();
        let b = c.spinner_editor().map(|e| e.baseline(w - i.width(), h - i.height())).unwrap_or(-1);
        if b >= 0 {
            i.top + b
        } else {
            -1
        }
    }
    fn layout(&self, c: Component) -> bool {
        let r = c.local_bounds().inset(c.insets());
        let editor = c.spinner_editor();
        if self.button().is_none() {
            if let Some(e) = editor {
                e.set_bounds(r);
            }
            return true;
        }
        let mut er = r;
        let mut br = r;
        // limit buttons width to height of a raw spinner (without insets)
        let p = self.s.padding.get().unwrap_or_default();
        let max_width = c.font_metrics().height() + scale(p.top) + scale(p.bottom);
        let min_width = max_width * 3 / 4;
        // make button area square (except if width is limited)
        let mac = self.is_mac_style();
        let gap = if mac { scale(MAC_STEPPER_GAP) } else { 0 };
        let pref = if mac { scale(MAC_STEPPER_WIDTH) } else { br.height };
        let bw = pref.max(min_width).min(max_width);
        br.width = bw;
        er.width -= bw + gap;
        let ltr = c.is_left_to_right();
        if ltr {
            br.x += er.width + gap;
        } else {
            er.x += bw + gap;
        }
        // in mac button style increase buttons height and move to the right to fill outer border
        if mac {
            let line = java_round(fuu::border_line_width(c));
            if line > 0 {
                br.x += if ltr { line } else { -line };
                br.y -= line;
                br.height += line * 2;
            }
        }
        if let Some(e) = editor {
            e.set_bounds(er);
        }
        let nh = br.height / 2 + br.height % 2;
        if let Some(b) = self.next_button.get() {
            b.set_bounds(Rectangle::new(br.x, br.y, br.width, nh));
        }
        if let Some(b) = self.previous_button.get() {
            // for precise layout of arrows, the "next" and "previous" button heights are equal
            b.set_bounds(Rectangle::new(br.x, br.y + br.height - nh, br.width, nh));
        }
        true
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            "foreground" | "editor" => self.update_editor(c),
            "enabled" => {
                for x in c.children() {
                    x.set_enabled(c.is_enabled());
                    if x.layout_constraints().is_some_and(|k| k.as_str() == Some(EDITOR)) {
                        for y in x.children() {
                            y.set_enabled(c.is_enabled());
                        }
                    }
                }
                self.update_editor(c);
            }
            "font" => {
                // use font of the spinner for the editor
                if let Some(tf) = spinner::editor_text_field(c).filter(|t| t.font_prop().ui_resource) {
                    tf.set_font_ex(c.font(), true);
                }
            }
            "componentOrientation" => {
                if let Some(e) = c.spinner_editor() {
                    e.set_left_to_right(c.is_left_to_right());
                }
            }
            COMPONENT_ROUND_RECT | OUTLINE => c.repaint(),
            MINIMUM_WIDTH => c.revalidate(),
            _ => {}
        }
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Key(k) => match input_maps::lookup_action("Spinner.ancestorInputMap", &k.key_stroke()).as_deref() {
                Some("increment") => {
                    spinner::step(c, true);
                    true
                }
                Some("decrement") => {
                    spinner::step(c, false);
                    true
                }
                _ => false,
            },
            Event::Focus(f) => {
                if f.gained {
                    if let Some(tf) = spinner::editor_text_field(c) {
                        tf.request_focus();
                    }
                }
                false
            }
            _ => false,
        }
    }
    fn mac_style_buttons_width(&self, _c: Component) -> Option<i32> {
        (self.is_mac_style() && self.button().is_some()).then(|| scale(MAC_STEPPER_GAP) + scale(MAC_STEPPER_WIDTH))
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("Spinner".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        styling::apply_to_fields_or_border(&self.style_fields(), c, key, value)
    }
    fn style_applied(&self, c: Component) {
        self.update_editor(c);
        self.update_arrow_buttons_style();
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
