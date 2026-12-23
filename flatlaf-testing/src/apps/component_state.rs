//! Components in all states (port of `FlatComponentStateTest`).

use super::prelude::*;
use flatlaf_extras::components::ButtonType;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub button_type_field: Component,
    pub label11: Component,
    pub label12: Component,
    pub label32: Component,
    pub label5: Component,
    pub label7: Component,
    pub label6: Component,
    pub label8: Component,
    pub label13: Component,
    pub label14: Component,
    pub label15: Component,
    pub label16: Component,
    pub label9: Component,
    pub label33: Component,
    pub label1: Component,
    pub test_state_button1: Component,
    pub test_state_button7: Component,
    pub test_state_button4: Component,
    pub test_state_button10: Component,
    pub test_state_toggle_button1: Component,
    pub test_state_toggle_button5: Component,
    pub test_state_toggle_button9: Component,
    pub test_state_toggle_button12: Component,
    pub test_state_button15: Component,
    pub test_state_button19: Component,
    pub bg_default_radio_button: Component,
    pub bg_set_radio_button: Component,
    pub bg_style_radio_button: Component,
    pub bg_set_and_style_radio_button: Component,
    pub label2: Component,
    pub test_state_button2: Component,
    pub test_state_button8: Component,
    pub test_state_button5: Component,
    pub test_state_button11: Component,
    pub test_state_toggle_button2: Component,
    pub test_state_toggle_button6: Component,
    pub test_state_toggle_button10: Component,
    pub test_state_toggle_button13: Component,
    pub test_state_button16: Component,
    pub test_state_button20: Component,
    pub label3: Component,
    pub test_state_button3: Component,
    pub test_state_button9: Component,
    pub test_state_button6: Component,
    pub test_state_button12: Component,
    pub test_state_toggle_button3: Component,
    pub test_state_toggle_button7: Component,
    pub test_state_toggle_button11: Component,
    pub test_state_toggle_button14: Component,
    pub test_state_button17: Component,
    pub test_state_button21: Component,
    pub label4: Component,
    pub test_state_button13: Component,
    pub test_state_button14: Component,
    pub test_state_toggle_button4: Component,
    pub test_state_toggle_button8: Component,
    pub test_state_button18: Component,
    pub label10: Component,
    pub button1: Component,
    pub test_default_button1: Component,
    pub toggle_button1: Component,
    pub toggle_button2: Component,
    pub button2: Component,
    pub separator1: Component,
    pub label22: Component,
    pub label27: Component,
    pub label23: Component,
    pub label28: Component,
    pub label24: Component,
    pub label29: Component,
    pub label25: Component,
    pub label30: Component,
    pub label26: Component,
    pub label31: Component,
    pub label17: Component,
    pub test_state_check_box1: Component,
    pub test_state_check_box8: Component,
    pub test_state_check_box5: Component,
    pub test_state_check_box12: Component,
    pub test_state_radio_button1: Component,
    pub test_state_radio_button8: Component,
    pub test_state_radio_button5: Component,
    pub test_state_radio_button9: Component,
    pub label18: Component,
    pub test_state_check_box2: Component,
    pub test_state_check_box9: Component,
    pub test_state_check_box6: Component,
    pub test_state_check_box13: Component,
    pub test_state_radio_button2: Component,
    pub test_state_radio_button10: Component,
    pub test_state_radio_button6: Component,
    pub test_state_radio_button11: Component,
    pub label19: Component,
    pub test_state_check_box3: Component,
    pub test_state_check_box10: Component,
    pub test_state_check_box7: Component,
    pub test_state_check_box14: Component,
    pub test_state_radio_button3: Component,
    pub test_state_radio_button12: Component,
    pub test_state_radio_button7: Component,
    pub test_state_radio_button13: Component,
    pub label20: Component,
    pub test_state_check_box4: Component,
    pub test_state_check_box11: Component,
    pub test_state_radio_button4: Component,
    pub test_state_radio_button14: Component,
    pub label21: Component,
    pub check_box1: Component,
    pub check_box2: Component,
    pub radio_button1: Component,
    pub radio_button2: Component,
    pub separator2: Component,
    pub label35: Component,
    pub text_field1: Component,
    pub text_field2: Component,
    pub label38: Component,
    pub combo_box1: Component,
    pub combo_box2: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let button_type_panel = Component::panel(FlowLayout::centered());
        let button_type_label = Component::label("");
        let button_type_field = enum_selector();
        let label11 = Component::label("");
        let label12 = Component::label("");
        let label32 = Component::label("");
        let label5 = Component::label("");
        let label7 = Component::label("");
        let label6 = Component::label("");
        let label8 = Component::label("");
        let label13 = Component::label("");
        let label14 = Component::label("");
        let label15 = Component::label("");
        let label16 = Component::label("");
        let label9 = Component::label("");
        let label33 = Component::label("");
        let label1 = Component::label("");
        let test_state_button1 = test_state(Component::button(""));
        let test_state_button7 = test_state(Component::button(""));
        let test_state_button4 = test_state(Component::button(""));
        let test_state_button10 = test_state(Component::button(""));
        let test_state_toggle_button1 = test_state(Component::toggle_button(""));
        let test_state_toggle_button5 = test_state(Component::toggle_button(""));
        let test_state_toggle_button9 = test_state(Component::toggle_button(""));
        let test_state_toggle_button12 = test_state(Component::toggle_button(""));
        let test_state_button15 = test_state(Component::button(""));
        let test_state_button19 = test_state(Component::button(""));
        let bg_panel = Component::panel(FlowLayout::centered());
        let bg_label = Component::label("");
        let bg_default_radio_button = Component::radio_button("");
        let bg_set_radio_button = Component::radio_button("");
        let bg_style_radio_button = Component::radio_button("");
        let bg_set_and_style_radio_button = Component::radio_button("");
        let label2 = Component::label("");
        let test_state_button2 = test_state(Component::button(""));
        let test_state_button8 = test_state(Component::button(""));
        let test_state_button5 = test_state(Component::button(""));
        let test_state_button11 = test_state(Component::button(""));
        let test_state_toggle_button2 = test_state(Component::toggle_button(""));
        let test_state_toggle_button6 = test_state(Component::toggle_button(""));
        let test_state_toggle_button10 = test_state(Component::toggle_button(""));
        let test_state_toggle_button13 = test_state(Component::toggle_button(""));
        let test_state_button16 = test_state(Component::button(""));
        let test_state_button20 = test_state(Component::button(""));
        let label3 = Component::label("");
        let test_state_button3 = test_state(Component::button(""));
        let test_state_button9 = test_state(Component::button(""));
        let test_state_button6 = test_state(Component::button(""));
        let test_state_button12 = test_state(Component::button(""));
        let test_state_toggle_button3 = test_state(Component::toggle_button(""));
        let test_state_toggle_button7 = test_state(Component::toggle_button(""));
        let test_state_toggle_button11 = test_state(Component::toggle_button(""));
        let test_state_toggle_button14 = test_state(Component::toggle_button(""));
        let test_state_button17 = test_state(Component::button(""));
        let test_state_button21 = test_state(Component::button(""));
        let label4 = Component::label("");
        let test_state_button13 = test_state(Component::button(""));
        let test_state_button14 = test_state(Component::button(""));
        let test_state_toggle_button4 = test_state(Component::toggle_button(""));
        let test_state_toggle_button8 = test_state(Component::toggle_button(""));
        let test_state_button18 = test_state(Component::button(""));
        let label10 = Component::label("");
        let button1 = Component::button("");
        let test_default_button1 = default_button();
        let toggle_button1 = Component::toggle_button("");
        let toggle_button2 = Component::toggle_button("");
        let button2 = Component::button("");
        let separator1 = Component::separator(HORIZONTAL);
        let label22 = Component::label("");
        let label27 = Component::label("");
        let label23 = Component::label("");
        let label28 = Component::label("");
        let label24 = Component::label("");
        let label29 = Component::label("");
        let label25 = Component::label("");
        let label30 = Component::label("");
        let label26 = Component::label("");
        let label31 = Component::label("");
        let label17 = Component::label("");
        let test_state_check_box1 = test_state(Component::check_box(""));
        let test_state_check_box8 = test_state(Component::check_box(""));
        let test_state_check_box5 = test_state(Component::check_box(""));
        let test_state_check_box12 = test_state(Component::check_box(""));
        let test_state_radio_button1 = test_state(Component::radio_button(""));
        let test_state_radio_button8 = test_state(Component::radio_button(""));
        let test_state_radio_button5 = test_state(Component::radio_button(""));
        let test_state_radio_button9 = test_state(Component::radio_button(""));
        let label18 = Component::label("");
        let test_state_check_box2 = test_state(Component::check_box(""));
        let test_state_check_box9 = test_state(Component::check_box(""));
        let test_state_check_box6 = test_state(Component::check_box(""));
        let test_state_check_box13 = test_state(Component::check_box(""));
        let test_state_radio_button2 = test_state(Component::radio_button(""));
        let test_state_radio_button10 = test_state(Component::radio_button(""));
        let test_state_radio_button6 = test_state(Component::radio_button(""));
        let test_state_radio_button11 = test_state(Component::radio_button(""));
        let label19 = Component::label("");
        let test_state_check_box3 = test_state(Component::check_box(""));
        let test_state_check_box10 = test_state(Component::check_box(""));
        let test_state_check_box7 = test_state(Component::check_box(""));
        let test_state_check_box14 = test_state(Component::check_box(""));
        let test_state_radio_button3 = test_state(Component::radio_button(""));
        let test_state_radio_button12 = test_state(Component::radio_button(""));
        let test_state_radio_button7 = test_state(Component::radio_button(""));
        let test_state_radio_button13 = test_state(Component::radio_button(""));
        let label20 = Component::label("");
        let test_state_check_box4 = test_state(Component::check_box(""));
        let test_state_check_box11 = test_state(Component::check_box(""));
        let test_state_radio_button4 = test_state(Component::radio_button(""));
        let test_state_radio_button14 = test_state(Component::radio_button(""));
        let label21 = Component::label("");
        let check_box1 = Component::check_box("");
        let check_box2 = Component::check_box("");
        let radio_button1 = Component::radio_button("");
        let radio_button2 = Component::radio_button("");
        let separator2 = Component::separator(HORIZONTAL);
        let label35 = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let text_field2 = Component::text_field("", 0);
        let label38 = Component::label("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let combo_box2 = Component::combo_box([] as [&str; 0]);
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[fill][fill][fill]para[fill][fill]para[fill][fill]para[fill][fill]para[fill][fill]para[fill]",
            "[][][][][][]para[][][][][][][][]para[][][][]",
        )));
        button_type_panel.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][fill]",
            "[]",
        )));
        button_type_label.set_text("Button type:");
        button_type_panel.add_to(button_type_label, "cell 0 0");
        button_type_panel.add_to(button_type_field, "cell 1 0");
        this.add_to(button_type_panel, "north");
        label11.set_text("JButton");
        label11.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label11, "cell 1 0 2 1");
        label12.set_text("JToggleButton");
        label12.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label12, "cell 5 0 3 1");
        label32.set_text("Help Button");
        label32.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label32, "cell 9 0 2 1");
        label5.set_text("regular");
        this.add_to(label5, "cell 1 1");
        label7.set_text("default");
        this.add_to(label7, "cell 2 1");
        label6.set_text("focused");
        this.add_to(label6, "cell 3 1");
        label8.set_text("default");
        this.add_to(label8, "cell 4 1");
        label13.set_text("unsel.");
        this.add_to(label13, "cell 5 1");
        label14.set_text("selected");
        this.add_to(label14, "cell 6 1");
        label15.set_text("focused");
        this.add_to(label15, "cell 7 1");
        label16.set_text("selected");
        this.add_to(label16, "cell 8 1");
        label9.set_text("regular");
        this.add_to(label9, "cell 9 1");
        label33.set_text("focused");
        this.add_to(label33, "cell 10 1");
        label1.set_text("none");
        this.add_to(label1, "cell 0 2");
        test_state_button1.set_text("text");
        test_state_button1.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button1, "cell 1 2");
        test_state_button7.set_text("text");
        test_state_button7.set_shown_as_default(true);
        test_state_button7.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button7, "cell 2 2");
        test_state_button4.set_text("text");
        test_state_button4.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_button4.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button4, "cell 3 2");
        test_state_button10.set_text("text");
        test_state_button10.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_button10.set_shown_as_default(true);
        test_state_button10.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button10, "cell 4 2");
        test_state_toggle_button1.set_text("text");
        this.add_to(test_state_toggle_button1, "cell 5 2");
        test_state_toggle_button5.set_text("text");
        test_state_toggle_button5.set_selected(true);
        this.add_to(test_state_toggle_button5, "cell 6 2");
        test_state_toggle_button9.set_text("text");
        test_state_toggle_button9.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        this.add_to(test_state_toggle_button9, "cell 7 2");
        test_state_toggle_button12.set_text("text");
        test_state_toggle_button12.set_selected(true);
        test_state_toggle_button12.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        this.add_to(test_state_toggle_button12, "cell 8 2");
        test_state_button15.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button15.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button15, "cell 9 2");
        test_state_button19.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_button19.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button19.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button19, "cell 10 2");
        bg_panel.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill]",
            "[][]0[]0[]0[]",
        )));
        bg_label.set_text("Button background:");
        bg_panel.add_to(bg_label, "cell 0 0");
        bg_default_radio_button.set_text("UI default");
        bg_default_radio_button.set_selected(true);
        bg_panel.add_to(bg_default_radio_button, "cell 0 1");
        bg_set_radio_button.set_text("setBackground(green)");
        bg_panel.add_to(bg_set_radio_button, "cell 0 2");
        bg_style_radio_button.set_text("style background: #red");
        bg_panel.add_to(bg_style_radio_button, "cell 0 3");
        bg_set_and_style_radio_button.set_text("Both");
        bg_panel.add_to(bg_set_and_style_radio_button, "cell 0 4");
        this.add_to(bg_panel, "cell 11 1 1 6,aligny top,growy 0");
        label2.set_text("hover");
        this.add_to(label2, "cell 0 3");
        test_state_button2.set_text("text");
        test_state_button2.set_rollover(true);
        test_state_button2.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button2, "cell 1 3");
        test_state_button8.set_text("text");
        test_state_button8.set_rollover(true);
        test_state_button8.set_shown_as_default(true);
        test_state_button8.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button8, "cell 2 3");
        test_state_button5.set_text("text");
        test_state_button5.set_rollover(true);
        test_state_button5.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_button5.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button5, "cell 3 3");
        test_state_button11.set_text("text");
        test_state_button11.set_rollover(true);
        test_state_button11.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_button11.set_shown_as_default(true);
        test_state_button11.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button11, "cell 4 3");
        test_state_toggle_button2.set_text("text");
        test_state_toggle_button2.set_rollover(true);
        this.add_to(test_state_toggle_button2, "cell 5 3");
        test_state_toggle_button6.set_text("text");
        test_state_toggle_button6.set_rollover(true);
        test_state_toggle_button6.set_selected(true);
        this.add_to(test_state_toggle_button6, "cell 6 3");
        test_state_toggle_button10.set_text("text");
        test_state_toggle_button10.set_rollover(true);
        test_state_toggle_button10.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        this.add_to(test_state_toggle_button10, "cell 7 3");
        test_state_toggle_button13.set_text("text");
        test_state_toggle_button13.set_rollover(true);
        test_state_toggle_button13.set_selected(true);
        test_state_toggle_button13.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        this.add_to(test_state_toggle_button13, "cell 8 3");
        test_state_button16.set_rollover(true);
        test_state_button16.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button16.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button16, "cell 9 3");
        test_state_button20.set_rollover(true);
        test_state_button20.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_button20.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button20.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button20, "cell 10 3");
        label3.set_text("pressed");
        this.add_to(label3, "cell 0 4");
        test_state_button3.set_text("text");
        test_state_button3.set_pressed(true);
        test_state_button3.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button3, "cell 1 4");
        test_state_button9.set_text("text");
        test_state_button9.set_pressed(true);
        test_state_button9.set_shown_as_default(true);
        test_state_button9.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button9, "cell 2 4");
        test_state_button6.set_text("text");
        test_state_button6.set_pressed(true);
        test_state_button6.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_button6.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button6, "cell 3 4");
        test_state_button12.set_text("text");
        test_state_button12.set_pressed(true);
        test_state_button12.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_button12.set_shown_as_default(true);
        test_state_button12.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button12, "cell 4 4");
        test_state_toggle_button3.set_text("text");
        test_state_toggle_button3.set_pressed(true);
        this.add_to(test_state_toggle_button3, "cell 5 4");
        test_state_toggle_button7.set_text("text");
        test_state_toggle_button7.set_pressed(true);
        test_state_toggle_button7.set_selected(true);
        this.add_to(test_state_toggle_button7, "cell 6 4");
        test_state_toggle_button11.set_text("text");
        test_state_toggle_button11.set_pressed(true);
        test_state_toggle_button11.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        this.add_to(test_state_toggle_button11, "cell 7 4");
        test_state_toggle_button14.set_text("text");
        test_state_toggle_button14.set_pressed(true);
        test_state_toggle_button14.set_selected(true);
        test_state_toggle_button14.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        this.add_to(test_state_toggle_button14, "cell 8 4");
        test_state_button17.set_pressed(true);
        test_state_button17.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button17.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button17, "cell 9 4");
        test_state_button21.set_pressed(true);
        test_state_button21.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_button21.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button21.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button21, "cell 10 4");
        label4.set_text("disabled");
        this.add_to(label4, "cell 0 5");
        test_state_button13.set_text("text");
        test_state_button13.set_enabled(false);
        test_state_button13.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button13, "cell 1 5");
        test_state_button14.set_text("text");
        test_state_button14.set_enabled(false);
        test_state_button14.set_shown_as_default(true);
        test_state_button14.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button14, "cell 2 5");
        test_state_toggle_button4.set_text("text");
        test_state_toggle_button4.set_enabled(false);
        this.add_to(test_state_toggle_button4, "cell 5 5");
        test_state_toggle_button8.set_text("text");
        test_state_toggle_button8.set_enabled(false);
        test_state_toggle_button8.set_selected(true);
        this.add_to(test_state_toggle_button8, "cell 6 5");
        test_state_button18.set_enabled(false);
        test_state_button18.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button18.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button18, "cell 9 5");
        label10.set_text("raw");
        this.add_to(label10, "cell 0 6");
        button1.set_text("text");
        button1.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(button1, "cell 1 6");
        test_default_button1.set_text("text");
        test_default_button1.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_default_button1, "cell 2 6");
        toggle_button1.set_text("text");
        this.add_to(toggle_button1, "cell 5 6");
        toggle_button2.set_text("text");
        toggle_button2.set_selected(true);
        this.add_to(toggle_button2, "cell 6 6");
        button2.put_client_property(MINIMUM_WIDTH, 0);
        button2.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(button2, "cell 9 6");
        this.add_to(separator1, "cell 0 7 11 1");
        label22.set_text("JCheckBox");
        label22.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label22, "cell 1 8 2 1");
        label27.set_text("JRadioButton");
        label27.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label27, "cell 5 8 2 1");
        label23.set_text("unsel.");
        this.add_to(label23, "cell 1 9");
        label28.set_text("selected");
        this.add_to(label28, "cell 2 9");
        label24.set_text("focused");
        this.add_to(label24, "cell 3 9");
        label29.set_text("selected");
        this.add_to(label29, "cell 4 9");
        label25.set_text("unsel.");
        this.add_to(label25, "cell 5 9");
        label30.set_text("selected");
        this.add_to(label30, "cell 6 9");
        label26.set_text("focused");
        this.add_to(label26, "cell 7 9");
        label31.set_text("selected");
        this.add_to(label31, "cell 8 9");
        label17.set_text("none");
        this.add_to(label17, "cell 0 10");
        test_state_check_box1.set_text("text");
        this.add_to(test_state_check_box1, "cell 1 10");
        test_state_check_box8.set_text("text");
        test_state_check_box8.set_selected(true);
        this.add_to(test_state_check_box8, "cell 2 10");
        test_state_check_box5.set_text("text");
        test_state_check_box5.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        this.add_to(test_state_check_box5, "cell 3 10");
        test_state_check_box12.set_text("text");
        test_state_check_box12.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_check_box12.set_selected(true);
        this.add_to(test_state_check_box12, "cell 4 10");
        test_state_radio_button1.set_text("text");
        this.add_to(test_state_radio_button1, "cell 5 10");
        test_state_radio_button8.set_text("text");
        test_state_radio_button8.set_selected(true);
        this.add_to(test_state_radio_button8, "cell 6 10");
        test_state_radio_button5.set_text("text");
        test_state_radio_button5.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        this.add_to(test_state_radio_button5, "cell 7 10");
        test_state_radio_button9.set_text("text");
        test_state_radio_button9.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_radio_button9.set_selected(true);
        this.add_to(test_state_radio_button9, "cell 8 10");
        label18.set_text("hover");
        this.add_to(label18, "cell 0 11");
        test_state_check_box2.set_text("text");
        test_state_check_box2.set_rollover(true);
        this.add_to(test_state_check_box2, "cell 1 11");
        test_state_check_box9.set_text("text");
        test_state_check_box9.set_rollover(true);
        test_state_check_box9.set_selected(true);
        this.add_to(test_state_check_box9, "cell 2 11");
        test_state_check_box6.set_text("text");
        test_state_check_box6.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_check_box6.set_rollover(true);
        this.add_to(test_state_check_box6, "cell 3 11");
        test_state_check_box13.set_text("text");
        test_state_check_box13.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_check_box13.set_rollover(true);
        test_state_check_box13.set_selected(true);
        this.add_to(test_state_check_box13, "cell 4 11");
        test_state_radio_button2.set_text("text");
        test_state_radio_button2.set_rollover(true);
        this.add_to(test_state_radio_button2, "cell 5 11");
        test_state_radio_button10.set_text("text");
        test_state_radio_button10.set_rollover(true);
        test_state_radio_button10.set_selected(true);
        this.add_to(test_state_radio_button10, "cell 6 11");
        test_state_radio_button6.set_text("text");
        test_state_radio_button6.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_radio_button6.set_rollover(true);
        this.add_to(test_state_radio_button6, "cell 7 11");
        test_state_radio_button11.set_text("text");
        test_state_radio_button11.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_radio_button11.set_rollover(true);
        test_state_radio_button11.set_selected(true);
        this.add_to(test_state_radio_button11, "cell 8 11");
        label19.set_text("pressed");
        this.add_to(label19, "cell 0 12");
        test_state_check_box3.set_text("text");
        test_state_check_box3.set_pressed(true);
        this.add_to(test_state_check_box3, "cell 1 12");
        test_state_check_box10.set_text("text");
        test_state_check_box10.set_pressed(true);
        test_state_check_box10.set_selected(true);
        this.add_to(test_state_check_box10, "cell 2 12");
        test_state_check_box7.set_text("text");
        test_state_check_box7.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_check_box7.set_pressed(true);
        this.add_to(test_state_check_box7, "cell 3 12");
        test_state_check_box14.set_text("text");
        test_state_check_box14.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_check_box14.set_pressed(true);
        test_state_check_box14.set_selected(true);
        this.add_to(test_state_check_box14, "cell 4 12");
        test_state_radio_button3.set_text("text");
        test_state_radio_button3.set_pressed(true);
        this.add_to(test_state_radio_button3, "cell 5 12");
        test_state_radio_button12.set_text("text");
        test_state_radio_button12.set_pressed(true);
        test_state_radio_button12.set_selected(true);
        this.add_to(test_state_radio_button12, "cell 6 12");
        test_state_radio_button7.set_text("text");
        test_state_radio_button7.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_radio_button7.set_pressed(true);
        this.add_to(test_state_radio_button7, "cell 7 12");
        test_state_radio_button13.set_text("text");
        test_state_radio_button13.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        test_state_radio_button13.set_pressed(true);
        test_state_radio_button13.set_selected(true);
        this.add_to(test_state_radio_button13, "cell 8 12");
        label20.set_text("disabled");
        this.add_to(label20, "cell 0 13");
        test_state_check_box4.set_text("text");
        test_state_check_box4.set_enabled(false);
        this.add_to(test_state_check_box4, "cell 1 13");
        test_state_check_box11.set_text("text");
        test_state_check_box11.set_enabled(false);
        test_state_check_box11.set_selected(true);
        this.add_to(test_state_check_box11, "cell 2 13");
        test_state_radio_button4.set_text("text");
        test_state_radio_button4.set_enabled(false);
        this.add_to(test_state_radio_button4, "cell 5 13");
        test_state_radio_button14.set_text("text");
        test_state_radio_button14.set_enabled(false);
        test_state_radio_button14.set_selected(true);
        this.add_to(test_state_radio_button14, "cell 6 13");
        label21.set_text("raw");
        this.add_to(label21, "cell 0 14");
        check_box1.set_text("text");
        this.add_to(check_box1, "cell 1 14");
        check_box2.set_text("text");
        check_box2.set_selected(true);
        this.add_to(check_box2, "cell 2 14");
        radio_button1.set_text("text");
        this.add_to(radio_button1, "cell 5 14");
        radio_button2.set_text("text");
        radio_button2.set_selected(true);
        this.add_to(radio_button2, "cell 6 14");
        this.add_to(separator2, "cell 0 15 11 1");
        label35.set_text("JTextField");
        this.add_to(label35, "cell 0 16");
        this.add_to(text_field1, "cell 1 16 2 1");
        this.add_to(text_field2, "cell 3 16 2 1");
        label38.set_text("JComboBox");
        this.add_to(label38, "cell 0 17");
        this.add_to(combo_box1, "cell 1 17 2 1");
        this.add_to(combo_box2, "cell 3 17 2 1");
        let button_group1 = ButtonGroup::new();
        button_group1.add(bg_default_radio_button);
        button_group1.add(bg_set_radio_button);
        button_group1.add(bg_style_radio_button);
        button_group1.add(bg_set_and_style_radio_button);
        Form {
            this,
            button_type_field,
            label11,
            label12,
            label32,
            label5,
            label7,
            label6,
            label8,
            label13,
            label14,
            label15,
            label16,
            label9,
            label33,
            label1,
            test_state_button1,
            test_state_button7,
            test_state_button4,
            test_state_button10,
            test_state_toggle_button1,
            test_state_toggle_button5,
            test_state_toggle_button9,
            test_state_toggle_button12,
            test_state_button15,
            test_state_button19,
            bg_default_radio_button,
            bg_set_radio_button,
            bg_style_radio_button,
            bg_set_and_style_radio_button,
            label2,
            test_state_button2,
            test_state_button8,
            test_state_button5,
            test_state_button11,
            test_state_toggle_button2,
            test_state_toggle_button6,
            test_state_toggle_button10,
            test_state_toggle_button13,
            test_state_button16,
            test_state_button20,
            label3,
            test_state_button3,
            test_state_button9,
            test_state_button6,
            test_state_button12,
            test_state_toggle_button3,
            test_state_toggle_button7,
            test_state_toggle_button11,
            test_state_toggle_button14,
            test_state_button17,
            test_state_button21,
            label4,
            test_state_button13,
            test_state_button14,
            test_state_toggle_button4,
            test_state_toggle_button8,
            test_state_button18,
            label10,
            button1,
            test_default_button1,
            toggle_button1,
            toggle_button2,
            button2,
            separator1,
            label22,
            label27,
            label23,
            label28,
            label24,
            label29,
            label25,
            label30,
            label26,
            label31,
            label17,
            test_state_check_box1,
            test_state_check_box8,
            test_state_check_box5,
            test_state_check_box12,
            test_state_radio_button1,
            test_state_radio_button8,
            test_state_radio_button5,
            test_state_radio_button9,
            label18,
            test_state_check_box2,
            test_state_check_box9,
            test_state_check_box6,
            test_state_check_box13,
            test_state_radio_button2,
            test_state_radio_button10,
            test_state_radio_button6,
            test_state_radio_button11,
            label19,
            test_state_check_box3,
            test_state_check_box10,
            test_state_check_box7,
            test_state_check_box14,
            test_state_radio_button3,
            test_state_radio_button12,
            test_state_radio_button7,
            test_state_radio_button13,
            label20,
            test_state_check_box4,
            test_state_check_box11,
            test_state_radio_button4,
            test_state_radio_button14,
            label21,
            check_box1,
            check_box2,
            radio_button1,
            radio_button2,
            separator2,
            label35,
            text_field1,
            text_field2,
            label38,
            combo_box1,
            combo_box2,
        }
    }
}

pub struct FlatComponentStateTest {
    form: Form,
}

impl Deref for FlatComponentStateTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatComponentStateTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [button_type_field] => button_type_changed);
        connect!(self, on_action, [bg_default_radio_button, bg_set_radio_button, bg_style_radio_button, bg_set_and_style_radio_button] => bg_changed);
    }
}

impl FlatComponentStateTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatComponentStateTest> {
        let t = Rc::new(FlatComponentStateTest { form: Form::new(test_panel()) });
        t.connect();
        t.this.children().into_iter().filter(|c| c.client_property_bool(TEST_STATE, false)).for_each(keep_state);
        for c in [t.text_field1, t.combo_box1] {
            c.put_client_property(COMPONENT_FOCUS_OWNER, never_focused());
        }
        for c in [t.text_field2, t.combo_box2] {
            c.put_client_property(COMPONENT_FOCUS_OWNER, always_focused());
        }
        init_enum_selector(t.button_type_field, &ButtonType::VALUES.iter().map(|v| v.as_str()).collect::<Vec<_>>(), true);
        t
    }
    fn buttons(&self) -> impl Iterator<Item = Component> {
        self.this.children().into_iter().filter(|c| matches!(c.kind(), Kind::Button | Kind::ToggleButton))
    }
    fn button_type_changed(&self) {
        let value = selected_enum_button(self.button_type_field);
        for c in self.buttons().filter(|c| !c.text().is_empty()) {
            c.put_client_property(BUTTON_TYPE, value.as_deref().map_or(Value::Null, Value::str));
        }
    }
    fn bg_changed(&self) {
        let set_and_style = self.bg_set_and_style_radio_button.is_selected();
        for c in self.buttons() {
            c.put_client_property(STYLE, Value::Null);
            c.set_background_ex(ui_manager::get_color("Button.background"), true);
            if self.bg_set_radio_button.is_selected() || set_and_style {
                c.set_background(Some(Color::rgb(0xcc, 0xff, 0xcc)));
            }
            if self.bg_style_radio_button.is_selected() || set_and_style {
                c.put_client_property(STYLE, "background: #fcc");
            }
        }
    }
}

const TEST_STATE: &str = "FlatComponentStateTest.state";

/// Button that has a fixed state and does not react to the mouse.
fn test_state(c: Component) -> Component {
    c.put_client_property(TEST_STATE, true);
    c.put_client_property(COMPONENT_FOCUS_OWNER, never_focused());
    c
}

fn never_focused() -> Value {
    let never: Rc<dyn Fn(Component) -> bool> = Rc::new(|_| false);
    Value::Object(Rc::new(never))
}

/// Restores the current state of a button if it is changed.
fn keep_state(c: Component) {
    let (rollover, pressed, selected) = (c.is_rollover(), c.is_pressed(), c.is_selected());
    c.add_property_listener(Rc::new(move |c, name, _, _| match name {
        "rollover" => c.set_rollover(rollover),
        "pressed" => c.set_pressed(pressed),
        "selected" => c.set_selected(selected),
        _ => {}
    }));
}

fn default_button() -> Component {
    let c = Component::button("");
    c.set_shown_as_default(true);
    c
}
