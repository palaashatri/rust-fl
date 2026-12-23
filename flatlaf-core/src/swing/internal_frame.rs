//! Internal frames, desktop panes and the desktop manager
//! (`JInternalFrame`, `JDesktopPane`, `DefaultDesktopManager`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::window::{add_to_layer, layer_of, move_to_front};
use crate::defaults::value::Value;
use crate::icons::Icon;
use crate::style_fields;
use crate::ui::component::{Component, Kind};
use crate::ui::focus;
use crate::util::geom::Rectangle;

style_fields! {
    /// Properties of internal frames.
    pub struct InternalFrameProps {
        "title" title: Option<String> = None,
        "frameIcon" frame_icon: Option<Rc<dyn Icon>> = None,
        "resizable" resizable: bool = false,
        "closable" closable: bool = false,
        "maximizable" maximizable: bool = false,
        "iconable" iconable: bool = false,
        "selected" selected: bool = false,
        "maximum" maximum: bool = false,
        "icon" icon: bool = false,
        "closed" closed: bool = false,
    }
}

/// What happens if the user closes an internal frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CloseOperation {
    DoNothing,
    Hide,
    #[default]
    Dispose,
}

type ClosingListener = Rc<dyn Fn(Component) -> bool>;

struct FrameModel {
    desktop_icon: Component,
    normal_bounds: Cell<Option<Rectangle>>,
    was_icon: Cell<bool>,
    close_operation: Cell<CloseOperation>,
    closing_listeners: RefCell<Vec<ClosingListener>>,
    recent_focus: Cell<Option<Component>>,
}

/// Model of desktop icons.
pub struct DesktopIconModel {
    pub frame: Component,
}

#[derive(Default)]
struct DesktopModel {
    /// frames in the order in which they were added
    frames: RefCell<Vec<Component>>,
}

fn model(f: Component) -> Rc<FrameModel> {
    f.model::<FrameModel>().expect("internal frame")
}

pub(crate) fn init_frame(c: Component) {
    c.with_mut(|d| {
        d.visible = false;
        d.opaque = true;
    });
    let icon = Component::new_raw(Kind::DesktopIcon);
    icon.with_mut(|d| d.opaque = true);
    icon.set_model(Rc::new(DesktopIconModel { frame: c }));
    c.set_model(Rc::new(FrameModel {
        desktop_icon: icon,
        normal_bounds: Cell::new(None),
        was_icon: Cell::new(false),
        close_operation: Cell::default(),
        closing_listeners: RefCell::default(),
        recent_focus: Cell::new(None),
    }));
    c.add(Component::new(Kind::RootPane));
    icon.update_ui();
}
pub(crate) fn init_desktop(c: Component) {
    c.with_mut(|d| d.opaque = true);
    c.set_model(Rc::new(DesktopModel::default()));
}
pub(crate) fn dispose_frame(c: Component) {
    if let Some(m) = c.model::<FrameModel>() {
        m.desktop_icon.dispose();
    }
}

impl Component {
    /// Creates a (hidden) internal frame.
    pub fn internal_frame(title: &str, resizable: bool, closable: bool, maximizable: bool, iconable: bool) -> Component {
        let f = Component::new(Kind::InternalFrame);
        f.set_prop("title", title);
        f.set_prop("resizable", resizable);
        f.set_prop("closable", closable);
        f.set_prop("maximizable", maximizable);
        f.set_prop("iconable", iconable);
        f
    }
    /// Container for internal frames.
    pub fn desktop_pane() -> Component {
        Component::new(Kind::DesktopPane)
    }
}

/// The icon of a frame in the desktop pane.
pub fn desktop_icon(f: Component) -> Component {
    model(f).desktop_icon
}
/// The frame of a desktop icon.
pub fn frame_of_icon(icon: Component) -> Option<Component> {
    icon.model::<DesktopIconModel>().map(|m| m.frame).filter(|f| f.is_alive())
}
/// The desktop pane of an internal frame (also if the frame is shown as icon).
pub fn desktop_pane(f: Component) -> Option<Component> {
    f.ancestor_of_kind(Kind::DesktopPane).or_else(|| desktop_icon(f).ancestor_of_kind(Kind::DesktopPane))
}
pub fn set_close_operation(f: Component, op: CloseOperation) {
    model(f).close_operation.set(op);
}
/// Invoked if the user wants to close the frame; return `false` to keep the frame open.
pub fn on_closing(f: Component, l: impl Fn(Component) -> bool + 'static) {
    model(f).closing_listeners.borrow_mut().push(Rc::new(l));
}

/// All frames of a desktop pane (including frames shown as icon) in the order in which they were added.
pub fn all_frames(desktop: Component) -> Vec<Component> {
    let mut current: Vec<Component> = desktop
        .children()
        .into_iter()
        .rev()
        .filter_map(|c| match c.kind() {
            Kind::InternalFrame => Some(c),
            Kind::DesktopIcon => frame_of_icon(c),
            _ => None,
        })
        .collect();
    let Some(m) = desktop.model::<DesktopModel>() else { return current };
    let mut v = m.frames.borrow_mut();
    v.retain(|f| current.contains(f));
    current.retain(|f| !v.contains(f));
    v.extend(current);
    v.clone()
}
/// The selected frame of a desktop pane.
pub fn selected_frame(desktop: Component) -> Option<Component> {
    all_frames(desktop).into_iter().find(|f| f.prop_bool("selected"))
}
/// Selects the next (or previous) visible frame; returns the selected frame (`JDesktopPane.selectFrame()`).
pub fn select_next_frame(desktop: Component, forward: bool) -> Option<Component> {
    let frames = all_frames(desktop);
    if frames.is_empty() {
        return None;
    }
    let n = frames.len();
    let selected = frames.iter().position(|f| f.prop_bool("selected"));
    let start = selected.unwrap_or(if forward { n - 1 } else { 0 });
    let next = (1..=n)
        .map(|i| frames[if forward { (start + i) % n } else { (start + n - i % n) % n }])
        .find(|f| Some(*f) != selected.map(|i| frames[i]) && f.is_visible());
    match next {
        Some(f) => {
            set_selected(f, true);
            Some(f)
        }
        None => selected.map(|i| frames[i]),
    }
}

//---- state changes ----

/// Selects or deselects a frame; only one frame of a desktop pane is selected.
pub fn set_selected(f: Component, selected: bool) {
    // the frame or its icon must be showing to allow selection
    let showing = |c: Component| c.parent().is_some() && c.is_showing();
    if f.prop_bool("selected") == selected || (selected && !showing(f) && !showing(desktop_icon(f))) {
        if selected && f.is_visible() {
            restore_focus(f);
        }
        return;
    }
    if selected {
        if let Some(old) = desktop_pane(f).and_then(selected_frame) {
            set_selected(old, false);
        }
        f.set_prop("selected", true);
        // activate frame
        move_to_front(f);
        restore_focus(f);
    } else {
        let owner = focus::permanent_focus_owner().filter(|o| f.is_ancestor_of(*o));
        if owner.is_some() {
            model(f).recent_focus.set(owner);
        }
        f.set_prop("selected", false);
    }
    f.repaint();
}
/// Moves focus to the component that was recently focused in the frame.
fn restore_focus(f: Component) {
    if f.prop_bool("icon") || focus::focus_owner().is_some_and(|o| f.is_ancestor_of(o)) {
        return;
    }
    let recent = model(f).recent_focus.get().filter(|c| c.is_alive() && f.is_ancestor_of(*c));
    if let Some(c) = recent.or_else(|| focus::focus_cycle(f).first().copied()) {
        focus::request_focus(c);
    }
}

/// Shows the frame as icon or restores it.
pub fn set_icon(f: Component, icon: bool) {
    if f.prop_bool("icon") == icon {
        return;
    }
    let m = model(f);
    let di = m.desktop_icon;
    if icon {
        let Some(d) = f.parent() else { return };
        if !m.was_icon.replace(true) {
            di.set_bounds(bounds_for_icon(f, d));
        }
        let find_next = f.prop_bool("selected");
        // if maximized, the normal bounds are already recorded
        if !f.prop_bool("maximum") {
            m.normal_bounds.set(Some(f.bounds()));
        }
        f.set_prop("icon", true);
        let l = layer_of(f);
        // focus moves to next frame
        set_selected(f, false);
        d.remove(f);
        d.insert(di, usize::MAX, Some(Value::Int(l)));
        if find_next {
            select_next_frame(d, true);
        }
    } else {
        let d = di.parent();
        f.set_prop("icon", false);
        if let Some(d) = d {
            let l = layer_of(di);
            d.remove(di);
            add_to_layer(d, f, l);
            // make sure that maximized frame still fills the whole desktop
            if f.prop_bool("maximum") {
                f.set_bounds(d.local_bounds());
            }
        }
        set_selected(f, true);
    }
    if let Some(d) = desktop_pane(f) {
        d.revalidate();
        d.repaint();
    }
}
/// Location for the icon of a frame (`DefaultDesktopManager.getBoundsForIconOf()`).
fn bounds_for_icon(f: Component, desktop: Component) -> Rectangle {
    let s = desktop_icon(f).preferred_size();
    let icons: Vec<Rectangle> = desktop.children().into_iter().filter(|c| c.kind() == Kind::DesktopIcon).map(|c| c.bounds()).collect();
    let h = desktop.height();
    let mut r = Rectangle::new(0, h - s.height, s.width, s.height);
    while icons.iter().any(|i| i.intersects(&r)) {
        r.x += s.width;
        if r.right() > desktop.width() {
            r.x = 0;
            r.y -= s.height;
        }
    }
    r
}

/// Maximizes or restores the frame.
pub fn set_maximum(f: Component, maximum: bool) {
    if f.prop_bool("maximum") == maximum {
        return;
    }
    let m = model(f);
    if maximum && !f.prop_bool("icon") {
        m.normal_bounds.set(Some(f.bounds()));
    }
    f.set_prop("maximum", maximum);
    if f.prop_bool("icon") {
        set_icon(f, false);
    } else if maximum {
        if let Some(p) = f.parent() {
            f.set_bounds(p.local_bounds());
        }
    } else if let Some(r) = m.normal_bounds.take() {
        f.set_bounds(r);
    }
    set_selected(f, true);
    f.invalidate_tree();
    f.revalidate();
    f.repaint();
}

/// The user wants to close the frame (`JInternalFrame.doDefaultCloseAction()`).
pub fn close(f: Component) {
    let m = model(f);
    let listeners = m.closing_listeners.borrow().clone();
    if !listeners.iter().all(|l| l(f)) || !f.is_alive() {
        return;
    }
    let op = m.close_operation.get();
    if op == CloseOperation::DoNothing {
        return;
    }
    let d = desktop_pane(f);
    let find_next = f.prop_bool("selected");
    if find_next {
        // find next frame before frame is removed to keep the order
        if let Some(d) = d {
            select_next_frame(d, true);
        }
        if f.is_alive() {
            set_selected(f, false);
        }
    }
    if op == CloseOperation::Hide {
        f.set_visible(false);
        return;
    }
    f.set_prop("closed", true);
    f.set_visible(false);
    for c in [f, m.desktop_icon] {
        if let Some(p) = c.parent() {
            p.remove(c);
        }
    }
    if let Some(d) = d {
        d.revalidate();
        d.repaint();
    }
    f.dispose();
}

/// Selects the frame that contains the component in which the mouse was pressed.
/// (invoked before the mouse event is dispatched)
pub fn mouse_pressed(c: Component) {
    let mut x = Some(c);
    let mut frames = Vec::new();
    while let Some(y) = x {
        if y.kind() == Kind::InternalFrame && !y.prop_bool("selected") {
            frames.push(y);
        }
        x = y.parent();
    }
    for f in frames.into_iter().rev() {
        set_selected(f, true);
    }
}

//---- desktop manager ----

pub(crate) fn begin_resizing_frame(_f: Component) {}
pub(crate) fn end_resizing_frame(_f: Component) {}
pub(crate) fn resize_frame(f: Component, r: Rectangle) {
    f.set_bounds(r);
    f.validate();
}
