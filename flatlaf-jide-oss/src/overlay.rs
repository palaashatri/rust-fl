//! Components above other components, e.g. an icon at the corner of a text field that shows an error
//! (`Overlayable`), and an animation for long tasks.

use std::cell::{Cell, RefCell};
use std::f32::consts::PI;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{Cap, Graphics2D, Join, Path2D, Shape, Stroke};
use flatlaf::icons::FlatIcon;
use flatlaf::ui::component::Kind;
use flatlaf::ui::timer::Timer;
use flatlaf::ui::LayoutManager;
use flatlaf::util::ui_scale::{scale, scale_insets};
use flatlaf::{ui_manager, Color, Component, Dimension, Insets, Rectangle};

/// Location of an overlay component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverlayLocation {
    #[default]
    Center,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

struct Data {
    actual: Cell<Option<Component>>,
    overlays: RefCell<Vec<(Component, OverlayLocation)>>,
    insets: Cell<Insets>,
}

component_type! {
    /// A panel that shows a component, and other components above it (`DefaultOverlayable`).
    ///
    /// With [insets](Overlayable::set_overlay_location_insets), the overlay components can also be
    /// partly or completely outside of the component.
    Overlayable, Data
}

impl Overlayable {
    pub fn new(actual: impl Into<Component>) -> Overlayable {
        let c = Component::panel(Rc::new(OverlayLayout));
        c.set_opaque(false);
        let o = Overlayable::attach(c, Data { actual: Cell::new(None), overlays: RefCell::default(), insets: Cell::default() });
        o.set_actual_component(Some(actual.into()));
        o
    }
    pub fn with_overlay(actual: impl Into<Component>, overlay: impl Into<Component>, location: OverlayLocation) -> Overlayable {
        let o = Overlayable::new(actual);
        o.add_overlay_component(overlay, location);
        o
    }
    /// The overlayable that contains a component or one of its ancestors (`OverlayableUtils.getOverlayable()`).
    pub fn containing(c: Component) -> Option<Overlayable> {
        c.ancestor_matching(|p| Overlayable::of(p).is_some()).and_then(Overlayable::of)
    }
    /// All overlayables that contain a component or one of its ancestors, the innermost first
    /// (`OverlayableUtils.getAllOverlayables()`).
    pub fn all_containing(c: Component) -> Vec<Overlayable> {
        std::iter::successors(Overlayable::containing(c), |o| Overlayable::containing(o.component)).collect()
    }
    /// The component below the overlay components.
    pub fn actual_component(&self) -> Option<Component> {
        self.data.actual.get().filter(|c| c.is_alive())
    }
    pub fn set_actual_component(&self, c: Option<Component>) {
        if let Some(old) = self.data.actual.replace(c).filter(|c| c.is_alive() && c.parent() == Some(self.component)) {
            self.component.remove(old);
        }
        if let Some(c) = c {
            self.component.add(c);
        }
        self.changed();
    }
    /// The last added component is above the other components.
    pub fn add_overlay_component(&self, c: impl Into<Component>, location: OverlayLocation) {
        let c = c.into();
        self.data.overlays.borrow_mut().retain(|o| o.0 != c);
        self.data.overlays.borrow_mut().push((c, location));
        // the first child is painted last
        self.component.insert(c, 0, None);
        self.changed();
    }
    pub fn remove_overlay_component(&self, c: Component) {
        let n = self.data.overlays.borrow().len();
        self.data.overlays.borrow_mut().retain(|o| o.0 != c);
        if self.data.overlays.borrow().len() < n {
            self.component.remove(c);
            self.changed();
        }
    }
    pub fn overlay_components(&self) -> Vec<Component> {
        self.data.overlays.borrow().iter().map(|o| o.0).collect()
    }
    pub fn overlay_location(&self, c: Component) -> Option<OverlayLocation> {
        self.data.overlays.borrow().iter().find(|o| o.0 == c).map(|o| o.1)
    }
    pub fn set_overlay_location(&self, c: Component, location: OverlayLocation) {
        if let Some(o) = self.data.overlays.borrow_mut().iter_mut().find(|o| o.0 == c) {
            o.1 = location;
        }
        self.changed();
    }
    /// Space around the component for the overlay components.
    pub fn overlay_location_insets(&self) -> Insets {
        self.data.insets.get()
    }
    pub fn set_overlay_location_insets(&self, i: Insets) {
        self.data.insets.set(i);
        self.changed();
    }
    /// Shows or hides all overlay components.
    pub fn set_overlay_visible(&self, v: bool) {
        for c in self.overlay_components() {
            c.set_visible(v);
        }
    }
    fn changed(&self) {
        self.component.revalidate();
        self.component.repaint();
    }
    fn size(&self, f: fn(Component) -> Dimension) -> Dimension {
        let d = self.actual_component().map(f).unwrap_or_default();
        let i = scale_insets(self.data.insets.get());
        Dimension::new(d.width + i.width(), d.height + i.height())
    }
}

struct OverlayLayout;

impl LayoutManager for OverlayLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        Overlayable::of(parent).map(|o| o.size(Component::preferred_size)).unwrap_or_default()
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        Overlayable::of(parent).map(|o| o.size(Component::minimum_size)).unwrap_or_default()
    }
    fn layout_container(&self, parent: Component) {
        use OverlayLocation::*;
        let Some(o) = Overlayable::of(parent) else { return };
        let all = parent.local_bounds();
        let inner = all.inset(scale_insets(o.data.insets.get()));
        if let Some(c) = o.actual_component() {
            c.set_bounds(inner);
        }
        for &(c, location) in o.data.overlays.borrow().iter() {
            let d = c.preferred_size();
            let x = match location {
                NorthWest | West | SouthWest => all.x,
                NorthEast | East | SouthEast => all.x + all.width - d.width,
                _ => inner.x + (inner.width - d.width) / 2,
            };
            let y = match location {
                NorthWest | North | NorthEast => all.y,
                SouthWest | South | SouthEast => all.y + all.height - d.height,
                _ => inner.y + (inner.height - d.height) / 2,
            };
            c.set_bounds(Rectangle::new(x, y, d.width, d.height));
        }
    }
}

/// Predefined small icons for overlay components (`OverlayableIconsFactory`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayIcon {
    Attention,
    Correct,
    Error,
    Info,
    Question,
}

fn theme_color(key: &str, default: u32) -> Color {
    ui_manager::get_color(key).unwrap_or(Color::from_rgb_u32(default))
}

/// Creates a label with a predefined icon.
pub fn overlay_label(icon: OverlayIcon) -> Component {
    let l = Component::label("");
    l.set_icon(Some(Rc::new(overlay_icon(icon))));
    l
}

/// A 12x12 icon (`OverlayableUtils.getPredefinedOverlayIcon()`).
pub fn overlay_icon(icon: OverlayIcon) -> FlatIcon {
    FlatIcon::new("OverlayIcon", 12, 12, None, move |_, g| {
        g.set_color(match icon {
            OverlayIcon::Correct => theme_color("Actions.Green", 0x59a869),
            OverlayIcon::Info => theme_color("Actions.Blue", 0x389fd6),
            _ => theme_color("Actions.Red", 0xdb5860),
        });
        g.fill_oval(0.0, 0.0, 12.0, 12.0);
        g.set_color(Color::WHITE);
        g.set_stroke(Stroke::with(1.6, Cap::Round, Join::Round));
        let line = |g: &mut Graphics2D, points: &[(f32, f32)]| {
            let mut p = Path2D::new();
            p.move_to(points[0].0, points[0].1);
            points[1..].iter().for_each(|&(x, y)| p.line_to(x, y));
            g.draw(&Shape::Path(p));
        };
        match icon {
            OverlayIcon::Attention => {
                line(g, &[(6.0, 3.0), (6.0, 6.2)]);
                g.fill_oval(5.1, 8.0, 1.8, 1.8);
            }
            OverlayIcon::Correct => line(g, &[(3.4, 6.2), (5.3, 8.1), (8.7, 4.2)]),
            OverlayIcon::Error => {
                line(g, &[(4.1, 4.1), (7.9, 7.9)]);
                line(g, &[(7.9, 4.1), (4.1, 7.9)]);
            }
            OverlayIcon::Info => {
                g.fill_oval(5.1, 2.3, 1.8, 1.8);
                line(g, &[(6.0, 5.9), (6.0, 9.0)]);
            }
            OverlayIcon::Question => {
                g.set_stroke(Stroke::with(1.3, Cap::Round, Join::Round));
                let mut p = Path2D::new();
                p.move_to(4.3, 4.4);
                p.curve_to(4.3, 2.2, 7.8, 2.2, 7.8, 4.4);
                p.curve_to(7.8, 5.7, 6.0, 5.6, 6.0, 7.0);
                g.draw(&Shape::Path(p));
                g.fill_oval(5.2, 8.4, 1.6, 1.6);
            }
        }
    })
}

/// Number of bars of the animation.
const BARS: usize = 12;

struct ProgressData {
    step: Cell<usize>,
    timer: Timer,
}

component_type! {
    /// Shows an animation with rotating bars while a long task is running (`InfiniteProgressPanel`).
    /// Usually an overlay component. Only visible while the animation is running.
    InfiniteProgressPanel, ProgressData
}

impl InfiniteProgressPanel {
    #[allow(clippy::new_without_default)]
    pub fn new() -> InfiniteProgressPanel {
        let c = Component::new_raw(Kind::Custom("InfiniteProgressPanel"));
        c.set_visible(false);
        c.set_size_filter(|c, _, d| if c.is_preferred_size_set() { d } else { Dimension::new(scale(20), scale(20)) });
        let p = InfiniteProgressPanel::attach(c, ProgressData { step: Cell::new(0), timer: Timer::new() });
        let data = p.data.clone();
        c.set_painter(move |g, c| paint_bars(g, c, data.step.get()));
        let data = Rc::downgrade(&p.data);
        c.on_dispose(move || {
            if let Some(d) = data.upgrade() {
                d.timer.stop();
            }
        });
        p
    }
    pub fn is_running(&self) -> bool {
        self.data.timer.is_running()
    }
    /// Shows the component and starts the animation.
    pub fn start(&self) {
        self.component.set_visible(true);
        if self.is_running() {
            return;
        }
        let (c, data) = (self.component, Rc::downgrade(&self.data));
        self.data.timer.start(100, Some(100), move || {
            if let Some(d) = data.upgrade().filter(|_| c.is_alive()) {
                d.step.set((d.step.get() + 1) % BARS);
                c.repaint();
            }
        });
    }
    /// Stops the animation and hides the component.
    pub fn stop(&self) {
        self.data.timer.stop();
        self.component.set_visible(false);
    }
}

fn paint_bars(g: &mut Graphics2D, c: Component, step: usize) {
    let r = c.local_bounds().inset(c.insets());
    let size = r.width.min(r.height) as f32;
    let color = c.foreground().or_else(|| ui_manager::get_color("Label.foreground")).unwrap_or(Color::BLACK);
    g.save();
    g.set_antialiasing(true);
    g.translate(r.x as f32 + r.width as f32 / 2.0, r.y as f32 + r.height as f32 / 2.0);
    g.set_stroke(Stroke::with(size / 14.0, Cap::Round, Join::Round));
    for i in 0..BARS {
        // the first bar is opaque, the others are fading out
        let age = (step + BARS - i) % BARS;
        let alpha = 255.0 * (1.0 - age as f32 / BARS as f32);
        let angle = 2.0 * PI * i as f32 / BARS as f32;
        let (sin, cos) = (angle.sin(), -angle.cos());
        g.set_color(color.with_alpha(alpha as u8));
        g.draw_line_f(sin * size * 0.27, cos * size * 0.27, sin * size * 0.44, cos * size * 0.44);
    }
    g.restore();
}
