//! Basic components in various states (port of `FlatComponentsTest`).

use super::prelude::*;
use flatlaf::swing::range::create_standard_labels;
use flatlaf::ui::install_opaque;
use flatlaf_extras::components::{ButtonType, FlatButton, FlatToggleButton, FlatTriStateCheckBox, State};
use super::frame::update_components_recur;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub text_field1: Component,
    pub slider2: Component,
    pub slider4: Component,
    pub progress_bar3: Component,
    pub progress_bar4: Component,
    pub button_type_combo_box: Component,
    pub border_painted_check_box: Component,
    pub round_rect_check_box: Component,
    pub content_area_filled_check_box: Component,
    pub no_outline_radio_button: Component,
    pub error_outline_radio_button: Component,
    pub warning_outline_radio_button: Component,
    pub magenta_outline_radio_button: Component,
    pub magenta_cyan_outline_radio_button: Component,
    pub focus_painted_check_box: Component,
    pub hide_arrow_button_check_box: Component,
    pub transparent_background_check_box: Component,
    pub slider1: Component,
    pub slider6: Component,
    pub slider_paint_track_check_box: Component,
    pub slider_paint_ticks_check_box: FlatTriStateCheckBox,
    pub slider_paint_labels_check_box: FlatTriStateCheckBox,
    pub slider_inverted_check_box: Component,
    pub slider_snap_to_ticks_check_box: Component,
    pub major_tick_spacing_spinner: Component,
    pub slider_border_check_box: Component,
    pub minor_tick_spacing_spinner: Component,
    pub slider_value_label: Component,
    pub indeterminate_check_box: Component,
    pub square_check_box: Component,
    pub large_height_check_box: Component,
    pub slider3: Component,
    pub slider5: Component,
    pub progress_bar1: Component,
    pub progress_bar2: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label_label = Component::label("");
        let label1 = Component::label("");
        let label2 = Component::label("");
        let test_multi_line_label1 = multi_line_label();
        let button_label = Component::label("");
        let button1 = Component::button("");
        let button17 = *FlatButton::new("");
        let button22 = *FlatButton::new("");
        let button2 = Component::button("");
        let button18 = *FlatButton::new("");
        let button23 = *FlatButton::new("");
        let button5 = default_button();
        let button3 = *FlatButton::new("");
        let button12 = *FlatButton::new("");
        let button13 = Component::button("");
        let button14 = Component::button("");
        let button15 = Component::button("");
        let button16 = Component::button("");
        let button24 = Component::button("");
        let button20 = Component::button("");
        let button25 = *FlatButton::new("");
        let toggle_button_label = Component::label("");
        let toggle_button1 = Component::toggle_button("");
        let toggle_button9 = *FlatToggleButton::new("");
        let toggle_button19 = *FlatToggleButton::new("");
        let toggle_button2 = Component::toggle_button("");
        let toggle_button10 = *FlatToggleButton::new("");
        let toggle_button20 = *FlatToggleButton::new("");
        let toggle_button3 = Component::toggle_button("");
        let toggle_button4 = Component::toggle_button("");
        let toggle_button11 = Component::toggle_button("");
        let toggle_button12 = Component::toggle_button("");
        let toggle_button13 = Component::toggle_button("");
        let toggle_button14 = Component::toggle_button("");
        let toggle_button21 = Component::toggle_button("");
        let toggle_button18 = Component::toggle_button("");
        let toggle_button22 = *FlatToggleButton::new("");
        let check_box_label = Component::label("");
        let check_box1 = Component::check_box("");
        let check_box2 = Component::check_box("");
        let check_box3 = Component::check_box("");
        let check_box4 = Component::check_box("");
        let toggle_button5 = *FlatToggleButton::new("");
        let toggle_button8 = *FlatToggleButton::new("");
        let radio_button_label = Component::label("");
        let radio_button1 = Component::radio_button("");
        let radio_button2 = Component::radio_button("");
        let radio_button3 = Component::radio_button("");
        let radio_button4 = Component::radio_button("");
        let combo_box_label = Component::label("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let combo_box2 = Component::combo_box([] as [&str; 0]);
        let combo_box3 = Component::combo_box([] as [&str; 0]);
        let combo_box4 = Component::combo_box([] as [&str; 0]);
        let combo_box5 = Component::combo_box([] as [&str; 0]);
        let combo_box6 = Component::combo_box([] as [&str; 0]);
        let spinner_label = Component::label("");
        let spinner1 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner2 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let buttonless_spinner1 = buttonless_spinner();
        let buttonless_spinner2 = buttonless_spinner();
        let combo_box7 = Component::combo_box([] as [&str; 0]);
        let spinner3 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let text_field_label = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let text_field2 = Component::text_field("", 0);
        let text_field3 = Component::text_field("", 0);
        let text_field4 = Component::text_field("", 0);
        let text_field6 = *FlatTextField::new("", 0);
        let text_field5 = Component::text_field("", 0);
        let formatted_text_field_label = Component::label("");
        let formatted_text_field1 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field2 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field3 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field4 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field5 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field6 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let password_field_label = Component::label("");
        let password_field1 = Component::password_field("", 0);
        let password_field2 = Component::password_field("", 0);
        let password_field3 = Component::password_field("", 0);
        let password_field4 = Component::password_field("", 0);
        let password_field5 = *FlatPasswordField::new("", 0);
        let password_field6 = Component::password_field("", 0);
        let text_area_label = Component::label("");
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let text_area1 = Component::text_area("", 0, 0);
        let scroll_pane2 = Component::new(Kind::ScrollPane);
        let text_area2 = Component::text_area("", 0, 0);
        let scroll_pane3 = Component::new(Kind::ScrollPane);
        let text_area3 = Component::text_area("", 0, 0);
        let scroll_pane4 = Component::new(Kind::ScrollPane);
        let text_area4 = Component::text_area("", 0, 0);
        let text_area5 = Component::text_area("", 0, 0);
        let editor_pane_label = Component::label("");
        let scroll_pane5 = Component::new(Kind::ScrollPane);
        let editor_pane1 = Component::new(Kind::EditorPane);
        let scroll_pane6 = Component::new(Kind::ScrollPane);
        let editor_pane2 = Component::new(Kind::EditorPane);
        let scroll_pane7 = Component::new(Kind::ScrollPane);
        let editor_pane3 = Component::new(Kind::EditorPane);
        let scroll_pane8 = Component::new(Kind::ScrollPane);
        let editor_pane4 = Component::new(Kind::EditorPane);
        let editor_pane5 = Component::new(Kind::EditorPane);
        let text_pane_label = Component::label("");
        let scroll_pane9 = Component::new(Kind::ScrollPane);
        let text_pane1 = Component::new(Kind::TextPane);
        let scroll_pane10 = Component::new(Kind::ScrollPane);
        let text_pane2 = Component::new(Kind::TextPane);
        let scroll_pane11 = Component::new(Kind::ScrollPane);
        let text_pane3 = Component::new(Kind::TextPane);
        let scroll_pane12 = Component::new(Kind::ScrollPane);
        let text_pane4 = Component::new(Kind::TextPane);
        let text_pane5 = Component::new(Kind::TextPane);
        let scroll_pane_label = Component::label("");
        let scroll_pane13 = Component::new(Kind::ScrollPane);
        let panel1 = Component::panel(FlowLayout::centered());
        let button19 = Component::button("");
        let scroll_bar2 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar3 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar7 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar8 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let separator2 = Component::separator(HORIZONTAL);
        let slider2 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider4 = Component::slider(HORIZONTAL, 0, 100, 50);
        let scroll_pane14 = Component::new(Kind::ScrollPane);
        let progress_bar3 = Component::progress_bar(HORIZONTAL, 0, 100);
        let progress_bar4 = Component::progress_bar(HORIZONTAL, 0, 100);
        let tool_bar2 = test_tool_bar(this);
        let button9 = Component::button("");
        let button10 = Component::button("");
        let button11 = Component::button("");
        let toggle_button7 = Component::toggle_button("");
        let scroll_pane15 = Component::new(Kind::ScrollPane);
        let panel3 = Component::panel(FlowLayout::centered());
        let button21 = Component::button("");
        let panel5 = Component::panel(FlowLayout::centered());
        let button_type_combo_box = Component::combo_box(strings(&[]));
        let border_painted_check_box = Component::check_box("");
        let round_rect_check_box = Component::check_box("");
        let content_area_filled_check_box = Component::check_box("");
        let panel4 = Component::panel(FlowLayout::centered());
        let no_outline_radio_button = Component::radio_button("");
        let error_outline_radio_button = Component::radio_button("");
        let warning_outline_radio_button = Component::radio_button("");
        let magenta_outline_radio_button = Component::radio_button("");
        let magenta_cyan_outline_radio_button = Component::radio_button("");
        let focus_painted_check_box = Component::check_box("");
        let hide_arrow_button_check_box = Component::check_box("");
        let transparent_background_check_box = Component::check_box("");
        let scroll_bar_label = Component::label("");
        let scroll_bar1 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar4 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar5 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar6 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let separator_label = Component::label("");
        let separator1 = Component::separator(HORIZONTAL);
        let panel2 = Component::panel(FlowLayout::centered());
        let slider_label = Component::label("");
        let slider1 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider6 = Component::slider(HORIZONTAL, 0, 100, 50);
        let panel8 = Component::panel(FlowLayout::centered());
        let panel6 = Component::panel(FlowLayout::centered());
        let slider_paint_track_check_box = Component::check_box("");
        let slider_paint_ticks_check_box = FlatTriStateCheckBox::new("");
        let slider_paint_labels_check_box = FlatTriStateCheckBox::new("");
        let slider_inverted_check_box = Component::check_box("");
        let slider_snap_to_ticks_check_box = Component::check_box("");
        let major_tick_spacing_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let slider_border_check_box = Component::check_box("");
        let minor_tick_spacing_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let slider_value_label = Component::label("");
        let panel7 = Component::panel(FlowLayout::centered());
        let indeterminate_check_box = Component::check_box("");
        let square_check_box = Component::check_box("");
        let large_height_check_box = Component::check_box("");
        let slider_label2 = Component::label("");
        let slider3 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider5 = Component::slider(HORIZONTAL, 0, 100, 50);
        let progress_bar_label = Component::label("");
        let progress_bar1 = Component::progress_bar(HORIZONTAL, 0, 100);
        let progress_bar2 = Component::progress_bar(HORIZONTAL, 0, 100);
        let tool_tip_label = Component::label("");
        let tool_tip1 = Component::tooltip("");
        let tool_tip2 = Component::tooltip("");
        let tool_bar_label = Component::label("");
        let tool_bar1 = test_tool_bar(this);
        let button4 = Component::button("");
        let button6 = Component::button("");
        let button7 = Component::button("");
        let button8 = Component::button("");
        let toggle_button6 = Component::toggle_button("");
        let toggle_button15 = Component::toggle_button("");
        let toggle_button16 = Component::toggle_button("");
        let toggle_button17 = Component::toggle_button("");
        let label3 = Component::label("");
        let tool_bar3 = test_tool_bar(this);
        let button26 = *FlatButton::new("");
        let button27 = *FlatButton::new("");
        let toggle_button23 = *FlatToggleButton::new("");
        let toggle_button24 = *FlatToggleButton::new("");
        let label4 = Component::label("");
        let tool_bar4 = test_tool_bar(this);
        let button28 = *FlatButton::new("");
        let button29 = *FlatButton::new("");
        let toggle_button25 = *FlatToggleButton::new("");
        let toggle_button26 = *FlatToggleButton::new("");
        let label5 = Component::label("");
        let tool_bar5 = test_tool_bar(this);
        let toggle_button27 = *FlatToggleButton::new("");
        let toggle_button28 = *FlatToggleButton::new("");
        let toggle_button29 = *FlatToggleButton::new("");
        let toggle_button30 = *FlatToggleButton::new("");
        let toggle_button31 = *FlatToggleButton::new("");
        let toggle_button32 = *FlatToggleButton::new("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][][][][][][left]",
            "[][][][][][][][][][][][][][][][][][][][][][][][]",
        )));
        label_label.set_text("JLabel:");
        this.add_to(label_label, "cell 0 0");
        label1.set_text("Enabled");
        label1.set_mnemonic('E');
        this.add_to(label1, "cell 1 0");
        label2.set_text("Disabled");
        label2.set_mnemonic('D');
        label2.set_enabled(false);
        this.add_to(label2, "cell 2 0");
        test_multi_line_label1.set_text("Multi-line label based on JTextArea\n2nd line");
        this.add_to(test_multi_line_label1, "cell 3 0 2 1");
        button_label.set_text("JButton:");
        this.add_to(button_label, "cell 0 1");
        button1.set_text("Enabled");
        button1.set_prop("displayedMnemonicIndex", 0);
        button1.set_tooltip_text(Some("This button is enabled."));
        this.add_to(button1, "cell 1 1");
        button17.set_text("Sq");
        button17.put_client_property(BUTTON_TYPE, "square");
        button17.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(button17, "cell 1 1");
        button22.set_text("Rd");
        button22.put_client_property(BUTTON_TYPE, "roundRect");
        button22.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(button22, "cell 1 1");
        button2.set_text("Disabled");
        button2.set_prop("displayedMnemonicIndex", 0);
        button2.set_enabled(false);
        button2.set_tooltip_text(Some("This button is disabled."));
        this.add_to(button2, "cell 2 1");
        button18.set_text("Sq");
        button18.put_client_property(BUTTON_TYPE, "square");
        button18.set_enabled(false);
        button18.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(button18, "cell 2 1");
        button23.set_text("Rd");
        button23.put_client_property(BUTTON_TYPE, "roundRect");
        button23.set_enabled(false);
        button23.put_client_property(MINIMUM_WIDTH, 0);
        this.add_to(button23, "cell 2 1");
        button5.set_text("Default");
        button5.set_prop("displayedMnemonicIndex", 0);
        button5.set_tooltip_text(Some("Tool tip with\nmultiple\nlines."));
        this.add_to(button5, "cell 3 1");
        button3.set_text("Help");
        button3.put_client_property(BUTTON_TYPE, "help");
        this.add_to(button3, "cell 4 1");
        button12.set_text("Help");
        button12.put_client_property(BUTTON_TYPE, "help");
        button12.set_enabled(false);
        this.add_to(button12, "cell 4 1");
        button13.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        this.add_to(button13, "cell 5 1 2 1");
        button14.set_text("...");
        this.add_to(button14, "cell 5 1 2 1");
        button15.set_text("\u{2026}");
        this.add_to(button15, "cell 5 1 2 1");
        button16.set_text("#");
        this.add_to(button16, "cell 5 1 2 1");
        button24.set_text("\u{1d49c}");
        this.add_to(button24, "cell 5 1 2 1");
        button20.set_text("Empty border");
        button20.set_border(empty_border());
        this.add_to(button20, "cell 5 1 2 1");
        button25.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        button25.put_client_property(BUTTON_TYPE, "borderless");
        this.add_to(button25, "cell 5 1 2 1");
        toggle_button_label.set_text("JToggleButton:");
        this.add_to(toggle_button_label, "cell 0 2");
        toggle_button1.set_text("Enabled");
        toggle_button1.set_tooltip_text(Some("LOOOOOOOOOOOOOONG TEXT"));
        this.add_to(toggle_button1, "cell 1 2");
        toggle_button9.set_text("Sq");
        toggle_button9.put_client_property(BUTTON_TYPE, "square");
        this.add_to(toggle_button9, "cell 1 2");
        toggle_button19.set_text("Rd");
        toggle_button19.put_client_property(BUTTON_TYPE, "roundRect");
        this.add_to(toggle_button19, "cell 1 2");
        toggle_button2.set_text("Disabled");
        toggle_button2.set_enabled(false);
        this.add_to(toggle_button2, "cell 2 2");
        toggle_button10.set_text("Sq");
        toggle_button10.put_client_property(BUTTON_TYPE, "square");
        toggle_button10.set_enabled(false);
        this.add_to(toggle_button10, "cell 2 2");
        toggle_button20.set_text("Rd");
        toggle_button20.put_client_property(BUTTON_TYPE, "roundRect");
        toggle_button20.set_enabled(false);
        this.add_to(toggle_button20, "cell 2 2");
        toggle_button3.set_text("Selected");
        toggle_button3.set_selected(true);
        this.add_to(toggle_button3, "cell 3 2");
        toggle_button4.set_text("Selected disabled");
        toggle_button4.set_enabled(false);
        toggle_button4.set_selected(true);
        this.add_to(toggle_button4, "cell 4 2");
        toggle_button11.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        toggle_button11.set_selected(true);
        this.add_to(toggle_button11, "cell 5 2 2 1");
        toggle_button12.set_text("...");
        toggle_button12.set_selected(true);
        this.add_to(toggle_button12, "cell 5 2 2 1");
        toggle_button13.set_text("\u{2026}");
        toggle_button13.set_selected(true);
        this.add_to(toggle_button13, "cell 5 2 2 1");
        toggle_button14.set_text("#");
        toggle_button14.set_selected(true);
        this.add_to(toggle_button14, "cell 5 2 2 1");
        toggle_button21.set_text("\u{1d49c}");
        toggle_button21.set_selected(true);
        this.add_to(toggle_button21, "cell 5 2 2 1");
        toggle_button18.set_text("Empty border");
        toggle_button18.set_border(empty_border());
        this.add_to(toggle_button18, "cell 5 2 2 1");
        toggle_button22.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        toggle_button22.set_selected(true);
        toggle_button22.put_client_property(BUTTON_TYPE, "borderless");
        this.add_to(toggle_button22, "cell 5 2 2 1");
        check_box_label.set_text("JCheckBox");
        this.add_to(check_box_label, "cell 0 3");
        check_box1.set_text("Enabled");
        check_box1.set_mnemonic('A');
        this.add_to(check_box1, "cell 1 3");
        check_box2.set_text("Disabled");
        check_box2.set_enabled(false);
        check_box2.set_mnemonic('D');
        this.add_to(check_box2, "cell 2 3");
        check_box3.set_text("Selected");
        check_box3.set_selected(true);
        this.add_to(check_box3, "cell 3 3");
        check_box4.set_text("Selected disabled");
        check_box4.set_selected(true);
        check_box4.set_enabled(false);
        this.add_to(check_box4, "cell 4 3");
        toggle_button5.set_text("Tab");
        toggle_button5.put_client_property(BUTTON_TYPE, "tab");
        toggle_button5.set_selected(true);
        this.add_to(toggle_button5, "cell 5 3");
        toggle_button8.set_text("Tab");
        toggle_button8.put_client_property(BUTTON_TYPE, "tab");
        toggle_button8.set_enabled(false);
        toggle_button8.set_selected(true);
        this.add_to(toggle_button8, "cell 5 3");
        radio_button_label.set_text("JRadioButton:");
        this.add_to(radio_button_label, "cell 0 4");
        radio_button1.set_text("Enabled");
        radio_button1.set_mnemonic('N');
        this.add_to(radio_button1, "cell 1 4");
        radio_button2.set_text("Disabled");
        radio_button2.set_enabled(false);
        radio_button2.set_mnemonic('S');
        this.add_to(radio_button2, "cell 2 4");
        radio_button3.set_text("Selected");
        radio_button3.set_selected(true);
        this.add_to(radio_button3, "cell 3 4");
        radio_button4.set_text("Selected disabled");
        radio_button4.set_selected(true);
        radio_button4.set_enabled(false);
        this.add_to(radio_button4, "cell 4 4");
        combo_box_label.set_text("JComboBox:");
        this.add_to(combo_box_label, "cell 0 5");
        combo_box1.set_editable(true);
        combo_box1.set_combo_items(strings(&["Editable", "a", "bb", "ccc", "dd", "e", "ff", "ggg", "hh", "i", "jj", "kkk"]));
        combo_box1.set_prop("maximumRowCount", 6);
        this.add_to(combo_box1, "cell 1 5,growx");
        combo_box2.set_editable(true);
        combo_box2.set_enabled(false);
        combo_box2.set_combo_items(strings(&["Disabled", "a", "bb", "ccc"]));
        this.add_to(combo_box2, "cell 2 5,growx");
        combo_box3.set_combo_items(strings(&["Not editable", "a", "bb", "ccc", "dd", "e", "ff", "ggg", "hh", "i", "jj", "kkk"]));
        combo_box3.set_prop("maximumRowCount", 6);
        this.add_to(combo_box3, "cell 3 5,growx");
        combo_box4.set_combo_items(strings(&["Not editable disabled", "a", "bb", "ccc"]));
        combo_box4.set_enabled(false);
        this.add_to(combo_box4, "cell 4 5,growx");
        combo_box5.set_combo_items(strings(&["Wide popup if text is longer", "aa", "bbb", "cccc"]));
        this.add_to(combo_box5, "cell 5 5,growx,wmax 100");
        combo_box6.set_border(empty_border());
        combo_box6.set_combo_items(strings(&["Empty border", "a", "b", "c"]));
        this.add_to(combo_box6, "cell 6 5");
        spinner_label.set_text("JSpinner:");
        this.add_to(spinner_label, "cell 0 6");
        this.add_to(spinner1, "cell 1 6,growx");
        spinner2.set_enabled(false);
        this.add_to(spinner2, "cell 2 6,growx");
        this.add_to(buttonless_spinner1, "cell 3 6,growx");
        this.add_to(buttonless_spinner2, "cell 4 6,growx");
        combo_box7.set_editable(true);
        combo_box7.put_client_property(PLACEHOLDER_TEXT, "Placeholder");
        this.add_to(combo_box7, "cell 5 6,growx");
        spinner3.set_border(empty_border());
        spinner3.set_spinner_model(Rc::new(SpinnerNumberModel::int(12345, None, None, 1)));
        this.add_to(spinner3, "cell 6 6");
        text_field_label.set_text("JTextField:");
        this.add_to(text_field_label, "cell 0 7");
        text_field1.set_text("Editable");
        this.add_to(text_field1, "cell 1 7,growx");
        text_field2.set_text("Disabled");
        text_field2.set_enabled(false);
        this.add_to(text_field2, "cell 2 7,growx");
        text_field3.set_text("Not editable");
        text_field3.set_editable(false);
        this.add_to(text_field3, "cell 3 7,growx");
        text_field4.set_text("Not editable disabled");
        text_field4.set_enabled(false);
        text_field4.set_editable(false);
        this.add_to(text_field4, "cell 4 7,growx");
        text_field6.put_client_property(PLACEHOLDER_TEXT, "Placeholder");
        this.add_to(text_field6, "cell 5 7,growx");
        text_field5.set_text("Empty border");
        text_field5.set_border(empty_border());
        this.add_to(text_field5, "cell 6 7");
        formatted_text_field_label.set_text("JFormattedTextField:");
        this.add_to(formatted_text_field_label, "cell 0 8");
        formatted_text_field1.set_text("Editable");
        this.add_to(formatted_text_field1, "cell 1 8,growx");
        formatted_text_field2.set_text("Disabled");
        formatted_text_field2.set_enabled(false);
        this.add_to(formatted_text_field2, "cell 2 8,growx");
        formatted_text_field3.set_text("Not editable");
        formatted_text_field3.set_editable(false);
        this.add_to(formatted_text_field3, "cell 3 8,growx");
        formatted_text_field4.set_text("Not editable disabled");
        formatted_text_field4.set_enabled(false);
        formatted_text_field4.set_editable(false);
        this.add_to(formatted_text_field4, "cell 4 8,growx");
        formatted_text_field5.put_client_property(PLACEHOLDER_TEXT, "Placeholder");
        this.add_to(formatted_text_field5, "cell 5 8,growx");
        formatted_text_field6.set_text("Empty border");
        formatted_text_field6.set_border(empty_border());
        this.add_to(formatted_text_field6, "cell 6 8");
        password_field_label.set_text("JPasswordField:");
        this.add_to(password_field_label, "cell 0 9");
        password_field1.set_text("Editable");
        this.add_to(password_field1, "cell 1 9,growx");
        password_field2.set_text("Disabled");
        password_field2.set_enabled(false);
        this.add_to(password_field2, "cell 2 9,growx");
        password_field3.set_text("Not editable");
        password_field3.set_editable(false);
        this.add_to(password_field3, "cell 3 9,growx");
        password_field4.set_text("Not editable disabled");
        password_field4.set_enabled(false);
        password_field4.set_editable(false);
        this.add_to(password_field4, "cell 4 9,growx");
        password_field5.put_client_property(PLACEHOLDER_TEXT, "Placeholder");
        this.add_to(password_field5, "cell 5 9,growx");
        password_field6.set_text("empty border");
        password_field6.set_border(empty_border());
        this.add_to(password_field6, "cell 6 9");
        text_area_label.set_text("JTextArea:");
        this.add_to(text_area_label, "cell 0 10");
        scroll_pane1.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane1.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_area1.set_text("Editable");
        text_area1.set_prop("rows", 2);
        scroll_pane1.set_viewport_view(Some(text_area1));
        this.add_to(scroll_pane1, "cell 1 10,growx");
        scroll_pane2.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane2.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_area2.set_text("Disabled");
        text_area2.set_prop("rows", 2);
        text_area2.set_enabled(false);
        scroll_pane2.set_viewport_view(Some(text_area2));
        this.add_to(scroll_pane2, "cell 2 10,growx");
        scroll_pane3.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane3.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_area3.set_text("Not editable");
        text_area3.set_prop("rows", 2);
        text_area3.set_editable(false);
        scroll_pane3.set_viewport_view(Some(text_area3));
        this.add_to(scroll_pane3, "cell 3 10,growx");
        scroll_pane4.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane4.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_area4.set_text("Not editable disabled");
        text_area4.set_prop("rows", 2);
        text_area4.set_editable(false);
        text_area4.set_enabled(false);
        scroll_pane4.set_viewport_view(Some(text_area4));
        this.add_to(scroll_pane4, "cell 4 10,growx");
        text_area5.set_prop("rows", 2);
        text_area5.set_text("No scroll pane");
        this.add_to(text_area5, "cell 5 10,growx");
        editor_pane_label.set_text("JEditorPane");
        this.add_to(editor_pane_label, "cell 0 11");
        scroll_pane5.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane5.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        editor_pane1.set_text("Editable");
        scroll_pane5.set_viewport_view(Some(editor_pane1));
        this.add_to(scroll_pane5, "cell 1 11,growx");
        scroll_pane6.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane6.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        editor_pane2.set_text("Disabled");
        editor_pane2.set_enabled(false);
        scroll_pane6.set_viewport_view(Some(editor_pane2));
        this.add_to(scroll_pane6, "cell 2 11,growx");
        scroll_pane7.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane7.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        editor_pane3.set_text("Not editable");
        editor_pane3.set_editable(false);
        scroll_pane7.set_viewport_view(Some(editor_pane3));
        this.add_to(scroll_pane7, "cell 3 11,growx");
        scroll_pane8.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane8.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        editor_pane4.set_text("Not editable disabled");
        editor_pane4.set_editable(false);
        editor_pane4.set_enabled(false);
        scroll_pane8.set_viewport_view(Some(editor_pane4));
        this.add_to(scroll_pane8, "cell 4 11,growx");
        editor_pane5.set_text("No scroll pane");
        this.add_to(editor_pane5, "cell 5 11,growx");
        text_pane_label.set_text("JTextPane:");
        this.add_to(text_pane_label, "cell 0 12");
        scroll_pane9.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane9.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_pane1.set_text("Editable");
        scroll_pane9.set_viewport_view(Some(text_pane1));
        this.add_to(scroll_pane9, "cell 1 12,growx");
        scroll_pane10.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane10.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_pane2.set_text("Disabled");
        text_pane2.set_enabled(false);
        scroll_pane10.set_viewport_view(Some(text_pane2));
        this.add_to(scroll_pane10, "cell 2 12,growx");
        scroll_pane11.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane11.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_pane3.set_text("Not editable");
        text_pane3.set_editable(false);
        scroll_pane11.set_viewport_view(Some(text_pane3));
        this.add_to(scroll_pane11, "cell 3 12,growx");
        scroll_pane12.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane12.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_pane4.set_text("Not editable disabled");
        text_pane4.set_editable(false);
        text_pane4.set_enabled(false);
        scroll_pane12.set_viewport_view(Some(text_pane4));
        this.add_to(scroll_pane12, "cell 4 12,growx");
        text_pane5.set_text("No scroll pane");
        this.add_to(text_pane5, "cell 5 12,growx");
        scroll_pane_label.set_text("JScrollPane:");
        this.add_to(scroll_pane_label, "cell 0 13");
        scroll_pane13.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_ALWAYS);
        scroll_pane13.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_ALWAYS);
        panel1.set_preferred_size(Some(Dimension::new(800, 400)));
        panel1.set_layout(Some(BorderLayout::new(0, 0)));
        button19.set_text("I'm a large button");
        button19.set_prop("verticalAlignment", TOP);
        button19.set_prop("horizontalAlignment", LEFT);
        panel1.add_to(button19, BORDER_CENTER);
        scroll_pane13.set_viewport_view(Some(panel1));
        this.add_to(scroll_pane13, "cell 1 13,grow,width 70,height 70");
        this.add_to(scroll_bar2, "cell 2 13 1 6,growy");
        scroll_bar3.set_enabled(false);
        this.add_to(scroll_bar3, "cell 2 13 1 6,growy");
        scroll_bar7.put_client_property(SCROLL_BAR_SHOW_BUTTONS, true);
        this.add_to(scroll_bar7, "cell 2 13 1 6,growy");
        scroll_bar8.set_enabled(false);
        scroll_bar8.put_client_property(SCROLL_BAR_SHOW_BUTTONS, true);
        this.add_to(scroll_bar8, "cell 2 13 1 6,growy");
        separator2.set_orientation(VERTICAL);
        this.add_to(separator2, "cell 2 13 1 6,growy");
        slider2.set_orientation(VERTICAL);
        slider2.set_value(30);
        this.add_to(slider2, "cell 2 13 1 6,growy");
        slider4.set_prop("minorTickSpacing", 10);
        slider4.set_prop("paintTicks", true);
        slider4.set_prop("majorTickSpacing", 50);
        slider4.set_prop("paintLabels", true);
        slider4.set_orientation(VERTICAL);
        slider4.set_value(30);
        this.add_to(slider4, "cell 2 13 1 6,growy");
        this.add_to(scroll_pane14, "cell 3 13,grow");
        progress_bar3.set_orientation(VERTICAL);
        progress_bar3.set_value(60);
        this.add_to(progress_bar3, "cell 4 13 1 6,growy");
        progress_bar4.set_orientation(VERTICAL);
        progress_bar4.set_value(60);
        progress_bar4.set_prop("stringPainted", true);
        this.add_to(progress_bar4, "cell 4 13 1 6,growy");
        tool_bar2.set_orientation(VERTICAL);
        button9.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        tool_bar2.add(button9);
        button10.set_icon(ui_manager::get_icon("Tree.openIcon"));
        tool_bar2.add(button10);
        tool_bar2.add_separator();
        button11.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        tool_bar2.add(button11);
        toggle_button7.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        tool_bar2.add(toggle_button7);
        this.add_to(tool_bar2, "cell 4 13 1 6,growy");
        scroll_pane15.set_border(empty_border());
        panel3.set_preferred_size(Some(Dimension::new(800, 400)));
        panel3.set_layout(Some(BorderLayout::new(0, 0)));
        button21.set_text("I'm a large button in a scrollpane with empty border");
        button21.set_prop("verticalAlignment", TOP);
        button21.set_prop("horizontalAlignment", LEFT);
        panel3.add_to(button21, BORDER_CENTER);
        scroll_pane15.set_viewport_view(Some(panel3));
        this.add_to(scroll_pane15, "cell 6 10 1 3,growy,width 100,height 50");
        panel5.set_border(titled_border("Control"));
        panel5.put_client_property("FlatLaf.internal.testing.ignore", true);
        panel5.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][]",
            "[]0[]0[]0[]0[]0[]",
        )));
        panel5.add_to(button_type_combo_box, "cell 0 0");
        border_painted_check_box.set_text("borderPainted");
        border_painted_check_box.set_selected(true);
        panel5.add_to(border_painted_check_box, "cell 1 0");
        round_rect_check_box.set_text("roundRect");
        panel5.add_to(round_rect_check_box, "cell 0 1");
        content_area_filled_check_box.set_text("contentAreaFilled");
        content_area_filled_check_box.set_selected(true);
        panel5.add_to(content_area_filled_check_box, "cell 1 1");
        panel4.set_layout(Some(BoxLayout::vertical()));
        no_outline_radio_button.set_text("no outline");
        no_outline_radio_button.set_selected(true);
        panel4.add(no_outline_radio_button);
        error_outline_radio_button.set_text("error");
        panel4.add(error_outline_radio_button);
        warning_outline_radio_button.set_text("warning");
        panel4.add(warning_outline_radio_button);
        magenta_outline_radio_button.set_text("magenta");
        panel4.add(magenta_outline_radio_button);
        magenta_cyan_outline_radio_button.set_text("magenta / cyan");
        panel4.add(magenta_cyan_outline_radio_button);
        panel5.add_to(panel4, "cell 0 2 1 4");
        focus_painted_check_box.set_text("focusPainted");
        focus_painted_check_box.set_selected(true);
        panel5.add_to(focus_painted_check_box, "cell 1 2");
        hide_arrow_button_check_box.set_text("hide arrow button");
        panel5.add_to(hide_arrow_button_check_box, "cell 1 3");
        transparent_background_check_box.set_text("transparent background");
        panel5.add_to(transparent_background_check_box, "cell 1 4");
        this.add_to(panel5, "cell 5 13 2 10,grow");
        scroll_bar_label.set_text("JScrollBar:");
        this.add_to(scroll_bar_label, "cell 0 14");
        scroll_bar1.set_orientation(HORIZONTAL);
        this.add_to(scroll_bar1, "cell 1 14,growx");
        scroll_bar4.set_orientation(HORIZONTAL);
        scroll_bar4.set_enabled(false);
        this.add_to(scroll_bar4, "cell 1 15,growx");
        scroll_bar5.set_orientation(HORIZONTAL);
        scroll_bar5.put_client_property(SCROLL_BAR_SHOW_BUTTONS, true);
        this.add_to(scroll_bar5, "cell 1 16,growx");
        scroll_bar6.set_orientation(HORIZONTAL);
        scroll_bar6.set_enabled(false);
        scroll_bar6.put_client_property(SCROLL_BAR_SHOW_BUTTONS, true);
        this.add_to(scroll_bar6, "cell 1 17,growx");
        separator_label.set_text("JSeparator:");
        this.add_to(separator_label, "cell 0 18");
        this.add_to(separator1, "cell 1 18,growx");
        panel2.set_border(titled_border("TitledBorder"));
        panel2.set_opaque(false);
        panel2.set_layout(Some(FlowLayout::centered()));
        this.add_to(panel2, "cell 3 18,grow");
        slider_label.set_text("JSlider:");
        this.add_to(slider_label, "cell 0 19");
        slider1.set_value(30);
        this.add_to(slider1, "cell 1 19 3 1,growx");
        slider6.set_enabled(false);
        slider6.set_value(30);
        this.add_to(slider6, "cell 1 19 3 1");
        panel8.put_client_property("FlatLaf.internal.testing.ignore", true);
        panel8.set_layout(Some(MigLayout::new(
            "ltr,insets 0,hidemode 3",
            "[]",
            "[][][][]",
        )));
        panel6.set_border(titled_border("JSlider Control"));
        panel6.set_layout(Some(MigLayout::new(
            "ltr,insets 0,hidemode 3",
            "[]",
            "[]0[]0[]0[]",
        )));
        slider_paint_track_check_box.set_text("track");
        slider_paint_track_check_box.set_selected(true);
        panel6.add_to(slider_paint_track_check_box, "cell 0 0");
        slider_paint_ticks_check_box.set_text("ticks");
        panel6.add_to(*slider_paint_ticks_check_box, "cell 0 0");
        slider_paint_labels_check_box.set_text("labels");
        panel6.add_to(*slider_paint_labels_check_box, "cell 0 0");
        slider_inverted_check_box.set_text("inverted");
        panel6.add_to(slider_inverted_check_box, "cell 0 1");
        slider_snap_to_ticks_check_box.set_text("snap to ticks");
        panel6.add_to(slider_snap_to_ticks_check_box, "cell 0 1");
        major_tick_spacing_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(50, Some(0), Some(100), 5)));
        panel6.add_to(major_tick_spacing_spinner, "cell 0 2");
        slider_border_check_box.set_text("border");
        panel6.add_to(slider_border_check_box, "cell 0 2");
        minor_tick_spacing_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(10, Some(0), Some(100), 5)));
        panel6.add_to(minor_tick_spacing_spinner, "cell 0 3");
        slider_value_label.set_text("slider value");
        panel6.add_to(slider_value_label, "cell 0 3");
        panel8.add_to(panel6, "cell 0 0 1 2,grow");
        panel7.set_border(titled_border("JProgressBar Control"));
        panel7.set_layout(Some(MigLayout::new(
            "ltr,insets 0,hidemode 3",
            "[][fill]",
            "[]0[]",
        )));
        indeterminate_check_box.set_text("indeterminate");
        panel7.add_to(indeterminate_check_box, "cell 0 0");
        square_check_box.set_text("square");
        panel7.add_to(square_check_box, "cell 1 0");
        large_height_check_box.set_text("large height");
        panel7.add_to(large_height_check_box, "cell 0 1,aligny top,growy 0");
        panel8.add_to(panel7, "cell 0 2 1 2,grow");
        this.add_to(panel8, "cell 4 19 1 4");
        slider_label2.set_text("baseline");
        this.add_to(slider_label2, "cell 0 20,alignx right,growx 0");
        slider3.set_prop("minorTickSpacing", 10);
        slider3.set_prop("paintTicks", true);
        slider3.set_prop("majorTickSpacing", 50);
        slider3.set_prop("paintLabels", true);
        slider3.set_value(30);
        this.add_to(slider3, "cell 1 20 3 1,growx");
        slider5.set_prop("minorTickSpacing", 10);
        slider5.set_prop("paintTicks", true);
        slider5.set_prop("majorTickSpacing", 50);
        slider5.set_prop("paintLabels", true);
        slider5.set_enabled(false);
        slider5.set_value(30);
        this.add_to(slider5, "cell 1 20 3 1");
        progress_bar_label.set_text("JProgressBar:");
        this.add_to(progress_bar_label, "cell 0 21");
        progress_bar1.set_value(60);
        this.add_to(progress_bar1, "cell 1 21 3 1,growx");
        progress_bar2.set_prop("stringPainted", true);
        progress_bar2.set_value(60);
        this.add_to(progress_bar2, "cell 1 21 3 1,growx");
        tool_tip_label.set_text("JToolTip:");
        this.add_to(tool_tip_label, "cell 0 22");
        tool_tip1.set_prop("tipText", "Some text in tool tip.");
        this.add_to(tool_tip1, "cell 1 22 3 1");
        tool_tip2.set_prop("tipText", "Tool tip with\nmultiple\nlines.");
        this.add_to(tool_tip2, "cell 1 22 3 1");
        tool_bar_label.set_text("JToolBar:");
        this.add_to(tool_bar_label, "cell 0 23");
        button4.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        tool_bar1.add(button4);
        button6.set_icon(ui_manager::get_icon("Tree.openIcon"));
        tool_bar1.add(button6);
        tool_bar1.add_separator();
        button7.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        tool_bar1.add(button7);
        tool_bar1.add_separator();
        button8.set_text("Text");
        button8.set_icon(ui_manager::get_icon("Tree.expandedIcon"));
        tool_bar1.add(button8);
        toggle_button6.set_text("Toggle");
        toggle_button6.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        toggle_button6.set_selected(true);
        tool_bar1.add(toggle_button6);
        toggle_button15.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        toggle_button15.set_selected(true);
        tool_bar1.add(toggle_button15);
        toggle_button16.set_icon(ui_manager::get_icon("FileView.floppyDriveIcon"));
        toggle_button16.set_selected(true);
        tool_bar1.add(toggle_button16);
        toggle_button17.set_icon(ui_manager::get_icon("FileView.hardDriveIcon"));
        toggle_button17.set_selected(true);
        tool_bar1.add(toggle_button17);
        this.add_to(tool_bar1, "cell 1 23 6 1");
        label3.set_text("Square:");
        this.add_to(label3, "cell 1 23 6 1");
        button26.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        button26.put_client_property(BUTTON_TYPE, "square");
        tool_bar3.add(button26);
        button27.set_icon(ui_manager::get_icon("Tree.openIcon"));
        button27.put_client_property(BUTTON_TYPE, "square");
        tool_bar3.add(button27);
        toggle_button23.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        toggle_button23.set_selected(true);
        toggle_button23.put_client_property(BUTTON_TYPE, "square");
        tool_bar3.add(toggle_button23);
        toggle_button24.set_icon(ui_manager::get_icon("FileView.floppyDriveIcon"));
        toggle_button24.set_selected(true);
        toggle_button24.put_client_property(BUTTON_TYPE, "square");
        tool_bar3.add(toggle_button24);
        this.add_to(tool_bar3, "cell 1 23 6 1");
        label4.set_text("Round:");
        this.add_to(label4, "cell 1 23 6 1");
        button28.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        button28.put_client_property(BUTTON_TYPE, "roundRect");
        tool_bar4.add(button28);
        button29.set_icon(ui_manager::get_icon("Tree.openIcon"));
        button29.put_client_property(BUTTON_TYPE, "roundRect");
        tool_bar4.add(button29);
        toggle_button25.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        toggle_button25.set_selected(true);
        toggle_button25.put_client_property(BUTTON_TYPE, "roundRect");
        tool_bar4.add(toggle_button25);
        toggle_button26.set_icon(ui_manager::get_icon("FileView.floppyDriveIcon"));
        toggle_button26.set_selected(true);
        toggle_button26.put_client_property(BUTTON_TYPE, "roundRect");
        tool_bar4.add(toggle_button26);
        this.add_to(tool_bar4, "cell 1 23 6 1");
        label5.set_text("Group:");
        this.add_to(label5, "cell 1 23 6 1");
        toggle_button27.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        toggle_button27.set_selected(true);
        tool_bar5.add(toggle_button27);
        toggle_button28.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        tool_bar5.add(toggle_button28);
        tool_bar5.add_separator();
        toggle_button29.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        tool_bar5.add(toggle_button29);
        tool_bar5.add_separator();
        toggle_button30.set_icon(ui_manager::get_icon("FileView.floppyDriveIcon"));
        toggle_button30.set_selected(true);
        tool_bar5.add(toggle_button30);
        toggle_button31.set_icon(ui_manager::get_icon("FileView.floppyDriveIcon"));
        tool_bar5.add(toggle_button31);
        tool_bar5.add_separator();
        toggle_button32.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        tool_bar5.add(toggle_button32);
        this.add_to(tool_bar5, "cell 1 23 6 1");
        let button_group1 = ButtonGroup::new();
        button_group1.add(no_outline_radio_button);
        button_group1.add(error_outline_radio_button);
        button_group1.add(warning_outline_radio_button);
        button_group1.add(magenta_outline_radio_button);
        button_group1.add(magenta_cyan_outline_radio_button);
        let button_group2 = ButtonGroup::new();
        button_group2.add(toggle_button27);
        button_group2.add(toggle_button28);
        button_group2.add(toggle_button29);
        button_group2.add(toggle_button32);
        let button_group3 = ButtonGroup::new();
        button_group3.add(toggle_button30);
        button_group3.add(toggle_button31);
        Form {
            this,
            text_field1,
            slider2,
            slider4,
            progress_bar3,
            progress_bar4,
            button_type_combo_box,
            border_painted_check_box,
            round_rect_check_box,
            content_area_filled_check_box,
            no_outline_radio_button,
            error_outline_radio_button,
            warning_outline_radio_button,
            magenta_outline_radio_button,
            magenta_cyan_outline_radio_button,
            focus_painted_check_box,
            hide_arrow_button_check_box,
            transparent_background_check_box,
            slider1,
            slider6,
            slider_paint_track_check_box,
            slider_paint_ticks_check_box,
            slider_paint_labels_check_box,
            slider_inverted_check_box,
            slider_snap_to_ticks_check_box,
            major_tick_spacing_spinner,
            slider_border_check_box,
            minor_tick_spacing_spinner,
            slider_value_label,
            indeterminate_check_box,
            square_check_box,
            large_height_check_box,
            slider3,
            slider5,
            progress_bar1,
            progress_bar2,
        }
    }
}

pub struct FlatComponentsTest {
    form: Form,
}

impl Deref for FlatComponentsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatComponentsTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [button_type_combo_box] => button_type_changed);
        connect!(self, on_action, [border_painted_check_box] => border_painted_changed);
        connect!(self, on_action, [round_rect_check_box] => round_rect_changed);
        connect!(self, on_action, [content_area_filled_check_box] => content_area_filled_changed);
        connect!(self, on_action, [no_outline_radio_button, error_outline_radio_button, warning_outline_radio_button, magenta_outline_radio_button, magenta_cyan_outline_radio_button] => outline_changed);
        connect!(self, on_action, [focus_painted_check_box] => focus_painted_changed);
        connect!(self, on_action, [hide_arrow_button_check_box] => hide_arrow_button);
        connect!(self, on_action, [transparent_background_check_box] => transparent_background);
        connect!(self, on_action, [slider_paint_track_check_box] => slider_paint_track_changed);
        connect!(self, on_action, [slider_paint_ticks_check_box] => slider_paint_ticks_changed);
        connect!(self, on_action, [slider_paint_labels_check_box] => slider_paint_labels_changed);
        connect!(self, on_action, [slider_inverted_check_box] => slider_inverted_changed);
        connect!(self, on_action, [slider_snap_to_ticks_check_box] => slider_snap_to_ticks_changed);
        connect!(self, on_change, [major_tick_spacing_spinner] => major_thick_spacing_changed);
        connect!(self, on_action, [slider_border_check_box] => slider_border_changed);
        connect!(self, on_change, [minor_tick_spacing_spinner] => minor_thick_spacing_changed);
        connect!(self, on_action, [indeterminate_check_box] => indeterminate_progress);
        connect!(self, on_action, [square_check_box] => square_changed);
        connect!(self, on_action, [large_height_check_box] => large_height_changed);
        connect!(self, on_change, [slider3] => change_progress);
    }
}

impl FlatComponentsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatComponentsTest> {
        let t = Rc::new(FlatComponentsTest { form: Form::new(test_panel()) });
        t.connect();
        init_enum_combo_box(t.button_type_combo_box, &ButtonType::VALUES.iter().map(|v| v.as_str()).collect::<Vec<_>>(), true);
        for slider in t.all_sliders() {
            let label = t.slider_value_label;
            slider.on_change(move |c| label.set_text(&format!("{}  {}", c.value(), c.range().adjusting)));
        }
        let this = t.clone();
        on_update_ui(t.this, move || {
            if this.hide_arrow_button_check_box.is_selected() {
                let this = this.clone();
                invoke_later(move || this.hide_arrow_button());
            }
        });
        t
    }
    fn round_sliders(&self) -> [Component; 3] {
        [self.slider1, self.slider2, self.slider6]
    }
    fn directional_sliders(&self) -> [Component; 3] {
        [self.slider3, self.slider4, self.slider5]
    }
    fn all_sliders(&self) -> impl Iterator<Item = Component> {
        self.round_sliders().into_iter().chain(self.directional_sliders())
    }
    fn progress_bars(&self) -> [Component; 4] {
        [self.progress_bar1, self.progress_bar2, self.progress_bar3, self.progress_bar4]
    }
    fn change_progress(&self) {
        self.progress_bars().iter().for_each(|p| p.set_value(self.slider3.value()));
    }
    fn indeterminate_progress(&self) {
        let indeterminate = self.indeterminate_check_box.is_selected();
        self.progress_bars().iter().for_each(|p| p.set_prop("indeterminate", indeterminate));
    }
    fn square_changed(&self) {
        let square = self.square_check_box.is_selected();
        self.progress_bars().iter().for_each(|p| p.put_client_property(PROGRESS_BAR_SQUARE, square));
    }
    fn large_height_changed(&self) {
        let large_height = self.large_height_check_box.is_selected();
        self.progress_bars().iter().for_each(|p| p.put_client_property(PROGRESS_BAR_LARGE_HEIGHT, large_height));
    }
    fn border_painted_changed(&self) {
        let border_painted = self.border_painted_check_box.is_selected();
        for c in self.this.children() {
            if c.kind().is_button() || matches!(c.kind(), Kind::ProgressBar | Kind::ToolBar) {
                c.set_prop("borderPainted", border_painted);
            }
            if c.kind() == Kind::CheckBox {
                c.set_prop("borderPaintedFlat", border_painted);
            }
        }
    }
    fn set_button_props(&self, name: &str, value: bool) {
        self.this.children().iter().filter(|c| c.kind().is_button()).for_each(|c| c.set_prop(name, value));
    }
    fn content_area_filled_changed(&self) {
        self.set_button_props("contentAreaFilled", self.content_area_filled_check_box.is_selected());
    }
    fn focus_painted_changed(&self) {
        self.set_button_props("focusPainted", self.focus_painted_check_box.is_selected());
    }
    fn hide_arrow_button(&self) {
        let visible = !self.hide_arrow_button_check_box.is_selected();
        for c in self.this.children().into_iter().filter(|c| c.kind() == Kind::ComboBox) {
            if let Some(b) = c.child(0).filter(|b| b.kind().is_button()) {
                b.set_visible(visible);
            }
        }
    }
    fn transparent_background(&self) {
        let this = self.this;
        let transparent = self.transparent_background_check_box.is_selected();
        invoke_later(move || {
            let style = |s: &str| if transparent { Value::str(s) } else { Value::Null };
            update_components_recur(this, &mut |c, _| {
                match c.kind() {
                    Kind::ComboBox => c.put_client_property(STYLE, style("background: #0000; buttonBackground: #0000; buttonEditableBackground: #0000")),
                    Kind::Spinner => c.put_client_property(STYLE, style("background: #0000; buttonBackground: #0000")),
                    _ if transparent => c.set_background(Some(Color::from_argb(0))),
                    _ => c.set_background_ex(Some(Color::WHITE), true),
                }
                // if background color is transparent it is also required to make the component non-opaque
                if transparent {
                    install_opaque(c, false);
                }
            });
            if !transparent {
                this.update_component_tree_ui();
            }
        });
    }
    fn round_rect_changed(&self) {
        let round_rect = if self.round_rect_check_box.is_selected() { true.into() } else { Value::Null };
        self.this.children().iter().for_each(|c| c.put_client_property(COMPONENT_ROUND_RECT, round_rect.clone()));
    }
    fn button_type_changed(&self) {
        let button_type = selected_enum(self.button_type_combo_box).filter(|t| t != ButtonType::None.as_str());
        for c in self.this.children().iter().filter(|c| c.kind().is_button()) {
            c.put_client_property(BUTTON_TYPE, button_type.as_deref().map_or(Value::Null, Value::str));
        }
    }
    fn outline_changed(&self) {
        let outline = if self.error_outline_radio_button.is_selected() {
            Value::str(OUTLINE_ERROR)
        } else if self.warning_outline_radio_button.is_selected() {
            Value::str(OUTLINE_WARNING)
        } else if self.magenta_outline_radio_button.is_selected() {
            Color::MAGENTA.into()
        } else if self.magenta_cyan_outline_radio_button.is_selected() {
            Value::List(Rc::new(vec![Color::MAGENTA.into(), Color::CYAN.into()]))
        } else {
            Value::Null
        };
        update_components_recur(self.this, &mut |c, _| c.put_client_property(OUTLINE, outline.clone()));
        self.text_field1.request_focus();
    }
    fn slider_paint_track_changed(&self) {
        let paint_track = self.slider_paint_track_check_box.is_selected();
        self.all_sliders().for_each(|s| s.set_prop("paintTrack", paint_track));
    }
    /// Uses the state for all sliders. If indeterminate, then only for directional sliders.
    fn set_slider_props(&self, name: &str, state: State) {
        self.round_sliders().iter().for_each(|s| s.set_prop(name, state == State::Selected));
        self.directional_sliders().iter().for_each(|s| s.set_prop(name, state != State::Unselected));
    }
    fn slider_paint_ticks_changed(&self) {
        self.set_slider_props("paintTicks", self.slider_paint_ticks_check_box.state());
    }
    fn slider_paint_labels_changed(&self) {
        self.set_slider_props("paintLabels", self.slider_paint_labels_check_box.state());
    }
    fn slider_inverted_changed(&self) {
        let inverted = self.slider_inverted_check_box.is_selected();
        self.all_sliders().for_each(|s| s.set_prop("inverted", inverted));
    }
    fn slider_snap_to_ticks_changed(&self) {
        let snap_to_ticks = self.slider_snap_to_ticks_check_box.is_selected();
        self.all_sliders().for_each(|s| s.set_prop("snapToTicks", snap_to_ticks));
    }
    fn slider_border_changed(&self) {
        let border = if self.slider_border_check_box.is_selected() { Color::GREEN.into() } else { Value::Null };
        ui_manager::put("Slider.thumbBorderColor", border);
        self.all_sliders().for_each(|s| s.update_ui());
    }
    fn major_thick_spacing_changed(&self) {
        let spacing = self.major_tick_spacing_spinner.spinner_value().as_int().unwrap_or(0);
        for slider in self.directional_sliders() {
            slider.set_prop("majorTickSpacing", spacing);
            set_slider_labels(slider, create_standard_labels(slider, spacing));
        }
    }
    fn minor_thick_spacing_changed(&self) {
        let spacing = self.minor_tick_spacing_spinner.spinner_value().as_int().unwrap_or(0);
        self.directional_sliders().iter().for_each(|s| s.set_prop("minorTickSpacing", spacing));
    }
}

fn default_button() -> Component {
    let c = Component::button("");
    c.set_shown_as_default(true);
    c
}

/// Text area that looks like a label.
fn multi_line_label() -> Component {
    let c = Component::text_area("", 0, 0);
    c.set_editable(false);
    c.set_focusable(false);
    let update = move || {
        c.set_background_ex(ui_manager::get_color("Label.background"), true);
        c.set_foreground_ex(ui_manager::get_color("Label.foreground"), true);
        c.set_font_ex(ui_manager::get_font("Label.font"), true);
        c.set_border(None);
    };
    update();
    on_update_ui(c, update);
    c
}

/// Spinner without arrow buttons.
fn buttonless_spinner() -> Component {
    let c = Component::spinner(Rc::new(SpinnerNumberModel::default()));
    let remove_buttons = move || {
        for b in c.children().into_iter().filter(|b| b.kind().is_button()) {
            c.remove(b);
        }
    };
    remove_buttons();
    on_update_ui(c, remove_buttons);
    c
}

/// Tool bar that paints a pattern if its parent does it (see [`FlatTestFrame::is_paint_background_pattern`]).
/// Then it has another background to see which components paint background with color from parent.
fn test_tool_bar(parent: Component) -> Component {
    let c = Component::tool_bar(HORIZONTAL);
    parent.add_property_listener(Rc::new(move |p, name, _, _| {
        if name == "background" {
            let paint_pattern = p.background() == Some(Color::RED);
            c.set_background(paint_pattern.then_some(Color::ORANGE));
            if !paint_pattern {
                c.update_ui();
            }
        }
    }));
    c.set_painter(|g, c| {
        c.paint_ui(g);
        if c.is_opaque() && c.background() == Some(Color::ORANGE) {
            g.set_color(Color::BLUE);
            for y in (0..c.height()).step_by(2) {
                g.draw_line(0, y, c.width() - 1, y);
            }
        }
    });
    c
}
