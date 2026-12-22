use flatlaf::laf;
use flatlaf::ui::component::Cursor;
use flatlaf::util::system_info;

use crate::prelude::*;
use crate::scrollable_panel::ScrollablePanel;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub plain_show_dialog_label: Component,
    pub show_title_bar_icon_check_box: Component,
    pub error_show_dialog_label: Component,
    pub information_show_dialog_label: Component,
    pub custom_option_pane: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let panel9 = ScrollablePanel::new();
        let plain_label = Component::label("");
        let panel1 = Component::panel(FlowLayout::centered());
        let plain_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let plain_show_dialog_label = Component::label("");
        let show_title_bar_icon_check_box = Component::check_box("");
        let error_label = Component::label("");
        let panel2 = Component::panel(FlowLayout::centered());
        let error_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let error_show_dialog_label = Component::label("");
        let information_label = Component::label("");
        let panel3 = Component::panel(FlowLayout::centered());
        let information_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let information_show_dialog_label = Component::label("");
        let question_label = Component::label("");
        let panel4 = Component::panel(FlowLayout::centered());
        let question_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let question_show_dialog_label = Component::label("");
        let warning_label = Component::label("");
        let panel5 = Component::panel(FlowLayout::centered());
        let warning_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let warning_show_dialog_label = Component::label("");
        let input_label = Component::label("");
        let panel7 = Component::panel(FlowLayout::centered());
        let input_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let input_show_dialog_label = Component::label("");
        let input_icon_label = Component::label("");
        let panel8 = Component::panel(FlowLayout::centered());
        let input_icon_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let input_icon_show_dialog_label = Component::label("");
        let custom_label = Component::label("");
        let panel6 = Component::panel(FlowLayout::centered());
        let custom_option_pane = Component::option_pane("", PLAIN_MESSAGE, DEFAULT_OPTION);
        let custom_show_dialog_label = Component::label("");
        this.set_layout(Some(BorderLayout::new(0, 0)));
        scroll_pane1.set_border(empty_border());
        panel9.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[][][fill]",
            "[top][top][top][top][top][top][top][top]",
        )));
        plain_label.set_text("Plain");
        panel9.add_to(plain_label, "cell 0 0");
        panel1.set_border(gray_line_border());
        panel1.set_layout(Some(BorderLayout::new(0, 0)));
        plain_option_pane.set_message("Hello world.");
        panel1.add_to(plain_option_pane, BORDER_CENTER);
        panel9.add_to(panel1, "cell 1 0");
        show_dialog_link(plain_show_dialog_label, plain_label, plain_option_pane, None);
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
        show_dialog_link(error_show_dialog_label, error_label, error_option_pane, None);
        panel9.add_to(error_show_dialog_label, "cell 1 1");
        information_label.set_text("Information");
        panel9.add_to(information_label, "cell 0 2");
        panel3.set_border(gray_line_border());
        panel3.set_layout(Some(BorderLayout::new(0, 0)));
        information_option_pane.set_prop("messageType", INFORMATION_MESSAGE);
        information_option_pane.set_prop("optionType", YES_NO_OPTION);
        information_option_pane.set_message("Text with\nmultiple lines\n(use \\n to separate lines)");
        panel3.add_to(information_option_pane, BORDER_CENTER);
        panel9.add_to(panel3, "cell 1 2");
        show_dialog_link(information_show_dialog_label, information_label, information_option_pane, None);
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
        show_dialog_link(question_show_dialog_label, question_label, question_option_pane, None);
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
        show_dialog_link(warning_show_dialog_label, warning_label, warning_option_pane, None);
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
        show_dialog_link(input_show_dialog_label, input_label, input_option_pane, None);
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
        show_dialog_link(input_icon_show_dialog_label, input_icon_label, input_icon_option_pane, None);
        panel9.add_to(input_icon_show_dialog_label, "cell 1 6");
        custom_label.set_text("Custom");
        panel9.add_to(custom_label, "cell 0 7");
        panel6.set_border(gray_line_border());
        panel6.set_layout(Some(BorderLayout::new(0, 0)));
        custom_option_pane.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        panel6.add_to(custom_option_pane, BORDER_CENTER);
        panel9.add_to(panel6, "cell 1 7");
        show_dialog_link(custom_show_dialog_label, custom_label, custom_option_pane, Some(init_custom));
        panel9.add_to(custom_show_dialog_label, "cell 1 7");
        scroll_pane1.set_viewport_view(Some(panel9));
        this.add_to(scroll_pane1, BORDER_CENTER);
        Form {
            this,
            plain_show_dialog_label,
            show_title_bar_icon_check_box,
            error_show_dialog_label,
            information_show_dialog_label,
            custom_option_pane,
        }
    }
}

pub struct OptionPanePanel {
    form: Form,
}

impl Deref for OptionPanePanel {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl OptionPanePanel {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [show_title_bar_icon_check_box] => show_title_bar_icon);
    }
}

impl OptionPanePanel {
    pub fn new() -> Rc<OptionPanePanel> {
        let t = Rc::new(OptionPanePanel { form: Form::new(Component::panel(FlowLayout::centered())) });
        t.connect();
        init_custom(t.custom_option_pane);
        if system_info::is_windows() {
            t.update_show_title_bar_icon();
            let weak = Rc::downgrade(&t);
            on_ui_manager_change(t.this, move |name| {
                if name == "TitlePane.showIcon" || name == "TitlePane.useWindowDecorations" {
                    if let Some(t) = weak.upgrade() {
                        t.update_show_title_bar_icon();
                    }
                }
            });
        } else {
            t.show_title_bar_icon_check_box.set_enabled(false);
        }
        t
    }
    fn update_show_title_bar_icon(&self) {
        self.show_title_bar_icon_check_box.set_enabled(ui_manager::get_bool("TitlePane.showIcon") && laf::is_use_native_window_decorations());
    }
    fn show_title_bar_icon(&self) {
        ui_manager::put("OptionPane.showIcon", self.show_title_bar_icon_check_box.is_selected());
    }
}

/// Sets several components as message and options.
fn init_custom(p: Component) {
    let text_field = Component::text_field("text field", 0);
    p.set_message(Message::List(vec![
        "string".into(),
        "multi-\nline string".into(),
        Component::check_box("check box").into(),
        text_field.into(),
        "more text".into(),
    ]));
    p.set_options(Some(vec![Component::check_box("check me").into(), "OK".into(), "Cancel".into()]), None);
}

/// Lets a label show a dialog with the contents of an option pane.
/// `init` creates the contents of the option pane in the dialog if they contain components.
fn show_dialog_link(label: Component, title_label: Component, pane: Component, init: Option<fn(Component)>) {
    label.set_text("<html><a href=\"#\">Show dialog</a></html>");
    label.set_cursor(Cursor::Hand);
    on_click(label, move |_| {
        let p = Component::option_pane("", pane.prop_int("messageType"), pane.prop_int("optionType"));
        match init {
            Some(f) => f(p),
            None => p.set_message(pane.message()),
        }
        p.set_icon(pane.icon());
        if pane.wants_input() {
            p.set_wants_input(None, Value::Null);
        }
        option_pane::show_dialog(p, label.window(), &format!("{} Title", title_label.text()), |_, _| {});
    });
}
