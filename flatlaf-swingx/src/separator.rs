//! Separators with title, groups of radio buttons, and buttons that show a color
//! (`JXTitledSeparator`, `JXRadioGroup`, `JXColorSelectionButton`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt::Display;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::icons::Icon;
use flatlaf::swing::button::ButtonGroup;
use flatlaf::swing::color_chooser;
use flatlaf::swing::constants::{CENTER, HORIZONTAL, LEADING, LEFT, RIGHT, TRAILING, VERTICAL};
use flatlaf::swing::layout::BoxLayout;
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::{ComponentUI, LayoutManager};
use flatlaf::util::font::Font;
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::{ui_manager, Color, Component, Dimension};

//---- JXTitledSeparator ----

struct SeparatorData {
    label: Component,
    left: Component,
    right: Component,
    alignment: Cell<i32>,
}

component_type! {
    /// A label with a horizontal line beside it (`JXTitledSeparator`).
    JXTitledSeparator, SeparatorData
}

struct SeparatorLayout;

const TITLE_GAP: i32 = 3;

impl LayoutManager for SeparatorLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        let Some(s) = JXTitledSeparator::of(parent) else { return Dimension::default() };
        let lines = [s.data.left, s.data.right].iter().filter(|c| c.is_visible()).count() as i32;
        let d = s.data.label.preferred_size();
        fuu::add_insets_dim(Dimension::new(d.width + lines * scale(TITLE_GAP), d.height.max(s.data.left.preferred_size().height)), parent.insets())
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        self.preferred_layout_size(parent)
    }
    fn layout_container(&self, parent: Component) {
        let Some(s) = JXTitledSeparator::of(parent) else { return };
        let r = fuu::subtract_insets(parent.local_bounds(), parent.insets());
        let gap = scale(TITLE_GAP);
        let d = s.data.label.preferred_size();
        let lines = [s.data.left, s.data.right].iter().filter(|c| c.is_visible()).count() as i32;
        let width = d.width.min(r.width);
        let free = (r.width - width - lines * gap).max(0);
        let center = |c: Component, x: i32, w: i32| {
            let h = c.preferred_size().height;
            c.set_bounds_xywh(x, r.y + (r.height - h) / 2, w, h);
        };
        let mut x = r.x;
        if s.data.left.is_visible() {
            let w = free / lines;
            center(s.data.left, x, w);
            x += w + gap;
        }
        center(s.data.label, x, width);
        x += width + gap;
        if s.data.right.is_visible() {
            center(s.data.right, x, r.x + r.width - x);
        }
    }
}

impl JXTitledSeparator {
    pub fn new(title: &str) -> JXTitledSeparator {
        JXTitledSeparator::with(title, LEADING, None)
    }
    /// The alignment is one of the constants `LEADING`, `CENTER`, `TRAILING`, `LEFT` and `RIGHT`.
    pub fn with(title: &str, horizontal_alignment: i32, icon: Option<Rc<dyn Icon>>) -> JXTitledSeparator {
        let c = Component::panel(Rc::new(SeparatorLayout));
        c.set_opaque(false);
        let label = Component::label(title);
        label.set_icon(icon);
        let data = SeparatorData { label, left: Component::separator(HORIZONTAL), right: Component::separator(HORIZONTAL), alignment: Cell::new(horizontal_alignment) };
        for x in [data.left, label, data.right] {
            c.add(x);
        }
        let s = JXTitledSeparator::attach(c, data);
        s.update();
        c.add_property_listener(Rc::new(|c, name, _, _| {
            if name == "componentOrientation" {
                if let Some(s) = JXTitledSeparator::of(c) {
                    s.update();
                }
            }
        }));
        s
    }
    fn update(&self) {
        let ltr = self.component.is_left_to_right();
        let (left, right) = match self.data.alignment.get() {
            CENTER => (true, true),
            LEFT => (false, true),
            RIGHT => (true, false),
            LEADING => (!ltr, ltr),
            _ => (ltr, !ltr),
        };
        self.data.left.set_visible(left);
        self.data.right.set_visible(right);
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn title(&self) -> String {
        self.data.label.text()
    }
    pub fn set_title(&self, s: &str) {
        self.data.label.set_text(s);
    }
    pub fn icon(&self) -> Option<Rc<dyn Icon>> {
        self.data.label.icon()
    }
    pub fn set_icon(&self, i: Option<Rc<dyn Icon>>) {
        self.data.label.set_icon(i);
    }
    pub fn horizontal_alignment(&self) -> i32 {
        self.data.alignment.get()
    }
    pub fn set_horizontal_alignment(&self, a: i32) {
        self.data.alignment.set(a);
        self.update();
    }
    pub fn horizontal_text_position(&self) -> i32 {
        self.data.label.prop_int("horizontalTextPosition")
    }
    /// Location of the title relative to the icon (default is `TRAILING`).
    pub fn set_horizontal_text_position(&self, p: i32) {
        debug_assert!([LEADING, CENTER, TRAILING, LEFT, RIGHT].contains(&p));
        self.data.label.set_prop("horizontalTextPosition", p);
    }
    pub fn set_foreground(&self, c: Option<Color>) {
        self.component.set_foreground(c);
        self.data.label.set_foreground(c);
    }
    pub fn set_font(&self, f: Option<Font>) {
        self.component.set_font(f.clone());
        self.data.label.set_font(f);
    }
}

//---- JXRadioGroup ----

struct RadioData<T> {
    group: ButtonGroup,
    values: RefCell<Vec<(T, Component)>>,
}

/// A panel with radio buttons for values (`JXRadioGroup`).
///
/// Fires [selection listeners](Component::on_selection) if another button is selected, and
/// [action listeners](Component::on_action) if the user has done that.
pub struct JXRadioGroup<T> {
    component: Component,
    data: Rc<RadioData<T>>,
}

impl<T> Clone for JXRadioGroup<T> {
    fn clone(&self) -> Self {
        JXRadioGroup { component: self.component, data: self.data.clone() }
    }
}
impl<T> std::ops::Deref for JXRadioGroup<T> {
    type Target = Component;
    fn deref(&self) -> &Component {
        &self.component
    }
}
impl<T> From<&JXRadioGroup<T>> for Component {
    fn from(g: &JXRadioGroup<T>) -> Component {
        g.component
    }
}

impl<T: Clone + PartialEq + Display + 'static> JXRadioGroup<T> {
    /// The underlying component.
    pub fn component(&self) -> Component {
        self.component
    }
    pub fn new(values: impl IntoIterator<Item = T>) -> JXRadioGroup<T> {
        let g = JXRadioGroup { component: Component::panel(Rc::new(BoxLayout { vertical: false })), data: Rc::new(RadioData { group: ButtonGroup::new(), values: RefCell::default() }) };
        g.set_values(values);
        g
    }
    /// Arranges the buttons in a row or column (`HORIZONTAL` or `VERTICAL`).
    pub fn set_orientation(&self, orientation: i32) {
        self.component.set_layout(Some(Rc::new(BoxLayout { vertical: orientation == VERTICAL })));
        self.component.revalidate();
    }
    pub fn set_values(&self, values: impl IntoIterator<Item = T>) {
        self.data.group.clear_selection();
        for (_, b) in self.data.values.take() {
            self.data.group.remove(b);
            self.component.remove(b);
        }
        values.into_iter().for_each(|v| self.add(v));
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn add(&self, value: T) {
        let b = Component::radio_button(&value.to_string());
        b.set_enabled(self.component.is_enabled());
        self.data.group.add(b);
        self.data.values.borrow_mut().push((value, b));
        let c = self.component;
        b.on_action(move |_| c.fire(ListenerKind::Action));
        b.on_change(move |b| {
            // fired for each change of the state
            const KEY: &str = "__flatlaf.swingx.wasSelected";
            let selected = b.is_selected();
            if b.client_property_bool(KEY, false) != selected {
                b.put_client_property(KEY, selected);
                if selected {
                    c.fire(ListenerKind::Selection);
                }
            }
        });
        c.add(b);
    }
    pub fn values(&self) -> Vec<T> {
        self.data.values.borrow().iter().map(|v| v.0.clone()).collect()
    }
    /// The radio buttons in the same order as the values.
    pub fn buttons(&self) -> Vec<Component> {
        self.data.values.borrow().iter().map(|v| v.1).collect()
    }
    /// The radio button of a value.
    pub fn button(&self, value: &T) -> Option<Component> {
        self.data.values.borrow().iter().find(|v| v.0 == *value).map(|v| v.1)
    }
    pub fn selected_button(&self) -> Option<Component> {
        self.data.group.selection()
    }
    pub fn selected_value(&self) -> Option<T> {
        let b = self.selected_button()?;
        self.data.values.borrow().iter().find(|v| v.1 == b).map(|v| v.0.clone())
    }
    /// Selects a value; returns false if the group does not contain it.
    pub fn set_selected_value(&self, value: &T) -> bool {
        let b = self.button(value);
        if let Some(b) = b {
            b.set_selected(true);
        }
        b.is_some()
    }
    /// Enables or disables all radio buttons.
    pub fn set_enabled(&self, enabled: bool) {
        self.component.set_enabled(enabled);
        self.buttons().iter().for_each(|b| b.set_enabled(enabled));
    }
}

//---- JXColorSelectionButton ----

struct ColorData {
    color: Cell<Color>,
}

component_type! {
    /// A button that shows a color as circle, and which opens a color chooser
    /// (`JXColorSelectionButton`).
    ///
    /// Fires [change listeners](Component::on_change) if the color was changed.
    JXColorSelectionButton, ColorData
}

impl JXColorSelectionButton {
    pub fn new(color: Color) -> JXColorSelectionButton {
        let c = Component::button("");
        let b = JXColorSelectionButton::attach(c, ColorData { color: Cell::new(color) });
        c.set_ui_factory(|_| Rc::new(FlatColorSelectionButtonUI(flatlaf::ui::flat::button::FlatButtonUI::new())));
        c.on_action(|c| {
            let Some(b) = JXColorSelectionButton::of(c) else { return };
            color_chooser::show_dialog(Some(c), &crate::strings::text("ColorSelectionButton.title"), b.color(), move |color| {
                if let Some(color) = color.filter(|_| c.is_alive()) {
                    b.set_color(color);
                }
            });
        });
        b
    }
    pub fn color(&self) -> Color {
        self.data.color.get()
    }
    pub fn set_color(&self, c: Color) {
        if self.data.color.replace(c) != c {
            self.component.fire(ListenerKind::Change);
            self.component.repaint();
        }
    }
}

/// Button that paints a circle filled with the color.
struct FlatColorSelectionButtonUI(flatlaf::ui::flat::button::FlatButtonUI);

const SWATCH_SIZE: Dimension = Dimension { width: 88, height: 41 };
const SWATCH_INSET: f32 = 3.0;

impl ComponentUI for FlatColorSelectionButtonUI {
    fn install_ui(&self, c: Component) {
        self.0.install_ui(c);
        c.set_prop("contentAreaFilled", false);
        c.set_prop("borderPainted", false);
    }
    fn uninstall_ui(&self, c: Component) {
        self.0.uninstall_ui(c);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(b) = JXColorSelectionButton::of(c) else { return };
        let old = fuu::set_rendering_hints(g);
        let inset = scale_f(SWATCH_INSET);
        let d = c.width().min(c.height()) as f32 - inset * 2.0;
        let lw = scale_f(1.0);
        let color = |key: &str| ui_manager::get_color(key);
        let border = if c.has_focus() { color("Component.focusColor").or_else(|| color("Component.focusedBorderColor")) } else { color("Component.borderColor") };
        if let Some(border) = border {
            g.set_color(border);
            g.fill(&fuu::create_component_rectangle(inset, inset, d, d, d));
        }
        let fill = if c.is_enabled() { b.color() } else { color("Button.disabledText").unwrap_or(Color::rgb(128, 128, 128)) };
        g.set_color(fill.with_alpha(255));
        g.fill(&fuu::create_component_rectangle(inset + lw, inset + lw, d - 2.0 * lw, d - 2.0 * lw, d - 2.0 * lw));
        fuu::reset_rendering_hints(g, old);
    }
    fn preferred_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(scale(SWATCH_SIZE.width), scale(SWATCH_SIZE.height)))
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(scale(20), scale(20)))
    }
    fn handle_event(&self, c: Component, e: &flatlaf::ui::event::Event) -> bool {
        self.0.handle_event(c, e)
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        self.0.perform_named_action(c, action)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
