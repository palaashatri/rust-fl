//! Simulates user input in tests.
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind, MouseWheelEvent};
use flatlaf::ui::{dispatch_event, Component};

/// Presses a key, for example `"ctrl DOWN"`.
pub fn key(c: Component, k: &str) -> bool {
    let ks = KeyStroke::parse(k).expect("valid key stroke");
    dispatch_event(c, &Event::Key(KeyEvent { kind: KeyEventKind::Pressed, key: ks.key, ch: None, modifiers: ks.modifiers, consumed: false }))
}

/// Types a character.
pub fn typed(c: Component, ch: char) -> bool {
    dispatch_event(c, &Event::Key(KeyEvent { kind: KeyEventKind::Typed, key: String::new(), ch: Some(ch), modifiers: 0, consumed: false }))
}

/// Dispatches a mouse event at a location of the component.
pub fn mouse_ex(c: Component, kind: MouseEventKind, button: MouseButton, x: i32, y: i32, modifiers: u32, click_count: i32) -> bool {
    let l = c.location_in_root();
    let e = MouseEvent { kind, x, y, window_x: l.x + x, window_y: l.y + y, button, modifiers, click_count, popup_trigger: false };
    dispatch_event(c, &Event::Mouse(e))
}

/// Dispatches a mouse event with the left button.
pub fn mouse(c: Component, kind: MouseEventKind, x: i32, y: i32) -> bool {
    mouse_ex(c, kind, MouseButton::Left, x, y, 0, 1)
}

/// Moves to a location and clicks there.
pub fn click(c: Component, x: i32, y: i32) {
    for kind in [MouseEventKind::Moved, MouseEventKind::Pressed, MouseEventKind::Released] {
        mouse(c, kind, x, y);
    }
}

/// Turns the mouse wheel (positive values scroll down or to the right).
pub fn wheel(c: Component, x: i32, y: i32, notches: f64) -> bool {
    dispatch_event(c, &Event::Wheel(MouseWheelEvent { x, y, modifiers: 0, delta_x: 0.0, delta_y: notches, precise: false }))
}

/// All components below the given one.
pub fn descendants(c: Component) -> Vec<Component> {
    c.children().into_iter().flat_map(|c| std::iter::once(c).chain(descendants(c))).collect()
}
