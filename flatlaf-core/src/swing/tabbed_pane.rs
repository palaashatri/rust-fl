//! Tabbed panes (`JTabbedPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::constants::*;
use crate::defaults::value::Value;
use crate::icons::Icon;
use crate::style_fields;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::KeyEvent;
use crate::util::color::Color;
use crate::util::geom::Rectangle;

/// Tab layout policies.
pub const WRAP_TAB_LAYOUT: i32 = 0;
pub const SCROLL_TAB_LAYOUT: i32 = 1;

/// Layout constraint of components that render a tab (`setTabComponentAt()`).
pub(crate) const TAB_COMPONENT: &str = "TAB_COMPONENT";

style_fields! {
    /// Properties of tabbed panes.
    pub struct TabbedPaneProps {
        "tabPlacement" tab_placement: i32 = TOP,
        "tabLayoutPolicy" tab_layout_policy: i32 = WRAP_TAB_LAYOUT,
    }
}

/// A tab.
#[derive(Clone)]
pub struct Tab {
    pub title: Option<String>,
    pub icon: Option<Rc<dyn Icon>>,
    pub disabled_icon: Option<Rc<dyn Icon>>,
    pub component: Option<Component>,
    pub tab_component: Option<Component>,
    pub tooltip: Option<String>,
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    pub enabled: bool,
    pub mnemonic: Option<char>,
    pub mnemonic_index: i32,
}

impl Tab {
    pub fn new(title: &str, component: Component) -> Tab {
        Tab { component: Some(component), ..Tab::without_component(title) }
    }
    /// A tab that has no content.
    pub fn without_component(title: &str) -> Tab {
        Tab {
            title: Some(title.to_string()),
            icon: None,
            disabled_icon: None,
            component: None,
            tab_component: None,
            tooltip: None,
            foreground: None,
            background: None,
            enabled: true,
            mnemonic: None,
            mnemonic_index: -1,
        }
    }
    pub fn icon(mut self, icon: Rc<dyn Icon>) -> Tab {
        self.icon = Some(icon);
        self
    }
    pub fn tooltip(mut self, text: &str) -> Tab {
        self.tooltip = Some(text.to_string());
        self
    }
}

/// Closes a tab; invoked with the tabbed pane and the index of the tab
/// (client property [`TABBED_PANE_TAB_CLOSE_CALLBACK`](crate::laf::client_properties::TABBED_PANE_TAB_CLOSE_CALLBACK)).
pub type TabCloseCallback = Rc<dyn Fn(Component, usize)>;

#[derive(Default)]
struct TabModel {
    tabs: RefCell<Vec<Tab>>,
    selected: Cell<Option<usize>>,
    selection_locked: Cell<bool>,
    events_disabled: Cell<bool>,
}

pub(crate) fn init(c: Component) {
    c.set_model(Rc::new(TabModel::default()));
}

fn model(c: Component) -> Rc<TabModel> {
    c.model::<TabModel>().expect("tabbed pane")
}

/// Delegates listen to this property to update their tab components.
pub(crate) const PROP_TAB_COMPONENT: &str = "indexForTabComponent";

impl Component {
    pub fn tabbed_pane() -> Component {
        Component::new(Kind::TabbedPane)
    }
    pub fn tab_placement(self) -> i32 {
        self.prop_int("tabPlacement")
    }
    pub fn set_tab_placement(self, placement: i32) {
        self.set_prop("tabPlacement", placement);
        self.revalidate();
        self.repaint();
    }
    /// [`WRAP_TAB_LAYOUT`] or [`SCROLL_TAB_LAYOUT`]
    pub fn set_tab_layout_policy(self, policy: i32) {
        self.set_prop("tabLayoutPolicy", policy);
        self.revalidate();
        self.repaint();
    }

    pub fn add_tab(self, title: &str, component: Component) {
        self.insert_tab(self.tab_count(), Tab::new(title, component));
    }
    pub fn insert_tab(self, index: usize, tab: Tab) {
        let m = model(self);
        // if component is already used by another tab, then remove that tab
        let mut index = index;
        if let Some(old) = tab.component.and_then(|c| self.index_of_tab(c)) {
            self.remove_tab(old);
            if index > old {
                index -= 1;
            }
        }
        let (component, tab_component) = (tab.component, tab.tab_component);
        let mut tab = tab;
        tab.tab_component = None;
        m.tabs.borrow_mut().insert(index, tab);
        if let Some(c) = component {
            self.add(c);
            c.set_visible(false);
        }
        if tab_component.is_some() {
            self.set_tab_component_at(index, tab_component);
        }
        if m.tabs.borrow().len() == 1 {
            self.set_selected_tab(Some(0));
        } else if let Some(s) = m.selected.get().filter(|s| *s >= index) {
            m.selected.set(Some(s + 1));
        }
        self.revalidate();
        self.repaint();
    }
    /// Removes a tab; its component is not disposed.
    pub fn remove_tab(self, index: usize) {
        let m = model(self);
        self.set_tab_component_at(index, None);
        let t = m.tabs.borrow_mut().remove(index);
        let count = m.tabs.borrow().len();
        let sel = m.selected.get();
        if let Some(c) = t.component {
            let focused = c.is_alive() && c.has_focus_within();
            if c.is_alive() && c.parent() == Some(self) {
                self.remove(c);
                c.set_visible(true);
            }
            if focused {
                self.request_focus();
            }
        }
        match sel {
            Some(s) if s > index => m.selected.set(Some(s - 1)),
            Some(s) if s >= count => {
                m.selected.set(s.checked_sub(1));
                self.selection_changed(None);
            }
            // selected index has not changed, but the associated tab has
            Some(s) if s == index => self.selection_changed(None),
            _ => {}
        }
        self.revalidate();
        self.repaint();
    }
    pub fn remove_all_tabs(self) {
        self.set_selected_tab(None);
        for i in (0..self.tab_count()).rev() {
            self.remove_tab(i);
        }
    }

    pub fn tab_count(self) -> usize {
        model(self).tabs.borrow().len()
    }
    pub fn tab(self, index: usize) -> Option<Tab> {
        model(self).tabs.borrow().get(index).cloned()
    }
    pub(crate) fn with_tab<R>(self, index: usize, f: impl FnOnce(&Tab) -> R) -> Option<R> {
        model(self).tabs.borrow().get(index).map(f)
    }
    pub fn tab_component(self, index: usize) -> Option<Component> {
        self.with_tab(index, |t| t.component).flatten()
    }
    /// Index of the tab that shows a component.
    pub fn index_of_tab(self, component: Component) -> Option<usize> {
        model(self).tabs.borrow().iter().position(|t| t.component == Some(component))
    }
    pub fn index_of_tab_title(self, title: &str) -> Option<usize> {
        model(self).tabs.borrow().iter().position(|t| t.title.as_deref() == Some(title))
    }
    /// Index of the tab that is rendered by a component.
    pub fn index_of_tab_component(self, tab_component: Component) -> Option<usize> {
        model(self).tabs.borrow().iter().position(|t| t.tab_component == Some(tab_component))
    }

    pub fn selected_tab(self) -> Option<usize> {
        model(self).selected.get()
    }
    pub fn set_selected_tab(self, index: Option<usize>) {
        let m = model(self);
        let index = index.filter(|i| *i < m.tabs.borrow().len());
        let old = m.selected.get();
        if old == index || m.selection_locked.get() {
            return;
        }
        m.selected.set(index);
        self.selection_changed(old.and_then(|i| self.tab_component(i)));
    }
    /// While locked, [`set_selected_tab`](Self::set_selected_tab) does nothing.
    pub fn set_tab_selection_locked(self, locked: bool) {
        model(self).selection_locked.set(locked);
    }
    pub fn is_tab_selection_locked(self) -> bool {
        model(self).selection_locked.get()
    }
    /// Whether listeners are invoked if another tab is selected. Default is `true`.
    pub fn set_tab_change_events_enabled(self, enabled: bool) {
        model(self).events_disabled.set(!enabled);
    }
    pub fn is_tab_change_events_enabled(self) -> bool {
        !model(self).events_disabled.get()
    }
    pub fn selected_component(self) -> Option<Component> {
        self.selected_tab().and_then(|i| self.tab_component(i))
    }
    pub fn set_selected_component(self, c: Component) {
        if let Some(i) = self.index_of_tab(c) {
            self.set_selected_tab(Some(i));
        }
    }
    fn selection_changed(self, old: Option<Component>) {
        let new = self.selected_component();
        let move_focus = old.is_some_and(|c| c.is_alive() && c != new.unwrap_or(self) && c.has_focus_within());
        if let Some(c) = new {
            c.set_visible(true);
        }
        for i in 0..self.tab_count() {
            if let Some(c) = self.tab_component(i).filter(|c| Some(*c) != new && c.is_visible()) {
                c.set_visible(false);
            }
        }
        if move_focus {
            if let Some(c) = new {
                focus_component(c);
            }
        }
        self.revalidate();
        self.repaint();
        self.fire_property_change("selectedIndex", &Value::Null, &Value::Int(self.selected_tab().map_or(-1, |i| i as i32)));
        if self.is_tab_change_events_enabled() {
            self.fire(ListenerKind::Change);
        }
    }

    fn update_tab(self, index: usize, f: impl FnOnce(&mut Tab)) {
        if let Some(t) = model(self).tabs.borrow_mut().get_mut(index) {
            f(t);
        }
        self.revalidate();
        self.repaint();
    }
    pub fn tab_title_at(self, index: usize) -> Option<String> {
        self.with_tab(index, |t| t.title.clone()).flatten()
    }
    pub fn set_tab_title_at(self, index: usize, title: Option<&str>) {
        self.update_tab(index, |t| t.title = title.map(str::to_string));
    }
    pub fn set_tab_icon_at(self, index: usize, icon: Option<Rc<dyn Icon>>) {
        self.update_tab(index, |t| t.icon = icon);
    }
    pub fn set_tab_disabled_icon_at(self, index: usize, icon: Option<Rc<dyn Icon>>) {
        self.update_tab(index, |t| t.disabled_icon = icon);
    }
    pub fn set_tab_enabled_at(self, index: usize, enabled: bool) {
        self.update_tab(index, |t| t.enabled = enabled);
    }
    pub fn is_tab_enabled_at(self, index: usize) -> bool {
        self.with_tab(index, |t| t.enabled).unwrap_or(false)
    }
    pub fn set_tab_foreground_at(self, index: usize, color: Option<Color>) {
        self.update_tab(index, |t| t.foreground = color);
    }
    pub fn set_tab_background_at(self, index: usize, color: Option<Color>) {
        self.update_tab(index, |t| t.background = color);
    }
    pub fn set_tab_tooltip_at(self, index: usize, text: Option<&str>) {
        self.update_tab(index, |t| t.tooltip = text.map(str::to_string));
    }
    pub fn set_tab_mnemonic_at(self, index: usize, mnemonic: Option<char>) {
        self.update_tab(index, |t| {
            t.mnemonic = mnemonic.map(|c| c.to_ascii_uppercase());
            t.mnemonic_index = mnemonic
                .and_then(|m| t.title.as_ref()?.chars().position(|c| c.eq_ignore_ascii_case(&m)))
                .map(|i| i as i32)
                .unwrap_or(-1);
        });
    }
    /// Shows another component as content of a tab.
    pub fn set_tab_content_at(self, index: usize, component: Option<Component>) {
        let old = self.tab_component(index);
        if old == component {
            return;
        }
        if let Some(o) = old {
            self.remove(o);
            o.set_visible(true);
        }
        self.update_tab(index, |t| t.component = component);
        if let Some(c) = component {
            self.add(c);
            c.set_visible(self.selected_tab() == Some(index));
        }
    }
    /// Sets the component that renders a tab instead of title and icon.
    pub fn set_tab_component_at(self, index: usize, component: Option<Component>) {
        let old = self.with_tab(index, |t| t.tab_component).flatten();
        if old == component {
            return;
        }
        if let Some(p) = old.and_then(|o| o.parent()) {
            p.remove(old.unwrap());
        }
        self.update_tab(index, |t| t.tab_component = component);
        self.fire_property_change(PROP_TAB_COMPONENT, &Value::Null, &Value::Int(index as i32));
    }

    /// Sets the function that is invoked when a tab close button is clicked.
    pub fn set_tab_close_callback(self, f: impl Fn(Component, usize) + 'static) {
        let f: TabCloseCallback = Rc::new(f);
        self.put_client_property(crate::laf::client_properties::TABBED_PANE_TAB_CLOSE_CALLBACK, Value::Object(Rc::new(f)));
    }

    /// Bounds of a tab relative to the tabbed pane; `None` if there is no such tab.
    pub fn tab_bounds(self, index: usize) -> Option<Rectangle> {
        self.ui().and_then(|ui| ui.tab_bounds(self, index))
    }
    /// Index of the tab at a location relative to the tabbed pane.
    pub fn tab_at(self, x: i32, y: i32) -> Option<usize> {
        self.ui().and_then(|ui| ui.tab_at(self, x, y))
    }
}

/// Moves the focus into a component (`SwingUtilities2.tabbedPaneChangeFocusTo()`).
pub(crate) fn focus_component(c: Component) {
    if c.is_focusable() && c.kind() != Kind::Panel {
        c.request_focus();
    } else if let Some(f) = crate::ui::focus::focus_cycle(c).first() {
        f.request_focus();
    }
}

/// Selects the tab with a matching mnemonic (`alt` + mnemonic) in a tabbed pane or one
/// of its visible descendants.
pub fn process_mnemonic(root: Component, e: &KeyEvent) -> bool {
    let mut ch = e.key.chars();
    let (Some(k), None) = (ch.next(), ch.next()) else { return false };
    process(root, k.to_ascii_uppercase())
}

fn select_tab_with_mnemonic(c: Component, k: char) -> bool {
    let i = model(c).tabs.borrow().iter().position(|t| t.mnemonic == Some(k) && t.enabled);
    if let Some(i) = i {
        c.request_focus();
        c.set_selected_tab(Some(i));
    }
    i.is_some()
}

/// Selects the tab whose mnemonic is the first character (action `setSelectedIndex`).
pub(crate) fn select_mnemonic(c: Component, mnemonic: &str) {
    if let Some(k) = mnemonic.chars().next() {
        select_tab_with_mnemonic(c, k.to_ascii_uppercase());
    }
}

fn process(c: Component, k: char) -> bool {
    if !c.is_visible() {
        return false;
    }
    if c.kind() == Kind::TabbedPane && c.is_enabled() && select_tab_with_mnemonic(c, k) {
        return true;
    }
    c.children().into_iter().any(|ch| process(ch, k))
}
