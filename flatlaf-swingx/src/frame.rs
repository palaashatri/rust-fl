//! Window with tool bar and status bar (`JXFrame` and `JXRootPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::{button, input, window};
use flatlaf::ui::component::Cursor;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind};
use flatlaf::ui::timer::Timer;
use flatlaf::{Component, Rectangle};

use crate::status_bar::JXStatusBar;
use crate::utilities::point_for_staggering;

struct RootData {
    content: Cell<Component>,
    tool_bar: Cell<Option<Component>>,
    status_bar: RefCell<Option<JXStatusBar>>,
    cancel_button: Cell<Option<Component>>,
}

component_type! {
    /// The content of a window (`JXRootPane`): a tool bar at the top, a status bar at the bottom,
    /// and a component between them.
    JXRootPane, RootData
}

impl JXRootPane {
    /// Uses the pane as content of a window, whose content pane is then between the bars.
    pub fn new(w: Component) -> JXRootPane {
        let content = window::content_pane(w);
        let c = Component::panel(BorderLayout::new(0, 0));
        window::set_content_pane(w, c);
        c.add_with(content, "Center");
        let p = JXRootPane::attach(c, RootData { content: Cell::new(content), tool_bar: Cell::default(), status_bar: RefCell::default(), cancel_button: Cell::default() });
        flatlaf::ui::add_event_handler(w, Rc::new(move |_, e| p_cancel(c, e)));
        p
    }
    pub fn content_pane(&self) -> Component {
        self.data.content.get()
    }
    pub fn set_content_pane(&self, content: Component) {
        self.component.remove(self.data.content.replace(content));
        self.component.add_with(content, "Center");
        self.component.revalidate();
    }
    pub fn tool_bar(&self) -> Option<Component> {
        self.data.tool_bar.get()
    }
    pub fn set_tool_bar(&self, b: Option<Component>) {
        if let Some(old) = self.data.tool_bar.replace(b) {
            self.component.remove(old);
        }
        if let Some(b) = b {
            self.component.add_with(b, "North");
        }
        self.component.revalidate();
    }
    pub fn status_bar(&self) -> Option<JXStatusBar> {
        self.data.status_bar.borrow().clone()
    }
    pub fn set_status_bar(&self, b: Option<JXStatusBar>) {
        let new = b.as_ref().map(|b| b.component());
        if let Some(old) = self.data.status_bar.replace(b) {
            self.component.remove(old.component());
        }
        if let Some(b) = new {
            self.component.add_with(b, "South");
        }
        self.component.revalidate();
    }
    pub fn cancel_button(&self) -> Option<Component> {
        self.data.cancel_button.get()
    }
    /// Sets the button that is clicked if the user presses Escape.
    pub fn set_cancel_button(&self, b: Option<Component>) {
        self.data.cancel_button.set(b);
    }
}

fn p_cancel(root: Component, e: &Event) -> bool {
    match e {
        Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key == "ESCAPE" && k.modifiers & 0x3f == 0 => {
            let b = JXRootPane::of(root).and_then(|p| p.cancel_button()).filter(|b| b.is_alive() && b.is_enabled() && b.is_showing());
            if let Some(b) = b {
                b.do_click();
            }
            b.is_some()
        }
        _ => false,
    }
}

/// Location of a [`JXFrame`] when it is shown (`JXFrame.StartPosition`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartPosition {
    CenterInScreen,
    /// Beside of the last window.
    Staggered,
    /// The application sets the location.
    Manual,
}

type KeyPreview = Rc<dyn Fn(&KeyEvent) -> bool>;

struct FrameData {
    root: JXRootPane,
    start_position: Cell<StartPosition>,
    wait_pane: Cell<Option<Component>>,
    default_glass: Component,
    waiting: Cell<bool>,
    wait_cursor: Cell<bool>,
    wait_pane_visible: Cell<bool>,
    idle: Cell<bool>,
    idle_threshold: Cell<u64>,
    idle_timer: Timer,
    idle_listeners: RefCell<Vec<Rc<dyn Fn(bool)>>>,
    key_preview: RefCell<Option<KeyPreview>>,
    listener: Cell<u64>,
}

component_type! {
    /// A frame with tool bar, status bar, cancel button, support for long running operations, and
    /// which can detect that the user does nothing (`JXFrame`).
    JXFrame, FrameData
}

impl JXFrame {
    pub fn new(title: &str) -> JXFrame {
        let w = window::frame(title);
        let data = FrameData {
            root: JXRootPane::new(w),
            start_position: Cell::new(StartPosition::Manual),
            wait_pane: Cell::default(),
            default_glass: window::glass_pane(w),
            waiting: Cell::default(),
            wait_cursor: Cell::default(),
            wait_pane_visible: Cell::default(),
            idle: Cell::default(),
            idle_threshold: Cell::default(),
            idle_timer: Timer::default(),
            idle_listeners: RefCell::default(),
            key_preview: RefCell::default(),
            listener: Cell::default(),
        };
        let f = JXFrame::attach(w, data);
        let id = input::add_event_listener(move |x, e| match JXFrame::of(w).filter(|_| x == w) {
            Some(f) => f.preview_event(e),
            None => false,
        });
        f.data.listener.set(id);
        w.on_dispose(move || input::remove_event_listener(id));
        f
    }
    fn preview_event(&self, e: &Event) -> bool {
        self.set_idle(false);
        let f = self.data.key_preview.borrow().clone();
        match (e, f) {
            (Event::Key(k), Some(f)) => f(k),
            _ => false,
        }
    }

    pub fn root_pane(&self) -> JXRootPane {
        self.data.root.clone()
    }
    pub fn content_pane(&self) -> Component {
        self.data.root.content_pane()
    }
    pub fn set_tool_bar(&self, b: Option<Component>) {
        self.data.root.set_tool_bar(b);
    }
    pub fn set_status_bar(&self, b: Option<JXStatusBar>) {
        self.data.root.set_status_bar(b);
    }
    /// Sets the button that is clicked if the user presses Escape.
    pub fn set_cancel_button(&self, b: Option<Component>) {
        self.data.root.set_cancel_button(b);
    }
    /// Sets the button that is clicked if the user presses Enter.
    pub fn set_default_button(&self, b: Option<Component>) {
        if let Some(rp) = window::root_pane(self.component) {
            button::set_default_button(rp, b);
        }
    }
    /// The function gets key events before the focused component, and returns whether it has consumed the event.
    pub fn set_key_preview(&self, f: Option<impl Fn(&KeyEvent) -> bool + 'static>) {
        *self.data.key_preview.borrow_mut() = f.map(|f| Rc::new(f) as KeyPreview);
    }
    pub fn start_position(&self) -> StartPosition {
        self.data.start_position.get()
    }
    pub fn set_start_position(&self, p: StartPosition) {
        self.data.start_position.set(p);
    }
    /// Shows the frame at its start position.
    pub fn show(&self) {
        let w = self.component;
        match self.start_position() {
            StartPosition::CenterInScreen => window::set_location_relative_to(w, None),
            StartPosition::Staggered => {
                let p = point_for_staggering(w);
                w.set_bounds(Rectangle::new(p.x, p.y, w.width(), w.height()));
            }
            StartPosition::Manual => {}
        }
        window::show(w);
    }

    //---- waiting ----

    pub fn is_waiting(&self) -> bool {
        self.data.waiting.get()
    }
    /// Shows or hides wait cursor and wait pane.
    pub fn set_waiting(&self, v: bool) {
        self.data.waiting.set(v);
        self.set_wait_pane_visible(v);
        self.set_wait_cursor_visible(v);
    }
    pub fn is_wait_cursor_visible(&self) -> bool {
        self.data.wait_cursor.get()
    }
    pub fn set_wait_cursor_visible(&self, v: bool) {
        self.data.wait_cursor.set(v);
        let cursor = if v { Cursor::Wait } else { Cursor::Default };
        self.component.set_cursor(cursor);
        if let Some(p) = self.data.wait_pane.get() {
            p.set_cursor(cursor);
        }
    }
    pub fn wait_pane(&self) -> Option<Component> {
        self.data.wait_pane.get()
    }
    /// Sets the component that covers the frame while waiting.
    pub fn set_wait_pane(&self, c: Option<Component>) {
        self.data.wait_pane.set(c);
        window::set_glass_pane(self.component, c.unwrap_or(self.data.default_glass));
        self.set_wait_pane_visible(self.is_wait_pane_visible());
    }
    pub fn is_wait_pane_visible(&self) -> bool {
        self.data.wait_pane_visible.get()
    }
    pub fn set_wait_pane_visible(&self, v: bool) {
        self.data.wait_pane_visible.set(v);
        if let Some(p) = self.data.wait_pane.get() {
            p.set_visible(v);
        }
    }

    //---- idle ----

    /// Whether the user has done nothing in the frame for a while.
    pub fn is_idle(&self) -> bool {
        self.data.idle.get()
    }
    /// Changes the state, e.g. to restart the time at the end of an operation.
    pub fn set_idle(&self, v: bool) {
        let d = &self.data;
        if !v {
            self.restart_idle_timer();
        }
        if d.idle.replace(v) != v {
            let l = d.idle_listeners.borrow().clone();
            l.iter().for_each(|f| f(v));
        }
    }
    pub fn idle_threshold(&self) -> u64 {
        self.data.idle_threshold.get()
    }
    /// Time in milliseconds without input after which the frame is idle; zero for never.
    pub fn set_idle_threshold(&self, ms: u64) {
        self.data.idle_threshold.set(ms);
        self.set_idle(false);
    }
    pub fn on_idle_change(&self, f: impl Fn(bool) + 'static) {
        self.data.idle_listeners.borrow_mut().push(Rc::new(f));
    }
    fn restart_idle_timer(&self) {
        let d = &self.data;
        d.idle_timer.stop();
        let ms = d.idle_threshold.get();
        if ms > 0 {
            let c = self.component;
            d.idle_timer.start(ms, None, move || {
                if let Some(f) = JXFrame::of(c) {
                    f.set_idle(true);
                }
            });
        }
    }
}
