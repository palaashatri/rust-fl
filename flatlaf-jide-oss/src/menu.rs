//! Menus with more options for their popup (`JideMenu`, `JidePopupMenu`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::menu::{popup_menu_origin, set_popup_menu_origin, PopupMenuEvent, MAXIMUM_POPUP_HEIGHT};
use flatlaf::{Component, Insets, Point};

use crate::popup_menu;

/// Location of the popup relative to a [`JideMenu`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopupAlignment {
    /// The side of a normal menu.
    #[default]
    Default,
    /// Left edges are aligned.
    Left,
    /// Right edges are aligned.
    Right,
    /// The popup is above the menu.
    Top,
    /// The popup is below the menu.
    Bottom,
}

type MenuFn = Rc<dyn Fn(Component)>;
type OriginFn = Rc<dyn Fn(Component, Component) -> Point>;

#[derive(Default)]
struct Data {
    creator: RefCell<Option<MenuFn>>,
    customizer: RefCell<Option<MenuFn>>,
    origin: RefCell<Option<OriginFn>>,
    horizontal: Cell<PopupAlignment>,
    vertical: Cell<PopupAlignment>,
}

component_type! {
    /// A menu that can create its items when it is opened, and whose popup can be placed at other sides.
    JideMenu, Data
}

impl JideMenu {
    pub fn new(text: &str) -> JideMenu {
        let c = Component::menu(text);
        let m = JideMenu::attach(c, Data::default());
        set_popup_menu_origin(c, |c, popup| match JideMenu::of(c) {
            Some(m) => m.prepare_popup(popup),
            None => popup_menu_origin(c, popup),
        });
        m
    }
    /// Sets a function that fills the popup menu, which is passed to the function. The popup menu is cleared
    /// and filled each time before it is shown.
    pub fn set_menu_creator(&self, f: impl Fn(Component) + 'static) {
        *self.data.creator.borrow_mut() = Some(Rc::new(f));
        // a menu without items may be handled differently
        let popup = self.component.popup_menu();
        if popup.child_count() == 0 {
            self.create_items(popup);
        }
    }
    /// Sets a function that is invoked with the popup menu before it is shown.
    pub fn set_popup_menu_customizer(&self, f: impl Fn(Component) + 'static) {
        *self.data.customizer.borrow_mut() = Some(Rc::new(f));
    }
    /// Sets a function that computes the location of the popup relative to the menu, from menu and popup.
    pub fn set_origin_calculator(&self, f: impl Fn(Component, Component) -> Point + 'static) {
        *self.data.origin.borrow_mut() = Some(Rc::new(f));
    }
    pub fn popup_horizontal_alignment(&self) -> PopupAlignment {
        self.data.horizontal.get()
    }
    /// `Left` or `Right`.
    pub fn set_popup_horizontal_alignment(&self, a: PopupAlignment) {
        self.data.horizontal.set(a);
    }
    pub fn popup_vertical_alignment(&self) -> PopupAlignment {
        self.data.vertical.get()
    }
    /// `Top` or `Bottom`.
    pub fn set_popup_vertical_alignment(&self, a: PopupAlignment) {
        self.data.vertical.set(a);
    }
    fn create_items(&self, popup: Component) {
        let creator = self.data.creator.borrow().clone();
        if let Some(f) = creator {
            popup.remove_all();
            f(popup);
        }
    }
    fn prepare_popup(&self, popup: Component) -> Point {
        let (c, d) = (self.component, &self.data);
        self.create_items(popup);
        let customizer = d.customizer.borrow().clone();
        if let Some(f) = customizer {
            f(popup);
        }
        let origin = d.origin.borrow().clone();
        if let Some(f) = origin {
            return f(c, popup);
        }
        let mut p = popup_menu_origin(c, popup);
        let size = popup.preferred_size();
        match d.horizontal.get() {
            PopupAlignment::Left => p.x = 0,
            PopupAlignment::Right => p.x = c.width() - size.width,
            _ => {}
        }
        match d.vertical.get() {
            PopupAlignment::Top => p.y = -size.height,
            PopupAlignment::Bottom => p.y = c.height(),
            _ => {}
        }
        p
    }
}

/// Creates a popup menu that shows at most the given number of items. The user can scroll to the other items.
pub fn popup_menu_with_visible_items(count: usize) -> Component {
    let p = popup_menu();
    set_visible_menu_item_count(p, count);
    p
}

/// Limits the height of a popup menu to a number of items.
pub fn set_visible_menu_item_count(popup: Component, count: usize) {
    const COUNT: &str = "JidePopupMenu.visibleMenuItemCount";
    let installed = popup.client_property_int(COUNT, -1) >= 0;
    popup.put_client_property(COUNT, count as i32);
    if installed {
        return;
    }
    popup.add_popup_menu_listener(move |p, e| {
        if !matches!(e, PopupMenuEvent::WillBecomeVisible) {
            return;
        }
        let count = p.client_property_int(COUNT, 0) as usize;
        let items = p.children();
        let i: Insets = p.insets();
        let height: i32 = items.iter().take(count).map(|c| c.preferred_size().height).sum();
        p.put_client_property(MAXIMUM_POPUP_HEIGHT, if count > 0 && items.len() > count { height + i.height() } else { 0 });
    });
}
