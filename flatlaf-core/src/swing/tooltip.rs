//! Tool tips (`JToolTip`, `ToolTipManager`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::defaults::value::Value;
use crate::style_fields;
use crate::swing::{list, table};
use crate::ui::component::{Component, Kind};
use crate::ui::event;
use crate::ui::popup::{self, Popup};
use crate::ui::timer::Timer;
use crate::util::geom::Point;
use crate::util::ui_scale::scale;

style_fields! {
    /// Properties of tool tips.
    pub struct ToolTipProps {
        "tipText" tip_text: Option<String> = None,
    }
}

impl Component {
    /// Creates a tool tip.
    pub fn tooltip(text: &str) -> Component {
        let c = Component::new(Kind::ToolTip);
        c.set_prop("tipText", text);
        c
    }

    /// Sets a function that provides the tool tip text for a location in the component
    /// (`JComponent.getToolTipText(MouseEvent)`).
    pub fn set_tooltip_provider(self, f: impl Fn(Component, Point) -> Option<String> + 'static) {
        self.put_client_property(TEXT_PROVIDER, Value::Object(Rc::new(TextProvider(Box::new(f)))));
    }
    /// Sets a function that provides the location of the tool tip (relative to the component)
    /// for a mouse location (`JComponent.getToolTipLocation(MouseEvent)`).
    pub fn set_tooltip_location_provider(self, f: impl Fn(Component, Point) -> Option<Point> + 'static) {
        self.put_client_property(LOCATION_PROVIDER, Value::Object(Rc::new(LocationProvider(Box::new(f)))));
    }
}

const TEXT_PROVIDER: &str = "__flatlaf.toolTipTextProvider";
const LOCATION_PROVIDER: &str = "__flatlaf.toolTipLocationProvider";

struct TextProvider(Box<dyn Fn(Component, Point) -> Option<String>>);
struct LocationProvider(Box<dyn Fn(Component, Point) -> Option<Point>>);

/// Text of the function that was set with [`Component::set_tooltip_provider`].
pub fn provided_text(c: Component, p: Point) -> Option<String> {
    let v = c.client_property(TEXT_PROVIDER);
    v.as_object::<TextProvider>().and_then(|f| f.0(c, p))
}

/// Preferred location in the window.
fn provided_location(c: Component, p: Point) -> Option<Point> {
    let v = c.client_property(LOCATION_PROVIDER);
    v.as_object::<LocationProvider>().and_then(|f| f.0(c, p)).map(|p| popup::to_window(c, p))
}

struct Manager {
    enter: Timer,
    exit: Timer,
    dismiss: Timer,
    /// component below the mouse
    inside: Cell<Option<Component>>,
    text: RefCell<Option<String>>,
    tip: RefCell<Option<(Component, Popup)>>,
    /// show tool tip immediately (if another one was visible shortly before)
    immediate: Cell<bool>,
    initial_delay: Cell<u64>,
    dismiss_delay: Cell<u64>,
    reshow_delay: Cell<u64>,
    enabled: Cell<bool>,
}

thread_local! {
    static M: Manager = const {
        Manager {
            enter: Timer::new(),
            exit: Timer::new(),
            dismiss: Timer::new(),
            inside: Cell::new(None),
            text: RefCell::new(None),
            tip: RefCell::new(None),
            immediate: Cell::new(false),
            initial_delay: Cell::new(750),
            dismiss_delay: Cell::new(4000),
            reshow_delay: Cell::new(500),
            enabled: Cell::new(true),
        }
    };
}

/// Sets initial, dismiss and reshow delays in milliseconds.
pub fn set_delays(initial: u64, dismiss: u64, reshow: u64) {
    M.with(|m| {
        m.initial_delay.set(initial);
        m.dismiss_delay.set(dismiss);
        m.reshow_delay.set(reshow);
    });
}

pub fn set_enabled(enabled: bool) {
    M.with(|m| m.enabled.set(enabled));
    if !enabled {
        hide();
    }
}

/// Tool tip text of a component at a location; continues at ancestors.
fn find_text(c: Component, x: i32, y: i32) -> Option<(Component, String)> {
    let mut p = Point::new(x, y);
    let mut c = Some(c);
    while let Some(k) = c {
        let t = k.ui().and_then(|ui| ui.tooltip_text(k, p.x, p.y)).or_else(|| provided_text(k, p)).or_else(|| renderer_text(k, p)).or_else(|| k.tooltip_text());
        if let Some(t) = t.filter(|t| !t.is_empty()) {
            return Some((k, t));
        }
        let b = k.bounds();
        p = Point::new(p.x + b.x, p.y + b.y);
        c = k.parent();
    }
    None
}

/// Tool tip text of a cell renderer.
fn renderer_text(c: Component, p: Point) -> Option<String> {
    let r = match c.kind() {
        Kind::Table => {
            let (row, column) = table::cell_at(c, p)?;
            table::prepare_renderer(c, row, column)
        }
        Kind::List => {
            let i = list::index_at(c, p)?;
            list::cell_renderer(c, i, &c.list_item(i)?, c.list_selection().is_selected(i), false)
        }
        _ => return None,
    };
    r.tooltip_text()
}

/// Currently visible tool tip.
pub fn visible_tip() -> Option<Popup> {
    M.with(|m| m.tip.borrow().as_ref().map(|t| t.1.clone()))
}

/// Shows a tool tip for a component.
pub fn show(owner: Component, text: &str) {
    hide();
    if !owner.is_alive() || !owner.is_showing() {
        return;
    }
    let tip = Component::tooltip(text);
    let size = tip.preferred_size();
    let sb = popup::screen_bounds(owner);
    let mouse = event::mouse_location().filter(|(w, _)| *w == popup::top_level(owner)).map(|l| l.1);
    let mouse = mouse.unwrap_or_else(|| popup::to_window(owner, Point::new(owner.width() / 2, owner.height() / 2)));
    let o = popup::to_window(owner, Point::default());
    let preferred = provided_location(owner, Point::new(mouse.x - o.x, mouse.y - o.y));
    let mut l = preferred.unwrap_or(Point::new(mouse.x, mouse.y + 20));
    if !owner.is_left_to_right() && l.x - size.width >= 0 {
        l.x -= size.width;
    }
    // fit into screen
    l.x = l.x.min(sb.x + sb.width - size.width).max(sb.x);
    l.y = l.y.min(sb.y + sb.height - size.height).max(sb.y);
    // port of FlatPopupFactory.fixToolTipLocation(): place tool tip above mouse
    // if it would be under the mouse
    if preferred.is_none() && crate::util::geom::Rectangle::new(l.x, l.y, size.width, size.height).contains(mouse.x, mouse.y) {
        let y = mouse.y - size.height - scale(20);
        if y >= sb.y {
            l.y = y;
        }
    }
    let p = popup::show(Some(owner), tip, l.x, l.y);
    M.with(|m| {
        *m.tip.borrow_mut() = Some((tip, p));
        m.immediate.set(true);
        m.dismiss.start(m.dismiss_delay.get(), None, hide);
    });
}

/// Hides the visible tool tip.
pub fn hide() {
    let t = M.with(|m| {
        m.enter.stop();
        m.dismiss.stop();
        m.tip.borrow_mut().take()
    });
    if let Some((tip, popup)) = t {
        popup.hide();
        tip.dispose();
        M.with(|m| m.exit.start(m.reshow_delay.get(), None, || M.with(|m| m.immediate.set(false))));
    }
}

/// Invoked if the mouse was moved over a component (`None`: outside of the window).
pub fn mouse_moved(c: Option<Component>, x: i32, y: i32) {
    if !M.with(|m| m.enabled.get()) {
        return;
    }
    match c.filter(|c| c.is_alive()).and_then(|c| find_text(c, x, y)) {
        Some((owner, text)) => {
            let (same, visible) = M.with(|m| (m.inside.get() == Some(owner) && m.text.borrow().as_deref() == Some(&text), m.tip.borrow().is_some()));
            if same && visible {
                return;
            }
            M.with(|m| {
                m.inside.set(Some(owner));
                *m.text.borrow_mut() = Some(text.clone());
            });
            if visible || (!same && M.with(|m| m.immediate.get())) {
                return show(owner, &text);
            }
            // tool tip was dismissed
            if same && M.with(|m| m.immediate.get()) {
                return;
            }
            M.with(|m| m.enter.start(m.initial_delay.get(), None, move || show(owner, &text)));
        }
        None => {
            hide();
            M.with(|m| {
                m.inside.set(None);
                *m.text.borrow_mut() = None;
            });
        }
    }
}

/// Invoked on mouse press, key press and mouse wheel.
pub fn cancel() {
    hide();
    M.with(|m| m.immediate.set(false));
}
