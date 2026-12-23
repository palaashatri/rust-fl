//! Labels, text fields and toggle buttons with several lines or additional parts.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::icons::Icon;
use flatlaf::laf::client_properties::{COMPONENT_FOCUS_OWNER, PLACEHOLDER_TEXT};
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::text;
use flatlaf::ui::border::{Border, CompoundBorder, FlatEmptyBorder};
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::{ui_manager, Component, Dimension, Point, Value};

struct NoData;

component_type! {
    /// A label that wraps its text (`MultilineLabel`). It is a text area that looks like a label.
    MultilineLabel, NoData
}

impl MultilineLabel {
    pub fn new(text: &str) -> MultilineLabel {
        let c = Component::text_area(text, 0, 0);
        c.set_editable(false);
        c.set_focusable(false);
        c.set_prop("lineWrap", true);
        c.set_prop("wrapStyleWord", true);
        let adjust = |c: Component| {
            c.set_opaque(false);
            c.set_border(None);
            c.set_font_ex(ui_manager::get_font("Label.font"), true);
            c.set_foreground_ex(ui_manager::get_color("Label.foreground"), true);
        };
        adjust(c);
        c.add_property_listener(Rc::new(move |c, name, _, _| {
            if name == "UI" {
                adjust(c);
            }
        }));
        // allow layout managers to make it smaller, so that text wraps
        c.set_size_filter(|c, kind, d| match kind {
            flatlaf::ui::component::SizeKind::Minimum => Dimension::new(d.width.min(c.font_metrics().char_width('m')), d.height),
            _ => d,
        });
        MultilineLabel::attach(c, NoData)
    }
}

struct AutoData {
    min: Cell<i32>,
    max: Cell<i32>,
}

component_type! {
    /// A text area that changes its number of rows with the number of lines (`AutoResizingTextArea`).
    /// Fires the property change `"rows"`.
    AutoResizingTextArea, AutoData
}

impl AutoResizingTextArea {
    pub const DEFAULT_MIN_ROWS: i32 = 1;
    pub const DEFAULT_MAX_ROWS: i32 = 20;

    pub fn new(text: &str, min_rows: i32, max_rows: i32, columns: i32) -> AutoResizingTextArea {
        let c = Component::text_area(text, min_rows, columns);
        let t = AutoResizingTextArea::attach(c, AutoData { min: Cell::new(min_rows), max: Cell::new(max_rows) });
        c.on_text_change(|c| {
            if let Some(t) = AutoResizingTextArea::of(c) {
                t.update_rows();
            }
        });
        t.update_rows();
        t
    }
    pub fn rows(&self) -> i32 {
        self.component.prop_int("rows")
    }
    pub fn min_rows(&self) -> i32 {
        self.data.min.get()
    }
    pub fn set_min_rows(&self, v: i32) {
        self.data.min.set(v);
        self.data.max.set(self.data.max.get().max(v));
        self.update_rows();
    }
    pub fn max_rows(&self) -> i32 {
        self.data.max.get()
    }
    pub fn set_max_rows(&self, v: i32) {
        self.data.max.set(v);
        self.data.min.set(self.data.min.get().min(v));
        self.update_rows();
    }
    /// Computes the number of rows for the text. Lines that are wrapped count as several rows.
    pub fn update_rows(&self) {
        let c = self.component;
        let lines = if c.prop_bool("lineWrap") && c.width() > 0 {
            text::text_layout(c, (c.width() - c.insets().width()).max(1)).rows.len()
        } else {
            c.document().map_or(1, |d| d.line_count())
        };
        let (old, rows) = (self.rows(), (lines as i32).max(self.min_rows()).min(self.max_rows()));
        if rows != old {
            c.set_prop("rows", rows);
            c.fire_property_change("rows", &Value::Int(old), &Value::Int(rows));
            // the size of a surrounding scroll pane changes too
            c.revalidate();
            if let Some(p) = c.parent().and_then(|vp| vp.parent()).and_then(|sp| sp.parent()) {
                p.revalidate();
            }
        }
    }
}

type MenuCustomizer = Rc<dyn Fn(&LabeledTextField, Component)>;

struct LabeledData {
    label: Component,
    field: Component,
    button: Cell<Option<Component>>,
    hint: RefCell<String>,
    hint_when_focused: Cell<bool>,
    customizer: RefCell<Option<MenuCustomizer>>,
    menu_key: RefCell<Option<KeyStroke>>,
}

component_type! {
    /// A text field with a label or icon at the left side, a hint, and optionally a button at the
    /// right side (`LabeledTextField`). The border is around all parts.
    LabeledTextField, LabeledData
}

impl LabeledTextField {
    pub fn new(icon: Option<Rc<dyn Icon>>, label: &str) -> LabeledTextField {
        let c = Component::panel(BorderLayout::new(3, 3));
        let (l, field) = (Component::label(label), Component::text_field("", 20));
        l.set_icon(icon);
        field.set_border(None);
        field.set_opaque(false);
        c.add_to(l, "Before");
        c.add_to(field, "Center");
        let f = LabeledTextField::attach(
            c,
            LabeledData {
                label: l,
                field,
                button: Cell::new(None),
                hint: RefCell::default(),
                hint_when_focused: Cell::new(false),
                customizer: RefCell::default(),
                menu_key: RefCell::new(KeyStroke::parse("alt DOWN")),
            },
        );
        let adjust = |c: Component| {
            let padding: Rc<dyn Border> = Rc::new(FlatEmptyBorder::new_tlbr(2, 4, 2, 4));
            c.set_border_ex(Some(Rc::new(CompoundBorder::new(ui_manager::get_border("TextField.border"), Some(padding)))), true);
            c.set_background_ex(ui_manager::get_color("TextField.background"), true);
        };
        adjust(c);
        c.add_property_listener(Rc::new(move |c, name, _, _| match name {
            "UI" => adjust(c),
            "enabled" => {
                let v = c.is_enabled();
                c.set_background_ex(ui_manager::get_color(if v { "TextField.background" } else { "TextField.disabledBackground" }), true);
                c.children().into_iter().for_each(|k| k.set_enabled(v));
            }
            _ => {}
        }));
        // the border shows the focus of the text field
        let focused: Rc<dyn Fn(Component) -> bool> = Rc::new(|c| c.has_focus_within());
        c.put_client_property(COMPONENT_FOCUS_OWNER, Value::Object(Rc::new(focused)));
        flatlaf::ui::add_event_handler(
            field,
            Rc::new(move |_, e| {
                let Some(f) = LabeledTextField::of(c) else { return false };
                match e {
                    Event::Focus(e) => {
                        f.update_hint(e.gained);
                        c.repaint();
                    }
                    Event::Key(k) if f.data.menu_key.borrow().as_ref().is_some_and(|m| m.matches(k)) => return f.show_context_menu(),
                    _ => {}
                }
                false
            }),
        );
        flatlaf::ui::add_event_handler(
            l,
            Rc::new(move |_, e| match e {
                Event::Mouse(m) if m.kind == MouseEventKind::Pressed && m.is_left() => {
                    if let Some(f) = LabeledTextField::of(c) {
                        if !f.show_context_menu() {
                            f.data.field.request_focus();
                        }
                    }
                    true
                }
                _ => false,
            }),
        );
        f
    }
    fn update_hint(&self, focused: bool) {
        let hint = self.data.hint.borrow().clone();
        let show = !hint.is_empty() && (!focused || self.data.hint_when_focused.get());
        self.data.field.put_client_property(PLACEHOLDER_TEXT, if show { Value::str(&hint) } else { Value::Null });
    }
    /// Shows the context menu if there is a [customizer](LabeledTextField::set_popup_menu_customizer) that adds items.
    fn show_context_menu(&self) -> bool {
        let Some(f) = self.data.customizer.borrow().clone() else { return false };
        let menu = Component::new_popup_menu();
        f(self, menu);
        if menu.child_count() == 0 {
            menu.dispose();
            return false;
        }
        let at = self.context_menu_location();
        menu.show_popup(self.component, at.x, at.y);
        true
    }
    fn context_menu_location(&self) -> Point {
        Point::new(self.data.label.x(), self.component.height() - self.component.insets().bottom)
    }
    pub fn label(&self) -> Component {
        self.data.label
    }
    pub fn text_field(&self) -> Component {
        self.data.field
    }
    pub fn button(&self) -> Option<Component> {
        self.data.button.get()
    }
    /// Sets the component at the right side.
    pub fn set_button(&self, b: Option<Component>) {
        if let Some(old) = self.data.button.replace(b) {
            self.component.remove(old);
        }
        if let Some(b) = b {
            self.component.add_to(b, "After");
        }
        self.component.revalidate();
    }
    pub fn field_text(&self) -> String {
        self.data.field.text()
    }
    pub fn set_field_text(&self, t: &str) {
        self.data.field.set_text(t);
    }
    pub fn set_columns(&self, columns: i32) {
        self.data.field.set_prop("columns", columns);
        self.data.field.revalidate();
    }
    /// Text that is shown if the text field is empty.
    pub fn hint_text(&self) -> String {
        self.data.hint.borrow().clone()
    }
    pub fn set_hint_text(&self, t: &str) {
        *self.data.hint.borrow_mut() = t.to_string();
        self.update_hint(self.data.field.has_focus());
    }
    /// Whether the hint is also shown if the text field is focused.
    pub fn is_show_hint_text_when_focused(&self) -> bool {
        self.data.hint_when_focused.get()
    }
    pub fn set_show_hint_text_when_focused(&self, v: bool) {
        self.data.hint_when_focused.set(v);
        self.update_hint(self.data.field.has_focus());
    }
    /// Adds the items to the menu that is shown if the user clicks the label or presses `alt DOWN`.
    pub fn set_popup_menu_customizer(&self, f: impl Fn(&LabeledTextField, Component) + 'static) {
        *self.data.customizer.borrow_mut() = Some(Rc::new(f));
    }
    pub fn set_context_menu_key_stroke(&self, k: Option<KeyStroke>) {
        *self.data.menu_key.borrow_mut() = k;
    }
}

struct MultilineData {
    toggle: Component,
    label: MultilineLabel,
}

component_type! {
    /// A check box or radio button with a text that is wrapped (`MultilineToggleButton`).
    MultilineToggleButton, MultilineData
}

impl MultilineToggleButton {
    pub fn check_box(text: &str) -> MultilineToggleButton {
        MultilineToggleButton::new(Component::check_box(""), text)
    }
    pub fn radio_button(text: &str) -> MultilineToggleButton {
        MultilineToggleButton::new(Component::radio_button(""), text)
    }
    fn new(toggle: Component, text: &str) -> MultilineToggleButton {
        let c = Component::panel(BorderLayout::new(0, 0));
        let label = MultilineLabel::new(text);
        c.add_to(toggle, "Before");
        c.add_to(label.component(), "Center");
        let click = Rc::new(move |_: Component, e: &Event| match e {
            Event::Mouse(m) if m.is_left() && toggle.is_enabled() => {
                match m.kind {
                    MouseEventKind::Pressed => toggle.request_focus(),
                    MouseEventKind::Released => toggle.do_click(),
                    _ => return false,
                }
                true
            }
            _ => false,
        });
        flatlaf::ui::add_event_handler(label.component(), click);
        c.add_property_listener(Rc::new(|c, name, _, _| {
            if name == "enabled" {
                c.children().into_iter().for_each(|k| k.set_enabled(c.is_enabled()));
            }
        }));
        toggle.on_change(move |_| c.fire(ListenerKind::Change));
        let b = MultilineToggleButton::attach(c, MultilineData { toggle, label });
        b.set_center_alignment();
        b
    }
    /// The check box or radio button.
    pub fn toggle_button(&self) -> Component {
        self.data.toggle
    }
    pub fn label(&self) -> &MultilineLabel {
        &self.data.label
    }
    /// The check box is beside the first line.
    pub fn set_top_alignment(&self) {
        self.data.toggle.set_prop("verticalAlignment", flatlaf::swing::constants::TOP);
        self.component.repaint();
    }
    /// The check box is centered.
    pub fn set_center_alignment(&self) {
        self.data.toggle.set_prop("verticalAlignment", flatlaf::swing::constants::CENTER);
        self.component.repaint();
    }
}
