//! Port of `FlatProgressBarUI`.

use std::any::Any;
use std::cell::Cell;

use crate::defaults::value::Value;
use crate::graphics::shape::Shape;
use crate::graphics::Graphics2D;
use crate::laf::client_properties::{PROGRESS_BAR_LARGE_HEIGHT, PROGRESS_BAR_SQUARE};
use crate::ui::component::Component;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::FlatProgressBarUIStyle;
use crate::ui::styling::StyleFields;
use crate::ui::timer::Timer;
use crate::ui::{install_border, install_colors_and_font, install_opaque, with_ui, ComponentUI};
use crate::ui_manager;
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::ui_scale::{scale, scale_dimension};

/// Delegate for progress bars.
pub struct FlatProgressBarUI {
    pub s: FlatProgressBarUIStyle,
    animation_index: Cell<i32>,
    timer: Timer,
}

impl FlatProgressBarUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatProgressBarUI {
        FlatProgressBarUI { s: FlatProgressBarUIStyle::new(), animation_index: Cell::new(0), timer: Timer::new() }
    }

    /// Repaint interval (milliseconds) and number of animation frames.
    fn animation(&self) -> (i32, i32) {
        let mut interval = ui_manager::get_int("ProgressBar.repaintInterval");
        let mut cycle = ui_manager::get_int("ProgressBar.cycleTime");
        if interval <= 0 {
            interval = 100;
        }
        if interval > cycle {
            cycle = interval * 20;
        } else {
            // make cycle time a multiple of 2 * interval
            cycle = interval * ((cycle as f64) / (interval as f64 * 2.0)).ceil() as i32 * 2;
        }
        (interval, cycle / interval)
    }

    pub fn set_animation_index(&self, c: Component, i: i32) {
        self.animation_index.set(i);
        c.repaint();
    }

    fn update_animation(&self, c: Component) {
        if c.prop_bool("indeterminate") {
            if !self.timer.is_running() {
                let (interval, _) = self.animation();
                self.timer.start(interval as u64, Some(interval as u64), move || {
                    if c.is_alive() && c.is_showing() && c.window().is_some() {
                        with_ui::<FlatProgressBarUI, _>(c, |ui| {
                            let n = ui.animation().1;
                            ui.set_animation_index(c, (ui.animation_index.get() + 1) % n);
                        });
                    }
                });
            }
        } else {
            self.timer.stop();
            self.animation_index.set(0);
        }
    }

    /// Bounds of the moving box of an indeterminate progress bar.
    fn moving_box(&self, c: Component) -> Option<Rectangle> {
        let r = c.local_bounds().inset(c.insets());
        let frames = self.animation().1;
        let mut frame = self.animation_index.get();
        if frames / 2 <= 0 {
            return None;
        }
        if frame >= frames / 2 {
            frame = frames - frame;
        }
        let len = |avail: i32| (avail as f64 / 6.0).round() as i32;
        let pos = |max: i32| (2.0 * max as f64 / frames as f64 * frame as f64).round() as i32;
        Some(if c.is_horizontal() {
            let w = len(r.width);
            if w == 0 {
                return None;
            }
            Rectangle::new(r.x + pos(r.width - w), r.y, w, r.height)
        } else {
            let h = len(r.height);
            if h == 0 {
                return None;
            }
            // starts at bottom
            Rectangle::new(r.x, r.y + r.height - h - pos(r.height - h), r.width, h)
        })
    }

    fn paint_string(&self, g: &mut Graphics2D, c: Component, r: Rectangle, amount_full: i32) {
        let text = c.progress_string();
        let fm = c.font_metrics();
        let sw = fm.string_width(&text);
        let bg = ui_manager::get_color("ProgressBar.selectionBackground");
        let fg = ui_manager::get_color("ProgressBar.selectionForeground");
        let ltr = c.is_left_to_right();
        let boxr = if c.prop_bool("indeterminate") { Some(self.moving_box(c).unwrap_or_default()) } else { None };
        g.set_font(&c.font_or_default());
        let horizontal = c.is_horizontal();
        let (x, y, filled) = if horizontal {
            let filled = match boxr {
                Some(b) => Rectangle::new(b.x, r.y, b.width, r.height),
                None => Rectangle::new(if ltr { r.x } else { r.x + r.width - amount_full }, r.y, amount_full, r.height),
            };
            (r.x + r.width / 2 - sw / 2, r.y + (r.height + fm.ascent() - fm.leading() - fm.descent()) / 2, filled)
        } else {
            let filled = match boxr {
                Some(b) => Rectangle::new(r.x, b.y, r.width, b.height),
                None => Rectangle::new(r.x, r.y + r.height - amount_full, r.width, amount_full),
            };
            (r.x + (r.width - fm.ascent() + fm.leading() + fm.descent()) / 2, r.y + r.height / 2 - sw / 2, filled)
        };
        let draw = |g: &mut Graphics2D| {
            if horizontal {
                g.draw_string_i(&text, x, y);
            } else {
                g.save();
                g.translate_i(x, y);
                g.rotate(std::f32::consts::FRAC_PI_2);
                g.draw_string_i(&text, 0, 0);
                g.restore();
            }
        };
        if let Some(bg) = bg {
            g.set_color(bg);
            draw(g);
        }
        if let Some(fg) = fg {
            g.save();
            g.set_color(fg);
            g.clip_rect_i(filled.x, filled.y, filled.width, filled.height);
            draw(g);
            g.restore();
        }
    }
}

impl ComponentUI for FlatProgressBarUI {
    fn install_ui(&self, c: Component) {
        install_opaque(c, false);
        install_border(c, "ProgressBar.");
        install_colors_and_font(c, "ProgressBar.");
        self.update_animation(c);
    }
    fn uninstall_ui(&self, _c: Component) {
        self.timer.stop();
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            "indeterminate" => self.update_animation(c),
            PROGRESS_BAR_LARGE_HEIGHT | PROGRESS_BAR_SQUARE => {
                c.revalidate();
                c.repaint();
            }
            _ => {}
        }
    }

    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let insets = c.insets();
        let fm = c.font_metrics();
        let horizontal = c.is_horizontal();
        let string_painted = c.prop_bool("stringPainted");
        let inner = scale_dimension(if horizontal { self.s.horizontal_size.get() } else { self.s.vertical_size.get() }.unwrap_or_default());
        let mut d = inner;
        if string_painted {
            let sw = fm.string_width(&c.progress_string());
            let sh = fm.height() + fm.descent();
            if horizontal {
                d = Dimension::new(d.width.max(sw), d.height.max(sh));
            } else {
                d = Dimension::new(d.width.max(sh), d.height.max(sw));
            }
        }
        d = fuu::add_insets_dim(d, insets);
        if string_painted || c.client_property_bool(PROGRESS_BAR_LARGE_HEIGHT, self.s.large_height.get()) {
            // recalculate progress height/width to make it smaller
            if horizontal {
                d.height = (fm.height() + insets.height()).max(inner.height);
            } else {
                d.width = (fm.height() + insets.width()).max(inner.width);
            }
        }
        Some(d)
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        let d = c.preferred_size();
        Some(if c.is_horizontal() { Dimension::new(10, d.height) } else { Dimension::new(d.width, 10) })
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        let d = c.preferred_size();
        let max = i16::MAX as i32;
        Some(if c.is_horizontal() { Dimension::new(max, d.height) } else { Dimension::new(d.width, max) })
    }

    fn baseline(&self, c: Component, _w: i32, h: i32) -> i32 {
        if !c.prop_bool("stringPainted") || !c.is_horizontal() {
            return -1;
        }
        let (i, fm) = (c.insets(), c.font_metrics());
        i.top + (h - i.height() + fm.ascent() - fm.leading() - fm.descent()) / 2
    }

    fn update(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            fuu::paint_parent_background(g, c);
        }
        self.paint(g, c);
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let i: Insets = c.insets();
        let r = c.local_bounds().inset(i);
        if r.is_empty() {
            return;
        }
        let horizontal = c.is_horizontal();
        let arc = if c.client_property_bool(PROGRESS_BAR_SQUARE, self.s.square.get()) {
            0
        } else {
            scale(self.s.arc.get()).min(if horizontal { r.height } else { r.width })
        } as f32;
        let old = fuu::set_rendering_hints(g);
        let rr = |r: Rectangle| Shape::round_rect(r.x as f32, r.y as f32, r.width as f32, r.height as f32, arc, arc);

        // paint track
        let track = rr(r);
        if let Some(bg) = c.background() {
            g.set_color(bg);
            g.fill(&track);
        }

        // paint progress
        let mut amount_full = 0;
        let fg = c.foreground().unwrap_or_default();
        g.set_color(fg);
        if c.prop_bool("indeterminate") {
            if let Some(b) = self.moving_box(c) {
                g.fill(&rr(b));
            }
        } else {
            amount_full = ((if horizontal { r.width } else { r.height }) as f64 * c.percent_complete()).round() as i32;
            let p = if horizontal {
                Rectangle::new(if c.is_left_to_right() { r.x } else { r.x + r.width - amount_full }, r.y, amount_full, r.height)
            } else {
                Rectangle::new(r.x, r.y + r.height - amount_full, r.width, amount_full)
            };
            if amount_full > 0 {
                if amount_full < (if horizontal { r.height } else { r.width }) {
                    // straight side of progress may be outside of the rounded track
                    g.save();
                    g.clip(&track);
                    g.fill(&rr(p));
                    g.restore();
                } else {
                    g.fill(&rr(p));
                }
            }
        }
        fuu::reset_rendering_hints(g, old);
        if c.prop_bool("stringPainted") {
            self.paint_string(g, c, r, amount_full);
        }
    }

    fn style_type(&self, _c: Component) -> Option<String> {
        Some("ProgressBar".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
