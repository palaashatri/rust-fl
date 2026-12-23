//! Buttons (port of `FlatButtonUI`, `FlatToggleButtonUI`, `FlatRadioButtonUI` and `FlatCheckBoxUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::swing::html::HtmlView;
use crate::defaults::ui_manager;
use crate::defaults::value::{UIColor, Value};
use crate::graphics::shape::Shape;
use crate::graphics::{FontMetrics, Graphics2D, Paint};
use crate::icons::{FlatCheckBoxIcon, Icon};
use crate::laf;
use crate::laf::client_properties::*;
use crate::swing::button::{self as model, LabelLayout, LabeledProps};
use crate::swing::constants::*;
use crate::ui::component::{Component, Kind};
use crate::ui::event::Event;
use crate::ui::flat_border::FlatBorder;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::{FlatButtonUIStyle, FlatRadioButtonUIStyle, FlatToggleButtonUIStyle};
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::{install_opaque, ComponentUI};
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Rectangle};
use crate::util::ui_scale::{self, scale, scale_f};

type Col = Option<UIColor>;

//---- helpers ----

/// `FlatButtonUI.isContentAreaFilled()`
pub fn is_content_area_filled(c: Component) -> bool {
    c.props::<LabeledProps>().map(|p| p.content_area_filled.get()).unwrap_or(true)
}
/// `FlatButtonUI.isFocusPainted()`
pub fn is_focus_painted(c: Component) -> bool {
    !c.kind().is_button() || c.props::<LabeledProps>().map(|p| p.focus_painted.get()).unwrap_or(true)
}

/// `FlatButtonUI.isIconOnlyOrSingleCharacterButton()`
pub fn is_icon_only_or_single_character_button(c: Component) -> bool {
    if !matches!(c.kind(), Kind::Button | Kind::ToggleButton) {
        return false;
    }
    let text = c.text();
    if c.icon().is_some() {
        text.is_empty()
    } else {
        text == "..." || text.chars().count() == 1
    }
}

/// Button type (client property `JButton.buttonType` or style `buttonType`).
pub fn button_type(c: Component) -> Option<String> {
    if !c.kind().is_button() {
        return None;
    }
    c.client_property_str(BUTTON_TYPE).or_else(|| crate::ui::with_ui::<FlatButtonUI, _>(c, |ui| ui.s.button_type.get()).flatten())
}
fn is_type(c: Component, t: &str) -> bool {
    button_type(c).as_deref() == Some(t)
}
pub fn is_help_button(c: Component) -> bool {
    c.kind() == Kind::Button && is_type(c, BUTTON_TYPE_HELP)
}
/// `FlatButtonUI.isToolBarButton()`
pub fn is_tool_bar_button(c: Component) -> bool {
    c.parent().map(|p| p.kind() == Kind::ToolBar).unwrap_or(false) || is_type(c, BUTTON_TYPE_TOOLBAR_BUTTON)
}
pub fn is_borderless_button(c: Component) -> bool {
    is_type(c, BUTTON_TYPE_BORDERLESS)
}
/// `FlatToggleButtonUI.isTabButton()`
pub fn is_tab_button(c: Component) -> bool {
    c.kind() == Kind::ToggleButton && is_type(c, BUTTON_TYPE_TAB)
}

/// Selects a value (e.g. color) for the current button state
/// (`FlatButtonUI.buttonStateColor()`).
pub fn button_state<T>(c: Component, enabled: Option<T>, disabled: Option<T>, focused: Option<T>, hover: Option<T>, pressed: Option<T>) -> Option<T> {
    if !c.is_enabled() {
        return disabled;
    }
    if c.kind().is_button() {
        if pressed.is_some() && c.is_pressed() {
            return pressed;
        }
        if hover.is_some() && c.is_rollover() {
            return hover;
        }
    }
    if focused.is_some() && is_focus_painted(c) && fuu::is_permanent_focus_owner(c) {
        return focused;
    }
    enabled
}

/// `FlatButtonUI.paintText()`
pub fn paint_text(g: &mut Graphics2D, b: Component, r: Rectangle, text: &str, foreground: Option<Color>) {
    let fm = b.font_metrics();
    let mnemonic = if laf::is_show_mnemonics() { b.prop_int("displayedMnemonicIndex") } else { -1 };
    if let Some(f) = foreground {
        g.set_color(f);
    }
    if HtmlView::paint_text(g, b, text, fm.font(), r) {
        return;
    }
    fuu::draw_string_underline_char_at(Some(b), g, text, mnemonic, r.x, r.y + fm.ascent());
}

fn layout(b: Component, fm: &FontMetrics, icon: Option<&Rc<dyn Icon>>, width: i32, height: i32) -> LabelLayout {
    let i = b.insets();
    model::layout_labeled(b, fm, icon, b.prop_int("iconTextGap"), Rectangle::new(i.left, i.top, width - i.width(), height - i.height()))
}

fn baseline(c: Component, icon: Option<Rc<dyn Icon>>, width: i32, height: i32) -> i32 {
    if c.text().is_empty() {
        return -1;
    }
    let fm = c.font_metrics();
    layout(c, &fm, icon.as_ref(), width, height).text_rect.y + fm.ascent()
}

//---- FlatButtonUI ----

/// Delegate for buttons and toggle buttons.
pub struct FlatButtonUI {
    pub s: FlatButtonUIStyle,
    toggle: Option<FlatToggleButtonUIStyle>,
    prefix: &'static str,
    start_background: Option<Color>,
    end_background: Option<Color>,
    default_end_background: Option<Color>,
    help_icon: RefCell<Option<Rc<dyn Icon>>>,
    help_icon_shared: Cell<bool>,
}

impl FlatButtonUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatButtonUI {
        Self::with_prefix("Button.", None)
    }
    pub fn toggle() -> FlatButtonUI {
        Self::with_prefix("ToggleButton.", Some(FlatToggleButtonUIStyle::new()))
    }
    fn with_prefix(prefix: &'static str, toggle: Option<FlatToggleButtonUIStyle>) -> FlatButtonUI {
        FlatButtonUI {
            s: FlatButtonUIStyle::new(prefix),
            toggle,
            prefix,
            start_background: ui_manager::get_color(&format!("{}startBackground", prefix)),
            end_background: ui_manager::get_color(&format!("{}endBackground", prefix)),
            default_end_background: ui_manager::get_color("Button.default.endBackground"),
            help_icon: RefCell::new(ui_manager::get_icon("HelpButton.icon")),
            help_icon_shared: Cell::new(true),
        }
    }

    fn is_custom(p: &crate::ui::component::Prop<Color>) -> bool {
        !p.ui_resource || p.value.is_none()
    }

    /// Whether a color set by a style should be replaced with the state color from the same style.
    fn use_styled_state_color(c: Component, p: &crate::ui::component::Prop<Color>, state_key: &str) -> bool {
        p.styled && styling::is_styled(c, state_key)
    }

    fn background_base(&self, c: Component, def: bool) -> Col {
        if !Self::is_custom(&c.background_prop()) && def {
            return self.s.default_background.get();
        }
        c.background().map(UIColor::plain)
    }

    /// Background color for the current state (`getBackground()`).
    pub fn background(&self, c: Component) -> Col {
        let s = &self.s;
        let def = c.is_default_button();
        let toolbar = !def && (is_tool_bar_button(c) || is_borderless_button(c));
        if c.is_selected() {
            // in toolbar use same colors for disabled and enabled if disabled color is not specified
            return if toolbar {
                let sel = s.toolbar_selected_background.get();
                button_state(c, sel.clone(), s.toolbar_disabled_selected_background.get().or(sel), None, None, s.toolbar_pressed_background.get())
            } else {
                button_state(c, s.selected_background.get(), s.disabled_selected_background.get(), None, None, s.pressed_background.get())
            };
        }
        let custom = Self::is_custom(&c.background_prop());
        if toolbar {
            // use component background if explicitly set
            let bg = if custom { c.background_prop().value.map(UIColor::plain) } else { None };
            return button_state(c, bg, None, None, s.toolbar_hover_background.get(), s.toolbar_pressed_background.get());
        }
        let (fkey, focused, hover, pressed) = if def {
            ("default.focusedBackground", &s.default_focused_background, &s.default_hover_background, &s.default_pressed_background)
        } else {
            ("focusedBackground", &s.focused_background, &s.hover_background, &s.pressed_background)
        };
        let focused = if custom && !Self::use_styled_state_color(c, &c.background_prop(), fkey) { None } else { focused.get() };
        button_state(c, self.background_base(c, def), s.disabled_background.get(), focused, hover.get(), pressed.get())
    }

    /// Text color for the current state (`getForeground()`).
    pub fn foreground(&self, c: Component) -> Option<Color> {
        let s = &self.s;
        if let Some(t) = self.toggle.as_ref().filter(|_| is_tab_button(c)) {
            if !c.is_enabled() {
                return s.disabled_text.color();
            }
            if t.tab_selected_foreground.is_some() && c.is_selected() {
                return t.tab_selected_foreground.color();
            }
            return button_state(c, c.foreground(), s.disabled_text.color(), t.tab_focus_foreground.color(), t.tab_hover_foreground.color(), None);
        }
        let fg = c.foreground();
        let custom = Self::is_custom(&c.foreground_prop());
        let def = c.is_default_button();
        let toolbar = !def && (is_tool_bar_button(c) || is_borderless_button(c));
        if c.is_selected() {
            return if toolbar {
                button_state(
                    c,
                    s.toolbar_selected_foreground.color().or(fg),
                    s.toolbar_disabled_selected_foreground.color().or(s.disabled_text.color()),
                    None,
                    None,
                    s.toolbar_pressed_foreground.color(),
                )
            } else {
                let sel = if custom && !Self::use_styled_state_color(c, &c.foreground_prop(), "selectedForeground") { fg } else { s.selected_foreground.color() };
                button_state(c, sel, s.disabled_selected_foreground.color().or(s.disabled_text.color()), None, None, s.pressed_foreground.color())
            };
        }
        if toolbar {
            return button_state(c, fg, s.disabled_text.color(), None, s.toolbar_hover_foreground.color(), s.toolbar_pressed_foreground.color());
        }
        let (fkey, focused, hover, pressed) = if def {
            ("default.focusedForeground", &s.default_focused_foreground, &s.default_hover_foreground, &s.default_pressed_foreground)
        } else {
            ("focusedForeground", &s.focused_foreground, &s.hover_foreground, &s.pressed_foreground)
        };
        let base = if !custom && def { s.default_foreground.color() } else { fg };
        let focused = if custom && !Self::use_styled_state_color(c, &c.foreground_prop(), fkey) { None } else { focused.color() };
        button_state(c, base, s.disabled_text.color(), focused, hover.color(), pressed.color())
    }

    fn paint_background(&self, g: &mut Graphics2D, c: Component) {
        if let Some(t) = self.toggle.as_ref().filter(|_| is_tab_button(c)) {
            return self.paint_tab_background(t, g, c);
        }
        let Some(bg) = self.background(c) else { return };
        let s = &self.s;
        g.save();
        fuu::set_rendering_hints(g);
        let def = c.is_default_button();
        let toolbar = is_tool_bar_button(c);
        let focus_width = if toolbar { 0.0 } else { fuu::border_focus_width(c) };
        let mut arc = fuu::border_arc(c);
        let mut text_field_arc = 0.0;
        // if toolbar button is in leading/trailing component of a text field,
        // increase toolbar button arc to match text field arc (if necessary)
        if toolbar && c.client_property_str(STYLE_CLASS).map(|s| s.contains("inTextField")).unwrap_or(false) {
            if let Some(tf) = c.ancestor_matching(|p| p.kind().is_text_field()) {
                text_field_arc = fuu::border_arc(tf);
            }
        }
        let (mut x, mut y, mut width, mut height) = (0, 0, c.width(), c.height());
        if toolbar {
            let spacing = c.border().and_then(|b| b.as_any().downcast_ref::<FlatBorder>().filter(|b| b.is_button_border()).map(|b| ui_scale::scale_insets(b.toolbar_spacing_insets())));
            if let Some(sp) = spacing {
                x += sp.left;
                y += sp.top;
                width -= sp.width();
                height -= sp.height();
                // reduce text field arc
                text_field_arc -= sp.height() as f32;
            }
        }
        arc = arc.max(text_field_arc);

        // paint shadow
        let shadow = if def { s.default_shadow_color.color() } else { s.shadow_color.color() };
        if let Some(sh) = shadow {
            let sw = s.shadow_width.get();
            if s.paint_shadow.get()
                && sw > 0
                && focus_width > 0.0
                && c.is_enabled()
                && !toolbar
                && !is_borderless_button(c)
                && !(is_focus_painted(c) && fuu::is_permanent_focus_owner(c))
            {
                g.set_color(sh);
                g.fill(&Shape::round_rect(
                    focus_width,
                    focus_width + scale_f(sw as f32),
                    width as f32 - focus_width * 2.0,
                    height as f32 - focus_width * 2.0,
                    arc,
                    arc,
                ));
            }
        }

        // paint background
        let (start, end) = if def { (s.default_background.color(), self.default_end_background) } else { (self.start_background, self.end_background) };
        match (start, end) {
            (Some(st), Some(en)) if !bg.is_derived() && bg.color == st && st != en => g.set_paint(Paint::vertical_gradient(st, 0.0, en, height as f32)),
            _ => {
                if let Some(col) = fuu::derive_color(Some(&bg), self.background_base(c, def).map(|c| c.color)) {
                    g.set_color(col);
                }
            }
        }
        fuu::paint_component_background(g, x, y, width, height, focus_width, arc);
        g.restore();
    }

    fn paint_tab_background(&self, t: &FlatToggleButtonUIStyle, g: &mut Graphics2D, c: Component) {
        let (width, height) = (c.width(), c.height());
        let selected = c.is_selected();
        let mut enabled = if selected { c.client_property_color(TAB_BUTTON_SELECTED_BACKGROUND).or(t.tab_selected_background.color()) } else { None };
        if enabled.is_none() && Self::is_custom(&c.background_prop()) {
            // use component background if explicitly set
            enabled = c.background_prop().value;
        }
        // paint background
        if let Some(bg) = button_state(c, enabled, None, t.tab_focus_background.color(), t.tab_hover_background.color(), None) {
            g.set_color(bg);
            g.fill_rect(0, 0, width, height);
        }
        // paint underline if selected
        if selected {
            let th = scale(c.client_property_int(TAB_BUTTON_UNDERLINE_HEIGHT, t.tab_underline_height.get()));
            let col = if c.is_enabled() { c.client_property_color(TAB_BUTTON_UNDERLINE_COLOR).or(t.tab_underline_color.color()) } else { t.tab_disabled_underline_color.color() };
            if let Some(col) = col {
                g.set_color(col);
            }
            match c.client_property_int(TAB_BUTTON_UNDERLINE_PLACEMENT, BOTTOM) {
                TOP => g.fill_rect(0, 0, width, th),
                LEFT => g.fill_rect(0, 0, th, height),
                RIGHT => g.fill_rect(width - th, 0, th, height),
                _ => g.fill_rect(0, height - th, width, th),
            }
        }
    }

    /// Difference between bold and plain width of default button text.
    fn default_bold_plain_width_diff(&self, c: Component) -> i32 {
        if self.s.default_bold_text.get() && c.is_default_button() && c.font_prop().ui_resource {
            let text = c.text();
            if text.is_empty() {
                return 0;
            }
            let font = c.font_or_default();
            let bold = FontMetrics::new(&font.derive_style(Font::BOLD)).string_width(&text);
            return (bold - FontMetrics::new(&font).string_width(&text)).max(0);
        }
        0
    }

    fn has_default_margins(&self, c: Component) -> bool {
        !c.is_prop_set("margin") && c.margin() == ui_manager::get_insets(&format!("{}margin", self.prefix))
    }
}

impl ComponentUI for FlatButtonUI {
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        model::perform_action(c, action)
    }
    fn install_ui(&self, c: Component) {
        model::install_defaults(c, self.prefix);
        if let Some(sb) = self.start_background {
            if c.background_prop().is_replaceable() {
                c.set_background_ex(Some(sb), true);
            }
        }
        install_opaque(c, false);
        c.install_prop("iconTextGap", scale(fuu::ui_int(&format!("{}iconTextGap", self.prefix), 4)));
    }

    fn update(&self, g: &mut Graphics2D, c: Component) {
        // fill background if opaque to avoid garbage if user sets opaque to true
        if c.is_opaque() {
            fuu::paint_parent_background(g, c);
        }
        if is_help_button(c) {
            if let Some(i) = self.help_icon.borrow().as_ref() {
                i.paint_icon(Some(c), g, 0, 0);
            }
            return;
        }
        if is_content_area_filled(c) {
            self.paint_background(g, c);
        }
        self.paint(g, c);
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let fm = c.font_metrics();
        let icon = c.icon();
        let mut l = layout(c, &fm, icon.as_ref(), c.width(), c.height());

        // paint icon
        if icon.is_some() {
            // correct icon position when using bold font for default button
            let xo = self.default_bold_plain_width_diff(c) / 2;
            if xo > 0 {
                let ltr = c.is_left_to_right();
                l.icon_rect.x += match c.prop_int("horizontalTextPosition") {
                    RIGHT => -xo,
                    LEFT => xo,
                    TRAILING if ltr => -xo,
                    TRAILING => xo,
                    LEADING if ltr => xo,
                    LEADING => -xo,
                    _ => 0,
                };
            }
            if let Some(i) = model::icon_for_state(c) {
                i.paint_icon(Some(c), g, l.icon_rect.x, l.icon_rect.y);
            }
        }

        // paint text
        if !l.text.is_empty() {
            let mut r = l.text_rect;
            if self.s.default_bold_text.get() && c.is_default_button() && c.font_prop().ui_resource {
                let bold = c.font_or_default().derive_style(Font::BOLD);
                g.set_font(&bold);
                let bw = FontMetrics::new(&bold).string_width(&l.text);
                if bw > r.width {
                    r.x -= (bw - r.width) / 2;
                    r.width = bw;
                }
            }
            paint_text(g, c, r, &l.text, self.foreground(c));
        }
    }

    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        HtmlView::minimum_size(c, self.preferred_size(c))
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        if is_help_button(c) {
            let i = self.help_icon.borrow();
            return i.as_ref().map(|i| Dimension::new(i.icon_width(), i.icon_height()));
        }
        let icon = c.icon();
        let mut d = fuu::add_insets_dim(model::preferred_labeled_size(c, icon.as_ref(), c.prop_int("iconTextGap")), c.insets());
        d.width += self.default_bold_plain_width_diff(c);

        // make square or apply minimum width/height
        let icon_only = is_icon_only_or_single_character_button(c);
        if c.client_property_bool(SQUARE_SIZE, self.s.square_size.get()) {
            // make button square (increase width or height so that they are equal)
            d.width = d.width.max(d.height);
            d.height = d.width;
        } else if icon_only && icon.is_none() {
            // make single-character-no-icon button square (increase width)
            d.width = d.width.max(d.height);
        } else if !icon_only
            && !is_tool_bar_button(c)
            && c.border().map(|b| b.as_any().downcast_ref::<FlatBorder>().map(|b| b.is_button_border()).unwrap_or(false)).unwrap_or(false)
            && self.has_default_margins(c)
        {
            // apply minimum width/height
            let fw = (fuu::border_focus_width(c) * 2.0).round() as i32;
            d.width = d.width.max(scale(fuu::minimum_width(c, self.s.minimum_width.get())) + fw);
            d.height = d.height.max(scale(fuu::minimum_height(c, self.s.minimum_height.get())) + fw);
        }
        Some(d)
    }

    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        baseline(c, c.icon(), w, h)
    }

    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            SQUARE_SIZE | MINIMUM_WIDTH | MINIMUM_HEIGHT => c.revalidate(),
            BUTTON_TYPE => {
                c.revalidate();
                c.repaint();
            }
            OUTLINE | TAB_BUTTON_UNDERLINE_PLACEMENT | TAB_BUTTON_UNDERLINE_HEIGHT | TAB_BUTTON_UNDERLINE_COLOR | TAB_BUTTON_SELECTED_BACKGROUND => c.repaint(),
            _ => {}
        }
    }

    fn handle_event(&self, c: Component, e: &Event) -> bool {
        model::handle_button_event(c, e)
    }

    fn style_type(&self, _c: Component) -> Option<String> {
        Some(self.prefix.trim_end_matches('.').to_string())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        match &self.toggle {
            Some(t) => vec![t, &self.s],
            None => vec![&self.s],
        }
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        if let Some(k) = key.strip_prefix("help.") {
            if self.toggle.is_some() {
                return styling::unknown(key);
            }
            return styling::apply_to_icon(&self.help_icon, &self.help_icon_shared, key, k, value);
        }
        let scaled;
        let mut value = value;
        if key == "iconTextGap" && !styling::is_restoring_old_values() {
            if let Value::Int(i) = value {
                scaled = Value::Int(scale(*i));
                value = &scaled;
            }
        }
        styling::apply_to_fields_or_border(&self.style_fields(), c, key, value)
    }
    fn styleable_infos(&self, c: Component) -> Vec<(String, &'static str)> {
        let mut infos = styling::infos_chain(&self.style_fields());
        styling::add_border_infos(&mut infos, c);
        if self.toggle.is_none() {
            if let Some(i) = self.help_icon.borrow().as_ref() {
                styling::put_all_prefix_key(&mut infos, "help.", i.styleable_infos());
            }
        }
        infos
    }
    fn styleable_value(&self, c: Component, key: &str) -> Option<Value> {
        if let Some(k) = key.strip_prefix("help.") {
            return self.help_icon.borrow().as_ref().and_then(|i| i.styleable_value(k));
        }
        styling::value_chain(&self.style_fields(), key).or_else(|| c.border().and_then(|b| b.styleable_value(key)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

//---- FlatRadioButtonUI ----

/// Delegate for radio buttons and check boxes.
pub struct FlatRadioButtonUI {
    pub s: FlatRadioButtonUIStyle,
    style_type: &'static str,
    default_background: Option<Color>,
    icon: RefCell<Option<Rc<dyn Icon>>>,
    icon_shared: Cell<bool>,
}

impl FlatRadioButtonUI {
    /// `style_type` is `RadioButton` or `CheckBox`.
    pub fn new(style_type: &'static str) -> FlatRadioButtonUI {
        FlatRadioButtonUI {
            s: FlatRadioButtonUIStyle::new(&format!("{}.", style_type)),
            style_type,
            default_background: ui_manager::get_color(&format!("{}.background", style_type)),
            icon: RefCell::new(ui_manager::get_icon(&format!("{}.icon", style_type))),
            icon_shared: Cell::new(true),
        }
    }
    /// Default icon.
    pub fn default_icon(&self) -> Option<Rc<dyn Icon>> {
        self.icon.borrow().clone()
    }
    fn real_icon(&self, c: Component) -> Option<Rc<dyn Icon>> {
        c.icon().or_else(|| self.default_icon())
    }
    fn icon_focus_width(&self, c: Component) -> i32 {
        self.real_icon(c).and_then(|i| i.as_any().downcast_ref::<FlatCheckBoxIcon>().map(|i| scale_f(i.focus_width()).round() as i32)).unwrap_or(0)
    }
    fn paint_impl(&self, g: &mut Graphics2D, c: Component) {
        let icon = self.real_icon(c);
        let fm = c.font_metrics();
        let l = layout(c, &fm, icon.as_ref(), c.width(), c.height());
        // paint icon
        let painted = if c.icon().is_some() { model::icon_for_state(c) } else { self.default_icon() };
        if let Some(i) = painted {
            i.paint_icon(Some(c), g, l.icon_rect.x, l.icon_rect.y);
        }
        // paint text
        if !l.text.is_empty() {
            let fg = if c.is_enabled() { c.foreground() } else { self.s.disabled_text.color() };
            paint_text(g, c, l.text_rect, &l.text, fg);
        }
    }
}

impl ComponentUI for FlatRadioButtonUI {
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        model::perform_action(c, action)
    }
    fn install_ui(&self, c: Component) {
        let prefix = format!("{}.", self.style_type);
        model::install_defaults(c, &prefix);
        install_opaque(c, false);
        c.install_prop("iconTextGap", scale(fuu::ui_int(&format!("{}iconTextGap", prefix), 4)));
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        // fill background even if not opaque if
        // - contentAreaFilled is true and
        // - if background color is different to default background color
        // (this paints selection if using the component as cell renderer)
        if !c.is_opaque() && is_content_area_filled(c) {
            let bg = c.background();
            let def = match c.parent() {
                Some(p) if p.kind() == Kind::Custom("CellRendererPane") => p.parent().and_then(|p| p.background()),
                _ => self.default_background,
            };
            if bg != def {
                if let Some(bg) = bg {
                    g.set_color(bg);
                    g.fill_rect(0, 0, c.width(), c.height());
                }
            }
        }
        let fw = self.icon_focus_width(c);
        if fw > 0 {
            let ltr = c.is_left_to_right();
            let halign = match c.prop_int("horizontalAlignment") {
                LEADING if ltr => LEFT,
                TRAILING if !ltr => LEFT,
                LEADING | TRAILING => RIGHT,
                a => a,
            };
            let i = c.insets();
            if (fw > i.left || fw > i.right) && (halign == LEFT || halign == RIGHT) {
                let offset = if halign == LEFT { (fw - i.left).max(0) } else { -(fw - i.right).max(0) };
                // move the graphics origin to the left/right
                g.save();
                g.translate_i(offset, 0);
                self.paint_impl(g, c);
                g.restore();
                return;
            }
        }
        self.paint_impl(g, c);
    }

    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        HtmlView::minimum_size(c, self.preferred_size(c))
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let icon = self.real_icon(c);
        let i = c.insets();
        let mut d = fuu::add_insets_dim(model::preferred_labeled_size(c, icon.as_ref(), c.prop_int("iconTextGap")), i);
        // small insets --> increase width/height by focus width
        let fw = self.icon_focus_width(c);
        if fw > 0 {
            d.width += (fw - i.left).max(0) + (fw - i.right).max(0);
            d.height += (fw - i.top).max(0) + (fw - i.bottom).max(0);
        }
        Some(d)
    }

    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        baseline(c, self.real_icon(c), w, h)
    }

    fn handle_event(&self, c: Component, e: &Event) -> bool {
        model::handle_button_event(c, e)
    }

    fn style_type(&self, _c: Component) -> Option<String> {
        Some(self.style_type.to_string())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        if let Some(k) = key.strip_prefix("icon.") {
            if let Some(i) = c.icon() {
                return if i.is_styleable() { i.apply_style_property(k, value) } else { styling::unknown(key) };
            }
            return styling::apply_to_icon(&self.icon, &self.icon_shared, key, k, value);
        }
        if key == "iconTextGap" && !styling::is_restoring_old_values() {
            if let Value::Int(i) = value {
                return styling::apply_to_fields_or_component(&self.style_fields(), c, key, &Value::Int(scale(*i)));
            }
        }
        styling::apply_to_fields_or_component(&self.style_fields(), c, key, value)
    }
    fn styleable_infos(&self, c: Component) -> Vec<(String, &'static str)> {
        let mut infos = styling::infos_chain(&self.style_fields());
        if let Some(i) = self.real_icon(c) {
            styling::put_all_prefix_key(&mut infos, "icon.", i.styleable_infos());
        }
        infos
    }
    fn styleable_value(&self, c: Component, key: &str) -> Option<Value> {
        if let Some(k) = key.strip_prefix("icon.") {
            return self.real_icon(c).and_then(|i| i.styleable_value(k));
        }
        styling::value_chain(&self.style_fields(), key)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
