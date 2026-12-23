//! Title bar painted by the look and feel (port of `FlatTitlePane`).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::label::FlatLabelUI;
use super::root_pane::is_full_window_content;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::{FontMetrics, Graphics2D, Image};
use crate::icons::Icon;
use crate::laf::{client_properties as cp, system_properties as sp};
use crate::swing::button::{layout_labeled, LabelLayout};
use crate::swing::layout::{BorderLayout, BoxLayout, CENTER, LINE_END, LINE_START};
use crate::swing::window::{self, decoration};
use crate::ui::border::{Border, EmptyBorder, FlatEmptyBorder};
use crate::ui::component::{Component, Kind, PropertyListener, SizeKind};
use crate::ui::event::{Event, MouseEvent, MouseEventKind};
use crate::ui::flat_ui_utils as fuu;
use crate::ui::{ComponentUI, LayoutManager};
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets, Point, Rectangle};
use crate::util::system_info;
use crate::util::ui_scale::{scale, scale_f};

/// If this UI default is `true`, title panes paint rectangles around components that handle mouse events.
pub(crate) const KEY_DEBUG_SHOW_RECTANGLES: &str = "FlatLaf.debug.titlebar.showRectangles";
/// If this UI default is `true`, placeholders for window buttons are painted.
const KEY_DEBUG_SHOW_PLACEHOLDERS: &str = "FlatLaf.debug.panel.showPlaceholders";

/// Kind of the title pane component.
pub const KIND: Kind = Kind::Custom("FlatTitlePane");

/// Icon of a window (port of `FlatTitlePaneIcon`): uses the best matching image.
#[derive(Debug)]
pub struct FlatTitlePaneIcon {
    images: Vec<Image>,
    size: Dimension,
}

impl FlatTitlePaneIcon {
    pub fn new(mut images: Vec<Image>, size: Dimension) -> FlatTitlePaneIcon {
        images.sort_by_key(|i| i.width());
        FlatTitlePaneIcon { images, size }
    }
}

impl Icon for FlatTitlePaneIcon {
    fn icon_width(&self) -> i32 {
        scale(self.size.width)
    }
    fn icon_height(&self) -> i32 {
        scale(self.size.height)
    }
    fn paint_icon(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let (w, h) = (self.icon_width(), self.icon_height());
        let sf = g.scale_factor();
        let (dw, dh) = ((w as f32 * sf).round() as u32, (h as f32 * sf).round() as u32);
        if let Some(i) = self.images.iter().find(|i| dw <= i.width() && dh <= i.height()).or(self.images.last()) {
            g.draw_image_scaled(i, x as f32, y as f32, w as f32, h as f32);
        }
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The title pane of a root pane.
pub struct FlatTitlePane {
    this: Weak<FlatTitlePane>,
    title_font: Option<Font>,
    active_background: Option<Color>,
    inactive_background: Option<Color>,
    active_foreground: Option<Color>,
    inactive_foreground: Option<Color>,
    embedded_foreground: Option<Color>,
    border_color: Option<Color>,
    show_icon: bool,
    show_icon_in_dialogs: bool,
    no_icon_left_gap: i32,
    icon_size: Dimension,
    icon_margins: Insets,
    title_margins: Insets,
    title_minimum_width: i32,
    button_minimum_width: i32,
    button_maximized_height: i32,
    buttons_margins: Insets,
    buttons_fill_vertically: bool,
    center_title: bool,
    center_title_if_menu_bar_embedded: bool,
    show_icon_beside_title: bool,
    menu_bar_title_gap: i32,
    menu_bar_title_minimum_gap: i32,

    pub window_style: Option<String>,
    root_pane: Component,
    /// The component.
    pub component: Component,
    pub left_panel: Component,
    pub icon_label: Component,
    pub menu_bar_placeholder: Component,
    pub title_label: Component,
    pub button_panel: Component,
    pub iconify_button: Component,
    pub maximize_button: Component,
    pub restore_button: Component,
    pub close_button: Component,
    iconify_maximize_gap: Component,
    maximize_close_gap: Component,
    /// Receives mouse events that are not handled by components in the title pane.
    pub mouse_layer: Component,

    window: Cell<Option<Component>>,
    window_listener: RefCell<Option<PropertyListener>>,
    drag_offset: Cell<Option<Point>>,
}

fn panel(layout: Option<Rc<dyn LayoutManager>>) -> Component {
    let p = Component::new(Kind::Panel);
    p.set_opaque(false);
    p.set_layout(layout);
    p
}

pub(crate) fn window_style(root_pane: Component) -> Option<String> {
    root_pane.client_property_str(cp::WINDOW_STYLE)
}

impl FlatTitlePane {
    pub fn new(root_pane: Component) -> Rc<FlatTitlePane> {
        let style = window_style(root_pane);
        let st = style.as_deref();
        let color = |k: &str| fuu::sub_ui_color(k, st);
        let int = |k: &str, d: i32| fuu::sub_ui_int(k, st, d);
        let bool = |k: &str, d: bool| fuu::sub_ui_bool(k, st, d);
        let insets = |k: &str| fuu::sub_ui_insets(k, st).unwrap_or_default();

        let t = Rc::new_cyclic(|this: &Weak<FlatTitlePane>| {
            let button = |icon: &str, name: &str, action: fn(&FlatTitlePane)| create_button(this, fuu::sub_ui_icon(icon, st), name, action);
            let gap = || {
                let g = panel(None);
                g.set_minimum_size(Some(Dimension::new(0, 0)));
                g.set_preferred_size(Some(Dimension::new(scale(int("TitlePane.buttonsGap", 0)), 0)));
                g.set_visible(false);
                g
            };
            FlatTitlePane {
                this: this.clone(),
                title_font: fuu::sub_ui_font("TitlePane.font", st),
                active_background: color("TitlePane.background"),
                inactive_background: color("TitlePane.inactiveBackground"),
                active_foreground: color("TitlePane.foreground"),
                inactive_foreground: color("TitlePane.inactiveForeground"),
                embedded_foreground: color("TitlePane.embeddedForeground"),
                border_color: ui_manager::get_color("TitlePane.borderColor"),
                show_icon: bool("TitlePane.showIcon", true),
                show_icon_in_dialogs: bool("TitlePane.showIconInDialogs", true),
                no_icon_left_gap: int("TitlePane.noIconLeftGap", 8),
                icon_size: fuu::sub_ui_dimension("TitlePane.iconSize", st).unwrap_or(Dimension::new(16, 16)),
                icon_margins: insets("TitlePane.iconMargins"),
                title_margins: insets("TitlePane.titleMargins"),
                title_minimum_width: int("TitlePane.titleMinimumWidth", 60),
                button_minimum_width: int("TitlePane.buttonMinimumWidth", 30),
                button_maximized_height: int("TitlePane.buttonMaximizedHeight", 0),
                buttons_margins: insets("TitlePane.buttonsMargins"),
                buttons_fill_vertically: bool("TitlePane.buttonsFillVertically", true),
                center_title: bool("TitlePane.centerTitle", false),
                center_title_if_menu_bar_embedded: bool("TitlePane.centerTitleIfMenuBarEmbedded", true),
                show_icon_beside_title: bool("TitlePane.showIconBesideTitle", false),
                menu_bar_title_gap: int("TitlePane.menuBarTitleGap", 40),
                menu_bar_title_minimum_gap: int("TitlePane.menuBarTitleMinimumGap", 12),
                window_style: style.clone(),
                root_pane,
                component: Component::new_raw(KIND),
                left_panel: panel(Some(BoxLayout::horizontal())),
                icon_label: Component::label(""),
                menu_bar_placeholder: Component::new_raw(Kind::Custom("")),
                title_label: Component::label(""),
                button_panel: panel(Some(BoxLayout::horizontal())),
                iconify_button: button("TitlePane.iconifyIcon", "Iconify", FlatTitlePane::iconify),
                maximize_button: button("TitlePane.maximizeIcon", "Maximize", FlatTitlePane::maximize),
                restore_button: button("TitlePane.restoreIcon", "Restore", FlatTitlePane::restore),
                close_button: button("TitlePane.closeIcon", "Close", FlatTitlePane::close),
                iconify_maximize_gap: gap(),
                maximize_close_gap: gap(),
                mouse_layer: panel(None),
                window: Cell::new(None),
                window_listener: RefCell::new(None),
                drag_offset: Cell::new(None),
            }
        });
        t.init();
        t
    }

    /// Invokes the function if the title pane still exists.
    fn weak<R>(this: &Weak<FlatTitlePane>, default: R, f: impl FnOnce(&FlatTitlePane) -> R) -> R {
        match this.upgrade().filter(|t| t.component.is_alive()) {
            Some(t) => f(&t),
            None => default,
        }
    }

    fn init(&self) {
        let c = self.component;
        c.with_mut(|d| d.opaque = false);
        let this = &self.this;
        let w = this.clone();
        c.set_ui_factory(move |_| Rc::new(TitlePaneUI(w.clone())));
        c.set_border(Some(Rc::new(FlatTitlePaneBorder(this.clone()))));

        // left panel
        self.icon_label.set_border(Some(Rc::new(FlatEmptyBorder::new(self.icon_margins))));
        self.title_label.set_border(Some(Rc::new(FlatEmptyBorder::new(self.title_margins))));
        let w = this.clone();
        self.title_label.set_ui_factory(move |_| {
            let mut ui = FlatLabelUI::new();
            ui.custom_font = w.upgrade().and_then(|t| t.title_font.clone());
            let w = w.clone();
            ui.custom_layout = Some(Box::new(move |c, icon, view| FlatTitlePane::weak(&w, LabelLayout::default(), |t| t.layout_title(c, icon, view))));
            Rc::new(ui)
        });
        self.left_panel.add(self.icon_label);
        let w = this.clone();
        self.menu_bar_placeholder.set_size_filter(move |_, k, d| match k {
            SizeKind::Preferred => FlatTitlePane::weak(&w, d, |t| t.visible_embedded_menu_bar().map(|m| m.preferred_size()).unwrap_or_default()),
            _ => d,
        });
        self.left_panel.add(self.menu_bar_placeholder);

        // buttons
        let w = this.clone();
        self.button_panel.set_size_filter(move |_, k, d| if k == SizeKind::Preferred { FlatTitlePane::weak(&w, d, |t| t.button_panel_size(d)) } else { d });
        self.button_panel.set_border(Some(Rc::new(FlatEmptyBorder::new(self.buttons_margins))));
        for b in [self.iconify_button, self.maximize_button, self.restore_button] {
            b.set_visible(false);
        }
        if self.root_pane.prop_int("windowDecorationStyle") == decoration::FRAME {
            for x in [self.iconify_button, self.iconify_maximize_gap, self.maximize_button, self.restore_button, self.maximize_close_gap] {
                self.button_panel.add(x);
            }
        }
        self.button_panel.add(self.close_button);

        c.set_layout(Some(Rc::new(TitlePaneLayout { base: BorderLayout::new(0, 0), title_pane: this.clone() })));
        c.add_to(self.left_panel, LINE_START);
        c.add_to(self.title_label, CENTER);
        c.add_to(self.button_panel, LINE_END);

        self.active_changed(true);

        let w = this.clone();
        crate::ui::add_event_handler(
            self.mouse_layer,
            Rc::new(move |_, e| {
                if let Event::Mouse(e) = e {
                    FlatTitlePane::weak(&w, (), |t| t.mouse_event(e));
                }
                false
            }),
        );
        for x in [c, self.mouse_layer] {
            x.set_left_to_right_tree(self.root_pane.is_left_to_right());
        }
    }

    /// Destroys the components.
    pub(crate) fn dispose(&self) {
        self.uninstall_window_listeners();
        // buttons are not added to the button panel for dialogs
        let mut all = vec![self.component, self.mouse_layer];
        all.extend([self.iconify_button, self.maximize_button, self.restore_button, self.iconify_maximize_gap, self.maximize_close_gap]);
        for c in all {
            c.dispose();
        }
    }

    fn button_panel_size(&self, size: Dimension) -> Dimension {
        let title_bar_height = self.root_pane.client_property_int(cp::TITLE_BAR_HEIGHT, -1);
        if title_bar_height >= 0 {
            return Dimension::new(size.width, scale(title_bar_height));
        }
        if self.button_maximized_height > 0 && self.is_window_maximized() && self.visible_embedded_menu_bar().is_none() {
            // make title pane height smaller when frame is maximized
            return Dimension::new(size.width, size.height.min(scale(self.button_maximized_height + self.buttons_margins.height())));
        }
        size
    }

    //---- state ----

    /// Updates the colors after the window was activated or deactivated.
    pub(crate) fn active_changed(&self, active: bool) {
        let bg = self.root_pane.client_property_color(cp::TITLE_BAR_BACKGROUND);
        let fg = self.root_pane.client_property_color(cp::TITLE_BAR_FOREGROUND);
        let background = bg.or(if active { self.active_background } else { self.inactive_background });
        let foreground = fg.or(if active { self.active_foreground } else { self.inactive_foreground });
        let title_foreground = if fg.is_none() && active && self.visible_embedded_menu_bar().is_some() { self.embedded_foreground } else { foreground };
        self.component.set_background(background);
        self.title_label.set_foreground(title_foreground);
        for b in [self.iconify_button, self.maximize_button, self.restore_button, self.close_button] {
            b.set_foreground(foreground);
            // this is necessary for hover/pressed background color derivation
            b.set_background(background);
        }
    }
    fn is_window_active(&self) -> bool {
        self.window.get().is_none_or(fuu::is_in_active_window)
    }

    fn frame_state_changed(&self) {
        if self.window.get().is_some() && window::has_window_decorations(self.root_pane) {
            self.update_visibility();
            self.component.revalidate();
        }
    }

    pub(crate) fn update_visibility(&self) {
        let fwc = is_full_window_content(self.root_pane);
        let show = |k: &str| self.root_pane.client_property_bool(k, true);
        self.left_panel.set_visible(!fwc);
        self.title_label.set_visible(show(cp::TITLE_BAR_SHOW_TITLE) && !fwc);
        self.close_button.set_visible(show(cp::TITLE_BAR_SHOW_CLOSE));
        let frame = self.window.get().filter(|w| w.kind() == Kind::Frame);
        let maximizable = frame.is_some_and(|w| w.prop_bool("resizable")) && show(cp::TITLE_BAR_SHOW_MAXIMIZE);
        let maximized = self.is_window_maximized();
        self.iconify_button.set_visible(frame.is_some() && show(cp::TITLE_BAR_SHOW_ICONIFFY));
        self.maximize_button.set_visible(maximizable && !maximized);
        self.restore_button.set_visible(maximizable && maximized);
        // gaps between the buttons
        let close = self.close_button.is_visible();
        self.iconify_maximize_gap.set_visible(self.iconify_button.is_visible() && (maximizable || close));
        self.maximize_close_gap.set_visible(close && maximizable);
    }

    pub(crate) fn update_icon(&self) {
        let Some(w) = self.window.get() else { return };
        let default_show = self.show_icon && (self.show_icon_in_dialogs || w.kind() != Kind::Dialog);
        let mut images = Vec::new();
        if self.root_pane.client_property_bool(cp::TITLE_BAR_SHOW_ICON, default_show) && !is_full_window_content(self.root_pane) {
            let mut x = Some(w);
            while let Some(y) = x.filter(|_| images.is_empty()) {
                images = window::icon_images(y);
                x = window::owner(y);
            }
        }
        let icon = (!images.is_empty()).then(|| Value::Icon(Rc::new(FlatTitlePaneIcon::new(images, self.icon_size))));
        let beside = self.show_icon_beside_title;
        let show_in_label = icon.is_some() && !beside;
        self.icon_label.set_prop("icon", icon.clone().filter(|_| !beside).unwrap_or(Value::Null));
        self.title_label.set_prop("icon", icon.filter(|_| beside).unwrap_or(Value::Null));
        self.icon_label.set_visible(show_in_label);
        let gap: Rc<dyn Border> = Rc::new(FlatEmptyBorder::new_tlbr(0, self.no_icon_left_gap, 0, 0));
        self.left_panel.set_border((!show_in_label).then_some(gap));
        self.component.revalidate();
    }

    /// Provides the bounds of the buttons for placeholders in full window content mode.
    pub(crate) fn update_full_window_content_buttons_bounds(&self) {
        let v = if is_full_window_content(self.root_pane) {
            let l = self.button_panel.convert_point(Point::new(0, 0), self.root_pane);
            let s = self.button_panel.size();
            let r = Rectangle::new(l.x, l.y, s.width, s.height);
            if self.root_pane.client_property(cp::FULL_WINDOW_CONTENT_BUTTONS_BOUNDS).as_object::<Rectangle>() == Some(&r) {
                return;
            }
            Value::Object(Rc::new(r))
        } else {
            Value::Null
        };
        self.root_pane.put_client_property(cp::FULL_WINDOW_CONTENT_BUTTONS_BOUNDS, v);
    }

    fn debug_paint(&self, g: &mut Graphics2D) {
        g.set_color(Color::RED);
        self.debug_paint_component_with_mouse_listener(g, window::layered_pane(self.root_pane), 0, 0);

        // areas that are relevant for the window system
        if system_info::is_windows() {
            let maximize = if self.maximize_button.is_visible() { self.maximize_button } else { self.restore_button };
            for (c, color) in [(self.icon_label, Color::BLUE), (self.iconify_button, Color::BLUE), (maximize, Color::MAGENTA), (self.close_button, Color::CYAN)] {
                if c.is_showing() && c.width() > 0 {
                    let l = c.convert_point(Point::new(0, 0), self.component);
                    g.set_color(color);
                    g.draw_rect(l.x, l.y, c.width() - 1, c.height() - 1);
                }
            }
        }
    }
    fn debug_paint_component_with_mouse_listener(&self, g: &mut Graphics2D, c: Component, x: i32, y: i32) {
        if !c.is_visible() || [self.mouse_layer, self.iconify_button, self.maximize_button, self.restore_button, self.close_button].contains(&c) {
            return;
        }
        if crate::ui::is_mouse_interested(c) {
            g.draw_rect(x, y, c.width(), c.height());
            return;
        }
        let l = c.convert_point(Point::new(0, 0), self.component);
        if Rectangle::new(l.x, l.y, c.width(), c.height()).intersects(&self.component.local_bounds()) {
            for ch in c.children() {
                self.debug_paint_component_with_mouse_listener(g, ch, x + ch.x(), y + ch.y());
            }
        }
    }

    /// Invoked if the title pane was added to or removed from a window.
    fn window_changed(&self) {
        self.uninstall_window_listeners();
        let w = self.component.window();
        self.window.set(w);
        let Some(w) = w else { return };
        self.frame_state_changed();
        self.active_changed(self.is_window_active());
        self.update_icon();
        self.update_title();
        let this = self.this.clone();
        let l: PropertyListener = Rc::new(move |_, name, _, new| {
            FlatTitlePane::weak(&this, (), |t| match name {
                "title" => t.update_title(),
                "resizable" | "maximized" | "iconified" | "visible" => t.frame_state_changed(),
                "iconImage" => t.update_icon(),
                "active" => {
                    t.active_changed(new.as_bool() == Some(true));
                    t.root_pane.repaint();
                }
                _ => {}
            })
        });
        w.add_property_listener(l.clone());
        *self.window_listener.borrow_mut() = Some(l);
    }
    fn uninstall_window_listeners(&self) {
        if let (Some(w), Some(l)) = (self.window.take().filter(|w| w.is_alive()), self.window_listener.take()) {
            w.remove_property_listener(&l);
        }
    }
    fn update_title(&self) {
        let title = self.window.get().and_then(|w| w.prop_str("title")).unwrap_or_default();
        self.title_label.set_prop("text", title.as_str());
    }

    //---- menu bar ----

    pub fn is_menu_bar_embedded(&self) -> bool {
        // not storing the value of "TitlePane.menuBarEmbedded" in a field to allow changing at runtime
        !is_full_window_content(self.root_pane) && fuu::get_boolean(self.root_pane, sp::MENUBAR_EMBEDDED, cp::MENU_BAR_EMBEDDED, "TitlePane.menuBarEmbedded", false)
    }
    fn visible_menu_bar(&self) -> Option<Component> {
        window::menu_bar(self.root_pane).filter(|m| m.is_visible())
    }
    fn visible_embedded_menu_bar(&self) -> Option<Component> {
        self.visible_menu_bar().filter(|_| self.is_menu_bar_embedded())
    }
    /// Minimum width of the title (used for the horizontal glue in embedded menu bars).
    pub fn min_title_width(&self) -> i32 {
        scale(self.title_minimum_width)
    }
    /// Horizontal glue in the embedded menu bar; the title is painted in its bounds.
    fn horizontal_glue(&self, menu_bar: Option<Component>) -> Option<Component> {
        menu_bar?.children().into_iter().rev().find(|c| window::is_horizontal_glue(*c))
    }
    /// Bounds of the embedded menu bar in the layered pane.
    pub(crate) fn menu_bar_bounds(&self) -> Rectangle {
        let i = self.root_pane.insets();
        let l = self.menu_bar_placeholder.convert_point(Point::new(-i.left, -i.top), self.root_pane);
        let s = self.menu_bar_placeholder.size();
        let mut b = Rectangle::new(l.x, l.y, s.width, s.height);
        // add menu bar bottom border insets to bounds so that menu bar overlaps
        // the title pane border (menu bar border is painted over title pane border)
        b.height += self.component.insets().bottom;
        // if menu bar has a horizontal glue, then use the available space
        if self.horizontal_glue(window::menu_bar(self.root_pane)).is_some() {
            let ltr = self.component.is_left_to_right();
            let w = if ltr { self.button_panel.x() - self.left_panel.bounds().right() } else { self.left_panel.x() - self.button_panel.bounds().right() };
            b.width += w.max(0);
            if !ltr {
                b.x -= w.max(0);
            }
        }
        b
    }
    pub(crate) fn menu_bar_changed(&self) {
        self.menu_bar_placeholder.invalidate();
        // necessary for the case that an embedded menu bar is made invisible
        // and a border color is specified
        self.component.repaint();
        // update title foreground color
        self.active_changed(self.is_window_active());
    }
    pub(crate) fn title_bar_colors_changed(&self) {
        self.active_changed(self.is_window_active());
        self.component.repaint();
    }
    fn menu_bar_border(&self) -> Option<Rc<dyn Border>> {
        self.visible_embedded_menu_bar()?.border()
    }

    /// Background color of the title pane.
    pub fn background(&self) -> Option<Color> {
        // not storing the value of "TitlePane.unifiedBackground" in a field to allow changing at runtime
        if ui_manager::get_bool("TitlePane.unifiedBackground") && self.root_pane.client_property_color(cp::TITLE_BAR_BACKGROUND).is_none() {
            fuu::parent_background(self.component)
        } else {
            self.component.background()
        }
    }

    //---- title ----

    fn layout_title(&self, c: Component, icon: Option<&Rc<dyn Icon>>, mut view: Rectangle) -> LabelLayout {
        let menu_bar = self.visible_embedded_menu_bar();
        let leading_menus = menu_bar.is_some_and(|m| self.has_leading_menus(m));
        let ltr = self.component.is_left_to_right();
        if let Some(m) = menu_bar {
            let gap = scale(self.menu_bar_title_minimum_gap);
            // gap between embedded menu bar and title
            if leading_menus {
                if ltr {
                    view.x += gap;
                }
                view.width -= gap;
            }
            // gap between title and right aligned components in menu bar
            let glue = self.horizontal_glue(menu_bar);
            if glue.is_some() && m.children().last().copied() != glue {
                if !ltr {
                    view.x += gap;
                }
                view.width -= gap;
            }
        }

        // compute icon width and gap (if icon is shown beside the title)
        let (mut icon_text_gap, mut icon_width_and_gap) = (0, 0);
        if let Some(i) = icon {
            let ii = self.icon_label.insets();
            icon_text_gap = if ltr { ii.right } else { ii.left };
            icon_width_and_gap = i.icon_width() + icon_text_gap;
        }

        // layout title and icon (if shown besides title)
        let fm: FontMetrics = c.font_metrics();
        let mut l = layout_labeled(c, &fm, icon, icon_text_gap, view);

        // compute title text location
        if l.text != c.text() {
            // if text is clipped, align to left (or right)
            l.text_rect.x = if ltr { view.x + icon_width_and_gap } else { view.x + view.width - icon_width_and_gap - l.text_rect.width };
        } else {
            let leading_gap = if leading_menus { scale(self.menu_bar_title_gap - self.menu_bar_title_minimum_gap) } else { 0 };
            let tw = l.text_rect.width;
            let center = if leading_menus { self.center_title_if_menu_bar_embedded } else { self.center_title };
            l.text_rect.x = if center {
                // if there is enough space, center in window; otherwise center in free space
                let x = c.parent().map_or(-1, |p| (p.width() - tw - icon_width_and_gap) / 2 + icon_width_and_gap - c.x());
                if x >= view.x + leading_gap && x + tw <= view.x + view.width - leading_gap {
                    x
                } else {
                    view.x + (view.width - tw - icon_width_and_gap) / 2 + icon_width_and_gap
                }
            } else if ltr {
                // leading aligned with leading gap, which is reduced if space is rare
                (view.x + leading_gap + icon_width_and_gap).min(view.x + view.width - tw)
            } else {
                (view.x + view.width - leading_gap - icon_width_and_gap - tw).max(view.x)
            };
        }

        // compute icon location (relative to title text location)
        if icon.is_some() {
            l.icon_rect.x = if ltr { l.text_rect.x - icon_width_and_gap } else { l.text_rect.right() + icon_text_gap };
        }
        l
    }
    fn has_leading_menus(&self, menu_bar: Component) -> bool {
        // check whether menu bar is empty
        if menu_bar.child_count() == 0 || menu_bar.width() == 0 {
            return false;
        }
        // check whether menu bar has a leading glue component
        // (no menus/components at left side)
        self.horizontal_glue(Some(menu_bar)).is_none_or(|g| {
            let b = g.bounds();
            if self.component.is_left_to_right() {
                b.x != 0
            } else {
                b.right() != menu_bar.width()
            }
        })
    }

    //---- actions ----

    fn frame(&self) -> Option<Component> {
        self.window.get().filter(|w| w.kind() == Kind::Frame)
    }
    fn is_window_maximized(&self) -> bool {
        self.frame().is_some_and(|w| w.prop_bool("maximized"))
    }
    pub fn iconify(&self) {
        if let Some(w) = self.frame() {
            window::set_iconified(w, true);
        }
    }
    pub fn maximize(&self) {
        if let Some(w) = self.frame() {
            window::set_maximized(w, true);
        }
    }
    pub fn restore(&self) {
        if let Some(w) = self.frame() {
            window::set_maximized(w, false);
        }
    }
    pub fn close(&self) {
        if let Some(w) = self.window.get() {
            window::request_close(w);
        }
    }
    fn maximize_or_restore(&self) {
        if self.frame().is_some_and(|w| w.prop_bool("resizable")) {
            if self.is_window_maximized() {
                self.restore();
            } else {
                self.maximize();
            }
        }
    }

    fn mouse_event(&self, e: &MouseEvent) {
        let Some(w) = self.window.get() else { return };
        match e.kind {
            // show window menu on right click (on Windows when releasing the button)
            MouseEventKind::Pressed | MouseEventKind::Released if e.popup_trigger => {
                if let Some(h) = window::host() {
                    h.show_window_menu(w, Point::new(e.window_x, e.window_y));
                }
            }
            MouseEventKind::Pressed if e.is_left() => self.drag_offset.set(Some(Point::new(e.window_x, e.window_y))),
            MouseEventKind::Released => self.drag_offset.set(None),
            MouseEventKind::Clicked if e.is_left() && e.click_count == 2 => {
                if self.component.component_at(e.x, e.y) == Some(self.icon_label) {
                    // double-click on icon closes window
                    self.close();
                } else {
                    // maximize/restore on double-click
                    self.maximize_or_restore();
                }
            }
            MouseEventKind::Dragged if e.is_left() => self.drag(w, e),
            _ => {}
        }
    }

    fn drag(&self, w: Component, e: &MouseEvent) {
        let Some(mut offset) = self.drag_offset.get() else { return };
        if window::host().is_some_and(|h| h.begin_move(w)) {
            // window is now moved by the window system
            self.drag_offset.set(None);
            return;
        }
        let l = w.location();
        let on_screen = Point::new(l.x + e.window_x, l.y + e.window_y);
        // restore window if it is maximized
        if self.is_window_maximized() {
            let maximized_width = w.width();
            window::set_maximized(w, false);
            let restored_width = w.width();
            // adjust drag offset: at the left and right areas of the title bar the distance
            // to the window edge stays the same, otherwise the window is centered at the mouse
            let center = restored_width / 2;
            if offset.x > center {
                offset.x = if offset.x > maximized_width - center { restored_width - (maximized_width - offset.x) } else { center };
            }
            self.drag_offset.set(Some(offset));
        }
        w.set_location(on_screen.x - offset.x, on_screen.y - offset.y);
    }
}

fn create_button(this: &Weak<FlatTitlePane>, icon: Option<Rc<dyn Icon>>, name: &str, action: fn(&FlatTitlePane)) -> Component {
    let b = Component::button("");
    if let Some(i) = icon {
        b.set_prop("icon", Value::Icon(i));
    }
    b.set_focusable(false);
    b.set_prop("contentAreaFilled", false);
    b.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
    b.put_client_property("AccessibleName", Value::str(name));
    let w = this.clone();
    b.set_size_filter(move |c, k, d| {
        FlatTitlePane::weak(&w, d, |t| match k {
            // allow the button to shrink if space is rare
            SizeKind::Minimum => Dimension::new(scale(t.button_minimum_width).min(c.unfiltered_preferred_size().width), d.height),
            // allow the button to fill whole button area height
            SizeKind::Maximum if t.buttons_fill_vertically => Dimension::new(d.width, i16::MAX as i32),
            _ => d,
        })
    });
    let w = this.clone();
    b.on_action(move |_| FlatTitlePane::weak(&w, (), action));
    b
}

struct TitlePaneUI(Weak<FlatTitlePane>);

impl ComponentUI for TitlePaneUI {
    fn update(&self, g: &mut Graphics2D, c: Component) {
        FlatTitlePane::weak(&self.0, (), |t| {
            if let Some(bg) = t.background().filter(|_| !is_full_window_content(t.root_pane)) {
                g.set_color(bg);
                g.fill_rect(0, 0, c.width(), c.height());
            }
        });
    }
    fn paint_overlay(&self, g: &mut Graphics2D, _c: Component) {
        if ui_manager::get_bool(KEY_DEBUG_SHOW_RECTANGLES) {
            FlatTitlePane::weak(&self.0, (), |t| t.debug_paint(g));
        }
    }
    fn property_change(&self, _c: Component, name: &str, _old: &Value, _new: &Value) {
        if name == "ancestor" {
            FlatTitlePane::weak(&self.0, (), |t| t.window_changed());
        }
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Background color of a title pane component.
pub(crate) fn background(title_pane: Component) -> Option<Color> {
    crate::ui::with_ui::<TitlePaneUI, _>(title_pane, |ui| ui.0.upgrade().and_then(|t| t.background())).flatten()
}

//---- layout ----

struct TitlePaneLayout {
    base: Rc<BorderLayout>,
    title_pane: Weak<FlatTitlePane>,
}

impl LayoutManager for TitlePaneLayout {
    fn add_layout_component(&self, p: Component, c: Component, constraints: Option<&Value>) {
        self.base.add_layout_component(p, c, constraints);
    }
    fn remove_layout_component(&self, p: Component, c: Component) {
        self.base.remove_layout_component(p, c);
    }
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.base.preferred_layout_size(p)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.base.minimum_layout_size(p)
    }
    fn layout_container(&self, p: Component) {
        let Some(t) = self.title_pane.upgrade() else { return };
        if is_full_window_content(t.root_pane) {
            self.base.layout_container(p);
            t.button_panel.do_layout();
            t.update_full_window_content_buttons_bounds();
            return;
        }
        // compute available bounds
        let r = p.local_bounds().inset(p.insets());

        // compute widths
        let mut left_width = t.left_panel.preferred_size().width;
        let mut buttons_width = t.button_panel.preferred_size().width;
        let mut title_width = r.width - left_width - buttons_width;
        let mut min_title_width = scale(t.title_minimum_width);

        // increase minimum width if icon is shown besides the title
        if let Some(icon) = t.title_label.icon() {
            let ii = t.icon_label.insets();
            min_title_width += icon.icon_width() + if t.title_label.is_left_to_right() { ii.right } else { ii.left };
        }

        // if title width is too small, reduce width of buttons
        if title_width < min_title_width {
            buttons_width = (buttons_width - (min_title_width - title_width)).max(t.button_panel.minimum_size().width);
            title_width = r.width - left_width - buttons_width;
        }
        // if title width is still too small, reduce width of left panel (icon and embedded menu bar)
        if title_width < min_title_width {
            let min_left = if t.icon_label.is_visible() { t.icon_label.preferred_size().width - t.icon_label.insets().right } else { scale(t.no_icon_left_gap) };
            left_width = (left_width - (min_title_width - title_width)).max(min_left);
            title_width = r.width - left_width - buttons_width;
        }

        if p.is_left_to_right() {
            t.left_panel.set_bounds_xywh(r.x, r.y, left_width, r.height);
            t.title_label.set_bounds_xywh(r.x + left_width, r.y, title_width, r.height);
            t.button_panel.set_bounds_xywh(r.x + left_width + title_width, r.y, buttons_width, r.height);
        } else {
            t.button_panel.set_bounds_xywh(r.x, r.y, buttons_width, r.height);
            t.title_label.set_bounds_xywh(r.x + buttons_width, r.y, title_width, r.height);
            t.left_panel.set_bounds_xywh(r.x + buttons_width + title_width, r.y, left_width, r.height);
        }

        // If menu bar is embedded and contains a horizontal glue component,
        // then move the title label to the same location as the glue component
        // and give it the same width.
        if let Some(glue) = t.horizontal_glue(t.visible_embedded_menu_bar()) {
            let l = glue.convert_point(Point::new(0, 0), t.title_label);
            let b = t.title_label.bounds();
            t.title_label.set_bounds_xywh(b.x + l.x, b.y, glue.width(), b.height);
        }
    }
}

//---- border ----

/// Border below the title pane (`FlatTitlePane.FlatTitlePaneBorder`).
struct FlatTitlePaneBorder(Weak<FlatTitlePane>);

impl std::fmt::Debug for FlatTitlePaneBorder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FlatTitlePaneBorder")
    }
}

impl Border for FlatTitlePaneBorder {
    fn border_insets(&self, c: Component) -> Insets {
        FlatTitlePane::weak(&self.0, Insets::default(), |t| {
            let bottom = match t.menu_bar_border() {
                // if menu bar is embedded, add bottom insets of menu bar border
                Some(b) => b.border_insets(c).bottom,
                None if t.border_color.is_some() && t.visible_menu_bar().is_none() => scale(1),
                None => 0,
            };
            Insets::new(0, 0, bottom, 0)
        })
    }
    fn paint_border(&self, _c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        FlatTitlePane::weak(&self.0, (), |t| {
            // paint bottom border
            if let Some(b) = t.menu_bar_border() {
                // if menu bar is embedded, paint menu bar border
                if let Some(m) = t.visible_menu_bar() {
                    b.paint_border(m, g, x, y, width, height);
                }
            } else if let Some(col) = t.border_color.filter(|_| t.visible_menu_bar().is_none()) {
                let lh = scale_f(1.0);
                fuu::paint_filled_rectangle(g, col, x as f32, (y + height) as f32 - lh, width as f32, lh);
            }
        });
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

//---- full window content (port of `FullWindowContentSupport`) ----

/// Preferred size of a panel that is a placeholder for the window buttons.
pub(crate) fn placeholder_size(c: Component) -> Option<Dimension> {
    let options = c.client_property_str(cp::FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER)?;
    let none = Some(Dimension::default());
    if !options.starts_with(if system_info::is_macos() { "mac" } else { "win" }) {
        return none;
    }
    let bounds = window::root_pane(c).and_then(|rp| rp.client_property(cp::FULL_WINDOW_CONTENT_BUTTONS_BOUNDS).as_object::<Rectangle>().copied());
    let Some(bounds) = bounds else { return none };
    let ltr = c.is_left_to_right();
    if (options.contains("leftToRight") && !ltr) || (options.contains("rightToLeft") && ltr) {
        return none;
    }
    let (mut w, mut h) = (bounds.width, bounds.height);
    if w == 0 && options.contains("zeroInFullScreen") {
        h = 0;
    }
    if options.contains("horizontal") {
        h = 0;
    }
    if options.contains("vertical") {
        w = 0;
    }
    Some(Dimension::new(w, h))
}

/// Paints figures that show the location and size of a placeholder.
pub(crate) fn debug_paint_placeholder(g: &mut Graphics2D, c: Component) {
    if c.client_property(cp::FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER).is_null() || !ui_manager::get_bool(KEY_DEBUG_SHOW_PLACEHOLDERS) {
        return;
    }
    let (width, height) = (c.width(), c.height());
    if width <= 0 || height <= 0 {
        return;
    }
    let mut paint = |color: Color, r: Rectangle| {
        g.set_color(color);
        g.draw_rect(r.x, r.y, r.width - 1, r.height - 1);
        // diagonal cross
        let (x2, y2) = (r.x + r.width - 1, r.y + r.height - 1);
        g.draw_line(r.x, r.y, x2, y2);
        g.draw_line(r.x, y2, x2, r.y);
    };
    paint(Color::RED, c.local_bounds());

    // magenta figure if buttons bounds are not equal to placeholder bounds
    if let Some(rp) = window::root_pane(c) {
        if let Some(b) = rp.client_property(cp::FULL_WINDOW_CONTENT_BUTTONS_BOUNDS).as_object::<Rectangle>().copied() {
            if b.width != width || b.height != height {
                let l = rp.convert_point(Point::new(b.x, b.y), c);
                paint(Color::MAGENTA, Rectangle::new(l.x, l.y, b.width, b.height));
            }
        }
    }
}

/// Revalidates all placeholders in the container.
pub(crate) fn revalidate_placeholders(c: Component) {
    if !c.client_property(cp::FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER).is_null() {
        c.revalidate();
    }
    for ch in c.children() {
        revalidate_placeholders(ch);
    }
}

/// Function that decides whether a location of a component belongs to the title bar caption
/// (for client property [`cp::COMPONENT_TITLE_BAR_CAPTION`]); `None` to check the children.
pub struct CaptionHitTest(pub Box<dyn Fn(Point) -> Option<bool>>);

/// Whether the window can be moved by dragging at the given location of the component
/// (`FullWindowContentSupport.isTitleBarCaptionAt()`).
pub fn is_title_bar_caption_at(c: Component, x: i32, y: i32, skip: Option<Component>) -> bool {
    if !c.is_visible() || x < 0 || y < 0 || x >= c.width() || y >= c.height() || Some(c) == skip {
        // continue with next component
        return true;
    }
    // check enabled component that has mouse listeners
    if c.is_enabled() && crate::ui::is_mouse_interested(c) {
        match c.client_property(cp::COMPONENT_TITLE_BAR_CAPTION) {
            Value::Bool(b) => return b,
            v => {
                let r = match v.as_object::<CaptionHitTest>() {
                    Some(t) => (t.0)(Point::new(x, y)),
                    // UI delegates decide themselves
                    None => match c.ui().and_then(|ui| ui.is_title_bar_caption_at(c, x, y)) {
                        Some(r) => r,
                        // assume that this is not a caption because the component has mouse listeners
                        None => return false,
                    },
                };
                if let Some(r) = r {
                    return r;
                }
            }
        }
    }
    c.children().into_iter().all(|ch| is_title_bar_caption_at(ch, x - ch.x(), y - ch.y(), skip))
}
