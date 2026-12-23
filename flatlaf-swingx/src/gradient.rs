//! Editor for gradients (`JXGradientChooser`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{Graphics2D, Paint, Shape, Stroke};
use flatlaf::swing::button::ButtonGroup;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::swing::spinner::NumberModel;
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::event::{Event, MouseButton, MouseEventKind};
use flatlaf::ui::titled_border::TitledBorder;
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::{Color, Component, Dimension, Value};

use crate::multi_thumb::{JXMultiThumbSlider, MultiThumbModel, Thumb, ThumbEvent};
use crate::paint_utils::{checker_paint, remove_alpha, set_alpha};
use crate::separator::JXColorSelectionButton;
use crate::strings::text;

/// Repetition of a gradient outside of its points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CycleMethod {
    None,
    Reflect,
    Repeat,
}

/// Parts of a gradient with multiple colors.
#[derive(Clone, Debug, PartialEq)]
pub struct GradientParts {
    pub radial: bool,
    pub cycle: CycleMethod,
    /// start, or center of a radial gradient
    pub start: (f32, f32),
    /// end, or point at the edge of a radial gradient
    pub end: (f32, f32),
    pub stops: Vec<(f32, Color)>,
}

impl GradientParts {
    /// Returns `None` if the paint is not a gradient.
    pub fn from_paint(p: &Paint) -> Option<GradientParts> {
        let stops = |f: &[f32], c: &[Color]| f.iter().copied().zip(c.iter().copied()).collect();
        Some(match p {
            Paint::Gradient { x1, y1, color1, x2, y2, color2 } => {
                GradientParts { radial: false, cycle: CycleMethod::None, start: (*x1, *y1), end: (*x2, *y2), stops: vec![(0.0, *color1), (1.0, *color2)] }
            }
            Paint::LinearGradient { x1, y1, x2, y2, fractions, colors } => {
                GradientParts { radial: false, cycle: CycleMethod::None, start: (*x1, *y1), end: (*x2, *y2), stops: stops(fractions, colors) }
            }
            Paint::RadialGradient { x, y, radius, fractions, colors } => {
                GradientParts { radial: true, cycle: CycleMethod::None, start: (*x, *y), end: (*x + *radius, *y), stops: stops(fractions, colors) }
            }
            Paint::Cyclic { gradient, reflect } => {
                GradientParts { cycle: if *reflect { CycleMethod::Reflect } else { CycleMethod::Repeat }, ..GradientParts::from_paint(gradient)? }
            }
            Paint::Color(_) | Paint::Texture { .. } => return None,
        })
    }
    pub fn to_paint(&self) -> Paint {
        let mut stops = self.stops.clone();
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (fractions, colors) = stops.into_iter().unzip();
        let ((x1, y1), (x2, y2)) = (self.start, self.end);
        let p = if self.radial {
            Paint::RadialGradient { x: x1, y: y1, radius: (x2 - x1).hypot(y2 - y1).max(0.1), fractions, colors }
        } else {
            Paint::LinearGradient { x1, y1, x2, y2, fractions, colors }
        };
        match self.cycle {
            CycleMethod::None => p,
            c => Paint::Cyclic { gradient: Box::new(p), reflect: c == CycleMethod::Reflect },
        }
    }
}

/// Text for debugging, e.g. `LinearGradientPaint[#ffff0000:0.0, #ff0000ff:1.0, ]`.
pub fn gradient_to_string(p: &Paint) -> String {
    let Some(g) = GradientParts::from_paint(p) else { return format!("{p:?}") };
    let stops: String = g.stops.iter().map(|(f, c)| format!("#{:02x}{:02x}{:02x}{:02x}:{f:?}, ", c.alpha(), c.red(), c.green(), c.blue())).collect();
    format!("{}GradientPaint[{stops}]", if g.radial { "Radial" } else { "Linear" })
}

//---- renderers ----

/// Paints the colors of the thumbs as gradient (`GradientTrackRenderer`).
pub fn paint_gradient_track(g: &mut Graphics2D, s: &JXMultiThumbSlider<Color>) {
    let (x, y, w, h) = (scale(6), scale(12), s.width() - scale(12), scale(20));
    let thumbs = s.model().sorted_thumbs();
    if w <= 0 || thumbs.is_empty() {
        return;
    }
    let (min, max) = (s.model().minimum(), s.model().maximum());
    g.set_paint(checker_paint(Color::WHITE, Color::rgb(192, 192, 192), scale(12)));
    g.fill_rect(x, y, w, h);
    let fractions = thumbs.iter().map(|t| (t.position - min) / (max - min)).collect();
    g.set_paint(Paint::LinearGradient { x1: x as f32, y1: 0.0, x2: (x + w) as f32, y2: 0.0, fractions, colors: thumbs.iter().map(|t| t.value).collect() });
    g.fill_rect(x, y, w, h);
    g.set_color(Color::BLACK);
    g.draw_rect(x, y, w - 1, h);
}

/// Paints thumbs as squares with their color (`GradientThumbRenderer`).
pub fn paint_gradient_thumb(g: &mut Graphics2D, s: &JXMultiThumbSlider<Color>, index: usize, selected: bool, r: flatlaf::Rectangle) {
    let Some(t) = s.model().thumb(index) else { return };
    g.set_color(remove_alpha(t.value));
    g.fill_rect(r.x, r.y, r.width - 1, r.height - 1);
    if selected {
        g.set_color(flatlaf::ui_manager::get_color("Component.focusedBorderColor").unwrap_or(Color::BLACK));
        g.draw_rect(r.x, r.y, r.width - 2, r.height - 2);
    }
}

//---- GradientPreviewPanel ----

struct PreviewData {
    gradient: RefCell<GradientParts>,
    reversed: Cell<bool>,
    /// dragged handle and whether it is the start
    dragging: Cell<Option<bool>>,
}

component_type! {
    /// Shows a gradient. The user can drag its start and end points (`GradientPreviewPanel`).
    ///
    /// Fires [change listeners](Component::on_change) if the user has moved a point.
    GradientPreviewPanel, PreviewData
}

impl GradientPreviewPanel {
    #[allow(clippy::new_without_default)]
    pub fn new() -> GradientPreviewPanel {
        let c = Component::panel(BorderLayout::new(0, 0));
        c.set_preferred_size(Some(Dimension::new(scale(130), scale(130))));
        let at = |v: i32| scale(v) as f32;
        let gradient = GradientParts { radial: false, cycle: CycleMethod::None, start: (at(10), at(10)), end: (at(80), at(10)), stops: Vec::new() };
        let p = GradientPreviewPanel::attach(c, PreviewData { gradient: RefCell::new(gradient), reversed: Cell::default(), dragging: Cell::default() });
        c.set_painter(|g, c| {
            if let Some(p) = GradientPreviewPanel::of(c) {
                p.paint(g);
            }
        });
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| GradientPreviewPanel::of(c).is_some_and(|p| p.handle_event(e))));
        p
    }
    fn update(&self, f: impl FnOnce(&mut GradientParts)) {
        f(&mut self.data.gradient.borrow_mut());
        self.component.repaint();
    }
    /// The gradient without reversing it.
    pub fn parts(&self) -> GradientParts {
        self.data.gradient.borrow().clone()
    }
    /// The gradient as it is shown; `None` if there are no colors.
    pub fn gradient(&self) -> Option<Paint> {
        let mut p = self.parts();
        if p.stops.is_empty() {
            return None;
        }
        if self.is_reversed() {
            p.stops.iter_mut().for_each(|s| s.0 = 1.0 - s.0);
        }
        Some(p.to_paint())
    }
    /// Does nothing if the paint is not a gradient.
    pub fn set_gradient(&self, p: &Paint) {
        if let Some(parts) = GradientParts::from_paint(p) {
            self.data.reversed.set(false);
            self.update(|g| *g = parts);
        }
    }
    pub fn set_stops(&self, stops: Vec<(f32, Color)>) {
        self.update(|g| g.stops = stops);
    }
    pub fn is_radial(&self) -> bool {
        self.data.gradient.borrow().radial
    }
    pub fn set_radial(&self, v: bool) {
        self.update(|g| g.radial = v);
    }
    pub fn cycle_method(&self) -> CycleMethod {
        self.data.gradient.borrow().cycle
    }
    pub fn set_cycle_method(&self, c: CycleMethod) {
        self.update(|g| g.cycle = c);
    }
    pub fn is_reversed(&self) -> bool {
        self.data.reversed.get()
    }
    pub fn set_reversed(&self, v: bool) {
        self.data.reversed.set(v);
        self.component.repaint();
    }

    fn paint(&self, g: &mut Graphics2D) {
        let c = self.component;
        g.set_paint(checker_paint(Color::WHITE, Color::rgb(128, 128, 128), scale(20)));
        g.fill_rect(0, 0, c.width(), c.height());
        let Some(p) = self.gradient() else { return };
        g.set_paint(p);
        g.fill_rect(0, 0, c.width(), c.height());
        // the points are visible on dark and light colors
        let parts = self.parts();
        let ((x1, y1), (x2, y2)) = (parts.start, parts.end);
        g.set_antialiasing(true);
        let gray = Color::rgb(130, 130, 130);
        for (color, d, line) in [(Color::BLACK, 9.0, false), (gray, 0.0, true), (Color::WHITE, 7.0, false)] {
            g.set_color(color);
            g.set_stroke(Stroke::new(scale_f(1.0)));
            if line {
                g.draw_line_f(x1, y1, x2, y2);
                continue;
            }
            let d = scale_f(d);
            for (x, y) in [parts.start, parts.end] {
                g.draw(&Shape::ellipse(x - d / 2.0, y - d / 2.0, d, d));
            }
        }
    }
    fn handle_event(&self, e: &Event) -> bool {
        let Event::Mouse(m) = e else { return false };
        let (x, y) = (m.x as f32, m.y as f32);
        match m.kind {
            MouseEventKind::Pressed if m.button == MouseButton::Left && self.component.is_enabled() => {
                let p = self.parts();
                let near = |q: (f32, f32)| (q.0 - x).hypot(q.1 - y) <= scale_f(6.0);
                let start = near(p.start);
                self.data.dragging.set((start || near(p.end)).then_some(start));
                self.data.dragging.get().is_some()
            }
            MouseEventKind::Dragged => {
                let Some(start) = self.data.dragging.get() else { return false };
                self.update(|g| match (start, g.radial) {
                    // the radius remains the same if the center is moved
                    (true, true) => {
                        g.end = (g.end.0 + x - g.start.0, g.end.1 + y - g.start.1);
                        g.start = (x, y);
                    }
                    (true, false) => g.start = (x, y),
                    (false, _) => g.end = (x, y),
                });
                self.component.fire(ListenerKind::Change);
                true
            }
            MouseEventKind::Released => self.data.dragging.take().is_some(),
            _ => false,
        }
    }
}

//---- JXGradientChooser ----

struct ChooserData {
    slider: JXMultiThumbSlider<Color>,
    preview: GradientPreviewPanel,
    add: Component,
    delete: Component,
    hex: Component,
    color: JXColorSelectionButton,
    location: Component,
    opacity: Component,
    opacity_slider: Component,
    style: Component,
    cycles: [Component; 3],
    reverse: Component,
    /// components are updated from the gradient
    updating: Cell<bool>,
}

component_type! {
    /// Panel for editing a gradient: its colors, their locations and opacities, start and end
    /// point, and whether it is linear or radial (`JXGradientChooser`).
    ///
    /// Fires [change listeners](Component::on_change) if the gradient was changed.
    JXGradientChooser, ChooserData
}

fn number(spinner: Component, default: f64) -> f64 {
    match spinner.spinner_value() {
        Value::Int(i) => i as f64,
        Value::Float(f) => f as f64,
        _ => default,
    }
}

const CYCLES: [CycleMethod; 3] = [CycleMethod::None, CycleMethod::Reflect, CycleMethod::Repeat];

impl JXGradientChooser {
    /// A chooser with a gradient from black over red to white.
    #[allow(clippy::new_without_default)]
    pub fn new() -> JXGradientChooser {
        let percent = || {
            let s = Component::spinner(Rc::new(NumberModel::int(100, Some(0), Some(100), 1)));
            s.set_enabled(false);
            s
        };
        let t = |key: &str| text(&format!("GradientChooser.{key}"));
        let slider = JXMultiThumbSlider::new();
        slider.set_track_renderer(paint_gradient_track);
        slider.set_thumb_renderer(paint_gradient_thumb);
        let d = ChooserData {
            slider,
            preview: GradientPreviewPanel::new(),
            add: Component::button(&t("add")),
            delete: Component::button(&t("delete")),
            hex: Component::text_field("", 6),
            color: JXColorSelectionButton::new(Color::BLACK),
            location: percent(),
            opacity: percent(),
            opacity_slider: Component::slider(flatlaf::swing::constants::HORIZONTAL, 0, 100, 50),
            style: Component::combo_box([t("linear"), t("radial")]),
            cycles: ["none", "reflect", "repeat"].map(|k| Component::radio_button(&t(k))),
            reverse: Component::check_box(&t("reverse")),
            updating: Cell::default(),
        };
        d.opacity_slider.set_preferred_size(Some(Dimension::new(scale(88), scale(25))));

        let top = Component::panel(MigLayout::new("insets 0,gap 4 4", "[right][][80,grow,fill][88,center]", "[35][]8[][][]"));
        top.set_border(Some(Rc::new(TitledBorder::new(&t("gradient")))));
        top.add_to(d.slider.component(), "cell 0 0 4 1,grow");
        top.add_to(d.add, "cell 0 1 4 1,alignx right,split 2,sizegroup b");
        top.add_to(d.delete, "cell 0 1,sizegroup b");
        for (row, key, c, sign) in [(2, "color", d.hex, "#"), (3, "location", d.location, "%"), (4, "opacity", d.opacity, "%")] {
            top.add_to(Component::label(&t(key)), &format!("cell 0 {row}"));
            top.add_to(Component::label(sign), &format!("cell 1 {row}"));
            top.add_to(c, &format!("cell 2 {row}"));
        }
        top.add_to(d.color.component(), "cell 3 2");
        top.add_to(d.opacity_slider, "cell 3 4");

        let options = Component::panel(MigLayout::new("insets 0,gap 6 8", "[right][fill]", "[][][][][]"));
        options.add_to(Component::label(&t("style")), "cell 0 0");
        options.add_to(d.style, "cell 1 0");
        options.add_to(Component::label(&t("type")), "cell 0 1");
        let group = ButtonGroup::new();
        for (i, b) in d.cycles.iter().enumerate() {
            group.add(*b);
            options.add_to(*b, &format!("cell 1 {}", i + 1));
        }
        d.cycles[0].set_selected(true);
        options.add_to(d.reverse, "cell 1 4");
        let bottom = Component::panel(MigLayout::new("insets 0,gap 9", "[][grow,fill]", "[grow,fill]"));
        bottom.set_border(Some(Rc::new(TitledBorder::new(&t("preview")))));
        bottom.add_to(options, "aligny top");
        bottom.add(d.preview.component());

        let c = Component::panel(BorderLayout::new(0, 0));
        c.add_with(top, "North");
        c.add_with(bottom, "Center");
        let chooser = JXGradientChooser::attach(c, d);
        chooser.add_listeners();
        let stops = [(0.0, Color::BLACK), (0.5, Color::rgb(255, 0, 0)), (1.0, Color::WHITE)];
        chooser.set_stops(&stops);
        chooser
    }

    fn add_listeners(&self) {
        let c = self.component;
        let d = &self.data;
        // listeners get the chooser from the component, because it must not refer to itself
        let with = move |f: fn(&JXGradientChooser)| {
            move || {
                if let Some(s) = JXGradientChooser::of(c).filter(|s| !s.data.updating.get()) {
                    f(&s);
                }
            }
        };
        let f = with(JXGradientChooser::selection_changed);
        d.slider.on_thumb_event(move |e| {
            if !matches!(e, ThumbEvent::Pressed { .. }) {
                f();
            }
        });
        let f = with(JXGradientChooser::changed);
        d.preview.on_change(move |_| f());
        let f = with(|s| {
            let i = s.data.slider.model().add(0.2, Color::BLACK);
            s.data.slider.set_selected_index(Some(i));
        });
        d.add.on_action(move |_| f());
        let f = with(JXGradientChooser::delete_selected);
        d.delete.on_action(move |_| f());
        let f = with(|s| {
            let v = number(s.data.location, 0.0);
            if let Some(i) = s.data.slider.selected_index() {
                s.data.slider.model().set_position(i, v as f32 / 100.0);
            }
            s.selection_changed();
        });
        d.location.on_change(move |_| f());
        let f = with(|s| s.set_opacity(number(s.data.opacity, 100.0)));
        d.opacity.on_change(move |_| f());
        let f = with(|s| s.set_opacity(s.data.opacity_slider.value() as f64));
        d.opacity_slider.on_change(move |_| f());
        let f = with(|s| s.set_color(s.data.color.color()));
        d.color.on_change(move |_| f());
        let f = with(|s| {
            // an invalid text is replaced by the current color
            match flatlaf::defaults::loader::parse_color(&format!("#{}", s.data.hex.text().trim().trim_start_matches('#'))) {
                Ok(c) => s.set_color(c),
                Err(_) => s.selection_changed(),
            }
        });
        d.hex.on_action(move |_| f());
        let f = with(|s| {
            s.data.preview.set_radial(s.data.style.selected_index() == Some(1));
            s.changed();
        });
        d.style.on_action(move |_| f());
        for b in d.cycles {
            let f = with(|s| {
                let i = s.data.cycles.iter().position(|b| b.is_selected()).unwrap_or(0);
                s.data.preview.set_cycle_method(CYCLES[i]);
                s.changed();
            });
            b.on_action(move |_| f());
        }
        let f = with(|s| {
            s.data.preview.set_reversed(s.data.reverse.is_selected());
            s.changed();
        });
        d.reverse.on_action(move |_| f());
    }

    fn selected(&self) -> Option<(usize, Thumb<Color>)> {
        let i = self.data.slider.selected_index()?;
        Some((i, self.data.slider.model().thumb(i)?))
    }
    fn set_color(&self, c: Color) {
        if let Some((i, t)) = self.selected() {
            self.data.slider.model().set_value(i, set_alpha(c, t.value.alpha() as u8));
        }
        self.selection_changed();
    }
    fn set_opacity(&self, percent: f64) {
        if let Some((i, t)) = self.selected() {
            self.data.slider.model().set_value(i, set_alpha(t.value, (percent * 2.55) as u8));
        }
        self.selection_changed();
    }
    /// Deletes the selected color. At least two colors remain.
    fn delete_selected(&self) {
        if let Some((i, _)) = self.selected().filter(|_| self.data.slider.model().len() > 2) {
            self.data.slider.model().remove(i);
        }
    }
    /// Updates components for the selected thumb.
    fn selection_changed(&self) {
        let d = &self.data;
        let t = self.selected().map(|s| s.1);
        d.updating.set(true);
        for c in [d.hex, d.color.component(), d.location, d.opacity, d.opacity_slider] {
            c.set_enabled(t.is_some());
        }
        d.delete.set_enabled(t.is_some() && d.slider.model().len() > 2);
        if let Some(t) = &t {
            let c = t.value;
            d.hex.set_text(&format!("{:02x}{:02x}{:02x}", c.red(), c.green(), c.blue()));
            d.color.set_color(remove_alpha(c));
            d.location.set_spinner_value(Value::Int((t.position * 100.0).round() as i32));
            let percent = (c.alpha() as f64 / 2.55).round() as i32;
            d.opacity.set_spinner_value(Value::Int(percent));
            d.opacity_slider.set_value(percent);
        }
        d.updating.set(false);
        self.changed();
    }
    fn changed(&self) {
        self.data.preview.set_stops(self.data.slider.model().sorted_thumbs().iter().map(|t| (t.position, t.value)).collect());
        self.component.fire(ListenerKind::Change);
    }
    fn set_stops(&self, stops: &[(f32, Color)]) {
        let m = MultiThumbModel::new();
        stops.iter().for_each(|(p, c)| {
            m.add(*p, *c);
        });
        self.data.slider.set_model(m);
        self.selection_changed();
    }

    /// The gradient, which has coordinates of the preview.
    pub fn gradient(&self) -> Paint {
        self.data.preview.gradient().unwrap_or(Paint::Color(Color::BLACK))
    }
    /// Does nothing if the paint is not a gradient.
    pub fn set_gradient(&self, p: &Paint) {
        let Some(parts) = GradientParts::from_paint(p) else { return };
        let d = &self.data;
        d.preview.set_gradient(p);
        d.updating.set(true);
        d.style.set_selected_index(Some(parts.radial as usize));
        d.cycles[CYCLES.iter().position(|c| *c == parts.cycle).unwrap_or(0)].set_selected(true);
        d.reverse.set_selected(false);
        d.updating.set(false);
        self.set_stops(&parts.stops);
    }
    /// Slider with the colors.
    pub fn slider(&self) -> JXMultiThumbSlider<Color> {
        self.data.slider.clone()
    }
    pub fn preview(&self) -> GradientPreviewPanel {
        self.data.preview.clone()
    }

    /// Shows a dialog for editing a gradient. `on_close` gets `None` if it was canceled.
    pub fn show_dialog(parent: Option<Component>, title: &str, initial: Option<&Paint>, on_close: impl FnOnce(Option<Paint>) + 'static) -> Component {
        use flatlaf::swing::option_pane::{show_confirm_dialog, OK_CANCEL_OPTION, OK_OPTION, PLAIN_MESSAGE};
        let chooser = JXGradientChooser::new();
        if let Some(p) = initial {
            chooser.set_gradient(p);
        }
        let c = chooser.component;
        show_confirm_dialog(parent, c, Some(title), OK_CANCEL_OPTION, PLAIN_MESSAGE, move |r| {
            on_close((r == OK_OPTION).then(|| chooser.gradient()));
        })
    }
}
