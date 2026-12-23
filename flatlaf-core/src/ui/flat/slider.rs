//! Port of `FlatSliderUI`.

use std::any::Any;
use std::cell::Cell;

use crate::defaults::value::{UIColor, Value};
use crate::graphics::shape::{Path2D, Shape};
use crate::graphics::Graphics2D;
use crate::laf::input_maps::lookup_action;
use crate::swing::range;
use crate::ui::component::Component;
use crate::ui::event::{Event, KeyEventKind, MouseEvent, MouseEventKind};
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::FlatSliderUIStyle;
use crate::ui::styling::{self, StyleFields};
use crate::ui::timer::Timer;
use crate::ui::{install_border, install_colors_and_font, install_opaque, with_ui, ComponentUI};
use crate::ui_manager;
use crate::util::color::Color;
use crate::util::color_functions::java_round;
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::hidpi;
use crate::util::ui_scale::{scale, scale_dimension, scale_f};

/// Delegate for sliders.
pub struct FlatSliderUI {
    pub s: FlatSliderUIStyle,
    thumb_hover: Cell<bool>,
    thumb_pressed: Cell<bool>,
    drag_offset: Cell<Option<i32>>,
    /// exact thumb position while dragging
    drag_pos: Cell<Option<i32>>,
    mouse: Cell<(i32, i32)>,
    last_value: Cell<i32>,
    timer: Timer,
}

/// Bounds of the parts of a slider.
#[derive(Clone, Copy, Debug, Default)]
pub struct SliderLayout {
    pub track: Rectangle,
    pub ticks: Rectangle,
    pub labels: Rectangle,
    pub thumb: Rectangle,
}

fn draw_inverted(c: Component) -> bool {
    let inv = c.prop_bool("inverted");
    if c.is_horizontal() && !c.is_left_to_right() {
        !inv
    } else {
        inv
    }
}

fn tick_spacing(c: Component) -> i32 {
    let minor = c.prop_int("minorTickSpacing");
    if minor > 0 {
        minor
    } else {
        c.prop_int("majorTickSpacing").max(0)
    }
}

/// Color for the slider state.
#[allow(clippy::too_many_arguments)]
pub fn state_color(c: Component, hover: bool, pressed: bool, enabled: Option<UIColor>, disabled: Option<UIColor>, focused: Option<UIColor>, hover_color: Option<UIColor>, pressed_color: Option<UIColor>) -> Option<UIColor> {
    if disabled.is_some() && !c.is_enabled() {
        return disabled;
    }
    if pressed_color.is_some() && pressed {
        return pressed_color;
    }
    if hover_color.is_some() && hover {
        return hover_color;
    }
    if focused.is_some() && fuu::is_permanent_focus_owner(c) {
        return focused;
    }
    enabled
}

/// `FlatSliderUI.createRoundThumbShape()`
pub fn create_round_thumb_shape(x: f32, y: f32, w: f32, h: f32, arc: f32) -> Shape {
    let arc = arc.min(w.min(h));
    if arc <= 0.0 {
        Shape::rect(x, y, w, h)
    } else if w == h && arc == w {
        Shape::ellipse(x, y, w, h)
    } else {
        Shape::round_rect(x, y, w, h, arc, arc)
    }
}

/// `FlatSliderUI.createDirectionalThumbShape()`
pub fn create_directional_thumb_shape(x: f32, y: f32, w: f32, h: f32, arc: f32) -> Shape {
    let wh = w / 2.0;
    let mut p = Path2D::new();
    p.move_to(x + wh, y + h);
    p.line_to(x, y + (h - wh));
    p.line_to(x, y + arc);
    p.quad_to(x, y, x + arc, y);
    p.line_to(x + (w - arc), y);
    p.quad_to(x + w, y, x + w, y + arc);
    p.line_to(x + w, y + (h - wh));
    p.close();
    Shape::Path(p)
}

/// Colors and sizes used to paint a thumb.
#[derive(Clone, Copy, Debug)]
pub struct ThumbPaint {
    pub round: bool,
    pub color: Color,
    pub border_color: Option<Color>,
    pub focused_color: Option<Color>,
    pub border_width: f32,
    pub focus_width: f32,
    pub arc: f32,
}

/// Paints the slider thumb (`FlatSliderUI.paintThumb()`).
pub fn paint_thumb(g: &mut Graphics2D, c: Component, r: Rectangle, t: ThumbPaint) {
    let sf = hidpi::system_scale_factor(g);
    if sf != sf.floor() {
        // paint at scale 1x to avoid clipping on right and bottom edges at 125%, 150% or 175%
        hidpi::paint_at_scale_1x(g, r.x, r.y, r.width, r.height, &mut |g, x, y, w, h, f| {
            let f = f as f32;
            paint_thumb_impl(g, c, Rectangle::new(x, y, w, h), ThumbPaint { border_width: t.border_width * f, focus_width: t.focus_width * f, arc: t.arc * f, ..t });
        });
        return;
    }
    paint_thumb_impl(g, c, r, t);
}

fn paint_thumb_impl(g: &mut Graphics2D, c: Component, r: Rectangle, t: ThumbPaint) {
    let fw = java_round(scale_f(t.focus_width));
    let (tx, ty) = ((r.x + fw) as f32, (r.y + fw) as f32);
    let (mut tw, mut th) = ((r.width - fw - fw) as f32, (r.height - fw - fw) as f32);
    let focused = fuu::is_permanent_focus_owner(c);
    let fw = fw as f32;
    let lw = scale_f(t.border_width);
    if t.round {
        let arc = scale_f(t.arc).max(0.0).min(tw.min(th));
        // paint thumb focus border
        if let (true, Some(f)) = (focused, t.focused_color) {
            g.set_color(f);
            g.fill(&create_round_thumb_shape(r.x as f32, r.y as f32, r.width as f32, r.height as f32, arc + fw + fw));
        }
        if let Some(b) = t.border_color {
            // paint thumb border and background
            g.set_color(b);
            g.fill(&create_round_thumb_shape(tx, ty, tw, th, arc));
            g.set_color(t.color);
            g.fill(&create_round_thumb_shape(tx + lw, ty + lw, tw - lw - lw, th - lw - lw, arc - lw - lw));
        } else {
            g.set_color(t.color);
            g.fill(&create_round_thumb_shape(tx, ty, tw, th, arc));
        }
        return;
    }
    g.save();
    g.translate_i(r.x, r.y);
    if !c.is_horizontal() {
        if c.is_left_to_right() {
            g.translate_i(0, r.height);
            g.rotate(270f32.to_radians());
        } else {
            g.translate_i(r.width, 0);
            g.rotate(90f32.to_radians());
        }
        // rotate thumb width/height
        std::mem::swap(&mut tw, &mut th);
    }
    if let (true, Some(f)) = (focused, t.focused_color) {
        g.set_color(f);
        g.fill(&create_directional_thumb_shape(0.0, 0.0, tw + fw + fw, th + fw + fw + fw * 0.4142, fw));
    }
    if let Some(b) = t.border_color {
        g.set_color(b);
        g.fill(&create_directional_thumb_shape(fw, fw, tw, th, 0.0));
        g.set_color(t.color);
        g.fill(&create_directional_thumb_shape(fw + lw, fw + lw, tw - lw - lw, th - lw - lw - lw * 0.4142, 0.0));
    } else {
        g.set_color(t.color);
        g.fill(&create_directional_thumb_shape(fw, fw, tw, th, 0.0));
    }
    g.restore();
}

/// Size of the thumb including focus border.
pub fn calc_thumb_size(c: Component, thumb_size: Dimension, focus_width: i32) -> Dimension {
    let fw = scale(focus_width);
    let w = scale(thumb_size.width) + fw + fw;
    let h = scale(thumb_size.height) + fw + fw;
    if c.is_horizontal() {
        Dimension::new(w, h)
    } else {
        Dimension::new(h, w)
    }
}

impl FlatSliderUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatSliderUI {
        let s = FlatSliderUIStyle::new();
        if s.thumb_size.get().is_none() {
            let w = ui_manager::get_int("Slider.thumbWidth");
            s.thumb_size.set(Some(Dimension::new(w, w)));
        }
        FlatSliderUI {
            s,
            thumb_hover: Cell::new(false),
            thumb_pressed: Cell::new(false),
            drag_offset: Cell::new(None),
            drag_pos: Cell::new(None),
            mouse: Cell::new((0, 0)),
            last_value: Cell::new(0),
            timer: Timer::new(),
        }
    }

    fn thumb_size(&self, c: Component) -> Dimension {
        calc_thumb_size(c, self.s.thumb_size.get().unwrap_or_default(), self.s.focus_width.get())
    }
    fn focus_insets(&self) -> Insets {
        ui_manager::get_insets("Slider.focusInsets").unwrap_or(Insets::uniform(2))
    }
    fn tick_length(&self) -> i32 {
        scale(8)
    }
    /// A round thumb is painted if there are no ticks and no labels.
    pub fn is_round_thumb(&self, c: Component) -> bool {
        !c.prop_bool("paintTicks") && !c.prop_bool("paintLabels")
    }

    /// Computes the bounds of all parts for the given slider size.
    pub fn layout_parts(&self, c: Component, size: Dimension) -> SliderLayout {
        let horizontal = c.is_horizontal();
        let ltr = c.is_left_to_right();
        let content = Rectangle::from_size(size).inset(c.insets()).inset(self.focus_insets());
        let ts = self.thumb_size(c);
        let labels = if c.prop_bool("paintLabels") { range::slider_labels(c) } else { Vec::new() };
        let lsize = |f: fn(Dimension) -> i32| labels.iter().map(|(_, l)| f(l.preferred_size())).max().unwrap_or(0);
        let label_len = if horizontal { lsize(|d| d.height) } else { lsize(|d| d.width) };

        // space at the ends of the track
        let mut buffer = if horizontal { ts.width / 2 } else { ts.height / 2 };
        if !labels.is_empty() {
            let end = |v: Option<&(i32, Component)>| v.map(|(_, l)| if horizontal { l.width() } else { l.height() }).unwrap_or(0);
            let hi = end(labels.iter().max_by_key(|(v, _)| *v));
            let lo = end(labels.iter().min_by_key(|(v, _)| *v));
            buffer = buffer.max(hi.max(lo) / 2);
        }

        let tick_len = if c.prop_bool("paintTicks") { self.tick_length() } else { 0 };
        let mut l = SliderLayout::default();
        if horizontal {
            let spacing = ts.height + tick_len + label_len;
            l.track = Rectangle::new(content.x + buffer, content.y + (content.height - spacing - 1) / 2, content.width - buffer * 2, ts.height);
            l.ticks = Rectangle::new(l.track.x, l.track.y + l.track.height, l.track.width, tick_len);
            l.labels = Rectangle::new(l.ticks.x - buffer, l.ticks.y + l.ticks.height, l.ticks.width + buffer * 2, label_len);
        } else {
            let spacing = if ltr { ts.width + tick_len + label_len } else { ts.width - tick_len - label_len };
            l.track = Rectangle::new(content.x + (content.width - spacing - 1) / 2, content.y + buffer, ts.width, content.height - buffer * 2);
            l.ticks = Rectangle::new(if ltr { l.track.right() } else { l.track.x - tick_len }, l.track.y, tick_len, l.track.height);
            l.labels = Rectangle::new(if ltr { l.ticks.right() } else { l.ticks.x - label_len }, l.ticks.y - buffer, label_len, l.ticks.height + buffer * 2);
        }

        // thumb
        let pos = self.position_for_value(c, &l, c.value());
        l.thumb = if horizontal {
            Rectangle::new(self.drag_pos.get().unwrap_or(pos - ts.width / 2), l.track.y, ts.width, ts.height)
        } else {
            Rectangle::new(l.track.x, self.drag_pos.get().unwrap_or(pos - ts.height / 2), ts.width, ts.height)
        };
        l
    }
    fn parts(&self, c: Component) -> SliderLayout {
        self.layout_parts(c, c.size())
    }

    pub fn position_for_value(&self, c: Component, l: &SliderLayout, value: i32) -> i32 {
        let r = c.range();
        let (start, len) = if c.is_horizontal() { (l.track.x, l.track.width) } else { (l.track.y, l.track.height) };
        let end = start + len - 1;
        let ppv = len as f64 / (r.max as f64 - r.min as f64);
        let rnd = |v: f64| (v + 0.5).floor() as i32;
        let inv = draw_inverted(c);
        let from_min = rnd(ppv * (value as f64 - r.min as f64));
        let p = if c.is_horizontal() {
            if inv {
                end - from_min
            } else {
                start + from_min
            }
        } else if inv {
            start + from_min
        } else {
            start + rnd(ppv * (r.max as f64 - value as f64))
        };
        p.max(start).min(end)
    }
    /// Slider value for a mouse position.
    pub fn value_for_position(&self, c: Component, l: &SliderLayout, pos: i32) -> i32 {
        let r = c.range();
        let (start, len) = if c.is_horizontal() { (l.track.x, l.track.width) } else { (l.track.y, l.track.height) };
        // value grows from start to end of track?
        let ascending = c.is_horizontal() != draw_inverted(c);
        if pos <= start {
            return if ascending { r.min } else { r.max };
        }
        if pos >= start + len - 1 {
            return if ascending { r.max } else { r.min };
        }
        let d = ((pos - start) as f64 * ((r.max as f64 - r.min as f64) / len as f64) + 0.5).floor() as i32;
        if ascending {
            r.min + d
        } else {
            r.max - d
        }
    }

    /// Moves the value to the nearest tick.
    fn snap(&self, c: Component) {
        let spacing = tick_spacing(c);
        if !c.prop_bool("snapToTicks") || spacing == 0 {
            return;
        }
        let r = c.range();
        if (r.value - r.min) % spacing != 0 {
            let temp = (r.value - r.min) as f32 / spacing as f32;
            let mut tick = java_round(temp);
            if temp - temp.trunc() == 0.5 && r.value < self.last_value.get() {
                tick -= 1;
            }
            c.set_value(r.min + tick * spacing);
        }
    }

    fn scroll(&self, c: Component, direction: i32, block: bool) {
        let r = c.range();
        let mut inc = 1;
        let spacing = tick_spacing(c);
        let snap = c.prop_bool("snapToTicks");
        if block {
            inc = ((r.max - r.min) / 10).max(1);
            if snap {
                inc = inc.max(spacing);
            }
        } else if snap {
            inc = spacing.max(1);
        }
        c.set_value(r.value.saturating_add(inc * direction));
    }

    /// Performs an action of the input map.
    pub fn perform_action(&self, c: Component, action: &str) -> bool {
        let r = c.range();
        let inv = c.prop_bool("inverted");
        let d = if inv { -1 } else { 1 };
        match action {
            "positiveUnitIncrement" => self.scroll(c, d, false),
            "negativeUnitIncrement" => self.scroll(c, -d, false),
            "positiveBlockIncrement" => self.scroll(c, d, true),
            "negativeBlockIncrement" => self.scroll(c, -d, true),
            "minScroll" => c.set_value(if inv { r.max } else { r.min }),
            "maxScroll" => c.set_value(if inv { r.min } else { r.max }),
            _ => return false,
        }
        true
    }

    fn set_thumb_hover(&self, c: Component, v: bool) {
        if self.thumb_hover.replace(v) != v {
            c.repaint();
        }
    }
    fn set_thumb_pressed(&self, c: Component, v: bool) {
        if self.thumb_pressed.replace(v) != v {
            c.repaint();
        }
    }
    fn over_thumb(&self, c: Component, m: &MouseEvent) -> bool {
        c.is_enabled() && self.parts(c).thumb.contains(m.x, m.y)
    }

    fn drag_to(&self, c: Component, m: &MouseEvent) {
        let Some(offset) = self.drag_offset.get() else { return };
        c.set_value_adjusting(true);
        let l = self.parts(c);
        let horizontal = c.is_horizontal();
        let r = c.range();
        let (pos, half, start, end) = if horizontal {
            (m.x, l.thumb.width / 2, l.track.x, l.track.right() - 1)
        } else {
            (m.y, l.thumb.height / 2, l.track.y, l.track.bottom() - 1)
        };
        let max_pos = self.position_for_value(c, &l, r.max - r.extent);
        let ascending = horizontal != draw_inverted(c);
        let (start, end) = if ascending { (start, max_pos.min(end)) } else { (max_pos.max(start), end) };
        let p = (pos - offset).max(start - half).min(end - half);
        c.set_value(self.value_for_position(c, &l, p + half));
        // show thumb at mouse location if not snapping while dragging
        let snapping = c.prop_bool("snapToTicks") && !ui_manager::get_bool("Slider.snapToTicksOnReleased");
        self.drag_pos.set(if snapping { None } else { Some(p) });
        c.repaint();
    }

    fn handle_mouse(&self, c: Component, m: &MouseEvent) -> bool {
        self.mouse.set((m.x, m.y));
        match m.kind {
            MouseEventKind::Entered | MouseEventKind::Moved => {
                self.set_thumb_hover(c, self.over_thumb(c, m));
                false
            }
            MouseEventKind::Exited => {
                self.set_thumb_hover(c, false);
                false
            }
            MouseEventKind::Pressed => {
                self.set_thumb_pressed(c, self.over_thumb(c, m));
                if !c.is_enabled() {
                    return true;
                }
                c.request_focus();
                if ui_manager::get_bool("Slider.onlyLeftMouseButtonDrag") && !m.is_left() {
                    return true;
                }
                let l = self.parts(c);
                let horizontal = c.is_horizontal();
                if l.thumb.contains(m.x, m.y) {
                    self.drag_offset.set(Some(if horizontal { m.x - l.thumb.x } else { m.y - l.thumb.y }));
                    return true;
                }
                if ui_manager::get_bool("Slider.scrollOnTrackClick") {
                    if !m.is_left() {
                        return true;
                    }
                    c.set_value_adjusting(true);
                    let before = if horizontal { m.x < l.thumb.x } else { m.y < l.thumb.y };
                    let ascending = horizontal != draw_inverted(c);
                    let dir = if before == ascending { -1 } else { 1 };
                    self.scroll(c, dir, true);
                    self.timer.start(300, Some(100), move || {
                        with_ui::<FlatSliderUI, _>(c, |ui| {
                            let l = ui.parts(c);
                            let (x, y) = ui.mouse.get();
                            let p = if horizontal { x } else { y };
                            let (a, b) = if horizontal { (l.thumb.x, l.thumb.right()) } else { (l.thumb.y, l.thumb.bottom()) };
                            if if before { p < a } else { p >= b } {
                                ui.scroll(c, dir, true);
                            } else {
                                ui.timer.stop();
                            }
                        });
                    });
                    return true;
                }
                // move the center of the thumb to the mouse location and start dragging
                self.drag_offset.set(Some(if horizontal { l.thumb.width / 2 } else { l.thumb.height / 2 }));
                self.drag_to(c, m);
                self.set_thumb_pressed(c, true);
                true
            }
            MouseEventKind::Dragged => {
                if c.is_enabled() {
                    self.drag_to(c, m);
                }
                true
            }
            MouseEventKind::Released => {
                self.set_thumb_pressed(c, false);
                self.timer.stop();
                self.drag_offset.set(None);
                self.drag_pos.set(None);
                if c.is_enabled() {
                    self.snap(c);
                    c.set_value_adjusting(false);
                }
                c.repaint();
                true
            }
            _ => false,
        }
    }

    pub fn track_value_color(&self, c: Component) -> Option<Color> {
        // use foreground color if set
        if self.is_foreground_changed(c) {
            c.foreground()
        } else {
            self.s.track_value_color.color()
        }
    }
    pub fn is_foreground_changed(&self, c: Component) -> bool {
        !c.foreground_prop().is_replaceable() || styling::is_styled(c, "foreground")
    }
    pub fn is_background_changed(&self, c: Component) -> bool {
        !c.background_prop().is_replaceable() || styling::is_styled(c, "background")
    }

    fn paint_track(&self, g: &mut Graphics2D, c: Component, l: &SliderLayout) {
        let enabled = c.is_enabled();
        let tw = scale_f(self.s.track_width.get() as f32);
        let arc = scale_f(self.s.track_arc.get() as f32).max(0.0).min(tw);
        let round = enabled && self.is_round_thumb(c);
        let t = l.track;
        let (colored, track) = if c.is_horizontal() {
            let y = t.y as f32 + (t.height as f32 - tw) / 2.0;
            let rr = |x: i32, w: i32| Shape::round_rect(x as f32, y, w as f32, tw, arc, arc);
            if round {
                if c.is_left_to_right() {
                    let cw = l.thumb.x + l.thumb.width / 2 - t.x;
                    (Some(rr(t.x, cw)), rr(t.x + cw, t.width - cw))
                } else {
                    let cw = t.x + t.width - l.thumb.x - l.thumb.width / 2;
                    (Some(rr(t.x + t.width - cw, cw)), rr(t.x, t.width - cw))
                }
            } else {
                (None, rr(t.x, t.width))
            }
        } else {
            let x = t.x as f32 + (t.width as f32 - tw) / 2.0;
            let rr = |y: i32, h: i32| Shape::round_rect(x, y as f32, tw, h as f32, arc, arc);
            if round {
                let ch = l.thumb.y + l.thumb.height / 2 - t.y;
                (Some(rr(t.y + ch, t.height - ch)), rr(t.y, ch))
            } else {
                (None, rr(t.y, t.height))
            }
        };
        let (colored, track) = match colored {
            Some(c2) if c.prop_bool("inverted") => (Some(track), c2),
            c2 => (c2, track),
        };
        if let (Some(s), Some(col)) = (colored, self.track_value_color(c)) {
            g.set_color(col);
            g.fill(&s);
        }
        let col = if !enabled {
            self.s.disabled_track_color.color()
        } else if self.is_background_changed(c) {
            c.background()
        } else {
            self.s.track_color.color()
        };
        if let Some(col) = col {
            g.set_color(col);
            g.fill(&track);
        }
    }

    pub fn paint_ticks(&self, g: &mut Graphics2D, c: Component, l: &SliderLayout) {
        g.set_color(self.s.tick_color.color().unwrap_or(Color::BLACK));
        let r = c.range();
        let t = l.ticks;
        let horizontal = c.is_horizontal();
        let ltr = c.is_left_to_right();
        for (key, minor) in [("minorTickSpacing", true), ("majorTickSpacing", false)] {
            let spacing = c.prop_int(key);
            if spacing <= 0 {
                continue;
            }
            let mut v = r.min;
            while v <= r.max {
                let p = self.position_for_value(c, l, v);
                if horizontal {
                    g.draw_line(p, t.y, p, t.y + if minor { t.height / 2 - 1 } else { t.height - 2 });
                } else {
                    let x = t.x + if ltr { 0 } else if minor { t.width - t.width / 2 } else { 2 };
                    g.draw_line(x, p, x + if minor { t.width / 2 - 1 } else { t.width - 2 }, p);
                }
                let Some(n) = v.checked_add(spacing) else { break };
                v = n;
            }
        }
    }

    /// Paints ticks and labels if enabled. `old` are the rendering hints before painting the slider.
    pub fn paint_ticks_and_labels(&self, g: &mut Graphics2D, c: Component, l: &SliderLayout, old: fuu::RenderingHints) {
        if c.prop_bool("paintTicks") {
            self.paint_ticks(g, c, l);
        }
        if c.prop_bool("paintLabels") {
            let hints = g.antialiasing();
            fuu::run_without_rendering_hints(g, Some(old), |g| self.paint_labels(g, c, l));
            g.set_antialiasing(hints);
        }
    }
    /// Paints a thumb with the colors for the given state.
    pub fn paint_thumb_state(&self, g: &mut Graphics2D, c: Component, thumb: Rectangle, hover: bool, pressed: bool) {
        let fg_changed = self.is_foreground_changed(c);
        let fg = c.foreground();
        let thumb_color = if fg_changed { fg.map(UIColor::plain) } else { self.s.thumb_color.get() };
        let base = thumb_color.as_ref().map(|c| c.color);
        let color = state_color(c, hover, pressed, thumb_color, self.s.disabled_thumb_color.get(), None, self.s.hover_thumb_color.get(), self.s.pressed_thumb_color.get());
        let border_color = if self.s.thumb_border_color.is_some() && !fg_changed {
            state_color(c, false, false, self.s.thumb_border_color.get(), self.s.disabled_thumb_border_color.get(), self.s.focused_thumb_border_color.get(), None, None).map(|c| c.color)
        } else {
            None
        };
        let focus_base = if fg_changed { fg } else { ui_manager::get_color("Component.focusColor") };
        if let Some(color) = fuu::derive_color(color.as_ref(), base) {
            paint_thumb(
                g,
                c,
                thumb,
                ThumbPaint {
                    round: self.is_round_thumb(c),
                    color,
                    border_color,
                    focused_color: self.s.focused_color.derive(focus_base),
                    border_width: self.s.thumb_border_width.get(),
                    focus_width: self.s.focus_width.get() as f32,
                    arc: self.s.thumb_arc.get() as f32,
                },
            );
        }
    }

    fn paint_labels(&self, g: &mut Graphics2D, c: Component, l: &SliderLayout) {
        let r = c.range();
        for (v, label) in range::slider_labels(c) {
            if v < r.min || v > r.max {
                continue;
            }
            let p = self.position_for_value(c, l, v);
            let d = label.preferred_size();
            g.save();
            if c.is_horizontal() {
                g.translate_i(p - d.width / 2, l.labels.y);
            } else {
                let off = if c.is_left_to_right() { 0 } else { l.labels.width - d.width };
                g.translate_i(l.labels.x + off, p - d.height / 2);
            }
            label.paint(g);
            g.restore();
        }
    }
}

impl ComponentUI for FlatSliderUI {
    fn install_ui(&self, c: Component) {
        install_opaque(c, false);
        install_border(c, "Slider.");
        install_colors_and_font(c, "Slider.");
        self.last_value.set(c.value());
    }
    fn uninstall_ui(&self, _c: Component) {
        self.timer.stop();
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            "value" => {
                if self.drag_offset.get().is_none() || !ui_manager::get_bool("Slider.snapToTicksOnReleased") {
                    self.snap(c);
                }
                self.last_value.set(c.value());
            }
            "snapToTicks" => self.snap(c),
            _ => {}
        }
    }

    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let horizontal = c.is_horizontal();
        let d = if horizontal {
            ui_manager::get_dimension("Slider.horizontalSize").unwrap_or(Dimension::new(200, 21))
        } else {
            ui_manager::get_dimension("Slider.verticalSize").unwrap_or(Dimension::new(21, 200))
        };
        Some(self.size_for(c, scale_dimension(d)))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        let d = if c.is_horizontal() {
            ui_manager::get_dimension("Slider.minimumHorizontalSize").unwrap_or(Dimension::new(36, 21))
        } else {
            ui_manager::get_dimension("Slider.minimumVerticalSize").unwrap_or(Dimension::new(21, 36))
        };
        Some(self.size_for(c, scale_dimension(d)))
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        let d = c.preferred_size();
        let max = i16::MAX as i32;
        Some(if c.is_horizontal() { Dimension::new(max, d.height) } else { Dimension::new(d.width, max) })
    }

    fn baseline(&self, c: Component, _w: i32, height: i32) -> i32 {
        // no baseline for vertical orientation
        if !c.is_horizontal() {
            return -1;
        }
        // use default font (instead of slider font) because the slider font size
        // may be different to label font size, but we want to align the track/thumb with labels
        let fm = match ui_manager::get_font("defaultFont") {
            Some(f) => crate::graphics::FontMetrics::new(&f),
            None => c.font_metrics(),
        };
        let (i, fi) = (c.insets(), self.focus_insets());
        let thumb_h = self.thumb_size(c).height;
        let content_h = height - i.height() - fi.height();
        let label_h = if c.prop_bool("paintLabels") { range::slider_labels(c).iter().map(|(_, l)| l.preferred_size().height).max().unwrap_or(0) } else { 0 };
        let spacing = thumb_h + if c.prop_bool("paintTicks") { self.tick_length() } else { 0 } + label_h;
        let track_y = i.top + fi.top + (content_h - spacing - 1) / 2;
        track_y + java_round((thumb_h - fm.height()) as f32 / 2.0) + fm.ascent() - 1
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let l = self.parts(c);
        let old = fuu::set_rendering_hints(g);
        if c.prop_bool("paintTrack") {
            self.paint_track(g, c, &l);
        }
        self.paint_ticks_and_labels(g, c, &l, old);
        self.paint_thumb_state(g, c, l.thumb, self.thumb_hover.get(), self.thumb_pressed.get());
        fuu::reset_rendering_hints(g, old);
    }

    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        self.perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Mouse(m) => self.handle_mouse(c, m),
            Event::Key(k) if k.kind == KeyEventKind::Pressed && c.is_enabled() => {
                let ks = k.key_stroke();
                let a = if c.is_left_to_right() { None } else { lookup_action("Slider.focusInputMap.RightToLeft", &ks) };
                match a.or_else(|| lookup_action("Slider.focusInputMap", &ks)) {
                    Some(a) => self.perform_action(c, &a),
                    None => false,
                }
            }
            Event::Focus(_) => {
                c.repaint();
                false
            }
            _ => false,
        }
    }

    fn style_type(&self, _c: Component) -> Option<String> {
        Some("Slider".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl FlatSliderUI {
    fn size_for(&self, c: Component, d: Dimension) -> Dimension {
        let l = self.layout_parts(c, d);
        let (i, f) = (c.insets(), self.focus_insets());
        if c.is_horizontal() {
            Dimension::new(d.width, i.height() + f.height() + l.track.height + l.ticks.height + l.labels.height)
        } else {
            Dimension::new(i.width() + f.width() + l.track.width + l.ticks.width + l.labels.width, d.height)
        }
    }
}
