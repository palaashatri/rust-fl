//! Menus (`JMenuBar`, `JMenu`, `JMenuItem`, `JPopupMenu`, `MenuSelectionManager`)
//! and their Basic behavior.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::constants::{BOTTOM, TOP};
use super::layout::BorderLayout;
use super::scroll::{self, ScrollPaneProps};
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::laf::client_properties as cp;
use crate::laf::input_maps::{self, KeyStroke};
use crate::style_fields;
use crate::ui::component::{Component, Kind};
use crate::ui::event::{self, Event, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind, MouseWheelEvent};
use crate::ui::flat::arrow_button::FlatArrowButtonUI;
use crate::ui::popup::{self, Popup};
use crate::ui::timer::{self, Timer};
use crate::util::geom::{Dimension, Insets, Point, Rectangle};
use crate::util::system_info;

style_fields! {
    /// Properties of menu bars.
    pub struct MenuBarProps {
        "margin" margin: Option<Insets> = None,
        "borderPainted" border_painted: bool = true,
    }
}

style_fields! {
    /// Properties of popup menus.
    pub struct PopupMenuProps {
        "label" label: Option<String> = None,
        "margin" margin: Option<Insets> = None,
        "borderPainted" border_painted: bool = true,
    }
}

/// Events of popup menus (`PopupMenuListener`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupMenuEvent {
    WillBecomeVisible,
    WillBecomeInvisible,
    Canceled,
}

type PopupMenuListener = Rc<dyn Fn(Component, PopupMenuEvent)>;

/// State of a popup menu.
#[derive(Default)]
struct PopupMenuState {
    invoker: Cell<Option<Component>>,
    popup: RefCell<Option<Popup>>,
    listeners: RefCell<Vec<PopupMenuListener>>,
    scroller: RefCell<Option<Scroller>>,
}

struct MenuState {
    popup_menu: Component,
    delay: Cell<u64>,
    timer: Timer,
}

pub(crate) fn init_menu(c: Component) {
    let p = Component::new(Kind::PopupMenu);
    if let Some(s) = p.model::<PopupMenuState>() {
        s.invoker.set(Some(c));
    }
    c.set_model(Rc::new(MenuState { popup_menu: p, delay: Cell::new(200), timer: Timer::new() }));
}

pub(crate) fn init_popup_menu(c: Component) {
    c.set_model(Rc::new(PopupMenuState::default()));
}

pub(crate) fn dispose(c: Component) {
    if let Some(m) = c.model::<MenuState>() {
        m.popup_menu.dispose();
    }
    if let Some(p) = c.model::<PopupMenuState>() {
        let popup = p.popup.take();
        if let Some(p) = popup {
            p.hide();
        }
    }
}

const COMPONENT_POPUP_MENU: &str = "__flatlaf.componentPopupMenu";

impl Component {
    /// Creates a menu item (`KeyStroke` syntax for `accelerator`, e.g. `ctrl S`).
    pub fn menu_item(text: &str) -> Component {
        let c = Component::new(Kind::MenuItem);
        c.set_text(text);
        c
    }
    pub fn menu(text: &str) -> Component {
        let c = Component::new(Kind::Menu);
        c.set_text(text);
        c
    }
    pub fn check_box_menu_item(text: &str, selected: bool) -> Component {
        let c = Component::new(Kind::CheckBoxMenuItem);
        c.set_text(text);
        c.set_selected(selected);
        c
    }
    pub fn radio_button_menu_item(text: &str, selected: bool) -> Component {
        let c = Component::new(Kind::RadioButtonMenuItem);
        c.set_text(text);
        c.set_selected(selected);
        c
    }
    pub fn menu_bar() -> Component {
        Component::new(Kind::MenuBar)
    }
    /// Creates a popup menu (`new JPopupMenu()`).
    pub fn new_popup_menu() -> Component {
        Component::new(Kind::PopupMenu)
    }
    pub fn set_accelerator(self, key_stroke: &str) {
        self.set_prop("accelerator", key_stroke);
    }

    /// Popup menu of a menu.
    pub fn popup_menu(self) -> Component {
        self.model::<MenuState>().expect("not a menu").popup_menu
    }
    /// Adds a separator to a menu or popup menu.
    pub fn add_separator(self) {
        self.add(Component::new(if self.kind() == Kind::ToolBar { Kind::ToolBarSeparator } else { Kind::PopupMenuSeparator }));
    }
    /// `JMenu.setDelay()`
    pub fn set_menu_delay(self, millis: u64) {
        if let Some(m) = self.model::<MenuState>() {
            m.delay.set(millis);
        }
    }
    /// Whether a menu is in a menu bar (`JMenu.isTopLevelMenu()`).
    pub fn is_top_level_menu(self) -> bool {
        self.kind() == Kind::Menu && self.parent().is_some_and(|p| p.kind() == Kind::MenuBar)
    }

    /// Popup menu shown if the popup trigger is pressed (`JComponent.setComponentPopupMenu()`).
    pub fn set_component_popup_menu(self, popup: Option<Component>) {
        self.put_client_property(COMPONENT_POPUP_MENU, popup.map(|p| Value::Object(Rc::new(p))).unwrap_or(Value::Null));
    }
    pub fn component_popup_menu(self) -> Option<Component> {
        self.client_property(COMPONENT_POPUP_MENU).as_object::<Component>().copied().filter(|p| p.is_alive())
    }

    //---- popup menu ----

    fn popup_state(self) -> Option<Rc<PopupMenuState>> {
        self.model::<PopupMenuState>()
    }
    /// Component that has opened the popup menu.
    pub fn invoker(self) -> Option<Component> {
        self.popup_state().and_then(|s| s.invoker.get()).filter(|c| c.is_alive())
    }
    pub fn set_invoker(self, c: Option<Component>) {
        if let Some(s) = self.popup_state() {
            s.invoker.set(c);
        }
    }
    pub fn add_popup_menu_listener(self, l: impl Fn(Component, PopupMenuEvent) + 'static) {
        if let Some(s) = self.popup_state() {
            s.listeners.borrow_mut().push(Rc::new(l));
        }
    }
    /// Notifies the listeners of a popup menu. Also used if the popup menu is shown in the screen menu bar on macOS.
    pub fn fire_popup_menu(self, e: PopupMenuEvent) {
        let Some(s) = self.popup_state() else { return };
        let ls = s.listeners.borrow().clone();
        for l in ls {
            l(self, e);
        }
    }
    /// Whether the popup menu is shown.
    pub fn is_popup_visible(self) -> bool {
        self.popup_state().is_some_and(|s| s.popup.borrow().is_some())
    }
    /// Popup in which the popup menu is shown.
    pub fn popup(self) -> Option<Popup> {
        self.popup_state().and_then(|s| s.popup.borrow().clone())
    }
    /// Shows the popup menu at a location relative to the invoker (`JPopupMenu.show()`).
    pub fn show_popup(self, invoker: Component, x: i32, y: i32) {
        self.set_invoker(Some(invoker));
        let p = popup::to_window(invoker, Point::new(x, y));
        if self.is_popup_visible() {
            if let Some(popup) = self.popup() {
                popup.set_location(p.x, p.y);
            }
            return;
        }
        // set selection path before popping up
        if is_popup_menu(self) {
            set_selected_path(vec![self]);
        }
        self.fire_popup_menu(PopupMenuEvent::WillBecomeVisible);
        let popup = create_popup(self, p.x, p.y);
        if let Some(s) = self.popup_state() {
            *s.popup.borrow_mut() = Some(popup);
        }
        self.fire_property_change("visible", &Value::Bool(false), &Value::Bool(true));
    }
    pub fn hide_popup(self) {
        let Some(s) = self.popup_state() else { return };
        let Some(p) = s.popup.borrow().clone() else { return };
        self.fire_popup_menu(PopupMenuEvent::WillBecomeInvisible);
        *s.popup.borrow_mut() = None;
        let scroller = s.scroller.take();
        p.hide();
        if let Some(sc) = scroller {
            sc.dispose(self);
        }
        self.fire_property_change("visible", &Value::Bool(true), &Value::Bool(false));
        if is_popup_menu(self) && selected_path().contains(&self) {
            clear_selected_path();
        }
    }
}

/// `JPopupMenu.isPopupMenu()`: whether the popup menu does not belong to a menu.
fn is_popup_menu(c: Component) -> bool {
    c.kind() == Kind::PopupMenu && c.invoker().is_none_or(|i| i.kind() != Kind::Menu)
}

/// Client property of popup menus: maximum height in pixels. Higher menus get buttons for scrolling.
pub const MAXIMUM_POPUP_HEIGHT: &str = "flatlaf.menu.maximumPopupHeight";

//---- FlatPopupMenuUI.getPopup() ----

fn create_popup(menu: Component, mut x: i32, mut y: i32) -> Popup {
    let owner = menu.invoker();
    let size = menu.preferred_size();
    if let Some(o) = owner {
        // make sure that popup is inside of the screen
        let b = popup::screen_bounds(o);
        let max_height = match menu.client_property_int(MAXIMUM_POPUP_HEIGHT, 0) {
            h if h > 0 && h < b.height => h,
            _ => b.height,
        };
        x = x.min(b.x + b.width - size.width).max(b.x);
        y = y.min(b.y + b.height - size.height.min(max_height)).max(b.y);
        // use scroller if popup is too high
        let has_scroll_pane = menu.child(0).is_some_and(|c| c.kind() == Kind::ScrollPane);
        if !has_scroll_pane && size.height > max_height {
            let sc = Scroller::new(menu, Dimension::new(size.width, max_height));
            let p = popup::show(owner, sc.panel, x, y);
            sc.update_arrow_buttons();
            if let Some(s) = menu.popup_state() {
                *s.scroller.borrow_mut() = Some(sc);
            }
            p.pack();
            return p;
        }
    }
    popup::show(owner, menu, x, y)
}

/// Popup menu that is higher than the screen (port of `FlatPopupMenuUI.FlatPopupScroller`).
#[derive(Clone, Copy)]
struct Scroller {
    panel: Component,
    scroll_pane: Component,
    up: Component,
    down: Component,
}

impl Scroller {
    fn new(menu: Component, size: Dimension) -> Scroller {
        let panel = Component::panel(BorderLayout::new(0, 0));
        let view = Component::panel(BorderLayout::new(0, 0));
        panel.set_background_ex(menu.background(), false);
        panel.set_border(menu.border());
        menu.with_mut(|d| d.border.value = None);
        view.add_to(menu, "Center");
        let sp = Component::scroll_pane(view);
        if let Some(p) = sp.props::<ScrollPaneProps>() {
            p.vsb_policy.set(scroll::NEVER);
            p.hsb_policy.set(scroll::NEVER);
        }
        sp.set_border(None);
        let button = |direction: i32| {
            let ui = FlatArrowButtonUI::new(direction, crate::ui::flat::menu::scroll_arrow_style(menu));
            *ui.background_painter.borrow_mut() = Some(Rc::new(move |b, g| {
                if let Some(bg) = menu.background() {
                    g.set_color(bg);
                    g.fill_rect(0, 0, b.width(), b.height());
                }
            }));
            ui.into_component()
        };
        let s = Scroller { panel, scroll_pane: sp, up: button(TOP), down: button(BOTTOM) };
        for (b, units) in [(s.up, -1), (s.down, 1)] {
            let timer = Rc::new(Timer::new());
            crate::ui::add_event_handler(
                b,
                Rc::new(move |_, e| {
                    if let Event::Mouse(m) = e {
                        match m.kind {
                            MouseEventKind::Entered => timer.start(50, Some(50), move || s.scroll(units)),
                            MouseEventKind::Exited => timer.stop(),
                            _ => {}
                        }
                    }
                    false
                }),
            );
        }
        panel.add_to(sp, "Center");
        panel.add_to(s.up, "North");
        panel.add_to(s.down, "South");
        panel.set_preferred_size(Some(size));
        panel.put_client_property(cp::POPUP_BORDER_CORNER_RADIUS, Value::Int(ui_manager::get_int("PopupMenu.borderCornerRadius")));
        s
    }
    fn dispose(self, menu: Component) {
        let b = self.panel.border_prop();
        menu.with_mut(|d| d.border.value = b.value);
        if let Some(p) = menu.parent() {
            p.remove(menu);
        }
        self.panel.dispose();
    }
    fn is_alive(&self) -> bool {
        self.panel.is_alive()
    }
    fn heights(&self) -> (i32, i32) {
        (self.scroll_pane.view().map(|v| v.preferred_size().height).unwrap_or(0), self.scroll_pane.viewport().map(|v| v.height()).unwrap_or(0))
    }
    fn scroll(&self, units: i32) {
        if !self.is_alive() {
            return;
        }
        let item = Component::menu_item("X");
        let inc = item.preferred_size().height;
        item.dispose();
        self.scroll_to(self.scroll_pane.view_position().y + inc * units);
    }
    fn scroll_to(&self, y: i32) {
        let (view, extent) = self.heights();
        let p = self.scroll_pane.view_position();
        self.scroll_pane.set_view_position(Point::new(p.x, y.min(view - extent).max(0)));
        self.update_arrow_buttons();
    }
    fn update_arrow_buttons(&self) {
        self.panel.validate();
        let (view, extent) = self.heights();
        let y = self.scroll_pane.view_position().y;
        self.up.set_visible(y > 0);
        self.down.set_visible(y < view - extent);
        self.panel.validate();
        self.panel.repaint();
    }
    /// Makes the selected menu item visible.
    fn show_item(&self, item: Component) {
        if !self.is_alive() {
            return;
        }
        let (_, extent) = self.heights();
        let y = self.scroll_pane.view_position().y;
        let b = item.bounds();
        let up_visible = self.up.is_visible();
        if b.y < y {
            self.scroll_to(b.y);
        } else if b.y + b.height > y + extent {
            self.scroll_to(b.y + b.height - extent);
        }
        if !up_visible && self.up.is_visible() {
            self.scroll_to(self.scroll_pane.view_position().y + self.up.preferred_size().height);
        }
    }
}

/// Scrolls a popup menu that is higher than the screen; returns `true` if consumed.
pub fn handle_wheel(c: Component, e: &MouseWheelEvent) -> bool {
    let menu = if c.kind() == Kind::PopupMenu { Some(c) } else { c.ancestor_of_kind(Kind::PopupMenu) };
    let Some(sc) = menu.and_then(|m| m.popup_state()).and_then(|s| *s.scroller.borrow()) else { return false };
    let units = if e.delta_y > 0.0 { e.delta_y.ceil() } else { e.delta_y.floor() } as i32;
    sc.scroll(units);
    // select item under mouse
    if let Some((w, p)) = event::mouse_location() {
        if let Some(i) = popup::component_at(w, p.x, p.y).filter(|i| i.kind().is_menu_item()) {
            set_selected_path(path_of(i));
        }
    }
    true
}

//---- MenuSelectionManager ----

type SelectionListener = Rc<dyn Fn(&[Component])>;

thread_local! {
    static PATH: RefCell<Vec<Component>> = const { RefCell::new(Vec::new()) };
    static LISTENERS: RefCell<Vec<SelectionListener>> = const { RefCell::new(Vec::new()) };
    static MNEMONICS: MnemonicState = const { MnemonicState { alt_pressed_count: Cell::new(0), select_menu_on_alt_released: Cell::new(false) } };
    static TRIANGLE: RefCell<Option<SafeTriangle>> = const { RefCell::new(None) };
}

/// Selected menu elements (menu bar, menus, popup menus and menu item).
pub fn selected_path() -> Vec<Component> {
    PATH.with(|p| p.borrow().clone())
}

pub fn add_selection_listener(l: SelectionListener) {
    LISTENERS.with(|ls| ls.borrow_mut().push(l));
}

/// `MenuSelectionManager.setSelectedPath()`
pub fn set_selected_path(path: Vec<Component>) {
    let path: Vec<Component> = path.into_iter().filter(|c| c.is_alive()).collect();
    let mut current: Vec<Component> = selected_path();
    let first = current.iter().zip(&path).take_while(|(a, b)| a == b).count();
    for c in current.split_off(first).into_iter().rev() {
        PATH.with(|p| {
            let mut p = p.borrow_mut();
            if p.len() > first && p.last() == Some(&c) {
                p.pop();
            }
        });
        if c.is_alive() {
            menu_selection_changed(c, false);
        }
    }
    for c in &path[first..] {
        PATH.with(|p| p.borrow_mut().push(*c));
        if c.is_alive() {
            menu_selection_changed(*c, true);
        }
    }
    let now = selected_path();
    if now.is_empty() && MNEMONICS.with(|m| m.alt_pressed_count.get()) == 0 && crate::laf::is_mnemonics_shown() {
        crate::laf::hide_mnemonics();
    }
    TRIANGLE.with(|t| *t.borrow_mut() = SafeTriangle::create(&now));
    let ls = LISTENERS.with(|ls| ls.borrow().clone());
    for l in ls {
        l(&now);
    }
}

pub fn clear_selected_path() {
    if !selected_path().is_empty() {
        set_selected_path(Vec::new());
    }
}

/// `MenuElement.menuSelectionChanged()`
fn menu_selection_changed(c: Component, included: bool) {
    match c.kind() {
        Kind::Menu => {
            c.set_selected(included);
            if !included {
                if let Some(m) = c.model::<MenuState>() {
                    m.timer.stop();
                }
            }
        }
        k if k.is_menu_item() => {
            c.set_armed(included);
            if included {
                if let Some(sc) = c.parent().and_then(|p| p.popup_state()).and_then(|s| *s.scroller.borrow()) {
                    sc.show_item(c);
                }
            }
        }
        Kind::PopupMenu => {
            if let Some(m) = c.invoker().filter(|i| i.kind() == Kind::Menu) {
                set_menu_popup_visible(m, included);
            } else if !included {
                c.hide_popup();
            }
        }
        _ => {}
    }
}

/// `JMenu.setPopupMenuVisible()`
fn set_menu_popup_visible(m: Component, visible: bool) {
    let p = m.popup_menu();
    if visible == p.is_popup_visible() || (visible && !m.is_enabled()) {
        return;
    }
    if visible {
        p.set_left_to_right(m.is_left_to_right());
        let f = m.client_property(POPUP_MENU_ORIGIN);
        let o = f.as_object::<PopupMenuOrigin>().map_or_else(|| popup_menu_origin(m, p), |f| f(m, p));
        p.show_popup(m, o.x, o.y);
    } else {
        p.hide_popup();
    }
}

/// Computes the location of the popup of a menu, relative to the menu.
pub type PopupMenuOrigin = Box<dyn Fn(Component, Component) -> Point>;
const POPUP_MENU_ORIGIN: &str = "__flatlaf.popupMenuOrigin";

/// Sets a function that computes the location of the popup of a menu. It is invoked with menu and
/// popup before the popup is shown.
pub fn set_popup_menu_origin(menu: Component, f: impl Fn(Component, Component) -> Point + 'static) {
    let f: PopupMenuOrigin = Box::new(f);
    menu.put_client_property(POPUP_MENU_ORIGIN, Value::Object(Rc::new(f)));
}

/// `JMenu.getPopupMenuOrigin()`
pub fn popup_menu_origin(m: Component, popup: Component) -> Point {
    let s = m.size();
    let ps = popup.preferred_size();
    let pos = m.location_in_root();
    let sb = popup::screen_bounds(m);
    let ltr = m.is_left_to_right();
    let (x, y);
    if m.parent().is_some_and(|p| p.kind() == Kind::PopupMenu) {
        // submenu
        let xo = ui_manager::get_int("Menu.submenuPopupOffsetX");
        let yo = ui_manager::get_int("Menu.submenuPopupOffsetY");
        let right = s.width + xo;
        let left = -xo - ps.width;
        x = if ltr {
            if pos.x + right + ps.width >= sb.x + sb.width && sb.width - s.width < 2 * (pos.x - sb.x) {
                left
            } else {
                right
            }
        } else if pos.x + left < sb.x && sb.width - s.width > 2 * (pos.x - sb.x) {
            right
        } else {
            left
        };
        y = if pos.y + yo + ps.height >= sb.y + sb.height && sb.height - s.height < 2 * (pos.y - sb.y) { s.height - yo - ps.height } else { yo };
    } else {
        // top level menu
        let xo = ui_manager::get_int("Menu.menuPopupOffsetX");
        let yo = ui_manager::get_int("Menu.menuPopupOffsetY");
        let lead = xo;
        let trail = s.width - xo - ps.width;
        x = if ltr {
            if pos.x + lead + ps.width >= sb.x + sb.width && sb.width - s.width < 2 * (pos.x - sb.x) {
                trail
            } else {
                lead
            }
        } else if pos.x + trail < sb.x && sb.width - s.width > 2 * (pos.x - sb.x) {
            lead
        } else {
            trail
        };
        y = if pos.y + s.height + yo + ps.height >= sb.y + sb.height && sb.height - s.height < 2 * (pos.y - sb.y) { -yo - ps.height } else { s.height + yo };
    }
    Point::new(x, y)
}

/// Selection path for a menu item (`BasicMenuItemUI.getPath()`).
pub fn path_of(item: Component) -> Vec<Component> {
    let mut path = selected_path();
    if path.is_empty() {
        return path;
    }
    let parent = item.parent();
    let n = path.iter().rposition(|c| Some(*c) == parent).map(|i| i + 1).unwrap_or(0);
    path.truncate(n);
    path.push(item);
    path
}

//---- mouse ----

fn append_popup(mut path: Vec<Component>, m: Component) {
    path.push(m.popup_menu());
    set_selected_path(path);
}

fn setup_post_timer(m: Component) {
    let Some(st) = m.model::<MenuState>() else { return };
    st.timer.start(st.delay.get(), None, move || {
        if m.is_alive() {
            let path = selected_path();
            if path.last() == Some(&m) {
                append_popup(path, m);
            }
        }
    });
}

fn is_navigable(c: Component) -> bool {
    c.is_enabled() || ui_manager::get_bool("MenuItem.disabledAreNavigable")
}

/// Whether the menu item keeps the menu open if clicked with the mouse.
fn is_keep_open_on_click(item: Component) -> bool {
    let key = match item.kind() {
        Kind::CheckBoxMenuItem => "CheckBoxMenuItem.doNotCloseOnMouseClick",
        Kind::RadioButtonMenuItem => "RadioButtonMenuItem.doNotCloseOnMouseClick",
        _ => return false,
    };
    item.client_property(key).as_bool().unwrap_or_else(|| ui_manager::get_bool(key))
}

/// Clicks a menu item (`BasicMenuItemUI.doClick()`).
pub fn click_item(item: Component, by_mouse: bool) {
    if !item.is_enabled() {
        if !by_mouse {
            clear_selected_path();
        }
        return;
    }
    if !(by_mouse && is_keep_open_on_click(item)) {
        clear_selected_path();
    }
    if item.is_alive() {
        let armed = item.is_armed();
        item.do_click();
        if armed {
            item.set_armed(true);
        }
    }
}

/// Menu element at a location of the window.
fn element_at(c: Component, e: &MouseEvent) -> Option<Component> {
    let x = popup::component_at(popup::top_level(c), e.window_x, e.window_y)?;
    let mut x = Some(x);
    while let Some(y) = x {
        if y.kind().is_menu_item() || matches!(y.kind(), Kind::PopupMenu | Kind::MenuBar) {
            return Some(y);
        }
        x = y.parent();
    }
    None
}

fn mouse_entered(c: Component) {
    if c.kind() != Kind::Menu {
        let path = path_of(c);
        if !path.is_empty() && is_navigable(c) {
            set_selected_path(path);
        }
        return;
    }
    if !is_navigable(c) {
        return;
    }
    let path = selected_path();
    if !c.is_top_level_menu() {
        if path.last() != Some(&c.popup_menu()) {
            let path = path_of(c);
            if c.model::<MenuState>().is_some_and(|m| m.delay.get() == 0) {
                append_popup(path, c);
            } else {
                set_selected_path(path);
                setup_post_timer(c);
            }
        }
    } else if let (Some(first), Some(parent)) = (path.first(), c.parent()) {
        if *first == parent {
            set_selected_path(vec![parent, c, c.popup_menu()]);
        }
    }
}

/// Default mouse behavior of menu items and menus.
pub fn handle_mouse_event(c: Component, e: &MouseEvent) -> bool {
    let is_menu = c.kind() == Kind::Menu;
    if is_menu && c.is_top_level_menu() && c.prop_bool("rolloverEnabled") {
        match e.kind {
            MouseEventKind::Entered => c.set_rollover(true),
            MouseEventKind::Exited => c.set_rollover(false),
            _ => {}
        }
    }
    match e.kind {
        MouseEventKind::Entered => mouse_entered(c),
        MouseEventKind::Exited => {
            if !is_menu {
                let mut path = selected_path();
                if path.len() > 1 && path.last() == Some(&c) {
                    path.pop();
                    set_selected_path(path);
                }
            }
        }
        MouseEventKind::Pressed if is_menu => {
            if !c.is_enabled() {
                return true;
            }
            if c.is_top_level_menu() {
                if c.is_selected() && c.popup_menu().is_popup_visible() {
                    clear_selected_path();
                } else if let Some(p) = c.parent() {
                    set_selected_path(vec![p, c]);
                }
            }
            let path = selected_path();
            if !path.is_empty() && path.last() != Some(&c.popup_menu()) {
                if c.is_top_level_menu() || c.model::<MenuState>().is_some_and(|m| m.delay.get() == 0) {
                    append_popup(path, c);
                } else {
                    setup_post_timer(c);
                }
            }
        }
        MouseEventKind::Dragged => {
            // select item under the mouse
            if let Some(x) = element_at(c, e).filter(|x| x.kind().is_menu_item()) {
                let path = selected_path();
                if path.last() != Some(&x) && !(x.kind() == Kind::Menu && path.contains(&x.popup_menu())) {
                    mouse_entered(x);
                }
            } else {
                let mut path = selected_path();
                if path.len() > 1 && path.last().is_some_and(|l| l.kind().is_menu_item() && l.kind() != Kind::Menu) {
                    path.pop();
                    set_selected_path(path);
                }
            }
        }
        MouseEventKind::Released => match element_at(c, e) {
            Some(x) if x.kind() == Kind::Menu => {}
            Some(x) if x.kind().is_menu_item() => click_item(x, true),
            // released over a separator or gap of a popup menu
            Some(x) if x.kind() == Kind::PopupMenu => {}
            _ if is_menu => clear_selected_path(),
            _ => {}
        },
        _ => {}
    }
    true
}

/// Closes menus if the mouse is pressed outside of them (`BasicPopupMenuUI.MouseGrabber`).
///
/// Must be invoked before dispatching a mouse press event. Returns `true` if
/// the event should not be dispatched.
pub fn mouse_pressed(target: Option<Component>) -> bool {
    let path = selected_path();
    let Some(first) = path.first().copied() else { return false };
    let mut c = target;
    while let Some(x) = c {
        if x.kind().is_menu_item() || matches!(x.kind(), Kind::PopupMenu | Kind::MenuBar) || x.client_property("doNotCancelPopup").as_str() == Some("HidePopupKey") {
            return false;
        }
        // scroller
        if x.with(|d| d.is_popup) {
            return false;
        }
        c = x.parent();
    }
    let consume = first.kind() == Kind::PopupMenu
        && match first.invoker() {
            Some(i) if i.kind() == Kind::ComboBox => ui_manager::get_bool("ComboBox.consumeEventOnClose"),
            _ => ui_manager::get_bool("PopupMenu.consumeEventOnClose"),
        };
    fire_canceled(&path);
    clear_selected_path();
    consume
}

fn fire_canceled(path: &[Component]) {
    if let Some(p) = path.iter().rev().find(|c| c.kind() == Kind::PopupMenu) {
        p.fire_popup_menu(PopupMenuEvent::Canceled);
    }
}

//---- keyboard ----

/// Menu elements in a menu bar, menu or popup menu (`MenuElement.getSubElements()`).
pub fn sub_elements(c: Component) -> Vec<Component> {
    match c.kind() {
        Kind::Menu => vec![c.popup_menu()],
        _ => c.children().into_iter().filter(|c| c.kind().is_menu_item()).collect(),
    }
}

fn find_enabled_child(subs: &[Component], from: Option<Component>, forward: bool) -> Option<Component> {
    let ok = |c: &&Component| is_navigable(**c) && c.is_visible();
    let i = from.and_then(|f| subs.iter().position(|c| *c == f));
    let (before, after) = match i {
        Some(i) => (&subs[..i], &subs[i + 1..]),
        None if forward => (&subs[..0], subs),
        None => (subs, &subs[..0]),
    };
    if forward {
        after.iter().find(ok).or_else(|| before.iter().find(ok)).copied()
    } else {
        before.iter().rev().find(ok).or_else(|| after.iter().rev().find(ok)).copied()
    }
}

fn select_item(forward: bool) {
    let mut path = selected_path();
    let len = path.len();
    if len == 0 {
        return;
    }
    let last = path[len - 1];
    if len == 1 && last.kind() == Kind::PopupMenu {
        path.extend(find_enabled_child(&sub_elements(last), None, forward));
    } else if len == 2 && path[0].kind() == Kind::MenuBar && last.kind() == Kind::Menu {
        // a top level menu is selected, but its popup is not shown
        let popup = last.popup_menu();
        path.push(popup);
        path.extend(find_enabled_child(&sub_elements(popup), None, true));
    } else if last.kind() == Kind::PopupMenu && path[len - 2].kind() == Kind::Menu {
        // a menu is open, but no item selected
        match find_enabled_child(&sub_elements(last), None, forward) {
            Some(n) => path.push(n),
            None => {
                if len <= 2 || path[len - 3].kind() != Kind::PopupMenu {
                    return;
                }
                let menu = path[len - 2];
                match find_enabled_child(&sub_elements(path[len - 3]), Some(menu), forward) {
                    Some(n) if n != menu => {
                        path.pop();
                        path[len - 2] = n;
                    }
                    _ => return,
                }
            }
        }
    } else {
        let subs = sub_elements(path[len - 2]);
        match find_enabled_child(&subs, Some(last), forward).or_else(|| find_enabled_child(&subs, None, forward)) {
            Some(n) => path[len - 1] = n,
            None => return,
        }
    }
    set_selected_path(path);
}

fn select_parent_child(child: bool) {
    let mut path = selected_path();
    let len = path.len();
    if !child {
        // close open submenu
        let mut i = len.wrapping_sub(1);
        if len > 2 && path[i].kind() != Kind::PopupMenu {
            i -= 1;
        }
        if len > 2 && path[i].kind() == Kind::PopupMenu && i > 0 && path[i - 1].kind() == Kind::Menu && !path[i - 1].is_top_level_menu() {
            path.truncate(i);
            return set_selected_path(path);
        }
    } else if len > 0 && path[len - 1].kind() == Kind::Menu && !path[len - 1].is_top_level_menu() {
        // open selected submenu
        let popup = path[len - 1].popup_menu();
        path.push(popup);
        path.extend(find_enabled_child(&sub_elements(popup), None, true));
        return set_selected_path(path);
    }
    // select another top level menu
    if len > 1 && path[0].kind() == Kind::MenuBar {
        let cur = path[1];
        if let Some(next) = find_enabled_child(&sub_elements(path[0]), Some(cur), child).filter(|n| *n != cur) {
            let mut p = vec![path[0], next];
            if len > 2 {
                p.push(next.popup_menu());
            }
            set_selected_path(p);
        }
    }
}

fn cancel() {
    let path = selected_path();
    fire_canceled(&path);
    if ui_manager::get_string("Menu.cancelMode").as_deref() == Some("hideMenuTree") || path.len() <= 2 {
        return clear_selected_path();
    }
    // unselect menu item and its popup by default
    let mut n = 2;
    let last = path[path.len() - 1];
    if last.kind() == Kind::PopupMenu {
        let prev = path[path.len() - 2];
        if prev.kind() == Kind::Menu {
            n = if prev.is_enabled() && last.child_count() > 0 { 1 } else { 3 };
        }
    }
    let mut keep = path.len().saturating_sub(n);
    if keep <= 2 && !ui_manager::get_bool("Menu.preserveTopLevelSelection") {
        keep = 0;
    }
    set_selected_path(path[..keep].to_vec());
}

fn activate_selected() {
    let mut path = selected_path();
    let Some(last) = path.last().copied() else { return };
    if last.kind() == Kind::Menu {
        path.push(last.popup_menu());
        set_selected_path(path);
    } else if last.kind().is_menu_item() {
        click_item(last, false);
    }
}

/// Handles key events while a menu is open. Must be invoked before the event is
/// dispatched to the focus owner. Returns `true` if consumed.
pub fn process_key_event(e: &KeyEvent) -> bool {
    let path = selected_path();
    let Some(first) = path.first().copied() else { return false };
    // a component in a popup menu, which is not a menu item, may have the focus
    if let Some(owner) = crate::ui::focus::focus_owner() {
        if !owner.kind().is_menu_item() && path.iter().any(|p| p.kind() == Kind::PopupMenu && *p != owner && p.is_ancestor_of(owner)) && crate::ui::dispatch_event(owner, &Event::Key(e.clone())) {
            return true;
        }
    }
    if e.kind == KeyEventKind::Pressed {
        // keys for combo box popups are processed by the combo box
        if first.invoker_kind() == Some(Kind::ComboBox) {
            return false;
        }
        let ks = e.key_stroke();
        let ltr = path.last().is_none_or(|c| c.is_left_to_right());
        let action = if ltr { None } else { input_maps::lookup_action("PopupMenu.selectedWindowInputMapBindings.RightToLeft", &ks) }
            .or_else(|| input_maps::lookup_action("PopupMenu.selectedWindowInputMapBindings", &ks));
        match action.as_deref() {
            Some("cancel") => cancel(),
            Some("selectNext") => select_item(true),
            Some("selectPrevious") => select_item(false),
            Some("selectParent") => select_parent_child(false),
            Some("selectChild") => select_parent_child(true),
            Some("return") => activate_selected(),
            _ => return process_mnemonic(&path, e) || process_accelerator(first, &ks) || e.modifiers == 0,
        }
        return true;
    }
    first.invoker_kind() != Some(Kind::ComboBox)
}

impl Component {
    fn invoker_kind(self) -> Option<Kind> {
        self.invoker().map(|i| i.kind())
    }
}

/// Selects or clicks the menu item with a matching mnemonic.
fn process_mnemonic(path: &[Component], e: &KeyEvent) -> bool {
    if e.modifiers & !(KeyStroke::SHIFT | KeyStroke::ALT) != 0 {
        return false;
    }
    let mut ch = e.key.chars();
    let (Some(k), None) = (ch.next(), ch.next()) else { return false };
    let k = k.to_ascii_uppercase() as i32;
    // popup menu or menu bar that contains the selected item
    let Some(i) = path.iter().rposition(|c| c.kind() == Kind::PopupMenu || (c.kind() == Kind::MenuBar && path.len() <= 2)) else { return false };
    let items: Vec<Component> = sub_elements(path[i]).into_iter().filter(|c| is_navigable(*c) && c.is_visible() && c.prop_int("mnemonic") == k).collect();
    let selected = path.get(i + 1).copied();
    match items.len() {
        0 => false,
        1 => {
            let mut p = path[..=i].to_vec();
            let item = items[0];
            p.push(item);
            if item.kind() == Kind::Menu {
                let popup = item.popup_menu();
                p.push(popup);
                p.extend(find_enabled_child(&sub_elements(popup), None, true));
                set_selected_path(p);
            } else {
                set_selected_path(p);
                click_item(item, false);
            }
            true
        }
        n => {
            // select next matching item
            let next = items.iter().position(|c| Some(*c) == selected).map(|x| items[(x + 1) % n]).unwrap_or(items[0]);
            let mut p = path[..=i].to_vec();
            p.push(next);
            set_selected_path(p);
            true
        }
    }
}

/// Clicks the menu item with the given accelerator. `c` is a menu bar, menu or popup menu.
pub fn process_accelerator(c: Component, ks: &KeyStroke) -> bool {
    if ks.typed.is_some() {
        return false;
    }
    for item in sub_elements(c) {
        if item.kind() == Kind::Menu || item.kind() == Kind::PopupMenu {
            if item.is_enabled() && process_accelerator(item, ks) {
                return true;
            }
        } else if item.is_enabled() && item.prop_str("accelerator").and_then(|a| KeyStroke::parse(&a)).is_some_and(|a| a == *ks) {
            click_item(item, false);
            return true;
        }
    }
    false
}

/// Performs an action of a menu item (`doClick`) or menu (`selectMenu` and `doClick`).
pub fn perform_action(c: Component, action: &str) -> bool {
    let is_menu = c.kind() == Kind::Menu;
    match action {
        "selectMenu" | "doClick" if is_menu => {
            let popup = c.popup_menu();
            // path to the menu
            let mut path = vec![c];
            let mut x = c.parent();
            while let Some(p) = x {
                path.insert(0, p);
                x = if p.kind() == Kind::PopupMenu { p.invoker().filter(|m| m.kind() == Kind::Menu) } else { None };
                if let Some(m) = x {
                    path.insert(0, m);
                    x = m.parent();
                }
            }
            path.push(popup);
            if action == "selectMenu" {
                path.extend(find_enabled_child(&sub_elements(popup), None, true));
            }
            set_selected_path(path);
        }
        "doClick" => click_item(c, false),
        _ => return false,
    }
    true
}

/// Selection path of the first menu of a menu bar. The popup of the menu is not shown on Windows,
/// unless a screen reader is running, because otherwise it would not announce the menu bar.
fn first_menu_path(menu_bar: Component, menu: Component, windows: bool, screen_reader_active: bool) -> Vec<Component> {
    let mut path = vec![menu_bar, menu];
    if !windows || screen_reader_active {
        path.push(menu.popup_menu());
    }
    path
}

/// Selects the first menu of a menu bar.
pub fn take_focus(menu_bar: Component) -> bool {
    if let Some(m) = sub_elements(menu_bar).first().copied() {
        set_selected_path(first_menu_path(menu_bar, m, system_info::is_windows(), system_info::is_screen_reader_active()));
        crate::laf::show_mnemonics();
    }
    true
}

/// Handles window-wide key bindings of a menu bar (`F10`, mnemonics and accelerators).
/// Invoked for key events that were not consumed by the focus owner.
pub fn process_menu_bar_key_event(menu_bar: Component, e: &KeyEvent) -> bool {
    if e.kind == KeyEventKind::Typed || !menu_bar.is_visible() {
        return false;
    }
    let ks = e.key_stroke();
    if super::window::is_screen_menu_bar(menu_bar) {
        return process_accelerator(menu_bar, &ks);
    }
    if input_maps::lookup_action("MenuBar.windowBindings", &ks).as_deref() == Some("takeFocus") {
        return take_focus(menu_bar);
    }
    // Alt + mnemonic
    let mask = if system_info::is_macos() { KeyStroke::CTRL | KeyStroke::ALT } else { KeyStroke::ALT };
    if e.kind == KeyEventKind::Pressed && e.modifiers == mask && e.key.chars().count() == 1 {
        let k = e.key.chars().next().unwrap_or(' ').to_ascii_uppercase() as i32;
        if let Some(m) = sub_elements(menu_bar).into_iter().find(|m| m.is_enabled() && m.is_visible() && m.kind() == Kind::Menu && m.prop_int("mnemonic") == k) {
            let popup = m.popup_menu();
            let mut path = vec![menu_bar, m, popup];
            path.extend(sub_elements(popup).first());
            set_selected_path(path);
            return true;
        }
    }
    process_accelerator(menu_bar, &ks)
}

//---- MnemonicHandler ----

struct MnemonicState {
    alt_pressed_count: Cell<i32>,
    select_menu_on_alt_released: Cell<bool>,
}

fn show_mnemonics(show: bool) {
    if show == crate::laf::is_mnemonics_shown() {
        return;
    }
    if show {
        crate::laf::show_mnemonics();
    } else {
        crate::laf::hide_mnemonics();
    }
}

/// Shows/hides mnemonics if the Alt key is pressed/released (port of `MnemonicHandler`).
/// Invoked for all key events after they have been dispatched. `consumed` tells
/// whether the event was consumed. Returns `true` if the event should be consumed.
pub fn post_process_key_event(menu_bar: Option<Component>, e: &KeyEvent, consumed: bool) -> bool {
    let pressed = e.kind == KeyEventKind::Pressed;
    let should_show = || pressed || !selected_path().is_empty();
    if system_info::is_macos() {
        if e.key == "CONTROL" || e.key == "ALT" {
            show_mnemonics(should_show() && e.modifiers & KeyStroke::CTRL != 0 && e.modifiers & KeyStroke::ALT != 0);
        }
        return false;
    }
    if !system_info::is_windows() {
        if e.key == "ALT" {
            show_mnemonics(should_show());
        }
        return false;
    }
    // Windows: select first menu in menu bar if Alt key is pressed and released
    MNEMONICS.with(|m| {
        if e.key != "ALT" {
            m.select_menu_on_alt_released.set(false);
            return false;
        }
        if pressed {
            m.alt_pressed_count.set(m.alt_pressed_count.get() + 1);
            if m.alt_pressed_count.get() == 1 && !consumed {
                let empty = selected_path().is_empty();
                m.select_menu_on_alt_released.set(empty);
                if !empty {
                    clear_selected_path();
                }
            }
            show_mnemonics(should_show());
            return true;
        }
        if e.kind == KeyEventKind::Released {
            m.alt_pressed_count.set(0);
            let mut shown = false;
            if m.select_menu_on_alt_released.replace(false) && !consumed && selected_path().is_empty() {
                if let Some((mb, first)) = menu_bar.and_then(|mb| sub_elements(mb).first().map(|f| (mb, *f))) {
                    set_selected_path(first_menu_path(mb, first, true, system_info::is_screen_reader_active()));
                    show_mnemonics(true);
                    shown = true;
                }
            }
            if !shown {
                show_mnemonics(should_show());
            }
        }
        false
    })
}

/// Closes menus and hides mnemonics if a window is deactivated or moved
/// (also port of `LinuxPopupMenuCanceler`).
pub fn window_deactivated() {
    MNEMONICS.with(|m| {
        m.alt_pressed_count.set(0);
        m.select_menu_on_alt_released.set(false);
    });
    clear_selected_path();
    show_mnemonics(false);
}

//---- SubMenuUsabilityHelper ----

/// Improves usability of submenus by ignoring mouse events while the mouse is
/// moved in a "safe triangle" towards the submenu (port of `SubMenuUsabilityHelper`).
struct SafeTriangle {
    window: Component,
    mouse: Point,
    target_x: i32,
    target_top_y: i32,
    target_bottom_y: i32,
    invoker_bounds: Rectangle,
    new_mouse: Point,
    update_timer: Timer,
    timeout_timer: Timer,
}

impl SafeTriangle {
    fn create(path: &[Component]) -> Option<SafeTriangle> {
        if !crate::laf::system_properties::get_boolean(crate::laf::system_properties::USE_SUB_MENU_SAFE_TRIANGLE, true) || !ui_manager::get_bool_or("Menu.useSafeTriangle", true) {
            return None;
        }
        let popup = *path.last()?;
        if popup.kind() != Kind::PopupMenu {
            return None;
        }
        let invoker = popup.invoker().filter(|i| i.kind() == Kind::Menu && !i.is_top_level_menu())?;
        let (window, mouse) = event::mouse_location()?;
        let l = invoker.location_in_root();
        let ib = Rectangle::new(l.x, l.y, invoker.width(), invoker.height());
        if !ib.contains(mouse.x, mouse.y) {
            return None;
        }
        let pb = popup.popup()?.bounds();
        Some(SafeTriangle {
            window,
            mouse,
            target_x: if mouse.x < pb.x + pb.width / 2 { pb.x } else { pb.x + pb.width },
            target_top_y: pb.y,
            target_bottom_y: pb.y + pb.height,
            invoker_bounds: ib,
            new_mouse: mouse,
            update_timer: Timer::new(),
            timeout_timer: Timer::new(),
        })
    }
    fn contains(&self, p: Point) -> bool {
        let (ax, ay) = (self.mouse.x as f64, self.mouse.y as f64);
        let tx = self.target_x as f64;
        let (px, py) = (p.x as f64, p.y as f64);
        if tx == ax {
            return false;
        }
        let t = (px - ax) / (tx - ax);
        if !(0.0..=1.0).contains(&t) || (t == 0.0 && py != ay) {
            return false;
        }
        let y1 = ay + (self.target_top_y as f64 - ay) * t;
        let y2 = ay + (self.target_bottom_y as f64 - ay) * t;
        py >= y1 && py < y2
    }
}

/// Filters mouse move and drag events; returns `true` if the event must be ignored.
/// `repost` is invoked to dispatch the last ignored event again.
pub fn filter_mouse_move(window: Component, p: Point, repost: impl Fn() + 'static) -> bool {
    TRIANGLE.with(|t| {
        let mut b = t.borrow_mut();
        let Some(tr) = b.as_mut().filter(|t| t.window == window) else { return false };
        tr.new_mouse = p;
        tr.update_timer.stop();
        tr.timeout_timer.stop();
        if !tr.contains(p) {
            tr.mouse = p;
            return false;
        }
        tr.update_timer.start(50, None, || {
            TRIANGLE.with(|t| {
                if let Some(t) = t.borrow_mut().as_mut() {
                    t.mouse = t.new_mouse;
                }
            })
        });
        tr.timeout_timer.start(200, None, move || {
            let outside = TRIANGLE.with(|t| t.borrow().as_ref().is_some_and(|t| !t.invoker_bounds.contains(t.new_mouse.x, t.new_mouse.y)));
            if outside {
                let old = TRIANGLE.with(|t| t.borrow_mut().take());
                drop(old);
                repost();
            }
        });
        true
    })
}

//---- context menus ----

/// Shows the popup menu of the focused component at its center (action `postPopup` of root panes).
pub fn post_popup() -> bool {
    let Some(c) = crate::ui::focus::focus_owner() else { return false };
    // like JComponent.getComponentPopupMenu(), popup menus of ancestors are used, too
    let mut x = Some(c);
    while let Some(y) = x {
        if let Some(p) = y.component_popup_menu() {
            let r = super::scroll::visible_rect(c);
            p.show_popup(c, r.x + r.width / 2, r.y + r.height / 2);
            return true;
        }
        x = y.parent();
    }
    false
}

/// Shows the component popup menu if the event is a popup trigger.
pub fn process_popup_trigger(c: Component, e: &MouseEvent) -> bool {
    if !e.popup_trigger {
        return false;
    }
    let mut x = Some(c);
    while let Some(y) = x {
        if let Some(p) = y.component_popup_menu() {
            if y.is_enabled() {
                let l = y.location_in_root();
                let (px, py) = (e.window_x - l.x, e.window_y - l.y);
                timer::invoke_later(move || {
                    if p.is_alive() && y.is_alive() {
                        p.show_popup(y, px, py);
                    }
                });
            }
            return true;
        }
        x = y.parent();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_menu_popup() {
        crate::laf::themes::FlatLightLaf::setup();
        let (menu_bar, menu) = (Component::new(Kind::MenuBar), Component::menu("File"));
        menu_bar.add(menu);
        let shows_popup = |windows, screen_reader| first_menu_path(menu_bar, menu, windows, screen_reader).len() == 3;
        assert!(shows_popup(false, false));
        assert!(!shows_popup(true, false));
        assert!(shows_popup(true, true));
    }
}
