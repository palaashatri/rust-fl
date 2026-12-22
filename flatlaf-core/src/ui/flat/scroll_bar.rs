//! Port of `FlatScrollBarUI`.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::arrow_button::{with_arrow, ArrowStyle, FlatArrowButtonUI};
use crate::defaults::value::{UIColor, Value};
use crate::graphics::Graphics2D;
use crate::laf::client_properties::SCROLL_BAR_SHOW_BUTTONS;
use crate::laf::input_maps::lookup_action;
use crate::style_fields;
use crate::swing::range;
use crate::ui::component::{Component, Kind};
use crate::ui::event::{Event, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use crate::ui::flat_ui_utils::{self as fuu, EAST, NORTH, SOUTH, WEST};
use crate::ui::styles::FlatScrollBarUIStyle;
use crate::ui::styling::{self, StyleFields};
use crate::ui::timer::Timer;
use crate::ui::{install_border, install_opaque, with_ui, ComponentUI};
use crate::ui_manager;
use crate::util::color::Color;
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::ui_scale::{scale, scale_dimension, scale_insets};

style_fields! {
    /// Styleable fields of the superclass `BasicScrollBarUI`.
    pub struct BasicScrollBarUIStyle {
        "track" track: Option<UIColor> = ui_manager::get_ui_color("ScrollBar.track"),
        "thumb" thumb: Option<UIColor> = ui_manager::get_ui_color("ScrollBar.thumb"),
        "width" width: i32 = match ui_manager::get_int("ScrollBar.width") { w if w > 0 => w, _ => 16 },
        "minimumThumbSize" minimum_thumb_size: Option<Dimension> = ui_manager::get_dimension("ScrollBar.minimumThumbSize"),
        "maximumThumbSize" maximum_thumb_size: Option<Dimension> = ui_manager::get_dimension("ScrollBar.maximumThumbSize"),
    }
}

/// Delegate for scroll bars.
pub struct FlatScrollBarUI {
    pub s: FlatScrollBarUIStyle,
    pub basic: BasicScrollBarUIStyle,
    incr_button: Cell<Option<Component>>,
    decr_button: Cell<Option<Component>>,
    hover_track: Cell<bool>,
    hover_thumb: Cell<bool>,
    /// offset of the mouse in the thumb while dragging
    drag_offset: Cell<Option<i32>>,
    /// exact thumb position while dragging
    drag_pos: Cell<Option<i32>>,
    mouse: Cell<(i32, i32)>,
    timer: Timer,
}

thread_local! {
    // only one scroll bar can be pressed at the same time
    static IS_PRESSED: Cell<bool> = const { Cell::new(false) };
}

/// Position of the parts of a scroll bar.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrollBarLayout {
    pub track: Rectangle,
    pub thumb: Rectangle,
    pub decr_button: Rectangle,
    pub incr_button: Rectangle,
}

fn swap(r: Rectangle) -> Rectangle {
    Rectangle::new(r.y, r.x, r.height, r.width)
}

impl FlatScrollBarUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatScrollBarUI {
        let s = FlatScrollBarUIStyle::new();
        s.allows_absolute_positioning.set(ui_manager::get_bool("ScrollBar.allowsAbsolutePositioning"));
        s.track_insets.set(Some(s.track_insets.get().unwrap_or_default()));
        s.thumb_insets.set(Some(s.thumb_insets.get().unwrap_or_default()));
        FlatScrollBarUI {
            s,
            basic: BasicScrollBarUIStyle::new(),
            incr_button: Cell::new(None),
            decr_button: Cell::new(None),
            hover_track: Cell::new(false),
            hover_thumb: Cell::new(false),
            drag_offset: Cell::new(None),
            drag_pos: Cell::new(None),
            mouse: Cell::new((0, 0)),
            timer: Timer::new(),
        }
    }

    fn arrow_style(&self) -> ArrowStyle {
        ArrowStyle {
            arrow_type: self.s.arrow_type.get(),
            foreground: self.s.button_arrow_color.get(),
            disabled_foreground: self.s.button_disabled_arrow_color.get(),
            hover_background: self.s.hover_button_background.get(),
            pressed_background: self.s.pressed_button_background.get(),
            ..Default::default()
        }
    }

    /// Scale arrow size depending on scroll bar width.
    fn arrow_width(&self) -> i32 {
        let w = self.basic.width.get();
        let aw = (6.0 * (w as f32 / 10.0)).round() as i32;
        // compute arrow size that leaves equal space on both sides (arrow is centered)
        w - ((w - aw) / 2) * 2
    }

    fn create_button(&self, c: Component, direction: i32) -> Component {
        let mut ui = FlatArrowButtonUI::new(direction, self.arrow_style());
        ui.arrow_width.set(self.arrow_width());
        ui.size = RefCell::new(Some(Rc::new(move || with_ui::<FlatScrollBarUI, _>(c, |ui| ui.button_size(c)).unwrap_or_default())));
        let dir = if direction == SOUTH || direction == EAST { 1 } else { -1 };
        ui.on_press = RefCell::new(Some(Rc::new(move |_, pressed| {
            with_ui::<FlatScrollBarUI, _>(c, |ui| {
                ui.timer.stop();
                if pressed {
                    range::scroll(c, dir, false);
                    ui.timer.start(300, Some(60), move || {
                        if c.is_alive() {
                            range::scroll(c, dir, false);
                        }
                    });
                }
            });
        })));
        let b = ui.into_component();
        b.set_enabled(c.is_enabled());
        c.add(b);
        b
    }

    fn create_buttons(&self, c: Component) {
        self.remove_buttons();
        let ltr = c.is_left_to_right();
        let (incr, decr) = if !c.is_horizontal() {
            (SOUTH, NORTH)
        } else if ltr {
            (EAST, WEST)
        } else {
            (WEST, EAST)
        };
        // the direction of the arrow does not depend on the scroll direction in right-to-left
        let incr_b = self.create_button(c, incr);
        let decr_b = self.create_button(c, decr);
        self.incr_button.set(Some(incr_b));
        self.decr_button.set(Some(decr_b));
    }
    fn remove_buttons(&self) {
        for b in [self.incr_button.take(), self.decr_button.take()].into_iter().flatten() {
            b.dispose();
        }
    }

    fn is_show_buttons(&self, c: Component) -> bool {
        // check client property on scroll bar
        let mut v = c.client_property(SCROLL_BAR_SHOW_BUTTONS);
        if v.is_null() {
            if let Some(p) = c.parent().filter(|p| p.kind() == Kind::ScrollPane) {
                // check client property and style on scroll pane
                v = p.client_property(SCROLL_BAR_SHOW_BUTTONS);
                if v.is_null() {
                    v = styling::styleable_value(p, "showButtons").unwrap_or(Value::Null);
                }
            }
        }
        if v.is_null() {
            self.s.show_buttons.get()
        } else {
            v == Value::Bool(true)
        }
    }

    fn button_size(&self, c: Component) -> Dimension {
        if !self.is_show_buttons(c) {
            return Dimension::ZERO;
        }
        let m = self.s.minimum_button_size.get().unwrap_or_default();
        let w = self.basic.width.get();
        Dimension::new(scale(w.max(m.width)), scale(w.max(m.height)))
    }

    /// Computes the bounds of track, thumb and buttons.
    pub fn layout_parts(&self, c: Component) -> ScrollBarLayout {
        // compute for vertical orientation and swap for horizontal
        let vertical = !c.is_horizontal();
        let rtl = !vertical && !c.is_left_to_right();
        let mut size = Rectangle::new(0, 0, c.width(), c.height());
        let i = c.insets();
        let mut insets = i;
        if !vertical {
            size = swap(size);
            insets = Insets::new(i.left, i.top, i.right, i.bottom);
        }
        let item_w = size.width - insets.width();
        let item_x = insets.left;
        let square = ui_manager::get_bool("ScrollBar.squareButtons");
        let len = |b: Option<Component>| {
            if square {
                return item_w;
            }
            let d = b.map(|b| b.preferred_size()).unwrap_or_default();
            if vertical {
                d.height
            } else {
                d.width
            }
        };
        // button at top/left and at bottom/right
        let (first, last) = if rtl { (self.incr_button.get(), self.decr_button.get()) } else { (self.decr_button.get(), self.incr_button.get()) };
        let (mut first_h, mut last_h) = (len(first), len(last));
        let first_y = insets.top;
        let mut last_y = size.height - (insets.bottom + last_h);
        let mut first_gap = ui_manager::get_int("ScrollBar.decrementButtonGap");
        let mut last_gap = ui_manager::get_int("ScrollBar.incrementButtonGap");
        if rtl {
            std::mem::swap(&mut first_gap, &mut last_gap);
        }
        let buttons_h = first_h + last_h;
        let track_h = (size.height - insets.height() - buttons_h - first_gap - last_gap) as f32;

        let r = c.range();
        let (min, extent, value) = (r.min as f32, r.extent as f32, r.value as f32);
        let span = r.max as f32 - min;
        let dim = |d: Dimension| if vertical { d.height } else { d.width };
        let ti = self.s.thumb_insets.get().unwrap_or_default();
        let min_thumb = dim(scale_dimension(fuu::add_insets_dim(self.basic.minimum_thumb_size.get().unwrap_or_default(), ti)));
        let max_thumb = dim(scale_dimension(fuu::add_insets_dim(self.basic.maximum_thumb_size.get().unwrap_or(Dimension::new(4096, 4096)), ti)));
        let mut thumb_h = if span <= 0.0 { max_thumb } else { (track_h * (extent / span)) as i32 };
        thumb_h = thumb_h.max(min_thumb).min(max_thumb);

        let mut thumb_y = if rtl { first_y + first_h + first_gap } else { last_y - last_gap - thumb_h };
        if r.value < r.max - r.extent {
            let thumb_range = track_h - thumb_h as f32;
            let f = (value - min) / (span - extent);
            thumb_y = (0.5 + thumb_range * if rtl { 1.0 - f } else { f }) as i32;
            thumb_y += first_y + first_h + first_gap;
        }

        // shrink buttons if there is not enough room
        let avail = size.height - insets.height();
        if avail < buttons_h {
            first_h = avail / 2;
            last_h = first_h;
            last_y = size.height - (insets.bottom + last_h);
        }
        let track_y = first_y + first_h + first_gap;
        let track = Rectangle::new(item_x, track_y, item_w, last_y - last_gap - track_y);
        let thumb = if thumb_h >= track_h as i32 {
            if ui_manager::get_bool("ScrollBar.alwaysShowThumb") {
                track
            } else {
                Rectangle::default()
            }
        } else {
            if thumb_y + thumb_h > last_y - last_gap {
                thumb_y = last_y - last_gap - thumb_h;
            }
            if thumb_y < track_y {
                thumb_y = track_y + 1;
            }
            if let Some(p) = self.drag_pos.get() {
                thumb_y = p.min(track.y + track.height - thumb_h).max(track.y);
            }
            Rectangle::new(item_x, thumb_y, item_w, thumb_h)
        };
        let fr = Rectangle::new(item_x, first_y, item_w, first_h);
        let lr = Rectangle::new(item_x, last_y, item_w, last_h);
        let (d, i) = if rtl { (lr, fr) } else { (fr, lr) };
        if vertical {
            ScrollBarLayout { track, thumb, decr_button: d, incr_button: i }
        } else {
            ScrollBarLayout { track: swap(track), thumb: swap(thumb), decr_button: swap(d), incr_button: swap(i) }
        }
    }

    fn paint_track_or_thumb(&self, g: &mut Graphics2D, c: Component, r: Rectangle, insets: Insets, arc: i32) {
        // rotate insets for horizontal orientation because they are given for vertical orientation
        let insets = if c.is_horizontal() { Insets::new(insets.right, insets.top, insets.left, insets.bottom) } else { insets };
        let r = r.inset(scale_insets(insets));
        if arc <= 0 {
            // paint rectangle
            g.fill_rect(r.x, r.y, r.width, r.height);
        } else {
            // paint round rectangle
            let arc = scale(arc).min(r.width.min(r.height)) as f32;
            g.fill_round_rect(r.x as f32, r.y as f32, r.width as f32, r.height as f32, arc, arc);
        }
    }

    fn track_color(&self, c: Component, hover: bool, pressed: bool) -> Option<Color> {
        let track = self.basic.track.derive(c.background());
        if pressed && self.s.pressed_track_color.is_some() {
            self.s.pressed_track_color.derive(track)
        } else if hover && self.s.hover_track_color.is_some() {
            self.s.hover_track_color.derive(track)
        } else {
            track
        }
    }
    fn thumb_color(&self, c: Component, hover: bool, pressed: bool) -> Option<Color> {
        let track = self.basic.track.derive(c.background());
        let thumb = self.basic.thumb.derive(track);
        if pressed && self.s.pressed_thumb_color.is_some() {
            self.s.pressed_thumb_color.derive(thumb)
        } else if hover && self.s.hover_thumb_color.is_some() {
            self.s.hover_thumb_color.derive(thumb)
        } else {
            thumb
        }
    }

    /// Sets the hover state of track and thumb.
    pub fn set_hover(&self, c: Component, track: bool, thumb: bool) {
        if track != self.hover_track.get() || thumb != self.hover_thumb.get() {
            self.hover_track.set(track);
            self.hover_thumb.set(thumb);
            c.repaint();
        }
    }
    fn update_hover(&self, c: Component, x: i32, y: i32) {
        let l = self.layout_parts(c);
        self.set_hover(c, l.track.contains(x, y), l.thumb.contains(x, y));
    }

    fn drag_to(&self, c: Component, m: &MouseEvent) {
        let Some(offset) = self.drag_offset.get() else { return };
        let l = self.layout_parts(c);
        let vertical = !c.is_horizontal();
        let (tr, th, pos) = if vertical { (l.track, l.thumb, m.y) } else { (swap(l.track), swap(l.thumb), m.x) };
        if th.is_empty() {
            return;
        }
        let thumb_min = tr.y;
        let thumb_max = tr.y + tr.height - th.height;
        let p = (pos - offset).max(thumb_min).min(thumb_max);
        self.drag_pos.set(Some(p));
        let rtl = !vertical && !c.is_left_to_right();
        let r = c.range();
        let value_max = r.max - r.extent;
        if p == if rtl { thumb_min } else { thumb_max } {
            c.set_value(value_max);
        } else {
            let range = value_max as f32 - r.min as f32;
            let v = (p - thumb_min) as f32;
            let tr = (thumb_max - thumb_min) as f32;
            let v = if rtl { (0.5 + (tr - v) / tr * range) as i32 } else { (0.5 + v / tr * range) as i32 };
            c.set_value(v + r.min);
        }
        c.repaint();
    }

    fn click_direction(&self, c: Component, x: i32, y: i32) -> i32 {
        let th = self.layout_parts(c).thumb;
        let vertical = !c.is_horizontal();
        let before = if vertical {
            y < if th.is_empty() { c.height() / 2 } else { th.y }
        } else {
            x < if th.is_empty() { c.width() / 2 } else { th.x }
        };
        let d = if before { -1 } else { 1 };
        if vertical || c.is_left_to_right() {
            d
        } else {
            -d
        }
    }

    fn handle_mouse(&self, c: Component, m: &MouseEvent) -> bool {
        self.mouse.set((m.x, m.y));
        let absolute = self.s.allows_absolute_positioning.get() && m.button == MouseButton::Middle;
        match m.kind {
            MouseEventKind::Exited => {
                if !IS_PRESSED.get() {
                    self.set_hover(c, false, false);
                }
                false
            }
            MouseEventKind::Moved | MouseEventKind::Entered => {
                if !IS_PRESSED.get() {
                    self.update_hover(c, m.x, m.y);
                }
                false
            }
            MouseEventKind::Pressed if m.is_left() || absolute => {
                if !c.is_enabled() {
                    return true;
                }
                IS_PRESSED.set(true);
                c.repaint();
                let l = self.layout_parts(c);
                let vertical = !c.is_horizontal();
                c.set_value_adjusting(true);
                if l.thumb.contains(m.x, m.y) {
                    self.drag_offset.set(Some(if vertical { m.y - l.thumb.y } else { m.x - l.thumb.x }));
                } else if absolute {
                    self.drag_offset.set(Some(if vertical { l.thumb.height } else { l.thumb.width } / 2));
                    self.drag_to(c, m);
                } else {
                    let dir = self.click_direction(c, m.x, m.y);
                    range::scroll(c, dir, true);
                    self.timer.start(300, Some(60), move || {
                        with_ui::<FlatScrollBarUI, _>(c, |ui| {
                            // stop when thumb reaches mouse location
                            let (x, y) = ui.mouse.get();
                            let l = ui.layout_parts(c);
                            if l.thumb.contains(x, y) || ui.click_direction(c, x, y) != dir {
                                ui.timer.stop();
                            } else {
                                range::scroll(c, dir, true);
                            }
                        });
                    });
                }
                if absolute {
                    self.update_hover(c, m.x, m.y);
                }
                true
            }
            MouseEventKind::Dragged => {
                if c.is_enabled() {
                    self.drag_to(c, m);
                }
                true
            }
            MouseEventKind::Released if m.is_left() || absolute => {
                IS_PRESSED.set(false);
                self.drag_offset.set(None);
                self.drag_pos.set(None);
                self.timer.stop();
                c.set_value_adjusting(false);
                c.repaint();
                self.update_hover(c, m.x, m.y);
                true
            }
            _ => false,
        }
    }
}

/// Performs a scroll bar action of the input map; returns `false` if the action is unknown.
pub fn perform_action(c: Component, action: &str) -> bool {
    let r = c.range();
    match action {
        "positiveUnitIncrement" => range::scroll(c, 1, false),
        "positiveBlockIncrement" => range::scroll(c, 1, true),
        "negativeUnitIncrement" => range::scroll(c, -1, false),
        "negativeBlockIncrement" => range::scroll(c, -1, true),
        "minScroll" => c.set_value(r.min),
        "maxScroll" => c.set_value(r.max),
        _ => return false,
    }
    true
}

impl ComponentUI for FlatScrollBarUI {
    fn install_ui(&self, c: Component) {
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("ScrollBar.background"), true);
        }
        if c.foreground_prop().is_replaceable() {
            c.set_foreground_ex(ui_manager::get_color("ScrollBar.foreground"), true);
        }
        install_border(c, "ScrollBar.");
        install_opaque(c, true);
        self.create_buttons(c);
    }
    fn uninstall_ui(&self, _c: Component) {
        self.remove_buttons();
        self.timer.stop();
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, new: &Value) {
        match name {
            "orientation" | "componentOrientation" => self.create_buttons(c),
            "enabled" => {
                for b in [self.incr_button.get(), self.decr_button.get()].into_iter().flatten() {
                    b.set_enabled(new.as_bool().unwrap_or(true));
                }
            }
            SCROLL_BAR_SHOW_BUTTONS => {
                c.revalidate();
                c.repaint();
            }
            _ => {}
        }
    }
    fn style_applied(&self, _c: Component) {
        for b in [self.incr_button.get(), self.decr_button.get()].into_iter().flatten() {
            with_arrow(b, |ui| {
                *ui.style.borrow_mut() = self.arrow_style();
                ui.arrow_width.set(self.arrow_width());
            });
        }
    }

    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let (w, l) = (scale(self.basic.width.get()), scale(48));
        Some(if c.is_horizontal() { Dimension::new(l, w) } else { Dimension::new(w, l) })
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        let d = c.preferred_size();
        Some(if c.is_horizontal() { Dimension::new(5, d.height) } else { Dimension::new(d.width, 5) })
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        let d = c.preferred_size();
        let max = i16::MAX as i32;
        Some(if c.is_horizontal() { Dimension::new(max, d.height) } else { Dimension::new(d.width, max) })
    }
    fn layout(&self, c: Component) -> bool {
        let l = self.layout_parts(c);
        if let Some(b) = self.decr_button.get() {
            b.set_bounds(l.decr_button);
        }
        if let Some(b) = self.incr_button.get() {
            b.set_bounds(l.incr_button);
        }
        true
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        // do not paint track and thumb if scroll bar is disabled
        if !c.is_enabled() {
            return;
        }
        let old = fuu::set_rendering_hints(g);
        let l = self.layout_parts(c);
        let pressed = IS_PRESSED.get();
        let (ht, hh) = (self.hover_track.get(), self.hover_thumb.get());
        if !l.track.is_empty() {
            if let Some(col) = self.track_color(c, ht, pressed && ht && !hh) {
                g.set_color(col);
                self.paint_track_or_thumb(g, c, l.track, self.s.track_insets.get().unwrap_or_default(), self.s.track_arc.get());
            }
        }
        if !l.thumb.is_empty() {
            let hover = hh || (self.s.hover_thumb_with_track.get() && ht);
            let press = pressed && (hh || (self.s.pressed_thumb_with_track.get() && ht));
            if let Some(col) = self.thumb_color(c, hover, press) {
                g.set_color(col);
                self.paint_track_or_thumb(g, c, l.thumb, self.s.thumb_insets.get().unwrap_or_default(), self.s.thumb_arc.get());
            }
        }
        fuu::reset_rendering_hints(g, old);
    }

    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Mouse(m) => self.handle_mouse(c, m),
            Event::Wheel(w) => {
                let d = if w.delta_y != 0.0 { w.delta_y } else { w.delta_x };
                for _ in 0..(d.abs().round() as i32).max(1) {
                    range::scroll(c, if d > 0.0 { 1 } else { -1 }, false);
                }
                true
            }
            Event::Key(k) if k.kind == KeyEventKind::Pressed && c.is_enabled() => {
                let ks = k.key_stroke();
                let a = if c.is_left_to_right() { None } else { lookup_action("ScrollBar.ancestorInputMap.RightToLeft", &ks) };
                match a.or_else(|| lookup_action("ScrollBar.ancestorInputMap", &ks)) {
                    Some(a) => perform_action(c, &a),
                    None => false,
                }
            }
            _ => false,
        }
    }

    fn style_type(&self, _c: Component) -> Option<String> {
        Some("ScrollBar".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s, &self.basic]
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
