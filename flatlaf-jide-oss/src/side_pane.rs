//! Bar with buttons at a side of a window, which show other components (`SidePane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::icons::Icon;
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::flat::button::paint_text;
use flatlaf::ui::flat_ui_utils::{EAST, NORTH, SOUTH, WEST};
use flatlaf::ui::{install_colors_and_font, install_opaque, set_ui_class, ComponentUI};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension, Font, Rectangle};

/// An item of a [`SidePaneGroup`].
#[derive(Clone)]
pub struct SidePaneItem {
    pub title: String,
    pub icon: Option<Rc<dyn Icon>>,
    /// The component that belongs to the item. It is not shown by the side pane.
    pub component: Option<Component>,
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    pub font: Option<Font>,
    /// Receives the mouse events of the item.
    #[allow(clippy::type_complexity)]
    pub mouse_listener: Option<Rc<dyn Fn(&flatlaf::ui::event::MouseEvent)>>,
}

impl SidePaneItem {
    pub fn new(title: &str, icon: Option<Rc<dyn Icon>>, component: Option<Component>) -> SidePaneItem {
        SidePaneItem { title: title.to_string(), icon, component, foreground: None, background: None, font: None, mouse_listener: None }
    }
}

/// Event of a [`SidePaneGroup`] with the index of the item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidePaneEvent {
    TabSelected(usize),
    TabDeselected(usize),
}

type SidePaneListener = Rc<dyn Fn(&SidePaneGroup, SidePaneEvent)>;

#[derive(Default)]
struct GroupData {
    items: RefCell<Vec<SidePaneItem>>,
    selected: Cell<Option<usize>>,
    listeners: RefCell<Vec<SidePaneListener>>,
    owner: Cell<Option<Component>>,
}

/// Items of which one can be selected. The selected item always shows its title.
#[derive(Clone, Default)]
pub struct SidePaneGroup(Rc<GroupData>);

impl SidePaneGroup {
    pub fn new(items: impl IntoIterator<Item = SidePaneItem>) -> SidePaneGroup {
        let g = SidePaneGroup::default();
        *g.0.items.borrow_mut() = items.into_iter().collect();
        g
    }
    fn changed(&self) {
        if let Some(c) = self.0.owner.get().filter(|c| c.is_alive()) {
            c.revalidate();
            c.repaint();
        }
    }
    pub fn add(&self, item: SidePaneItem) {
        self.0.items.borrow_mut().push(item);
        self.changed();
    }
    pub fn remove(&self, index: usize) -> Option<SidePaneItem> {
        if index >= self.len() {
            return None;
        }
        let selected = self.0.selected.get();
        self.0.selected.set(selected.filter(|s| *s != index).map(|s| if s > index { s - 1 } else { s }));
        let item = self.0.items.borrow_mut().remove(index);
        self.changed();
        Some(item)
    }
    pub fn len(&self) -> usize {
        self.0.items.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn items(&self) -> Vec<SidePaneItem> {
        self.0.items.borrow().clone()
    }
    /// Changes an item.
    pub fn update_item(&self, index: usize, f: impl FnOnce(&mut SidePaneItem)) {
        if let Some(i) = self.0.items.borrow_mut().get_mut(index) {
            f(i);
        }
        self.changed();
    }
    pub fn selected_index(&self) -> Option<usize> {
        self.0.selected.get()
    }
    pub fn set_selected_index(&self, index: Option<usize>) {
        let index = index.filter(|i| *i < self.len());
        let old = self.0.selected.replace(index);
        if old == index {
            return;
        }
        for e in [old.map(SidePaneEvent::TabDeselected), index.map(SidePaneEvent::TabSelected)].into_iter().flatten() {
            let listeners = self.0.listeners.borrow().clone();
            listeners.iter().for_each(|l| l(self, e));
        }
        self.changed();
    }
    pub fn selected_item(&self) -> Option<SidePaneItem> {
        self.0.items.borrow().get(self.selected_index()?).cloned()
    }
    /// Index of the item for a component.
    pub fn index_of(&self, component: Component) -> Option<usize> {
        self.0.items.borrow().iter().position(|i| i.component == Some(component))
    }
    /// Removes the item for a component.
    pub fn remove_component(&self, component: Component) -> bool {
        self.index_of(component).and_then(|i| self.remove(i)).is_some()
    }
    /// The longest title of the items. The selected item is large enough for it, so that the size does not depend on the selection.
    pub fn longest_title(&self) -> String {
        let items = self.0.items.borrow();
        items.iter().map(|i| &i.title).fold("", |a, b| if b.chars().count() > a.chars().count() { b } else { a }).to_string()
    }
    pub fn add_listener(&self, l: impl Fn(&SidePaneGroup, SidePaneEvent) + 'static) {
        self.0.listeners.borrow_mut().push(Rc::new(l));
    }
}

struct Data {
    groups: RefCell<Vec<SidePaneGroup>>,
    side: Cell<i32>,
    rollover: Cell<bool>,
    /// group and item under the mouse
    hover: Cell<Option<(usize, usize)>>,
}

component_type! {
    /// A bar with groups of buttons at the side of a window. Titles are rotated at the left and right side.
    ///
    /// Items with an icon show only the icon, except if they are selected.
    SidePane, Data
}

impl SidePane {
    /// `attached_side` is `NORTH`, `SOUTH`, `EAST` or `WEST` (from [`flat_ui_utils`](flatlaf::ui::flat_ui_utils)).
    pub fn new(attached_side: i32) -> SidePane {
        let c = Component::new_raw(Kind::Custom("SidePane"));
        let p = SidePane::attach(c, Data { groups: RefCell::default(), side: Cell::new(attached_side), rollover: Cell::new(true), hover: Cell::new(None) });
        set_ui_class(c, "SidePaneUI", |_| Rc::new(FlatSidePaneUI));
        p
    }
    fn changed(&self) {
        self.data.hover.set(None);
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn add_group(&self, g: &SidePaneGroup) {
        g.0.owner.set(Some(self.component));
        self.data.groups.borrow_mut().push(g.clone());
        self.changed();
    }
    pub fn remove_group(&self, index: usize) {
        if index < self.data.groups.borrow().len() {
            self.data.groups.borrow_mut().remove(index).0.owner.set(None);
            self.changed();
        }
    }
    pub fn groups(&self) -> Vec<SidePaneGroup> {
        self.data.groups.borrow().clone()
    }
    pub fn attached_side(&self) -> i32 {
        self.data.side.get()
    }
    pub fn set_attached_side(&self, side: i32) {
        self.data.side.set(side);
        self.changed();
    }
    /// Whether an item is selected if the mouse is moved over it. Otherwise the user has to click on it.
    pub fn is_rollover(&self) -> bool {
        self.data.rollover.get()
    }
    pub fn set_rollover(&self, v: bool) {
        self.data.rollover.set(v);
    }
    fn is_vertical(&self) -> bool {
        matches!(self.attached_side(), EAST | WEST)
    }
    /// Bounds of an item in the component.
    pub fn item_bounds(&self, group: usize, item: usize) -> Option<Rectangle> {
        self.arrange().into_iter().find(|i| (i.group, i.index) == (group, item)).map(|i| i.bounds)
    }
    /// Group and index of the item at a location.
    pub fn item_at(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        self.arrange().into_iter().find(|i| i.bounds.contains(x, y)).map(|i| (i.group, i.index))
    }
    /// Lays out the items.
    fn arrange(&self) -> Vec<Placed> {
        let c = self.component;
        let fm = c.font_metrics();
        let vertical = self.is_vertical();
        let i = c.insets();
        let (pad, gap) = (scale(PADDING), scale(4));
        let thickness = if vertical { c.width() - i.width() } else { c.height() - i.height() };
        let mut pos = if vertical { i.top } else { i.left };
        let mut placed = Vec::new();
        for (gi, g) in self.data.groups.borrow().iter().enumerate() {
            let longest = fm.string_width(&g.longest_title());
            let selected = g.selected_index();
            for (index, item) in g.0.items.borrow().iter().enumerate() {
                let icon = item.icon.as_ref().map(|i| if vertical { i.icon_height() } else { i.icon_width() });
                let title = if selected == Some(index) && icon.is_some() { Some(longest) } else { icon.is_none().then(|| fm.string_width(&item.title)) };
                let space = if icon.is_some() && title.is_some() { gap } else { 0 };
                let length = icon.unwrap_or(0) + space + title.unwrap_or(0) + 2 * pad;
                let bounds = if vertical { Rectangle::new(i.left, pos, thickness, length) } else { Rectangle::new(pos, i.top, length, thickness) };
                placed.push(Placed { group: gi, index, bounds, show_title: title.is_some(), icon_length: icon.map_or(0, |i| i + space) });
                pos += length;
            }
            pos += scale(GROUP_GAP);
        }
        placed
    }
}

/// Space at the ends of an item.
const PADDING: i32 = 6;
/// Space between groups.
const GROUP_GAP: i32 = 10;

struct Placed {
    group: usize,
    index: usize,
    bounds: Rectangle,
    show_title: bool,
    icon_length: i32,
}

/// Delegate for [`SidePane`]s. Uses the colors `SidePane.*` if set, otherwise the colors of tabbed panes.
pub struct FlatSidePaneUI;

impl FlatSidePaneUI {
    fn color(name: &str, fallback: &str) -> Option<Color> {
        ui_manager::get_color(&format!("SidePane.{name}")).or_else(|| ui_manager::get_color(fallback))
    }
    fn paint_item(g: &mut Graphics2D, p: &SidePane, i: &Placed, item: &SidePaneItem, selected: bool) {
        let c = p.component;
        let r = i.bounds;
        let hover = p.data.hover.get() == Some((i.group, i.index)) && c.is_enabled();
        let bg = if hover { Self::color("hoverBackground", "TabbedPane.hoverColor") } else { None };
        let bg = bg.or(item.background).or_else(|| if selected { Self::color("selectedBackground", "TabbedPane.selectedBackground") } else { None });
        if let Some(bg) = bg {
            g.set_color(bg);
            g.fill_rect(r.x, r.y, r.width, r.height);
        }
        if selected {
            // line at the side of the contents
            let t = scale(3);
            g.set_color(Self::color("underlineColor", "TabbedPane.underlineColor").unwrap_or(Color::GRAY));
            match p.attached_side() {
                NORTH => g.fill_rect(r.x, r.y + r.height - t, r.width, t),
                SOUTH => g.fill_rect(r.x, r.y, r.width, t),
                WEST => g.fill_rect(r.x + r.width - t, r.y, t, r.height),
                _ => g.fill_rect(r.x, r.y, t, r.height),
            }
        }
        let vertical = p.is_vertical();
        let pad = scale(PADDING);
        if let Some(icon) = &item.icon {
            let (w, h) = (icon.icon_width(), icon.icon_height());
            let (x, y) = if vertical { (r.x + (r.width - w) / 2, r.y + pad) } else { (r.x + pad, r.y + (r.height - h) / 2) };
            icon.paint_icon(Some(c), g, x, y);
        }
        if !i.show_title {
            return;
        }
        let fg = if c.is_enabled() { item.foreground.or_else(|| c.foreground()) } else { Self::color("disabledForeground", "TabbedPane.disabledForeground") };
        let fm = c.font_metrics();
        let (w, h) = (fm.string_width(&item.title), fm.height());
        g.save();
        if let Some(f) = &item.font {
            g.set_font(f);
        }
        if vertical {
            // reads from top to bottom
            g.translate_i(r.x + r.width, r.y);
            g.rotate(std::f32::consts::FRAC_PI_2);
            paint_text(g, c, Rectangle::new(pad + i.icon_length, (r.width - h) / 2, w, h), &item.title, fg);
        } else {
            paint_text(g, c, Rectangle::new(r.x + pad + i.icon_length, r.y + (r.height - h) / 2, w, h), &item.title, fg);
        }
        g.restore();
    }
}

impl ComponentUI for FlatSidePaneUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "SidePane.");
        c.set_font_ex(ui_manager::get_font("SidePane.font").or_else(|| ui_manager::get_font("Label.font")), true);
        c.set_foreground_ex(Self::color("foreground", "Label.foreground"), true);
        c.set_background_ex(Self::color("background", "Panel.background"), true);
        install_opaque(c, true);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let p = SidePane::of(c)?;
        let vertical = p.is_vertical();
        let i = c.insets();
        let end = p.arrange().last().map_or(0, |l| if vertical { l.bounds.bottom() - i.top } else { l.bounds.right() - i.left });
        let icons = p.data.groups.borrow().iter().flat_map(|g| g.items()).filter_map(|i| i.icon).map(|i| if vertical { i.icon_width() } else { i.icon_height() }).max();
        let thickness = c.font_metrics().height().max(icons.unwrap_or(0)) + 2 * scale(4);
        let (w, h) = if vertical { (thickness, end) } else { (end, thickness) };
        Some(Dimension::new(w + i.width(), h + i.height()))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        let d = self.preferred_size(c)?;
        Some(if SidePane::of(c)?.is_vertical() { Dimension::new(d.width, 0) } else { Dimension::new(0, d.height) })
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(p) = SidePane::of(c) else { return };
        let groups = p.groups();
        for i in p.arrange() {
            let group = &groups[i.group];
            if let Some(item) = group.items().get(i.index) {
                Self::paint_item(g, &p, &i, item, group.selected_index() == Some(i.index));
            }
        }
    }
    fn is_mouse_interested(&self, _c: Component) -> bool {
        true
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        let (Event::Mouse(m), Some(p)) = (e, SidePane::of(c)) else { return false };
        if !c.is_enabled() {
            return false;
        }
        let at = if m.kind == MouseEventKind::Exited { None } else { p.item_at(m.x, m.y) };
        let old = p.data.hover.replace(at);
        if old != at {
            c.repaint();
        }
        let Some((group, index)) = at else { return false };
        let Some(g) = p.groups().get(group).cloned() else { return false };
        let select = match m.kind {
            MouseEventKind::Pressed => m.is_left(),
            MouseEventKind::Moved | MouseEventKind::Entered => p.is_rollover() && old != at,
            _ => false,
        };
        if select {
            g.set_selected_index(Some(index));
        }
        if let Some(l) = g.items().get(index).and_then(|i| i.mouse_listener.clone()) {
            l(m);
        }
        m.kind == MouseEventKind::Pressed
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
