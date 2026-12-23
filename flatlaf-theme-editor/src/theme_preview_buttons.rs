//! Previews buttons (port of `FlatThemePreviewButtons`).

use crate::prefs;
use crate::prelude::*;
use crate::test_states::*;

const KEY_BUTTON_TYPE: &str = "preview.buttonType";

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub none_button: Component,
    pub square_button: Component,
    pub round_rect_button: Component,
    pub tab_button: Component,
    pub tool_bar_button_button: Component,
    pub borderless_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel1 = Component::panel(BorderLayout::new(0, 0));
        let button_type_label = Component::label("");
        let button_type_tool_bar1 = Component::tool_bar(HORIZONTAL);
        let none_button = Component::toggle_button("");
        let square_button = Component::toggle_button("");
        let round_rect_button = Component::toggle_button("");
        let tab_button = Component::toggle_button("");
        let button_type_tool_bar2 = Component::tool_bar(HORIZONTAL);
        let tool_bar_button_button = Component::toggle_button("");
        let borderless_button = Component::toggle_button("");
        let label11 = Component::label("");
        let label27 = Component::label("");
        let label28 = Component::label("");
        let label5 = Component::label("");
        let label7 = Component::label("");
        let label6 = Component::label("");
        let label8 = Component::label("");
        let label1 = Component::label("");
        let test_state_button1 = test_state_button();
        let test_state_button7 = test_state_button();
        let test_state_button4 = test_state_button();
        let test_state_button10 = test_state_button();
        let label2 = Component::label("");
        let test_state_button2 = test_state_button();
        let test_state_button8 = test_state_button();
        let test_state_button5 = test_state_button();
        let test_state_button11 = test_state_button();
        let label3 = Component::label("");
        let test_state_button3 = test_state_button();
        let test_state_button9 = test_state_button();
        let test_state_button6 = test_state_button();
        let test_state_button12 = test_state_button();
        let label4 = Component::label("");
        let test_state_button13 = test_state_button();
        let test_state_button14 = test_state_button();
        let label10 = Component::label("");
        let button1 = Component::button("");
        let test_default_button1 = test_default_button();
        let label12 = Component::label("");
        let label29 = Component::label("");
        let label30 = Component::label("");
        let label13 = Component::label("");
        let label14 = Component::label("");
        let label15 = Component::label("");
        let label16 = Component::label("");
        let label17 = Component::label("");
        let test_state_toggle_button1 = test_state_toggle_button();
        let test_state_toggle_button5 = test_state_toggle_button();
        let test_state_toggle_button9 = test_state_toggle_button();
        let test_state_toggle_button12 = test_state_toggle_button();
        let label18 = Component::label("");
        let test_state_toggle_button2 = test_state_toggle_button();
        let test_state_toggle_button6 = test_state_toggle_button();
        let test_state_toggle_button10 = test_state_toggle_button();
        let test_state_toggle_button13 = test_state_toggle_button();
        let label19 = Component::label("");
        let test_state_toggle_button3 = test_state_toggle_button();
        let test_state_toggle_button7 = test_state_toggle_button();
        let test_state_toggle_button11 = test_state_toggle_button();
        let test_state_toggle_button14 = test_state_toggle_button();
        let label20 = Component::label("");
        let test_state_toggle_button4 = test_state_toggle_button();
        let test_state_toggle_button8 = test_state_toggle_button();
        let label21 = Component::label("");
        let toggle_button1 = Component::toggle_button("");
        let toggle_button2 = Component::toggle_button("");
        let label32 = Component::label("");
        let label9 = Component::label("");
        let label33 = Component::label("");
        let label22 = Component::label("");
        let test_state_button15 = test_state_button();
        let test_state_button19 = test_state_button();
        let label23 = Component::label("");
        let test_state_button16 = test_state_button();
        let test_state_button20 = test_state_button();
        let label24 = Component::label("");
        let test_state_button17 = test_state_button();
        let test_state_button21 = test_state_button();
        let label25 = Component::label("");
        let test_state_button18 = test_state_button();
        let label26 = Component::label("");
        let button2 = Component::button("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[fill][fill][fill]para[fill][fill]para",
            "[]para[][]0[][][][][]unrel[]para[][]0[][][][][]unrel[]para[][][][][][]unrel[]",
        )));
        panel1.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill][fill]",
            "[]0[]",
        )));
        button_type_label.set_text("Button type:");
        panel1.add_to(button_type_label, "cell 0 0");
        button_type_tool_bar1.set_floatable(false);
        button_type_tool_bar1.set_border(empty_border());
        none_button.set_text("none");
        none_button.set_selected(true);
        none_button.put_client_property(STYLE_CLASS, "small");
        button_type_tool_bar1.add(none_button);
        square_button.set_text("square");
        square_button.put_client_property(STYLE_CLASS, "small");
        button_type_tool_bar1.add(square_button);
        round_rect_button.set_text("roundRect");
        round_rect_button.put_client_property(STYLE_CLASS, "small");
        button_type_tool_bar1.add(round_rect_button);
        tab_button.set_text("tab");
        tab_button.put_client_property(STYLE_CLASS, "small");
        button_type_tool_bar1.add(tab_button);
        panel1.add_to(button_type_tool_bar1, "cell 1 0");
        button_type_tool_bar2.set_floatable(false);
        button_type_tool_bar2.set_border(empty_border());
        tool_bar_button_button.set_text("toolBarButton");
        tool_bar_button_button.put_client_property(STYLE_CLASS, "small");
        button_type_tool_bar2.add(tool_bar_button_button);
        borderless_button.set_text("borderless");
        borderless_button.put_client_property(STYLE_CLASS, "small");
        button_type_tool_bar2.add(borderless_button);
        panel1.add_to(button_type_tool_bar2, "cell 1 1");
        this.add_to(panel1, "cell 0 0 5 1");
        label11.set_text("JButton");
        label11.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label11, "cell 0 1 3 1");
        label27.set_text("unfocused");
        this.add_to(label27, "cell 1 2 2 1,alignx center,growx 0");
        label28.set_text("focused");
        this.add_to(label28, "cell 3 2 2 1,alignx center,growx 0");
        label5.set_text("regular");
        label5.put_client_property(STYLE_CLASS, "small");
        this.add_to(label5, "cell 1 3,alignx center,growx 0");
        label7.set_text("default");
        label7.put_client_property(STYLE_CLASS, "small");
        this.add_to(label7, "cell 2 3,alignx center,growx 0");
        label6.set_text("regular");
        label6.put_client_property(STYLE_CLASS, "small");
        this.add_to(label6, "cell 3 3,alignx center,growx 0");
        label8.set_text("default");
        label8.put_client_property(STYLE_CLASS, "small");
        this.add_to(label8, "cell 4 3,alignx center,growx 0");
        label1.set_text("none");
        this.add_to(label1, "cell 0 4");
        test_state_button1.set_text("OK");
        test_state_button1.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button1, "cell 1 4");
        test_state_button7.set_text("OK");
        test_state_button7.set_state_default(true);
        test_state_button7.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button7, "cell 2 4");
        test_state_button4.set_text("OK");
        test_state_button4.set_state_focused(true);
        test_state_button4.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button4, "cell 3 4");
        test_state_button10.set_text("OK");
        test_state_button10.set_state_focused(true);
        test_state_button10.set_state_default(true);
        test_state_button10.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button10, "cell 4 4");
        label2.set_text("hover");
        this.add_to(label2, "cell 0 5");
        test_state_button2.set_text("OK");
        test_state_button2.set_state_hover(true);
        test_state_button2.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button2, "cell 1 5");
        test_state_button8.set_text("OK");
        test_state_button8.set_state_hover(true);
        test_state_button8.set_state_default(true);
        test_state_button8.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button8, "cell 2 5");
        test_state_button5.set_text("OK");
        test_state_button5.set_state_hover(true);
        test_state_button5.set_state_focused(true);
        test_state_button5.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button5, "cell 3 5");
        test_state_button11.set_text("OK");
        test_state_button11.set_state_hover(true);
        test_state_button11.set_state_focused(true);
        test_state_button11.set_state_default(true);
        test_state_button11.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button11, "cell 4 5");
        label3.set_text("pressed");
        this.add_to(label3, "cell 0 6");
        test_state_button3.set_text("OK");
        test_state_button3.set_state_pressed(true);
        test_state_button3.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button3, "cell 1 6");
        test_state_button9.set_text("OK");
        test_state_button9.set_state_pressed(true);
        test_state_button9.set_state_default(true);
        test_state_button9.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button9, "cell 2 6");
        test_state_button6.set_text("OK");
        test_state_button6.set_state_pressed(true);
        test_state_button6.set_state_focused(true);
        test_state_button6.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button6, "cell 3 6");
        test_state_button12.set_text("OK");
        test_state_button12.set_state_pressed(true);
        test_state_button12.set_state_focused(true);
        test_state_button12.set_state_default(true);
        test_state_button12.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button12, "cell 4 6");
        label4.set_text("disabled");
        this.add_to(label4, "cell 0 7");
        test_state_button13.set_text("OK");
        test_state_button13.set_enabled(false);
        test_state_button13.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button13, "cell 1 7");
        test_state_button14.set_text("OK");
        test_state_button14.set_enabled(false);
        test_state_button14.set_state_default(true);
        test_state_button14.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_state_button14, "cell 2 7");
        label10.set_text("try me");
        this.add_to(label10, "cell 0 8");
        button1.set_text("OK");
        button1.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(button1, "cell 1 8");
        test_default_button1.set_text("OK");
        test_default_button1.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(test_default_button1, "cell 2 8");
        label12.set_text("JToggleButton");
        label12.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label12, "cell 0 9 3 1");
        label29.set_text("unfocused");
        this.add_to(label29, "cell 1 10 2 1,alignx center,growx 0");
        label30.set_text("focused");
        this.add_to(label30, "cell 3 10 2 1,alignx center,growx 0");
        label13.set_text("unsel.");
        label13.put_client_property(STYLE_CLASS, "small");
        this.add_to(label13, "cell 1 11,alignx center,growx 0");
        label14.set_text("selected");
        label14.put_client_property(STYLE_CLASS, "small");
        this.add_to(label14, "cell 2 11,alignx center,growx 0");
        label15.set_text("unsel.");
        label15.put_client_property(STYLE_CLASS, "small");
        this.add_to(label15, "cell 3 11,alignx center,growx 0");
        label16.set_text("selected");
        label16.put_client_property(STYLE_CLASS, "small");
        this.add_to(label16, "cell 4 11,alignx center,growx 0");
        label17.set_text("none");
        this.add_to(label17, "cell 0 12");
        test_state_toggle_button1.set_text("OK");
        this.add_to(test_state_toggle_button1, "cell 1 12");
        test_state_toggle_button5.set_text("OK");
        test_state_toggle_button5.set_state_selected(true);
        this.add_to(test_state_toggle_button5, "cell 2 12");
        test_state_toggle_button9.set_text("OK");
        test_state_toggle_button9.set_state_focused(true);
        this.add_to(test_state_toggle_button9, "cell 3 12");
        test_state_toggle_button12.set_text("OK");
        test_state_toggle_button12.set_state_selected(true);
        test_state_toggle_button12.set_state_focused(true);
        this.add_to(test_state_toggle_button12, "cell 4 12");
        label18.set_text("hover");
        this.add_to(label18, "cell 0 13");
        test_state_toggle_button2.set_text("OK");
        test_state_toggle_button2.set_state_hover(true);
        this.add_to(test_state_toggle_button2, "cell 1 13");
        test_state_toggle_button6.set_text("OK");
        test_state_toggle_button6.set_state_hover(true);
        test_state_toggle_button6.set_state_selected(true);
        this.add_to(test_state_toggle_button6, "cell 2 13");
        test_state_toggle_button10.set_text("OK");
        test_state_toggle_button10.set_state_hover(true);
        test_state_toggle_button10.set_state_focused(true);
        this.add_to(test_state_toggle_button10, "cell 3 13");
        test_state_toggle_button13.set_text("OK");
        test_state_toggle_button13.set_state_hover(true);
        test_state_toggle_button13.set_state_selected(true);
        test_state_toggle_button13.set_state_focused(true);
        this.add_to(test_state_toggle_button13, "cell 4 13");
        label19.set_text("pressed");
        this.add_to(label19, "cell 0 14");
        test_state_toggle_button3.set_text("OK");
        test_state_toggle_button3.set_state_pressed(true);
        this.add_to(test_state_toggle_button3, "cell 1 14");
        test_state_toggle_button7.set_text("OK");
        test_state_toggle_button7.set_state_pressed(true);
        test_state_toggle_button7.set_state_selected(true);
        this.add_to(test_state_toggle_button7, "cell 2 14");
        test_state_toggle_button11.set_text("OK");
        test_state_toggle_button11.set_state_pressed(true);
        test_state_toggle_button11.set_state_focused(true);
        this.add_to(test_state_toggle_button11, "cell 3 14");
        test_state_toggle_button14.set_text("OK");
        test_state_toggle_button14.set_state_pressed(true);
        test_state_toggle_button14.set_state_selected(true);
        test_state_toggle_button14.set_state_focused(true);
        this.add_to(test_state_toggle_button14, "cell 4 14");
        label20.set_text("disabled");
        this.add_to(label20, "cell 0 15");
        test_state_toggle_button4.set_text("OK");
        test_state_toggle_button4.set_enabled(false);
        this.add_to(test_state_toggle_button4, "cell 1 15");
        test_state_toggle_button8.set_text("OK");
        test_state_toggle_button8.set_enabled(false);
        test_state_toggle_button8.set_state_selected(true);
        this.add_to(test_state_toggle_button8, "cell 2 15");
        label21.set_text("try me");
        this.add_to(label21, "cell 0 16");
        toggle_button1.set_text("OK");
        this.add_to(toggle_button1, "cell 1 16");
        toggle_button2.set_text("OK");
        toggle_button2.set_selected(true);
        this.add_to(toggle_button2, "cell 2 16");
        label32.set_text("Help Button");
        label32.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label32, "cell 0 17 2 1");
        label9.set_text("unfocused");
        this.add_to(label9, "cell 1 18 2 1,alignx center,growx 0");
        label33.set_text("focused");
        this.add_to(label33, "cell 3 18 2 1,alignx center,growx 0");
        label22.set_text("none");
        this.add_to(label22, "cell 0 19");
        test_state_button15.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button15.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button15, "cell 1 19 2 1,alignx center,growx 0");
        test_state_button19.set_state_focused(true);
        test_state_button19.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button19.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button19, "cell 3 19 2 1,alignx center,growx 0");
        label23.set_text("hover");
        this.add_to(label23, "cell 0 20");
        test_state_button16.set_state_hover(true);
        test_state_button16.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button16.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button16, "cell 1 20 2 1,alignx center,growx 0");
        test_state_button20.set_state_hover(true);
        test_state_button20.set_state_focused(true);
        test_state_button20.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button20.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button20, "cell 3 20 2 1,alignx center,growx 0");
        label24.set_text("pressed");
        this.add_to(label24, "cell 0 21");
        test_state_button17.set_state_pressed(true);
        test_state_button17.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button17.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button17, "cell 1 21 2 1,alignx center,growx 0");
        test_state_button21.set_state_pressed(true);
        test_state_button21.set_state_focused(true);
        test_state_button21.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button21.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button21, "cell 3 21 2 1,alignx center,growx 0");
        label25.set_text("disabled");
        this.add_to(label25, "cell 0 22");
        test_state_button18.set_enabled(false);
        test_state_button18.put_client_property(MINIMUM_WIDTH, 0);
        test_state_button18.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(test_state_button18, "cell 1 22 2 1,alignx center,growx 0");
        label26.set_text("try me");
        this.add_to(label26, "cell 0 23");
        button2.put_client_property(MINIMUM_WIDTH, 0);
        button2.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(button2, "cell 1 23 2 1,alignx center,growx 0");
        let button_group1 = ButtonGroup::new();
        button_group1.add(none_button);
        button_group1.add(square_button);
        button_group1.add(round_rect_button);
        button_group1.add(tab_button);
        button_group1.add(tool_bar_button_button);
        button_group1.add(borderless_button);
        Form {
            this,
            none_button,
            square_button,
            round_rect_button,
            tab_button,
            tool_bar_button_button,
            borderless_button,
        }
    }
}

pub struct FlatThemePreviewButtons {
    form: Form,
}

impl Deref for FlatThemePreviewButtons {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatThemePreviewButtons {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [none_button, square_button, round_rect_button, tab_button, tool_bar_button_button, borderless_button] => button_type_changed);
    }
}

impl FlatThemePreviewButtons {
    pub fn new() -> Rc<FlatThemePreviewButtons> {
        let t = Rc::new(FlatThemePreviewButtons { form: Form::new(Component::panel(BorderLayout::new(0, 0))) });
        t.connect();
        t
    }

    fn button_types(&self) -> [(Component, Option<&'static str>); 6] {
        [
            (self.square_button, Some(BUTTON_TYPE_SQUARE)),
            (self.round_rect_button, Some(BUTTON_TYPE_ROUND_RECT)),
            (self.tab_button, Some(BUTTON_TYPE_TAB)),
            (self.tool_bar_button_button, Some(BUTTON_TYPE_TOOLBAR_BUTTON)),
            (self.borderless_button, Some(BUTTON_TYPE_BORDERLESS)),
            (self.none_button, None),
        ]
    }

    pub fn activated(&self) {
        let button_type = prefs::state().get(KEY_BUTTON_TYPE);
        if button_type.as_deref() != self.button_type() {
            let types = self.button_types();
            let (button, _) = types.iter().find(|(_, t)| *t == button_type.as_deref()).unwrap_or(&types[5]);
            button.set_selected(true);
            self.button_type_changed();
        }
    }

    fn button_type(&self) -> Option<&'static str> {
        self.button_types().iter().find(|(b, _)| b.is_selected()).and_then(|(_, t)| *t)
    }

    fn button_type_changed(&self) {
        let button_type = self.button_type();
        for c in self.this.children() {
            if matches!(c.kind(), Kind::Button | Kind::ToggleButton) && c.client_property(BUTTON_TYPE).as_str() != Some(BUTTON_TYPE_HELP) {
                c.put_client_property(BUTTON_TYPE, button_type);
            }
        }
        prefs::put_string(KEY_BUTTON_TYPE, button_type);
    }
}
