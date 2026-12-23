//! Popups that can contain any component, and popup menus.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::input;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::menu::PopupMenuEvent;
use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
use flatlaf::ui::flat::menu::FlatPopupMenuUI;
use flatlaf::ui::flat_ui_utils::{EAST, NORTH, SOUTH, WEST};
use flatlaf::ui::popup::{self, Popup};
use flatlaf::ui::timer::Timer;
use flatlaf::ui::{add_event_handler, focus, set_ui_class};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Component, Dimension, Point};

/// Creates a popup menu (`JidePopupMenu`).
pub fn popup_menu() -> Component {
    let c = Component::new_popup_menu();
    set_ui_class(c, "JidePopupMenuUI", |_| Rc::new(FlatPopupMenuUI::new()));
    c
}

/// What a [`JidePopup`] does if its owner is moved, e.g. because the user scrolls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MoveOperation {
    Nothing,
    #[default]
    Hide,
    /// The popup moves with its owner.
    Move,
}

struct Data {
    content_pane: Component,
    gripper: Cell<Option<Component>>,
    gripper_location: Cell<i32>,
    drag: Cell<Option<Point>>,
    popup: RefCell<Option<Popup>>,
    listener: Cell<Option<u64>>,
    owner: Cell<Option<Component>>,
    /// location of the owner, and of the popup relative to the owner
    owner_location: Cell<Point>,
    original_location: Cell<Point>,
    timer: Timer,
    watch: Timer,
    timeout: Cell<u64>,
    is_transient: Cell<bool>,
    attachable: Cell<bool>,
    detached: Cell<bool>,
    resizable: Cell<bool>,
    resizing: Cell<Option<(Point, Dimension)>>,
    keep_size: Cell<Option<Dimension>>,
    keep_previous_size: Cell<bool>,
    move_operation: Cell<MoveOperation>,
    default_focus: Cell<Option<Component>>,
    previous_focus: Cell<Option<Component>>,
    keep_focus: Cell<bool>,
    outside_of_screen: Cell<bool>,
    preferred_size: Cell<Option<Dimension>>,
    excluded: RefCell<Vec<Component>>,
}

component_type! {
    /// A popup that can contain any component (`JidePopup`).
    JidePopup, Data
}

/// If the user drags a popup back to its original location, then it snaps to it if it is nearer than this.
const SNAP_DISTANCE: i32 = 10;

impl JidePopup {
    #[allow(clippy::new_without_default)]
    pub fn new() -> JidePopup {
        let c = popup_menu();
        c.set_layout(Some(BorderLayout::new(0, 0)));
        let content_pane = Component::panel(BorderLayout::new(0, 0));
        c.add_to(content_pane, "Center");
        let data = Data {
            content_pane,
            gripper: Cell::new(None),
            gripper_location: Cell::new(NORTH),
            drag: Cell::new(None),
            popup: RefCell::default(),
            listener: Cell::new(None),
            owner: Cell::new(None),
            owner_location: Cell::default(),
            original_location: Cell::default(),
            timer: Timer::new(),
            watch: Timer::new(),
            timeout: Cell::new(0),
            is_transient: Cell::new(true),
            attachable: Cell::new(true),
            detached: Cell::new(false),
            resizable: Cell::new(false),
            resizing: Cell::new(None),
            keep_size: Cell::new(None),
            keep_previous_size: Cell::new(true),
            move_operation: Cell::default(),
            default_focus: Cell::new(None),
            previous_focus: Cell::new(None),
            keep_focus: Cell::new(false),
            outside_of_screen: Cell::new(false),
            preferred_size: Cell::new(None),
            excluded: RefCell::default(),
        };
        JidePopup::attach(c, data)
    }
    /// Container for the content of the popup. Its layout is a border layout.
    pub fn content_pane(&self) -> Component {
        self.data.content_pane
    }
    /// Whether the user can move the popup by dragging the grip.
    pub fn is_movable(&self) -> bool {
        self.data.gripper.get().is_some()
    }
    pub fn set_movable(&self, movable: bool) {
        match (movable, self.data.gripper.get()) {
            (true, None) => {
                let grip = Component::panel(BorderLayout::new(0, 0));
                let size = scale(ui_manager::get_int_or("Gripper.size", 8));
                grip.set_preferred_size(Some(Dimension::new(size, size)));
                let c = self.component;
                add_event_handler(grip, Rc::new(move |_, e| JidePopup::of(c).is_some_and(|p| p.drag(e))));
                let side = match self.gripper_location() {
                    SOUTH => "South",
                    WEST => "West",
                    EAST => "East",
                    _ => "North",
                };
                c.add_to(grip, side);
                self.data.gripper.set(Some(grip));
            }
            (false, Some(grip)) => {
                self.data.gripper.set(None);
                self.component.remove(grip);
                grip.dispose();
            }
            _ => {}
        }
    }
    pub fn gripper_location(&self) -> i32 {
        self.data.gripper_location.get()
    }
    /// `NORTH` (default), `SOUTH`, `EAST` or `WEST`.
    pub fn set_gripper_location(&self, side: i32) {
        self.data.gripper_location.set(side);
        if self.is_movable() {
            self.set_movable(false);
            self.set_movable(true);
        }
    }
    /// Whether the popup is hidden if the user clicks outside of the popup; default is `true`.
    pub fn is_transient(&self) -> bool {
        self.data.is_transient.get()
    }
    pub fn set_transient(&self, v: bool) {
        self.data.is_transient.set(v);
    }
    /// Milliseconds after which the popup is hidden, except while the mouse is over the popup; zero (default) for no timeout.
    pub fn timeout(&self) -> u64 {
        self.data.timeout.get()
    }
    pub fn set_timeout(&self, ms: u64) {
        self.data.timeout.set(ms);
        if self.is_popup_visible() {
            self.start_timeout();
        }
    }
    /// Whether the user can resize the popup by dragging its lower right corner; default is `false`.
    pub fn is_resizable(&self) -> bool {
        self.data.resizable.get()
    }
    pub fn set_resizable(&self, v: bool) {
        self.data.resizable.set(v);
        self.component.repaint();
    }
    /// Whether the popup gets the size of the last time if the user has resized it; default is `true`.
    pub fn set_keep_previous_size(&self, v: bool) {
        self.data.keep_previous_size.set(v);
    }
    /// Whether the popup snaps to its original location if the user drags it near to it; default is `true`.
    pub fn is_attachable(&self) -> bool {
        self.data.attachable.get()
    }
    pub fn set_attachable(&self, v: bool) {
        self.data.attachable.set(v);
    }
    /// Whether the user has moved the popup. Detached popups stay where they are if their owner is moved.
    pub fn is_detached(&self) -> bool {
        self.data.detached.get()
    }
    pub fn move_operation(&self) -> MoveOperation {
        self.data.move_operation.get()
    }
    pub fn set_move_operation(&self, op: MoveOperation) {
        self.data.move_operation.set(op);
    }
    /// Component that is focused when the popup is shown.
    pub fn set_default_focus_component(&self, c: Option<Component>) {
        self.data.default_focus.set(c);
    }
    /// The popup is not hidden if the user clicks on this component or its descendants.
    pub fn add_excluded_component(&self, c: Component) {
        self.data.excluded.borrow_mut().push(c);
    }
    pub fn remove_excluded_component(&self, c: Component) {
        self.data.excluded.borrow_mut().retain(|x| *x != c);
    }
    pub fn remove_all_excluded_components(&self) {
        self.data.excluded.borrow_mut().clear();
    }
    pub fn is_excluded_component(&self, c: Component) -> bool {
        self.data.excluded.borrow().contains(&c)
    }
    /// Whether the component that had the focus before gets it again if the popup is hidden; default is `true`.
    pub fn is_return_focus_to_owner(&self) -> bool {
        !self.data.keep_focus.get()
    }
    pub fn set_return_focus_to_owner(&self, v: bool) {
        self.data.keep_focus.set(!v);
    }
    /// Whether the popup is moved so that it is completely on the screen; default is `true`.
    pub fn is_ensure_in_one_screen(&self) -> bool {
        !self.data.outside_of_screen.get()
    }
    pub fn set_ensure_in_one_screen(&self, v: bool) {
        self.data.outside_of_screen.set(!v);
    }
    /// Size of the popup; `None` uses the preferred size of its content.
    pub fn preferred_popup_size(&self) -> Option<Dimension> {
        self.data.preferred_size.get()
    }
    pub fn set_preferred_popup_size(&self, d: Option<Dimension>) {
        self.data.preferred_size.set(d);
    }
    /// Resizes the visible popup to its preferred size.
    pub fn pack_popup(&self) {
        self.data.keep_size.set(None);
        let d = self.popup_size();
        if let Some(p) = &*self.data.popup.borrow() {
            p.set_size(d.width, d.height);
        }
    }
    /// Component at which the popup was shown.
    pub fn owner(&self) -> Option<Component> {
        self.data.owner.get().filter(|c| c.is_alive())
    }

    fn drag(&self, e: &Event) -> bool {
        let Event::Mouse(m) = e else { return false };
        let Some(popup) = self.data.popup.borrow().clone() else { return false };
        match m.kind {
            MouseEventKind::Pressed => self.data.drag.set(Some(Point::new(m.x, m.y))),
            MouseEventKind::Dragged => {
                if let Some(d) = self.data.drag.get() {
                    let b = popup.bounds();
                    popup.set_location(b.x + m.x - d.x, b.y + m.y - d.y);
                    self.data.detached.set(true);
                }
            }
            MouseEventKind::Released => {
                self.data.drag.set(None);
                let (b, owner, o) = (popup.bounds(), self.data.owner_location.get(), self.data.original_location.get());
                let (x, y) = (owner.x + o.x, owner.y + o.y);
                let snap = scale(SNAP_DISTANCE);
                if self.is_attachable() && (b.x - x).abs() < snap && (b.y - y).abs() < snap {
                    popup.set_location(x, y);
                    self.data.detached.set(false);
                }
            }
            _ => return false,
        }
        true
    }

    /// Shows the popup below the owner.
    pub fn show_popup(&self, owner: Component) {
        self.show_popup_at(owner, 0, owner.height());
    }
    /// Shows the popup in the center of the owner, or at one of its sides (`NORTH`, `EAST` etc.) inside of the owner.
    pub fn show_popup_in(&self, owner: Component, side: i32) {
        let d = self.popup_size();
        let (w, h) = (owner.width() - d.width, owner.height() - d.height);
        let (x, y) = match side {
            NORTH => (w / 2, 0),
            SOUTH => (w / 2, h),
            WEST => (0, h / 2),
            EAST => (w, h / 2),
            _ => (w / 2, h / 2),
        };
        self.show_popup_at(owner, x, y);
    }
    fn popup_size(&self) -> Dimension {
        self.data.keep_size.get().filter(|_| self.data.keep_previous_size.get()).or(self.data.preferred_size.get()).unwrap_or_else(|| self.component.preferred_size())
    }
    /// Shows the popup at a location relative to the owner, but always inside of the screen.
    pub fn show_popup_at(&self, owner: Component, x: i32, y: i32) {
        let (c, d) = (self.component, &self.data);
        let size = self.popup_size();
        let p = popup::to_window(owner, Point::new(x, y));
        let b = popup::screen_bounds(owner);
        let mut location = if self.is_ensure_in_one_screen() {
            Point::new(p.x.min(b.x + b.width - size.width).max(b.x), p.y.min(b.y + b.height - size.height).max(b.y))
        } else { p };
        let o = popup::to_window(owner, Point::new(0, 0));
        if y == owner.height() && location.y < p.y && o.y - size.height >= b.y {
            // above the owner if there is no space below
            location.y = o.y - size.height;
        }
        d.owner_location.set(o);
        d.original_location.set(Point::new(location.x - o.x, location.y - o.y));
        d.detached.set(false);
        d.owner.set(Some(owner));
        if let Some(p) = &*d.popup.borrow() {
            p.set_location(location.x, location.y);
            self.start_timeout();
            return;
        }
        c.fire_popup_menu(PopupMenuEvent::WillBecomeVisible);
        c.set_left_to_right_tree(owner.is_left_to_right());
        let p = popup::show(Some(owner), c, location.x, location.y);
        p.set_size(size.width, size.height);
        *d.popup.borrow_mut() = Some(p);
        d.previous_focus.set(focus::focus_owner());
        if let Some(f) = d.default_focus.get() {
            f.request_focus();
        }
        d.listener.set(Some(input::add_event_listener(move |x, e| JidePopup::of(c).is_some_and(|p| p.handle_event(x, e)))));
        d.watch.start(50, Some(50), move || {
            if let Some(p) = JidePopup::of(c) {
                p.check_owner();
            }
        });
        self.start_timeout();
    }
    pub fn hide_popup(&self) {
        let d = &self.data;
        if !self.is_popup_visible() {
            return;
        }
        self.component.fire_popup_menu(PopupMenuEvent::WillBecomeInvisible);
        let Some(p) = d.popup.take() else { return };
        d.timer.stop();
        d.watch.stop();
        if let Some(l) = d.listener.take() {
            input::remove_event_listener(l);
        }
        d.drag.set(None);
        d.resizing.set(None);
        let focused = focus::focus_owner().is_some_and(|f| f == self.component || self.component.is_ancestor_of(f));
        p.hide();
        if let Some(f) = d.previous_focus.take().filter(|f| focused && self.is_return_focus_to_owner() && f.is_alive()) {
            f.request_focus();
        }
    }
    pub fn is_popup_visible(&self) -> bool {
        self.data.popup.borrow().as_ref().is_some_and(|p| p.is_visible())
    }
    /// Bounds of the visible popup in the window.
    pub fn popup_bounds(&self) -> Option<flatlaf::Rectangle> {
        self.data.popup.borrow().as_ref().map(|p| p.bounds())
    }

    fn start_timeout(&self) {
        self.data.timer.stop();
        let timeout = self.timeout();
        if timeout > 0 {
            let c = self.component;
            self.data.timer.start(timeout, None, move || {
                if let Some(p) = JidePopup::of(c) {
                    p.hide_popup();
                }
            });
        }
    }
    fn contains(&self, mut c: Component) -> bool {
        loop {
            if c == self.component || self.component.is_ancestor_of(c) {
                return true;
            }
            // popups of components in this popup, e.g. of combo boxes
            match popup::popup_of(c).and_then(|p| p.owner()) {
                Some(owner) if owner != c => c = owner,
                _ => return false,
            }
        }
    }
    fn is_excluded(&self, c: Component) -> bool {
        let is_in = |x: Component| x == c || x.is_ancestor_of(c);
        self.owner().is_some_and(is_in) || self.data.excluded.borrow().iter().any(|x| is_in(*x))
    }
    /// Handles events of all windows; locations are relative to the window.
    fn handle_event(&self, w: Component, e: &Event) -> bool {
        match e {
            Event::Mouse(m) => {
                let target = input::mouse_target(w, m.point());
                let inside = target.is_some_and(|c| self.contains(c));
                match m.kind {
                    MouseEventKind::Moved if inside => self.data.timer.stop(),
                    MouseEventKind::Moved if !self.data.timer.is_running() => self.start_timeout(),
                    MouseEventKind::Pressed if inside => return self.start_resizing(m.point()),
                    MouseEventKind::Pressed if self.is_transient() && !target.is_some_and(|c| self.is_excluded(c)) => self.hide_popup(),
                    MouseEventKind::Dragged => return self.resize(m.point()),
                    MouseEventKind::Released => return self.data.resizing.take().is_some(),
                    _ => {}
                }
                false
            }
            Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key == "ESCAPE" && self.is_transient() => {
                self.component.fire_popup_menu(PopupMenuEvent::Canceled);
                self.hide_popup();
                true
            }
            _ => false,
        }
    }
    fn start_resizing(&self, p: Point) -> bool {
        let Some(b) = self.popup_bounds().filter(|b| self.is_resizable() && b.contains(p.x, p.y)) else { return false };
        let corner = scale(10);
        if p.x < b.right() - corner || p.y < b.bottom() - corner {
            return false;
        }
        self.data.resizing.set(Some((p, Dimension::new(b.width, b.height))));
        true
    }
    fn resize(&self, p: Point) -> bool {
        let Some((start, size)) = self.data.resizing.get() else { return false };
        let min = self.component.minimum_size();
        let d = Dimension::new((size.width + p.x - start.x).max(min.width), (size.height + p.y - start.y).max(min.height));
        if let Some(popup) = &*self.data.popup.borrow() {
            popup.set_size(d.width, d.height);
        }
        self.data.keep_size.set(Some(d));
        true
    }
    /// Hides or moves the popup if the owner was hidden or moved.
    fn check_owner(&self) {
        let d = &self.data;
        let Some(owner) = self.owner().filter(|o| is_showing(*o)) else {
            self.hide_popup();
            return;
        };
        let o = popup::to_window(owner, Point::new(0, 0));
        let old = d.owner_location.get();
        if o == old || self.is_detached() {
            return;
        }
        match self.move_operation() {
            MoveOperation::Nothing => {}
            MoveOperation::Hide => self.hide_popup(),
            MoveOperation::Move => {
                d.owner_location.set(o);
                if let Some(p) = &*d.popup.borrow() {
                    let b = p.bounds();
                    p.set_location(b.x + o.x - old.x, b.y + o.y - old.y);
                }
            }
        }
    }
}

fn is_showing(c: Component) -> bool {
    let mut x = Some(c);
    while let Some(c) = x {
        if !c.is_visible() {
            return false;
        }
        x = c.parent();
    }
    true
}
