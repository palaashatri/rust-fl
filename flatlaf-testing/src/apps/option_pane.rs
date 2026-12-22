//! Option panes (port of `FlatOptionPaneTest`).

use super::prelude::*;
use flatlaf_demo::scrollable_panel::ScrollablePanel;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub show_title_bar_icon_check_box: Component,
    pub custom_option_pane: Component,
    pub show_with_custom_icon_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel9 = ScrollablePanel::new();
        let plain_label = Component::label("");
        let panel1 = Component::panel(FlowLayout::centered());
        let plain_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let plain_show_dialog_label = show_dialog_link_label(plain_label, plain_option_pane);
        let show_title_bar_icon_check_box = Component::check_box("");
        let error_label = Component::label("");
        let panel2 = Component::panel(FlowLayout::centered());
        let error_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let error_show_dialog_label = show_dialog_link_label(error_label, error_option_pane);
        let show_with_custom_icon_button = Component::button("");
        let information_label = Component::label("");
        let panel3 = Component::panel(FlowLayout::centered());
        let information_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let information_show_dialog_label = show_dialog_link_label(information_label, information_option_pane);
        let question_label = Component::label("");
        let panel4 = Component::panel(FlowLayout::centered());
        let question_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let question_show_dialog_label = show_dialog_link_label(question_label, question_option_pane);
        let warning_label = Component::label("");
        let panel5 = Component::panel(FlowLayout::centered());
        let warning_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let warning_show_dialog_label = show_dialog_link_label(warning_label, warning_option_pane);
        let input_label = Component::label("");
        let panel7 = Component::panel(FlowLayout::centered());
        let input_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let input_show_dialog_label = show_dialog_link_label(input_label, input_option_pane);
        let input_icon_label = Component::label("");
        let panel8 = Component::panel(FlowLayout::centered());
        let input_icon_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let input_icon_show_dialog_label = show_dialog_link_label(input_icon_label, input_icon_option_pane);
        let custom_label = Component::label("");
        let panel6 = Component::panel(FlowLayout::centered());
        let custom_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let custom_show_dialog_label = show_dialog_link_label(custom_label, custom_option_pane);
        let right_to_left_label = Component::label("");
        let panel10 = Component::panel(FlowLayout::centered());
        let right_to_left_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let right_to_left_show_dialog_label = show_dialog_link_label(right_to_left_label, right_to_left_option_pane);
        this.set_border(empty_border());
        panel9.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][][fill]",
            "[top][top][top][top][top][top][top][top][top]",
        )));
        plain_label.set_text("Plain");
        panel9.add_to(plain_label, "cell 0 0");
        panel1.set_border(gray_line_border());
        panel1.set_layout(Some(BorderLayout::new(0, 0)));
        plain_option_pane.set_message("Hello world.");
        panel1.add_to(plain_option_pane, BORDER_CENTER);
        panel9.add_to(panel1, "cell 1 0");
        panel9.add_to(plain_show_dialog_label, "cell 1 0");
        show_title_bar_icon_check_box.set_text("Show window title bar icon");
        panel9.add_to(show_title_bar_icon_check_box, "cell 2 0");
        error_label.set_text("Error");
        panel9.add_to(error_label, "cell 0 1");
        panel2.set_border(gray_line_border());
        panel2.set_layout(Some(BorderLayout::new(0, 0)));
        error_option_pane.set_prop("messageType", ERROR_MESSAGE);
        error_option_pane.set_prop("optionType", OK_CANCEL_OPTION);
        error_option_pane.set_message("Your PC ran into a problem. Buy a new one.");
        panel2.add_to(error_option_pane, BORDER_CENTER);
        panel9.add_to(panel2, "cell 1 1");
        panel9.add_to(error_show_dialog_label, "cell 1 1");
        show_with_custom_icon_button.set_text("Show with custom icon");
        panel9.add_to(show_with_custom_icon_button, "cell 2 1");
        information_label.set_text("Information");
        panel9.add_to(information_label, "cell 0 2");
        panel3.set_border(gray_line_border());
        panel3.set_layout(Some(BorderLayout::new(0, 0)));
        information_option_pane.set_prop("messageType", INFORMATION_MESSAGE);
        information_option_pane.set_prop("optionType", YES_NO_OPTION);
        information_option_pane.set_message("Text with\nmultiple lines\n(use \\n to separate lines)");
        panel3.add_to(information_option_pane, BORDER_CENTER);
        panel9.add_to(panel3, "cell 1 2");
        panel9.add_to(information_show_dialog_label, "cell 1 2");
        question_label.set_text("Question");
        panel9.add_to(question_label, "cell 0 3");
        panel4.set_border(gray_line_border());
        panel4.set_layout(Some(BorderLayout::new(0, 0)));
        question_option_pane.set_prop("messageType", QUESTION_MESSAGE);
        question_option_pane.set_prop("optionType", YES_NO_CANCEL_OPTION);
        question_option_pane.set_message("Answer the question. What question? Don't know. Just writing useless text to make this longer than 80 characters.");
        panel4.add_to(question_option_pane, BORDER_CENTER);
        panel9.add_to(panel4, "cell 1 3");
        panel9.add_to(question_show_dialog_label, "cell 2 3");
        warning_label.set_text("Warning");
        panel9.add_to(warning_label, "cell 0 4");
        panel5.set_border(gray_line_border());
        panel5.set_layout(Some(BorderLayout::new(0, 0)));
        warning_option_pane.set_prop("messageType", WARNING_MESSAGE);
        warning_option_pane.set_prop("optionType", OK_CANCEL_OPTION);
        warning_option_pane.set_message("<html>I like <b>bold</b>,<br> and I like <i>italic</i>,<br> and I like to have<br> many lines.<br> Lots of lines.");
        panel5.add_to(warning_option_pane, BORDER_CENTER);
        panel9.add_to(panel5, "cell 1 4");
        panel9.add_to(warning_show_dialog_label, "cell 1 4");
        input_label.set_text("Input");
        panel9.add_to(input_label, "cell 0 5");
        panel7.set_border(gray_line_border());
        panel7.set_layout(Some(BorderLayout::new(0, 0)));
        input_option_pane.set_wants_input(None, Value::Null);
        input_option_pane.set_prop("optionType", OK_CANCEL_OPTION);
        input_option_pane.set_message("Enter whatever you want:");
        panel7.add_to(input_option_pane, BORDER_CENTER);
        panel9.add_to(panel7, "cell 1 5");
        panel9.add_to(input_show_dialog_label, "cell 1 5");
        input_icon_label.set_text("Input + icon");
        panel9.add_to(input_icon_label, "cell 0 6");
        panel8.set_border(gray_line_border());
        panel8.set_layout(Some(BorderLayout::new(0, 0)));
        input_icon_option_pane.set_prop("messageType", INFORMATION_MESSAGE);
        input_icon_option_pane.set_wants_input(None, Value::Null);
        input_icon_option_pane.set_prop("optionType", OK_CANCEL_OPTION);
        input_icon_option_pane.set_message("Enter something:");
        panel8.add_to(input_icon_option_pane, BORDER_CENTER);
        panel9.add_to(panel8, "cell 1 6");
        panel9.add_to(input_icon_show_dialog_label, "cell 1 6");
        custom_label.set_text("Custom");
        panel9.add_to(custom_label, "cell 0 7");
        panel6.set_border(gray_line_border());
        panel6.set_layout(Some(BorderLayout::new(0, 0)));
        custom_option_pane.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        panel6.add_to(custom_option_pane, BORDER_CENTER);
        panel9.add_to(panel6, "cell 1 7");
        panel9.add_to(custom_show_dialog_label, "cell 1 7");
        right_to_left_label.set_text("Right-to-left:");
        panel9.add_to(right_to_left_label, "cell 0 8");
        panel10.set_border(gray_line_border());
        panel10.set_layout(Some(BorderLayout::new(0, 0)));
        right_to_left_option_pane.set_prop("messageType", INFORMATION_MESSAGE);
        right_to_left_option_pane.set_message("\u{0627}\u{0644}\u{0645}\u{0627}\u{062f}\u{0629} 1 \u{064a}\u{0648}\u{0644}\u{062f} \u{062c}\u{0645}\u{064a}\u{0639} \u{0627}\u{0644}\u{0646}\u{0627}\u{0633} \u{0623}\u{062d}\u{0631}\u{0627}\u{0631}\u{064b}\u{0627} \u{0645}\u{062a}\u{0633}\u{0627}\u{0648}\u{064a}\u{0646} \u{0641}\u{064a} \u{0627}\u{0644}\u{0643}\u{0631}\u{0627}\u{0645}\u{0629} \u{0648}\u{0627}\u{0644}\u{062d}\u{0642}\u{0648}\u{0642}. \u{0648}\u{0642}\u{062f} \u{0648}\u{0647}\u{0628}\u{0648}\u{0627} \u{0639}\u{0642}\u{0644}\u{0627}\u{064b} \u{0648}\u{0636}\u{0645}\u{064a}\u{0631}\u{064b}\u{0627} \u{0648}\u{0639}\u{0644}\u{064a}\u{0647}\u{0645} \u{0623}\u{0646} \u{064a}\u{0639}\u{0627}\u{0645}\u{0644} \u{0628}\u{0639}\u{0636}\u{0647}\u{0645} \u{0628}\u{0639}\u{0636}\u{064b}\u{0627} \u{0628}\u{0631}\u{0648}\u{062d} \u{0627}\u{0644}\u{0625}\u{062e}\u{0627}\u{0621}.\n\u{0627}\u{0644}\u{0645}\u{0627}\u{062f}\u{0629} 1 \u{064a}\u{0648}\u{0644}\u{062f} \u{062c}\u{0645}\u{064a}\u{0639} \u{0627}\u{0644}\u{0646}\u{0627}\u{0633} \u{0623}\u{062d}\u{0631}\u{0627}\u{0631}\u{064b}\u{0627} \u{0645}\u{062a}\u{0633}\u{0627}\u{0648}\u{064a}\u{0646} \u{0641}\u{064a} \u{0627}\u{0644}\u{0643}\u{0631}\u{0627}\u{0645}\u{0629} \u{0648}\u{0627}\u{0644}\u{062d}\u{0642}\u{0648}\u{0642}. \u{0648}\u{0642}\u{062f} \u{0648}\u{0647}\u{0628}\u{0648}\u{0627} \u{0639}\u{0642}\u{0644}\u{0627}\u{064b} \u{0648}\u{0636}\u{0645}\u{064a}\u{0631}\u{064b}\u{0627} \u{0648}\u{0639}\u{0644}\u{064a}\u{0647}\u{0645} \u{0623}\u{0646} \u{064a}\u{0639}\u{0627}\u{0645}\u{0644} \u{0628}\u{0639}\u{0636}\u{0647}\u{0645} \u{0628}\u{0639}\u{0636}\u{064b}\u{0627} \u{0628}\u{0631}\u{0648}\u{062d} \u{0627}\u{0644}\u{0625}\u{062e}\u{0627}\u{0621}.\n\n\u{0627}\u{0644}\u{0645}\u{0627}\u{062f}\u{0629} 1 \u{064a}\u{0648}\u{0644}\u{062f} \u{062c}\u{0645}\u{064a}\u{0639} \u{0627}\u{0644}\u{0646}\u{0627}\u{0633} \u{0623}\u{062d}\u{0631}\u{0627}\u{0631}\u{064b}\u{0627} \u{0645}\u{062a}\u{0633}\u{0627}\u{0648}\u{064a}\u{0646} \u{0641}\u{064a} \u{0627}\u{0644}\u{0643}\u{0631}\u{0627}\u{0645}\u{0629} \n\u{0648}\u{0627}\u{0644}\u{062d}\u{0642}\u{0648}\u{0642}. \u{0648}\u{0642}\u{062f} \u{0648}\u{0647}\u{0628}\u{0648}\u{0627} \u{0639}\u{0642}\u{0644}\u{0627}\u{064b} \u{0648}\u{0636}\u{0645}\u{064a}\u{0631}\u{064b}\u{0627} \u{0648}\u{0639}\u{0644}\u{064a}\u{0647}\u{0645} \u{0623}\u{0646} \u{064a}\u{0639}\u{0627}\u{0645}\u{0644} \u{0628}\u{0639}\u{0636}\u{0647}\u{0645} \u{0628}\u{0639}\u{0636}\u{064b}\u{0627} \u{0628}\u{0631}\u{0648}\u{062d} \u{0627}\u{0644}\u{0625}\u{062e}\u{0627}\u{0621}.");
        right_to_left_option_pane.set_left_to_right(false);
        panel10.add_to(right_to_left_option_pane, BORDER_CENTER);
        panel9.add_to(panel10, "cell 1 8");
        panel9.add_to(right_to_left_show_dialog_label, "cell 2 8");
        this.set_viewport_view(Some(panel9));
        Form {
            this,
            show_title_bar_icon_check_box,
            custom_option_pane,
            show_with_custom_icon_button,
        }
    }
}

pub struct FlatOptionPaneTest {
    form: Form,
}

impl Deref for FlatOptionPaneTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatOptionPaneTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [show_title_bar_icon_check_box] => show_title_bar_icon);
        connect!(self, on_action, [show_with_custom_icon_button] => show_with_custom_icon);
    }
}

impl FlatOptionPaneTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatOptionPaneTest> {
        let t = Rc::new(FlatOptionPaneTest { form: Form::new(Component::scroll_pane(null_panel())) });
        t.connect();
        let panel = Component::panel(FlowLayout::centered());
        panel.set_background(Some(Color::GREEN));
        panel.add(Component::label("label in green panel"));

        t.custom_option_pane.set_message(vec![
            Message::from("string"),
            "multi-\nline string".into(),
            Component::check_box("check box").into(),
            Component::text_field("text field", 0).into(),
            panel.into(),
            "more text".into(),
        ]);
        t.custom_option_pane.set_options(Some(vec![Component::check_box("check me").into(), "OK".into(), "Cancel".into()]), None);
        t
    }
    fn show_title_bar_icon(&self) {
        ui_manager::put("OptionPane.showIcon", self.show_title_bar_icon_check_box.is_selected());
    }
    fn show_with_custom_icon(&self) {
        let option_pane = Component::option_pane("Hello world.", PLAIN_MESSAGE, DEFAULT_OPTION);
        let dialog = option_pane.create_option_dialog(None, "With Custom Icon");
        if let Some(rp) = window::root_pane(dialog) {
            rp.put_client_property(TITLE_BAR_SHOW_ICON, true);
        }
        if let Some(i) = image_icon("test32.png") {
            window::set_icon_images(dialog, vec![i.image.clone()]);
        }
        window::show(dialog);
    }
}

/// Link that shows a dialog with the same content as an option pane.
fn show_dialog_link_label(title_label: Component, option_pane: Component) -> Component {
    link_label("Show dialog", move |c| {
        // use option pane as parent if component orientation is different
        let window = c.window();
        let parent = if window.is_some_and(|w| w.is_left_to_right() == option_pane.is_left_to_right()) { window } else { Some(option_pane) };
        let pane = Component::option_pane(option_pane.message(), option_pane.prop_int("messageType"), option_pane.prop_int("optionType"));
        pane.set_prop("icon", option_pane.prop("icon"));
        if option_pane.wants_input() {
            pane.set_prop("optionType", OK_CANCEL_OPTION);
            pane.set_wants_input(None, Value::Null);
        }
        if let Some(parent) = parent {
            pane.set_left_to_right_tree(parent.is_left_to_right());
        }
        option_pane::show_dialog(pane, parent, &format!("{} Title", title_label.text()), |_, _| {});
    })
}
