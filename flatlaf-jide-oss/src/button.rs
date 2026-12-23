//! Buttons (port of `FlatJideButtonUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::icons::Icon;
use flatlaf::swing::button::{self, LabelLayout};
use flatlaf::swing::constants::{HORIZONTAL, VERTICAL};
use flatlaf::ui::event::Event;
use flatlaf::ui::flat::button::paint_text;
use flatlaf::ui::{install_opaque, set_ui_class, ComponentUI};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension, Insets, Rectangle};

use crate::painter::{ButtonStyle, FlatJidePainter, State};

/// States of a button that can have own colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonState {
    Default,
    /// mouse is over the button
    Rollover,
    /// pressed, or selected and mouse over
    Pressed,
    Selected,
}

pub(crate) struct ButtonData {
    style: Cell<ButtonStyle>,
    orientation: Cell<i32>,
    always_underlined: Cell<bool>,
    /// background and foreground by state
    colors: RefCell<Vec<(ButtonState, Option<Color>, Option<Color>)>>,
}

component_type! {
    /// A button (`JideButton`), or a toggle button (`JideToggleButton`), that is usually
    /// used in tool bars.
    JideButton, ButtonData
}

impl JideButton {
    pub fn new(text: &str) -> JideButton {
        JideButton::create(Component::button(text))
    }
    /// Creates a `JideToggleButton`.
    pub fn toggle(text: &str) -> JideButton {
        JideButton::create(Component::toggle_button(text))
    }
    pub fn with_icon(text: &str, icon: Option<Rc<dyn Icon>>) -> JideButton {
        let b = JideButton::new(text);
        b.set_icon(icon);
        b
    }
    fn create(c: Component) -> JideButton {
        let b = JideButton::attach(c, ButtonData { style: Cell::default(), orientation: Cell::new(HORIZONTAL), always_underlined: Cell::default(), colors: RefCell::default() });
        // do not steal focus from other components
        c.put_client_property("requestFocusEnabled", false);
        c.set_focusable(false);
        set_ui_class(c, "JideButtonUI", |_| Rc::new(FlatJideButtonUI::new()));
        b
    }

    pub fn button_style(&self) -> ButtonStyle {
        self.data.style.get()
    }
    pub fn set_button_style(&self, style: ButtonStyle) {
        self.data.style.set(style);
        self.component.repaint();
    }
    /// Whether the text of a button with style [`ButtonStyle::Hyperlink`] is always underlined, and not only
    /// if the mouse is over it.
    pub fn is_always_show_hyperlink(&self) -> bool {
        self.data.always_underlined.get()
    }
    pub fn set_always_show_hyperlink(&self, v: bool) {
        self.data.always_underlined.set(v);
        self.component.repaint();
    }
    fn colors(&self, s: ButtonState) -> (Option<Color>, Option<Color>) {
        self.data.colors.borrow().iter().find(|c| c.0 == s).map_or((None, None), |c| (c.1, c.2))
    }
    fn set_colors(&self, s: ButtonState, background: Option<Color>, foreground: Option<Color>) {
        let mut c = self.data.colors.borrow_mut();
        c.retain(|c| c.0 != s);
        c.push((s, background, foreground));
        drop(c);
        self.component.repaint();
    }
    pub fn background_of_state(&self, s: ButtonState) -> Option<Color> {
        self.colors(s).0
    }
    /// Background of a button that is in the given state; `None` for the default. It is not used in state
    /// [`ButtonState::Default`], and not for the styles [`ButtonStyle::Flat`] and [`ButtonStyle::Hyperlink`].
    pub fn set_background_of_state(&self, s: ButtonState, c: Option<Color>) {
        self.set_colors(s, c, self.colors(s).1);
    }
    pub fn foreground_of_state(&self, s: ButtonState) -> Option<Color> {
        self.colors(s).1
    }
    pub fn set_foreground_of_state(&self, s: ButtonState, c: Option<Color>) {
        self.set_colors(s, self.colors(s).0, c);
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
}

/// Runs a function with a graphics context in which a component with vertical orientation
/// is painted as if it has horizontal orientation. Size passed to the function is the size
/// of the horizontal component.
pub(crate) fn paint_oriented(g: &mut Graphics2D, c: Component, vertical: bool, clockwise: bool, f: impl FnOnce(&mut Graphics2D, i32, i32)) {
    let (w, h) = (c.width(), c.height());
    if !vertical {
        f(g, w, h);
        return;
    }
    g.with_saved(|g| {
        if clockwise {
            g.translate_i(w, 0);
            g.rotate(FRAC_PI_2);
        } else {
            g.translate_i(0, h);
            g.rotate(-FRAC_PI_2);
        }
        f(g, h, w);
    });
}

pub(crate) fn rotate_insets(i: Insets, vertical: bool) -> Insets {
    if vertical {
        Insets::new(i.right, i.top, i.left, i.bottom)
    } else {
        i
    }
}

/// Icon, text and foreground of a button. Icons are not rotated for vertical orientation.
pub(crate) fn paint_button_contents(g: &mut Graphics2D, c: Component, vertical: bool, l: &LabelLayout, icon: Option<&Rc<dyn Icon>>, foreground: Option<Color>) {
    if let Some(icon) = icon {
        let r = l.icon_rect;
        let (x, y) = if vertical { (c.width() - r.y - r.height, r.x) } else { (r.x, r.y) };
        icon.paint_icon(Some(c), g, x, y);
    }
    if !l.text.is_empty() {
        paint_oriented(g, c, vertical, true, |g, _, _| {
            paint_text(g, c, l.text_rect, &l.text, foreground);
        });
    }
}

/// Delegate for [`JideButton`]s.
pub struct FlatJideButtonUI {
    painter: FlatJidePainter,
    disabled_foreground: Option<Color>,
}

impl FlatJideButtonUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatJideButtonUI {
        FlatJideButtonUI { painter: FlatJidePainter::new(), disabled_foreground: ui_manager::get_color("Button.disabledForeground") }
    }
    fn is_vertical(c: Component) -> bool {
        JideButton::of(c).is_some_and(|b| b.orientation() == VERTICAL)
    }
    fn state(c: Component) -> State {
        let selected = c.is_selected();
        if !c.is_enabled() {
            return if selected { State::Selected } else { State::Default };
        }
        let rollover = c.is_rollover();
        if (c.is_pressed() && c.is_armed()) || (selected && rollover) {
            State::Pressed
        } else if selected {
            State::Selected
        } else if rollover {
            State::Rollover
        } else {
            State::Default
        }
    }
    fn button_state(c: Component) -> ButtonState {
        match Self::state(c) {
            State::Pressed => ButtonState::Pressed,
            State::Selected => ButtonState::Selected,
            State::Rollover => ButtonState::Rollover,
            _ => ButtonState::Default,
        }
    }
    /// Paints icon and text.
    pub(crate) fn paint_contents(&self, g: &mut Graphics2D, c: Component) {
        let style = JideButton::of(c).map(|b| b.button_style()).unwrap_or_default();
        let vertical = Self::is_vertical(c);
        let (full, enabled) = (c.local_bounds(), c.is_enabled());
        let (w, h) = if vertical { (full.height, full.width) } else { (full.width, full.height) };
        let i = rotate_insets(c.insets(), vertical);
        let icon = button::icon_for_state(c);
        let view = Rectangle::new(i.left, i.top, w - i.width(), h - i.height());
        let l = button::layout_labeled(c, &c.font_metrics(), icon.as_ref(), c.prop_int("iconTextGap"), view);
        let own = JideButton::of(c).and_then(|b| b.foreground_of_state(Self::button_state(c)));
        let fg = if enabled { own.or_else(|| c.foreground()) } else { self.disabled_foreground };
        paint_button_contents(g, c, vertical, &l, icon.as_ref(), fg);
        if style == ButtonStyle::Hyperlink && enabled && (c.is_rollover() || JideButton::of(c).is_some_and(|b| b.is_always_show_hyperlink())) && !l.text.is_empty() {
            if let Some(fg) = fg {
                paint_oriented(g, c, vertical, true, |g, _, _| {
                    let r = l.text_rect;
                    g.set_color(fg);
                    g.fill_rect(r.x, r.bottom() - scale(2), r.width, scale(1));
                });
            }
        }
    }
}

impl ComponentUI for FlatJideButtonUI {
    fn install_ui(&self, c: Component) {
        button::install_defaults(c, "JideButton.");
        c.install_prop("iconTextGap", ui_manager::get_int("JideButton.textIconGap"));
        install_opaque(c, false);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let style = JideButton::of(c).map(|b| b.button_style()).unwrap_or_default();
        let state = Self::state(c);
        let enabled = c.is_enabled();
        // paint background
        let full = c.local_bounds();
        if state != State::Default && (enabled || style != ButtonStyle::Flat) || style == ButtonStyle::Toolbox {
            let own = JideButton::of(c).and_then(|b| b.background_of_state(Self::button_state(c)));
            match own.filter(|_| matches!(style, ButtonStyle::Toolbar | ButtonStyle::Toolbox)) {
                Some(bg) => self.painter.with_background(bg).paint(g, style, full, full, state),
                None => self.painter.paint(g, style, full, full, state),
            }
        }
        self.paint_contents(g, c);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let icon = button::icon_for_state(c);
        let vertical = Self::is_vertical(c);
        let i = rotate_insets(c.insets(), vertical);
        let d = button::preferred_labeled_size(c, icon.as_ref(), c.prop_int("iconTextGap"));
        let (w, h) = (d.width + i.width(), d.height + i.height());
        Some(if vertical { Dimension::new(h, w) } else { Dimension::new(w, h) })
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        if c.text().is_empty() || Self::is_vertical(c) {
            return -1;
        }
        let i = c.insets();
        let icon = button::icon_for_state(c);
        let fm = c.font_metrics();
        let view = Rectangle::new(i.left, i.top, w - i.width(), h - i.height());
        button::layout_labeled(c, &fm, icon.as_ref(), c.prop_int("iconTextGap"), view).text_rect.y + fm.ascent()
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        button::handle_button_event(c, e)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
