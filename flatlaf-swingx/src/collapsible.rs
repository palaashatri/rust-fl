//! A panel that can be collapsed with an animation (`JXCollapsiblePane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::LayoutManager;
use flatlaf::util::animator::{self, Animator};
use flatlaf::{Component, Dimension};

use crate::action::Action;
use crate::layout::{HorizontalLayout, VerticalLayout};
use crate::paintable::paint_translucent;

/// Direction in which a [`JXCollapsiblePane`] moves when it is collapsed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CollapseDirection {
    Left,
    Right,
    #[default]
    Up,
    Down,
    /// To the leading edge, which depends on the component orientation.
    Leading,
    Trailing,
}

impl CollapseDirection {
    /// Whether the height is changed.
    pub fn is_vertical(self) -> bool {
        matches!(self, CollapseDirection::Up | CollapseDirection::Down)
    }
}

struct Data {
    /// clips the content pane while the animation is running
    wrapper: Component,
    content: Cell<Component>,
    direction: Cell<CollapseDirection>,
    collapsed: Cell<bool>,
    animated: Cell<bool>,
    /// expanded part of the size (0-1)
    fraction: Cell<f32>,
    animator: RefCell<Option<Animator>>,
    toggle: RefCell<Option<Rc<Action>>>,
}

component_type! {
    /// A panel that can be collapsed with an animation (`JXCollapsiblePane`).
    ///
    /// Fires [change listeners](Component::on_change) after it was expanded or collapsed.
    JXCollapsiblePane, Data
}

struct WrapperLayout(std::rc::Weak<Data>);

impl WrapperLayout {
    fn size(&self, f: impl Fn(Component) -> Dimension) -> Dimension {
        let Some(d) = self.0.upgrade() else { return Dimension::default() };
        let mut s = f(d.content.get());
        let part = |v: i32| (v as f32 * d.fraction.get()).round() as i32;
        if d.direction.get().is_vertical() {
            s.height = part(s.height);
        } else {
            s.width = part(s.width);
        }
        s
    }
}

impl LayoutManager for WrapperLayout {
    fn preferred_layout_size(&self, _parent: Component) -> Dimension {
        self.size(|c| c.preferred_size())
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        self.preferred_layout_size(parent)
    }
    fn layout_container(&self, parent: Component) {
        let Some(d) = self.0.upgrade() else { return };
        let c = d.content.get();
        let (mut w, mut h) = (parent.width(), parent.height());
        if d.fraction.get() < 1.0 {
            let p = c.preferred_size();
            if d.direction.get().is_vertical() {
                h = h.max(p.height);
            } else {
                w = w.max(p.width);
            }
        }
        // the content moves to the edge at which it disappears
        let ltr = parent.is_left_to_right();
        let (x, y) = match d.direction.get() {
            CollapseDirection::Left => (parent.width() - w, 0),
            CollapseDirection::Leading if ltr => (parent.width() - w, 0),
            CollapseDirection::Trailing if !ltr => (parent.width() - w, 0),
            CollapseDirection::Up => (0, parent.height() - h),
            _ => (0, 0),
        };
        c.set_bounds_xywh(x, y, w, h);
    }
}

impl JXCollapsiblePane {
    /// Duration of the animation in milliseconds.
    pub const DURATION: u64 = 300;

    /// Creates a pane with a content pane that arranges the components in the given direction.
    pub fn new(direction: CollapseDirection) -> JXCollapsiblePane {
        let c = Component::panel(flatlaf::swing::layout::BorderLayout::new(0, 0));
        let wrapper = Component::new(flatlaf::ui::Kind::Panel);
        wrapper.set_opaque(false);
        let content = Component::panel(layout(direction));
        wrapper.add(content);
        c.add(wrapper);
        let p = JXCollapsiblePane::attach(
            c,
            Data {
                wrapper,
                content: Cell::new(content),
                direction: Cell::new(direction),
                collapsed: Cell::new(false),
                animated: Cell::new(true),
                fraction: Cell::new(1.0),
                animator: RefCell::default(),
                toggle: RefCell::default(),
            },
        );
        wrapper.set_layout(Some(Rc::new(WrapperLayout(Rc::downgrade(&p.data)))));
        let d = Rc::downgrade(&p.data);
        wrapper.set_paint_filter(Some(Rc::new(move |g, c, paint| paint_translucent(g, c, d.upgrade().map_or(1.0, |d| d.fraction.get()), paint))));
        p
    }

    /// The panel that contains the components.
    pub fn content_pane(&self) -> Component {
        self.data.content.get()
    }
    pub fn set_content_pane(&self, c: Component) {
        self.data.wrapper.remove_all();
        self.data.wrapper.add(c);
        self.data.content.set(c);
        c.set_visible(!self.is_collapsed());
        self.component.revalidate();
    }
    /// Adds a component to the content pane.
    pub fn add(&self, c: impl Into<Component>) {
        self.content_pane().add(c.into());
    }
    pub fn direction(&self) -> CollapseDirection {
        self.data.direction.get()
    }
    /// Also replaces the layout manager of the content pane.
    pub fn set_direction(&self, d: CollapseDirection) {
        self.data.direction.set(d);
        self.content_pane().set_layout(Some(layout(d)));
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn is_animated(&self) -> bool {
        self.data.animated.get()
    }
    pub fn set_animated(&self, v: bool) {
        self.data.animated.set(v);
    }
    pub fn is_collapsed(&self) -> bool {
        self.data.collapsed.get()
    }
    pub fn set_collapsed(&self, collapsed: bool) {
        if self.data.collapsed.replace(collapsed) == collapsed {
            return;
        }
        if let Some(a) = self.data.animator.take() {
            a.cancel();
        }
        let from = self.data.fraction.get();
        let to = if collapsed { 0.0 } else { 1.0 };
        self.content_pane().set_visible(true);
        let showing = self.component.window().is_some() && self.component.is_showing();
        if self.is_animated() && animator::use_animation() && showing {
            let (c, d) = (self.component, Rc::downgrade(&self.data));
            let d2 = d.clone();
            let update = move |f: f32| {
                if let Some(d) = d.upgrade().filter(|_| c.is_alive()) {
                    d.fraction.set(from + (to - from) * f);
                    c.revalidate();
                    c.repaint();
                }
            };
            let a = Animator::with_end(JXCollapsiblePane::DURATION, update, move || {
                if let Some(data) = d2.upgrade().filter(|_| c.is_alive()) {
                    JXCollapsiblePane { component: c, data }.finish();
                }
            });
            a.start();
            *self.data.animator.borrow_mut() = Some(a);
        } else {
            self.finish();
        }
    }
    fn finish(&self) {
        let collapsed = self.is_collapsed();
        self.data.fraction.set(if collapsed { 0.0 } else { 1.0 });
        // avoid that components in collapsed panes get focus
        self.content_pane().set_visible(!collapsed);
        self.component.revalidate();
        self.component.repaint();
        if let Some(a) = &*self.data.toggle.borrow() {
            a.set_selected(!collapsed);
        }
        self.component.fire(ListenerKind::Change);
    }
    pub fn toggle(&self) {
        self.set_collapsed(!self.is_collapsed());
    }
    /// An action that expands or collapses the pane; it is selected while the pane is expanded.
    pub fn toggle_action(&self) -> Rc<Action> {
        let (c, d) = (self.component, &self.data);
        d.toggle
            .borrow_mut()
            .get_or_insert_with(|| {
                let a = Action::new("toggle", "");
                a.set_selected(!d.collapsed.get());
                a.on_action(move |_| {
                    if let Some(p) = c.is_alive().then(|| JXCollapsiblePane::of(c)).flatten() {
                        p.toggle();
                    }
                });
                a
            })
            .clone()
    }
    /// Shows a different icon in buttons of the [toggle action](Self::toggle_action) while the
    /// pane is collapsed (`COLLAPSE_ICON` and `EXPAND_ICON`).
    pub fn set_toggle_icons(&self, collapse: Rc<dyn flatlaf::icons::Icon>, expand: Rc<dyn flatlaf::icons::Icon>) {
        let a = self.toggle_action();
        let c = self.component;
        let update = move || {
            if let Some(p) = JXCollapsiblePane::of(c) {
                p.toggle_action().set_small_icon(Some(if p.is_collapsed() { expand.clone() } else { collapse.clone() }));
            }
        };
        update();
        let _ = a;
        c.on_change(move |_| update());
    }
}

fn layout(d: CollapseDirection) -> Rc<dyn LayoutManager> {
    if d.is_vertical() {
        VerticalLayout::new(2)
    } else {
        HorizontalLayout::new(2)
    }
}
