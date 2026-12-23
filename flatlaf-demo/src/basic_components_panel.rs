use flatlaf::icons::FlatSearchIcon;

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub password_field1: Component,
    pub leading_icon_text_field: Component,
    pub trailing_icon_text_field: Component,
    pub icons_text_field: Component,
    pub comps_text_field: Component,
    pub clear_text_field: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label_label = Component::label("");
        let label1 = Component::label("");
        let label2 = Component::label("");
        let button_label = Component::label("");
        let button1 = Component::button("");
        let button2 = Component::button("");
        let button5 = Component::button("");
        let button6 = Component::button("");
        let button3 = Component::button("");
        let button4 = Component::button("");
        let button13 = Component::button("");
        let button14 = Component::button("");
        let button15 = Component::button("");
        let button16 = Component::button("");
        let check_box_label = Component::label("");
        let check_box1 = Component::check_box("");
        let check_box2 = Component::check_box("");
        let check_box3 = Component::check_box("");
        let check_box4 = Component::check_box("");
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
        let spinner_label = Component::label("");
        let spinner1 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner2 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let combo_box6 = Component::combo_box([] as [&str; 0]);
        let text_field_label = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let text_field2 = Component::text_field("", 0);
        let text_field3 = Component::text_field("", 0);
        let text_field4 = Component::text_field("", 0);
        let text_field6 = Component::text_field("", 0);
        let formatted_text_field_label = Component::label("");
        let formatted_text_field1 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field2 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field3 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field4 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field5 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let password_field_label = Component::label("");
        let password_field1 = Component::password_field("", 0);
        let password_field2 = Component::password_field("", 0);
        let password_field3 = Component::password_field("", 0);
        let password_field4 = Component::password_field("", 0);
        let password_field5 = Component::password_field("", 0);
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
        let hints_label = Component::label("");
        let error_hints_text_field = Component::text_field("", 0);
        let warning_hints_text_field = Component::text_field("", 0);
        let success_hints_text_field = Component::text_field("", 0);
        let icons_label = Component::label("");
        let leading_icon_text_field = Component::text_field("", 0);
        let trailing_icon_text_field = Component::text_field("", 0);
        let icons_text_field = Component::text_field("", 0);
        let comps_label = Component::label("");
        let comps_text_field = Component::text_field("", 0);
        let clear_text_field = Component::text_field("", 0);
        let fonts_label = Component::label("");
        let h00_label = Component::label("");
        let h0_label = Component::label("");
        let h1_label = Component::label("");
        let h2_label = Component::label("");
        let h3_label = Component::label("");
        let h4_label = Component::label("");
        let light_label = Component::label("");
        let semibold_label = Component::label("");
        let font_zoom_label = Component::label("");
        let large_label = Component::label("");
        let default_label = Component::label("");
        let medium_label = Component::label("");
        let small_label = Component::label("");
        let mini_label = Component::label("");
        let monospaced_label = Component::label("");
        let popup_menu1 = Component::new_popup_menu();
        let cut_menu_item = Component::menu_item("");
        let copy_menu_item = Component::menu_item("");
        let paste_menu_item = Component::menu_item("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[][sizegroup 1][sizegroup 1][sizegroup 1][][]",
            "[][][][][][][][][][][][]para[][][][]0[]",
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
        button_label.set_text("JButton:");
        this.add_to(button_label, "cell 0 1");
        button1.set_text("Enabled");
        button1.set_prop("displayedMnemonicIndex", 0);
        this.add_to(button1, "cell 1 1");
        button2.set_text("Disabled");
        button2.set_prop("displayedMnemonicIndex", 0);
        button2.set_enabled(false);
        this.add_to(button2, "cell 2 1");
        button5.set_text("Square");
        button5.put_client_property(BUTTON_TYPE, BUTTON_TYPE_SQUARE);
        this.add_to(button5, "cell 3 1");
        button6.set_text("Round");
        button6.put_client_property(BUTTON_TYPE, BUTTON_TYPE_ROUND_RECT);
        this.add_to(button6, "cell 4 1");
        button3.set_text("Help");
        button3.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        this.add_to(button3, "cell 4 1");
        button4.set_text("Help");
        button4.put_client_property(BUTTON_TYPE, BUTTON_TYPE_HELP);
        button4.set_enabled(false);
        this.add_to(button4, "cell 4 1");
        button13.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        this.add_to(button13, "cell 5 1");
        button14.set_text("...");
        this.add_to(button14, "cell 5 1");
        button15.set_text("\u{2026}");
        this.add_to(button15, "cell 5 1");
        button16.set_text("#");
        this.add_to(button16, "cell 5 1");
        check_box_label.set_text("JCheckBox");
        this.add_to(check_box_label, "cell 0 2");
        check_box1.set_text("Enabled");
        check_box1.set_mnemonic('A');
        this.add_to(check_box1, "cell 1 2");
        check_box2.set_text("Disabled");
        check_box2.set_enabled(false);
        check_box2.set_mnemonic('D');
        this.add_to(check_box2, "cell 2 2");
        check_box3.set_text("Selected");
        check_box3.set_selected(true);
        this.add_to(check_box3, "cell 3 2");
        check_box4.set_text("Selected disabled");
        check_box4.set_selected(true);
        check_box4.set_enabled(false);
        this.add_to(check_box4, "cell 4 2");
        radio_button_label.set_text("JRadioButton:");
        this.add_to(radio_button_label, "cell 0 3");
        radio_button1.set_text("Enabled");
        radio_button1.set_mnemonic('N');
        this.add_to(radio_button1, "cell 1 3");
        radio_button2.set_text("Disabled");
        radio_button2.set_enabled(false);
        radio_button2.set_mnemonic('S');
        this.add_to(radio_button2, "cell 2 3");
        radio_button3.set_text("Selected");
        radio_button3.set_selected(true);
        this.add_to(radio_button3, "cell 3 3");
        radio_button4.set_text("Selected disabled");
        radio_button4.set_selected(true);
        radio_button4.set_enabled(false);
        this.add_to(radio_button4, "cell 4 3");
        combo_box_label.set_text("JComboBox:");
        combo_box_label.set_mnemonic('C');
        combo_box_label.set_label_for(Some(combo_box1));
        this.add_to(combo_box_label, "cell 0 4");
        combo_box1.set_editable(true);
        combo_box1.set_combo_items(strings(&["Editable", "a", "bb", "ccc"]));
        this.add_to(combo_box1, "cell 1 4,growx");
        combo_box2.set_editable(true);
        combo_box2.set_enabled(false);
        combo_box2.set_combo_items(strings(&["Disabled", "a", "bb", "ccc"]));
        this.add_to(combo_box2, "cell 2 4,growx");
        combo_box3.set_combo_items(strings(&["Not editable", "a", "bb", "ccc"]));
        this.add_to(combo_box3, "cell 3 4,growx");
        combo_box4.set_combo_items(strings(&["Not editable disabled", "a", "bb", "ccc"]));
        combo_box4.set_enabled(false);
        this.add_to(combo_box4, "cell 4 4,growx");
        combo_box5.set_combo_items(strings(&["Wide popup if text is longer", "aa", "bbb", "cccc"]));
        this.add_to(combo_box5, "cell 5 4,growx,wmax 100");
        spinner_label.set_text("JSpinner:");
        spinner_label.set_label_for(Some(spinner1));
        spinner_label.set_mnemonic('S');
        this.add_to(spinner_label, "cell 0 5");
        this.add_to(spinner1, "cell 1 5,growx");
        spinner2.set_enabled(false);
        this.add_to(spinner2, "cell 2 5,growx");
        combo_box6.set_editable(true);
        combo_box6.put_client_property(PLACEHOLDER_TEXT, "Placeholder");
        this.add_to(combo_box6, "cell 5 5,growx");
        text_field_label.set_text("JTextField:");
        text_field_label.set_mnemonic('T');
        text_field_label.set_label_for(Some(text_field1));
        this.add_to(text_field_label, "cell 0 6");
        text_field1.set_text("Editable");
        text_field1.set_component_popup_menu(Some(popup_menu1));
        this.add_to(text_field1, "cell 1 6,growx");
        text_field2.set_text("Disabled");
        text_field2.set_enabled(false);
        this.add_to(text_field2, "cell 2 6,growx");
        text_field3.set_text("Not editable");
        text_field3.set_editable(false);
        this.add_to(text_field3, "cell 3 6,growx");
        text_field4.set_text("Not editable disabled");
        text_field4.set_enabled(false);
        text_field4.set_editable(false);
        this.add_to(text_field4, "cell 4 6,growx");
        text_field6.put_client_property(PLACEHOLDER_TEXT, "Placeholder");
        this.add_to(text_field6, "cell 5 6,growx");
        formatted_text_field_label.set_text("JFormattedTextField:");
        formatted_text_field_label.set_label_for(Some(formatted_text_field1));
        formatted_text_field_label.set_mnemonic('O');
        this.add_to(formatted_text_field_label, "cell 0 7");
        formatted_text_field1.set_text("Editable");
        formatted_text_field1.set_component_popup_menu(Some(popup_menu1));
        this.add_to(formatted_text_field1, "cell 1 7,growx");
        formatted_text_field2.set_text("Disabled");
        formatted_text_field2.set_enabled(false);
        this.add_to(formatted_text_field2, "cell 2 7,growx");
        formatted_text_field3.set_text("Not editable");
        formatted_text_field3.set_editable(false);
        this.add_to(formatted_text_field3, "cell 3 7,growx");
        formatted_text_field4.set_text("Not editable disabled");
        formatted_text_field4.set_enabled(false);
        formatted_text_field4.set_editable(false);
        this.add_to(formatted_text_field4, "cell 4 7,growx");
        formatted_text_field5.put_client_property(PLACEHOLDER_TEXT, "Placeholder");
        this.add_to(formatted_text_field5, "cell 5 7,growx");
        password_field_label.set_text("JPasswordField:");
        this.add_to(password_field_label, "cell 0 8");
        password_field1.set_text("Editable");
        this.add_to(password_field1, "cell 1 8,growx");
        password_field2.set_text("Disabled");
        password_field2.set_enabled(false);
        this.add_to(password_field2, "cell 2 8,growx");
        password_field3.set_text("Not editable");
        password_field3.set_editable(false);
        this.add_to(password_field3, "cell 3 8,growx");
        password_field4.set_text("Not editable disabled");
        password_field4.set_enabled(false);
        password_field4.set_editable(false);
        this.add_to(password_field4, "cell 4 8,growx");
        password_field5.put_client_property(PLACEHOLDER_TEXT, "Placeholder");
        this.add_to(password_field5, "cell 5 8,growx");
        text_area_label.set_text("JTextArea:");
        this.add_to(text_area_label, "cell 0 9");
        scroll_pane1.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane1.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_area1.set_text("Editable");
        text_area1.set_prop("rows", 2);
        scroll_pane1.set_viewport_view(Some(text_area1));
        this.add_to(scroll_pane1, "cell 1 9,growx");
        scroll_pane2.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane2.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_area2.set_text("Disabled");
        text_area2.set_prop("rows", 2);
        text_area2.set_enabled(false);
        scroll_pane2.set_viewport_view(Some(text_area2));
        this.add_to(scroll_pane2, "cell 2 9,growx");
        scroll_pane3.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane3.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_area3.set_text("Not editable");
        text_area3.set_prop("rows", 2);
        text_area3.set_editable(false);
        scroll_pane3.set_viewport_view(Some(text_area3));
        this.add_to(scroll_pane3, "cell 3 9,growx");
        scroll_pane4.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane4.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_area4.set_text("Not editable disabled");
        text_area4.set_prop("rows", 2);
        text_area4.set_editable(false);
        text_area4.set_enabled(false);
        scroll_pane4.set_viewport_view(Some(text_area4));
        this.add_to(scroll_pane4, "cell 4 9,growx");
        text_area5.set_prop("rows", 2);
        text_area5.set_text("No scroll pane");
        this.add_to(text_area5, "cell 5 9,growx");
        editor_pane_label.set_text("JEditorPane");
        this.add_to(editor_pane_label, "cell 0 10");
        scroll_pane5.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane5.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        editor_pane1.set_text("Editable");
        scroll_pane5.set_viewport_view(Some(editor_pane1));
        this.add_to(scroll_pane5, "cell 1 10,growx");
        scroll_pane6.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane6.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        editor_pane2.set_text("Disabled");
        editor_pane2.set_enabled(false);
        scroll_pane6.set_viewport_view(Some(editor_pane2));
        this.add_to(scroll_pane6, "cell 2 10,growx");
        scroll_pane7.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane7.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        editor_pane3.set_text("Not editable");
        editor_pane3.set_editable(false);
        scroll_pane7.set_viewport_view(Some(editor_pane3));
        this.add_to(scroll_pane7, "cell 3 10,growx");
        scroll_pane8.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane8.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        editor_pane4.set_text("Not editable disabled");
        editor_pane4.set_editable(false);
        editor_pane4.set_enabled(false);
        scroll_pane8.set_viewport_view(Some(editor_pane4));
        this.add_to(scroll_pane8, "cell 4 10,growx");
        editor_pane5.set_text("No scroll pane");
        this.add_to(editor_pane5, "cell 5 10,growx");
        text_pane_label.set_text("JTextPane:");
        this.add_to(text_pane_label, "cell 0 11");
        scroll_pane9.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane9.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_pane1.set_text("Editable");
        scroll_pane9.set_viewport_view(Some(text_pane1));
        this.add_to(scroll_pane9, "cell 1 11,growx");
        scroll_pane10.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane10.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_pane2.set_text("Disabled");
        text_pane2.set_enabled(false);
        scroll_pane10.set_viewport_view(Some(text_pane2));
        this.add_to(scroll_pane10, "cell 2 11,growx");
        scroll_pane11.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane11.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_pane3.set_text("Not editable");
        text_pane3.set_editable(false);
        scroll_pane11.set_viewport_view(Some(text_pane3));
        this.add_to(scroll_pane11, "cell 3 11,growx");
        scroll_pane12.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_NEVER);
        scroll_pane12.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_NEVER);
        text_pane4.set_text("Not editable disabled");
        text_pane4.set_editable(false);
        text_pane4.set_enabled(false);
        scroll_pane12.set_viewport_view(Some(text_pane4));
        this.add_to(scroll_pane12, "cell 4 11,growx");
        text_pane5.set_text("No scroll pane");
        this.add_to(text_pane5, "cell 5 11,growx");
        hints_label.set_text("Error/warning/success:");
        this.add_to(hints_label, "cell 0 12");
        error_hints_text_field.put_client_property(OUTLINE, OUTLINE_ERROR);
        this.add_to(error_hints_text_field, "cell 1 12,growx");
        warning_hints_text_field.put_client_property(OUTLINE, OUTLINE_WARNING);
        this.add_to(warning_hints_text_field, "cell 2 12,growx");
        success_hints_text_field.put_client_property(OUTLINE, "success");
        this.add_to(success_hints_text_field, "cell 3 12,growx");
        icons_label.set_text("Leading/trailing icons:");
        this.add_to(icons_label, "cell 0 13");
        this.add_to(leading_icon_text_field, "cell 1 13,growx");
        trailing_icon_text_field.set_text("text");
        this.add_to(trailing_icon_text_field, "cell 2 13,growx");
        icons_text_field.set_text("text");
        this.add_to(icons_text_field, "cell 3 13,growx");
        comps_label.set_text("Leading/trailing comp.:");
        this.add_to(comps_label, "cell 0 14");
        this.add_to(comps_text_field, "cell 1 14 2 1,growx");
        clear_text_field.set_text("clear me");
        this.add_to(clear_text_field, "cell 3 14,growx");
        fonts_label.set_text("Typography / Fonts:");
        this.add_to(fonts_label, "cell 0 15");
        h00_label.set_text("H00");
        h00_label.put_client_property(STYLE_CLASS, "h00");
        this.add_to(h00_label, "cell 1 15 5 1");
        h0_label.set_text("H0");
        h0_label.put_client_property(STYLE_CLASS, "h0");
        this.add_to(h0_label, "cell 1 15 5 1");
        h1_label.set_text("H1");
        h1_label.put_client_property(STYLE_CLASS, "h1");
        this.add_to(h1_label, "cell 1 15 5 1");
        h2_label.set_text("H2");
        h2_label.put_client_property(STYLE_CLASS, "h2");
        this.add_to(h2_label, "cell 1 15 5 1");
        h3_label.set_text("H3");
        h3_label.put_client_property(STYLE_CLASS, "h3");
        this.add_to(h3_label, "cell 1 15 5 1");
        h4_label.set_text("H4");
        h4_label.put_client_property(STYLE_CLASS, "h4");
        this.add_to(h4_label, "cell 1 15 5 1");
        light_label.set_text("light");
        light_label.put_client_property(STYLE, "font: 200% $light.font");
        this.add_to(light_label, "cell 1 15 5 1,gapx 30");
        semibold_label.set_text("semibold");
        semibold_label.put_client_property(STYLE, "font: 200% $semibold.font");
        this.add_to(semibold_label, "cell 1 15 5 1");
        font_zoom_label.set_text("(200%)");
        font_zoom_label.put_client_property(STYLE_CLASS, "small");
        font_zoom_label.set_enabled(false);
        this.add_to(font_zoom_label, "cell 1 15 5 1");
        large_label.set_text("large");
        large_label.put_client_property(STYLE_CLASS, "large");
        this.add_to(large_label, "cell 1 16 5 1");
        default_label.set_text("default");
        this.add_to(default_label, "cell 1 16 5 1");
        medium_label.set_text("medium");
        medium_label.put_client_property(STYLE_CLASS, "medium");
        this.add_to(medium_label, "cell 1 16 5 1");
        small_label.set_text("small");
        small_label.put_client_property(STYLE_CLASS, "small");
        this.add_to(small_label, "cell 1 16 5 1");
        mini_label.set_text("mini");
        mini_label.put_client_property(STYLE_CLASS, "mini");
        this.add_to(mini_label, "cell 1 16 5 1");
        monospaced_label.set_text("monospaced");
        monospaced_label.put_client_property(STYLE_CLASS, "monospaced");
        this.add_to(monospaced_label, "cell 1 16 5 1,gapx 30");
        cut_menu_item.set_text("Cut");
        cut_menu_item.set_mnemonic('C');
        popup_menu1.add(cut_menu_item);
        copy_menu_item.set_text("Copy");
        copy_menu_item.set_mnemonic('O');
        popup_menu1.add(copy_menu_item);
        paste_menu_item.set_text("Paste");
        paste_menu_item.set_mnemonic('P');
        text_action(cut_menu_item, Component::cut);
        text_action(copy_menu_item, Component::copy);
        text_action(paste_menu_item, Component::paste);
        popup_menu1.add(paste_menu_item);
        Form {
            this,
            password_field1,
            leading_icon_text_field,
            trailing_icon_text_field,
            icons_text_field,
            comps_text_field,
            clear_text_field,
        }
    }
}

pub struct BasicComponentsPanel {
    form: Form,
}

impl Deref for BasicComponentsPanel {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl BasicComponentsPanel {
    pub fn new() -> Rc<BasicComponentsPanel> {
        let t = BasicComponentsPanel { form: Form::new(Component::panel(FlowLayout::centered())) };

        // show reveal button for password field
        //   to enable this for all password fields use:
        //   ui_manager::put("PasswordField.showRevealButton", true);
        t.password_field1.put_client_property(STYLE, "showRevealButton: true");

        // add leading/trailing icons to text fields
        t.leading_icon_text_field.put_client_property(PLACEHOLDER_TEXT, "Search");
        t.leading_icon_text_field.put_client_property(TEXT_FIELD_LEADING_ICON, icon_value(Some(Rc::new(FlatSearchIcon::new(false)))));
        t.trailing_icon_text_field.put_client_property(TEXT_FIELD_TRAILING_ICON, icon_value(demo_icon("DataTables")));
        t.icons_text_field.put_client_property(TEXT_FIELD_LEADING_ICON, icon_value(demo_icon("user")));
        t.icons_text_field.put_client_property(TEXT_FIELD_TRAILING_ICON, icon_value(demo_icon("bookmarkGroup")));

        // search history button
        let search_history_button = Component::button("");
        search_history_button.set_icon(Some(Rc::new(FlatSearchIcon::with_history(true))));
        search_history_button.set_tooltip_text(Some("Search History"));
        search_history_button.on_action(|b| {
            let popup_menu = Component::new_popup_menu();
            popup_menu.add(Component::menu_item("(empty)"));
            popup_menu.show_popup(b, 0, b.height());
        });
        put_component(t.comps_text_field, TEXT_FIELD_LEADING_COMPONENT, search_history_button);

        // search toolbar
        let button = |icon: &str, tooltip: &str| {
            let b = Component::toggle_button("");
            b.set_icon(demo_icon(icon));
            b.set_prop("rolloverIcon", icon_value(demo_icon(&format!("{icon}Hovered"))));
            b.set_prop("selectedIcon", icon_value(demo_icon(&format!("{icon}Selected"))));
            b.set_tooltip_text(Some(tooltip));
            b
        };
        let search_toolbar = Component::tool_bar(HORIZONTAL);
        search_toolbar.add(button("matchCase", "Match Case"));
        search_toolbar.add(button("words", "Whole Words"));
        search_toolbar.add_separator();
        search_toolbar.add(button("regex", "Regular Expression"));
        put_component(t.comps_text_field, TEXT_FIELD_TRAILING_COMPONENT, search_toolbar);

        // show clear button (if text field is not empty)
        t.comps_text_field.put_client_property(TEXT_FIELD_SHOW_CLEAR_BUTTON, true);
        t.clear_text_field.put_client_property(TEXT_FIELD_SHOW_CLEAR_BUTTON, true);
        Rc::new(t)
    }
}
