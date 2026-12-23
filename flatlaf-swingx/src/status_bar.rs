//! Bar at the bottom of a window (`JXStatusBar`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::ui::component::Cursor;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::{ComponentUI, LayoutManager};
use flatlaf::util::ui_scale::{scale, scale_insets};
use flatlaf::{ui_manager, Component, Dimension, Insets, Rectangle};

/// Client property of status bars: whether lines are painted between the components (boolean; default is `true`).
const AUTO_ADD_SEPARATOR: &str = "auto-add-separator";
/// Space between components if there are separators.
const SEPARATOR_WIDTH: i32 = 10;

/// Determines the width of a component in a status bar (`JXStatusBar.Constraint`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Constraint {
    /// Space around the component.
    pub insets: Insets,
    fixed_width: Option<i32>,
    fill: bool,
}

impl Constraint {
    /// The component has its preferred width.
    pub fn fixed() -> Constraint {
        Constraint::default()
    }
    pub fn fixed_width(width: i32) -> Constraint {
        Constraint { fixed_width: Some(width), ..Constraint::default() }
    }
    /// The component gets a part of the space that is left.
    pub fn fill() -> Constraint {
        Constraint { fill: true, ..Constraint::default() }
    }
    pub fn with_insets(self, insets: Insets) -> Constraint {
        Constraint { insets, ..self }
    }
}

pub(crate) struct Data {
    constraints: RefCell<Vec<(Component, Constraint)>>,
    resize_handle: Cell<bool>,
    /// mouse location in the window and window size when resizing was started
    resizing: Cell<Option<(i32, i32, Dimension)>>,
}

component_type! {
    /// A container that shows components in a row, separated by lines (`JXStatusBar`).
    JXStatusBar, Data
}

impl JXStatusBar {
    pub fn new() -> JXStatusBar {
        let c = Component::panel(Rc::new(StatusBarLayout));
        let b = JXStatusBar::attach(c, Data { constraints: RefCell::default(), resize_handle: Cell::new(false), resizing: Cell::new(None) });
        c.set_ui_factory(|_| Rc::new(StatusBarUI));
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| JXStatusBar::of(c).is_some_and(|b| b.handle_resize(e))));
        b
    }
    pub fn add_constrained(&self, c: Component, constraint: Constraint) {
        self.data.constraints.borrow_mut().push((c, constraint));
        self.component.add(c);
    }
    fn constraint(&self, c: Component) -> Constraint {
        self.data.constraints.borrow().iter().rev().find(|x| x.0 == c).map(|x| x.1).unwrap_or_default()
    }
    /// Whether the window can be resized with the mouse in the lower right corner of the bar.
    pub fn set_resize_handle_enabled(&self, enabled: bool) {
        self.data.resize_handle.set(enabled);
        if !enabled {
            self.component.set_cursor(Cursor::Default);
        }
    }
    pub fn is_resize_handle_enabled(&self) -> bool {
        self.data.resize_handle.get()
    }
    fn separator_width(&self) -> i32 {
        if self.component.client_property_bool(AUTO_ADD_SEPARATOR, true) {
            scale(SEPARATOR_WIDTH)
        } else {
            0
        }
    }
    fn handle_resize(&self, e: &Event) -> bool {
        let c = self.component;
        let (Event::Mouse(m), true) = (e, self.data.resize_handle.get()) else { return false };
        let Some(w) = c.window() else { return false };
        let s = c.location_in_root();
        let (x, y) = (s.x + m.x, s.y + m.y);
        let in_handle = c.insets().right > c.width() - m.x;
        match m.kind {
            MouseEventKind::Moved => c.set_cursor(if in_handle { Cursor::ResizeSE } else { Cursor::Default }),
            MouseEventKind::Pressed if in_handle && m.is_left() => self.data.resizing.set(Some((x, y, w.size()))),
            MouseEventKind::Dragged => {
                if let Some((sx, sy, size)) = self.data.resizing.get() {
                    let min = w.minimum_size();
                    w.set_size((size.width + x - sx).max(min.width), (size.height + y - sy).max(min.height));
                }
            }
            MouseEventKind::Released => self.data.resizing.set(None),
            _ => {}
        }
        self.data.resizing.get().is_some()
    }
}

impl Default for JXStatusBar {
    fn default() -> Self {
        Self::new()
    }
}

struct StatusBarLayout;

impl LayoutManager for StatusBarLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        let Some(b) = JXStatusBar::of(parent) else { return Dimension::default() };
        let i = parent.insets();
        let mut d = Dimension::new(0, 0);
        for c in parent.children() {
            let (p, k) = (c.preferred_size(), b.constraint(c));
            d.width += k.fixed_width.map_or(p.width + k.insets.width(), scale);
            d.height = d.height.max(p.height + k.insets.height());
        }
        Dimension::new(d.width + i.width(), d.height + i.height())
    }
    fn layout_container(&self, parent: Component) {
        let Some(b) = JXStatusBar::of(parent) else { return };
        let i = parent.insets();
        let gap = b.separator_width();
        let cells: Vec<_> = parent.children().into_iter().map(|c| (c, b.constraint(c))).collect();
        let width = |c: Component, k: &Constraint| k.fixed_width.map_or_else(|| c.preferred_size().width, scale);
        // space left is divided between components that fill
        let used: i32 = cells.iter().map(|(c, k)| width(*c, k) + k.insets.width()).sum::<i32>() + gap * (cells.len() as i32 - 1).max(0);
        let mut left = (parent.width() - i.width() - used).max(0);
        let mut fills = cells.iter().filter(|(_, k)| k.fill).count() as i32;
        let mut x = i.left;
        for (c, k) in &cells {
            let mut w = width(*c, k);
            if k.fill {
                let d = left / fills;
                (w, left, fills) = (w + d, left - d, fills - 1);
            }
            x += k.insets.left;
            c.set_bounds(Rectangle::new(x, i.top + k.insets.top, w, parent.height() - i.height() - k.insets.height()));
            x += w + k.insets.right + gap;
        }
    }
}

struct StatusBarUI;

impl ComponentUI for StatusBarUI {
    fn install_ui(&self, c: Component) {
        flatlaf::ui::install_colors_and_font(c, "Panel.");
        c.set_opaque(true);
        if c.border().is_none() || c.border_prop().is_replaceable() {
            c.set_border_ex(Some(Rc::new(flatlaf::ui::border::EmptyBorder::new(scale_insets(Insets::new(4, 5, 4, 22))))), true);
        }
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(b) = JXStatusBar::of(c) else { return };
        let gap = b.separator_width();
        let children = c.children();
        let (Some(color), true) = (ui_manager::get_color("controlShadow"), gap > 0) else { return };
        let i = c.insets();
        g.set_color(color);
        for x in children.iter().take(children.len().saturating_sub(1)) {
            let k = b.constraint(*x);
            g.fill_rect(x.x() + x.width() + k.insets.right + gap / 2, i.top, scale(1), c.height() - i.height() - scale(1));
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
