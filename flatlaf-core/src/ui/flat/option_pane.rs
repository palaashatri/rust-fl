//! Option panes (port of `FlatOptionPaneUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::icons::Icon;
use crate::laf::client_properties::TITLE_BAR_SHOW_ICON;
use crate::laf::input_maps;
use crate::swing::button::set_default_button;
use crate::swing::constants::*;
use crate::swing::layout::{BorderLayout, BoxLayout, CENTER as CENTER_AREA, LINE_START};
use crate::swing::option_pane::*;
use crate::swing::window;
use crate::ui::component::{Component, Kind};
use crate::ui::event::{Event, KeyEventKind};
use crate::ui::{install_border, install_colors_and_font, install_opaque, with_ui, ComponentUI, LayoutManager};
use crate::util::geom::Dimension;
use crate::util::ui_scale::scale;

pub struct FlatOptionPaneUI {
    pub show_icon: bool,
    pub icon_message_gap: i32,
    pub message_padding: i32,
    pub max_characters_per_line: i32,
    focus_width: i32,
    same_size_buttons: bool,
    /// containers created by this delegate
    parts: RefCell<Vec<Component>>,
    input: Cell<Option<Component>>,
    initial_focus: Cell<Option<Component>>,
}

/// Layout of the buttons (`BasicOptionPaneUI.ButtonAreaLayout`).
struct ButtonAreaLayout {
    sync_all_widths: bool,
    padding: i32,
    orientation: i32,
    reverse_buttons: bool,
}

impl ButtonAreaLayout {
    fn sizes(&self, p: Component) -> Vec<Dimension> {
        let mut v: Vec<Dimension> = p.children().iter().map(|c| c.preferred_size()).collect();
        if self.sync_all_widths {
            let max = v.iter().fold(Dimension::default(), |m, d| Dimension::new(m.width.max(d.width), m.height.max(d.height)));
            v.fill(max);
        }
        v
    }
    fn width(&self, sizes: &[Dimension]) -> i32 {
        sizes.iter().map(|d| d.width).sum::<i32>() + (sizes.len() as i32 - 1).max(0) * self.padding
    }
}

impl LayoutManager for ButtonAreaLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        let v = self.sizes(p);
        let i = p.insets();
        if v.is_empty() {
            return Dimension::default();
        }
        Dimension::new(self.width(&v) + i.width(), v.iter().map(|d| d.height).max().unwrap_or(0) + i.height())
    }
    fn layout_container(&self, p: Component) {
        let sizes = self.sizes(p);
        let i = p.insets();
        let ltr = p.is_left_to_right();
        let total = self.width(&sizes);
        let orientation = match (self.orientation, ltr) {
            (LEFT, false) => RIGHT,
            (RIGHT, false) => LEFT,
            (o, _) => o,
        };
        let mut x = match orientation {
            LEFT => i.left,
            RIGHT => p.width() - i.right - total,
            _ => (p.width() - total) / 2,
        };
        let mut order: Vec<(Component, Dimension)> = p.children().into_iter().zip(sizes).collect();
        if ltr == self.reverse_buttons {
            order.reverse();
        }
        for (c, d) in order {
            c.set_bounds_xywh(x, i.top, d.width, d.height);
            x += d.width + self.padding;
        }
    }
}

/// Creates the contents again after the message or the options were changed.
pub(crate) fn rebuild(c: Component) {
    with_ui::<FlatOptionPaneUI, _>(c, |ui| {
        ui.uninstall_components();
        ui.install_components(c);
    });
    c.revalidate();
    c.repaint();
}
/// Component that is used for the input of the user.
pub(crate) fn input_component(c: Component) -> Option<Component> {
    with_ui::<FlatOptionPaneUI, _>(c, |ui| ui.input.get()).flatten()
}
/// Moves the focus to the input component or the default button.
pub(crate) fn select_initial_value(c: Component) {
    with_ui::<FlatOptionPaneUI, _>(c, |ui| {
        let initial = ui.initial_focus.get().filter(|b| b.is_alive());
        if let (Some(b), Some(rp)) = (initial.filter(|b| b.kind() == Kind::Button), window::root_pane(c)) {
            set_default_button(rp, Some(b));
        }
        if let Some(f) = ui.input.get().or(initial) {
            f.request_focus();
        }
    });
}
/// Applies the component orientation to a component and all its descendants.
pub(crate) fn apply_component_orientation(c: Component, ltr: bool) {
    c.set_left_to_right(ltr);
    for ch in c.children() {
        apply_component_orientation(ch, ltr);
    }
}

/// `BasicOptionPaneUI.burstStringInto()`
fn burst(s: &str, max: usize, v: &mut Vec<String>) {
    let ch: Vec<char> = s.chars().collect();
    if ch.is_empty() {
        return;
    }
    if ch.len() > max {
        let before = ch[..=max].iter().rposition(|c| *c == ' ').filter(|p| *p > 0);
        let p = before.or_else(|| ch[max..].iter().position(|c| *c == ' ').map(|p| p + max));
        if let Some(p) = p {
            burst(&ch[..p].iter().collect::<String>(), max, v);
            burst(&ch[p + 1..].iter().collect::<String>(), max, v);
            return;
        }
    }
    v.push(s.to_string());
}

impl FlatOptionPaneUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatOptionPaneUI {
        FlatOptionPaneUI {
            show_icon: ui_manager::get_bool("OptionPane.showIcon"),
            icon_message_gap: ui_manager::get_int("OptionPane.iconMessageGap"),
            message_padding: ui_manager::get_int("OptionPane.messagePadding"),
            max_characters_per_line: ui_manager::get_int("OptionPane.maxCharactersPerLine"),
            focus_width: ui_manager::get_int("Component.focusWidth"),
            same_size_buttons: ui_manager::get("OptionPane.sameSizeButtons").as_bool().unwrap_or(true),
            parts: RefCell::new(Vec::new()),
            input: Cell::new(None),
            initial_focus: Cell::new(None),
        }
    }

    /// Creates a transparent panel.
    fn panel(&self, name: &str, layout: Rc<dyn LayoutManager>) -> Component {
        let p = Component::panel(layout);
        p.set_name(Some(name));
        p.set_opaque(false);
        self.parts.borrow_mut().push(p);
        p
    }
    fn own(&self, c: Component) -> Component {
        self.parts.borrow_mut().push(c);
        c
    }

    fn install_components(&self, c: Component) {
        c.add(self.create_message_area(c));
        c.add(self.create_button_area(c));
        apply_component_orientation(c, c.is_left_to_right());
    }
    fn uninstall_components(&self) {
        self.input.set(None);
        self.initial_focus.set(None);
        let parts = self.parts.take();
        // keep components of the application
        for p in parts.iter().filter(|p| p.is_alive()) {
            for ch in p.children().into_iter().filter(|c| !parts.contains(c)) {
                if p.kind() == Kind::Panel {
                    p.remove(ch);
                }
            }
        }
        for p in parts.into_iter().filter(|p| p.is_alive()) {
            p.dispose();
        }
    }

    //---- message area ----

    fn icon(&self, c: Component) -> Option<Rc<dyn Icon>> {
        let icon = c.props::<OptionPaneProps>()?.icon.get();
        icon.or_else(|| {
            let key = match c.prop_int("messageType") {
                ERROR_MESSAGE => "OptionPane.errorIcon",
                INFORMATION_MESSAGE => "OptionPane.informationIcon",
                WARNING_MESSAGE => "OptionPane.warningIcon",
                QUESTION_MESSAGE => "OptionPane.questionIcon",
                _ => return None,
            };
            ui_manager::get_icon(key)
        })
    }

    fn create_message_area(&self, c: Component) -> Component {
        let top = self.panel("OptionPane.messageArea", BorderLayout::new(0, 0));
        top.set_border(ui_manager::get_border("OptionPane.messageAreaBorder"));
        let real_body = self.panel("OptionPane.realBody", BorderLayout::new(0, 0));
        let padding = if self.message_padding > 0 { scale(self.message_padding) } else { 3 };
        let body = self.panel("OptionPane.body", Rc::new(MessageLayout { gap: padding }));
        let icon = self.icon(c);
        if icon.is_some() {
            let sep = self.panel("OptionPane.separator", BorderLayout::new(0, 0));
            let gap = if self.icon_message_gap > 0 { scale(self.icon_message_gap) } else { 15 };
            sep.set_preferred_size(Some(Dimension::new(gap, 1)));
            real_body.add_with(sep, Value::str(LINE_START));
        }
        real_body.add_with(body, Value::str(CENTER_AREA));

        let max = c.prop_int("maxCharactersPerLine");
        let max = if self.max_characters_per_line > 0 && max == i32::MAX { self.max_characters_per_line } else { max }.max(1) as usize;
        let message = model(c).message.borrow().clone();
        if let Some(m) = message {
            self.add_message(body, &m, max);
        }
        if c.prop_bool("wantsInput") {
            let (input, add) = create_input(c);
            self.input.set(Some(input));
            body.add(self.own(add));
        }

        top.add_with(real_body, Value::str(CENTER_AREA));
        if let Some(i) = icon {
            let l = self.own(Component::label(""));
            l.set_icon(Some(i));
            l.set_name(Some("OptionPane.iconLabel"));
            l.set_prop("verticalAlignment", TOP);
            top.add_with(l, Value::str(LINE_START));
        }
        top
    }

    fn configure_label(&self, l: Component) {
        l.set_name(Some("OptionPane.label"));
        if let Some(fg) = ui_manager::get_color("OptionPane.messageForeground") {
            l.set_foreground(Some(fg));
        }
        if let Some(f) = ui_manager::get("OptionPane.messageFont").as_font().cloned() {
            l.set_font(Some(f));
        }
    }
    fn message_label(&self, text: &str) -> Component {
        let l = self.own(Component::label(text));
        self.configure_label(l);
        l
    }

    fn add_message(&self, body: Component, m: &Message, max: usize) {
        match m {
            Message::Component(c) => body.add(*c),
            Message::List(v) => v.iter().for_each(|m| self.add_message(body, m, max)),
            Message::Icon(i) => {
                let l = self.own(Component::label(""));
                l.set_icon(Some(i.clone()));
                l.set_prop("horizontalAlignment", CENTER);
                self.configure_label(l);
                body.add(l);
            }
            Message::Text(s) if crate::swing::is_html(s) => body.add(self.message_label(s)),
            Message::Text(s) if s.contains('\n') => {
                for line in s.split('\n').map(|l| l.trim_end_matches('\r')) {
                    if line.is_empty() {
                        let p = self.panel("OptionPane.break", BorderLayout::new(0, 0));
                        p.set_preferred_size(Some(Dimension::new(1, p.font_or_default().size() + 2)));
                        body.add(p);
                    } else {
                        self.add_message(body, &Message::Text(line.to_string()), max);
                    }
                }
            }
            Message::Text(s) if s.is_empty() => {}
            Message::Text(s) if s.chars().count() > max => {
                let b = self.own(Component::new_raw(Kind::Custom("")));
                b.set_layout(Some(BoxLayout::vertical()));
                b.set_name(Some("OptionPane.verticalBox"));
                let mut v = Vec::new();
                burst(s, max, &mut v);
                v.iter().for_each(|l| b.add(self.message_label(l)));
                body.add(b);
            }
            Message::Text(s) => body.add(self.message_label(s)),
        }
    }

    //---- button area ----

    fn create_button_area(&self, c: Component) -> Component {
        let options = model(c).options.borrow().clone();
        let same_size = self.same_size_buttons && options.iter().flatten().all(|o| !matches!(o, Message::Component(_)));
        let padding = ui_manager::get_int_or("OptionPane.buttonPadding", 6);
        let p = self.panel(
            "OptionPane.buttonArea",
            Rc::new(ButtonAreaLayout {
                sync_all_widths: same_size,
                padding: scale(padding - self.focus_width * 2),
                orientation: ui_manager::get_int_or("OptionPane.buttonOrientation", CENTER),
                reverse_buttons: ui_manager::get_bool("OptionPane.isYesLast"),
            }),
        );
        p.set_border(ui_manager::get_border("OptionPane.buttonAreaBorder"));

        let mut buttons = Vec::new();
        let mut initial = Some(0);
        match options {
            Some(options) => {
                initial = model(c).initial_option.get();
                for o in options {
                    buttons.push(match o {
                        Message::Component(x) => x,
                        Message::Icon(i) => {
                            let b = self.own(Component::button(""));
                            b.set_icon(Some(i));
                            b
                        }
                        Message::Text(t) => self.own(Component::button(&t)),
                        Message::List(_) => continue,
                    });
                }
            }
            None => {
                let names: &[&str] = match c.prop_int("optionType") {
                    YES_NO_OPTION => &["yes", "no"],
                    YES_NO_CANCEL_OPTION => &["yes", "no", "cancel"],
                    OK_CANCEL_OPTION => &["ok", "cancel"],
                    _ => &["ok"],
                };
                let min_width = ui_manager::get_int_or("OptionPane.buttonMinimumWidth", -1);
                for n in names {
                    let b = self.own(Component::button(&ui_manager::get_string(&format!("OptionPane.{n}ButtonText")).unwrap_or_default()));
                    let mnemonic = ui_manager::get(&format!("OptionPane.{n}ButtonMnemonic"));
                    if let Some(m) = mnemonic.as_int().or_else(|| mnemonic.as_str().and_then(|s| s.parse().ok())).and_then(|m| char::from_u32(m as u32)).filter(|m| *m != '\0') {
                        b.set_mnemonic(m);
                    }
                    b.set_icon(ui_manager::get_icon(&format!("OptionPane.{n}Icon")));
                    let d = b.preferred_size();
                    if min_width > d.width {
                        b.set_preferred_size(Some(Dimension::new(min_width, d.height)));
                    }
                    buttons.push(b);
                }
            }
        }
        for (i, b) in buttons.iter().enumerate() {
            p.add(*b);
            if Some(i) == initial {
                self.initial_focus.set(Some(*b));
            }
            if !self.parts.borrow().contains(b) {
                continue;
            }
            b.set_name(Some("OptionPane.button"));
            if let Some(f) = ui_manager::get("OptionPane.buttonFont").as_font().cloned() {
                b.set_font(Some(f));
            }
            b.on_action(move |_| {
                if !c.is_alive() {
                    return;
                }
                let is_standard = model(c).options.borrow().is_none();
                // second button of ok/cancel is cancel
                let v = if is_standard && c.prop_int("optionType") == OK_CANCEL_OPTION && i == 1 { CANCEL_OPTION } else { i as i32 };
                if v == OK_OPTION && c.prop_bool("wantsInput") {
                    c.set_input_value_from_component();
                }
                c.set_option_value(v);
            });
        }
        p
    }
}

impl ComponentUI for FlatOptionPaneUI {
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        if action != "close" {
            return false;
        }
        c.set_option_value(CLOSED_OPTION);
        true
    }
    fn install_ui(&self, c: Component) {
        install_border(c, "OptionPane.");
        install_colors_and_font(c, "OptionPane.");
        install_opaque(c, true);
        c.set_layout(Some(BoxLayout::vertical()));
        self.install_components(c);
    }
    fn uninstall_ui(&self, _c: Component) {
        self.uninstall_components();
    }

    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let d = c.layout()?.preferred_layout_size(c);
        let min = ui_manager::get("OptionPane.minimumSize").as_dimension().unwrap_or(Dimension::new(262, 90));
        Some(Dimension::new(d.width.max(scale(min.width)), d.height.max(scale(min.height))))
    }

    fn property_change(&self, c: Component, name: &str, _old: &Value, new: &Value) {
        match name {
            "componentOrientation" => {
                for ch in c.children() {
                    apply_component_orientation(ch, c.is_left_to_right());
                }
            }
            "ancestor" if !self.show_icon && !new.is_null() => {
                // hide icon in title bar if the option pane is the only component of the window
                if let Some(rp) = window::root_pane(c).filter(|rp| window::content_pane(*rp).child(0) == Some(c)) {
                    rp.put_client_property(TITLE_BAR_SHOW_ICON, Value::Bool(false));
                }
            }
            "messageType" | "optionType" | "icon" | "wantsInput" | "maxCharactersPerLine" => rebuild(c),
            _ => {}
        }
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Key(k) if k.kind == KeyEventKind::Pressed => {
                input_maps::lookup_action("OptionPane.windowBindings", &k.key_stroke()).is_some_and(|a| self.perform_named_action(c, &a))
            }
            _ => false,
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

