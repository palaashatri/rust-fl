//! Internal frames (port of `FlatInternalFrameUI` and `FlatInternalFrameTitlePane`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::window_resizer::FlatWindowResizer;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::icons::{Icon, ImageIcon};
use crate::swing::internal_frame::{self, InternalFrameProps};
use crate::swing::layout::{BorderLayout, BoxLayout, CENTER, LINE_END};
use crate::ui::border::EmptyBorder;
use crate::ui::component::{Component, Kind, SizeKind};
use crate::ui::event::{Event, MouseEvent, MouseEventKind};
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styling::{self, StyleResult};
use crate::ui::{add_event_handler, install_border, with_ui, ComponentUI, LayoutManager};
use crate::util::color::Color;
use crate::util::geom::{Dimension, Insets, Point, Rectangle};
use crate::util::ui_scale::scale;

/// Icon that scales an image icon (port of `ScaledImageIcon`).
#[derive(Debug)]
struct ScaledIcon(ImageIcon);

impl Icon for ScaledIcon {
    fn icon_width(&self) -> i32 {
        scale(self.0.width)
    }
    fn icon_height(&self) -> i32 {
        scale(self.0.height)
    }
    fn paint_icon(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        g.draw_image_scaled(&self.0.image, x as f32, y as f32, self.icon_width() as f32, self.icon_height() as f32);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Delegate for internal frames.
#[derive(Default)]
pub struct FlatInternalFrameUI {
    title_pane: RefCell<Option<Rc<FlatInternalFrameTitlePane>>>,
    resizer: RefCell<Option<Rc<FlatWindowResizer>>>,
}

impl FlatInternalFrameUI {
    pub fn new() -> FlatInternalFrameUI {
        FlatInternalFrameUI::default()
    }
    fn background(c: Component) -> Option<Color> {
        c.background()
    }
}

/// Title pane of an internal frame.
pub fn title_pane(frame: Component) -> Option<Rc<FlatInternalFrameTitlePane>> {
    with_ui::<FlatInternalFrameUI, _>(frame, |ui| ui.title_pane.borrow().clone()).flatten()
}

impl ComponentUI for FlatInternalFrameUI {
    fn install_ui(&self, c: Component) {
        if let Some(p) = c.props::<InternalFrameProps>().filter(|p| p.frame_icon.get().is_none_or(|i| i.is_ui_resource())) {
            p.frame_icon.set(ui_manager::get_icon("InternalFrame.icon"));
        }
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("control"), true);
        }
        install_border(c, "InternalFrame.");
        crate::ui::install_opaque(c, false);
        c.set_layout(Some(Rc::new(InternalFrameLayout)));
        let t = FlatInternalFrameTitlePane::new(c);
        *self.title_pane.borrow_mut() = Some(t.clone());
        c.add(t.component);
        *self.resizer.borrow_mut() = Some(FlatWindowResizer::for_internal_frame(c));
    }
    fn uninstall_ui(&self, c: Component) {
        if let Some(r) = self.resizer.take() {
            r.uninstall();
        }
        if let Some(t) = self.title_pane.take() {
            t.uninstall();
        }
        c.set_layout(None);
        if c.border_prop().is_replaceable() {
            c.set_border_ex(None, true);
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        // The internal frame actually should be opaque and fill its background,
        // but it must be non-opaque to allow translucent resize handles (outside of visual bounds).
        // To avoid that parent may shine through internal frame (e.g. if menu bar is non-opaque),
        // fill background excluding insets (translucent resize handles),
        // but only if opaque was not set explicitly by application to false.
        if c.is_opaque() || !c.is_prop_set("opaque") {
            if let Some(bg) = Self::background(c) {
                let r = if c.is_opaque() { c.local_bounds() } else { c.local_bounds().inset(c.insets()) };
                g.set_color(bg);
                g.fill_rect(r.x, r.y, r.width, r.height);
            }
        }
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        let t = self.title_pane.borrow().clone();
        if let Some(t) = t {
            t.property_change(name);
        }
        if name == "resizable" || name == "maximum" {
            c.revalidate();
        }
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i32::MAX, i32::MAX))
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("InternalFrame".into())
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        styling::apply_to_fields_or_border(&[], c, key, value)
    }
    fn styleable_infos(&self, c: Component) -> Vec<(String, &'static str)> {
        let mut v = Vec::new();
        styling::add_border_infos(&mut v, c);
        v
    }
    fn styleable_value(&self, c: Component, key: &str) -> Option<Value> {
        c.border().and_then(|b| b.styleable_value(key))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Places the title pane above the root pane.
struct InternalFrameLayout;

fn root_pane(c: Component) -> Option<Component> {
    c.children().into_iter().find(|c| c.kind() == Kind::RootPane)
}

impl LayoutManager for InternalFrameLayout {
    fn preferred_layout_size(&self, c: Component) -> Dimension {
        let d = root_pane(c).map(|r| r.preferred_size()).unwrap_or_default();
        if let Some(t) = title_pane(c) {
            let t = t.component.preferred_size();
            // insets are not added to the width of the title pane (as in Swing)
            let i = c.insets();
            return Dimension::new((d.width + i.width()).max(t.width), d.height + t.height + i.height());
        }
        fuu::add_insets_dim(d, c.insets())
    }
    fn minimum_layout_size(&self, c: Component) -> Dimension {
        // the minimum size takes only the title pane into account to allow
        // resizing the frame to the point where only the title pane is visible
        fuu::add_insets_dim(title_pane(c).map(|t| t.component.minimum_size()).unwrap_or_default(), c.insets())
    }
    fn layout_container(&self, c: Component) {
        let mut r = c.local_bounds().inset(c.insets());
        if let Some(t) = title_pane(c) {
            let h = t.component.preferred_size().height;
            t.component.set_bounds_xywh(r.x, r.y, r.width, h);
            r.y += h;
            r.height -= h;
        }
        if let Some(rp) = root_pane(c) {
            rp.set_bounds(r);
        }
        let resizer = with_ui::<FlatInternalFrameUI, _>(c, |ui| ui.resizer.borrow().clone()).flatten();
        if let Some(r) = resizer {
            r.do_layout();
        }
    }
}

//---- title pane ----

/// Title pane of an internal frame.
pub struct FlatInternalFrameTitlePane {
    frame: Component,
    pub component: Component,
    pub title_label: Component,
    pub button_panel: Component,
    pub icon_button: Component,
    pub max_button: Component,
    pub close_button: Component,
    selected_title_color: Option<Color>,
    selected_text_color: Option<Color>,
    not_selected_title_color: Option<Color>,
    not_selected_text_color: Option<Color>,
    /// click location in the title pane, click location in the desktop pane, bounds of the frame
    drag: Cell<Option<(Point, Point, Rectangle)>>,
}

struct TitlePaneUI(Weak<FlatInternalFrameTitlePane>);

impl ComponentUI for TitlePaneUI {
    fn install_ui(&self, c: Component) {
        if c.font_prop().is_replaceable() {
            c.set_font_ex(ui_manager::get_font("InternalFrame.titleFont"), true);
        }
        install_border(c, "InternalFrameTitlePane.");
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        let col = self.0.upgrade().and_then(|t| if t.is_selected() { t.selected_title_color } else { t.not_selected_title_color });
        if let Some(col) = col {
            g.set_color(col);
            g.fill_rect(0, 0, c.width(), c.height());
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

impl FlatInternalFrameTitlePane {
    fn new(frame: Component) -> Rc<FlatInternalFrameTitlePane> {
        let button = |action: fn(Component)| {
            let b = Component::button("");
            b.set_focusable(false);
            b.set_prop("focusPainted", false);
            b.set_prop("contentAreaFilled", false);
            b.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
            b.on_action(move |_| action(frame));
            b
        };
        let color = |k: &str| ui_manager::get_color(&format!("InternalFrame.{}", k));
        let button_panel = Component::panel(BoxLayout::horizontal());
        button_panel.set_opaque(false);
        let t = Rc::new(FlatInternalFrameTitlePane {
            frame,
            component: Component::new_raw(Kind::Custom("FlatInternalFrameTitlePane")),
            title_label: Component::label(""),
            button_panel,
            icon_button: button(|f| {
                if f.prop_bool("iconable") {
                    internal_frame::set_icon(f, !f.prop_bool("icon"));
                }
            }),
            max_button: button(maximize_or_restore),
            close_button: button(|f| {
                if f.prop_bool("closable") {
                    internal_frame::close(f);
                }
            }),
            selected_title_color: color("activeTitleBackground"),
            selected_text_color: color("activeTitleForeground"),
            not_selected_title_color: color("inactiveTitleBackground"),
            not_selected_text_color: color("inactiveTitleForeground"),
            drag: Cell::new(None),
        });
        t.init();
        t
    }

    fn init(self: &Rc<Self>) {
        let c = self.component;
        let w = Rc::downgrade(self);
        c.with_mut(|d| d.opaque = false);
        c.set_ui_factory(move |_| Rc::new(TitlePaneUI(w.clone())));
        c.set_layout(Some(BorderLayout::new(scale(4), 0)));
        self.title_label.set_prop("text", self.frame.prop_str("title").unwrap_or_default().as_str());
        self.title_label.set_font(c.font());
        self.title_label.set_minimum_size(Some(Dimension::new(scale(32), 1)));
        self.update_frame_icon();
        self.update_button_icons();
        self.update_colors();
        self.update_buttons_visibility();
        let buttons = [self.icon_button, self.max_button, self.close_button];
        self.button_panel.set_size_filter(move |_, k, d| {
            if k != SizeKind::Preferred {
                return d;
            }
            // use height of invisible buttons to always have same title pane height
            let h = buttons.iter().filter(|b| b.is_alive() && !b.is_visible()).map(|b| b.preferred_size().height).max().unwrap_or(0);
            Dimension::new(d.width, d.height.max(h))
        });
        for b in buttons {
            self.button_panel.add(b);
        }
        c.add_to(self.title_label, CENTER);
        c.add_to(self.button_panel, LINE_END);
        c.set_left_to_right_tree(self.frame.is_left_to_right());

        let w = Rc::downgrade(self);
        add_event_handler(
            c,
            Rc::new(move |_, e| match (e, w.upgrade()) {
                (Event::Mouse(e), Some(t)) => {
                    t.mouse_event(e);
                    true
                }
                _ => false,
            }),
        );
    }
    fn uninstall(&self) {
        self.component.dispose();
    }

    fn is_selected(&self) -> bool {
        self.frame.prop_bool("selected")
    }
    fn update_frame_icon(&self) {
        let icon = self.frame.props::<InternalFrameProps>().and_then(|p| p.frame_icon.get());
        let icon = icon.filter(|i| i.icon_width() > 0 && i.icon_height() > 0).map(|i| match i.as_any().downcast_ref::<ImageIcon>() {
            Some(i) => Rc::new(ScaledIcon(i.clone())) as Rc<dyn Icon>,
            None => i,
        });
        self.title_label.set_prop("icon", icon.map(Value::Icon).unwrap_or(Value::Null));
    }
    /// `BasicInternalFrameTitlePane.setButtonIcons()`
    fn update_button_icons(&self) {
        let (icon, max) = (self.frame.prop_bool("icon"), self.frame.prop_bool("maximum"));
        let set = |b: Component, key: &str| {
            if let Some(i) = ui_manager::get_icon(&format!("InternalFrame.{}", key)) {
                b.set_prop("icon", Value::Icon(i));
            }
        };
        set(self.icon_button, if icon { "minimizeIcon" } else { "iconifyIcon" });
        set(self.max_button, if max && !icon { "minimizeIcon" } else { "maximizeIcon" });
        set(self.close_button, "closeIcon");
    }
    fn update_colors(&self) {
        let (bg, fg) = if self.is_selected() { (self.selected_title_color, self.selected_text_color) } else { (self.not_selected_title_color, self.not_selected_text_color) };
        self.title_label.set_foreground(fg);
        for b in [self.icon_button, self.max_button, self.close_button] {
            b.set_background(bg);
            b.set_foreground(fg);
        }
    }
    fn update_buttons_visibility(&self) {
        self.icon_button.set_visible(self.frame.prop_bool("iconable"));
        self.max_button.set_visible(self.frame.prop_bool("maximizable"));
        self.close_button.set_visible(self.frame.prop_bool("closable"));
    }
    /// Bounds of the frame icon in the title pane.
    pub fn frame_icon_bounds(&self) -> Option<Rectangle> {
        let icon = self.title_label.icon()?;
        let (w, h) = (icon.icon_width(), icon.icon_height());
        let l = self.title_label.bounds();
        Some(Rectangle::new(if self.title_label.is_left_to_right() { l.x } else { l.right() - w }, l.y + (l.height - h) / 2, w, h))
    }

    fn property_change(&self, name: &str) {
        match name {
            "title" => self.title_label.set_prop("text", self.frame.prop_str("title").unwrap_or_default().as_str()),
            "frameIcon" => self.update_frame_icon(),
            "selected" => {
                self.update_colors();
                self.component.repaint();
            }
            "icon" | "maximum" => self.update_button_icons(),
            "iconable" | "maximizable" | "closable" => {
                self.update_buttons_visibility();
                self.component.revalidate();
                self.component.repaint();
            }
            "componentOrientation" => self.component.set_left_to_right_tree(self.frame.is_left_to_right()),
            _ => {}
        }
    }

    //---- mouse handling (`BasicInternalFrameUI.BorderListener`) ----

    fn mouse_event(&self, e: &MouseEvent) {
        let f = self.frame;
        match e.kind {
            MouseEventKind::Pressed if e.is_left() => {
                internal_frame::set_selected(f, true);
                self.drag.set(Some((e.point(), Point::new(e.window_x, e.window_y), f.bounds())));
            }
            MouseEventKind::Dragged => {
                let Some((p, start, bounds)) = self.drag.get() else { return };
                // don't allow moving of frames if maximized
                if f.prop_bool("maximum") {
                    return;
                }
                let Some(d) = f.parent() else { return };
                let i = f.insets();
                let mut x = bounds.x + e.window_x - start.x;
                let mut y = bounds.y + e.window_y - start.y;
                // make sure we stay in-bounds
                x = x.max(1 - p.x - i.left).min(d.width() - p.x - i.right - 1);
                y = y.max(1 - p.y - i.top).min(d.height() - p.y - i.bottom - 1);
                f.set_location(x, y);
            }
            MouseEventKind::Released => self.drag.set(None),
            MouseEventKind::Clicked if e.click_count == 2 && !f.prop_bool("icon") => {
                if self.frame_icon_bounds().is_some_and(|b| b.contains(e.x, e.y)) {
                    if f.prop_bool("closable") {
                        internal_frame::close(f);
                    }
                    return;
                }
                maximize_or_restore(f);
            }
            _ => {}
        }
    }
}

fn maximize_or_restore(f: Component) {
    if f.prop_bool("maximizable") {
        if f.prop_bool("maximum") && f.prop_bool("icon") {
            internal_frame::set_icon(f, false);
        } else {
            internal_frame::set_maximum(f, !f.prop_bool("maximum"));
        }
    }
}
