//! Backgrounds of JIDE buttons (port of `FlatJidePainter`).

use flatlaf::graphics::{Graphics2D, Paint};
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::{ui_manager, Color, Rectangle};

/// Style of [`JideButton`](crate::JideButton)s and [`JideSplitButton`](crate::JideSplitButton)s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonStyle {
    /// No border, except if the mouse is over the button or if it is selected.
    #[default]
    Toolbar,
    /// Always has a border.
    Toolbox,
    /// No border, except if the mouse is over the button or if it is selected.
    Flat,
    /// Looks like a hyperlink.
    Hyperlink,
}

/// State of a button or of a part of a split button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Default,
    Rollover,
    /// same as rollover, but toolbox buttons are not raised
    RolloverPlain,
    Selected,
    /// pressed, or selected and mouse over
    Pressed,
    /// menu of a split button is shown
    MenuOpen,
}

/// Paints the backgrounds of JIDE buttons.
pub struct FlatJidePainter {
    pub(crate) arc: i32,
    focused_background: Option<Color>,
    selected_background: Option<Color>,
    selected_and_focused_background: Option<Color>,
    highlight: Option<Color>,
    panel_background: Option<Color>,
    border_color: Option<Color>,
}

impl FlatJidePainter {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatJidePainter {
        let color = ui_manager::get_color;
        FlatJidePainter {
            arc: ui_manager::get_int("Button.arc"),
            focused_background: color("JideButton.focusedBackground"),
            selected_background: color("JideButton.selectedBackground"),
            selected_and_focused_background: color("JideButton.selectedAndFocusedBackground"),
            highlight: color("JideButton.highlight"),
            // avoid white background in arrow area of selected split button
            panel_background: color("Panel.background"),
            border_color: color("JideButton.borderColor"),
        }
    }

    fn background(&self, state: State) -> Option<Color> {
        match state {
            State::Default => self.panel_background,
            State::Rollover | State::RolloverPlain => self.focused_background,
            State::Selected | State::MenuOpen => self.selected_background,
            State::Pressed => self.selected_and_focused_background,
        }
    }

    /// Same painter, but all states have the given background.
    pub(crate) fn with_background(&self, c: Color) -> FlatJidePainter {
        let c = Some(c);
        FlatJidePainter { focused_background: c, selected_background: c, selected_and_focused_background: c, panel_background: c, ..*self }
    }

    /// Paints the background of a button, or of the part `rect` of a split button that has the bounds `full`.
    pub(crate) fn paint(&self, g: &mut Graphics2D, style: ButtonStyle, full: Rectangle, rect: Rectangle, state: State) {
        match style {
            ButtonStyle::Toolbar => self.paint_toolbar(g, full, rect, state),
            ButtonStyle::Toolbox => self.paint_toolbox(g, rect, state),
            ButtonStyle::Flat if state != State::Default => self.paint_flat(g, rect, state),
            _ => {}
        }
    }

    /// For split buttons, a single rounded rectangle for the whole button is painted twice,
    /// but clipped to the main area and to the arrow area.
    fn paint_toolbar(&self, g: &mut Graphics2D, full: Rectangle, rect: Rectangle, state: State) {
        let old = fuu::set_rendering_hints(g);
        let arc = scale_f(self.arc as f32);
        g.with_saved(|g| {
            if rect != full {
                g.clip_rect_i(rect.x, rect.y, rect.width, rect.height);
            }
            let (x, y, w, h) = (full.x, full.y, full.width, full.height);
            if let Some(bg) = self.background(state) {
                g.set_color(bg);
                fuu::paint_component_background(g, x, y, w, h, 0.0, arc);
            }
            if let Some(c) = self.border_color {
                g.set_color(c);
                fuu::paint_outlined_component(g, x, y, w, h, 0.0, 0.0, 0.0, scale_f(1.0), arc, None, Some(Paint::Color(c)), None);
                // separator line
                if rect.x > full.x {
                    g.set_color(c);
                    g.fill_rect_f(rect.x as f32, rect.y as f32, scale_f(1.0), rect.height as f32);
                }
            }
        });
        fuu::reset_rendering_hints(g, old);
    }

    fn paint_toolbox(&self, g: &mut Graphics2D, r: Rectangle, state: State) {
        if state == State::MenuOpen {
            self.paint_open(g, r);
            return;
        }
        let lw = scale(1);
        if state != State::Default {
            if let Some(bg) = self.background(state) {
                g.set_color(bg);
                g.fill_rect(r.x, r.y, r.width, r.height);
            }
        }
        let Some(c) = self.border_color else { return };
        g.set_color(c);
        frame(g, r, lw);
        match state {
            // raised
            State::Rollover => {
                g.fill_rect(r.x, r.bottom() - 2 * lw, r.width, lw);
                g.fill_rect(r.right() - 2 * lw, r.y, lw, r.height);
            }
            // lowered
            State::Selected | State::Pressed => {
                g.fill_rect(r.x, r.y + lw, r.width, lw);
                g.fill_rect(r.x + lw, r.y, lw, r.height);
            }
            _ => {}
        }
    }

    fn paint_flat(&self, g: &mut Graphics2D, r: Rectangle, state: State) {
        if state == State::MenuOpen {
            self.paint_open(g, r);
            return;
        }
        if let Some(bg) = self.highlight {
            g.set_color(bg);
            g.fill_rect(r.x, r.y, r.width, r.height);
        }
        if let Some(c) = self.border_color {
            g.set_color(c);
            frame(g, r, scale(1));
        }
    }

    /// Border that is open at the side of the menu.
    fn paint_open(&self, g: &mut Graphics2D, r: Rectangle) {
        let Some(c) = self.border_color else { return };
        let lw = scale(1);
        g.set_color(c);
        g.fill_rect(r.x, r.y, r.width - lw, lw);
        g.fill_rect(r.x, r.y, lw, r.height);
        g.fill_rect(r.right() - 2 * lw, r.y, lw, r.height);
    }
}

fn frame(g: &mut Graphics2D, r: Rectangle, lw: i32) {
    g.fill_rect(r.x, r.y, r.width, lw);
    g.fill_rect(r.x, r.bottom() - lw, r.width, lw);
    g.fill_rect(r.x, r.y + lw, lw, r.height - 2 * lw);
    g.fill_rect(r.right() - lw, r.y + lw, lw, r.height - 2 * lw);
}
