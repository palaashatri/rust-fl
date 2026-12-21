//! Input events (replacement for `java.awt.event.*`).

use crate::ui::component::Component;
use crate::util::geom::Point;

/// Modifier bits (same as [`crate::laf::input_maps::KeyStroke`]).
pub mod modifiers {
    pub const SHIFT: u32 = 1;
    pub const CTRL: u32 = 2;
    pub const META: u32 = 4;
    pub const ALT: u32 = 8;
    pub const ALT_GRAPH: u32 = 32;
    pub const BUTTON1: u32 = 1 << 10;
    pub const BUTTON2: u32 = 1 << 11;
    pub const BUTTON3: u32 = 1 << 12;
}

thread_local! {
    static MOUSE_LOCATION: std::cell::Cell<Option<(Component, Point)>> = const { std::cell::Cell::new(None) };
}

/// Sets the last known location of the mouse (window and location relative to it).
pub fn set_mouse_location(l: Option<(Component, Point)>) {
    MOUSE_LOCATION.with(|m| m.set(l));
}
pub fn mouse_location() -> Option<(Component, Point)> {
    MOUSE_LOCATION.with(|m| m.get()).filter(|(c, _)| c.is_alive())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    None,
    Left,
    Middle,
    Right,
    Back,
    Forward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseEventKind {
    Pressed,
    Released,
    Clicked,
    Moved,
    Dragged,
    Entered,
    Exited,
}

#[derive(Clone, Debug)]
pub struct MouseEvent {
    pub kind: MouseEventKind,
    /// position in the coordinates of the component that receives the event
    pub x: i32,
    pub y: i32,
    /// position in window (root) coordinates
    pub window_x: i32,
    pub window_y: i32,
    pub button: MouseButton,
    pub modifiers: u32,
    pub click_count: i32,
    pub popup_trigger: bool,
}

impl MouseEvent {
    pub fn point(&self) -> Point {
        Point::new(self.x, self.y)
    }
    pub fn is_shift_down(&self) -> bool {
        self.modifiers & modifiers::SHIFT != 0
    }
    pub fn is_control_down(&self) -> bool {
        self.modifiers & modifiers::CTRL != 0
    }
    pub fn is_alt_down(&self) -> bool {
        self.modifiers & modifiers::ALT != 0
    }
    pub fn is_meta_down(&self) -> bool {
        self.modifiers & modifiers::META != 0
    }
    /// `SwingUtilities.isLeftMouseButton`
    pub fn is_left(&self) -> bool {
        self.button == MouseButton::Left || (self.kind == MouseEventKind::Dragged && self.modifiers & modifiers::BUTTON1 != 0)
    }
    /// Event translated to child coordinates.
    pub fn translated(&self, dx: i32, dy: i32) -> MouseEvent {
        let mut e = self.clone();
        e.x += dx;
        e.y += dy;
        e
    }
}

#[derive(Clone, Debug)]
pub struct MouseWheelEvent {
    pub x: i32,
    pub y: i32,
    pub modifiers: u32,
    /// scroll amount in "units" (positive = down/right)
    pub delta_x: f64,
    pub delta_y: f64,
    /// `true` if delta is in pixels (precise touchpad scrolling)
    pub precise: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEventKind {
    Pressed,
    Released,
    Typed,
}

#[derive(Clone, Debug)]
pub struct KeyEvent {
    pub kind: KeyEventKind,
    /// key name as used in key strokes (e.g. `A`, `ENTER`, `LEFT`, `F1`)
    pub key: String,
    /// typed character for `Typed` events
    pub ch: Option<char>,
    pub modifiers: u32,
    pub consumed: bool,
}

impl KeyEvent {
    pub fn key_stroke(&self) -> crate::laf::input_maps::KeyStroke {
        crate::laf::input_maps::KeyStroke {
            modifiers: self.modifiers & 0x3f,
            key: self.key.clone(),
            on_release: self.kind == KeyEventKind::Released,
            typed: if self.kind == KeyEventKind::Typed { self.ch } else { None },
        }
    }
}

#[derive(Clone, Debug)]
pub struct FocusEvent {
    pub gained: bool,
    pub temporary: bool,
    pub opposite: Option<Component>,
}

/// All events dispatched to components.
#[derive(Clone, Debug)]
pub enum Event {
    Mouse(MouseEvent),
    Wheel(MouseWheelEvent),
    Key(KeyEvent),
    Focus(FocusEvent),
    /// Timer tick for animations (`Animator`); the value is the timer id.
    Timer(u64),
    /// Action performed (e.g. button click); string is the action command.
    Action(String),
}
