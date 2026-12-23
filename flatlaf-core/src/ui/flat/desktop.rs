//! Desktop panes and icons of internal frames (port of `FlatDesktopPaneUI` and `FlatDesktopIconUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::{Graphics2D, Image};
use crate::icons::Icon;
use crate::laf::input_maps;
use crate::swing::internal_frame as frames;
use crate::swing::window::{add_to_layer, layer, layered_pane, root_pane};
use crate::ui::border::EmptyBorder;
use crate::ui::component::{Component, Kind};
use crate::ui::event::{Event, KeyEventKind, MouseEventKind};
use crate::ui::flat_ui_utils as fuu;
use crate::ui::{add_event_handler, focus, install_border, install_opaque, timer, with_ui, ComponentUI, LayoutManager};
use crate::util::geom::{Dimension, Insets, Point};
use crate::util::ui_scale::{scale, scale_dimension};

//---- desktop pane ----

/// Moving or resizing a frame with the keyboard.
#[derive(Clone, Copy, PartialEq)]
enum KeyMode {
    Move,
    Resize,
}

/// Delegate for desktop panes.
#[derive(Default)]
pub struct FlatDesktopPaneUI {
    key_mode: Cell<Option<KeyMode>>,
}

impl FlatDesktopPaneUI {
    pub fn new() -> FlatDesktopPaneUI {
        FlatDesktopPaneUI::default()
    }

    /// Moves the icons to the bottom of the desktop pane.
    fn layout_dock(&self, c: Component) {
        let (width, mut y) = (c.width(), c.height());
        let (mut x, mut row_height) = (0, 0);
        for icon in c.children().into_iter().filter(|c| c.kind() == Kind::DesktopIcon) {
            let s = icon.preferred_size();
            if x + s.width > width {
                // new row
                x = 0;
                y -= row_height;
                row_height = 0;
            }
            icon.set_bounds_xywh(x, y - s.height, s.width, s.height);
            x += s.width;
            row_height = row_height.max(s.height);
        }
    }

    /// Actions of `BasicDesktopPaneUI`.
    fn action(&self, c: Component, a: &str) -> bool {
        let selected = frames::selected_frame(c);
        let set_mode = |m: Option<KeyMode>| {
            self.key_mode.set(m);
            true
        };
        match a {
            "selectNextFrame" | "selectPreviousFrame" => {
                frames::select_next_frame(c, a == "selectNextFrame");
                return true;
            }
            "navigateNext" | "navigatePrevious" => {
                focus::focus_next(a == "navigateNext");
                return true;
            }
            _ => {}
        }
        let Some(f) = selected else { return false };
        match a {
            "close" if f.prop_bool("closable") => frames::close(f),
            "minimize" if f.prop_bool("iconable") => frames::set_icon(f, true),
            "maximize" if f.prop_bool("maximizable") => frames::set_maximum(f, true),
            "restore" => {
                if f.prop_bool("icon") {
                    frames::set_icon(f, false);
                } else {
                    frames::set_maximum(f, false);
                }
            }
            "move" if !f.prop_bool("maximum") => return set_mode(Some(KeyMode::Move)),
            "resize" if f.prop_bool("resizable") && !f.prop_bool("maximum") => return set_mode(Some(KeyMode::Resize)),
            "escape" => return self.key_mode.take().is_some(),
            _ => {
                let Some(mode) = self.key_mode.get() else { return false };
                return self.move_or_resize(c, f, a, mode);
            }
        }
        true
    }
    fn move_or_resize(&self, c: Component, f: Component, a: &str, mode: KeyMode) -> bool {
        const D: i32 = 10;
        let mut b = f.bounds();
        if mode == KeyMode::Move {
            match a {
                "left" => b.x -= D,
                "right" => b.x += D,
                "up" => b.y -= D,
                "down" => b.y += D,
                _ => return false,
            }
            // keep at least a small part of the frame visible
            let i = ui_manager::get_insets("Desktop.minOnScreenInsets").unwrap_or_default();
            b.x = b.x.max(i.left - b.width).min(c.width() - i.right);
            b.y = b.y.max(i.top - b.height).min(c.height() - i.bottom);
        } else {
            let (dx, dy, dw, dh) = match a {
                "left" => (-D, 0, D, 0),
                "right" => (0, 0, D, 0),
                "up" => (0, -D, 0, D),
                "down" => (0, 0, 0, D),
                "shrinkLeft" => (0, 0, -D, 0),
                "shrinkRight" => (D, 0, -D, 0),
                "shrinkUp" => (0, 0, 0, -D),
                "shrinkDown" => (0, D, 0, -D),
                _ => return false,
            };
            let min = f.minimum_size();
            if b.width + dw < min.width || b.height + dh < min.height {
                return true;
            }
            b.x += dx;
            b.y += dy;
            b.width += dw;
            b.height += dh;
        }
        frames::resize_frame(f, b);
        true
    }
}

impl ComponentUI for FlatDesktopPaneUI {
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        self.action(c, action)
    }
    fn install_ui(&self, c: Component) {
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("Desktop.background"), true);
        }
        install_opaque(c, true);
        c.invalidate();
    }
    fn layout(&self, c: Component) -> bool {
        // by default, desktop panes do not have a layout manager
        if let Some(l) = c.layout() {
            l.layout_container(c);
        }
        // maximized frames always fill the desktop pane
        for f in c.children().into_iter().filter(|f| f.kind() == Kind::InternalFrame && f.prop_bool("maximum")) {
            f.set_bounds(c.local_bounds());
        }
        self.layout_dock(c);
        true
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        let Event::Key(k) = e else { return false };
        if k.kind != KeyEventKind::Pressed {
            return false;
        }
        input_maps::lookup_action("Desktop.ancestorInputMap", &k.key_stroke()).is_some_and(|a| self.action(c, &a))
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::default())
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i32::MAX, i32::MAX))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

//---- desktop icon ----

/// Preview of an internal frame.
struct PreviewIcon {
    image: Image,
    width: i32,
    height: i32,
    /// scaled for the current scale factor
    cache: RefCell<Option<Image>>,
}

impl std::fmt::Debug for PreviewIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PreviewIcon({}x{})", self.width, self.height)
    }
}

impl Icon for PreviewIcon {
    fn icon_width(&self) -> i32 {
        self.width
    }
    fn icon_height(&self) -> i32 {
        self.height
    }
    fn paint_icon(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let sf = g.scale_factor();
        let (w, h) = ((self.width as f32 * sf).round().max(1.0) as u32, (self.height as f32 * sf).round().max(1.0) as u32);
        let mut cache = self.cache.borrow_mut();
        if cache.as_ref().is_none_or(|i| (i.width(), i.height()) != (w, h)) {
            *cache = self.image.scaled_smooth(w, h);
        }
        if let Some(i) = &*cache {
            g.draw_image_scaled(i, x as f32, y as f32, self.width as f32, self.height as f32);
        }
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Delegate for icons of internal frames: shows a preview of the frame.
pub struct FlatDesktopIconUI {
    icon_size: Dimension,
    close_size: Dimension,
    dock_icon: Cell<Option<Component>>,
    close_button: Cell<Option<Component>>,
    title_tip: Cell<Option<Component>>,
}

impl FlatDesktopIconUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatDesktopIconUI {
        FlatDesktopIconUI {
            icon_size: ui_manager::get_dimension("DesktopIcon.iconSize").unwrap_or(Dimension::new(64, 64)),
            close_size: ui_manager::get_dimension("DesktopIcon.closeSize").unwrap_or(Dimension::new(20, 20)),
            dock_icon: Cell::new(None),
            close_button: Cell::new(None),
            title_tip: Cell::new(None),
        }
    }

    fn mouse_event(&self, c: Component, e: &Event) -> bool {
        let (Event::Mouse(e), Some(f)) = (e, frames::frame_of_icon(c)) else { return false };
        match e.kind {
            MouseEventKind::Released if f.prop_bool("icon") && c.contains(e.x, e.y) => {
                self.hide_title_tip();
                self.show_close_button(false);
                frames::set_icon(f, false);
            }
            MouseEventKind::Entered => {
                self.show_title_tip(c, f);
                self.show_close_button(f.prop_bool("closable"));
            }
            MouseEventKind::Exited => {
                self.hide_title_tip();
                self.show_close_button(false);
            }
            _ => return false,
        }
        true
    }
    fn show_close_button(&self, v: bool) {
        if let Some(b) = self.close_button.get().filter(|b| b.is_alive()) {
            b.set_visible(v);
        }
    }

    fn show_title_tip(&self, c: Component, f: Component) {
        let Some(rp) = root_pane(c) else { return };
        self.hide_title_tip();
        let tip = Component::tooltip(&f.prop_str("title").unwrap_or_default());
        self.title_tip.set(Some(tip));
        let lp = layered_pane(rp);
        add_to_layer(lp, tip, layer::POPUP);
        let s = tip.preferred_size();
        let p = c.convert_point(Point::new((c.width() - s.width) / 2, -(s.height + scale(4))), lp);
        tip.set_bounds_xywh(p.x.min(rp.width() - s.width).max(0), p.y, s.width, s.height);
        tip.repaint();
    }
    fn hide_title_tip(&self) {
        if let Some(t) = self.title_tip.take().filter(|t| t.is_alive()) {
            t.dispose();
        }
    }

    /// Creates a preview of the frame.
    fn update_preview(&self, c: Component) {
        let (Some(dock_icon), Some(f)) = (self.dock_icon.get().filter(|d| d.is_alive()), frames::frame_of_icon(c)) else { return };
        // make sure that frame is not selected
        frames::set_selected(f, false);
        // layout internal frame title pane, which was recreated when switching Laf
        f.validate();

        // paint internal frame to buffered image
        let (fw, fh) = (f.width().max(1), f.height().max(1));
        // compute preview size (keep ratio; also works for non-square)
        let i = c.insets();
        let mut pw = scale(self.icon_size.width) - i.width();
        let mut ph = scale(self.icon_size.height) - i.height();
        let ratio = fh as f32 / fw as f32;
        if pw as f32 / fw as f32 > ph as f32 / fh as f32 {
            pw = crate::util::color_functions::java_round(ph as f32 / ratio);
        } else {
            ph = crate::util::color_functions::java_round(pw as f32 * ratio);
        }
        let Some(image) = Image::paint(fw as u32, fh as u32, |g| f.paint(g)) else { return };
        dock_icon.set_prop("icon", Value::Icon(Rc::new(PreviewIcon { image, width: pw.max(1), height: ph.max(1), cache: RefCell::new(None) })));
        c.repaint();
    }
}

impl ComponentUI for FlatDesktopIconUI {
    fn install_ui(&self, c: Component) {
        install_border(c, "DesktopIcon.");
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("DesktopIcon.background"), true);
        }
        if c.foreground_prop().is_replaceable() {
            c.set_foreground_ex(ui_manager::get_color("DesktopIcon.foreground"), true);
        }
        install_opaque(c, true);

        let dock_icon = Component::label("");
        dock_icon.set_prop("horizontalAlignment", crate::swing::constants::CENTER);
        let close = Component::button("");
        close.set_prop("icon", ui_manager::get_icon("DesktopIcon.closeIcon").map(Value::Icon).unwrap_or(Value::Null));
        close.set_focusable(false);
        close.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
        close.set_opaque(true);
        close.set_background(c.background());
        close.set_foreground(c.foreground());
        close.set_visible(false);
        close.on_action(move |_| {
            if let Some(f) = frames::frame_of_icon(c).filter(|f| f.prop_bool("closable")) {
                frames::close(f);
            }
        });
        add_event_handler(
            close,
            Rc::new(move |_, e| {
                // keep title and close button visible while mouse is over close button
                if matches!(e, Event::Mouse(e) if matches!(e.kind, MouseEventKind::Entered | MouseEventKind::Exited)) {
                    with_ui::<FlatDesktopIconUI, _>(c, |ui| ui.mouse_event(c, e));
                }
                false
            }),
        );
        self.dock_icon.set(Some(dock_icon));
        self.close_button.set(Some(close));
        c.set_layout(Some(Rc::new(DesktopIconLayout)));
        c.add(close);
        c.add(dock_icon);
        add_event_handler_once(c);
        if c.parent().is_some() {
            update_preview_later(c);
        }
    }
    fn uninstall_ui(&self, c: Component) {
        self.hide_title_tip();
        c.set_layout(None);
        for x in [self.dock_icon.take(), self.close_button.take()].into_iter().flatten() {
            x.dispose();
        }
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, new: &Value) {
        if name == "ancestor" {
            if !new.is_null() {
                // update dock icon preview if already iconified
                update_preview_later(c);
            } else if let Some(d) = self.dock_icon.get().filter(|d| d.is_alive()) {
                // remove preview icon to release memory
                d.set_prop("icon", Value::Null);
            }
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            // fill background with color derived from desktop pane
            let desktop = c.ancestor_of_kind(Kind::DesktopPane);
            let bg = c.background_prop();
            let ui_bg = ui_manager::get_ui_color("DesktopIcon.background").filter(|_| bg.ui_resource);
            let col = match (ui_bg, desktop) {
                (Some(b), Some(d)) => fuu::derive_color(Some(&b), d.background()),
                _ => bg.value,
            };
            if let Some(col) = col {
                g.set_color(col);
                g.fill_rect(0, 0, c.width(), c.height());
            }
        }
    }
    fn preferred_size(&self, _c: Component) -> Option<Dimension> {
        Some(scale_dimension(self.icon_size))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

const MOUSE_HANDLER_INSTALLED: &str = "__flatlaf.desktopIcon.mouse";

/// The handler makes the icon interested in mouse events.
fn add_event_handler_once(c: Component) {
    if c.client_property(MOUSE_HANDLER_INSTALLED).is_null() {
        c.put_client_property(MOUSE_HANDLER_INSTALLED, Value::Bool(true));
        add_event_handler(c, Rc::new(|c, e| with_ui::<FlatDesktopIconUI, _>(c, |ui| ui.mouse_event(c, e)).unwrap_or(false)));
    }
}

fn update_preview_later(c: Component) {
    // use invoke later to make sure that components are updated when switching Laf
    timer::invoke_later(move || {
        if c.is_alive() && c.parent().is_some() {
            with_ui::<FlatDesktopIconUI, _>(c, |ui| ui.update_preview(c));
        }
    });
}

struct DesktopIconLayout;

impl LayoutManager for DesktopIconLayout {
    fn preferred_layout_size(&self, c: Component) -> Dimension {
        c.child(1).map(|c| c.preferred_size()).unwrap_or_default()
    }
    fn layout_container(&self, c: Component) {
        let size = with_ui::<FlatDesktopIconUI, _>(c, |ui| scale_dimension(ui.close_size)).unwrap_or_default();
        if let (Some(close), Some(dock_icon)) = (c.child(0), c.child(1)) {
            dock_icon.set_bounds(c.local_bounds().inset(c.insets()));
            close.set_bounds_xywh(c.width() - size.width, 0, size.width, size.height);
        }
    }
}
