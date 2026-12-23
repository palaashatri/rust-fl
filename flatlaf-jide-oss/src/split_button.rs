//! Buttons that also have a menu (port of `FlatJideSplitButtonUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::icons::Icon;
use flatlaf::laf::input_maps::lookup_action;
use flatlaf::swing::button::{self, LabelLayout};
use flatlaf::swing::constants::{HORIZONTAL, LEADING, VERTICAL};
use flatlaf::swing::menu::PopupMenuEvent;
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::event::{Event, KeyEventKind, MouseEvent, MouseEventKind};
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::{install_opaque, set_ui_class, ComponentUI};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension, Rectangle};

use crate::button::{paint_button_contents, paint_oriented, rotate_insets};
use crate::painter::{ButtonStyle, FlatJidePainter, State};
use crate::popup::popup_menu;

pub(crate) struct Data {
    style: Cell<ButtonStyle>,
    orientation: Cell<i32>,
    popup: Component,
    toggle: bool,
    button_selected: Cell<bool>,
    button_enabled: Cell<bool>,
    always_dropdown: Cell<bool>,
    /// time when the menu was closed, which is used to avoid that clicking on the arrow
    /// button opens the menu again
    closed: Cell<Option<Instant>>,
}

component_type! {
    /// A button that has an additional arrow button, which shows a menu (`JideSplitButton`
    /// and `JideToggleSplitButton`).
    JideSplitButton, Data
}

fn icon(c: Component) -> Option<Rc<dyn Icon>> {
    let icon = button::icon_for_state(c);
    if c.is_enabled() && JideSplitButton::of(c).is_some_and(|b| !b.is_button_enabled()) {
        return icon.map(|i| flatlaf::icons::disabled_icon(c, i.clone()).unwrap_or(i));
    }
    icon
}

impl JideSplitButton {
    pub fn new(text: &str) -> JideSplitButton {
        JideSplitButton::create(text, false)
    }
    /// Creates a `JideToggleSplitButton`.
    pub fn toggle(text: &str) -> JideSplitButton {
        JideSplitButton::create(text, true)
    }
    pub fn with_icon(text: &str, icon: Option<Rc<dyn Icon>>) -> JideSplitButton {
        let b = JideSplitButton::new(text);
        b.set_icon(icon);
        b
    }
    fn create(text: &str, toggle: bool) -> JideSplitButton {
        let c = Component::button(text);
        let popup = popup_menu();
        let data = Data {
            style: Cell::default(),
            orientation: Cell::new(HORIZONTAL),
            popup,
            toggle,
            button_selected: Cell::new(false),
            button_enabled: Cell::new(true),
            always_dropdown: Cell::new(false),
            closed: Cell::new(None),
        };
        let b = JideSplitButton::attach(c, data);
        popup.add_popup_menu_listener(move |_, e| {
            if let Some(b) = Some(c).filter(|c| c.is_alive()).and_then(JideSplitButton::of) {
                match e {
                    PopupMenuEvent::WillBecomeVisible => c.set_selected(true),
                    PopupMenuEvent::WillBecomeInvisible => {
                        c.set_selected(false);
                        b.data.closed.set(Some(Instant::now()));
                    }
                    _ => {}
                }
                c.repaint();
            }
        });
        c.on_dispose(move || {
            if popup.is_alive() {
                popup.dispose();
            }
        });
        c.put_client_property("requestFocusEnabled", false);
        c.set_prop("horizontalAlignment", LEADING);
        set_ui_class(c, "JideSplitButtonUI", |_| Rc::new(FlatJideSplitButtonUI::new()));
        b
    }

    pub fn button_style(&self) -> ButtonStyle {
        self.data.style.get()
    }
    pub fn set_button_style(&self, style: ButtonStyle) {
        self.data.style.set(style);
        self.component.repaint();
    }
    /// `HORIZONTAL` or `VERTICAL`
    pub fn orientation(&self) -> i32 {
        self.data.orientation.get()
    }
    pub fn set_orientation(&self, orientation: i32) {
        self.data.orientation.set(orientation);
        self.component.revalidate();
        self.component.repaint();
    }
    /// Whether the main button is selected.
    pub fn is_button_selected(&self) -> bool {
        self.data.button_selected.get()
    }
    pub fn set_button_selected(&self, selected: bool) {
        if self.data.button_selected.replace(selected) != selected {
            self.component.fire(ListenerKind::Change);
            self.component.repaint();
        }
    }
    /// Whether the main button is enabled. The menu is available if it is disabled.
    pub fn is_button_enabled(&self) -> bool {
        self.data.button_enabled.get()
    }
    pub fn set_button_enabled(&self, enabled: bool) {
        self.data.button_enabled.set(enabled);
        self.component.repaint();
    }
    /// Whether clicking on the main button also shows the menu.
    pub fn is_always_dropdown(&self) -> bool {
        self.data.always_dropdown.get()
    }
    pub fn set_always_dropdown(&self, always: bool) {
        self.data.always_dropdown.set(always);
        self.component.repaint();
    }

    /// The menu.
    pub fn popup_menu(&self) -> Component {
        self.data.popup
    }
    /// Adds an item to the menu.
    pub fn add_item(&self, item: Component) {
        self.data.popup.add(item);
    }
    pub fn is_menu_visible(&self) -> bool {
        self.data.popup.is_popup_visible()
    }
    pub fn show_menu(&self) {
        let (c, popup) = (self.component, self.data.popup);
        if !c.is_enabled() || popup.child_count() == 0 {
            return;
        }
        let ltr = c.is_left_to_right();
        popup.set_left_to_right_tree(ltr);
        let (x, y) = if self.orientation() == VERTICAL {
            (c.width(), 0)
        } else if ltr {
            (0, c.height())
        } else {
            (c.width() - popup.preferred_size().width, c.height())
        };
        popup.show_popup(c, x, y);
    }
    pub fn hide_menu(&self) {
        self.data.popup.hide_popup();
        // only necessary for popups that were closed by pressing the button
        self.data.closed.take();
    }
    fn toggle_menu(&self) {
        let just_closed = self.data.closed.take().is_some_and(|t| t.elapsed() < Duration::from_millis(100));
        if self.is_menu_visible() {
            self.hide_menu();
        } else if !just_closed {
            self.show_menu();
        }
    }
    /// Invokes the action of the main button.
    pub fn click(&self) {
        if self.is_button_enabled() && self.component.is_enabled() {
            if self.data.toggle {
                self.set_button_selected(!self.is_button_selected());
            }
            self.component.fire(ListenerKind::Action);
        }
    }
    fn is_vertical(&self) -> bool {
        self.orientation() == VERTICAL
    }
}

/// Delegate for [`JideSplitButton`]s.
pub struct FlatJideSplitButtonUI {
    painter: FlatJidePainter,
    arrow_type: Option<String>,
    arrow_color: Option<Color>,
    disabled_arrow_color: Option<Color>,
    disabled_foreground: Option<Color>,
    selection_foreground: Option<Color>,
}

impl FlatJideSplitButtonUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatJideSplitButtonUI {
        FlatJideSplitButtonUI {
            painter: FlatJidePainter::new(),
            arrow_type: ui_manager::get_string("Component.arrowType"),
            arrow_color: ui_manager::get_color("JideSplitButton.buttonArrowColor"),
            disabled_arrow_color: ui_manager::get_color("JideSplitButton.buttonDisabledArrowColor"),
            disabled_foreground: ui_manager::get_color("Button.disabledForeground"),
            selection_foreground: ui_manager::get_color("JideSplitButton.selectionForeground"),
        }
    }
    fn arrow_width() -> i32 {
        scale(14)
    }
    /// Bounds of the main button, as if it has horizontal orientation.
    fn button_rect(ltr: bool, w: i32, h: i32) -> Rectangle {
        let a = Self::arrow_width();
        Rectangle::new(if ltr { 0 } else { a - 1 }, 0, w - a + 1, h)
    }
    fn arrow_rect(ltr: bool, w: i32, h: i32) -> Rectangle {
        let a = Self::arrow_width();
        Rectangle::new(if ltr { w - a } else { 0 }, 0, a, h)
    }
    fn is_over_arrow(b: &JideSplitButton, m: &MouseEvent) -> bool {
        let c = b.component();
        let (p, len) = if b.is_vertical() { (m.y, c.height()) } else { (m.x, c.width()) };
        let r = Self::arrow_rect(b.is_vertical() || c.is_left_to_right(), len, 1);
        p >= r.x && p < r.right()
    }
    fn layout(&self, c: Component, vertical: bool, w: i32, h: i32) -> LabelLayout {
        let i = rotate_insets(c.insets(), vertical);
        let ltr = vertical || c.is_left_to_right();
        let a = Self::arrow_width();
        let view = Rectangle::new(i.left + if ltr { 0 } else { a }, i.top, w - i.width() - a, h - i.height());
        let icon = button::icon_for_state(c);
        button::layout_labeled(c, &c.font_metrics(), icon.as_ref(), c.prop_int("iconTextGap"), view)
    }

    fn paint_background(&self, g: &mut Graphics2D, b: &JideSplitButton, w: i32, h: i32) {
        let c = b.component();
        let style = b.button_style();
        let full = Rectangle::new(0, 0, w, h);
        let ltr = b.is_vertical() || c.is_left_to_right();
        let (main, arrow) = (Self::button_rect(ltr, w, h), Self::arrow_rect(ltr, w, h));
        let p = &self.painter;
        if c.is_selected() {
            // menu is visible
            p.paint(g, style, full, full, State::MenuOpen);
            if style == ButtonStyle::Toolbar && !b.is_always_dropdown() {
                p.paint(g, style, full, main, State::MenuOpen);
                p.paint(g, style, full, arrow, State::MenuOpen);
            }
            return;
        }
        let enabled = c.is_enabled();
        let rollover = enabled && c.is_rollover();
        let pressed = enabled && c.is_pressed() && c.is_armed();
        let selected = b.is_button_selected();
        if b.is_always_dropdown() && !selected {
            if rollover || style == ButtonStyle::Toolbox {
                p.paint(g, style, full, full, if rollover { State::Rollover } else { State::Default });
            }
            return;
        }
        let main_state = if !enabled || !b.is_button_enabled() {
            State::Default
        } else if pressed || (selected && rollover) {
            State::Pressed
        } else if selected {
            State::Selected
        } else if rollover {
            State::Rollover
        } else {
            State::Default
        };
        let arrow_state = if pressed {
            State::RolloverPlain
        } else if rollover {
            State::Rollover
        } else { State::Default };
        let toolbox = style == ButtonStyle::Toolbox;
        let paint_main = |g: &mut Graphics2D| {
            if main_state != State::Default || toolbox {
                p.paint(g, style, full, main, main_state);
            }
        };
        let paint_arrow = |g: &mut Graphics2D| {
            if arrow_state != State::Default || toolbox || main_state != State::Default {
                p.paint(g, style, full, arrow, arrow_state);
            }
        };
        // separator line is painted if the button is not selected
        if selected && !pressed {
            paint_arrow(g);
            paint_main(g);
        } else {
            paint_main(g);
            paint_arrow(g);
        }
    }

    fn handle_mouse(&self, b: &JideSplitButton, m: &MouseEvent) -> bool {
        let c = b.component();
        match m.kind {
            MouseEventKind::Entered | MouseEventKind::Moved => {
                c.set_rollover(true);
                if m.kind == MouseEventKind::Entered && c.is_pressed() {
                    c.set_armed(true);
                }
                false
            }
            MouseEventKind::Exited => {
                c.set_rollover(false);
                c.set_armed(false);
                false
            }
            MouseEventKind::Pressed if m.is_left() => {
                if c.is_enabled() {
                    if b.is_always_dropdown() || Self::is_over_arrow(b, m) {
                        b.toggle_menu();
                    } else if b.is_button_enabled() {
                        c.set_armed(true);
                        c.set_pressed(true);
                    }
                }
                true
            }
            MouseEventKind::Dragged => {
                if c.is_pressed() {
                    c.set_armed(c.contains(m.x, m.y));
                }
                true
            }
            MouseEventKind::Released if m.is_left() => {
                let click = c.is_pressed() && c.is_armed();
                c.set_pressed(false);
                c.set_armed(false);
                if click {
                    b.click();
                }
                true
            }
            _ => false,
        }
    }
}

impl ComponentUI for FlatJideSplitButtonUI {
    fn install_ui(&self, c: Component) {
        button::install_defaults(c, "JideSplitButton.");
        c.install_prop("iconTextGap", ui_manager::get_int("JideSplitButton.textIconGap"));
        install_opaque(c, false);
        if let Some(b) = JideSplitButton::of(c) {
            // the menu is not a child of the button
            b.data.popup.update_component_tree_ui();
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(b) = JideSplitButton::of(c) else { return };
        let vertical = b.is_vertical();
        let enabled = c.is_enabled();
        paint_oriented(g, c, vertical, true, |g, w, h| self.paint_background(g, &b, w, h));
        let (w, h) = if vertical { (c.height(), c.width()) } else { (c.width(), c.height()) };
        let l = self.layout(c, vertical, w, h);
        let fg = if !enabled || !b.is_button_enabled() {
            self.disabled_foreground
        } else if c.is_selected() {
            self.selection_foreground
        } else {
            c.foreground()
        };
        paint_button_contents(g, c, vertical, &l, icon(c).as_ref(), fg);
        // paint arrow
        if let Some(col) = if enabled { self.arrow_color } else { self.disabled_arrow_color } {
            paint_oriented(g, c, vertical, true, |g, w, h| {
                let r = Self::arrow_rect(vertical || c.is_left_to_right(), w, h);
                let old = fuu::set_rendering_hints(g);
                g.set_color(col);
                fuu::paint_arrow(g, r.x, r.y, r.width, r.height, fuu::SOUTH, fuu::is_chevron(self.arrow_type.as_deref()), 6, 1.0, 0.0, 0.0);
                fuu::reset_rendering_hints(g, old);
            });
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let vertical = JideSplitButton::of(c)?.is_vertical();
        let i = rotate_insets(c.insets(), vertical);
        let icon = button::icon_for_state(c);
        let d = button::preferred_labeled_size(c, icon.as_ref(), c.prop_int("iconTextGap"));
        let (w, h) = (d.width + i.width() + Self::arrow_width(), d.height + i.height());
        Some(if vertical { Dimension::new(h, w) } else { Dimension::new(w, h) })
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        if c.text().is_empty() || JideSplitButton::of(c).is_none_or(|b| b.is_vertical()) {
            return -1;
        }
        self.layout(c, false, w, h).text_rect.y + c.font_metrics().ascent()
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        let Some(b) = JideSplitButton::of(c) else { return false };
        match e {
            Event::Mouse(m) => self.handle_mouse(&b, m),
            Event::Key(k) if k.kind == KeyEventKind::Pressed && c.is_enabled() && k.key == "DOWN" => {
                b.show_menu();
                true
            }
            Event::Key(k) if c.is_enabled() && k.kind != KeyEventKind::Typed => match lookup_action("Button.focusInputMap", &k.key_stroke()).as_deref() {
                Some("pressed") => {
                    if b.is_always_dropdown() {
                        b.show_menu();
                    } else {
                        c.set_armed(true);
                        c.set_pressed(true);
                    }
                    true
                }
                Some("released") => {
                    if c.is_pressed() {
                        c.set_pressed(false);
                        c.set_armed(false);
                        b.click();
                    }
                    true
                }
                _ => false,
            },
            Event::Focus(_) => {
                c.repaint();
                false
            }
            _ => false,
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Button of a [`SplitButtonGroup`].
#[derive(Clone)]
enum GroupButton {
    Split(JideSplitButton),
    /// toggle button, radio button etc.
    Other(Component),
}

impl GroupButton {
    fn component(&self) -> Component {
        match self {
            GroupButton::Split(b) => b.component,
            GroupButton::Other(c) => *c,
        }
    }
    fn is_selected(&self) -> bool {
        match self {
            GroupButton::Split(b) => b.is_button_selected(),
            GroupButton::Other(c) => c.is_selected(),
        }
    }
    fn set_selected(&self, v: bool) {
        match self {
            GroupButton::Split(b) => b.set_button_selected(v),
            GroupButton::Other(c) => c.set_selected(v),
        }
    }
}

#[derive(Default)]
struct GroupData {
    buttons: RefCell<Vec<GroupButton>>,
    selection: Cell<Option<Component>>,
    updating: Cell<bool>,
}

/// Selects only one of several split buttons and toggle buttons (`SplitButtonGroup`).
/// Use [`JideSplitButton::toggle`] for creating the split buttons.
#[derive(Clone, Default)]
pub struct SplitButtonGroup {
    data: Rc<GroupData>,
}

impl SplitButtonGroup {
    pub fn new() -> SplitButtonGroup {
        SplitButtonGroup::default()
    }
    pub fn add(&self, b: &JideSplitButton) {
        self.add_button(GroupButton::Split(b.clone()));
    }
    /// Adds another button that can be selected, e.g. a toggle button.
    pub fn add_toggle_button(&self, b: Component) {
        self.add_button(GroupButton::Other(b));
    }
    fn add_button(&self, b: GroupButton) {
        let c = b.component();
        if b.is_selected() {
            if self.selection().is_none() {
                self.data.selection.set(Some(c));
            } else {
                b.set_selected(false);
            }
        }
        self.data.buttons.borrow_mut().push(b);
        let d = Rc::downgrade(&self.data);
        c.on_change(move |c| {
            if let Some(data) = d.upgrade() {
                SplitButtonGroup { data }.changed(c);
            }
        });
    }
    pub fn remove(&self, b: impl Into<Component>) {
        let c = b.into();
        self.data.buttons.borrow_mut().retain(|b| b.component() != c);
        if self.data.selection.get() == Some(c) {
            self.data.selection.set(None);
        }
    }
    /// The selected button.
    pub fn selection(&self) -> Option<Component> {
        self.data.selection.get().filter(|c| c.is_alive())
    }
    pub fn clear_selection(&self) {
        self.data.selection.set(None);
        self.update();
    }
    fn changed(&self, c: Component) {
        if self.data.updating.get() {
            return;
        }
        let b = self.data.buttons.borrow().iter().find(|b| b.component() == c).cloned();
        let Some(b) = b else { return };
        // clicking on the selected button does not deselect it
        if b.is_selected() != (self.selection() == Some(c)) {
            self.data.selection.set(Some(c));
            self.update();
        }
    }
    fn update(&self) {
        self.data.updating.set(true);
        let (buttons, selection) = (self.data.buttons.borrow().clone(), self.selection());
        for b in buttons.iter().filter(|b| b.component().is_alive()) {
            b.set_selected(selection == Some(b.component()));
        }
        self.data.updating.set(false);
    }
}
