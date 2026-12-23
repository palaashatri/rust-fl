//! Labels and buttons (`JLabel`, `AbstractButton`, `ButtonModel`, `ButtonGroup`).

use std::cell::RefCell;
use std::rc::Rc;

use super::constants::*;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::FontMetrics;
use crate::icons::Icon;
use crate::style_fields;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::{Event, KeyEventKind, MouseEventKind};
use crate::util::geom::{Dimension, Insets, Rectangle};

style_fields! {
    /// Properties of labels, buttons and menu items.
    pub struct LabeledProps {
        "text" text: Option<String> = None,
        "icon" icon: Option<Rc<dyn Icon>> = None,
        "disabledIcon" disabled_icon: Option<Rc<dyn Icon>> = None,
        "pressedIcon" pressed_icon: Option<Rc<dyn Icon>> = None,
        "selectedIcon" selected_icon: Option<Rc<dyn Icon>> = None,
        "disabledSelectedIcon" disabled_selected_icon: Option<Rc<dyn Icon>> = None,
        "rolloverIcon" rollover_icon: Option<Rc<dyn Icon>> = None,
        "rolloverSelectedIcon" rollover_selected_icon: Option<Rc<dyn Icon>> = None,
        "horizontalAlignment" horizontal_alignment: i32 = CENTER,
        "verticalAlignment" vertical_alignment: i32 = CENTER,
        "horizontalTextPosition" horizontal_text_position: i32 = TRAILING,
        "verticalTextPosition" vertical_text_position: i32 = CENTER,
        "iconTextGap" icon_text_gap: i32 = 4,
        "margin" margin: Option<Insets> = None,
        "borderPainted" border_painted: bool = true,
        "contentAreaFilled" content_area_filled: bool = true,
        "focusPainted" focus_painted: bool = true,
        "rolloverEnabled" rollover_enabled: bool = true,
        "displayedMnemonicIndex" displayed_mnemonic_index: i32 = -1,
        "mnemonic" mnemonic: i32 = 0,
        "actionCommand" action_command: Option<String> = None,
        "accelerator" accelerator: Option<String> = None,
        "defaultCapable" default_capable: bool = true,
        // button model
        "armed" armed: bool = false,
        "pressed" pressed: bool = false,
        "rollover" rollover: bool = false,
        "selected" selected: bool = false,
    }
}

impl Component {
    /// Creates a label.
    pub fn label(text: &str) -> Component {
        let c = Component::new(Kind::Label);
        c.set_text(text);
        c
    }
    /// Creates a button.
    pub fn button(text: &str) -> Component {
        let c = Component::new(Kind::Button);
        c.set_text(text);
        c
    }
    /// Creates a toggle button.
    pub fn toggle_button(text: &str) -> Component {
        let c = Component::new(Kind::ToggleButton);
        c.set_text(text);
        c
    }
    /// Creates a check box.
    pub fn check_box(text: &str) -> Component {
        let c = Component::new(Kind::CheckBox);
        c.set_text(text);
        c
    }
    /// Creates a radio button.
    pub fn radio_button(text: &str) -> Component {
        let c = Component::new(Kind::RadioButton);
        c.set_text(text);
        c
    }
    fn labeled(self) -> Option<Rc<LabeledProps>> {
        self.props::<LabeledProps>()
    }
    pub fn text(self) -> String {
        if let Some(p) = self.labeled() {
            return p.text.get().unwrap_or_default();
        }
        self.document_text().or_else(|| self.prop_str("text")).unwrap_or_default()
    }
    pub fn set_text(self, text: &str) {
        if self.kind().is_text_component() {
            return self.set_document_text(text);
        }
        self.set_prop("text", text);
        if self.labeled().is_some() {
            self.update_displayed_mnemonic_index();
        }
    }
    pub fn icon(self) -> Option<Rc<dyn Icon>> {
        if let Some(p) = self.props::<super::option_pane::OptionPaneProps>() {
            return p.icon.get();
        }
        self.labeled().and_then(|p| p.icon.get())
    }
    pub fn set_icon(self, icon: Option<Rc<dyn Icon>>) {
        self.set_prop("icon", icon);
    }
    /// `AbstractButton.isSelected()`
    pub fn is_selected(self) -> bool {
        self.labeled().map(|p| p.selected.get()).unwrap_or(false)
    }
    pub fn is_pressed(self) -> bool {
        self.labeled().map(|p| p.pressed.get()).unwrap_or(false)
    }
    pub fn is_armed(self) -> bool {
        self.labeled().map(|p| p.armed.get()).unwrap_or(false)
    }
    pub fn is_rollover(self) -> bool {
        self.labeled().map(|p| p.rollover.get()).unwrap_or(false)
    }
    /// Sets a button model state without revalidating.
    fn set_state(self, name: &'static str, v: bool) -> bool {
        let Some(p) = self.labeled() else { return false };
        let f = match name {
            "armed" => &p.armed,
            "pressed" => &p.pressed,
            "rollover" => &p.rollover,
            _ => &p.selected,
        };
        if f.replace(v) == v {
            return false;
        }
        self.fire_property_change(name, &Value::Bool(!v), &Value::Bool(v));
        self.repaint();
        if name == "rollover" {
            crate::ui::flat::tool_bar::repaint_button_group(self);
        }
        true
    }
    pub fn set_armed(self, v: bool) {
        self.set_state("armed", v);
    }
    pub fn set_pressed(self, v: bool) {
        self.set_state("pressed", v);
    }
    pub fn set_rollover(self, v: bool) {
        self.set_state("rollover", v);
    }
    /// Selects/deselects a toggle button, check box, radio button or menu item
    /// (respects button groups).
    pub fn set_selected(self, v: bool) {
        if v == self.is_selected() {
            return;
        }
        if let Some(g) = button_group(self) {
            if v {
                let old = g.selection.replace(Some(self));
                if let Some(o) = old {
                    if o != self && o.is_alive() && o.set_state("selected", false) {
                        o.fire(ListenerKind::Change);
                    }
                }
            } else if *g.selection.borrow() == Some(self) {
                // selected button of a group can not be deselected
                return;
            }
        }
        if self.set_state("selected", v) {
            self.fire(ListenerKind::Change);
        }
    }
    pub fn action_command(self) -> String {
        self.labeled().and_then(|p| p.action_command.get()).unwrap_or_else(|| self.text())
    }
    /// `JButton.isDefaultButton()`
    pub fn is_default_button(self) -> bool {
        self.kind() == Kind::Button && (self.client_property_bool(SHOWN_AS_DEFAULT, false) || super::button::default_button_of(self) == Some(self))
    }
    /// Lets a button always look like a default button.
    pub fn set_shown_as_default(self, v: bool) {
        self.put_client_property(SHOWN_AS_DEFAULT, v);
        self.repaint();
    }
    /// Sets mnemonic (e.g. `'F'`).
    pub fn set_mnemonic(self, ch: char) {
        self.set_prop("mnemonic", ch.to_ascii_uppercase() as i32);
        self.update_displayed_mnemonic_index();
    }
    fn update_displayed_mnemonic_index(self) {
        let Some(p) = self.labeled() else { return };
        let m = p.mnemonic.get();
        let idx = if m == 0 {
            -1
        } else {
            let mc = char::from_u32(m as u32).unwrap_or(' ').to_ascii_uppercase();
            let t = self.text();
            // prefer exact match of upper case char (like SwingUtilities.findDisplayedMnemonicIndex)
            let uc = t.chars().position(|c| c == mc);
            let lc = t.chars().position(|c| c == mc.to_ascii_lowercase());
            match (uc, lc) {
                (None, None) => -1,
                (Some(a), Some(b)) => a.min(b) as i32,
                (a, b) => a.or(b).unwrap() as i32,
            }
        };
        p.displayed_mnemonic_index.set(idx);
    }
    /// Clicks a button programmatically (fires action).
    pub fn do_click(self) {
        if !self.is_enabled() {
            return;
        }
        self.set_armed(true);
        self.set_pressed(true);
        release(self);
    }
}

//---- default button ----

/// Client property on root pane that holds the default button.
const DEFAULT_BUTTON: &str = "__flatlaf.defaultButton";

struct DefaultButton(Component);

/// Sets the default button of the window/root pane (`JRootPane.setDefaultButton()`).
pub fn set_default_button(root: Component, b: Option<Component>) {
    let old = default_button(root);
    root.put_client_property(DEFAULT_BUTTON, b.map(|b| Value::Object(Rc::new(DefaultButton(b)))).unwrap_or(Value::Null));
    for b in [old, b].into_iter().flatten() {
        if b.is_alive() {
            b.revalidate();
            b.repaint();
        }
    }
}
pub fn default_button(root: Component) -> Option<Component> {
    root.client_property(DEFAULT_BUTTON).as_object::<DefaultButton>().map(|d| d.0)
}
pub(crate) fn default_button_of(c: Component) -> Option<Component> {
    let mut p = Some(c);
    while let Some(x) = p {
        if let Some(b) = default_button(x) {
            return Some(b);
        }
        p = x.parent();
    }
    None
}

//---- button group ----

/// Button group (`ButtonGroup`).
#[derive(Clone, Default)]
pub struct ButtonGroup {
    buttons: Rc<RefCell<Vec<Component>>>,
    selection: Rc<RefCell<Option<Component>>>,
}

const SHOWN_AS_DEFAULT: &str = "__flatlaf.shownAsDefault";
const BUTTON_GROUP: &str = "__flatlaf.buttonGroup";

impl ButtonGroup {
    pub fn new() -> ButtonGroup {
        ButtonGroup::default()
    }
    pub fn add(&self, b: Component) {
        self.buttons.borrow_mut().push(b);
        if b.is_selected() {
            if self.selection.borrow().is_none() {
                *self.selection.borrow_mut() = Some(b);
            } else {
                b.set_state("selected", false);
            }
        }
        b.put_client_property(BUTTON_GROUP, Value::Object(Rc::new(self.clone())));
    }
    pub fn remove(&self, b: Component) {
        self.buttons.borrow_mut().retain(|x| *x != b);
        if self.selection() == Some(b) {
            self.selection.take();
        }
        b.put_client_property(BUTTON_GROUP, Value::Null);
    }
    pub fn buttons(&self) -> Vec<Component> {
        self.buttons.borrow().iter().copied().filter(|b| b.is_alive()).collect()
    }
    pub fn selection(&self) -> Option<Component> {
        *self.selection.borrow()
    }
    pub fn clear_selection(&self) {
        if let Some(b) = self.selection.take() {
            b.set_state("selected", false);
        }
    }
}

pub fn button_group(b: Component) -> Option<ButtonGroup> {
    b.client_property(BUTTON_GROUP).as_object::<ButtonGroup>().cloned()
}

//---- toggle handler ----

/// Function that changes the state of a toggle button when it is clicked.
pub type ToggleHandler = Rc<dyn Fn(Component)>;

const TOGGLE_HANDLER: &str = "__flatlaf.toggleHandler";

/// Replaces what happens if a toggle button or check box is clicked, e.g. for buttons that have
/// more than two states (replaces overriding `ToggleButtonModel.setSelected()`).
pub fn set_toggle_handler(c: Component, handler: Option<ToggleHandler>) {
    c.put_client_property(TOGGLE_HANDLER, handler.map(|f| Value::Object(Rc::new(f))));
}

//---- behavior (BasicButtonListener) ----

/// Performs an action of `Button.focusInputMap`.
pub fn perform_action(c: Component, action: &str) -> bool {
    match action {
        "pressed" => {
            c.set_armed(true);
            c.set_pressed(true);
        }
        "released" => {
            if c.is_pressed() {
                release(c);
            }
        }
        _ => return false,
    }
    true
}

pub(crate) fn release(c: Component) {
    let fire = c.is_armed() && c.is_pressed();
    c.set_pressed(false);
    c.set_armed(false);
    if fire {
        if c.kind().is_toggle() {
            let handler = c.client_property(TOGGLE_HANDLER);
            match handler.as_object::<ToggleHandler>() {
                Some(f) => (f.clone())(c),
                None => c.set_selected(!c.is_selected()),
            }
        }
        if !c.is_alive() {
            return;
        }
        c.fire(ListenerKind::Action);
    }
}

/// Default mouse and keyboard behavior of buttons.
pub fn handle_button_event(c: Component, e: &Event) -> bool {
    match e {
        Event::Mouse(m) => {
            let inside = c.contains(m.x, m.y);
            match m.kind {
                MouseEventKind::Pressed if m.is_left() => {
                    if !c.is_enabled() {
                        return true;
                    }
                    c.set_armed(true);
                    c.set_pressed(true);
                    if c.is_focusable() && !c.has_focus() && c.client_property_bool("requestFocusEnabled", true) {
                        c.request_focus();
                    }
                    true
                }
                MouseEventKind::Dragged => {
                    if c.is_pressed() {
                        c.set_armed(inside);
                    }
                    true
                }
                MouseEventKind::Released if m.is_left() => {
                    if c.is_pressed() {
                        release(c);
                    }
                    true
                }
                MouseEventKind::Entered => {
                    if c.prop_bool("rolloverEnabled") {
                        c.set_rollover(true);
                    }
                    if c.is_pressed() {
                        c.set_armed(true);
                    }
                    false
                }
                MouseEventKind::Exited => {
                    c.set_rollover(false);
                    c.set_armed(false);
                    false
                }
                _ => false,
            }
        }
        Event::Key(k) => {
            if !c.is_enabled() || k.kind == KeyEventKind::Typed {
                return false;
            }
            let id = format!("{}.focusInputMap", c.kind().defaults_prefix());
            crate::laf::input_maps::lookup_action(&id, &k.key_stroke()).is_some_and(|a| perform_action(c, &a))
        }
        Event::Focus(f) => {
            if !f.gained {
                c.set_armed(false);
                c.set_pressed(false);
            }
            c.repaint();
            false
        }
        _ => false,
    }
}

//---- layout ----

/// Result of [`layout_compound_label`].
#[derive(Clone, Debug, Default)]
pub struct LabelLayout {
    pub text: String,
    pub icon_rect: Rectangle,
    pub text_rect: Rectangle,
}

/// Input of [`layout_compound_label`].
pub struct LabelSpec<'a> {
    pub ltr: bool,
    pub text: Option<&'a str>,
    pub icon_size: Option<Dimension>,
    pub vertical_alignment: i32,
    pub horizontal_alignment: i32,
    pub vertical_text_position: i32,
    pub horizontal_text_position: i32,
    pub icon_text_gap: i32,
}

/// Port of `SwingUtilities.layoutCompoundLabel()`.
pub fn layout_compound_label(fm: &FontMetrics, s: &LabelSpec, view: Rectangle) -> LabelLayout {
    let resolve = |v: i32| match v {
        LEADING => {
            if s.ltr {
                LEFT
            } else {
                RIGHT
            }
        }
        TRAILING => {
            if s.ltr {
                RIGHT
            } else {
                LEFT
            }
        }
        v => v,
    };
    let halign = resolve(s.horizontal_alignment);
    let htpos = resolve(s.horizontal_text_position);
    let (iw, ih) = s.icon_size.map(|d| (d.width, d.height)).unwrap_or((0, 0));
    let empty = s.text.map(|t| t.is_empty()).unwrap_or(true);
    let mut text = s.text.unwrap_or("").to_string();
    let (mut tw, mut th) = (0, 0);
    let mut gap = 0;
    if !empty {
        gap = if s.icon_size.is_none() { 0 } else { s.icon_text_gap };
        let avail = if htpos == CENTER { view.width } else { view.width - (iw + gap) };
        let html = super::html::HtmlView::get(&text, fm.font());
        if let Some(v) = &html {
            tw = v.width.min(avail.max(0));
        } else {
            tw = fm.string_width(&text);
        }
        if html.is_none() && tw > avail {
            text = crate::ui::flat_ui_utils::clip_string_if_necessary(fm, &text, avail);
            tw = fm.string_width(&text);
        }
        th = html.map_or(fm.height(), |v| v.height_for_width(tw));
    }
    let ty = match s.vertical_text_position {
        TOP => {
            if htpos != CENTER {
                0
            } else {
                -(th + gap)
            }
        }
        CENTER => ih / 2 - th / 2,
        _ => {
            if htpos != CENTER {
                ih - th
            } else {
                ih + gap
            }
        }
    };
    let tx = match htpos {
        LEFT => -(tw + gap),
        CENTER => iw / 2 - tw / 2,
        _ => iw + gap,
    };
    let lx = tx.min(0);
    let lw = iw.max(tx + tw) - lx;
    let ly = ty.min(0);
    let lh = ih.max(ty + th) - ly;
    let dy = match s.vertical_alignment {
        TOP => view.y - ly,
        CENTER => view.y + view.height / 2 - (ly + lh / 2),
        _ => view.y + view.height - (ly + lh),
    };
    let dx = match halign {
        LEFT => view.x - lx,
        RIGHT => view.x + view.width - (lx + lw),
        _ => view.x + view.width / 2 - (lx + lw / 2),
    };
    LabelLayout { text, icon_rect: Rectangle::new(dx, dy, iw, ih), text_rect: Rectangle::new(tx + dx, ty + dy, tw, th) }
}

/// Layouts text and icon of a label or button within the given view rectangle.
pub fn layout_labeled(c: Component, fm: &FontMetrics, icon: Option<&Rc<dyn Icon>>, gap: i32, view: Rectangle) -> LabelLayout {
    let Some(p) = c.props::<LabeledProps>() else { return LabelLayout::default() };
    let text = p.text.get();
    layout_compound_label(
        fm,
        &LabelSpec {
            ltr: c.is_left_to_right(),
            text: text.as_deref(),
            icon_size: icon.map(|i| Dimension::new(i.icon_width(), i.icon_height())),
            vertical_alignment: p.vertical_alignment.get(),
            horizontal_alignment: p.horizontal_alignment.get(),
            vertical_text_position: p.vertical_text_position.get(),
            horizontal_text_position: p.horizontal_text_position.get(),
            icon_text_gap: gap,
        },
        view,
    )
}

/// Preferred size without insets (`BasicGraphicsUtils.getPreferredButtonSize()`).
pub fn preferred_labeled_size(c: Component, icon: Option<&Rc<dyn Icon>>, gap: i32) -> Dimension {
    let fm = c.font_metrics();
    let l = layout_labeled(c, &fm, icon, gap, Rectangle::new(0, 0, i16::MAX as i32, i16::MAX as i32));
    let r = l.icon_rect.union(&l.text_rect);
    let mut d = Dimension::new(r.width, r.height);
    if l.icon_rect.width == 0 && l.icon_rect.height == 0 {
        d = Dimension::new(l.text_rect.width, l.text_rect.height);
    } else if l.text_rect.width == 0 && l.text_rect.height == 0 {
        d = Dimension::new(l.icon_rect.width, l.icon_rect.height);
    }
    d
}

/// Icon to paint for the current button state (`BasicButtonUI.paintIcon()`).
/// `None` for the second value means that the default disabled icon should be created.
pub fn icon_for_state(c: Component) -> Option<Rc<dyn Icon>> {
    let p = c.props::<LabeledProps>()?;
    let icon = p.icon.get();
    let sel = p.selected.get();
    let i = if !c.is_enabled() {
        let d = if sel { p.disabled_selected_icon.get().or_else(|| p.selected_icon.get()) } else { None };
        d.or_else(|| p.disabled_icon.get()).or_else(|| icon.clone().and_then(|i| crate::icons::disabled_icon(c, i)).or_else(|| icon.clone()))
    } else if p.pressed.get() && p.armed.get() {
        p.pressed_icon.get().or(if sel { p.selected_icon.get() } else { None })
    } else if p.rollover_enabled.get() && p.rollover.get() {
        (if sel { p.rollover_selected_icon.get().or_else(|| p.selected_icon.get()) } else { None }).or_else(|| p.rollover_icon.get())
    } else if sel {
        p.selected_icon.get()
    } else {
        None
    };
    i.or(icon)
}

/// Installs colors, font, margin and border from UI defaults (`BasicButtonUI.installDefaults()`).
pub fn install_defaults(c: Component, prefix: &str) {
    crate::ui::install_colors_and_font(c, prefix);
    crate::ui::install_border(c, prefix);
    c.install_prop("rolloverEnabled", ui_manager::get_bool_or(&format!("{}rollover", prefix), true));
    c.install_prop("margin", ui_manager::get_insets(&format!("{}margin", prefix)));
}
