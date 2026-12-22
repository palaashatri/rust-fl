//! Labels with a busy indicator (port of `FlatBusyLabelUI`).

use std::any::Any;
use std::cell::Cell;
use std::fmt;
use std::rc::{Rc, Weak};

use flatlaf::component_type;
use flatlaf::ui::set_ui_class;
use flatlaf::defaults::value::UIColor;
use flatlaf::graphics::{Graphics2D, Shape};
use flatlaf::icons::Icon;
use flatlaf::style_fields;
use flatlaf::ui::flat::label::FlatLabelUI;
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::styling::StyleFields;
use flatlaf::ui::timer::Timer;
use flatlaf::ui::ComponentUI;
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::{ui_manager, Color, Component, Dimension, Value};

use crate::util::UiProps;

style_fields! {
    struct Colors {
        "baseColor" base: Option<UIColor> = None,
        "highlightColor" highlight: Option<UIColor> = None,
    }
}

/// Direction of the animation of a [`JXBusyLabel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Right,
    Left,
}

struct Data {
    size: Dimension,
    colors: UiProps<Colors>,
    points: Cell<i32>,
    trail_length: Cell<i32>,
    /// highlighted point; -1 for none
    frame: Cell<i32>,
    direction: Cell<Direction>,
    delay: Cell<u64>,
    timer: Timer,
}

component_type! {
    /// A label with an animated icon that shows that something is in progress (`JXBusyLabel`).
    JXBusyLabel, Data
}

impl JXBusyLabel {
    /// Creates a busy label with an icon of 26x26 pixels.
    pub fn new(text: &str) -> JXBusyLabel {
        JXBusyLabel::with_size(text, Dimension::new(26, 26))
    }
    /// Creates a busy label with the given (unscaled) icon size.
    pub fn with_size(text: &str, size: Dimension) -> JXBusyLabel {
        let c = Component::label(text);
        let l = JXBusyLabel::attach(
            c,
            Data {
                size,
                colors: UiProps::new(Colors::new(), &[("baseColor", "JXBusyLabel.baseColor"), ("highlightColor", "JXBusyLabel.highlightColor")]),
                points: Cell::new(8),
                trail_length: Cell::new(4),
                frame: Cell::new(-1),
                direction: Cell::default(),
                delay: Cell::new(100),
                timer: Timer::new(),
            },
        );
        c.set_icon(Some(Rc::new(BusyIcon(Rc::downgrade(&l.data)))));
        set_ui_class(c, "BusyLabelUI", |_| Rc::new(FlatBusyLabelUI::new()));
        l
    }

    /// Whether the animation is running.
    pub fn is_busy(&self) -> bool {
        self.data.timer.is_running()
    }
    /// Starts or stops the animation.
    pub fn set_busy(&self, busy: bool) {
        if busy == self.is_busy() {
            return;
        }
        if busy {
            let c = self.component;
            let data = Rc::downgrade(&self.data);
            self.data.frame.set(-1);
            self.data.timer.start(self.data.delay.get(), Some(self.data.delay.get()), move || {
                if let Some(d) = data.upgrade().filter(|_| c.is_alive()) {
                    let n = d.points.get().max(1);
                    let step = if d.direction.get() == Direction::Right { 1 } else { n - 1 };
                    d.frame.set((d.frame.get().max(if step == 1 { -1 } else { 0 }) + step) % n);
                    c.repaint();
                }
            });
        } else {
            self.data.timer.stop();
            self.data.frame.set(-1);
        }
        self.component.repaint();
    }
    /// Highlighted point or `-1`.
    pub fn frame(&self) -> i32 {
        self.data.frame.get()
    }
    pub fn set_frame(&self, frame: i32) {
        self.data.frame.set(frame);
        self.component.repaint();
    }
    /// Delay between two steps of the animation in milliseconds.
    pub fn delay(&self) -> u64 {
        self.data.delay.get()
    }
    pub fn set_delay(&self, millis: u64) {
        self.data.delay.set(millis);
        if self.is_busy() {
            self.set_busy(false);
            self.set_busy(true);
        }
    }
    pub fn set_direction(&self, d: Direction) {
        self.data.direction.set(d);
        self.component.repaint();
    }
    pub fn set_points(&self, n: i32) {
        self.data.points.set(n);
        self.component.repaint();
    }
    /// Number of points, before the highlighted point, that are also painted in another color.
    pub fn set_trail_length(&self, n: i32) {
        self.data.trail_length.set(n);
        self.component.repaint();
    }
    pub fn set_base_color(&self, c: Color) {
        self.data.colors.set("baseColor", Value::color(c));
        self.component.repaint();
    }
    pub fn set_highlight_color(&self, c: Color) {
        self.data.colors.set("highlightColor", Value::color(c));
        self.component.repaint();
    }
}

fn interpolate(a: Color, b: Color, t: f32) -> Color {
    let f = |a: i32, b: i32| (a as f32 + (b - a) as f32 * t) as i32;
    Color::from_ints(f(a.red(), b.red()), f(a.green(), b.green()), f(a.blue(), b.blue()), f(a.alpha(), b.alpha()))
}

struct BusyIcon(Weak<Data>);

impl fmt::Debug for BusyIcon {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("BusyIcon")
    }
}

impl Icon for BusyIcon {
    fn icon_width(&self) -> i32 {
        self.0.upgrade().map_or(0, |d| scale(d.size.width))
    }
    fn icon_height(&self) -> i32 {
        self.0.upgrade().map_or(0, |d| scale(d.size.height))
    }
    fn paint_icon(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let Some(d) = self.0.upgrade() else { return };
        let (Some(base), Some(highlight)) = (d.colors.fields.base.color(), d.colors.fields.highlight.color()) else { return };
        let size = d.size.width.min(d.size.height) as f32;
        let (length, thickness) = ((size * 0.3).round(), 4.0);
        let points = d.points.get();
        let (frame, trail) = (d.frame.get(), d.trail_length.get());
        g.save();
        let old = fuu::set_rendering_hints(g);
        g.translate(x as f32, y as f32);
        g.scale(scale_f(1.0), scale_f(1.0));
        for i in 0..points {
            // distance to highlighted point
            let t = if d.direction.get() == Direction::Right { frame - i } else { i - frame }.rem_euclid(points);
            g.set_color(if frame >= 0 && t < trail { interpolate(highlight, base, t as f32 / trail as f32) } else { base });
            g.save();
            g.translate(size / 2.0, size / 2.0);
            g.rotate(i as f32 * std::f32::consts::TAU / points as f32);
            g.fill(&Shape::round_rect(size / 2.0 - length, -thickness / 2.0, length, thickness, thickness, thickness));
            g.restore();
        }
        fuu::reset_rendering_hints(g, old);
        g.restore();
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

style_fields! {
    pub struct FlatBusyLabelUIStyle {
        "disabledForeground" disabled_foreground: Option<UIColor> = ui_manager::get_ui_color("Label.disabledForeground"),
    }
}

/// Delegate for busy labels.
pub struct FlatBusyLabelUI {
    pub s: FlatBusyLabelUIStyle,
    base: FlatLabelUI,
}

impl FlatBusyLabelUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatBusyLabelUI {
        FlatBusyLabelUI { s: FlatBusyLabelUIStyle::new(), base: FlatLabelUI::new() }
    }
}

impl ComponentUI for FlatBusyLabelUI {
    fn install_ui(&self, c: Component) {
        self.base.install_ui(c);
        if let Some(l) = JXBusyLabel::of(c) {
            l.data.colors.install();
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        self.base.update(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        self.base.paint(g, c);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        self.base.preferred_size(c)
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.base.minimum_size(c)
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        self.base.baseline(c, w, h)
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("JXBusyLabel".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn style_applied(&self, _c: Component) {
        self.base.s.disabled_foreground.set(self.s.disabled_foreground.get());
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
