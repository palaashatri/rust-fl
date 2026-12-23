//! Row highlighting for navigation lists and trees (`NavigationComponentHelper`), and the outline for docking (`Contour`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::swing::{list, table, tree};
use flatlaf::ui::add_event_handler;
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::flat_ui_utils::{EAST, NORTH, SOUTH, WEST};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Point, Rectangle};

struct HelperData {
    component: Component,
    rollover: Cell<Option<usize>>,
    mouse: Cell<Option<Point>>,
    color: Cell<Option<Color>>,
}

/// Highlights the row under the mouse in a list, tree or table, over the full width of the component.
#[derive(Clone)]
pub struct NavigationHelper(Rc<HelperData>);

impl NavigationHelper {
    pub fn install(c: Component) -> NavigationHelper {
        let h = NavigationHelper(Rc::new(HelperData { component: c, rollover: Cell::new(None), mouse: Cell::new(None), color: Cell::new(None) }));
        let x = h.clone();
        c.set_paint_filter(Some(Rc::new(move |g, _, paint| {
            paint(g);
            x.paint_rollover_row(g);
        })));
        let x = h.clone();
        add_event_handler(
            c,
            Rc::new(move |_, e| {
                if let Event::Mouse(m) = e {
                    match m.kind {
                        MouseEventKind::Exited => x.set_mouse(None),
                        MouseEventKind::Entered | MouseEventKind::Moved | MouseEventKind::Dragged => x.set_mouse(Some(m.point())),
                        _ => {}
                    }
                }
                false
            }),
        );
        h
    }
    fn set_mouse(&self, p: Option<Point>) {
        self.0.mouse.set(p);
        self.set_rollover_row(p.and_then(|p| self.row_at(p)));
    }
    /// Location of the mouse in the component.
    pub fn mouse_position(&self) -> Option<Point> {
        self.0.mouse.get()
    }
    pub fn rollover_row(&self) -> Option<usize> {
        self.0.rollover.get()
    }
    pub fn set_rollover_row(&self, row: Option<usize>) {
        if self.0.rollover.replace(row) != row {
            self.0.component.repaint();
        }
    }
    /// Color for the row under the mouse; default is a translucent selection color.
    pub fn set_rollover_color(&self, c: Option<Color>) {
        self.0.color.set(c);
        self.0.component.repaint();
    }
    pub fn row_at(&self, p: Point) -> Option<usize> {
        let c = self.0.component;
        match c.kind() {
            Kind::List => list::index_at(c, p),
            Kind::Tree => tree::closest_row(c, p.y).filter(|r| tree::row_bounds(c, *r).is_some_and(|b| p.y >= b.y && p.y < b.y + b.height)),
            Kind::Table => table::row_at(c, p.y),
            _ => None,
        }
    }
    /// Bounds of a row, over the full width of the component.
    pub fn row_bounds(&self, row: usize) -> Option<Rectangle> {
        let c = self.0.component;
        let r = match c.kind() {
            Kind::List => return list::cell_bounds(c, row),
            Kind::Tree => tree::row_bounds(c, row)?,
            Kind::Table if row < c.row_count() => table::cell_rect(c, row, 0, true),
            _ => return None,
        };
        Some(Rectangle::new(0, r.y, c.width(), r.height))
    }
    fn is_selected(&self, row: usize) -> bool {
        let c = self.0.component;
        match c.kind() {
            Kind::List => c.list_selection().is_selected(row),
            Kind::Tree => c.is_row_selected(row),
            _ => c.row_selection().is_selected(row),
        }
    }
    fn paint_rollover_row(&self, g: &mut Graphics2D) {
        let c = self.0.component;
        let Some((row, r)) = self.rollover_row().and_then(|row| Some((row, self.row_bounds(row)?))) else { return };
        if !c.is_enabled() || self.is_selected(row) {
            return;
        }
        let color = self.0.color.get().or_else(|| {
            let prefix = match c.kind() {
                Kind::List => "List",
                Kind::Tree => "Tree",
                _ => "Table",
            };
            ui_manager::get_color(&format!("{prefix}.selectionBackground")).map(|c| c.with_alpha(50))
        });
        if let Some(color) = color {
            g.set_color(color);
            g.fill_rect(r.x, r.y, r.width, r.height);
        }
    }
}

/// How a [`Contour`] is painted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OutlineMode {
    /// Only the outline.
    Partial,
    /// The outline, and a translucent area for floating components.
    Mix,
    /// Outline and translucent area.
    #[default]
    Full,
}

struct ContourData {
    mode: Cell<OutlineMode>,
    tab_docking: Cell<bool>,
    tab_side: Cell<i32>,
    tab_height: Cell<i32>,
    floating: Cell<bool>,
    allow_docking: Cell<bool>,
    attached: Cell<Option<(Component, i32)>>,
}

component_type! {
    /// Shows where a component is placed if the user finishes dragging. Add it to a glass pane.
    Contour, ContourData
}

impl Contour {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Contour {
        let c = Component::new_raw(Kind::Custom("Contour"));
        let d = ContourData {
            mode: Cell::default(),
            tab_docking: Cell::new(false),
            tab_side: Cell::new(SOUTH),
            tab_height: Cell::new(20),
            floating: Cell::new(false),
            allow_docking: Cell::new(true),
            attached: Cell::new(None),
        };
        let contour = Contour::attach(c, d);
        c.set_visible(false);
        c.set_painter(|g, c| {
            if let Some(contour) = Contour::of(c) {
                contour.paint(g);
            }
        });
        contour
    }
    pub fn outline_mode(&self) -> OutlineMode {
        self.data.mode.get()
    }
    pub fn set_outline_mode(&self, m: OutlineMode) {
        self.data.mode.set(m);
        self.component.repaint();
    }
    /// Whether the component is added as a tab. The outline then has a tab at its [side](Self::set_tab_side).
    pub fn is_tab_docking(&self) -> bool {
        self.data.tab_docking.get()
    }
    pub fn set_tab_docking(&self, v: bool) {
        self.data.tab_docking.set(v);
        self.component.repaint();
    }
    pub fn tab_side(&self) -> i32 {
        self.data.tab_side.get()
    }
    /// `NORTH`, `SOUTH`, `EAST` or `WEST`; default is `SOUTH`.
    pub fn set_tab_side(&self, side: i32) {
        self.data.tab_side.set(side);
        self.component.repaint();
    }
    pub fn tab_height(&self) -> i32 {
        self.data.tab_height.get()
    }
    pub fn set_tab_height(&self, h: i32) {
        self.data.tab_height.set(h);
        self.component.repaint();
    }
    /// Whether the component is placed in its own window.
    pub fn is_floating(&self) -> bool {
        self.data.floating.get()
    }
    pub fn set_floating(&self, v: bool) {
        self.data.floating.set(v);
        self.component.repaint();
    }
    pub fn is_allow_docking(&self) -> bool {
        self.data.allow_docking.get()
    }
    pub fn set_allow_docking(&self, v: bool) {
        self.data.allow_docking.set(v);
    }
    /// The component at which the dragged component is placed, and its side.
    pub fn attached(&self) -> Option<(Component, i32)> {
        self.data.attached.get().filter(|a| a.0.is_alive())
    }
    /// Shows the outline at the half of a component at a side, or at the whole component if the side is
    /// another value. Does nothing if docking is not allowed.
    pub fn attach_to(&self, target: Component, side: i32) {
        let Some(parent) = self.component.parent().filter(|_| self.is_allow_docking()) else { return };
        self.data.attached.set(Some((target, side)));
        let p = target.convert_point(Point::new(0, 0), parent);
        let (w, h) = (target.width(), target.height());
        let r = match side {
            NORTH => Rectangle::new(p.x, p.y, w, h / 2),
            SOUTH => Rectangle::new(p.x, p.y + h - h / 2, w, h / 2),
            WEST => Rectangle::new(p.x, p.y, w / 2, h),
            EAST => Rectangle::new(p.x + w - w / 2, p.y, w / 2, h),
            _ => Rectangle::new(p.x, p.y, w, h),
        };
        self.component.set_bounds(r);
        self.component.set_visible(true);
    }
    /// Hides the outline at the end of dragging.
    pub fn cleanup(&self) {
        self.data.attached.set(None);
        self.component.set_visible(false);
    }
    /// Areas of the outline: the contents and the tab.
    fn areas(&self) -> Vec<Rectangle> {
        let (w, h) = (self.component.width(), self.component.height());
        if !self.is_tab_docking() {
            return vec![Rectangle::new(0, 0, w, h)];
        }
        let t = scale(self.tab_height()).min(w / 2).min(h / 2);
        let (offset, length) = (scale(8), scale(50));
        match self.tab_side() {
            NORTH => vec![Rectangle::new(0, t, w, h - t), Rectangle::new(offset, 0, length.min(w - 2 * offset), t)],
            WEST => vec![Rectangle::new(t, 0, w - t, h), Rectangle::new(0, offset, t, length.min(h - 2 * offset))],
            EAST => vec![Rectangle::new(0, 0, w - t, h), Rectangle::new(w - t, offset, t, length.min(h - 2 * offset))],
            _ => vec![Rectangle::new(0, 0, w, h - t), Rectangle::new(offset, h - t, length.min(w - 2 * offset), t)],
        }
    }
    fn paint(&self, g: &mut Graphics2D) {
        let color = ui_manager::get_color("Contour.color").or_else(|| ui_manager::get_color("Component.focusColor")).unwrap_or(Color::GRAY);
        let areas = self.areas();
        if self.outline_mode() == OutlineMode::Full || (self.outline_mode() == OutlineMode::Mix && self.is_floating()) {
            g.set_color(color.with_alpha(60));
            areas.iter().for_each(|r| g.fill_rect(r.x, r.y, r.width, r.height));
        }
        g.set_color(color);
        let t = scale(3);
        for r in areas {
            g.fill_rect(r.x, r.y, r.width, t);
            g.fill_rect(r.x, r.y + r.height - t, r.width, t);
            g.fill_rect(r.x, r.y + t, t, r.height - 2 * t);
            g.fill_rect(r.x + r.width - t, r.y + t, t, r.height - 2 * t);
        }
    }
}
