//! Dispatches user input of windows to components
//! (replaces `LightweightDispatcher`, `KeyboardFocusManager`, `KeyboardManager` and `MouseGrabber`).
//!
//! The windowing layer passes raw mouse and key events of a window to the functions
//! in this module. All locations are relative to the window (in user space units).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::{button, dnd, internal_frame, menu, tabbed_pane, tooltip, window};
use crate::laf::input_maps;
use crate::ui::component::{Component, Cursor, Kind};
use crate::ui::event::{self, modifiers, Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind, MouseWheelEvent};
use crate::ui::flat::{root_pane, title_pane};
use crate::ui::{dispatch_event, focus, popup};
use crate::util::geom::Point;
use crate::util::system_info;

/// Maximum time between two clicks of a double-click.
const MULTI_CLICK_TIME: Duration = Duration::from_millis(500);
/// Maximum mouse movement between press and release of a click.
const CLICK_DISTANCE: i32 = 4;

#[derive(Clone, Copy)]
struct LastClick {
    window: Component,
    button: MouseButton,
    location: Point,
    time: Instant,
    count: i32,
}

#[derive(Default)]
struct State {
    /// component that has received the last "entered" event
    over: Cell<Option<Component>>,
    /// component that receives drag and release events, and the button that was pressed first
    pressed: Cell<Option<(Component, MouseButton)>>,
    /// `true` if the mouse was moved too far for a click
    dragged: Cell<bool>,
    /// pressed mouse buttons (modifier bits)
    buttons: Cell<u32>,
    last_click: Cell<Option<LastClick>>,
    default_button: Cell<Option<Component>>,
    /// last mouse move event that was ignored
    ignored_move: RefCell<Option<(Component, Point, u32)>>,
    /// `true` while a dialog of the operating system is shown
    input_blocked: Cell<bool>,
}

thread_local! {
    static STATE: State = State::default();
}

fn alive(c: Option<Component>) -> Option<Component> {
    c.filter(|c| c.is_alive())
}
fn button_mask(b: MouseButton) -> u32 {
    match b {
        MouseButton::Left => modifiers::BUTTON1,
        MouseButton::Middle => modifiers::BUTTON2,
        MouseButton::Right => modifiers::BUTTON3,
        _ => 0,
    }
}

//---- global event listeners ----

/// Listener for events of all windows, see [`add_event_listener`].
pub type EventListener = Rc<dyn Fn(Component, &Event) -> bool>;

thread_local! {
    static LISTENERS: RefCell<Vec<(u64, EventListener)>> = const { RefCell::new(Vec::new()) };
    static LISTENER_ID: Cell<u64> = const { Cell::new(0) };
}

/// Adds a listener that receives all mouse, mouse wheel and key events of all windows before they
/// are dispatched to components (like `Toolkit.addAWTEventListener()`).
///
/// It is invoked with the window and the event, where the location of the mouse
/// is relative to the window. Events are not dispatched if the listener returns `true`.
/// Returns an ID for [`remove_event_listener`].
pub fn add_event_listener(l: impl Fn(Component, &Event) -> bool + 'static) -> u64 {
    let id = LISTENER_ID.get() + 1;
    LISTENER_ID.set(id);
    LISTENERS.with(|v| v.borrow_mut().push((id, Rc::new(l))));
    id
}
pub fn remove_event_listener(id: u64) {
    LISTENERS.with(|v| v.borrow_mut().retain(|l| l.0 != id));
}
/// Returns `true` if a listener has consumed the event.
fn notify_listeners(w: Component, e: impl FnOnce() -> Event) -> bool {
    let listeners = LISTENERS.with(|v| v.borrow().clone());
    if listeners.is_empty() {
        return false;
    }
    let e = e();
    listeners.iter().fold(false, |consumed, (_, l)| l(w, &e) || consumed)
}
fn window_mouse_event(kind: MouseEventKind, button: MouseButton, p: Point, mods: u32) -> Event {
    Event::Mouse(MouseEvent { kind, x: p.x, y: p.y, window_x: p.x, window_y: p.y, button, modifiers: mods, click_count: 0, popup_trigger: false })
}

/// The component that receives mouse events at a location of the window.
pub fn mouse_target(w: Component, p: Point) -> Option<Component> {
    if let Some(popup) = popup::popup_at(w, p.x, p.y) {
        let b = popup.bounds();
        let c = popup.contents();
        // events in popups are never dispatched to components below the popup
        return crate::ui::mouse_target(c, p.x - b.x, p.y - b.y).or(Some(c));
    }
    let target = crate::ui::mouse_target(w, p.x, p.y);
    // if the content is extended into the title bar, then empty areas of
    // the content are used to move the window
    if let Some(t) = window::root_pane(w).filter(|rp| root_pane::is_full_window_content(*rp)).and_then(root_pane::title_pane) {
        let l = t.mouse_layer.location_in_root();
        let in_title_pane = target.is_some_and(|c| t.component == c || t.component.is_ancestor_of(c));
        if t.mouse_layer.is_visible()
            && !in_title_pane
            && t.mouse_layer.local_bounds().contains(p.x - l.x, p.y - l.y)
            && title_pane::is_title_bar_caption_at(w, p.x, p.y, Some(t.mouse_layer))
        {
            return Some(t.mouse_layer);
        }
    }
    target
}

fn local(c: Component, p: Point) -> Point {
    let o = popup::to_window(c, Point::new(0, 0));
    Point::new(p.x - o.x, p.y - o.y)
}

fn send(c: Component, kind: MouseEventKind, button: MouseButton, p: Point, mods: u32, click_count: i32, popup_trigger: bool) -> Option<MouseEvent> {
    if !c.is_alive() {
        return None;
    }
    let l = local(c, p);
    let e = MouseEvent { kind, x: l.x, y: l.y, window_x: p.x, window_y: p.y, button, modifiers: mods, click_count, popup_trigger };
    dispatch_event(c, &Event::Mouse(e.clone()));
    Some(e)
}

/// Sends "entered" and "exited" events.
fn update_over(s: &State, target: Option<Component>, p: Point, mods: u32) {
    let old = s.over.get();
    if old == target {
        return;
    }
    s.over.set(target);
    if let Some(c) = alive(old) {
        send(c, MouseEventKind::Exited, MouseButton::None, p, mods, 0, false);
    }
    if let Some(c) = alive(target) {
        send(c, MouseEventKind::Entered, MouseButton::None, p, mods, 0, false);
    }
}

/// Ignores all mouse and keyboard input, e.g. while a dialog of the operating system is shown.
pub fn set_input_blocked(blocked: bool) {
    STATE.with(|s| s.input_blocked.set(blocked));
}
fn blocked(w: Component) -> bool {
    if STATE.with(|s| s.input_blocked.get()) {
        return true;
    }
    window::modal_blocker(w).is_some()
}

/// The mouse was moved over the window (or outside of the window while a button is pressed).
pub fn mouse_moved(w: Component, p: Point, mods: u32) {
    STATE.with(|s| {
        event::set_mouse_location(Some((w, p)));
        if blocked(w) {
            return;
        }
        let mods = mods | s.buttons.get();
        let kind = if s.buttons.get() != 0 { MouseEventKind::Dragged } else { MouseEventKind::Moved };
        if notify_listeners(w, || window_mouse_event(kind, MouseButton::None, p, mods)) {
            update_over(s, None, p, mods);
            return;
        }
        if menu::filter_mouse_move(w, p, repost_ignored_move) {
            *s.ignored_move.borrow_mut() = Some((w, p, mods));
            return;
        }
        s.ignored_move.replace(None);
        let target = mouse_target(w, p);
        if let Some((c, _)) = s.pressed.get().filter(|(c, _)| c.is_alive()) {
            if let Some(l) = s.last_click.get().filter(|l| (l.location.x - p.x).abs() > CLICK_DISTANCE || (l.location.y - p.y).abs() > CLICK_DISTANCE) {
                s.dragged.set(true);
                s.last_click.set(Some(LastClick { count: 0, ..l }));
            }
            if dnd::mouse_dragged(w, p, mods) {
                return;
            }
            update_over(s, target.filter(|t| *t == c), p, mods);
            send(c, MouseEventKind::Dragged, MouseButton::None, p, mods, 0, false);
            return;
        }
        update_over(s, target, p, mods);
        if let Some(c) = alive(target) {
            send(c, MouseEventKind::Moved, MouseButton::None, p, mods, 0, false);
            if c.is_alive() {
                let l = local(c, p);
                tooltip::mouse_moved(Some(c), l.x, l.y);
            }
        } else {
            tooltip::mouse_moved(None, 0, 0);
        }
    })
}

fn repost_ignored_move() {
    let e = STATE.with(|s| s.ignored_move.replace(None));
    if let Some((w, p, mods)) = e.filter(|e| e.0.is_alive()) {
        mouse_moved(w, p, mods);
    }
}

/// The mouse has left the window.
pub fn mouse_left(w: Component) {
    STATE.with(|s| {
        if s.pressed.get().is_none() {
            let p = event::mouse_location().map(|l| l.1).unwrap_or_default();
            event::set_mouse_location(None);
            update_over(s, None, p, 0);
            tooltip::mouse_moved(None, 0, 0);
        }
        let _ = w;
    })
}

thread_local! {
    static MODIFIERS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Modifiers of the last key or mouse button event.
pub fn current_modifiers() -> u32 {
    MODIFIERS.get()
}

/// Names of the modifier keys that were pressed in the last event, e.g. `Ctrl+Shift`.
pub fn current_modifiers_text() -> String {
    let m = current_modifiers();
    let names = [(modifiers::META, "Meta"), (modifiers::CTRL, "Ctrl"), (modifiers::ALT, "Alt"), (modifiers::SHIFT, "Shift"), (modifiers::ALT_GRAPH, "Alt Graph")];
    names.iter().filter(|(k, _)| m & k != 0).map(|(_, n)| *n).collect::<Vec<_>>().join("+")
}

/// A mouse button was pressed.
pub fn mouse_pressed(w: Component, p: Point, b: MouseButton, mods: u32) {
    mouse_pressed_at(w, p, b, mods, Instant::now());
}

/// Same as [`mouse_pressed`] for an event that has occurred at the given time.
pub fn mouse_pressed_at(w: Component, p: Point, b: MouseButton, mods: u32, time: Instant) {
    MODIFIERS.set(mods);
    STATE.with(|s| {
        event::set_mouse_location(Some((w, p)));
        s.buttons.set(s.buttons.get() | button_mask(b));
        let mods = mods | s.buttons.get();
        if s.input_blocked.get() {
            return;
        }
        if let Some(d) = window::modal_blocker(w) {
            if let Some(h) = window::host() {
                h.window_to_front(d);
            }
            return;
        }
        tooltip::cancel();
        if notify_listeners(w, || window_mouse_event(MouseEventKind::Pressed, b, p, mods)) {
            return;
        }
        let target = mouse_target(w, p);

        let count = match s.last_click.get() {
            Some(l)
                if l.window == w
                    && l.button == b
                    && time.saturating_duration_since(l.time) <= MULTI_CLICK_TIME
                    && (l.location.x - p.x).abs() <= CLICK_DISTANCE
                    && (l.location.y - p.y).abs() <= CLICK_DISTANCE =>
            {
                l.count + 1
            }
            _ => 1,
        };
        s.last_click.set(Some(LastClick { window: w, button: b, location: p, time, count }));
        s.dragged.set(false);

        if menu::mouse_pressed(target) {
            return;
        }
        // component may have been removed when popups were closed
        let target = if target.is_some_and(|t| !t.is_alive() || !t.is_showing()) { mouse_target(w, p) } else { target };
        let Some(c) = target else { return };
        internal_frame::mouse_pressed(c);
        if !c.is_alive() {
            return;
        }
        update_over(s, Some(c), p, mods);
        if alive(s.pressed.get().map(|p| p.0)).is_none() {
            s.pressed.set(Some((c, b)));
        }
        let c = s.pressed.get().map(|p| p.0).unwrap_or(c);
        let trigger = b == MouseButton::Right && !system_info::is_windows() || is_mac_popup_trigger(b, mods);
        let l = local(c, p);
        let e = MouseEvent { kind: MouseEventKind::Pressed, x: l.x, y: l.y, window_x: p.x, window_y: p.y, button: b, modifiers: mods, click_count: count, popup_trigger: trigger };
        if !trigger && dnd::mouse_pressed(c, &e) {
            return;
        }
        if let Some(e) = send(c, MouseEventKind::Pressed, b, p, mods, count, trigger) {
            if c.is_alive() {
                menu::process_popup_trigger(c, &e);
            }
        }
    })
}

fn is_mac_popup_trigger(b: MouseButton, mods: u32) -> bool {
    system_info::is_macos() && b == MouseButton::Left && mods & modifiers::CTRL != 0
}

/// A mouse button was released.
pub fn mouse_released(w: Component, p: Point, b: MouseButton, mods: u32) {
    MODIFIERS.set(mods);
    STATE.with(|s| {
        event::set_mouse_location(Some((w, p)));
        s.buttons.set(s.buttons.get() & !button_mask(b));
        let mods = mods | s.buttons.get();
        notify_listeners(w, || window_mouse_event(MouseEventKind::Released, b, p, mods));
        let Some((c, first)) = s.pressed.get() else { return };
        if first == b || s.buttons.get() == 0 {
            s.pressed.set(None);
        }
        let count = s.last_click.get().map(|l| l.count).unwrap_or(0).max(1);
        let mut dropped = false;
        if b == MouseButton::Left {
            match dnd::mouse_released(w, p, mods) {
                dnd::Released::Click(c, Some(e)) if c.is_alive() => {
                    dispatch_event(c, &Event::Mouse(e));
                }
                dnd::Released::Dropped => dropped = true,
                _ => {}
            }
        }
        if !dropped && c.is_alive() && !blocked(w) {
            let trigger = b == MouseButton::Right && system_info::is_windows();
            let e = send(c, MouseEventKind::Released, b, p, mods, count, trigger);
            if !s.dragged.get() && c.is_alive() {
                send(c, MouseEventKind::Clicked, b, p, mods, count, false);
            }
            if let Some(e) = e.filter(|_| c.is_alive()) {
                menu::process_popup_trigger(c, &e);
            }
        }
        // component under mouse may have changed
        if s.pressed.get().is_none() && w.is_alive() && !blocked(w) {
            let over = mouse_target(w, p);
            update_over(s, over, p, mods);
        }
    })
}

/// The mouse wheel was turned. Positive values scroll down or to the right.
pub fn mouse_wheel(w: Component, p: Point, delta_x: f64, delta_y: f64, precise: bool, mods: u32) -> bool {
    if blocked(w) {
        return false;
    }
    if notify_listeners(w, || Event::Wheel(MouseWheelEvent { x: p.x, y: p.y, modifiers: mods, delta_x, delta_y, precise })) {
        return true;
    }
    let mut c = popup::component_at(w, p.x, p.y);
    tooltip::cancel();
    if let Some(c) = c {
        let e = MouseWheelEvent { x: 0, y: 0, modifiers: mods, delta_x, delta_y, precise };
        if menu::handle_wheel(c, &e) {
            return true;
        }
    }
    while let Some(x) = c {
        let l = local(x, p);
        let e = MouseWheelEvent { x: l.x, y: l.y, modifiers: mods, delta_x, delta_y, precise };
        if x.is_enabled() && dispatch_event(x, &Event::Wheel(e)) {
            // content was scrolled below the mouse
            STATE.with(|s| {
                if s.pressed.get().is_none() {
                    update_over(s, mouse_target(w, p), p, mods);
                }
            });
            return true;
        }
        c = alive(Some(x)).and_then(|x| x.parent());
    }
    false
}

/// Mouse cursor for the current mouse location.
pub fn cursor(w: Component) -> Cursor {
    if let Some(c) = dnd::cursor() {
        return c;
    }
    let mut c = STATE.with(|s| alive(s.pressed.get().map(|p| p.0)).or_else(|| alive(s.over.get()))).filter(|c| popup::top_level(*c) == w);
    while let Some(x) = c {
        let cursor = x.cursor();
        if cursor != Cursor::Default {
            return cursor;
        }
        c = x.parent();
    }
    Cursor::Default
}

//---- keyboard ----

/// Dispatches a key event to the focused component and processes key bindings of
/// the window. Returns `true` if the event was consumed.
pub fn key_event(w: Component, e: &KeyEvent) -> bool {
    MODIFIERS.set(e.modifiers);
    if blocked(w) {
        return false;
    }
    if notify_listeners(w, || Event::Key(e.clone())) {
        return true;
    }
    if !w.is_alive() {
        return false;
    }
    if e.kind == KeyEventKind::Pressed {
        tooltip::cancel();
        if e.key == "ESCAPE" && dnd::cancel() {
            return true;
        }
    }
    let consumed = process_key(w, e);
    if !w.is_alive() {
        return consumed;
    }
    let mb = window::root_pane(w).and_then(window::menu_bar);
    menu::post_process_key_event(mb, e, consumed) || consumed
}

fn process_key(w: Component, e: &KeyEvent) -> bool {
    if menu::process_key_event(e) {
        return true;
    }
    let owner = focus::focus_owner().filter(|c| popup::top_level(*c) == w);
    // focused component and its ancestors
    let ev = Event::Key(e.clone());
    let mut c = owner.or(Some(w));
    while let Some(x) = c {
        let consumed = input_maps::for_ancestor(Some(x) != owner, || dispatch_event(x, &ev));
        if consumed {
            return true;
        }
        if !x.is_alive() {
            return false;
        }
        c = x.parent();
    }
    if !w.is_alive() || e.kind == KeyEventKind::Typed {
        return false;
    }

    // focus traversal
    if e.kind == KeyEventKind::Pressed && e.key == "TAB" && e.modifiers & !modifiers::SHIFT & !modifiers::CTRL == 0 {
        let forward = e.modifiers & modifiers::SHIFT == 0;
        if owner.is_some() {
            focus::focus_next(forward);
        } else {
            let cycle = focus::focus_cycle(w);
            if let Some(c) = if forward { cycle.first() } else { cycle.last() } {
                focus::request_focus(*c);
            }
        }
        return true;
    }

    if default_button_key(w, owner, e) {
        return true;
    }

    if e.kind == KeyEventKind::Pressed && input_maps::lookup_action("RootPane.ancestorInputMap", &e.key_stroke()).as_deref() == Some("postPopup") && menu::post_popup() {
        return true;
    }

    // key bindings of the internal frame or window
    let frame = owner.and_then(|o| o.ancestor_of_kind(Kind::InternalFrame));
    for root in [frame, Some(w)].into_iter().flatten() {
        if process_mnemonic(root, e) {
            return true;
        }
        if let Some(mb) = window::root_pane(root).and_then(window::menu_bar) {
            if menu::process_menu_bar_key_event(mb, e) {
                return true;
            }
        }
    }
    false
}

/// Presses the default button if Enter was pressed.
fn default_button_key(w: Component, owner: Option<Component>, e: &KeyEvent) -> bool {
    if e.key != "ENTER" {
        return false;
    }
    STATE.with(|s| {
        if e.kind == KeyEventKind::Released {
            let Some(b) = alive(s.default_button.take()) else { return false };
            button::release(b);
            return true;
        }
        if e.modifiers & !modifiers::CTRL != 0 {
            return false;
        }
        let b = owner.and_then(button::default_button_of).or_else(|| window::root_pane(w).and_then(button::default_button));
        let Some(b) = b.filter(|b| b.is_alive() && b.is_enabled() && b.is_showing()) else { return false };
        b.set_armed(true);
        b.set_pressed(true);
        s.default_button.set(Some(b));
        true
    })
}

/// Modifiers that activate mnemonics.
fn is_mnemonic_modifiers(m: u32) -> bool {
    m & 0x3f == if system_info::is_macos() { modifiers::CTRL | modifiers::ALT } else { modifiers::ALT }
}

fn process_mnemonic(root: Component, e: &KeyEvent) -> bool {
    if e.kind != KeyEventKind::Pressed || !is_mnemonic_modifiers(e.modifiers) {
        return false;
    }
    let mut ch = e.key.chars();
    let (Some(k), None) = (ch.next(), ch.next()) else { return false };
    if let Some(c) = find_mnemonic(root, k.to_ascii_uppercase() as i32) {
        match label_for(c) {
            Some(target) => {
                focus::request_focus(target);
            }
            None => {
                focus::request_focus(c);
                c.do_click();
            }
        }
        return true;
    }
    tabbed_pane::process_mnemonic(root, e)
}

/// Finds an enabled button, or a label for another component, with the given mnemonic.
fn find_mnemonic(c: Component, k: i32) -> Option<Component> {
    if !c.is_visible() {
        return None;
    }
    let kind = c.kind();
    if (kind.is_button() && !kind.is_menu_item() || kind == Kind::Label && label_for(c).is_some()) && c.is_enabled() && c.prop_int("mnemonic") == k {
        return Some(c);
    }
    c.children().into_iter().find_map(|ch| find_mnemonic(ch, k))
}

const LABEL_FOR: &str = "__flatlaf.labelFor";

fn label_for(c: Component) -> Option<Component> {
    if c.kind() != Kind::Label {
        return None;
    }
    alive(c.client_property(LABEL_FOR).as_object::<Component>().copied())
}

impl Component {
    /// The component that gets the focus if the mnemonic of this label is typed
    /// (`JLabel.setLabelFor()`).
    pub fn set_label_for(self, c: Option<Component>) {
        self.put_client_property(LABEL_FOR, c.map(|c| crate::defaults::value::Value::Object(std::rc::Rc::new(c))).unwrap_or(crate::defaults::value::Value::Null));
    }
}

//---- windows ----

/// The active window has changed.
pub fn window_activated(w: Option<Component>) {
    if w.is_none() || crate::ui::flat_ui_utils::active_window() != w {
        menu::window_deactivated();
    }
    STATE.with(|s| s.default_button.set(None));
    window::set_active(w);
}

/// The window was moved or resized by the window system; closes menus.
pub fn window_moved(w: Component) {
    if !popup::popups(w).is_empty() {
        menu::window_deactivated();
    }
}

/// Forgets pressed buttons, for example after the window system has taken over a drag operation.
pub fn cancel_drag() {
    STATE.with(|s| {
        let c = s.pressed.take();
        s.buttons.set(0);
        if let (Some((c, b)), Some((_, p))) = (c, event::mouse_location()) {
            send(c, MouseEventKind::Released, b, p, 0, 0, false);
        }
    });
}
