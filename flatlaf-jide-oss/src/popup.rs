//! Popups that can contain any component, and popup menus.

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::flat::menu::FlatPopupMenuUI;
use flatlaf::ui::{add_event_handler, set_ui_class};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Component, Dimension, Point};

/// Creates a popup menu (`JidePopupMenu`).
pub fn popup_menu() -> Component {
    let c = Component::new_popup_menu();
    set_ui_class(c, "JidePopupMenuUI", |_| Rc::new(FlatPopupMenuUI::new()));
    c
}

pub(crate) struct Data {
    content_pane: Component,
    gripper: Cell<Option<Component>>,
    drag: Cell<Option<Point>>,
}

component_type! {
    /// A popup that can contain any component (`JidePopup`).
    JidePopup, Data
}

impl JidePopup {
    #[allow(clippy::new_without_default)]
    pub fn new() -> JidePopup {
        // a popup menu is hidden if the user clicks outside of it
        let c = popup_menu();
        c.set_layout(Some(BorderLayout::new(0, 0)));
        let content_pane = Component::panel(BorderLayout::new(0, 0));
        c.add_to(content_pane, "Center");
        JidePopup::attach(c, Data { content_pane, gripper: Cell::new(None), drag: Cell::new(None) })
    }
    /// Container for the content of the popup. Its layout is a border layout.
    pub fn content_pane(&self) -> Component {
        self.data.content_pane
    }
    /// Whether the user can move the popup by dragging the grip at the top.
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
                c.add_to(grip, "North");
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
    fn drag(&self, e: &Event) -> bool {
        let Event::Mouse(m) = e else { return false };
        let Some(popup) = self.component.popup() else { return false };
        match m.kind {
            MouseEventKind::Pressed => self.data.drag.set(Some(Point::new(m.x, m.y))),
            MouseEventKind::Dragged => {
                if let Some(d) = self.data.drag.get() {
                    let b = popup.bounds();
                    popup.set_location(b.x + m.x - d.x, b.y + m.y - d.y);
                }
            }
            MouseEventKind::Released => self.data.drag.set(None),
            _ => return false,
        }
        true
    }

    /// Shows the popup below the owner.
    pub fn show_popup(&self, owner: Component) {
        self.show_popup_at(owner, 0, owner.height());
    }
    /// Shows the popup at a location relative to the owner.
    pub fn show_popup_at(&self, owner: Component, x: i32, y: i32) {
        self.component.show_popup(owner, x, y);
    }
    pub fn hide_popup(&self) {
        self.component.hide_popup();
    }
    pub fn is_popup_visible(&self) -> bool {
        self.component.is_popup_visible()
    }
}
