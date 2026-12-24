//! Helpers that add behaviour to components: animations, auto-scrolling, auto-repeat, flashing and similar.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::{list, table, tree};
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::{Event, KeyEventKind, MouseEvent, MouseEventKind};
use flatlaf::ui::timer::Timer;
use flatlaf::ui::{add_event_handler, focus};
use flatlaf::{Component, Point, Rectangle, Value};

/// Lets a component use the font and the colors of its parent instead of those of the look and feel
/// (`NullLabel`, `NullPanel`, `NullButton` etc.), e.g. for the parts of a renderer.
/// Fonts and colors that the application sets are used.
pub fn inherit_style(c: Component) {
    fn clear(c: Component) {
        if c.font_prop().ui_resource && c.is_font_set() {
            c.set_font(None);
        }
        if c.foreground_prop().ui_resource && c.is_foreground_set() {
            c.set_foreground(None);
        }
        if c.background_prop().ui_resource && c.is_background_set() {
            c.set_background(None);
        }
    }
    clear(c);
    c.add_property_listener(Rc::new(|c, name, _, _| {
        if matches!(name, "font" | "foreground" | "background" | "UI") {
            clear(c);
        }
    }));
}

/// Invokes a function when a key is pressed, before the component gets the key (`DelegateAction.replaceAction()`).
/// If the function returns `false`, then the component handles the key as usual. Returns `false` if the key is not valid.
pub fn delegate_key(c: Component, key_stroke: &str, f: impl Fn(Component) -> bool + 'static) -> bool {
    let Some(key) = KeyStroke::parse(key_stroke) else { return false };
    add_event_handler(c, Rc::new(move |c, e| matches!(e, Event::Key(k) if k.kind == KeyEventKind::Pressed && key.matches(k)) && c.is_enabled() && f(c)));
    true
}

/// Adds an event handler that can be removed. Handlers with the same key replace each other.
fn install_handler(c: Component, key: &'static str, f: impl Fn(Component, &Event) + 'static) {
    type Handler = Rc<dyn Fn(Component, &Event)>;
    struct Slot(RefCell<Option<Handler>>);
    if let Some(s) = c.client_property(key).as_object::<Slot>() {
        *s.0.borrow_mut() = Some(Rc::new(f));
        return;
    }
    let slot = Rc::new(Slot(RefCell::new(Some(Rc::new(f)))));
    c.put_client_property(key, Value::Object(slot));
    add_event_handler(
        c,
        Rc::new(move |c, e| {
            let handler = c.client_property(key).as_object::<Slot>().and_then(|s| s.0.borrow().clone());
            if let Some(h) = handler {
                h(c, e);
            }
            false
        }),
    );
}
fn uninstall_handler(c: Component, key: &'static str) {
    install_handler(c, key, |_, _| {});
}

//---- Animator ----

/// Event of an [`Animator`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationEvent {
    Started,
    /// Number of steps and current step, which starts with zero and ends with the number of steps.
    Frame(u32, u32),
    Ended,
}

type AnimationListener = Rc<dyn Fn(Component, AnimationEvent)>;

struct AnimatorData {
    component: Component,
    initial_delay: u64,
    delay: Cell<u64>,
    total_steps: Cell<u32>,
    step: Cell<u32>,
    timer: Timer,
    listeners: RefCell<Vec<AnimationListener>>,
}

/// Runs an animation with a fixed number of steps.
#[derive(Clone)]
pub struct Animator(Rc<AnimatorData>);

impl Animator {
    /// An animation with 10 steps, 10 ms between steps and an initial delay of 50 ms.
    pub fn new(component: Component) -> Animator {
        Animator::with_steps(component, 50, 10, 10)
    }
    pub fn with_steps(component: Component, initial_delay: u64, delay: u64, total_steps: u32) -> Animator {
        Animator(Rc::new(AnimatorData { component, initial_delay, delay: Cell::new(delay), total_steps: Cell::new(total_steps), step: Cell::new(0), timer: Timer::new(), listeners: RefCell::default() }))
    }
    pub fn add_listener(&self, f: impl Fn(Component, AnimationEvent) + 'static) {
        self.0.listeners.borrow_mut().push(Rc::new(f));
    }
    fn fire(&self, e: AnimationEvent) {
        let listeners = self.0.listeners.borrow().clone();
        listeners.iter().for_each(|l| l(self.0.component, e));
    }
    pub fn delay(&self) -> u64 {
        self.0.delay.get()
    }
    /// Used by the next start.
    pub fn set_delay(&self, delay: u64) {
        self.0.delay.set(delay);
    }
    pub fn total_steps(&self) -> u32 {
        self.0.total_steps.get()
    }
    pub fn set_total_steps(&self, n: u32) {
        self.0.total_steps.set(n);
    }
    pub fn is_running(&self) -> bool {
        self.0.timer.is_running()
    }
    /// Starts the animation from the beginning.
    pub fn start(&self) {
        self.0.step.set(0);
        self.fire(AnimationEvent::Started);
        let a = Rc::downgrade(&self.0);
        self.0.timer.start(self.0.initial_delay, Some(self.0.delay.get()), move || {
            let Some(a) = a.upgrade().map(Animator) else { return };
            let (step, total) = (a.0.step.get(), a.0.total_steps.get());
            a.0.step.set(step + 1);
            a.fire(AnimationEvent::Frame(total, step));
            if step >= total {
                a.stop();
            }
        });
    }
    /// Stops the animation if it is running.
    pub fn stop(&self) {
        if self.is_running() {
            self.0.timer.stop();
            self.fire(AnimationEvent::Ended);
        }
    }
}

//---- Flashable ----

struct FlashableData {
    interval: Cell<u64>,
    on: Cell<bool>,
    timer: Timer,
    f: Box<dyn Fn(bool)>,
}

/// Invokes a function periodically to let something flash.
#[derive(Clone)]
pub struct Flashable(Rc<FlashableData>);

thread_local! {
    /// phase that is shared by all flashables with synchronized flashing, and its timer
    static FLASH: (Cell<bool>, Timer) = const { (Cell::new(false), Timer::new()) };
}

impl Flashable {
    /// The function is invoked with alternating values, and with `false` at the end.
    pub fn new(f: impl Fn(bool) + 'static) -> Flashable {
        Flashable(Rc::new(FlashableData { interval: Cell::new(500), on: Cell::new(false), timer: Timer::new(), f: Box::new(f) }))
    }
    /// Flashes the background of a component.
    pub fn background(c: Component, color: flatlaf::Color) -> Flashable {
        let old = c.background_prop();
        Flashable::new(move |on| {
            if c.is_alive() {
                if on {
                    c.set_background(Some(color));
                } else {
                    c.set_background_ex(old.value, old.ui_resource);
                }
            }
        })
    }
    /// Milliseconds between changes; default is 500.
    pub fn interval(&self) -> u64 {
        self.0.interval.get()
    }
    pub fn set_interval(&self, ms: u64) {
        self.0.interval.set(ms);
        if self.is_flashing() {
            self.start_flashing();
        }
    }
    pub fn is_flashing(&self) -> bool {
        self.0.timer.is_running()
    }
    pub fn start_flashing(&self) {
        let f = Rc::downgrade(&self.0);
        let interval = self.interval();
        self.0.timer.start(interval, Some(interval), move || {
            if let Some(d) = f.upgrade() {
                d.on.set(!d.on.get());
                (d.f)(d.on.get());
            }
        });
    }
    pub fn stop_flashing(&self) {
        self.0.timer.stop();
        self.0.on.set(false);
        (self.0.f)(false);
    }
    /// A flag that changes every 500 ms after its first use, for components that shall flash at the same time.
    pub fn is_synchronized_flash_on() -> bool {
        FLASH.with(|(on, timer)| {
            if !timer.is_running() {
                timer.start(500, Some(500), || FLASH.with(|(on, _)| on.set(!on.get())));
            }
            on.get()
        })
    }
}

//---- AutoScroll ----

/// Direction of [`AutoScroll`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

struct AutoScrollData {
    component: Component,
    vertical: bool,
    interval: Cell<u64>,
    enabled: Cell<bool>,
    direction: Cell<Option<AutoScrollDirection>>,
    timer: Timer,
    scrolling: Box<dyn Fn(AutoScrollDirection)>,
    select: Box<dyn Fn(&MouseEvent, bool)>,
}

/// Scrolls continuously while the user drags the mouse outside of a component.
#[derive(Clone)]
pub struct AutoScroll(Rc<AutoScrollData>);

impl AutoScroll {
    /// `scrolling` is invoked periodically while the mouse is dragged above or below the component
    /// (at the left or right side if `vertical` is `false`). `select` is invoked if the mouse is dragged
    /// in the component; the second parameter is `true` for events from dragging.
    pub fn install(component: Component, vertical: bool, scrolling: impl Fn(AutoScrollDirection) + 'static, select: impl Fn(&MouseEvent, bool) + 'static) -> AutoScroll {
        let a = AutoScroll(Rc::new(AutoScrollData {
            component,
            vertical,
            interval: Cell::new(100),
            enabled: Cell::new(true),
            direction: Cell::new(None),
            timer: Timer::new(),
            scrolling: Box::new(scrolling),
            select: Box::new(select),
        }));
        let h = a.clone();
        install_handler(component, "AutoScroll", move |_, e| {
            if let Event::Mouse(m) = e {
                h.handle_mouse(m);
            }
        });
        a
    }
    pub fn uninstall(&self) {
        self.stop_auto_scrolling();
        uninstall_handler(self.0.component, "AutoScroll");
    }
    /// Milliseconds between steps; default is 100.
    pub fn interval(&self) -> u64 {
        self.0.interval.get()
    }
    pub fn set_interval(&self, ms: u64) {
        self.0.interval.set(ms);
    }
    pub fn is_enabled(&self) -> bool {
        self.0.enabled.get()
    }
    pub fn set_enabled(&self, v: bool) {
        self.0.enabled.set(v);
        if !v {
            self.stop_auto_scrolling();
        }
    }
    /// The current direction, `None` if not scrolling.
    pub fn scroll_direction(&self) -> Option<AutoScrollDirection> {
        self.0.direction.get()
    }
    pub fn is_auto_scrolling(&self) -> bool {
        self.scroll_direction().is_some()
    }
    pub fn start_auto_scrolling(&self, direction: AutoScrollDirection) {
        if self.0.direction.replace(Some(direction)) == Some(direction) {
            return;
        }
        let a = Rc::downgrade(&self.0);
        self.0.timer.start(self.interval(), Some(self.interval()), move || {
            if let Some(d) = a.upgrade() {
                if let Some(direction) = d.direction.get().filter(|_| d.component.is_alive()) {
                    (d.scrolling)(direction);
                }
            }
        });
    }
    pub fn stop_auto_scrolling(&self) {
        self.0.direction.set(None);
        self.0.timer.stop();
    }
    fn handle_mouse(&self, m: &MouseEvent) {
        let d = &self.0;
        match m.kind {
            MouseEventKind::Pressed if d.enabled.get() && m.is_left() => (d.select)(m, false),
            MouseEventKind::Dragged if d.enabled.get() => {
                let r = visible_rect(d.component);
                let direction = if d.vertical {
                    if m.y < r.y {
                        Some(AutoScrollDirection::Up)
                    } else {
                        (m.y >= r.y + r.height).then_some(AutoScrollDirection::Down)
                    }
                } else if m.x < r.x {
                    Some(AutoScrollDirection::Left)
                } else {
                    (m.x >= r.x + r.width).then_some(AutoScrollDirection::Right)
                };
                match direction {
                    Some(direction) => self.start_auto_scrolling(direction),
                    None => {
                        self.stop_auto_scrolling();
                        (d.select)(m, true);
                    }
                }
            }
            MouseEventKind::Released => self.stop_auto_scrolling(),
            _ => {}
        }
    }
}

fn visible_rect(c: Component) -> Rectangle {
    flatlaf::swing::scroll::visible_rect(c)
}

//---- AutoRepeatButtonUtils ----

/// Repeats the action of a button while it is pressed (`AutoRepeatButtonUtils`).
pub mod auto_repeat {
    use super::*;

    const KEY: &str = "AutoRepeat.AutoRepeatButtonUtils";
    /// Default time between actions.
    pub const DEFAULT_DELAY: u64 = 200;
    /// Default time until the first repeated action.
    pub const DEFAULT_INITIAL_DELAY: u64 = 500;

    /// Installs with default delays.
    pub fn install(button: Component) {
        install_with_delays(button, DEFAULT_DELAY, DEFAULT_INITIAL_DELAY);
    }
    /// The button invokes its action as usual if it is released, and in addition repeatedly after
    /// `initial_delay` while it is pressed.
    pub fn install_with_delays(button: Component, delay: u64, initial_delay: u64) {
        let timer = Timer::new();
        install_handler(button, KEY, move |c, e| {
            let Event::Mouse(m) = e else { return };
            match m.kind {
                MouseEventKind::Pressed if m.is_left() && c.is_enabled() => timer.start(initial_delay, Some(delay), move || {
                    if c.is_alive() && c.is_enabled() {
                        c.fire(flatlaf::ui::component::ListenerKind::Action);
                    }
                }),
                MouseEventKind::Released | MouseEventKind::Exited => timer.stop(),
                MouseEventKind::Dragged if !Rectangle::new(0, 0, c.width(), c.height()).contains(m.x, m.y) => timer.stop(),
                _ => {}
            }
        });
    }
    pub fn uninstall(button: Component) {
        uninstall_handler(button, KEY);
    }
}

//---- SelectAllUtils ----

/// Selects all text if a text component gains the focus (`SelectAllUtils`).
pub mod select_all {
    use super::*;

    const KEY: &str = "SelectAll";

    /// Installs for text components in `c`, including `c`. If `only_once` is `true`, the text is selected
    /// only the first time.
    pub fn install(c: Component, only_once: bool) {
        if c.document().is_some() {
            let done = Cell::new(false);
            install_handler(c, KEY, move |c, e| {
                let Event::Focus(f) = e else { return };
                if f.gained && !(only_once && done.replace(true)) {
                    c.select_all();
                }
            });
        }
        for child in c.children() {
            install(child, only_once);
        }
    }
    pub fn uninstall(c: Component) {
        if c.document().is_some() {
            uninstall_handler(c, KEY);
        }
        c.children().into_iter().for_each(uninstall);
    }
}

//---- Sticky ----

/// The selection of a list, tree or table follows the mouse, like in the popup of a combo box (`Sticky`).
pub mod sticky {
    use super::*;

    const KEY: &str = "Sticky";

    pub fn install(c: Component) {
        install_handler(c, KEY, |c, e| {
            if let Event::Mouse(m) = e {
                if m.kind == MouseEventKind::Moved {
                    select_at(c, m.point());
                }
            }
        });
    }
    pub fn uninstall(c: Component) {
        uninstall_handler(c, KEY);
    }
    fn select_at(c: Component, p: Point) {
        match c.kind() {
            Kind::List => {
                if let Some(i) = list::index_at(c, p) {
                    c.set_selected_index(Some(i));
                }
            }
            Kind::Tree => {
                if let Some(row) = tree::closest_row(c, p.y) {
                    c.set_selected_rows(row, row);
                }
            }
            Kind::Table => {
                if let Some(row) = table::row_at(c, p.y) {
                    table::change_selection(c, row, table::column_at(c, p.x).unwrap_or(0), false, false);
                }
            }
            _ => {}
        }
    }
}

//---- DelayUndoManager ----

/// Undo for a text component that combines all edits with a short time between them (`DelayUndoManager`).
#[derive(Clone, Copy)]
pub struct DelayUndoManager(Component);

impl DelayUndoManager {
    /// Edits are undone together if the time between them is less than 500 ms.
    pub fn install(text: Component) -> DelayUndoManager {
        DelayUndoManager::with_delay(text, 500)
    }
    pub fn with_delay(text: Component, delay_ms: u64) -> DelayUndoManager {
        if let Some(d) = text.document() {
            d.set_undo_enabled(true);
            d.set_undo_merge_delay(Some(Duration::from_millis(delay_ms)));
        }
        DelayUndoManager(text)
    }
    /// The next edit is not combined with the previous edits.
    pub fn commit(&self) {
        if let Some(d) = self.0.document() {
            d.end_undo_merge();
        }
    }
    /// Runs a function that changes the text. The change is undone separately from the previous and next edits.
    pub fn edit_separately(&self, f: impl FnOnce()) {
        self.commit();
        f();
        self.commit();
    }
    pub fn can_undo(&self) -> bool {
        self.0.document().is_some_and(|d| d.can_undo())
    }
    pub fn can_redo(&self) -> bool {
        self.0.document().is_some_and(|d| d.can_redo())
    }
    pub fn undo(&self) {
        let position = self.0.document().and_then(|d| d.undo());
        self.move_caret(position);
    }
    pub fn redo(&self) {
        let position = self.0.document().and_then(|d| d.redo());
        self.move_caret(position);
    }
    fn move_caret(&self, position: Option<usize>) {
        if let Some(p) = position {
            self.0.set_caret_position(p);
        }
    }
    pub fn discard_all_edits(&self) {
        if let Some(d) = self.0.document() {
            d.discard_all_edits();
        }
    }
}

//---- UndoableSupport ----

type Edit = Rc<dyn Fn()>;

struct UndoStep {
    name: String,
    undo: Edit,
    redo: Edit,
}

/// Undo and redo for changes in an application (`UndoableSupport`).
#[derive(Default)]
pub struct UndoableSupport {
    done: RefCell<Vec<UndoStep>>,
    undone: RefCell<Vec<UndoStep>>,
    /// steps of the current compound edit
    compound: RefCell<Option<Vec<UndoStep>>>,
    undoing: Cell<bool>,
}

impl UndoableSupport {
    pub fn new() -> UndoableSupport {
        UndoableSupport::default()
    }
    /// Adds a change that was already made. Changes made by undo and redo are ignored.
    pub fn add_edit(&self, name: &str, undo: impl Fn() + 'static, redo: impl Fn() + 'static) {
        if self.undoing.get() {
            return;
        }
        let step = UndoStep { name: name.to_string(), undo: Rc::new(undo), redo: Rc::new(redo) };
        if let Some(c) = self.compound.borrow_mut().as_mut() {
            c.push(step);
            return;
        }
        self.undone.borrow_mut().clear();
        self.done.borrow_mut().push(step);
    }
    /// All changes until [`end_compound_edit`](Self::end_compound_edit) are undone together.
    pub fn begin_compound_edit(&self) {
        self.compound.borrow_mut().get_or_insert_default();
    }
    pub fn end_compound_edit(&self, name: &str) {
        let Some(steps) = self.compound.take().filter(|s| !s.is_empty()) else { return };
        let undo: Vec<Edit> = steps.iter().rev().map(|s| s.undo.clone()).collect();
        let redo: Vec<Edit> = steps.iter().map(|s| s.redo.clone()).collect();
        self.add_edit(name, move || undo.iter().for_each(|f| f()), move || redo.iter().for_each(|f| f()));
    }
    pub fn is_undoing_or_redoing(&self) -> bool {
        self.undoing.get()
    }
    pub fn undo_name(&self) -> Option<String> {
        self.done.borrow().last().map(|s| s.name.clone())
    }
    pub fn redo_name(&self) -> Option<String> {
        self.undone.borrow().last().map(|s| s.name.clone())
    }
    pub fn can_undo(&self) -> bool {
        !self.done.borrow().is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.undone.borrow().is_empty()
    }
    fn run(&self, from: &RefCell<Vec<UndoStep>>, to: &RefCell<Vec<UndoStep>>, f: impl Fn(&UndoStep)) {
        let step = from.borrow_mut().pop();
        if let Some(s) = step {
            self.undoing.set(true);
            f(&s);
            self.undoing.set(false);
            to.borrow_mut().push(s);
        }
    }
    pub fn undo(&self) {
        self.run(&self.done, &self.undone, |s| (s.undo)());
    }
    pub fn redo(&self) {
        self.run(&self.undone, &self.done, |s| (s.redo)());
    }
    pub fn discard_all_edits(&self) {
        self.done.borrow_mut().clear();
        self.undone.borrow_mut().clear();
    }
}

//---- SelectionModelGroup ----

/// Lists, trees and tables of which only one can have a selection at the same time (`SelectionModelGroup`).
#[derive(Clone, Default)]
pub struct SelectionGroup {
    components: Rc<RefCell<Vec<Component>>>,
    changing: Rc<Cell<bool>>,
}

impl SelectionGroup {
    pub fn new() -> SelectionGroup {
        SelectionGroup::default()
    }
    pub fn add(&self, c: Component) {
        if self.components.borrow().contains(&c) {
            return;
        }
        self.components.borrow_mut().push(c);
        let g = self.clone();
        c.on_selection(move |c| g.selection_changed(c));
    }
    pub fn remove(&self, c: Component) {
        self.components.borrow_mut().retain(|x| *x != c);
    }
    pub fn components(&self) -> Vec<Component> {
        self.components.borrow().clone()
    }
    fn selection_changed(&self, c: Component) {
        if self.changing.get() || !self.components.borrow().contains(&c) || !has_selection(c) {
            return;
        }
        self.changing.set(true);
        for x in self.components().into_iter().filter(|x| *x != c && x.is_alive() && has_selection(*x)) {
            match x.kind() {
                Kind::List => x.list_selection().clear(),
                Kind::Tree => x.clear_tree_selection(),
                Kind::Table => x.row_selection().clear(),
                _ => {}
            }
            x.repaint();
        }
        self.changing.set(false);
    }
}

fn has_selection(c: Component) -> bool {
    match c.kind() {
        Kind::List => !c.list_selection().is_empty(),
        Kind::Tree => c.selected_node().is_some(),
        Kind::Table => c.row_selection().min().is_some(),
        _ => false,
    }
}

//---- ArrowKeyNavigationSupport ----

/// Moves the focus with the arrow keys (`ArrowKeyNavigationSupport`).
pub mod arrow_key_navigation {
    use super::*;

    const KEY: &str = "ArrowKeyNavigationSupport.previousAction";
    /// The keys that are used by default.
    pub const KEYS: [&str; 4] = ["LEFT", "RIGHT", "UP", "DOWN"];

    /// The arrow keys move the focus to the nearest focusable component in `container`.
    pub fn install(container: Component) {
        install_with(container, &KEYS, |_| true);
    }
    /// Uses only the given arrow keys, and moves the focus only to components that are accepted.
    pub fn install_with(container: Component, keys: &'static [&'static str], accept: impl Fn(Component) -> bool + 'static) {
        install_handler_consuming(container, KEY, move |c, e| {
            let Event::Key(k) = e else { return false };
            if k.kind != KeyEventKind::Pressed || k.modifiers != 0 || !keys.contains(&k.key.as_str()) {
                return false;
            }
            let Some(owner) = focus::focus_owner().filter(|o| c.is_ancestor_of(*o)) else { return false };
            let next = nearest(c, owner, &k.key, &accept);
            if let Some(n) = next {
                n.request_focus();
            }
            next.is_some()
        });
    }
    pub fn uninstall(container: Component) {
        install_handler_consuming(container, KEY, |_, _| false);
    }

    type Handler = Rc<dyn Fn(Component, &Event) -> bool>;
    struct Slot(RefCell<Handler>);

    fn install_handler_consuming(c: Component, key: &'static str, f: impl Fn(Component, &Event) -> bool + 'static) {
        if let Some(s) = c.client_property(key).as_object::<Slot>() {
            *s.0.borrow_mut() = Rc::new(f);
            return;
        }
        c.put_client_property(key, Value::Object(Rc::new(Slot(RefCell::new(Rc::new(f))))));
        // key events are also sent to the ancestors of the focused component
        add_event_handler(
            c,
            Rc::new(move |c, e| {
                let h = c.client_property(key).as_object::<Slot>().map(|s| s.0.borrow().clone());
                h.is_some_and(|h| h(c, e))
            }),
        );
    }

    /// Finds the nearest component in a direction.
    fn nearest(container: Component, from: Component, key: &str, accept: &dyn Fn(Component) -> bool) -> Option<Component> {
        let center = |c: Component| {
            let p = c.location_in_root();
            (p.x + c.width() / 2, p.y + c.height() / 2)
        };
        let (x, y) = center(from);
        let candidates = focus::focus_cycle(flatlaf::ui::popup::top_level(container));
        candidates
            .into_iter()
            .filter(|c| *c != from && container.is_ancestor_of(*c) && !from.is_ancestor_of(*c) && accept(*c))
            .filter_map(|c| {
                let (cx, cy) = center(c);
                let (dx, dy) = (cx - x, cy - y);
                let (along, across) = match key {
                    "LEFT" => (-dx, dy.abs()),
                    "RIGHT" => (dx, dy.abs()),
                    "UP" => (-dy, dx.abs()),
                    _ => (dy, dx.abs()),
                };
                // prefer components in the same row or column
                (along > 0).then_some((along + 3 * across, c))
            })
            .min_by_key(|(distance, _)| *distance)
            .map(|(_, c)| c)
    }
}

//---- ClickThroughLabel ----

/// Creates a label that forwards its mouse events to another component, e.g. to a check box (`ClickThroughLabel`).
pub fn click_through_label(text: &str, target: Component) -> Component {
    let l = Component::label(text);
    forward_mouse_events(l, target);
    l
}

/// Mouse events of a component are handled by another component.
pub fn forward_mouse_events(c: Component, target: Component) {
    add_event_handler(
        c,
        Rc::new(move |c, e| {
            let Event::Mouse(m) = e else { return false };
            if !target.is_alive() || !target.is_enabled() {
                return false;
            }
            // Keep the location in the target if possible. Buttons do nothing if the mouse is released outside.
            let mut m = m.clone();
            if Rectangle::new(0, 0, c.width(), c.height()).contains(m.x, m.y) {
                m.x = m.x.min(target.width() - 1).max(0);
                m.y = m.y.min(target.height() - 1).max(0);
            } else {
                (m.x, m.y) = (-1, -1);
            }
            flatlaf::ui::dispatch_event(target, &Event::Mouse(m))
        }),
    );
}

//---- Selectable ----

/// A value with a selected and an enabled state, for check box lists (`DefaultSelectable`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable<T> {
    pub object: T,
    pub selected: bool,
    pub enabled: bool,
}

impl<T> Selectable<T> {
    pub fn new(object: T) -> Selectable<T> {
        Selectable { object, selected: false, enabled: true }
    }
    pub fn invert_selected(&mut self) {
        self.selected = !self.selected;
    }
}

impl<T: std::fmt::Display> std::fmt::Display for Selectable<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.object.fmt(f)
    }
}

/// Shows [`Selectable`]s in a [`CheckBoxList`](crate::CheckBoxList) (`CheckBoxListWithSelectable`).
/// The states of the items change if the user clicks on the check boxes.
pub fn selectable_list<T: std::fmt::Display + 'static>(items: Rc<RefCell<Vec<Selectable<T>>>>) -> crate::CheckBoxList {
    let l = crate::CheckBoxList::new(items.borrow().iter().map(|i| i.to_string()).collect::<Vec<_>>());
    let checked: Vec<usize> = items.borrow().iter().enumerate().filter(|(_, i)| i.selected).map(|(i, _)| i).collect();
    l.set_checked_indices(&checked);
    let states = items.clone();
    l.set_item_check_box_enabled(Some(Rc::new(move |i| states.borrow().get(i).is_none_or(|s| s.enabled))));
    l.on_check(move |l| {
        for (i, s) in items.borrow_mut().iter_mut().enumerate() {
            s.selected = l.is_checked(i);
        }
    });
    l
}
