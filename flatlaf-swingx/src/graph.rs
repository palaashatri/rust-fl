//! Graphs of functions (`JXGraph`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{Graphics2D, Path2D, Shape, Stroke};
use flatlaf::swing::layout::BorderLayout;
use flatlaf::ui::component::Cursor;
use flatlaf::ui::event::{Event, MouseButton, MouseEventKind};
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::{Color, Component, Dimension};

/// Visible area of a graph. `x` and `y` are the lowest values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphView {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl GraphView {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> GraphView {
        GraphView { x, y, width, height }
    }
    fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

type Plot = Rc<dyn Fn(f64) -> f64>;

struct Data {
    view: Cell<GraphView>,
    /// view and distances of grid lines for [`JXGraph::reset_view`]
    default_view: Cell<(GraphView, f64, f64)>,
    origin: Cell<(f64, f64)>,
    major: Cell<(f64, f64)>,
    minor: Cell<(u32, u32)>,
    plots: RefCell<Vec<(u64, Color, Plot)>>,
    next_id: Cell<u64>,
    axis_painted: Cell<bool>,
    grid_painted: Cell<bool>,
    text_painted: Cell<bool>,
    background_painted: Cell<bool>,
    input_enabled: Cell<bool>,
    axis_color: Cell<Option<Color>>,
    major_color: Cell<Option<Color>>,
    minor_color: Cell<Option<Color>>,
    drag: Cell<Option<(i32, i32)>>,
}

component_type! {
    /// Shows the graphs of functions (`JXGraph`). The visible area can be moved by dragging the
    /// mouse and zoomed with the mouse wheel.
    JXGraph, Data
}

/// Part of the grid color between background and foreground.
const MAJOR: f32 = 73.0 / 255.0;
const MINOR: f32 = 35.0 / 255.0;
const ZOOM: f64 = 1.1;

impl JXGraph {
    /// A graph that shows values from -1 to 1.
    #[allow(clippy::new_without_default)]
    pub fn new() -> JXGraph {
        JXGraph::with_view(GraphView::new(-1.0, -1.0, 2.0, 2.0))
    }
    /// The axes cross in the center of the visible area.
    pub fn with_view(view: GraphView) -> JXGraph {
        let c = Component::panel(BorderLayout::new(0, 0));
        c.set_preferred_size(Some(Dimension::new(scale(400), scale(400))));
        let data = Data {
            view: Cell::new(view),
            default_view: Cell::new((view, 0.2, 0.2)),
            origin: Cell::new(view.center()),
            major: Cell::new((0.2, 0.2)),
            minor: Cell::new((4, 4)),
            plots: RefCell::default(),
            next_id: Cell::new(1),
            axis_painted: Cell::new(true),
            grid_painted: Cell::new(true),
            text_painted: Cell::new(true),
            background_painted: Cell::new(true),
            input_enabled: Cell::new(true),
            axis_color: Cell::default(),
            major_color: Cell::default(),
            minor_color: Cell::default(),
            drag: Cell::default(),
        };
        let graph = JXGraph::attach(c, data);
        c.set_painter(|g, c| {
            if let Some(graph) = JXGraph::of(c) {
                graph.paint(g);
            }
        });
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| JXGraph::of(c).is_some_and(|g| g.handle_event(e))));
        graph
    }

    /// Adds a function and returns an ID for removing it.
    pub fn add_plot(&self, color: Color, f: impl Fn(f64) -> f64 + 'static) -> u64 {
        let id = self.data.next_id.get();
        self.data.next_id.set(id + 1);
        self.data.plots.borrow_mut().push((id, color, Rc::new(f)));
        self.component.repaint();
        id
    }
    pub fn remove_plot(&self, id: u64) {
        self.data.plots.borrow_mut().retain(|p| p.0 != id);
        self.component.repaint();
    }
    pub fn remove_all_plots(&self) {
        self.data.plots.borrow_mut().clear();
        self.component.repaint();
    }

    pub fn view(&self) -> GraphView {
        self.data.view.get()
    }
    pub fn set_view(&self, v: GraphView) {
        self.data.view.set(v);
        self.data.default_view.set((v, self.data.major.get().0, self.data.major.get().1));
        self.component.repaint();
    }
    /// Sets the visible area. The axes cross in its center.
    pub fn set_view_and_origin(&self, v: GraphView) {
        self.data.origin.set(v.center());
        self.set_view(v);
    }
    /// Reverts changes that the user has made with the mouse.
    pub fn reset_view(&self) {
        let (v, x, y) = self.data.default_view.get();
        self.data.view.set(v);
        self.data.major.set((x, y));
        self.component.repaint();
    }
    pub fn origin(&self) -> (f64, f64) {
        self.data.origin.get()
    }
    /// Point at which the axes cross.
    pub fn set_origin(&self, x: f64, y: f64) {
        self.data.origin.set((x, y));
        self.component.repaint();
    }
    pub fn major(&self) -> (f64, f64) {
        self.data.major.get()
    }
    /// Distances of the major grid lines, which must be greater than zero.
    pub fn set_major(&self, x: f64, y: f64) {
        assert!(x > 0.0 && y > 0.0, "distance of major grid lines must be > 0");
        self.data.major.set((x, y));
        self.set_view(self.view());
    }
    pub fn minor_count(&self) -> (u32, u32) {
        self.data.minor.get()
    }
    /// Number of parts between two major grid lines.
    pub fn set_minor_count(&self, x: u32, y: u32) {
        self.data.minor.set((x, y));
        self.component.repaint();
    }

    fn set_flag(&self, f: &Cell<bool>, v: bool) {
        f.set(v);
        self.component.repaint();
    }
    pub fn set_axis_painted(&self, v: bool) {
        self.set_flag(&self.data.axis_painted, v);
    }
    pub fn set_grid_painted(&self, v: bool) {
        self.set_flag(&self.data.grid_painted, v);
    }
    pub fn set_text_painted(&self, v: bool) {
        self.set_flag(&self.data.text_painted, v);
    }
    pub fn set_background_painted(&self, v: bool) {
        self.set_flag(&self.data.background_painted, v);
        self.component.set_opaque(v);
    }
    /// Whether the visible area can be changed with the mouse.
    pub fn set_input_enabled(&self, v: bool) {
        self.data.input_enabled.set(v);
    }
    pub fn is_input_enabled(&self) -> bool {
        self.data.input_enabled.get()
    }
    /// Colors of axes, major and minor grid lines; `None` for colors that fit to the theme.
    pub fn set_colors(&self, axis: Option<Color>, major_grid: Option<Color>, minor_grid: Option<Color>) {
        self.data.axis_color.set(axis);
        self.data.major_color.set(major_grid);
        self.data.minor_color.set(minor_grid);
        self.component.repaint();
    }

    //---- conversion ----

    pub fn x_to_pixel(&self, x: f64) -> f64 {
        let v = self.view();
        (x - v.x) / v.width * self.component.width() as f64
    }
    pub fn y_to_pixel(&self, y: f64) -> f64 {
        let v = self.view();
        (v.y + v.height - y) / v.height * self.component.height() as f64
    }
    pub fn pixel_to_x(&self, px: f64) -> f64 {
        let v = self.view();
        v.x + px * v.width / self.component.width().max(1) as f64
    }
    pub fn pixel_to_y(&self, py: f64) -> f64 {
        let v = self.view();
        v.y + v.height - py * v.height / self.component.height().max(1) as f64
    }

    //---- painting ----

    fn paint(&self, g: &mut Graphics2D) {
        let (c, d) = (self.component, &self.data);
        let (w, h) = (c.width(), c.height());
        let bg = flatlaf::ui_manager::get_color("TextArea.background").unwrap_or(Color::rgb(255, 255, 255));
        // use the background only if it is not that of other panels
        let bg = c.background().filter(|b| Some(*b) != flatlaf::ui_manager::get_color("Panel.background")).unwrap_or(bg);
        let fg = c.foreground().unwrap_or(Color::rgb(0, 0, 0));
        if d.background_painted.get() {
            g.set_color(bg);
            g.fill_rect(0, 0, w, h);
        }
        let v = self.view();
        if v.width <= 0.0 || v.height <= 0.0 || w <= 0 || h <= 0 {
            return;
        }
        let mix = |part: f32| crate::paint_utils::interpolate(bg, fg, part);
        let (origin, major, minor) = (d.origin.get(), d.major.get(), d.minor.get());
        g.set_antialiasing(true);
        if d.grid_painted.get() {
            g.set_color(d.minor_color.get().unwrap_or(mix(MINOR)));
            for (vertical, step, n) in [(true, major.0, minor.0), (false, major.1, minor.1)] {
                if n > 0 {
                    self.lines(vertical, step / n as f64).into_iter().for_each(|p| self.grid_line(g, vertical, p.1));
                }
            }
            g.set_color(d.major_color.get().unwrap_or(mix(MAJOR)));
            for (vertical, step) in [(true, major.0), (false, major.1)] {
                self.lines(vertical, step).into_iter().for_each(|p| self.grid_line(g, vertical, p.1));
            }
        }
        if d.axis_painted.get() {
            g.set_color(d.axis_color.get().unwrap_or(fg));
            let (x, y) = (self.x_to_pixel(origin.0), self.y_to_pixel(origin.1));
            self.grid_line(g, true, x);
            self.grid_line(g, false, y);
            let tick = scale(3);
            for (_, p) in self.lines(true, major.0) {
                g.fill_rect(p.round() as i32, y.round() as i32 - tick, scale(1), 2 * tick + scale(1));
            }
            for (_, p) in self.lines(false, major.1) {
                g.fill_rect(x.round() as i32 - tick, p.round() as i32, 2 * tick + scale(1), scale(1));
            }
        }
        if d.text_painted.get() {
            self.paint_texts(g, fg);
        }
        g.set_stroke(Stroke::new(scale_f(1.0)));
        for (_, color, f) in d.plots.borrow().iter() {
            g.set_color(*color);
            if let Some(p) = self.plot_path(f) {
                g.draw(&Shape::Path(p));
            }
        }
    }
    fn paint_texts(&self, g: &mut Graphics2D, fg: Color) {
        let (origin, major) = (self.origin(), self.major());
        let (x0, y0) = (self.x_to_pixel(origin.0).round() as i32, self.y_to_pixel(origin.1).round() as i32);
        let fm = self.component.font_metrics();
        let below = y0 + scale(3) + fm.ascent();
        let beside = x0 + scale(5);
        g.set_color(fg);
        for (v, p) in self.lines(true, major.0) {
            if !is_zero(v - origin.0, major.0) {
                g.draw_string(&text(v), p.round() as f32, below as f32);
            }
        }
        for (v, p) in self.lines(false, major.1) {
            if !is_zero(v - origin.1, major.1) {
                g.draw_string(&text(v), beside as f32, p.round() as f32);
            }
        }
        g.draw_string(&format!("{}; {}", text(origin.0), text(origin.1)), beside as f32, below as f32);
    }
    /// Values and locations of visible grid lines, which are aligned to the origin.
    fn lines(&self, vertical: bool, step: f64) -> Vec<(f64, f64)> {
        let (v, o) = (self.view(), self.origin());
        let (min, size, origin) = if vertical { (v.x, v.width, o.0) } else { (v.y, v.height, o.1) };
        // skip lines that would fill the whole area
        let pixels = if vertical { self.component.width() } else { self.component.height() };
        if size / step > pixels as f64 / 2.0 {
            return Vec::new();
        }
        let first = ((min - origin) / step - 1e-9).ceil() as i64;
        let last = ((min + size - origin) / step + 1e-9).floor() as i64;
        let line = |n: i64| {
            let value = origin + n as f64 * step;
            (value, if vertical { self.x_to_pixel(value) } else { self.y_to_pixel(value) })
        };
        (first..=last).map(line).collect()
    }
    fn grid_line(&self, g: &mut Graphics2D, vertical: bool, p: f64) {
        let p = p.round() as i32;
        if vertical {
            g.fill_rect(p, 0, scale(1), self.component.height());
        } else {
            g.fill_rect(0, p, self.component.width(), scale(1));
        }
    }
    fn plot_path(&self, f: &Plot) -> Option<Path2D> {
        let mut path = Path2D::new();
        let (mut connected, mut any) = (false, false);
        // limit coordinates to a range that can be painted
        let h = self.component.height() as f64;
        for px in 0..=self.component.width() {
            let y = f(self.pixel_to_x(px as f64));
            if !y.is_finite() {
                connected = false;
                continue;
            }
            let (x, y) = (px as f32, self.y_to_pixel(y).clamp(-h, 2.0 * h) as f32);
            if connected {
                path.line_to(x, y);
                any = true;
            } else {
                path.move_to(x, y);
            }
            connected = true;
        }
        any.then_some(path)
    }

    //---- events ----

    fn handle_event(&self, e: &Event) -> bool {
        let (c, d) = (self.component, &self.data);
        if !c.is_enabled() || !d.input_enabled.get() {
            return false;
        }
        match e {
            Event::Mouse(m) => match m.kind {
                MouseEventKind::Pressed if m.button == MouseButton::Left => {
                    d.drag.set(Some((m.x, m.y)));
                    c.set_cursor(Cursor::Move);
                    true
                }
                MouseEventKind::Dragged => {
                    let Some((x, y)) = d.drag.replace(d.drag.get().map(|_| (m.x, m.y))) else { return false };
                    let mut v = self.view();
                    v.x -= (m.x - x) as f64 * v.width / c.width() as f64;
                    v.y += (m.y - y) as f64 * v.height / c.height() as f64;
                    d.view.set(v);
                    c.repaint();
                    true
                }
                MouseEventKind::Released => {
                    c.set_cursor(Cursor::Default);
                    d.drag.take().is_some()
                }
                _ => false,
            },
            Event::Wheel(w) if w.delta_y != 0.0 => {
                // one unit for touch pads is one pixel
                let units = if w.precise { w.delta_y / scale(40) as f64 } else { w.delta_y.signum() };
                self.zoom(ZOOM.powf(units));
                true
            }
            _ => false,
        }
    }
    /// Zooms around the center; values greater than one show a larger area.
    pub fn zoom(&self, factor: f64) {
        let v = self.view();
        let (cx, cy) = v.center();
        let (w, h) = (v.width * factor, v.height * factor);
        self.data.view.set(GraphView::new(cx - w / 2.0, cy - h / 2.0, w, h));
        let (x, y) = self.data.major.get();
        self.data.major.set((x * factor, y * factor));
        self.component.repaint();
    }
}

fn is_zero(v: f64, step: f64) -> bool {
    v.abs() < step * 1e-6
}
fn text(v: f64) -> String {
    flatlaf::swing::spinner::format_decimal(v, 3, true)
}
