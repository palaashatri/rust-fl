//! Root panes with title bar painted by the look and feel (port of `FlatRootPaneUI`).

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use super::title_pane::{self, FlatTitlePane};
use super::window_resizer::FlatWindowResizer;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::laf::client_properties as cp;
use crate::swing::window::{self, add_to_layer, layer};
use crate::swing::{button, menu};
use crate::ui::component::Component;
use crate::ui::flat_border::FlatWindowTitleBorder;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::{install_colors_and_font, with_ui, ComponentUI, LayoutManager};
use crate::util::geom::Dimension;
use crate::util::system_info;

/// Layer for title pane under frame content layer to allow placing menu bar over title pane.
const TITLE_PANE_LAYER: i32 = layer::FRAME_CONTENT - 1;
/// Layer for mouse layer under title pane layer.
const TITLE_PANE_MOUSE_LAYER: i32 = layer::FRAME_CONTENT - 2;
/// For full window content, place title pane over frame content (which is always
/// opaque) to be able to paint the buttons.
const TITLE_PANE_FULL_WINDOW_CONTENT_LAYER: i32 = layer::FRAME_CONTENT + 1;

/// Whether the content of the window covers the title bar.
pub fn is_full_window_content(root_pane: Component) -> bool {
    root_pane.client_property_bool(cp::FULL_WINDOW_CONTENT, false)
}

/// The title pane of a root pane.
pub fn title_pane(root_pane: Component) -> Option<Rc<FlatTitlePane>> {
    with_ui::<FlatRootPaneUI, _>(root_pane, |ui| ui.title_pane.borrow().clone()).flatten()
}

/// Invoked after the menu bar was replaced.
pub(crate) fn menu_bar_changed(root_pane: Component) {
    if let Some(t) = title_pane(root_pane) {
        t.menu_bar_changed();
    }
}

/// Delegate for root panes.
#[derive(Default)]
pub struct FlatRootPaneUI {
    title_pane: RefCell<Option<Rc<FlatTitlePane>>>,
    window_resizer: RefCell<Option<Rc<FlatWindowResizer>>>,
    old_layout: RefCell<Option<Rc<dyn LayoutManager>>>,
}

impl FlatRootPaneUI {
    pub fn new() -> FlatRootPaneUI {
        FlatRootPaneUI::default()
    }

    fn install_border(&self, c: Component) {
        if let Some(border_color) = ui_manager::get_color("TitlePane.borderColor") {
            if c.border_prop().is_replaceable() {
                c.set_border_ex(Some(Rc::new(FlatWindowTitleBorder { border_color })), true);
            }
        }
    }

    fn install_client_decorations(&self, c: Component) {
        // install border
        if c.border_prop().is_replaceable() {
            c.set_border_ex(ui_manager::get_border("RootPane.border"), true);
        }
        // install title pane
        self.set_title_pane(c, Some(FlatTitlePane::new(c)));
        // install layout
        *self.old_layout.borrow_mut() = c.layout();
        c.set_layout(Some(Rc::new(FlatRootLayout)));
        // install window resizer
        *self.window_resizer.borrow_mut() = Some(FlatWindowResizer::for_window(c));
    }
    fn uninstall_client_decorations(&self, c: Component) {
        if c.border_prop().is_replaceable() {
            c.set_border_ex(None, true);
        }
        self.set_title_pane(c, None);
        if let Some(r) = self.window_resizer.take() {
            r.uninstall();
        }
        if let Some(l) = self.old_layout.take() {
            c.set_layout(Some(l));
        }
        if !window::has_window_decorations(c) {
            c.revalidate();
            c.repaint();
        }
    }

    fn set_title_pane(&self, c: Component, new: Option<Rc<FlatTitlePane>>) {
        if let Some(old) = self.title_pane.take() {
            old.dispose();
        }
        // set before adding to the root pane, because properties may be changed when adding
        *self.title_pane.borrow_mut() = new.clone();
        if let Some(t) = new {
            let lp = window::layered_pane(c);
            add_to_layer(lp, t.component, Self::title_pane_layer(c));
            add_to_layer(lp, t.mouse_layer, TITLE_PANE_MOUSE_LAYER);
        }
    }
    /// On macOS, the background of root panes would hide the translucent background of windows.
    fn mac_clear_background_for_translucent_window(c: Component) {
        if !system_info::is_macos() {
            return;
        }
        let translucent = c.parent().and_then(|w| w.background()).is_some_and(|b| b.alpha() < 255);
        if translucent && c.background_prop().ui_resource {
            c.set_background(None);
        }
    }

    fn mac_install_window_background_listener(c: Component) {
        const INSTALLED: &str = "FlatLaf.internal.windowBackgroundListener";
        let Some(w) = c.parent().filter(|w| system_info::is_macos() && w.kind().is_window() && !w.client_property_bool(INSTALLED, false)) else { return };
        w.put_client_property(INSTALLED, true);
        w.add_property_listener(Rc::new(|w, name, _, _| {
            if name == "background" {
                if let Some(c) = window::root_pane(w).filter(|c| with_ui::<FlatRootPaneUI, _>(*c, |_| ()).is_some()) {
                    Self::mac_clear_background_for_translucent_window(c);
                }
            }
        }));
    }

    fn title_pane_layer(c: Component) -> i32 {
        if is_full_window_content(c) {
            TITLE_PANE_FULL_WINDOW_CONTENT_LAYER
        } else {
            TITLE_PANE_LAYER
        }
    }
    fn resizer(&self) -> Option<Rc<FlatWindowResizer>> {
        self.window_resizer.borrow().clone()
    }
}

impl ComponentUI for FlatRootPaneUI {
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        match action {
            "postPopup" => {
                menu::post_popup();
            }
            "press" => {
                if let Some(b) = button::default_button(c).filter(|b| b.is_enabled()) {
                    b.do_click();
                }
            }
            // button is already released
            "release" => {}
            _ => return false,
        }
        true
    }
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "RootPane.");
        // Update background color of JFrame or JDialog parent to avoid bad border
        // on HiDPI screens when switching from light to dark Laf.
        if let Some(w) = c.parent().filter(|w| w.background_prop().is_replaceable()) {
            w.set_background_ex(ui_manager::get_color("control"), true);
        }
        Self::mac_clear_background_for_translucent_window(c);
        Self::mac_install_window_background_listener(c);
        if window::has_window_decorations(c) {
            self.install_client_decorations(c);
        } else {
            self.install_border(c);
        }
    }
    fn uninstall_ui(&self, c: Component) {
        self.uninstall_client_decorations(c);
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, new: &Value) {
        let title_pane = self.title_pane.borrow().clone();
        if name == "windowDecorationStyle" {
            self.uninstall_client_decorations(c);
            if window::has_window_decorations(c) {
                self.install_client_decorations(c);
            } else {
                self.install_border(c);
            }
            return;
        }
        if name == cp::FULL_WINDOW_CONTENT_BUTTONS_BOUNDS {
            title_pane::revalidate_placeholders(c);
            return;
        }
        if name == "ancestor" {
            Self::mac_clear_background_for_translucent_window(c);
            Self::mac_install_window_background_listener(c);
        }
        let Some(t) = title_pane else { return };
        match name {
            cp::MENU_BAR_EMBEDDED => {
                t.menu_bar_changed();
                c.revalidate();
                c.repaint();
            }
            cp::TITLE_BAR_SHOW_ICON => t.update_icon(),
            cp::TITLE_BAR_SHOW_TITLE | cp::TITLE_BAR_SHOW_ICONIFFY | cp::TITLE_BAR_SHOW_MAXIMIZE | cp::TITLE_BAR_SHOW_CLOSE => {
                t.update_visibility();
                t.component.revalidate();
            }
            cp::TITLE_BAR_BACKGROUND | cp::TITLE_BAR_FOREGROUND => t.title_bar_colors_changed(),
            cp::TITLE_BAR_HEIGHT => t.component.revalidate(),
            cp::FULL_WINDOW_CONTENT => {
                add_to_layer(window::layered_pane(c), t.component, Self::title_pane_layer(c));
                t.update_icon();
                t.update_visibility();
                t.update_full_window_content_buttons_bounds();
                title_pane::revalidate_placeholders(c);
                c.revalidate();
            }
            cp::GLASS_PANE_FULL_HEIGHT => c.revalidate(),
            // FlatTitlePane caches the window style
            "ancestor" if !new.is_null() && t.window_style != title_pane::window_style(c) => self.set_title_pane(c, Some(FlatTitlePane::new(c))),
            cp::WINDOW_STYLE => self.set_title_pane(c, Some(FlatTitlePane::new(c))),
            _ => {}
        }
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Layout of root panes with title pane (`FlatRootPaneUI.FlatRootLayout`).
struct FlatRootLayout;

impl FlatRootLayout {
    fn size(&self, c: Component, f: fn(Component) -> Dimension) -> Dimension {
        let Dimension { mut width, mut height } = f(window::content_pane(c));
        let t = title_pane(c);
        if let Some(t) = t.as_ref().filter(|_| !is_full_window_content(c)) {
            height += f(t.component).height;
        }
        if !t.is_some_and(|t| t.is_menu_bar_embedded()) {
            if let Some(m) = window::menu_bar_in_window(c) {
                let d = f(m);
                width = width.max(d.width);
                height += d.height;
            }
        }
        fuu::add_insets_dim(Dimension::new(width, height), c.insets())
    }
}

impl LayoutManager for FlatRootLayout {
    fn preferred_layout_size(&self, c: Component) -> Dimension {
        self.size(c, Component::preferred_size)
    }
    fn minimum_layout_size(&self, c: Component) -> Dimension {
        self.size(c, Component::minimum_size)
    }
    fn maximum_layout_size(&self, _c: Component) -> Dimension {
        Dimension::new(i32::MAX, i32::MAX)
    }
    fn layout_container(&self, c: Component) {
        let full_screen = window::is_full_screen(c);
        let full_window_content = is_full_window_content(c);
        let r = c.local_bounds().inset(c.insets());
        let (width, height) = (r.width, r.height);
        window::layered_pane(c).set_bounds(r);

        // title pane
        let mut next_y = 0;
        let t = title_pane(c);
        let mut title_width = width;
        let mut buttons_width = 0;
        let ltr = c.is_left_to_right();
        if let Some(t) = &t {
            let pref = t.component.preferred_size();
            let h = if full_screen { 0 } else { pref.height };
            buttons_width = pref.width.min(width);
            if full_window_content && !ui_manager::get_bool(title_pane::KEY_DEBUG_SHOW_RECTANGLES) {
                // place title pane into top-right corner
                title_width = buttons_width;
            }
            t.component.set_bounds_xywh(if ltr { width - title_width } else { 0 }, 0, title_width, h);
            t.mouse_layer.set_bounds_xywh(0, 0, width, h);
            if !full_window_content {
                next_y += h;
            }
        }

        // glass pane
        let offset = if c.client_property_bool(cp::GLASS_PANE_FULL_HEIGHT, false) { 0 } else { next_y };
        window::glass_pane(c).set_bounds_xywh(r.x, r.y + offset, width, height - offset);

        // menu bar
        if let Some(m) = window::menu_bar_in_window(c) {
            match t.as_ref().filter(|t| !full_screen && t.is_menu_bar_embedded()) {
                Some(t) => {
                    t.component.invalidate_tree();
                    t.component.validate();
                    m.set_bounds(t.menu_bar_bounds());
                    // the layout of the title depends on the location of components in the menu bar
                    m.validate();
                    t.component.do_layout();
                }
                None => {
                    let (mut x, mut w) = (0, width);
                    if t.is_some() && full_window_content {
                        // reduce menu bar width if window has fullWindowContent
                        w -= buttons_width;
                        if !ltr {
                            x = buttons_width;
                        }
                    }
                    let h = m.preferred_size().height;
                    m.set_bounds_xywh(x, next_y, w, h);
                    next_y += h;
                }
            }
        }

        // content pane
        window::content_pane(c).set_bounds_xywh(0, next_y, width, (height - next_y).max(0));

        if let Some(Some(r)) = with_ui::<FlatRootPaneUI, _>(c, |ui| ui.resizer()) {
            r.do_layout();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laf::themes::FlatLightLaf;
    use crate::util::color::Color;
    use crate::util::system_info::Platform;

    #[test]
    fn background_of_translucent_window() {
        for platform in [Platform::MacOS, Platform::Linux] {
            system_info::set_test_platform(platform);
            FlatLightLaf::setup();
            let w = window::frame("");
            let c = window::root_pane(w).unwrap();
            assert!(c.background_prop().value.is_some());
            w.set_background(Some(Color::RED));
            assert!(c.background_prop().value.is_some());
            w.set_background(Some(Color::rgba(255, 0, 0, 128)));
            assert_eq!(c.background_prop().value.is_none(), platform == Platform::MacOS);
            // one listener, also after switching the look and feel
            w.update_component_tree_ui();
            assert_eq!(w.with(|d| d.property_listeners.len()), if platform == Platform::MacOS { 1 } else { 0 });
        }
    }
}
