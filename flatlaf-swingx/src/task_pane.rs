//! Task panes (port of `FlatTaskPaneUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::ui::set_ui_class;
use flatlaf::defaults::value::UIColor;
use flatlaf::graphics::{Graphics2D, Path2D, Shape, Stroke};
use flatlaf::icons::Icon;
use flatlaf::style_fields;
use flatlaf::swing::scroll::{set_scrollable, Scrollable};
use flatlaf::ui::border::{scale_insets, Border};
use flatlaf::ui::component::{Cursor, ListenerKind};
use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
use flatlaf::ui::flat_ui_utils::{self as fuu, NORTH, SOUTH};
use flatlaf::ui::styling::{self, StyleFields, StyleResult};
use flatlaf::ui::{install_border, install_opaque, ComponentUI, Kind, LayoutManager};
use flatlaf::util::animator::{self, Animator};
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::{ui_manager, Color, Component, Dimension, Insets, Rectangle, Value};

use crate::hyperlink::JXHyperlink;
use crate::layout::VerticalLayout;
use crate::util::draw_dotted_rect;

struct Data {
    /// clips the content pane while the animation is running
    wrapper: Component,
    content: Component,
    title: RefCell<String>,
    icon: RefCell<Option<Rc<dyn Icon>>>,
    collapsed: Cell<bool>,
    special: Cell<bool>,
    animated: Cell<bool>,
    scroll_on_expand: Cell<bool>,
    /// expanded part of the height (0-1)
    fraction: Cell<f32>,
    animator: RefCell<Option<Animator>>,
}

component_type! {
    /// A collapsible group of tasks (`JXTaskPane`).
    ///
    /// Fires [change listeners](Component::on_change) if it was expanded or collapsed.
    JXTaskPane, Data
}

/// Layout of the collapsible part.
struct WrapperLayout;

impl WrapperLayout {
    fn fraction(parent: Component) -> f32 {
        parent.parent().and_then(JXTaskPane::of).map_or(1.0, |p| p.data.fraction.get())
    }
}

impl LayoutManager for WrapperLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        let mut d = parent.children().first().map(|c| c.preferred_size()).unwrap_or_default();
        d.height = (d.height as f32 * WrapperLayout::fraction(parent)).round() as i32;
        d
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        self.preferred_layout_size(parent)
    }
    fn layout_container(&self, parent: Component) {
        if let Some(c) = parent.children().first() {
            // the content slides below the title while collapsing
            let f = WrapperLayout::fraction(parent);
            let h = if f < 1.0 { c.preferred_size().height } else { parent.height() };
            c.set_bounds_xywh(0, parent.height() - h, parent.width(), h);
        }
    }
}

impl JXTaskPane {
    pub fn new(title: &str) -> JXTaskPane {
        let c = Component::new_raw(Kind::Custom("swingx/TaskPaneUI"));
        let wrapper = Component::panel(Rc::new(WrapperLayout));
        wrapper.set_opaque(false);
        let content = Component::panel(VerticalLayout::new(2));
        wrapper.add(content);
        let p = JXTaskPane::attach(
            c,
            Data {
                wrapper,
                content,
                title: RefCell::new(title.to_string()),
                icon: RefCell::default(),
                collapsed: Cell::new(false),
                special: Cell::new(false),
                animated: Cell::new(true),
                scroll_on_expand: Cell::new(false),
                fraction: Cell::new(1.0),
                animator: RefCell::default(),
            },
        );
        c.add(wrapper);
        c.set_focusable(true);
        set_ui_class(c, "swingx/TaskPaneUI", |_| Rc::new(FlatTaskPaneUI::new()));
        p
    }

    /// The panel that contains the tasks.
    pub fn content_pane(&self) -> Component {
        self.data.content
    }
    /// Adds a component to the content pane.
    pub fn add(&self, c: impl Into<Component>) {
        self.data.content.add(c.into());
    }
    /// Adds a hyperlink that performs an action.
    pub fn add_action(&self, text: &str, icon: Option<Rc<dyn Icon>>, f: impl Fn() + 'static) -> JXHyperlink {
        let link = JXHyperlink::new(text);
        link.set_icon(icon);
        link.set_override_foreground(ui_manager::get_color("TaskPane.titleForeground"));
        link.on_action(move |_| f());
        self.add(&link);
        link
    }

    pub fn title(&self) -> String {
        self.data.title.borrow().clone()
    }
    pub fn set_title(&self, s: &str) {
        *self.data.title.borrow_mut() = s.to_string();
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn icon(&self) -> Option<Rc<dyn Icon>> {
        self.data.icon.borrow().clone()
    }
    pub fn set_icon(&self, icon: Option<Rc<dyn Icon>>) {
        *self.data.icon.borrow_mut() = icon;
        self.component.revalidate();
        self.component.repaint();
    }
    /// Whether the title uses other colors.
    pub fn is_special(&self) -> bool {
        self.data.special.get()
    }
    pub fn set_special(&self, v: bool) {
        self.data.special.set(v);
        self.component.repaint();
    }
    pub fn is_animated(&self) -> bool {
        self.data.animated.get()
    }
    pub fn set_animated(&self, v: bool) {
        self.data.animated.set(v);
    }
    /// Whether the task pane is scrolled to be visible after expanding.
    pub fn set_scroll_on_expand(&self, v: bool) {
        self.data.scroll_on_expand.set(v);
    }
    pub fn is_collapsed(&self) -> bool {
        self.data.collapsed.get()
    }
    pub fn set_collapsed(&self, collapsed: bool) {
        if self.data.collapsed.replace(collapsed) == collapsed {
            return;
        }
        let from = self.data.fraction.get();
        let to = if collapsed { 0.0 } else { 1.0 };
        if let Some(a) = self.data.animator.take() {
            a.cancel();
        }
        self.data.content.set_visible(true);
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
            let a = Animator::with_end(200, update, move || {
                if let Some(d) = d2.upgrade().filter(|_| c.is_alive()) {
                    JXTaskPane { component: c, data: d }.finish();
                }
            });
            a.start();
            *self.data.animator.borrow_mut() = Some(a);
        } else {
            self.finish();
        }
        self.component.fire(ListenerKind::Change);
    }
    fn finish(&self) {
        let collapsed = self.is_collapsed();
        self.data.fraction.set(if collapsed { 0.0 } else { 1.0 });
        // avoid that components in collapsed panes get focus
        self.data.content.set_visible(!collapsed);
        self.component.revalidate();
        self.component.repaint();
        if !collapsed && self.data.scroll_on_expand.get() {
            flatlaf::swing::scroll::scroll_rect_to_visible(self.component, self.component.local_bounds());
        }
    }
}

/// Border of the content pane.
#[derive(Debug)]
struct FlatContentPaneBorder {
    color: Option<Color>,
    insets: Insets,
}

impl Border for FlatContentPaneBorder {
    fn border_insets(&self, _c: Component) -> Insets {
        // add space for the line border
        let i = self.insets;
        scale_insets(None, Insets::new(i.top, i.left + 1, i.bottom + 1, i.right + 1))
    }
    fn paint_border(&self, _c: Component, g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32) {
        let Some(color) = self.color else { return };
        let old = fuu::set_rendering_hints(g);
        g.set_color(color);
        let lw = scale_f(1.0);
        let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
        let mut path = Path2D::even_odd();
        path.append_rect(x, y, w, h);
        path.append_rect(x + lw, y, w - lw * 2.0, h - lw);
        g.fill(&Shape::Path(path));
        fuu::reset_rendering_hints(g, old);
    }
    fn is_ui_resource(&self) -> bool {
        true
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

style_fields! {
    pub struct FlatTaskPaneUIStyle {
        "titleHeight" title_height: i32 = 25,
        "roundHeight" round_height: i32 = ui_manager::get_int_or("TaskPane.roundHeight", ui_manager::get_int("Component.arc")),
        "borderColor" border_color: Option<UIColor> = ui_manager::get_ui_color("TaskPane.borderColor"),
        "titleForeground" title_foreground: Option<UIColor> = ui_manager::get_ui_color("TaskPane.titleForeground"),
        "specialTitleBackground" special_title_background: Option<UIColor> = ui_manager::get_ui_color("TaskPane.specialTitleBackground"),
        "specialTitleForeground" special_title_foreground: Option<UIColor> = ui_manager::get_ui_color("TaskPane.specialTitleForeground"),
        "titleBackgroundGradientStart" title_background_gradient_start: Option<UIColor> = ui_manager::get_ui_color("TaskPane.titleBackgroundGradientStart"),
        "titleOver" title_over: Option<UIColor> = ui_manager::get_ui_color("TaskPane.titleOver"),
        "specialTitleOver" special_title_over: Option<UIColor> = ui_manager::get_ui_color("TaskPane.specialTitleOver"),
    }
}

/// Delegate for task panes.
pub struct FlatTaskPaneUI {
    pub s: FlatTaskPaneUIStyle,
    mouse_over: Cell<bool>,
}

impl FlatTaskPaneUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatTaskPaneUI {
        FlatTaskPaneUI { s: FlatTaskPaneUIStyle::new(), mouse_over: Cell::new(false) }
    }
    fn title_height(&self, c: Component) -> i32 {
        let icon = JXTaskPane::of(c).and_then(|p| p.icon()).map_or(0, |i| i.icon_height());
        (c.font_metrics().height() + scale(4)).max(icon + scale(4)).max(scale(self.s.title_height.get()))
    }
    fn is_in_title(&self, c: Component, y: i32) -> bool {
        (0..self.title_height(c)).contains(&y)
    }

    fn paint_title(&self, g: &mut Graphics2D, p: &JXTaskPane) {
        let c = p.component;
        let s = &self.s;
        let (width, height) = (c.width(), self.title_height(c));
        let arc = scale_f(s.round_height.get() as f32);
        let lw = scale_f(1.0);
        let ltr = c.is_left_to_right();
        let special = p.is_special();

        // paint background
        if let Some(bg) = if special { &s.special_title_background } else { &s.title_background_gradient_start }.color() {
            g.set_color(bg);
            g.fill(&fuu::create_round_rectangle_path(lw, lw, width as f32 - lw * 2.0, height as f32 - lw * 2.0, arc - lw, arc - lw, 0.0, 0.0));
        }

        // paint border
        if let Some(col) = s.border_color.color() {
            g.set_color(col);
            g.fill(&fuu::create_round_rectangle(0.0, 0.0, width as f32, height as f32, lw, arc, arc, 0.0, 0.0));
        }

        let color = match (special, self.mouse_over.get()) {
            (false, false) => &s.title_foreground,
            (false, true) => &s.title_over,
            (true, false) => &s.special_title_foreground,
            (true, true) => &s.special_title_over,
        };
        let color = color.color().or_else(|| c.foreground());
        if let Some(col) = color {
            g.set_color(col);
        }

        // paint chevrons
        {
            let (cw, ch) = (scale_f(7.0), scale_f(3.5));
            let arrow = fuu::create_arrow_shape(if p.is_collapsed() { SOUTH } else { NORTH }, true, cw, ch);
            let size = height - 2 * scale(5);
            let y = height / 2 - size / 2 - scale(1);
            let x = if ltr { width - size - y } else { y };
            let cx = ((x + size / 2) as f32 - cw / 2.0).trunc();
            let cy = ((y + size / 2) as f32 - ch).trunc();
            let offset = ch + scale_f(1.0);
            g.set_stroke(Stroke::new(scale_f(1.0)));
            g.translate(cx, cy);
            fuu::draw_shape_pure(g, &arrow);
            g.translate(0.0, offset);
            fuu::draw_shape_pure(g, &arrow);
            g.translate(-cx, -(cy + offset));
        }

        // paint icon and title
        let (gap, title_x) = (scale(8), scale(3));
        let title_width = width - height - title_x;
        let icon = p.icon();
        let iw = icon.as_ref().map_or(0, |i| i.icon_width());
        let pos = |x: i32, w: i32| if ltr { x } else { width - x - w };
        if let Some(i) = &icon {
            i.paint_icon(Some(c), g, pos(title_x, iw), (height - i.icon_height()) / 2);
        }
        let fm = c.font_metrics();
        let text = fuu::clip_string_if_necessary(&fm, &p.title(), title_width - iw - gap);
        if let Some(col) = color {
            g.set_color(col);
        }
        g.set_font(&c.font_or_default());
        fuu::draw_string(Some(c), g, &text, pos(title_x + iw + gap, fm.string_width(&text)), (height - fm.height()) / 2 + fm.ascent());

        // paint focus
        if c.has_focus() && fuu::is_in_active_window(c) {
            if let Some(col) = color {
                g.set_color(col);
            }
            let i = scale(3);
            draw_dotted_rect(g, i, i, width - 2 * i, height - 2 * i);
        }
    }
}

impl ComponentUI for FlatTaskPaneUI {
    fn install_ui(&self, c: Component) {
        if c.font_prop().is_replaceable() {
            c.set_font_ex(ui_manager::get_font("TaskPane.font"), true);
        }
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("TaskPane.background"), true);
        }
        install_opaque(c, false);
        if let Some(p) = JXTaskPane::of(c) {
            let content = p.content_pane();
            if content.background_prop().is_replaceable() {
                content.set_background_ex(ui_manager::get_color("TaskPane.background"), true);
            }
            if content.border_prop().is_replaceable() {
                let b = FlatContentPaneBorder { color: ui_manager::get_color("TaskPane.borderColor"), insets: ui_manager::get_insets("TaskPane.contentInsets").unwrap_or_default() };
                content.set_border_ex(Some(Rc::new(b)), true);
            }
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            fuu::paint_parent_background(g, c);
        }
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        if let Some(p) = JXTaskPane::of(c) {
            let old = fuu::set_rendering_hints(g);
            self.paint_title(g, &p);
            fuu::reset_rendering_hints(g, old);
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let p = JXTaskPane::of(c)?;
        let d = p.data.wrapper.preferred_size();
        let h = self.title_height(c);
        let title = c.font_metrics().string_width(&p.title()) + p.icon().map_or(0, |i| i.icon_width()) + h + scale(3 + 8 + 3);
        Some(Dimension::new(d.width.max(title), d.height + h))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn baseline(&self, c: Component, _w: i32, _h: i32) -> i32 {
        let fm = c.font_metrics();
        (self.title_height(c) - fm.height()) / 2 + fm.ascent()
    }
    fn layout(&self, c: Component) -> bool {
        let Some(p) = JXTaskPane::of(c) else { return false };
        let h = self.title_height(c);
        p.data.wrapper.set_bounds_xywh(0, h, c.width(), c.height() - h);
        true
    }
    fn is_mouse_interested(&self, _c: Component) -> bool {
        true
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        let Some(p) = JXTaskPane::of(c) else { return false };
        match e {
            Event::Mouse(e) => {
                match e.kind {
                    MouseEventKind::Entered | MouseEventKind::Moved | MouseEventKind::Exited => {
                        let over = e.kind != MouseEventKind::Exited && self.is_in_title(c, e.y);
                        if self.mouse_over.replace(over) != over {
                            c.set_cursor(if over { Cursor::Hand } else { Cursor::Default });
                            c.repaint_rect(Rectangle::new(0, 0, c.width(), self.title_height(c)));
                        }
                    }
                    MouseEventKind::Released if e.is_left() && c.is_enabled() && self.is_in_title(c, e.y) && (0..c.width()).contains(&e.x) => {
                        c.request_focus();
                        p.set_collapsed(!p.is_collapsed());
                    }
                    _ => {}
                }
                true
            }
            Event::Key(e) if e.kind == KeyEventKind::Pressed && c.has_focus() => {
                let ks = e.key_stroke();
                let toggle = ks.modifiers == 0 && matches!(ks.key.as_str(), "ENTER" | "SPACE");
                if toggle {
                    p.set_collapsed(!p.is_collapsed());
                }
                toggle
            }
            Event::Focus(_) => {
                c.repaint_rect(Rectangle::new(0, 0, c.width(), self.title_height(c)));
                false
            }
            _ => false,
        }
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("JXTaskPane".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        styling::apply_to_fields_or_border(&self.style_fields(), c, key, value)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Lets the content of a scroll pane have the width of the viewport.
struct TracksWidth;

impl Scrollable for TracksWidth {
    fn preferred_viewport_size(&self, c: Component) -> Dimension {
        c.preferred_size()
    }
    fn unit_increment(&self, _c: Component, _visible: Rectangle, _orientation: i32, _direction: i32) -> i32 {
        scale(10)
    }
    fn tracks_width(&self, _c: Component, _viewport: Dimension) -> bool {
        true
    }
    fn tracks_height(&self, c: Component, viewport: Dimension) -> bool {
        c.preferred_size().height < viewport.height
    }
}

struct ContainerUI;

impl ComponentUI for ContainerUI {
    fn install_ui(&self, c: Component) {
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("TaskPaneContainer.background"), true);
        }
        install_border(c, "TaskPaneContainer.");
        install_opaque(c, true);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if let Some(bg) = c.background().filter(|_| c.is_opaque()) {
            g.set_color(bg);
            g.fill_rect(0, 0, c.width(), c.height());
        }
    }
    fn paint(&self, _g: &mut Graphics2D, _c: Component) {}
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Creates a container for [`JXTaskPane`]s (`JXTaskPaneContainer`).
pub fn task_pane_container() -> Component {
    let c = Component::panel(VerticalLayout::new(14));
    c.set_ui_factory(|_| Rc::new(ContainerUI));
    set_scrollable(c, Some(Rc::new(TracksWidth)));
    c
}
