//! Previews all components (port of `FlatThemePreviewAll`).

use std::cell::Cell;

use flatlaf::icons::FlatSearchIcon;
use flatlaf::swing::internal_frame;
use flatlaf::swing::scroll::NEVER;
use flatlaf::swing::table::{self, RowSorter};

use crate::prefs;
use crate::prelude::*;
use crate::test_states::*;
use crate::theme_preview::PreviewDefaults;

const KEY_ENABLED: &str = "preview.enabled";
const KEY_EDITABLE: &str = "preview.editable";
const KEY_FOCUSED: &str = "preview.focused";
const KEY_MENU_UNDERLINE_SELECTION: &str = "preview.menuUnderlineSelection";

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub enabled_check_box: Component,
    pub editable_check_box: Component,
    pub focused_check_box: Component,
    pub label1: Component,
    pub text_field1: Component,
    pub text_field2: Component,
    pub formatted_text_field1: Component,
    pub password_field1: Component,
    pub text_area1: Component,
    pub editor_pane1: Component,
    pub text_pane1: Component,
    pub menu_underline_selection_button: Component,
    pub menu2: Component,
    pub slider1: Component,
    pub slider3: Component,
    pub progress_bar1: Component,
    pub progress_bar2: Component,
    pub tool_bar1: Component,
    pub tabbed_pane1: Component,
    pub list1: Component,
    pub tree1: Component,
    pub table1: Component,
    pub desktop_pane1: Component,
    pub internal_frame1: Component,
    pub internal_frame2: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let h_spacer1 = Component::panel(BorderLayout::new(0, 0));
        let enabled_check_box = Component::check_box("");
        let editable_check_box = Component::check_box("");
        let focused_check_box = Component::check_box("");
        let label_label = Component::label("");
        let label1 = Component::label("");
        let flat_button1 = *FlatButton::new("");
        let button_label = Component::label("");
        let button1 = Component::button("");
        let test_default_button1 = test_default_button();
        let toggle_button_label = Component::label("");
        let toggle_button1 = Component::toggle_button("");
        let toggle_button3 = Component::toggle_button("");
        let check_box_label = Component::label("");
        let check_box1 = Component::check_box("");
        let check_box3 = Component::check_box("");
        let radio_button_label = Component::label("");
        let radio_button1 = Component::radio_button("");
        let radio_button3 = Component::radio_button("");
        let combo_box_label = Component::label("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let combo_box3 = Component::combo_box([] as [&str; 0]);
        let spinner_label = Component::label("");
        let spinner1 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let text_field_label = Component::label("");
        let text_field1 = *FlatTextField::new("", 0);
        let text_field2 = *FlatTextField::new("", 0);
        let formatted_text_field1 = formatted_text_field();
        let password_field1 = *FlatPasswordField::new("", 0);
        let text_area_label = Component::label("");
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let text_area1 = Component::text_area("", 0, 0);
        let scroll_pane5 = Component::new(Kind::ScrollPane);
        let editor_pane1 = Component::new(Kind::EditorPane);
        let scroll_pane9 = Component::new(Kind::ScrollPane);
        let text_pane1 = Component::new(Kind::TextPane);
        let menu_bar_label = Component::label("");
        let menu_underline_selection_button = *FlatToggleButton::new("");
        let menu_bar1 = Component::menu_bar();
        let menu2 = Component::menu("");
        let menu_item3 = Component::menu_item("");
        let menu_item4 = Component::menu_item("");
        let check_box_menu_item2 = Component::check_box_menu_item("", false);
        let check_box_menu_item3 = Component::check_box_menu_item("", false);
        let radio_button_menu_item4 = Component::radio_button_menu_item("", false);
        let radio_button_menu_item5 = Component::radio_button_menu_item("", false);
        let menu4 = Component::menu("");
        let menu_item6 = Component::menu_item("");
        let menu5 = Component::menu("");
        let menu_item7 = Component::menu_item("");
        let menu3 = Component::menu("");
        let menu_item5 = Component::menu_item("");
        let menu_item8 = Component::menu_item("");
        let menu_item9 = Component::menu_item("");
        let scroll_bar_label = Component::label("");
        let scroll_bar1 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar5 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let separator_label = Component::label("");
        let separator1 = Component::separator(HORIZONTAL);
        let slider_label = Component::label("");
        let slider1 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider3 = Component::slider(HORIZONTAL, 0, 100, 50);
        let progress_bar_label = Component::label("");
        let progress_bar1 = Component::progress_bar(HORIZONTAL, 0, 100);
        let progress_bar2 = Component::progress_bar(HORIZONTAL, 0, 100);
        let tool_tip_label = Component::label("");
        let tool_tip1 = Component::tooltip("");
        let tool_bar_label = Component::label("");
        let tool_bar1 = Component::tool_bar(HORIZONTAL);
        let button4 = Component::button("");
        let button6 = Component::button("");
        let button7 = Component::toggle_button("");
        let button8 = Component::toggle_button("");
        let button9 = Component::toggle_button("");
        let button10 = Component::toggle_button("");
        let tabbed_pane_label = Component::label("");
        let tabbed_pane1 = Component::tabbed_pane();
        let list_tree_label = Component::label("");
        let split_pane1 = Component::new(Kind::SplitPane);
        let scroll_pane2 = Component::new(Kind::ScrollPane);
        let list1 = Component::list(["Item 1", "Item 2", "Item 3"]);
        let scroll_pane3 = Component::new(Kind::ScrollPane);
        let tree1 = Component::tree(Rc::new(tree_model()));
        let table_label = Component::label("");
        let scroll_pane4 = Component::new(Kind::ScrollPane);
        let table1 = Component::table(Rc::new(table_model()));
        let internal_frame_label = Component::label("");
        let desktop_pane1 = Component::desktop_pane();
        let internal_frame1 = Component::internal_frame("", false, false, false, false);
        let internal_frame2 = Component::internal_frame("", false, false, false, false);
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[fill][60,sizegroup 1,fill][60,sizegroup 1,fill]",
            "[]para[][][][][][][][][][fill][][]4[][][]0[][]0[][][][][][][100,fill][grow]",
        )));
        this.add_to(h_spacer1, "cell 0 0 3 1,growx");
        enabled_check_box.set_text("Enabled");
        enabled_check_box.set_selected(true);
        this.add_to(enabled_check_box, "cell 0 0 3 1");
        editable_check_box.set_text("Editable");
        editable_check_box.set_selected(true);
        this.add_to(editable_check_box, "cell 0 0 3 1");
        focused_check_box.set_text("Focused");
        this.add_to(focused_check_box, "cell 0 0 3 1");
        label_label.set_text("JLabel:");
        this.add_to(label_label, "cell 0 1");
        label1.set_text("Some Text");
        label1.put_client_property(STYLE_CLASS, "flatlaf-preview-label");
        this.add_to(label1, "cell 1 1 2 1");
        flat_button1.set_text("Help");
        flat_button1.put_client_property(BUTTON_TYPE, "help");
        flat_button1.set_visible(false);
        this.add_to(flat_button1, "cell 1 1,alignx right,growx 0");
        button_label.set_text("JButton:");
        this.add_to(button_label, "cell 0 2");
        button1.set_text("OK");
        button1.put_client_property(STYLE_CLASS, "flatlaf-preview-button");
        this.add_to(button1, "cell 1 2");
        test_default_button1.set_text("Default");
        test_default_button1.put_client_property(STYLE_CLASS, "flatlaf-preview-button");
        this.add_to(test_default_button1, "cell 2 2");
        toggle_button_label.set_text("JToggleButton:");
        this.add_to(toggle_button_label, "cell 0 3");
        toggle_button1.set_text("Unselected");
        toggle_button1.put_client_property(STYLE_CLASS, "flatlaf-preview-togglebutton");
        this.add_to(toggle_button1, "cell 1 3");
        toggle_button3.set_text("Selected");
        toggle_button3.set_selected(true);
        toggle_button3.put_client_property(STYLE_CLASS, "flatlaf-preview-togglebutton");
        this.add_to(toggle_button3, "cell 2 3");
        check_box_label.set_text("JCheckBox");
        this.add_to(check_box_label, "cell 0 4");
        check_box1.set_text("Unselected");
        check_box1.put_client_property(STYLE_CLASS, "flatlaf-preview-checkbox");
        this.add_to(check_box1, "cell 1 4,alignx left,growx 0");
        check_box3.set_text("Selected");
        check_box3.set_selected(true);
        check_box3.put_client_property(STYLE_CLASS, "flatlaf-preview-checkbox");
        this.add_to(check_box3, "cell 2 4,alignx left,growx 0");
        radio_button_label.set_text("JRadioButton:");
        this.add_to(radio_button_label, "cell 0 5");
        radio_button1.set_text("Unselected");
        radio_button1.put_client_property(STYLE_CLASS, "flatlaf-preview-radiobutton");
        this.add_to(radio_button1, "cell 1 5,alignx left,growx 0");
        radio_button3.set_text("Selected");
        radio_button3.set_selected(true);
        radio_button3.put_client_property(STYLE_CLASS, "flatlaf-preview-radiobutton");
        this.add_to(radio_button3, "cell 2 5,alignx left,growx 0");
        combo_box_label.set_text("JComboBox:");
        this.add_to(combo_box_label, "cell 0 6");
        combo_box1.set_editable(true);
        combo_box1.set_combo_items(strings(&["Editable", "a", "bb", "ccc", "dd", "e", "ff", "ggg", "hh", "i", "jj", "kkk"]));
        combo_box1.set_prop("maximumRowCount", 6);
        combo_box1.put_client_property(PLACEHOLDER_TEXT, "placeholder text");
        combo_box1.put_client_property(STYLE_CLASS, "flatlaf-preview-combobox");
        this.add_to(combo_box1, "cell 1 6");
        combo_box3.set_combo_items(strings(&["Not edit", "a", "bb", "ccc", "dd", "e"]));
        combo_box3.set_prop("maximumRowCount", 6);
        combo_box3.put_client_property(STYLE_CLASS, "flatlaf-preview-combobox");
        this.add_to(combo_box3, "cell 2 6");
        spinner_label.set_text("JSpinner:");
        this.add_to(spinner_label, "cell 0 7");
        spinner1.put_client_property(STYLE_CLASS, "flatlaf-preview-spinner");
        this.add_to(spinner1, "cell 1 7 2 1");
        text_field_label.set_text("<html>JTextField:<br>JFormattedTextF.:<br>JPasswordField:</html>");
        this.add_to(text_field_label, "cell 0 8 1 2");
        text_field1.set_text("Some Text");
        text_field1.put_client_property(PLACEHOLDER_TEXT, "placeholder text");
        text_field1.put_client_property(STYLE_CLASS, "flatlaf-preview-textfield");
        this.add_to(text_field1, "cell 1 8");
        text_field2.set_text("Txt");
        text_field2.put_client_property(STYLE_CLASS, "flatlaf-preview-textfield");
        this.add_to(text_field2, "cell 2 8");
        formatted_text_field1.set_text("Some Text");
        formatted_text_field1.put_client_property(PLACEHOLDER_TEXT, "placeholder text");
        formatted_text_field1.put_client_property(STYLE_CLASS, "flatlaf-preview-formattedtextfield");
        this.add_to(formatted_text_field1, "cell 1 9");
        password_field1.set_text("Some Text");
        password_field1.put_client_property(PLACEHOLDER_TEXT, "placeholder text");
        password_field1.put_client_property(STYLE_CLASS, "flatlaf-preview-passwordfield");
        password_field1.put_client_property(TEXT_FIELD_SHOW_CLEAR_BUTTON, true);
        this.add_to(password_field1, "cell 2 9");
        text_area_label.set_text("<html>JTextArea:<br>JEditorPane:<br>JTextPane:</html>");
        this.add_to(text_area_label, "cell 0 10");
        scroll_pane1.set_prop("verticalScrollBarPolicy", NEVER);
        scroll_pane1.set_prop("horizontalScrollBarPolicy", NEVER);
        text_area1.set_text("Text");
        text_area1.set_prop("rows", 2);
        text_area1.put_client_property(STYLE_CLASS, "flatlaf-preview-textarea");
        scroll_pane1.set_viewport_view(Some(text_area1));
        this.add_to(scroll_pane1, "cell 1 10 2 1,width 40");
        scroll_pane5.set_prop("verticalScrollBarPolicy", NEVER);
        scroll_pane5.set_prop("horizontalScrollBarPolicy", NEVER);
        editor_pane1.set_text("Text");
        editor_pane1.put_client_property(STYLE_CLASS, "flatlaf-preview-editorpane");
        scroll_pane5.set_viewport_view(Some(editor_pane1));
        this.add_to(scroll_pane5, "cell 1 10 2 1,width 40");
        scroll_pane9.set_prop("verticalScrollBarPolicy", NEVER);
        scroll_pane9.set_prop("horizontalScrollBarPolicy", NEVER);
        text_pane1.set_text("Text");
        text_pane1.put_client_property(STYLE_CLASS, "flatlaf-preview-textpane");
        scroll_pane9.set_viewport_view(Some(text_pane1));
        this.add_to(scroll_pane9, "cell 1 10 2 1,width 40");
        menu_bar_label.set_text("JMenuBar:");
        this.add_to(menu_bar_label, "cell 0 11");
        menu_underline_selection_button.set_text("_");
        menu_underline_selection_button.put_client_property(BUTTON_TYPE, "toolBarButton");
        menu_underline_selection_button.set_tooltip_text(Some("menu underline selection"));
        menu_underline_selection_button.set_focusable(false);
        menu_underline_selection_button.put_client_property(STYLE_CLASS, "small");
        this.add_to(menu_underline_selection_button, "cell 0 11");
        menu_bar1.put_client_property(STYLE_CLASS, "flatlaf-preview-menubar");
        menu2.set_text("JMenu");
        menu2.put_client_property(STYLE_CLASS, "flatlaf-preview-menu");
        menu_item3.set_text("JMenuItem");
        menu_item3.put_client_property(STYLE_CLASS, "flatlaf-preview-menuitem");
        menu2.add(menu_item3);
        menu_item4.set_text("JMenuItem");
        menu_item4.put_client_property(STYLE_CLASS, "flatlaf-preview-menuitem");
        menu2.add(menu_item4);
        menu2.add_separator();
        check_box_menu_item2.set_text("JCheckBoxMenuItem");
        check_box_menu_item2.set_selected(true);
        check_box_menu_item2.put_client_property(STYLE_CLASS, "flatlaf-preview-checkboxmenuitem");
        menu2.add(check_box_menu_item2);
        check_box_menu_item3.set_text("JCheckBoxMenuItem");
        check_box_menu_item3.put_client_property(STYLE_CLASS, "flatlaf-preview-checkboxmenuitem");
        menu2.add(check_box_menu_item3);
        menu2.add_separator();
        radio_button_menu_item4.set_text("JRadioButtonMenuItem");
        radio_button_menu_item4.set_selected(true);
        radio_button_menu_item4.put_client_property(STYLE_CLASS, "flatlaf-preview-radiobuttonmenuitem");
        menu2.add(radio_button_menu_item4);
        radio_button_menu_item5.set_text("JRadioButtonMenuItem");
        radio_button_menu_item5.put_client_property(STYLE_CLASS, "flatlaf-preview-radiobuttonmenuitem");
        menu2.add(radio_button_menu_item5);
        menu2.add_separator();
        menu4.set_text("JMenu");
        menu4.put_client_property(STYLE_CLASS, "flatlaf-preview-menu");
        menu_item6.set_text("JMenuItem");
        menu_item6.put_client_property(STYLE_CLASS, "flatlaf-preview-menuitem");
        menu4.add(menu_item6);
        menu2.add(menu4);
        menu5.set_text("JMenu");
        menu5.put_client_property(STYLE_CLASS, "flatlaf-preview-menu");
        menu_item7.set_text("JMenuItem");
        menu_item7.put_client_property(STYLE_CLASS, "flatlaf-preview-menuitem");
        menu5.add(menu_item7);
        menu2.add(menu5);
        menu_bar1.add(menu2);
        menu3.set_text("JMenu");
        menu3.put_client_property(STYLE_CLASS, "flatlaf-preview-menu");
        menu_item5.set_text("JMenuItem");
        menu_item5.set_accelerator("shift alt ctrl P");
        menu_item5.put_client_property(STYLE_CLASS, "flatlaf-preview-menuitem");
        menu3.add(menu_item5);
        menu_item8.set_text("JMenuItem");
        menu_item8.put_client_property(STYLE_CLASS, "flatlaf-preview-menuitem");
        menu3.add(menu_item8);
        menu_item9.set_text("JMenuItem");
        menu_item9.put_client_property(STYLE_CLASS, "flatlaf-preview-menuitem");
        menu3.add(menu_item9);
        menu_bar1.add(menu3);
        this.add_to(menu_bar1, "cell 1 11 2 1");
        scroll_bar_label.set_text("JScrollBar:");
        this.add_to(scroll_bar_label, "cell 0 12 1 2,aligny top,growy 0");
        scroll_bar1.set_orientation(HORIZONTAL);
        scroll_bar1.put_client_property(STYLE_CLASS, "flatlaf-preview-scrollbar");
        scroll_bar1.set_extent(50);
        this.add_to(scroll_bar1, "cell 1 12 2 1");
        scroll_bar5.set_orientation(HORIZONTAL);
        scroll_bar5.put_client_property(SCROLL_BAR_SHOW_BUTTONS, true);
        scroll_bar5.put_client_property(STYLE_CLASS, "flatlaf-preview-scrollbar");
        scroll_bar5.set_extent(50);
        this.add_to(scroll_bar5, "cell 1 13 2 1");
        separator_label.set_text("JSeparator:");
        this.add_to(separator_label, "cell 0 14");
        separator1.put_client_property(STYLE_CLASS, "flatlaf-preview-separator");
        this.add_to(separator1, "cell 1 14 2 1");
        slider_label.set_text("JSlider:");
        this.add_to(slider_label, "cell 0 15");
        slider1.put_client_property(STYLE_CLASS, "flatlaf-preview-slider");
        this.add_to(slider1, "cell 1 15 2 1,width 100");
        slider3.set_prop("minorTickSpacing", 10);
        slider3.set_prop("paintTicks", true);
        slider3.set_prop("majorTickSpacing", 50);
        slider3.set_prop("paintLabels", true);
        slider3.put_client_property(STYLE_CLASS, "flatlaf-preview-slider");
        this.add_to(slider3, "cell 1 16 2 1,width 100");
        progress_bar_label.set_text("JProgressBar:");
        this.add_to(progress_bar_label, "cell 0 17");
        progress_bar1.set_value(50);
        progress_bar1.put_client_property(STYLE_CLASS, "flatlaf-preview-progressbar");
        this.add_to(progress_bar1, "cell 1 17 2 1");
        progress_bar2.set_value(50);
        progress_bar2.set_prop("stringPainted", true);
        progress_bar2.put_client_property(STYLE_CLASS, "flatlaf-preview-progressbar");
        this.add_to(progress_bar2, "cell 1 18 2 1");
        tool_tip_label.set_text("JToolTip:");
        this.add_to(tool_tip_label, "cell 0 19");
        tool_tip1.set_prop("tipText", "Some text in tool tip.");
        tool_tip1.put_client_property(STYLE_CLASS, "flatlaf-preview-tooltip");
        this.add_to(tool_tip1, "cell 1 19 2 1,alignx left,growx 0");
        tool_bar_label.set_text("JToolBar:");
        this.add_to(tool_bar_label, "cell 0 20");
        tool_bar1.put_client_property(STYLE_CLASS, "flatlaf-preview-toolbar");
        button4.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        button4.put_client_property(STYLE_CLASS, "flatlaf-preview-toolbar-button");
        tool_bar1.add(button4);
        button6.set_icon(ui_manager::get_icon("Tree.openIcon"));
        button6.put_client_property(STYLE_CLASS, "flatlaf-preview-toolbar-button");
        tool_bar1.add(button6);
        tool_bar1.add_separator();
        button7.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        button7.put_client_property(STYLE_CLASS, "flatlaf-preview-toolbar-togglebutton");
        tool_bar1.add(button7);
        button8.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        button8.put_client_property(STYLE_CLASS, "flatlaf-preview-toolbar-togglebutton");
        tool_bar1.add(button8);
        button9.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        button9.set_selected(true);
        button9.put_client_property(STYLE_CLASS, "flatlaf-preview-toolbar-togglebutton");
        tool_bar1.add(button9);
        button10.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        button10.set_selected(true);
        button10.put_client_property(STYLE_CLASS, "flatlaf-preview-toolbar-togglebutton");
        tool_bar1.add(button10);
        this.add_to(tool_bar1, "cell 1 20 2 1");
        tabbed_pane_label.set_text("JTabbedPane:");
        this.add_to(tabbed_pane_label, "cell 0 21");
        tabbed_pane1.put_client_property(STYLE_CLASS, "flatlaf-preview-tabbedpane");
        this.add_to(tabbed_pane1, "cell 1 21 2 1");
        list_tree_label.set_text("<html>JList / JTree:<br>JSplitPane:</html>");
        this.add_to(list_tree_label, "cell 0 22,aligny top,growy 0");
        split_pane1.set_resize_weight(0.5);
        split_pane1.put_client_property(STYLE_CLASS, "flatlaf-preview-splitpane");
        scroll_pane2.set_preferred_size(Some(Dimension::new(50, 50)));
        list1.put_client_property(STYLE_CLASS, "flatlaf-preview-list");
        scroll_pane2.set_viewport_view(Some(list1));
        split_pane1.set_left_component(Some(scroll_pane2));
        scroll_pane3.set_prop("horizontalScrollBarPolicy", NEVER);
        scroll_pane3.set_preferred_size(Some(Dimension::new(50, 50)));
        tree1.put_client_property(STYLE_CLASS, "flatlaf-preview-tree");
        scroll_pane3.set_viewport_view(Some(tree1));
        split_pane1.set_right_component(Some(scroll_pane3));
        this.add_to(split_pane1, "cell 1 22 2 1,height 50");
        table_label.set_text("JTable:");
        this.add_to(table_label, "cell 0 23");
        table1.put_client_property(STYLE_CLASS, "flatlaf-preview-table");
        scroll_pane4.set_viewport_view(Some(table1));
        this.add_to(scroll_pane4, "cell 1 23 2 1,width 100,height 70");
        internal_frame_label.set_text("<html>JDesktopPane:<br>JInternalFrame:</html>");
        this.add_to(internal_frame_label, "cell 0 24,aligny top,growy 0");
        desktop_pane1.put_client_property(STYLE_CLASS, "flatlaf-preview-desktoppane");
        internal_frame1.set_visible(true);
        internal_frame1.set_prop("title", "Active");
        internal_frame1.set_prop("closable", true);
        internal_frame1.set_prop("maximizable", true);
        internal_frame1.set_prop("iconable", true);
        internal_frame1.set_prop("resizable", true);
        internal_frame1.put_client_property(STYLE_CLASS, "flatlaf-preview-internalframe");
        desktop_pane1.add(internal_frame1);
        internal_frame2.set_visible(true);
        internal_frame2.set_prop("closable", true);
        internal_frame2.set_prop("iconable", true);
        internal_frame2.set_prop("maximizable", true);
        internal_frame2.set_prop("resizable", true);
        internal_frame2.set_prop("title", "Inactive");
        internal_frame2.put_client_property(STYLE_CLASS, "flatlaf-preview-internalframe");
        desktop_pane1.add(internal_frame2);
        this.add_to(desktop_pane1, "cell 1 24 2 1");
        let button_group1 = ButtonGroup::new();
        button_group1.add(radio_button1);
        button_group1.add(radio_button3);
        let button_group2 = ButtonGroup::new();
        button_group2.add(radio_button_menu_item4);
        button_group2.add(radio_button_menu_item5);
        let button_group3 = ButtonGroup::new();
        button_group3.add(button7);
        button_group3.add(button8);
        button_group3.add(button9);
        Form {
            this,
            enabled_check_box,
            editable_check_box,
            focused_check_box,
            label1,
            text_field1,
            text_field2,
            formatted_text_field1,
            password_field1,
            text_area1,
            editor_pane1,
            text_pane1,
            menu_underline_selection_button,
            menu2,
            slider1,
            slider3,
            progress_bar1,
            progress_bar2,
            tool_bar1,
            tabbed_pane1,
            list1,
            tree1,
            table1,
            desktop_pane1,
            internal_frame1,
            internal_frame2,
        }
    }
}

pub struct FlatThemePreviewAll {
    form: Form,
    defaults: Rc<PreviewDefaults>,
}

impl Deref for FlatThemePreviewAll {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatThemePreviewAll {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [enabled_check_box] => enabled_changed);
        connect!(self, on_action, [editable_check_box] => editable_changed);
        connect!(self, on_action, [focused_check_box] => focused_changed);
        connect!(self, on_action, [menu_underline_selection_button] => menu_underline_selection_changed);
        connect!(self, on_change, [slider3] => change_progress);
    }
}

fn table_model() -> DefaultTableModel {
    DefaultTableModel::new(&["Column 1", "Column 2"], vec![strings(&["Item 1a", "Item 2a"]), strings(&["Item 1b", "Item 2b"])])
}

fn tree_model() -> DefaultTreeModel {
    let m = DefaultTreeModel::new("Item 1");
    m.add(0, "Item 2");
    let n = m.add(0, "Item 3");
    m.add(n, "Item 4");
    m.add(n, "Item 5");
    m
}

/// Toggle button with different icons for each state.
fn toolbar_toggle_button(name: &str, tooltip: &str) -> Component {
    let icon = |suffix: &str| icon_value(svg_icon(&format!("com/formdev/flatlaf/themeeditor/icons/preview/{name}{suffix}.svg")));
    let b = Component::toggle_button("");
    b.set_prop("icon", icon(""));
    b.set_prop("rolloverIcon", icon("Hovered"));
    b.set_prop("selectedIcon", icon("Selected"));
    b.set_tooltip_text(Some(tooltip));
    b
}

/// Component in a scroll pane or the component itself.
fn view(c: Component) -> Option<Component> {
    if c.kind() == Kind::ScrollPane {
        c.view()
    } else {
        Some(c)
    }
}

/// Places the internal frames below each other as soon as the size of the desktop pane is known.
struct FrameLayout {
    frames: [Component; 2],
    placed: Cell<bool>,
}

impl flatlaf::ui::LayoutManager for FrameLayout {
    fn preferred_layout_size(&self, _: Component) -> Dimension {
        Dimension::new(0, 0)
    }
    fn layout_container(&self, desktop: Component) {
        let (w, h) = (desktop.width(), desktop.height() / 2);
        if w > 0 && h > 0 && !self.placed.replace(true) {
            for (i, f) in self.frames.iter().enumerate() {
                f.set_bounds_xywh(0, h * i as i32, w, h);
            }
            // frames can be selected only if they are showing
            let f = self.frames[0];
            invoke_later(move || {
                if f.is_alive() {
                    internal_frame::set_selected(f, true);
                }
            });
        }
    }
}

impl FlatThemePreviewAll {
    pub fn new(defaults: &Rc<PreviewDefaults>) -> Rc<FlatThemePreviewAll> {
        let t = Rc::new(FlatThemePreviewAll { form: Form::new(Component::panel(BorderLayout::new(0, 0))), defaults: defaults.clone() });
        t.connect();

        let search_button = Component::button("");
        search_button.set_icon(Some(Rc::new(FlatSearchIcon::with_history(true))));
        t.text_field2.put_client_property(TEXT_FIELD_LEADING_COMPONENT, Value::Object(Rc::new(search_button)));

        // search toolbar
        let words_button = toolbar_toggle_button("words", "Whole Words");
        let regex_button = toolbar_toggle_button("regex", "Regular Expression");
        regex_button.set_selected(true);
        let search_toolbar = Component::tool_bar(HORIZONTAL);
        search_toolbar.add(words_button);
        search_toolbar.add_separator();
        search_toolbar.add(regex_button);
        t.text_field2.put_client_property(TEXT_FIELD_TRAILING_COMPONENT, Value::Object(Rc::new(search_toolbar)));

        t.tabbed_pane1.set_tab_layout_policy(SCROLL_TAB_LAYOUT);
        for i in 1..=8 {
            t.tabbed_pane1.insert_tab(i - 1, Tab::without_component(&format!("Tab {i}")));
        }

        t.list1.set_selected_index(Some(1));
        t.tree1.set_selected_rows(1, 1);
        t.table1.set_row_sorter(Some(Rc::new(RowSorter::new())));
        table::toggle_sort_order(t.table1, 0);
        table::change_selection(t.table1, 1, 0, false, false);

        for f in [t.internal_frame1, t.internal_frame2] {
            internal_frame::set_close_operation(f, internal_frame::CloseOperation::Hide);
        }
        t.desktop_pane1.set_layout(Some(Rc::new(FrameLayout { frames: [t.internal_frame1, t.internal_frame2], placed: Cell::new(false) })));
        t
    }

    pub fn activated(&self) {
        let state = prefs::state();
        for (c, key, default, changed) in [
            (self.enabled_check_box, KEY_ENABLED, true, Self::enabled_changed as fn(&Self)),
            (self.editable_check_box, KEY_EDITABLE, true, Self::editable_changed),
            (self.focused_check_box, KEY_FOCUSED, false, Self::focused_changed),
            (self.menu_underline_selection_button, KEY_MENU_UNDERLINE_SELECTION, false, Self::menu_underline_selection_changed),
        ] {
            let v = state.get_bool(key, default);
            if v != c.is_selected() {
                c.set_selected(v);
                changed(self);
            }
        }
    }

    fn enabled_changed(&self) {
        let enabled = self.enabled_check_box.is_selected();

        // disable "focused" checkbox because disabled components are not focusable
        self.focused_check_box.set_enabled(enabled);
        if self.focused_check_box.is_selected() {
            self.focused_changed();
        }

        self.defaults.run(&mut || self.enable_disable(self.this, enabled));
        prefs::put_bool(KEY_ENABLED, enabled, true);
    }

    fn enable_disable(&self, c: Component, enabled: bool) {
        let Some(c) = view(c).filter(|c| c.kind() != Kind::Label || *c == self.label1) else { return };

        // enable/disable component
        if !self.is_control_component(c) && c != self.menu2 {
            c.set_enabled(enabled);
        }

        // enable/disable children
        for ch in self.children_of(c) {
            self.enable_disable(ch, enabled);
        }
        if c.kind() == Kind::Menu {
            for ch in c.popup_menu().children() {
                self.enable_disable(ch, enabled);
            }
        }
    }

    fn children_of(&self, c: Component) -> Vec<Component> {
        match c.kind() {
            Kind::Panel | Kind::ToolBar | Kind::MenuBar => c.children(),
            Kind::SplitPane => [c.left_component(), c.right_component()].into_iter().flatten().collect(),
            _ => Vec::new(),
        }
    }

    fn editable_changed(&self) {
        let editable = self.editable_check_box.is_selected();
        self.defaults.run(&mut || {
            for c in [self.text_field1, self.text_field2, self.formatted_text_field1, self.password_field1, self.text_area1, self.editor_pane1, self.text_pane1] {
                c.set_editable(editable);
            }
        });
        prefs::put_bool(KEY_EDITABLE, editable, true);
    }

    fn focused_changed(&self) {
        let focused = self.focused_check_box.is_selected();
        self.focus_component(self.this, focused && self.enabled_check_box.is_selected());
        self.this.repaint();
        prefs::put_bool(KEY_FOCUSED, focused, false);
    }

    fn focus_component(&self, c: Component, focused: bool) {
        let Some(c) = view(c) else { return };

        // focus component
        if !self.is_control_component(c) {
            if focused {
                c.set_state_focused(true);
            } else {
                c.put_client_property(COMPONENT_FOCUS_OWNER, Value::Null);
            }
        }

        // focus children
        if c.kind() != Kind::MenuBar {
            for ch in self.children_of(c) {
                self.focus_component(ch, focused);
            }
        }
    }

    fn is_control_component(&self, c: Component) -> bool {
        [self.enabled_check_box, self.editable_check_box, self.focused_check_box, self.menu_underline_selection_button].contains(&c)
    }

    fn menu_underline_selection_changed(&self) {
        let underline = self.menu_underline_selection_button.is_selected();
        ui_manager::put("MenuItem.selectionType", underline.then_some("underline"));
        prefs::put_bool(KEY_MENU_UNDERLINE_SELECTION, underline, false);
    }

    fn change_progress(&self) {
        let value = self.slider3.value();
        self.progress_bar1.set_value(value);
        self.progress_bar2.set_value(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax_text_area::FlatSyntaxTextArea;

    fn find(c: Component, kind: Kind) -> Component {
        fn f(c: Component, kind: Kind) -> Option<Component> {
            c.children().into_iter().find_map(|c| if c.kind() == kind { Some(c) } else { f(c, kind) })
        }
        f(c, kind).unwrap()
    }

    #[test]
    fn states() {
        crate::resources::install();
        flatlaf::laf::themes::FlatLightLaf::setup();
        let t = FlatSyntaxTextArea::new();
        let p = FlatThemePreviewAll::new(&PreviewDefaults::new(t.support().clone()));
        let w = window::frame("");
        window::content_pane(w).add_to(p.this, BORDER_CENTER);
        w.set_size(400, 1300);
        window::show(w);
        w.validate();
        flatlaf::ui::timer::run_due(std::time::Instant::now());

        // only first internal frame is selected
        let colors = [p.internal_frame1, p.internal_frame2].map(|f| find(f, Kind::Label).foreground());
        assert_eq!(colors, ["InternalFrame.activeTitleForeground", "InternalFrame.inactiveTitleForeground"].map(ui_manager::get_color));
        assert_ne!(colors[0], colors[1]);

        // enabled
        p.enabled_check_box.do_click();
        for (c, enabled) in [(p.text_field1, false), (p.list1, false), (p.label1, false), (p.enabled_check_box, true), (p.menu2, true), (p.focused_check_box, false)] {
            assert_eq!(c.is_enabled(), enabled, "{:?} {}", c.kind(), c.text());
        }
        p.enabled_check_box.do_click();
        assert!(p.text_field1.is_enabled() && p.list1.is_enabled());

        // editable
        p.editable_check_box.do_click();
        assert!(!p.text_field1.is_editable() && !p.text_pane1.is_editable());

        // progress
        p.slider3.set_value(20);
        assert_eq!(p.progress_bar2.value(), 20);

        // stored state is applied to other previews
        let p2 = FlatThemePreviewAll::new(&PreviewDefaults::new(t.support().clone()));
        p2.activated();
        assert!(p2.enabled_check_box.is_selected() && !p2.editable_check_box.is_selected() && !p2.text_field1.is_editable());
        w.dispose();
    }
}
