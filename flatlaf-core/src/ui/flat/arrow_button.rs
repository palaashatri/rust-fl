//! Port of `FlatArrowButton`.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::defaults::value::UIColor;
use crate::graphics::Graphics2D;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::{Event, MouseEventKind};
use crate::ui::flat_ui_utils::{self as fuu, NORTH, SOUTH};
use crate::ui::{with_ui, ComponentUI};
use crate::util::color::Color;
use crate::util::color_functions::java_round;
use crate::util::geom::Dimension;
use crate::util::ui_scale::scale;

/// Colors and arrow type of an arrow button.
#[derive(Clone, Default)]
pub struct ArrowStyle {
    pub arrow_type: Option<String>,
    pub foreground: Option<UIColor>,
    pub disabled_foreground: Option<UIColor>,
    pub hover_foreground: Option<UIColor>,
    pub hover_background: Option<UIColor>,
    pub pressed_foreground: Option<UIColor>,
    pub pressed_background: Option<UIColor>,
}

/// Invoked when the left mouse button is pressed (`true`) or released (`false`).
pub type PressListener = Rc<dyn Fn(Component, bool)>;
/// Paints the background of an arrow button.
pub type BackgroundPainter = Rc<dyn Fn(Component, &mut Graphics2D)>;

/// Button that paints only an arrow.
pub struct FlatArrowButtonUI {
    pub direction: Cell<i32>,
    pub style: RefCell<ArrowStyle>,
    pub arrow_width: Cell<i32>,
    pub arrow_thickness: Cell<f32>,
    pub x_offset: Cell<f32>,
    pub y_offset: Cell<f32>,
    pub round_border_auto_x_offset: Cell<bool>,
    /// overrides the default size (16x16)
    pub size: RefCell<Option<Rc<dyn Fn() -> Dimension>>>,
    pub on_press: RefCell<Option<PressListener>>,
    pub background_painter: RefCell<Option<BackgroundPainter>>,
    /// Additional hover and pressed state.
    pub extra_state: RefCell<Option<Rc<dyn Fn(Component) -> (bool, bool)>>>,
    /// Overrides the arrow color if it returns a color.
    pub color_override: RefCell<Option<Rc<dyn Fn(Component) -> Option<Color>>>>,
    /// Paints an up and a down arrow (mac style combo boxes).
    pub double_arrow: Cell<bool>,
    pub hover: Cell<bool>,
    pub pressed: Cell<bool>,
}

pub const DEFAULT_ARROW_WIDTH: i32 = 9;

impl FlatArrowButtonUI {
    pub fn new(direction: i32, style: ArrowStyle) -> FlatArrowButtonUI {
        FlatArrowButtonUI {
            direction: Cell::new(direction),
            style: RefCell::new(style),
            arrow_width: Cell::new(DEFAULT_ARROW_WIDTH),
            arrow_thickness: Cell::new(1.0),
            x_offset: Cell::new(0.0),
            y_offset: Cell::new(0.0),
            round_border_auto_x_offset: Cell::new(true),
            size: RefCell::new(None),
            on_press: RefCell::new(None),
            background_painter: RefCell::new(None),
            extra_state: RefCell::new(None),
            color_override: RefCell::new(None),
            double_arrow: Cell::new(false),
            hover: Cell::new(false),
            pressed: Cell::new(false),
        }
    }

    /// Creates the component for this delegate.
    pub fn into_component(self) -> Component {
        let c = Component::new_raw(Kind::ArrowButton);
        c.set_ui(Some(Rc::new(self)));
        c
    }

    /// Hover and pressed state.
    fn state(&self, c: Component) -> (bool, bool) {
        let f = self.extra_state.borrow().clone();
        let (h, p) = f.map(|f| f(c)).unwrap_or_default();
        (h || self.hover.get(), p || self.pressed.get())
    }

    fn arrow_color(&self, c: Component) -> Option<Color> {
        let o = self.color_override.borrow().clone();
        if let Some(col) = o.and_then(|f| f(c)) {
            return Some(col);
        }
        let (hover, pressed) = self.state(c);
        let s = self.style.borrow();
        let fg = if !c.is_enabled() {
            s.disabled_foreground.as_ref()
        } else if s.pressed_foreground.is_some() && pressed {
            s.pressed_foreground.as_ref()
        } else if s.hover_foreground.is_some() && hover {
            s.hover_foreground.as_ref()
        } else {
            s.foreground.as_ref()
        };
        fuu::derive_color(fg, s.foreground.as_ref().map(|c| c.color))
    }
}

/// Modifies the delegate of an arrow button.
pub fn with_arrow<R>(c: Component, f: impl FnOnce(&FlatArrowButtonUI) -> R) -> Option<R> {
    with_ui::<FlatArrowButtonUI, R>(c, f)
}

impl ComponentUI for FlatArrowButtonUI {
    fn update(&self, g: &mut Graphics2D, c: Component) {
        self.paint(g, c);
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let old = fuu::set_rendering_hints(g);
        // paint hover or pressed background
        if c.is_enabled() {
            let (hover, pressed) = self.state(c);
            let s = self.style.borrow();
            let bg = if s.pressed_background.is_some() && pressed {
                s.pressed_background.clone()
            } else if s.hover_background.is_some() && hover {
                s.hover_background.clone()
            } else {
                None
            };
            drop(s);
            if let Some(bg) = fuu::derive_color(bg.as_ref(), c.parent().and_then(|p| p.background())) {
                g.set_color(bg);
                let p = self.background_painter.borrow().clone();
                match p {
                    Some(p) => p(c, g),
                    None => g.fill_rect(0, 0, c.width(), c.height()),
                }
            }
        }
        // paint arrow
        if let Some(col) = self.arrow_color(c) {
            g.set_color(col);
            let dir = self.direction.get();
            let mut x = 0;
            // move arrow for round borders
            if self.round_border_auto_x_offset.get() && (dir == NORTH || dir == SOUTH) {
                if let Some(p) = c.parent() {
                    if fuu::has_round_border(p) {
                        x -= scale(if p.is_left_to_right() { 1 } else { -1 });
                    }
                }
            }
            let chevron = fuu::is_chevron(self.style.borrow().arrow_type.as_deref());
            let (aw, t, xo, yo) = (self.arrow_width.get(), self.arrow_thickness.get(), self.x_offset.get(), self.y_offset.get());
            if self.double_arrow.get() {
                // for style "mac", paint up and down arrow
                let (w, height) = (c.width(), c.height());
                let h = java_round(height as f32 / 2.0);
                fuu::paint_arrow(g, 0, 0, w, h, NORTH, chevron, aw, t, xo, yo + 1.25);
                fuu::paint_arrow(g, 0, height - h, w, h, SOUTH, chevron, aw, t, xo, yo - 1.25);
            } else {
                fuu::paint_arrow(g, x, 0, c.width(), c.height(), dir, chevron, aw, t, xo, yo);
            }
        }
        fuu::reset_rendering_hints(g, old);
    }

    fn preferred_size(&self, _c: Component) -> Option<Dimension> {
        if let Some(f) = self.size.borrow().as_ref() {
            return Some(f());
        }
        Some(Dimension::new(scale(16), scale(16)))
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(scale(5), scale(5)))
    }

    fn handle_event(&self, c: Component, e: &Event) -> bool {
        let Event::Mouse(m) = e else { return false };
        match m.kind {
            MouseEventKind::Entered => {
                self.hover.set(true);
                c.repaint();
            }
            MouseEventKind::Exited => {
                self.hover.set(false);
                c.repaint();
            }
            MouseEventKind::Pressed | MouseEventKind::Released if m.is_left() => {
                let p = m.kind == MouseEventKind::Pressed;
                if p && !c.is_enabled() {
                    return true;
                }
                self.pressed.set(p);
                c.repaint();
                let l = self.on_press.borrow().clone();
                if let Some(l) = l {
                    l(c, p);
                }
                if !p && c.contains(m.x, m.y) {
                    c.fire(ListenerKind::Action);
                }
                return true;
            }
            MouseEventKind::Dragged | MouseEventKind::Clicked => return true,
            _ => {}
        }
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
