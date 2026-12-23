//! Port of `FlatTextFieldUI`, `FlatPasswordFieldUI`, `FlatFormattedTextFieldUI`,
//! `FlatTextAreaUI`, `FlatEditorPaneUI` and `FlatTextPaneUI`.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::defaults::value::{UIColor, Value};
use crate::graphics::Graphics2D;
use crate::icons::Icon;
use crate::laf::client_properties::*;
use crate::swing::constants::*;
use crate::swing::text;
use crate::ui::component::{Component, Kind};
use crate::ui::event::Event;
use crate::ui::flat_border::FlatBorder;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::{FlatEditorPaneUIStyle, FlatPasswordFieldUIStyle, FlatTextFieldUIStyle};
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::{focus, install_border, install_colors_and_font, install_opaque, ComponentUI};
use crate::ui_manager;
use crate::util::color::Color;
use crate::util::color_functions::java_round;
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::ui_scale::{scale, scale_insets};

const KEY_REVEAL_SELECTED: &str = "FlatLaf.internal.FlatPasswordFieldUI.revealSelected";

/// `BasicTextUI.installDefaults()`
fn install_text_defaults(c: Component, prefix: &str) {
    let p = format!("{}.", prefix);
    install_colors_and_font(c, &p);
    install_border(c, &p);
    c.install_prop("margin", ui_manager::get_insets(&format!("{}margin", p)));
    for (prop, key) in [("caretColor", "caretForeground"), ("selectionColor", "selectionBackground"), ("selectedTextColor", "selectionForeground"), ("disabledTextColor", "inactiveForeground")] {
        c.install_prop(prop, ui_manager::get(&format!("{}{}", p, key)));
    }
}

/// Background of enabled text components and the last color set by the delegate.
struct TextBackground {
    background: Option<Color>,
    applied: Cell<Option<Color>>,
}

impl TextBackground {
    fn new(prefix: &str) -> TextBackground {
        let background = ui_manager::get_color(&format!("{}.background", prefix));
        TextBackground { background, applied: Cell::new(background) }
    }
    /// `FlatTextFieldUI.updateBackground()`
    fn update(&self, c: Component, disabled: Option<Color>, inactive: Option<Color>) {
        let old = c.background_prop();
        if !old.ui_resource || (old.value != self.background && old.value != self.applied.get() && old.value != disabled && old.value != inactive) {
            return;
        }
        let new = if !c.is_enabled() {
            disabled
        } else if !c.is_editable() {
            inactive
        } else {
            self.background
        };
        self.applied.set(new);
        if new != old.value {
            c.set_background_ex(new, true);
        }
    }
}

/// `FlatTextFieldUI.getBackground()`
pub fn background(c: Component, focused_background: Option<Color>) -> Option<Color> {
    let bg = c.background_prop();
    if bg.value.is_some() && !bg.ui_resource {
        return bg.value;
    }
    if focused_background.is_some() && fuu::is_permanent_focus_owner(c) {
        return focused_background;
    }
    c.background()
}

/// `FlatTextFieldUI.paintBackground()`
pub fn paint_background(g: &mut Graphics2D, c: Component, focused_background: Option<Color>) {
    // do not paint background if not opaque and has no flat border
    let flat_border = fuu::outside_border(c).is_some_and(|b| b.as_any().is::<FlatBorder>());
    if !c.is_opaque() && !flat_border && c.is_prop_set("opaque") {
        return;
    }
    let focus_width = fuu::border_focus_width(c);
    let arc = fuu::border_arc(c);
    // fill background if opaque to avoid garbage if user sets opaque to true
    if c.is_opaque() && (focus_width > 0.0 || arc > 0.0) {
        fuu::paint_parent_background(g, c);
    }
    if let Some(bg) = background(c, focused_background) {
        g.save();
        fuu::set_rendering_hints(g);
        g.set_color(bg);
        fuu::paint_component_background(g, 0, 0, c.width(), c.height(), focus_width, arc);
        g.restore();
    }
}

/// `FlatTextFieldUI.hasDefaultMargins()`
fn has_default_margins(c: Component, prefix: &str) -> bool {
    !c.is_prop_set("margin") && c.margin() == ui_manager::get_insets(&format!("{}.margin", prefix))
}

fn color(f: &styling::Field<Option<UIColor>>) -> Option<Color> {
    f.color()
}

struct Password {
    s: FlatPasswordFieldUIStyle,
    caps_lock_icon: RefCell<Option<Rc<dyn Icon>>>,
    caps_lock_icon_shared: Cell<bool>,
    reveal_button: Cell<Option<Component>>,
    echo_char: Cell<i32>,
}

/// Delegate for text fields, password fields and formatted text fields.
pub struct FlatTextFieldUI {
    pub s: FlatTextFieldUIStyle,
    prefix: &'static str,
    bg: TextBackground,
    leading_component: Cell<Option<Component>>,
    trailing_component: Cell<Option<Component>>,
    clear_button: Cell<Option<Component>>,
    password: Option<Password>,
}

impl FlatTextFieldUI {
    pub fn new(prefix: &'static str) -> FlatTextFieldUI {
        FlatTextFieldUI {
            s: FlatTextFieldUIStyle::new(prefix),
            prefix,
            bg: TextBackground::new(prefix),
            leading_component: Cell::new(None),
            trailing_component: Cell::new(None),
            clear_button: Cell::new(None),
            password: (prefix == "PasswordField").then(|| Password {
                s: FlatPasswordFieldUIStyle::new(),
                caps_lock_icon: RefCell::new(ui_manager::get_icon("PasswordField.capsLockIcon")),
                caps_lock_icon_shared: Cell::new(true),
                reveal_button: Cell::new(None),
                echo_char: Cell::new(ui_manager::get("PasswordField.echoChar").as_char().unwrap_or('*') as i32),
            }),
        }
    }

    fn update_background(&self, c: Component) {
        self.bg.update(c, color(&self.s.disabled_background), color(&self.s.inactive_background));
    }

    fn paint_placeholder(&self, g: &mut Graphics2D, c: Component) {
        if c.document().is_some_and(|d| !d.is_empty()) {
            return;
        }
        // check for JComboBox
        let jc = c.parent().filter(|p| p.kind() == Kind::ComboBox).unwrap_or(c);
        let Some(placeholder) = jc.client_property_str(PLACEHOLDER_TEXT) else { return };
        let r = self.visible_editor_rect(c);
        let font = c.font_or_default();
        let fm = c.font_metrics();
        let mut x = r.x;
        let y = r.y + fm.ascent() + (r.height - fm.height()) / 2;
        let text = fuu::clip_string_if_necessary(&fm, &placeholder, r.width);
        let w = fm.string_width(&text);
        let ltr = c.is_left_to_right();
        match c.prop_int("horizontalAlignment") {
            RIGHT => x += r.width - w,
            LEADING if !ltr => x += r.width - w,
            TRAILING if ltr => x += r.width - w,
            CENTER => x = (x + r.width / 2 - w / 2).max(0),
            _ => {}
        }
        if let Some(fg) = self.s.placeholder_foreground.color() {
            g.set_font(&font);
            g.set_color(fg);
            fuu::draw_string(Some(c), g, &text, x, y);
        }
    }

    fn paint_icons(&self, g: &mut Graphics2D, c: Component, mut r: Rectangle) {
        let ltr = c.is_left_to_right();
        let (l, t) = (self.s.leading_icon.get(), self.s.trailing_icon.get());
        let (left, right) = if ltr { (l, t) } else { (t, l) };
        let gap = scale(self.s.icon_text_gap.get());
        let icon_y = |i: &Rc<dyn Icon>| r.y + java_round((r.height - i.icon_height()) as f32 / 2.0);
        // paint left icon
        if let Some(i) = &left {
            i.paint_icon(Some(c), g, r.x, icon_y(i));
            let w = i.icon_width() + gap;
            r.x += w;
            r.width -= w;
        }
        // paint right icon
        if let Some(i) = &right {
            i.paint_icon(Some(c), g, r.x + r.width - i.icon_width(), icon_y(i));
            r.width -= i.icon_width() + gap;
        }
        // paint caps lock icon
        if self.is_caps_lock_visible(c) {
            if let Some(i) = self.password.as_ref().and_then(|p| p.caps_lock_icon.borrow().clone()) {
                let x = if ltr { r.x + r.width - i.icon_width() } else { r.x };
                i.paint_icon(Some(c), g, x, icon_y(&i));
            }
        }
    }

    fn is_caps_lock_visible(&self, c: Component) -> bool {
        self.password.as_ref().is_some_and(|p| p.s.show_caps_lock.get()) && focus::is_caps_lock_on() && fuu::is_permanent_focus_owner(c)
    }
    fn leading_icon_width(&self) -> i32 {
        self.s.leading_icon.get().map(|i| i.icon_width() + scale(self.s.icon_text_gap.get())).unwrap_or(0)
    }
    fn trailing_icon_width(&self, c: Component) -> i32 {
        let mut w = self.s.trailing_icon.get().map(|i| i.icon_width() + scale(self.s.icon_text_gap.get())).unwrap_or(0);
        if self.is_caps_lock_visible(c) {
            w += self.password.as_ref().and_then(|p| p.caps_lock_icon.borrow().as_ref().map(|i| i.icon_width())).unwrap_or(0) + scale(self.s.icon_text_gap.get());
        }
        w
    }
    fn has_trailing_icon(&self, c: Component) -> bool {
        self.s.trailing_icon.get().is_some() || self.is_caps_lock_visible(c)
    }

    fn leading_components(&self) -> Vec<Component> {
        self.leading_component.get().into_iter().filter(|c| c.is_visible()).collect()
    }
    fn trailing_components(&self) -> Vec<Component> {
        let reveal = self.password.as_ref().and_then(|p| p.reveal_button.get());
        [self.trailing_component.get(), reveal, self.clear_button.get()].into_iter().flatten().filter(|c| c.is_visible()).collect()
    }

    /// Left and right insets are reduced if there are leading/trailing icons or components.
    fn diff_insets(&self, c: Component, left_comp: bool, right_comp: bool) -> Insets {
        let ltr = c.is_left_to_right();
        let (li, ti) = (self.s.leading_icon.get().is_some(), self.has_trailing_icon(c));
        let (left_icon, right_icon) = if ltr { (li, ti) } else { (ti, li) };
        let i = c.insets();
        let mut d = Insets::default();
        if left_comp || left_icon {
            // reduce left inset
            d.left = (i.left - i.left.min(i.top)).max(0);
        }
        if right_comp || right_icon {
            d.right = (i.right - i.right.min(i.top)).max(0);
        }
        d
    }

    fn apply_extra_size(&self, c: Component, mut d: Dimension) -> Dimension {
        // add width of leading/trailing icons and components
        d.width += self.leading_icon_width() + self.trailing_icon_width(c);
        let (l, t) = (self.leading_components(), self.trailing_components());
        d.width += l.iter().chain(&t).map(|c| c.preferred_size().width).sum::<i32>();
        // subtract diff between default insets and reduced insets
        let i = self.diff_insets(c, !l.is_empty(), !t.is_empty());
        d.width -= i.left + i.right;
        d
    }

    fn apply_minimum_width(&self, c: Component, mut d: Dimension) -> Dimension {
        // do not apply minimum width if columns or own margin is set
        if c.prop_int("columns") > 0 || !has_default_margins(c, self.prefix) {
            return d;
        }
        // do not apply minimum width if used in combo box or spinner
        if let Some(p) = c.parent() {
            if matches!(p.kind(), Kind::ComboBox | Kind::Spinner) || p.parent().is_some_and(|p| p.kind() == Kind::Spinner) {
                return d;
            }
        }
        let min = fuu::minimum_width(c, self.s.minimum_width.get());
        let fw = fuu::border_focus_width(c);
        d.width = d.width.max(scale(min) + java_round(fw * 2.0));
        d
    }

    /// Bounds of icons, padding and text.
    fn icons_rect(&self, c: Component) -> Rectangle {
        let mut r = text::basic_editor_rect(c);
        let ltr = c.is_left_to_right();
        let (l, t) = (self.leading_components(), self.trailing_components());
        let (left, right) = if ltr { (l, t) } else { (t, l) };
        for x in &left {
            let w = x.preferred_size().width;
            r.x += w;
            r.width -= w;
        }
        for x in &right {
            r.width -= x.preferred_size().width;
        }
        let i = self.diff_insets(c, !left.is_empty(), !right.is_empty());
        r.x -= i.left;
        r.width += i.left + i.right;
        r.width = r.width.max(0);
        r.height = r.height.max(0);
        r
    }

    fn visible_editor_rect(&self, c: Component) -> Rectangle {
        let mut r = self.icons_rect(c);
        let (leading, trailing) = (self.leading_icon_width(), self.trailing_icon_width(c));
        let (left, right) = if c.is_left_to_right() { (leading, trailing) } else { (trailing, leading) };
        r.x += left;
        r.width -= left + right;
        if let Some(p) = c.client_property(TEXT_FIELD_PADDING).as_insets() {
            r = fuu::subtract_insets(r, scale_insets(p));
        }
        r.width = r.width.max(0);
        r.height = r.height.max(0);
        r
    }

    //---- leading, trailing and clear components ----

    fn install_side(&self, c: Component, leading: bool) {
        let key = if leading { TEXT_FIELD_LEADING_COMPONENT } else { TEXT_FIELD_TRAILING_COMPONENT };
        let slot = if leading { &self.leading_component } else { &self.trailing_component };
        let x = c.client_property(key).as_object::<Component>().copied().filter(|c| c.is_alive());
        slot.set(x);
        if let Some(x) = x {
            prepare_component(x);
            c.add(x);
        }
    }
    fn uninstall(&self, c: Component, slot: &Cell<Option<Component>>) {
        if let Some(x) = slot.take() {
            if x.is_alive() {
                c.remove(x);
            }
        }
    }

    fn install_clear_button(&self, c: Component) {
        if !c.client_property_bool(TEXT_FIELD_SHOW_CLEAR_BUTTON, self.s.show_clear_button.get()) {
            return;
        }
        let b = Component::new(Kind::Button);
        b.set_name(Some("TextField.clearButton"));
        b.put_client_property(STYLE_CLASS, "clearButton");
        b.put_client_property(BUTTON_TYPE, BUTTON_TYPE_TOOLBAR_BUTTON);
        b.on_action(move |_| clear_button_clicked(c));
        self.clear_button.set(Some(b));
        self.update_clear_button(c);
        c.add(b);
    }
    fn uninstall_clear_button(&self) {
        if let Some(b) = self.clear_button.take() {
            b.dispose();
        }
    }
    fn update_clear_button(&self, c: Component) {
        let Some(b) = self.clear_button.get() else { return };
        let visible = c.is_enabled() && c.is_editable() && c.document().is_some_and(|d| !d.is_empty());
        if visible != b.is_visible() {
            b.set_visible(visible);
            c.revalidate();
            c.repaint();
        }
    }

    //---- reveal button ----

    fn install_reveal_button(&self, c: Component) {
        let Some(p) = &self.password else { return };
        if !p.s.show_reveal_button.get() {
            return;
        }
        let b = Component::new(Kind::ToggleButton);
        b.set_icon(ui_manager::get_icon("PasswordField.revealIcon"));
        b.set_name(Some("PasswordField.revealButton"));
        prepare_component(b);
        b.put_client_property(STYLE_CLASS, "inTextField revealButton");
        if c.client_property_bool(KEY_REVEAL_SELECTED, false) {
            b.set_selected(true);
            self.update_echo_char(c, true);
        }
        b.on_action(move |b| {
            let selected = b.is_selected();
            crate::ui::with_ui::<FlatTextFieldUI, _>(c, |ui| ui.update_echo_char(c, selected));
            c.put_client_property(KEY_REVEAL_SELECTED, selected);
        });
        p.reveal_button.set(Some(b));
        self.update_reveal_button(c);
        c.add(b);
    }
    fn uninstall_reveal_button(&self, c: Component) {
        if let Some(b) = self.password.as_ref().and_then(|p| p.reveal_button.take()) {
            if b.is_selected() {
                self.update_echo_char(c, false);
            }
            b.dispose();
        }
    }
    fn update_reveal_button(&self, c: Component) {
        let Some(b) = self.password.as_ref().and_then(|p| p.reveal_button.get()) else { return };
        let visible = c.is_enabled();
        if visible != b.is_visible() {
            b.set_visible(visible);
            c.revalidate();
            c.repaint();
            if !visible {
                b.set_selected(false);
                self.update_echo_char(c, false);
                c.put_client_property(KEY_REVEAL_SELECTED, Value::Null);
            }
        }
    }
    fn update_echo_char(&self, c: Component, reveal: bool) {
        let Some(p) = &self.password else { return };
        let Some(props) = c.props::<text::TextProps>() else { return };
        let current = props.echo_char.get();
        if reveal && current != 0 {
            // remember echo char set by application
            p.echo_char.set(current);
        }
        let new = if reveal { 0 } else { p.echo_char.get() };
        if new != current {
            props.echo_char.set(new);
            c.repaint();
        }
    }
}

/// `FlatTextFieldUI.clearButtonClicked()`
fn clear_button_clicked(c: Component) {
    if let Value::Object(o) = c.client_property(TEXT_FIELD_CLEAR_CALLBACK) {
        if let Some(f) = o.downcast_ref::<Rc<dyn Fn(Component)>>() {
            // use custom clear callback
            return f(c);
        }
    }
    c.set_text("");
}

/// `FlatTextFieldUI.prepareLeadingOrTrailingComponent()`
fn prepare_component(c: Component) {
    c.put_client_property(STYLE_CLASS, "inTextField");
    match c.kind() {
        Kind::Button | Kind::ToggleButton => c.put_client_property(BUTTON_TYPE, BUTTON_TYPE_TOOLBAR_BUTTON),
        Kind::ToolBar => {
            for ch in c.children() {
                ch.put_client_property(STYLE_CLASS, "inTextField");
            }
        }
        _ => {}
    }
}

/// Area in which a text component shows its text (`BasicTextUI.getVisibleEditorRect()`); for
/// text fields without leading and trailing icons and components.
pub fn editor_rect(c: Component) -> Rectangle {
    let rect = c.ui().and_then(|ui| ui.as_any().downcast_ref::<FlatTextFieldUI>().map(|ui| ui.visible_editor_rect(c)));
    rect.unwrap_or_else(|| fuu::subtract_insets(c.local_bounds(), c.insets()))
}

impl ComponentUI for FlatTextFieldUI {
    fn install_ui(&self, c: Component) {
        install_text_defaults(c, self.prefix);
        install_opaque(c, false);
        if let Some(p) = &self.password {
            c.install_prop("echoChar", p.echo_char.get());
        }
        self.s.leading_icon.set(c.client_property(TEXT_FIELD_LEADING_ICON).as_icon());
        self.s.trailing_icon.set(c.client_property(TEXT_FIELD_TRAILING_ICON).as_icon());
        self.update_background(c);
        self.install_side(c, true);
        self.install_side(c, false);
        self.install_clear_button(c);
        self.install_reveal_button(c);
    }
    fn uninstall_ui(&self, c: Component) {
        self.uninstall_reveal_button(c);
        self.uninstall(c, &self.leading_component);
        self.uninstall(c, &self.trailing_component);
        self.uninstall_clear_button();
    }

    fn update(&self, g: &mut Graphics2D, c: Component) {
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        paint_background(g, c, self.s.focused_background.color());
        self.paint_placeholder(g, c);
        if self.s.leading_icon.get().is_some() || self.has_trailing_icon(c) {
            self.paint_icons(g, c, self.icons_rect(c));
        }
        text::paint_text(g, c);
    }

    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let d = self.apply_extra_size(c, text::basic_preferred_size(c));
        let d = self.apply_minimum_width(c, d);
        Some(text::columns_rows_size(c, d))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        Some(self.apply_minimum_width(c, self.apply_extra_size(c, text::basic_minimum_size(c))))
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i32::MAX, i32::MAX))
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        text::baseline(c, w, h)
    }
    fn text_editor_rect(&self, c: Component) -> Option<Rectangle> {
        Some(self.visible_editor_rect(c))
    }

    fn layout(&self, c: Component) -> bool {
        if let Some(l) = c.layout() {
            l.layout_container(c);
        }
        let ow = fuu::border_focus_and_line_width(c);
        let h = c.height() - ow - ow;
        let (l, t) = (self.leading_components(), self.trailing_components());
        let (left, right) = if c.is_left_to_right() { (l, t) } else { (t, l) };
        let mut x = ow;
        for p in left {
            let w = p.preferred_size().width;
            p.set_bounds_xywh(x, ow, w, h);
            x += w;
        }
        x = c.width() - ow;
        for p in right {
            let w = p.preferred_size().width;
            x -= w;
            p.set_bounds_xywh(x, ow, w, h);
        }
        true
    }

    fn property_change(&self, c: Component, name: &str, _old: &Value, new: &Value) {
        match name {
            "enabled" | "editable" => {
                self.update_background(c);
                self.update_clear_button(c);
                if name == "enabled" {
                    self.update_reveal_button(c);
                }
            }
            "text" | "document" => self.update_clear_button(c),
            PLACEHOLDER_TEXT | COMPONENT_ROUND_RECT | OUTLINE | TEXT_FIELD_PADDING => c.repaint(),
            MINIMUM_WIDTH => c.revalidate(),
            TEXT_FIELD_LEADING_ICON => {
                self.s.leading_icon.set(new.as_icon());
                c.repaint();
            }
            TEXT_FIELD_TRAILING_ICON => {
                self.s.trailing_icon.set(new.as_icon());
                c.repaint();
            }
            TEXT_FIELD_LEADING_COMPONENT | TEXT_FIELD_TRAILING_COMPONENT => {
                let leading = name == TEXT_FIELD_LEADING_COMPONENT;
                self.uninstall(c, if leading { &self.leading_component } else { &self.trailing_component });
                self.install_side(c, leading);
                c.revalidate();
                c.repaint();
            }
            TEXT_FIELD_SHOW_CLEAR_BUTTON => {
                self.uninstall_clear_button();
                self.install_clear_button(c);
                c.revalidate();
                c.repaint();
            }
            _ => {}
        }
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        text::perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        text::handle_event(c, e)
    }

    fn style_type(&self, _c: Component) -> Option<String> {
        Some(self.prefix.into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        match &self.password {
            Some(p) => vec![&p.s, &self.s],
            None => vec![&self.s],
        }
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        if key.starts_with("capsLockIcon") {
            if let Some(p) = &self.password {
                return styling::apply_to_icon(&p.caps_lock_icon, &p.caps_lock_icon_shared, key, key, value);
            }
        }
        styling::apply_to_fields_or_border(&self.style_fields(), c, key, value)
    }
    fn style_applied(&self, c: Component) {
        self.update_background(c);
        let show = c.client_property_bool(TEXT_FIELD_SHOW_CLEAR_BUTTON, self.s.show_clear_button.get());
        if show != self.clear_button.get().is_some() {
            self.uninstall_clear_button();
            self.install_clear_button(c);
        }
        if let Some(p) = &self.password {
            if p.s.show_reveal_button.get() != p.reveal_button.get().is_some() {
                self.uninstall_reveal_button(c);
                self.install_reveal_button(c);
            }
        }
    }
    fn styleable_infos(&self, c: Component) -> Vec<(String, &'static str)> {
        let mut infos = styling::infos_chain(&self.style_fields());
        styling::add_border_infos(&mut infos, c);
        if let Some(i) = self.password.as_ref().and_then(|p| p.caps_lock_icon.borrow().clone()) {
            infos.extend(i.styleable_infos());
        }
        infos
    }
    fn styleable_value(&self, c: Component, key: &str) -> Option<Value> {
        if key.starts_with("capsLockIcon") {
            if let Some(i) = self.password.as_ref().and_then(|p| p.caps_lock_icon.borrow().clone()) {
                return i.styleable_value(key);
            }
        }
        styling::value_chain(&self.style_fields(), key).or_else(|| c.border().and_then(|b| b.styleable_value(key)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Delegate for text areas, editor panes and text panes.
pub struct FlatTextAreaUI {
    pub s: FlatEditorPaneUIStyle,
    prefix: &'static str,
    bg: TextBackground,
}

impl FlatTextAreaUI {
    pub fn new(prefix: &'static str) -> FlatTextAreaUI {
        FlatTextAreaUI { s: FlatEditorPaneUIStyle::new(prefix), prefix, bg: TextBackground::new(prefix) }
    }
    fn update_background(&self, c: Component) {
        self.bg.update(c, color(&self.s.disabled_background), color(&self.s.inactive_background));
    }
    /// `FlatEditorPaneUI.applyMinimumWidth()`
    fn apply_minimum_width(&self, c: Component, mut d: Dimension) -> Dimension {
        // do not apply minimum width if text area has columns or own margin
        if (c.kind() == Kind::TextArea && c.prop_int("columns") > 0) || !has_default_margins(c, self.prefix) {
            return d;
        }
        let min = fuu::minimum_width(c, self.s.minimum_width.get());
        // subtract border width of scroll pane
        d.width = d.width.max(scale(min) - scale(1) * 2);
        d
    }
}

impl ComponentUI for FlatTextAreaUI {
    fn install_ui(&self, c: Component) {
        install_text_defaults(c, self.prefix);
        install_opaque(c, true);
        self.update_background(c);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            if let Some(bg) = background(c, self.s.focused_background.color()) {
                g.set_color(bg);
                g.fill_rect(0, 0, c.width(), c.height());
            }
        }
        text::paint_text(g, c);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let mut d = self.apply_minimum_width(c, text::basic_preferred_size(c));
        if c.kind() != Kind::TextArea {
            // JEditorPane.getPreferredSize() uses minimum width if viewport is too small
            if let Some(vp) = c.parent().filter(|p| p.kind() == Kind::Viewport) {
                let min = c.minimum_size().width;
                if vp.width() < min {
                    d.width = min;
                }
            }
        }
        Some(text::columns_rows_size(c, d))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        Some(self.apply_minimum_width(c, text::basic_minimum_size(c)))
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i32::MAX, i32::MAX))
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        text::baseline(c, w, h)
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            "enabled" | "editable" => self.update_background(c),
            MINIMUM_WIDTH => c.revalidate(),
            _ => {}
        }
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        text::perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        text::handle_event(c, e)
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some(self.prefix.into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn style_applied(&self, c: Component) {
        self.update_background(c);
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispose_password_field_with_reveal_button() {
        crate::laf::themes::FlatLightLaf::setup();
        let p = Component::panel(crate::swing::layout::FlowLayout::centered());
        let c = Component::password_field("secret", 10);
        c.put_client_property(STYLE, "showRevealButton: true");
        assert!(c.child_count() > 0);
        p.add(c);
        p.dispose();
        assert!(!c.is_alive());
    }
}
