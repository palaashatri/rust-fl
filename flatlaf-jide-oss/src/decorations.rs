//! Small components: meter, scrolling text, titled separator, gripper, header box and panels with gradients.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{Graphics2D, Image, Paint};
use flatlaf::swing::constants::{BOTTOM, CENTER, HORIZONTAL, LEFT, TOP, VERTICAL};
use flatlaf::ui::border::Border;
use flatlaf::ui::component::{Cursor, Kind};
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::timer::Timer;
use flatlaf::ui::{install_opaque, set_ui_class, ComponentUI, LayoutManager};
use flatlaf::util::ui_scale::{scale, scale_dimension};
use flatlaf::{ui_manager, Color, Component, Dimension, Point, Rectangle, Value};

use crate::borders::{line_color, side, PartialEtchedBorder, PartialGradientLineBorder, PartialLineBorder};
use crate::{FlatJideButtonUI, JideButton};

//---- MeterProgressBar ----

/// Style of a [`MeterProgressBar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeterStyle {
    Plain,
    #[default]
    Gradient,
}

struct MeterData {
    style: Cell<MeterStyle>,
}

component_type! {
    /// A progress bar that looks like the level meter of an audio device (`MeterProgressBar`).
    MeterProgressBar, MeterData
}

impl MeterProgressBar {
    /// `orientation` is `HORIZONTAL` or `VERTICAL`.
    pub fn new(orientation: i32, min: i32, max: i32) -> MeterProgressBar {
        let c = Component::progress_bar(orientation, min, max);
        let m = MeterProgressBar::attach(c, MeterData { style: Cell::default() });
        set_ui_class(c, "MeterProgressBarUI", |_| Rc::new(MeterProgressBarUI));
        m
    }
    pub fn style(&self) -> MeterStyle {
        self.data.style.get()
    }
    pub fn set_style(&self, style: MeterStyle) {
        self.data.style.set(style);
        self.component.repaint();
    }
}

/// Delegate for [`MeterProgressBar`]s. Uses the colors `MeterProgressBar.background`, `MeterProgressBar.cellForeground`
/// and `MeterProgressBar.cellBackground`, and the size of a cell from `MeterProgressBar.cellLength` and
/// `MeterProgressBar.cellSpacing` if set.
pub struct MeterProgressBarUI;

impl ComponentUI for MeterProgressBarUI {
    fn install_ui(&self, c: Component) {
        install_opaque(c, true);
        c.set_background_ex(Some(ui_manager::get_color("MeterProgressBar.background").unwrap_or(Color::BLACK)), true);
        c.set_foreground_ex(Some(ui_manager::get_color("MeterProgressBar.cellForeground").unwrap_or(Color::GREEN)), true);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let (long, short) = (148, 6);
        let d = scale_dimension(if c.orientation() == HORIZONTAL { Dimension::new(long, short) } else { Dimension::new(short, long) });
        let i = c.insets();
        Some(Dimension::new(d.width + i.width(), d.height + i.height()))
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        Some(scale_dimension(Dimension::new(10, 6)))
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        let d = self.preferred_size(c)?;
        Some(if c.orientation() == HORIZONTAL { Dimension::new(i16::MAX as i32, d.height) } else { Dimension::new(d.width, i16::MAX as i32) })
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let horizontal = c.orientation() == HORIZONTAL;
        let r = c.local_bounds().inset(c.insets());
        let (length, thickness) = if horizontal { (r.width, r.height) } else { (r.height, r.width) };
        let range = c.range();
        let fraction = if range.max > range.min { (range.value - range.min) as f32 / (range.max - range.min) as f32 } else { 0.0 };
        let filled = (length as f32 * fraction).round() as i32;
        let size = |key: &str, default| scale(ui_manager::get(key).as_int().unwrap_or(default)).max(1);
        let (cell, spacing) = (size("MeterProgressBar.cellLength", 2), size("MeterProgressBar.cellSpacing", 2));
        let bright = c.foreground().unwrap_or(Color::GREEN);
        let dark = ui_manager::get_color("MeterProgressBar.cellBackground").unwrap_or(Color::rgb(0, 128, 0));
        let one = scale(1);
        let gradient = MeterProgressBar::of(c).is_some_and(|m| m.style() == MeterStyle::Gradient);
        let mut pos = spacing / 2;
        while pos + cell <= length {
            // horizontal bars are filled from the left, vertical bars from the bottom
            let is_filled = if horizontal { pos + cell <= filled } else { pos >= length - filled };
            let b = if horizontal { Rectangle::new(r.x + pos, r.y + one, cell, thickness - 2 * one) } else { Rectangle::new(r.x + one, r.y + pos, thickness - 2 * one, cell) };
            if is_filled && gradient {
                let (x, y) = (b.x as f32, b.y as f32);
                let (x2, y2) = if horizontal { (x, y + b.height as f32) } else { (x + b.width as f32, y) };
                g.set_paint(Paint::LinearGradient { x1: x, y1: y, x2, y2, fractions: vec![0.0, 0.5, 1.0], colors: vec![bright, dark, bright] });
            } else {
                g.set_color(if is_filled { bright } else { dark });
            }
            g.fill_rect(b.x, b.y, b.width, b.height);
            pos += cell + spacing;
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

//---- MarqueePane ----

/// Direction in which the contents of a [`MarqueePane`] move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollDirection {
    #[default]
    Left,
    Right,
    Up,
    Down,
}

struct MarqueeData {
    delay: Cell<i32>,
    amount: Cell<i32>,
    direction: Cell<ScrollDirection>,
    stay_delay: Cell<i32>,
    stay_position: Cell<Option<i32>>,
    /// remaining time in milliseconds until scrolling continues
    staying: Cell<i32>,
    timer: Timer,
}

component_type! {
    /// Scrolls its view automatically if it is larger than the available space (`MarqueePane`).
    MarqueePane, MarqueeData
}

impl MarqueePane {
    pub fn new(view: impl Into<Component>) -> MarqueePane {
        let c = Component::scroll_pane(view.into());
        c.set_border(None);
        c.set_prop("horizontalScrollBarPolicy", flatlaf::swing::scroll::NEVER);
        c.set_prop("verticalScrollBarPolicy", flatlaf::swing::scroll::NEVER);
        let data = MarqueeData {
            delay: Cell::new(100),
            amount: Cell::new(2),
            direction: Cell::default(),
            stay_delay: Cell::new(2000),
            stay_position: Cell::new(None),
            staying: Cell::new(0),
            timer: Timer::new(),
        };
        let m = MarqueePane::attach(c, data);
        let data = Rc::downgrade(&m.data);
        c.on_dispose(move || {
            if let Some(d) = data.upgrade() {
                d.timer.stop();
            }
        });
        m.start_auto_scrolling();
        m
    }
    /// Time between two steps in milliseconds.
    pub fn scroll_delay(&self) -> i32 {
        self.data.delay.get()
    }
    pub fn set_scroll_delay(&self, ms: i32) {
        self.data.delay.set(ms.max(1));
        if self.data.timer.is_running() {
            self.start_auto_scrolling();
        }
    }
    /// Pixels of a step.
    pub fn scroll_amount(&self) -> i32 {
        self.data.amount.get()
    }
    pub fn set_scroll_amount(&self, v: i32) {
        self.data.amount.set(v.max(1));
    }
    pub fn scroll_direction(&self) -> ScrollDirection {
        self.data.direction.get()
    }
    pub fn set_scroll_direction(&self, d: ScrollDirection) {
        self.data.direction.set(d);
    }
    /// Time in milliseconds for which scrolling stops at the [stay position](MarqueePane::stay_position).
    pub fn stay_delay(&self) -> i32 {
        self.data.stay_delay.get()
    }
    pub fn set_stay_delay(&self, ms: i32) {
        self.data.stay_delay.set(ms.max(0));
    }
    /// Location of the view where scrolling stops for some time. `None` for the start.
    pub fn stay_position(&self) -> Option<i32> {
        self.data.stay_position.get()
    }
    pub fn set_stay_position(&self, v: Option<i32>) {
        self.data.stay_position.set(v);
    }
    pub fn stop_auto_scrolling(&self) {
        self.data.timer.stop();
    }
    pub fn start_auto_scrolling(&self) {
        let (c, delay) = (self.component, self.data.delay.get() as u64);
        self.data.staying.set(self.data.stay_delay.get());
        self.data.timer.start(delay, Some(delay), move || {
            if let Some(m) = Some(c).filter(|c| c.is_alive() && c.is_showing()).and_then(MarqueePane::of) {
                m.step();
            }
        });
    }
    fn step(&self) {
        use ScrollDirection::*;
        let d = &self.data;
        if d.staying.get() > 0 {
            d.staying.set(d.staying.get() - d.delay.get());
            return;
        }
        let Some((vp, view)) = self.component.viewport().zip(self.component.view()) else { return };
        let horizontal = matches!(d.direction.get(), Left | Right);
        let max = if horizontal { view.width() - vp.width() } else { view.height() - vp.height() };
        if max <= 0 {
            return;
        }
        let p = vp.view_position();
        let pos = if horizontal { p.x } else { p.y };
        let forward = matches!(d.direction.get(), Left | Up);
        let (start, end) = if forward { (0, max) } else { (max, 0) };
        let next = if pos == end {
            // continue at the start
            start
        } else if forward {
            (pos + d.amount.get()).min(max)
        } else {
            (pos - d.amount.get()).max(0)
        };
        let stay = d.stay_position.get().unwrap_or(start).clamp(0, max);
        if next == stay || pos != end && (pos < stay) != (next < stay) && pos != stay {
            d.staying.set(d.stay_delay.get());
        }
        vp.set_view_position(if horizontal { Point::new(next, p.y) } else { Point::new(p.x, next) });
    }
}

//---- TitledSeparator ----

/// Kind of the line of a [`TitledSeparator`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SeparatorType {
    #[default]
    Etched,
    Line,
    GradientLine,
}

struct SeparatorData {
    label: Cell<Option<Component>>,
    border: RefCell<Option<Rc<dyn Border>>>,
    kind: Cell<SeparatorType>,
    text_alignment: Cell<i32>,
    bar_alignment: Cell<i32>,
}

component_type! {
    /// A horizontal line with a title (`TitledSeparator`).
    TitledSeparator, SeparatorData
}

impl TitledSeparator {
    pub fn new(title: &str) -> TitledSeparator {
        TitledSeparator::with_component(Component::label(title), SeparatorType::Etched, LEFT)
    }
    /// `text_alignment` is `LEFT`, `CENTER`, `RIGHT`, `LEADING` or `TRAILING`.
    pub fn with_component(label: Component, kind: SeparatorType, text_alignment: i32) -> TitledSeparator {
        let c = Component::panel(Rc::new(SeparatorLayout));
        c.set_opaque(false);
        let data = SeparatorData {
            label: Cell::new(None),
            border: RefCell::default(),
            kind: Cell::new(kind),
            text_alignment: Cell::new(text_alignment),
            bar_alignment: Cell::new(CENTER),
        };
        let s = TitledSeparator::attach(c, data);
        c.set_painter(|g, c| {
            if let Some(s) = TitledSeparator::of(c) {
                s.paint(g);
            }
        });
        s.set_label_component(Some(label));
        s
    }
    pub fn label_component(&self) -> Option<Component> {
        self.data.label.get()
    }
    pub fn set_label_component(&self, label: Option<Component>) {
        if let Some(old) = self.data.label.replace(label).filter(|c| c.is_alive()) {
            self.component.remove(old);
        }
        if let Some(l) = label {
            self.component.add(l);
        }
        self.component.revalidate();
        self.component.repaint();
    }
    /// The border that paints the line.
    pub fn separator_border(&self) -> Rc<dyn Border> {
        self.data.border.borrow().clone().unwrap_or_else(|| match self.data.kind.get() {
            SeparatorType::Etched => Rc::new(PartialEtchedBorder::new(side::SOUTH)),
            SeparatorType::Line => Rc::new(PartialLineBorder::new(line_color(), 1, side::SOUTH)),
            SeparatorType::GradientLine => {
                let c = line_color();
                Rc::new(PartialGradientLineBorder::new(vec![c, c.with_alpha(0)], 1, side::SOUTH))
            }
        })
    }
    pub fn set_separator_border(&self, b: Option<Rc<dyn Border>>) {
        *self.data.border.borrow_mut() = b;
        self.component.repaint();
    }
    pub fn text_alignment(&self) -> i32 {
        self.data.text_alignment.get()
    }
    pub fn set_text_alignment(&self, v: i32) {
        self.data.text_alignment.set(v);
        self.component.revalidate();
        self.component.repaint();
    }
    /// Vertical location of the line: `TOP`, `CENTER` or `BOTTOM`.
    pub fn bar_alignment(&self) -> i32 {
        self.data.bar_alignment.get()
    }
    pub fn set_bar_alignment(&self, v: i32) {
        self.data.bar_alignment.set(v);
        self.component.repaint();
    }
    fn paint(&self, g: &mut Graphics2D) {
        let c = self.component;
        let r = c.local_bounds().inset(c.insets());
        let border = self.separator_border();
        let h = border.border_insets(c).height();
        let y = match self.bar_alignment() {
            TOP => r.y,
            BOTTOM => r.y + r.height - h,
            _ => r.y + (r.height - h) / 2 + scale(1),
        };
        let gap = scale(4);
        let end = r.x + r.width;
        let bars = match self.label_component().filter(|l| l.is_visible() && l.width() > 0) {
            Some(l) => [(r.x, l.x() - gap), (l.x() + l.width() + gap, end)],
            None => [(r.x, end), (0, 0)],
        };
        for (x1, x2) in bars {
            if x2 > x1 {
                border.paint_border(c, g, x1, y, x2 - x1, h);
            }
        }
    }
}

struct SeparatorLayout;

impl LayoutManager for SeparatorLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        let d = TitledSeparator::of(parent).and_then(|s| s.label_component()).map(|l| l.preferred_size()).unwrap_or_default();
        let i = parent.insets();
        Dimension::new(d.width + i.width(), d.height.max(scale(2)) + i.height())
    }
    fn layout_container(&self, parent: Component) {
        let Some(s) = TitledSeparator::of(parent) else { return };
        let Some(l) = s.label_component() else { return };
        let r = parent.local_bounds().inset(parent.insets());
        let d = l.preferred_size();
        let w = d.width.min(r.width);
        let x = match (s.text_alignment(), parent.is_left_to_right()) {
            (CENTER, _) => (r.width - w) / 2,
            (LEFT, _) | (flatlaf::swing::constants::LEADING, true) | (flatlaf::swing::constants::TRAILING, false) => 0,
            _ => r.width - w,
        };
        l.set_bounds(Rectangle::new(r.x + x, r.y + (r.height - d.height) / 2, w, d.height));
    }
}

//---- Gripper ----

struct GripperData {
    orientation: Cell<i32>,
    rollover_enabled: Cell<bool>,
    rollover: Cell<bool>,
    selected: Cell<bool>,
}

component_type! {
    /// Dots that show that something can be dragged (`Gripper`).
    Gripper, GripperData
}

impl Gripper {
    /// `orientation` is `HORIZONTAL` for a gripper at the left side of a horizontal bar.
    pub fn new(orientation: i32) -> Gripper {
        let c = Component::new_raw(Kind::Custom("Gripper"));
        let g = Gripper::attach(c, GripperData { orientation: Cell::new(orientation), rollover_enabled: Cell::new(false), rollover: Cell::new(false), selected: Cell::new(false) });
        set_ui_class(c, "GripperUI", |_| Rc::new(GripperUI));
        c.set_cursor(Cursor::Move);
        flatlaf::ui::add_event_handler(
            c,
            Rc::new(|c, e| {
                if let (Event::Mouse(m), Some(g)) = (e, Gripper::of(c)) {
                    match m.kind {
                        MouseEventKind::Entered if g.is_rollover_enabled() => g.set_rollover(true),
                        MouseEventKind::Exited => g.set_rollover(false),
                        _ => {}
                    }
                }
                false
            }),
        );
        g
    }
    pub fn orientation(&self) -> i32 {
        self.data.orientation.get()
    }
    pub fn set_orientation(&self, v: i32) {
        let old = self.data.orientation.replace(v);
        self.component.fire_property_change("orientation", &Value::Int(old), &Value::Int(v));
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn is_rollover_enabled(&self) -> bool {
        self.data.rollover_enabled.get()
    }
    pub fn set_rollover_enabled(&self, v: bool) {
        self.data.rollover_enabled.set(v);
    }
    pub fn is_rollover(&self) -> bool {
        self.data.rollover.get()
    }
    pub fn set_rollover(&self, v: bool) {
        let old = self.data.rollover.replace(v);
        if old != v {
            self.component.fire_property_change("ROLLOVER", &Value::Bool(old), &Value::Bool(v));
            self.component.repaint();
        }
    }
    /// Whether the gripper is highlighted, e.g. if something is being dragged.
    pub fn is_selected(&self) -> bool {
        self.data.selected.get()
    }
    pub fn set_selected(&self, v: bool) {
        let old = self.data.selected.replace(v);
        if old != v {
            self.component.fire_property_change("SELECTED", &Value::Bool(old), &Value::Bool(v));
            self.component.repaint();
        }
    }
}

/// Delegate for [`Gripper`]s. Uses the same dots as tool bars.
pub struct GripperUI;

impl ComponentUI for GripperUI {
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let i = c.insets();
        Some(Dimension::new(scale(8) + i.width(), scale(8) + i.height()))
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(p) = Gripper::of(c) else { return };
        let r = c.local_bounds();
        if p.is_rollover() || p.is_selected() {
            let key = if p.is_selected() { "Button.toolbar.selectedBackground" } else { "Button.toolbar.hoverBackground" };
            if let Some(bg) = ui_manager::get_color(key) {
                g.set_color(bg);
                g.fill_rect(0, 0, r.width, r.height);
            }
        }
        g.set_color(ui_manager::get_color("ToolBar.gripColor").unwrap_or(Color::GRAY));
        let r = r.inset(c.insets());
        // use the available length
        let horizontal = p.orientation() == VERTICAL;
        let length = if horizontal { r.width } else { r.height };
        let dots = (length / scale(4)).clamp(1, 4);
        g.with_saved(|g| {
            g.set_antialiasing(true);
            flatlaf::ui::flat_ui_utils::paint_grip(g, r.x, r.y, r.width, r.height, horizontal, dots, 2, 2, false);
        });
    }
    fn is_mouse_interested(&self, _c: Component) -> bool {
        true
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

//---- HeaderBox ----

struct HeaderData;

component_type! {
    /// A button that looks like a table header (`HeaderBox`).
    HeaderBox, HeaderData
}

impl HeaderBox {
    pub fn new(text: &str) -> HeaderBox {
        let c = JideButton::new(text).component();
        c.set_paint_filter(Some(Rc::new(|g, c, _| {
            let color = |state: &str| ui_manager::get_color(&format!("TableHeader.{state}"));
            let bg = if !c.is_enabled() {
                None
            } else if c.is_pressed() {
                color("pressedBackground")
            } else if c.is_rollover() {
                color("hoverBackground")
            } else {
                None
            };
            let (w, h, one) = (c.width(), c.height(), scale(1));
            if let Some(bg) = bg.or_else(|| color("background")) {
                g.set_color(bg);
                g.fill_rect(0, 0, w, h);
            }
            if let Some(line) = color("bottomSeparatorColor").or_else(|| color("separatorColor")) {
                g.set_color(line);
                g.fill_rect(0, h - one, w, one);
                g.fill_rect(w - one, 0, one, h);
            }
            // not the background of the button
            flatlaf::ui::with_ui::<FlatJideButtonUI, _>(c, |ui| ui.paint_contents(g, c));
        })));
        HeaderBox::attach(c, HeaderData)
    }
}

//---- PaintPanel ----

struct PaintData {
    paint: RefCell<Option<Paint>>,
    gradient: Cell<Option<(Color, Color)>>,
    vertical: Cell<bool>,
}

component_type! {
    /// A panel whose background is filled with a gradient or another paint (`PaintPanel`).
    PaintPanel, PaintData
}

impl PaintPanel {
    pub fn new(layout: Rc<dyn LayoutManager>) -> PaintPanel {
        let c = Component::panel(layout);
        let p = PaintPanel::attach(c, PaintData { paint: RefCell::default(), gradient: Cell::new(None), vertical: Cell::new(true) });
        c.set_painter(|g, c| {
            let Some(p) = PaintPanel::of(c).filter(|_| c.is_opaque()) else { return };
            let r = c.local_bounds();
            if let Some((start, end)) = p.data.gradient.get() {
                fill_gradient(g, r, start, end, p.data.vertical.get());
            } else if let Some(paint) = p.data.paint.borrow().clone() {
                g.with_saved(|g| {
                    g.set_paint(paint);
                    g.fill_rect(r.x, r.y, r.width, r.height);
                });
            }
        });
        p
    }
    pub fn background_paint(&self) -> Option<Paint> {
        self.data.paint.borrow().clone()
    }
    /// Fills the background with a paint, e.g. with a [texture](Paint::Texture).
    pub fn set_background_paint(&self, p: Option<Paint>) {
        *self.data.paint.borrow_mut() = p;
        self.data.gradient.set(None);
        self.component.repaint();
    }
    /// Start and end color of the gradient.
    pub fn gradient(&self) -> Option<(Color, Color)> {
        self.data.gradient.get()
    }
    pub fn is_vertical(&self) -> bool {
        self.data.vertical.get()
    }
    pub fn set_gradient_paint(&self, start: Color, end: Color, vertical: bool) {
        self.data.gradient.set(Some((start, end)));
        self.data.vertical.set(vertical);
        self.component.repaint();
    }
}

/// Fills a rectangle with a horizontal or vertical gradient (`JideSwingUtilities.fillGradient()`, `FastGradientPainter`).
pub fn fill_gradient(g: &mut Graphics2D, r: Rectangle, start: Color, end: Color, vertical: bool) {
    let (x, y) = (r.x as f32, r.y as f32);
    let (x2, y2) = if vertical { (x, y + r.height as f32) } else { (x + r.width as f32, y) };
    g.with_saved(|g| {
        g.set_paint(Paint::Gradient { x1: x, y1: y, color1: start, x2, y2, color2: end });
        g.fill_rect(r.x, r.y, r.width, r.height);
    });
}

/// Creates an image with the shadow of another image (`ShadowFactory`). It is `size` pixels larger at each side.
pub fn create_shadow(image: &Image, size: u32, opacity: f32, color: Color) -> Option<Image> {
    let (w, h) = (image.width() + 2 * size, image.height() + 2 * size);
    let source = image.to_argb();
    let mut alpha = vec![0f32; (w * h) as usize];
    for y in 0..image.height() {
        for x in 0..image.width() {
            alpha[((y + size) * w + x + size) as usize] = (source[(y * image.width() + x) as usize] >> 24) as f32;
        }
    }
    // two passes with the average of the neighbors in each direction
    let radius = (size / 2).max(1) as i64;
    for _ in 0..2 {
        for (length, count, step, line) in [(w, h, 1, w), (h, w, w, 1)] {
            for l in 0..count {
                let at = |i: i64| (l * line) as i64 + i * step as i64;
                let values: Vec<f32> = (0..length as i64).map(|i| alpha[at(i) as usize]).collect();
                for i in 0..length as i64 {
                    let sum: f32 = (i - radius..=i + radius).filter_map(|k| usize::try_from(k).ok().and_then(|k| values.get(k))).sum();
                    alpha[at(i) as usize] = sum / (2 * radius + 1) as f32;
                }
            }
        }
    }
    let argb: Vec<u32> = alpha.iter().map(|a| ((a * opacity).round() as u32) << 24 | color.rgb_u32() & 0xffffff).collect();
    Image::from_argb(w, h, &argb)
}
