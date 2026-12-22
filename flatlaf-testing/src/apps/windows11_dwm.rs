//! Window attributes of the Desktop Window Manager on Windows 11 (port of `FlatWindows11DwmTest`).

use super::prelude::*;
use flatlaf::laf::system_properties;
use flatlaf_winit::native::windows::{self, AttributeColor, CornerPreference};

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub light_mode_radio_button: Component,
    pub dark_mode_radio_button: Component,
    pub border_default_radio_button: Component,
    pub border_red_radio_button: Component,
    pub border_green_radio_button: Component,
    pub border_none_radio_button: Component,
    pub caption_default_radio_button: Component,
    pub caption_green_radio_button: Component,
    pub caption_yellow_radio_button: Component,
    pub caption_black_radio_button: Component,
    pub text_default_radio_button: Component,
    pub text_red_radio_button: Component,
    pub text_blue_radio_button: Component,
    pub text_white_radio_button: Component,
    pub corner_default_radio_button: Component,
    pub corner_dont_round_radio_button: Component,
    pub corner_round_radio_button: Component,
    pub corner_round_small_radio_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let mode_label = Component::label("");
        let light_mode_radio_button = Component::radio_button("");
        let dark_mode_radio_button = Component::radio_button("");
        let border_label = Component::label("");
        let border_default_radio_button = Component::radio_button("");
        let border_red_radio_button = Component::radio_button("");
        let border_green_radio_button = Component::radio_button("");
        let border_none_radio_button = Component::radio_button("");
        let caption_label = Component::label("");
        let caption_default_radio_button = Component::radio_button("");
        let caption_green_radio_button = Component::radio_button("");
        let caption_yellow_radio_button = Component::radio_button("");
        let caption_black_radio_button = Component::radio_button("");
        let text_label = Component::label("");
        let text_default_radio_button = Component::radio_button("");
        let text_red_radio_button = Component::radio_button("");
        let text_blue_radio_button = Component::radio_button("");
        let text_white_radio_button = Component::radio_button("");
        let corner_label = Component::label("");
        let corner_default_radio_button = Component::radio_button("");
        let corner_dont_round_radio_button = Component::radio_button("");
        let corner_round_radio_button = Component::radio_button("");
        let corner_round_small_radio_button = Component::radio_button("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[fill][left][left][left][left]",
            "[fill]para[][][][]",
        )));
        mode_label.set_text("Mode:");
        this.add_to(mode_label, "cell 0 0");
        light_mode_radio_button.set_text("Light");
        light_mode_radio_button.set_selected(true);
        this.add_to(light_mode_radio_button, "cell 1 0");
        dark_mode_radio_button.set_text("Dark");
        this.add_to(dark_mode_radio_button, "cell 2 0");
        border_label.set_text("Border Color:");
        this.add_to(border_label, "cell 0 1");
        border_default_radio_button.set_text("Default");
        border_default_radio_button.set_selected(true);
        this.add_to(border_default_radio_button, "cell 1 1");
        border_red_radio_button.set_text("Red");
        this.add_to(border_red_radio_button, "cell 2 1");
        border_green_radio_button.set_text("Green");
        this.add_to(border_green_radio_button, "cell 3 1");
        border_none_radio_button.set_text("None");
        this.add_to(border_none_radio_button, "cell 4 1");
        caption_label.set_text("Caption Color:");
        this.add_to(caption_label, "cell 0 2");
        caption_default_radio_button.set_text("Default");
        caption_default_radio_button.set_selected(true);
        this.add_to(caption_default_radio_button, "cell 1 2");
        caption_green_radio_button.set_text("Green");
        this.add_to(caption_green_radio_button, "cell 2 2");
        caption_yellow_radio_button.set_text("Yellow");
        this.add_to(caption_yellow_radio_button, "cell 3 2");
        caption_black_radio_button.set_text("Black");
        this.add_to(caption_black_radio_button, "cell 4 2");
        text_label.set_text("Text Color:");
        this.add_to(text_label, "cell 0 3");
        text_default_radio_button.set_text("Default");
        text_default_radio_button.set_selected(true);
        this.add_to(text_default_radio_button, "cell 1 3");
        text_red_radio_button.set_text("Red");
        this.add_to(text_red_radio_button, "cell 2 3");
        text_blue_radio_button.set_text("Blue");
        this.add_to(text_blue_radio_button, "cell 3 3");
        text_white_radio_button.set_text("White");
        this.add_to(text_white_radio_button, "cell 4 3");
        corner_label.set_text("Corner:");
        this.add_to(corner_label, "cell 0 4");
        corner_default_radio_button.set_text("Default");
        corner_default_radio_button.set_selected(true);
        this.add_to(corner_default_radio_button, "cell 1 4 4 1");
        corner_dont_round_radio_button.set_text("Don't Round");
        this.add_to(corner_dont_round_radio_button, "cell 1 4 4 1");
        corner_round_radio_button.set_text("Round");
        this.add_to(corner_round_radio_button, "cell 1 4 4 1");
        corner_round_small_radio_button.set_text("Round Small");
        this.add_to(corner_round_small_radio_button, "cell 1 4 4 1");
        let mode_button_group = ButtonGroup::new();
        mode_button_group.add(light_mode_radio_button);
        mode_button_group.add(dark_mode_radio_button);
        let border_color_button_group = ButtonGroup::new();
        border_color_button_group.add(border_default_radio_button);
        border_color_button_group.add(border_red_radio_button);
        border_color_button_group.add(border_green_radio_button);
        border_color_button_group.add(border_none_radio_button);
        let caption_color_button_group = ButtonGroup::new();
        caption_color_button_group.add(caption_default_radio_button);
        caption_color_button_group.add(caption_green_radio_button);
        caption_color_button_group.add(caption_yellow_radio_button);
        caption_color_button_group.add(caption_black_radio_button);
        let text_color_button_group = ButtonGroup::new();
        text_color_button_group.add(text_default_radio_button);
        text_color_button_group.add(text_red_radio_button);
        text_color_button_group.add(text_blue_radio_button);
        text_color_button_group.add(text_white_radio_button);
        let corner_button_group = ButtonGroup::new();
        corner_button_group.add(corner_default_radio_button);
        corner_button_group.add(corner_dont_round_radio_button);
        corner_button_group.add(corner_round_radio_button);
        corner_button_group.add(corner_round_small_radio_button);
        Form {
            this,
            light_mode_radio_button,
            dark_mode_radio_button,
            border_default_radio_button,
            border_red_radio_button,
            border_green_radio_button,
            border_none_radio_button,
            caption_default_radio_button,
            caption_green_radio_button,
            caption_yellow_radio_button,
            caption_black_radio_button,
            text_default_radio_button,
            text_red_radio_button,
            text_blue_radio_button,
            text_white_radio_button,
            corner_default_radio_button,
            corner_dont_round_radio_button,
            corner_round_radio_button,
            corner_round_small_radio_button,
        }
    }
}

pub struct FlatWindows11DwmTest {
    form: Form,
}

impl Deref for FlatWindows11DwmTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatWindows11DwmTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [light_mode_radio_button, dark_mode_radio_button] => mode_changed);
        connect!(self, on_action, [border_default_radio_button, border_red_radio_button, border_green_radio_button, border_none_radio_button] => border_color_changed);
        connect!(self, on_action, [caption_default_radio_button, caption_green_radio_button, caption_yellow_radio_button, caption_black_radio_button] => caption_color_changed);
        connect!(self, on_action, [text_default_radio_button, text_red_radio_button, text_blue_radio_button, text_white_radio_button] => text_color_changed);
        connect!(self, on_action, [corner_default_radio_button, corner_dont_round_radio_button, corner_round_radio_button, corner_round_small_radio_button] => corner_changed);
    }
}

impl FlatWindows11DwmTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        // disable custom window decorations
        system_properties::set(system_properties::USE_WINDOW_DECORATIONS, "false");
        frame.set_content(|| Self::new().this);
    }

    pub fn new() -> Rc<FlatWindows11DwmTest> {
        let t = Rc::new(FlatWindows11DwmTest { form: Form::new(test_panel()) });
        t.connect();
        t
    }

    fn hwnd(&self) -> Option<isize> {
        let h = self.this.window().and_then(windows::hwnd).filter(|_| windows::is_loaded());
        if h.is_none() {
            show_message_dialog(Some(self.this), "FlatLaf native windows library not loaded/available.", None, INFORMATION_MESSAGE);
        }
        h
    }

    fn mode_changed(&self) {
        if let Some(h) = self.hwnd() {
            windows::dwm_set_window_attribute_bool(h, windows::DWMWA_USE_IMMERSIVE_DARK_MODE, self.dark_mode_radio_button.is_selected());
        }
    }

    fn set_color(&self, attribute: u32, colors: &[(Component, AttributeColor)]) {
        if let Some(h) = self.hwnd() {
            let color = colors.iter().find(|c| c.0.is_selected()).map_or(AttributeColor::Default, |c| c.1);
            windows::dwm_set_window_attribute_color(h, attribute, color);
        }
    }
    fn border_color_changed(&self) {
        self.set_color(
            windows::DWMWA_BORDER_COLOR,
            &[
                (self.border_red_radio_button, AttributeColor::Color(Color::RED)),
                (self.border_green_radio_button, AttributeColor::Color(Color::GREEN)),
                (self.border_none_radio_button, AttributeColor::None),
            ],
        );
    }
    fn caption_color_changed(&self) {
        self.set_color(
            windows::DWMWA_CAPTION_COLOR,
            &[
                (self.caption_green_radio_button, AttributeColor::Color(Color::GREEN)),
                (self.caption_yellow_radio_button, AttributeColor::Color(Color::YELLOW)),
                (self.caption_black_radio_button, AttributeColor::Color(Color::BLACK)),
            ],
        );
    }
    fn text_color_changed(&self) {
        self.set_color(
            windows::DWMWA_TEXT_COLOR,
            &[
                (self.text_red_radio_button, AttributeColor::Color(Color::RED)),
                (self.text_blue_radio_button, AttributeColor::Color(Color::BLUE)),
                (self.text_white_radio_button, AttributeColor::Color(Color::WHITE)),
            ],
        );
    }

    fn corner_changed(&self) {
        let Some(h) = self.hwnd() else { return };
        let p = if self.corner_dont_round_radio_button.is_selected() {
            CornerPreference::DoNotRound
        } else if self.corner_round_radio_button.is_selected() {
            CornerPreference::Round
        } else if self.corner_round_small_radio_button.is_selected() {
            CornerPreference::RoundSmall
        } else {
            CornerPreference::Default
        };
        windows::dwm_set_window_corner_preference(h, p);
    }
}
