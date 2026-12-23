//! Sliders with two thumbs (port of `FlatRangeSliderUI`).

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::defaults::value::UIColor;
use flatlaf::graphics::shape::Shape;
use flatlaf::graphics::Graphics2D;
use flatlaf::laf::input_maps::lookup_action;
use flatlaf::swing::constants::HORIZONTAL;
use flatlaf::swing::range::Range;
use flatlaf::ui::event::{Event, KeyEventKind, MouseEvent, MouseEventKind};
use flatlaf::ui::flat::slider::{state_color, FlatSliderUI, SliderLayout};
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::timer::Timer;
use flatlaf::ui::{set_ui_class, with_ui, ComponentUI};
use flatlaf::util::ui_scale::scale_f;
use flatlaf::{ui_manager, Component, Dimension, Rectangle, Value};

pub(crate) struct Data {
    range_draggable: Cell<bool>,
}

component_type! {
    /// A slider that has two thumbs to select a range of values (`RangeSlider`).
    RangeSlider, Data
}

impl RangeSlider {
    pub fn new(min: i32, max: i32, low: i32, high: i32) -> RangeSlider {
        let c = Component::slider(HORIZONTAL, min, max, low);
        let s = RangeSlider::attach(c, Data { range_draggable: Cell::new(true) });
        s.set_range(low, high);
        set_ui_class(c, "RangeSliderUI", |_| Rc::new(FlatRangeSliderUI::new()));
        s
    }
    pub fn low_value(&self) -> i32 {
        self.component.range().value
    }
    pub fn high_value(&self) -> i32 {
        let r = self.component.range();
        r.value + r.extent
    }
    pub fn set_low_value(&self, low: i32) {
        let high = self.high_value();
        self.set_range(low.min(high), high);
    }
    pub fn set_high_value(&self, high: i32) {
        let low = self.low_value();
        self.set_range(low, high.max(low));
    }
    /// Sets both values.
    pub fn set_range(&self, low: i32, high: i32) {
        let r = self.component.range();
        let low = low.clamp(r.min, r.max);
        let high = high.clamp(low, r.max);
        self.component.set_range(Range { value: low, extent: high - low, ..r });
        self.component.repaint();
    }
    /// Whether the range can be moved by dragging the track between the thumbs.
    pub fn is_range_draggable(&self) -> bool {
        self.data.range_draggable.get()
    }
    pub fn set_range_draggable(&self, draggable: bool) {
        self.data.range_draggable.set(draggable);
    }
}

/// Part of the slider that is hovered or pressed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RangeHandle {
    #[default]
    None,
    /// thumb for low value
    Low,
    /// thumb for high value
    High,
    /// track between the thumbs
    Middle,
    /// track before the low thumb
    Lower,
    /// track after the high thumb
    Upper,
}

#[derive(Clone, Copy)]
struct Drag {
    handle: RangeHandle,
    /// offset from the mouse location to the center of the thumb
    offset: i32,
    low: i32,
    high: i32,
}

/// Delegate for [`RangeSlider`]s.
pub struct FlatRangeSliderUI {
    slider: FlatSliderUI,
    hover_track_color: Option<UIColor>,
    pressed_track_color: Option<UIColor>,
    hover: Cell<RangeHandle>,
    pressed: Cell<RangeHandle>,
    drag: Cell<Option<Drag>>,
    /// thumb that is moved with the keyboard
    second: Cell<bool>,
    timer: Timer,
}

impl FlatRangeSliderUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatRangeSliderUI {
        FlatRangeSliderUI {
            slider: FlatSliderUI::new(),
            hover_track_color: ui_manager::get_ui_color("Slider.hoverTrackColor"),
            pressed_track_color: ui_manager::get_ui_color("Slider.pressedTrackColor"),
            hover: Cell::default(),
            pressed: Cell::default(),
            drag: Cell::new(None),
            second: Cell::new(false),
            timer: Timer::new(),
        }
    }
    /// Sets the hovered and the pressed part.
    pub fn set_state(&self, c: Component, hover: RangeHandle, pressed: RangeHandle) {
        if self.hover.replace(hover) != hover || self.pressed.replace(pressed) != pressed {
            c.repaint();
        }
    }

    /// Layout and bounds of the thumbs for low and high value.
    fn layout(&self, c: Component) -> (SliderLayout, Rectangle, Rectangle) {
        let l = self.slider.layout_parts(c, c.size());
        let r = c.range();
        let mut high = l.thumb;
        let p = self.slider.position_for_value(c, &l, r.value + r.extent);
        if c.is_horizontal() {
            high.x = p - high.width / 2;
        } else {
            high.y = p - high.height / 2;
        }
        (l, l.thumb, high)
    }
    fn is_ascending(c: Component) -> bool {
        // left-to-right or bottom-to-top
        !(c.prop_bool("inverted") ^ (c.is_horizontal() && !c.is_left_to_right()))
    }

    fn handle_at(&self, c: Component, x: i32, y: i32) -> RangeHandle {
        let (l, low, high) = self.layout(c);
        // if both thumbs are at the same location, use the one that can be moved
        let r = c.range();
        if low.contains(x, y) && !(low == high && r.value <= r.min) {
            return RangeHandle::Low;
        }
        if high.contains(x, y) {
            return RangeHandle::High;
        }
        if !l.track.contains(x, y) && !c.local_bounds().contains(x, y) {
            return RangeHandle::None;
        }
        let along = |r: Rectangle| if c.is_horizontal() { r.x + r.width / 2 } else { r.y + r.height / 2 };
        let p = if c.is_horizontal() { x } else { y };
        let (a, b) = (along(low), along(high));
        if p > a.min(b) && p < a.max(b) {
            RangeHandle::Middle
        } else if (a <= b) == (p < a) {
            RangeHandle::Lower
        } else {
            RangeHandle::Upper
        }
    }

    /// Handle to highlight. The track outside of the thumbs is not highlighted.
    fn hover_at(&self, c: Component, m: &MouseEvent) -> RangeHandle {
        match self.handle_at(c, m.x, m.y) {
            RangeHandle::Lower | RangeHandle::Upper => RangeHandle::None,
            RangeHandle::Middle if !RangeSlider::of(c).is_some_and(|s| s.is_range_draggable()) || !self.layout(c).0.track.contains(m.x, m.y) => RangeHandle::None,
            h => h,
        }
    }

    fn set_values(c: Component, low: i32, high: i32) {
        if let Some(s) = RangeSlider::of(c) {
            s.set_range(low, high);
        }
    }
    fn snap(c: Component, v: i32) -> i32 {
        let minor = c.prop_int("minorTickSpacing");
        let spacing = if minor > 0 { minor } else { c.prop_int("majorTickSpacing") };
        if !c.prop_bool("snapToTicks") || spacing <= 0 {
            return v;
        }
        let min = c.range().min;
        min + ((v - min) as f32 / spacing as f32).round() as i32 * spacing
    }

    fn drag_to(&self, c: Component, m: &MouseEvent) {
        let Some(d) = self.drag.get() else { return };
        c.set_value_adjusting(true);
        let (l, _, _) = self.layout(c);
        let p = if c.is_horizontal() { m.x } else { m.y } + d.offset;
        let v = Self::snap(c, self.slider.value_for_position(c, &l, p));
        let r = c.range();
        match d.handle {
            RangeHandle::Low => Self::set_values(c, v.min(r.value + r.extent), r.value + r.extent),
            RangeHandle::High => Self::set_values(c, r.value, v.max(r.value)),
            _ => {
                // keep size of range
                let size = d.high - d.low;
                let low = v.clamp(r.min, r.max - size);
                Self::set_values(c, low, low + size);
            }
        }
        c.repaint();
    }

    fn scroll(&self, c: Component, handle: RangeHandle, direction: i32, block: bool) {
        let r = c.range();
        let snap = c.prop_bool("snapToTicks");
        let minor = c.prop_int("minorTickSpacing");
        let spacing = if minor > 0 { minor } else { c.prop_int("majorTickSpacing") };
        let inc = match (block, snap) {
            (true, false) => ((r.max - r.min) / 10).max(1),
            (true, true) => ((r.max - r.min) / 10).max(1).max(spacing),
            (false, true) => spacing.max(1),
            (false, false) => 1,
        } * direction;
        let (low, high) = (r.value, r.value + r.extent);
        if handle == RangeHandle::High {
            Self::set_values(c, low, high.saturating_add(inc).max(low));
        } else {
            Self::set_values(c, low.saturating_add(inc).min(high), high);
        }
    }

    fn perform_action(&self, c: Component, action: &str) -> bool {
        let r = c.range();
        let (low, high) = (r.value, r.value + r.extent);
        let handle = if self.second.get() { RangeHandle::High } else { RangeHandle::Low };
        let d = if c.prop_bool("inverted") { -1 } else { 1 };
        match action {
            "positiveUnitIncrement" => self.scroll(c, handle, d, false),
            "negativeUnitIncrement" => self.scroll(c, handle, -d, false),
            "positiveBlockIncrement" => self.scroll(c, handle, d, true),
            "negativeBlockIncrement" => self.scroll(c, handle, -d, true),
            "minScroll" => match handle {
                RangeHandle::High => Self::set_values(c, low, low),
                _ => Self::set_values(c, r.min, high),
            },
            "maxScroll" => match handle {
                RangeHandle::High => Self::set_values(c, low, r.max),
                _ => Self::set_values(c, high, high),
            },
            _ => return false,
        }
        true
    }

    fn handle_mouse(&self, c: Component, m: &MouseEvent) -> bool {
        match m.kind {
            MouseEventKind::Entered | MouseEventKind::Moved => {
                let hover = if c.is_enabled() { self.hover_at(c, m) } else { RangeHandle::None };
                self.set_state(c, hover, RangeHandle::None);
                false
            }
            MouseEventKind::Exited => {
                self.set_state(c, RangeHandle::None, self.pressed.get());
                false
            }
            MouseEventKind::Pressed => {
                if !c.is_enabled() {
                    return true;
                }
                c.request_focus();
                let mut handle = self.handle_at(c, m.x, m.y);
                let on_track = matches!(handle, RangeHandle::Lower | RangeHandle::Upper);
                if ui_manager::get_bool("Slider.onlyLeftMouseButtonDrag") && !m.is_left() || handle == RangeHandle::None {
                    return true;
                }
                if handle == RangeHandle::Middle && !RangeSlider::of(c).is_some_and(|s| s.is_range_draggable()) {
                    return true;
                }
                if on_track {
                    let low = handle == RangeHandle::Lower;
                    handle = if low { RangeHandle::Low } else { RangeHandle::High };
                    self.second.set(!low);
                    if ui_manager::get_bool("Slider.scrollOnTrackClick") {
                        // "old" behavior
                        c.set_value_adjusting(true);
                        let dir = if low { -1 } else { 1 };
                        self.scroll(c, handle, dir, true);
                        let (x, y) = (m.x, m.y);
                        self.timer.start(300, Some(100), move || {
                            with_ui::<FlatRangeSliderUI, _>(c, |ui| {
                                if matches!((ui.handle_at(c, x, y), low), (RangeHandle::Lower, true) | (RangeHandle::Upper, false)) {
                                    ui.scroll(c, handle, dir, true);
                                } else {
                                    ui.timer.stop();
                                }
                            });
                        });
                        return true;
                    }
                }
                let (_, low, high) = self.layout(c);
                let thumb = if handle == RangeHandle::High { high } else { low };
                let (p, center) = if c.is_horizontal() { (m.x, thumb.x + thumb.width / 2) } else { (m.y, thumb.y + thumb.height / 2) };
                match handle {
                    RangeHandle::Low => self.second.set(false),
                    RangeHandle::High => self.second.set(true),
                    _ => {}
                }
                let r = c.range();
                // if clicked on track, move the center of the thumb to the mouse location
                let offset = if on_track { 0 } else { center - p };
                self.drag.set(Some(Drag { handle, offset, low: r.value, high: r.value + r.extent }));
                self.set_state(c, handle, handle);
                if on_track {
                    self.drag_to(c, m);
                }
                true
            }
            MouseEventKind::Dragged => {
                if c.is_enabled() {
                    self.drag_to(c, m);
                }
                true
            }
            MouseEventKind::Released => {
                self.timer.stop();
                if self.drag.take().is_some() || c.range().adjusting {
                    c.set_value_adjusting(false);
                }
                let hover = if c.is_enabled() { self.hover_at(c, m) } else { RangeHandle::None };
                self.set_state(c, hover, RangeHandle::None);
                c.repaint();
                true
            }
            _ => false,
        }
    }

    fn paint_track(&self, g: &mut Graphics2D, c: Component, l: &SliderLayout, low: Rectangle, high: Rectangle) {
        let s = &self.slider.s;
        let enabled = c.is_enabled();
        let tw = scale_f(s.track_width.get() as f32);
        let arc = scale_f(s.track_arc.get() as f32).max(0.0).min(tw);
        let t = l.track;
        let (first, second) = if Self::is_ascending(c) == c.is_horizontal() { (low, high) } else { (high, low) };
        let (track, colored) = if c.is_horizontal() {
            let y = t.y as f32 + (t.height as f32 - tw) / 2.0;
            let rr = |x: i32, w: i32| Shape::round_rect(x as f32, y, w as f32, tw, arc, arc);
            (rr(t.x, t.width), rr(first.x + first.width / 2, second.x - first.x))
        } else {
            let x = t.x as f32 + (t.width as f32 - tw) / 2.0;
            let rr = |y: i32, h: i32| Shape::round_rect(x, y as f32, tw, h as f32, arc, arc);
            (rr(t.y, t.height), rr(first.y + first.height / 2, second.y - first.y))
        };
        let col = if !enabled {
            s.disabled_track_color.color()
        } else if self.slider.is_background_changed(c) {
            c.background()
        } else {
            s.track_color.color()
        };
        if let Some(col) = col {
            g.set_color(col);
            g.fill(&track);
        }
        if enabled && low != high {
            let base = self.slider.track_value_color(c);
            let hover = self.hover.get() == RangeHandle::Middle;
            let pressed = self.pressed.get() == RangeHandle::Middle;
            let (hc, pc) = (self.hover_track_color.clone().or(s.hover_thumb_color.get()), self.pressed_track_color.clone().or(s.pressed_thumb_color.get()));
            let col = state_color(c, hover, pressed, base.map(UIColor::plain), None, None, hc, pc);
            if let Some(col) = fuu::derive_color(col.as_ref(), base) {
                g.set_color(col);
                g.fill(&colored);
            }
        }
    }
}

impl ComponentUI for FlatRangeSliderUI {
    fn install_ui(&self, c: Component) {
        self.slider.install_ui(c);
    }
    fn uninstall_ui(&self, c: Component) {
        self.timer.stop();
        self.slider.uninstall_ui(c);
    }
    fn property_change(&self, c: Component, _name: &str, _old: &Value, _new: &Value) {
        c.repaint();
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        // the preferred size of JIDE range sliders does not use the UI defaults of sliders
        self.slider.preferred_size(c)
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.slider.minimum_size(c)
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        self.slider.maximum_size(c)
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        self.slider.baseline(c, w, h)
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let (l, low, high) = self.layout(c);
        let old = fuu::set_rendering_hints(g);
        if c.prop_bool("paintTrack") {
            self.paint_track(g, c, &l, low, high);
        }
        self.slider.paint_ticks_and_labels(g, c, &l, old);
        // paint the thumb that was moved last above the other one
        let mut thumbs = [(RangeHandle::High, high), (RangeHandle::Low, low)];
        if self.second.get() {
            thumbs.reverse();
        }
        for (handle, r) in thumbs {
            let is = |h: RangeHandle| h == handle || h == RangeHandle::Middle;
            self.slider.paint_thumb_state(g, c, r, is(self.hover.get()), is(self.pressed.get()));
        }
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
                a.or_else(|| lookup_action("Slider.focusInputMap", &ks)).is_some_and(|a| self.perform_action(c, &a))
            }
            Event::Focus(_) => {
                c.repaint();
                false
            }
            _ => false,
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
