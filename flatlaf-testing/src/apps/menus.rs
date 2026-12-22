//! Menus and menu items (port of `FlatMenusTest`).

use super::prelude::*;
use flatlaf::icons::FlatIcon;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub menu_bar2: Component,
    pub larger_check_box: Component,
    pub accel_check_box: Component,
    pub show_scrolling_popup_menu_button: Component,
    pub armed_check_box: Component,
    pub vertical_menu_bar: Component,
    pub underline_check_box: Component,
    pub popup_menubackground_check_box: Component,
    pub show_popup_menu_button: Component,
}

impl Form {
    fn new(this: Component, larger_size: Rc<Cell<bool>>) -> Form {
        let menu_bar_label = Component::label("");
        let menu_bar1 = Component::menu_bar();
        let menu5 = Component::menu("");
        let menu_item35 = Component::menu_item("");
        let menu_item7 = Component::menu_item("");
        let menu_item34 = Component::menu_item("");
        let menu_item8 = Component::menu_item("");
        let menu_item38 = Component::menu_item("");
        let menu11 = Component::menu("");
        let menu_item36 = Component::menu_item("");
        let menu_item37 = Component::menu_item("");
        let check_box_menu_item6 = Component::check_box_menu_item("", false);
        let check_box_menu_item7 = Component::check_box_menu_item("", false);
        let check_box_menu_item8 = Component::check_box_menu_item("", false);
        let radio_button_menu_item5 = Component::radio_button_menu_item("", false);
        let radio_button_menu_item6 = Component::radio_button_menu_item("", false);
        let radio_button_menu_item8 = Component::radio_button_menu_item("", false);
        let radio_button_menu_item9 = Component::radio_button_menu_item("", false);
        let radio_button_menu_item10 = Component::radio_button_menu_item("", false);
        let menu6 = Component::menu("");
        let menu_item5 = Component::menu_item("");
        let menu_item6 = Component::menu_item("");
        let menu_with_accelerator1 = Component::menu("");
        let menu_with_accelerator2 = Component::menu("");
        let menu_item40 = Component::menu_item("");
        let menu_item39 = Component::menu_item("");
        let menu12 = Component::menu("");
        let menu_item41 = Component::menu_item("");
        let menu_item42 = Component::menu_item("");
        let menu_item43 = Component::menu_item("");
        let menu_item44 = Component::menu_item("");
        let menu_item45 = Component::menu_item("");
        let menu_item46 = Component::menu_item("");
        let menu_item47 = Component::menu_item("");
        let menu13 = Component::menu("");
        let menu_item48 = Component::menu_item("");
        let menu_item49 = Component::menu_item("");
        let menu_item50 = Component::menu_item("");
        let menu_bar2 = Component::menu_bar();
        let menu8 = Component::menu("");
        let menu_item13 = larger_menu_item(&larger_size);
        let menu_item14 = larger_menu_item(&larger_size);
        let menu_item27 = larger_menu_item(&larger_size);
        let menu_item15 = larger_menu_item(&larger_size);
        let menu_item16 = larger_menu_item(&larger_size);
        let menu_item28 = larger_menu_item(&larger_size);
        let menu_item18 = larger_menu_item(&larger_size);
        let menu_item17 = larger_menu_item(&larger_size);
        let menu_item19 = larger_menu_item(&larger_size);
        let menu_item31 = Component::menu_item("");
        let menu9 = Component::menu("");
        let menu_item20 = larger_menu_item(&larger_size);
        let menu_item21 = larger_menu_item(&larger_size);
        let menu_item29 = larger_menu_item(&larger_size);
        let menu_item22 = larger_menu_item(&larger_size);
        let menu_item23 = larger_menu_item(&larger_size);
        let menu_item30 = larger_menu_item(&larger_size);
        let menu_item25 = larger_menu_item(&larger_size);
        let menu_item24 = larger_menu_item(&larger_size);
        let menu_item26 = larger_menu_item(&larger_size);
        let menu_item32 = Component::menu_item("");
        let menu10 = Component::menu("");
        let menu_item33 = larger_menu_item(&larger_size);
        let panel5 = Component::panel(FlowLayout::centered());
        let larger_check_box = Component::check_box("");
        let accel_check_box = Component::check_box("");
        let panel1 = Component::panel(FlowLayout::centered());
        let menu_label = Component::label("");
        let menu1 = Component::menu("");
        let menu_item_label = Component::label("");
        let menu_item1 = Component::menu_item("");
        let check_box_menu_item_label = Component::label("");
        let check_box_menu_item1 = Component::check_box_menu_item("", false);
        let radio_button_menu_item_label = Component::label("");
        let radio_button_menu_item1 = Component::radio_button_menu_item("", false);
        let popup_menu_separator_label = Component::label("");
        let separator1 = Component::separator(HORIZONTAL);
        let panel2 = Component::panel(FlowLayout::centered());
        let menu2 = Component::menu("");
        let menu_item2 = Component::menu_item("");
        let check_box_menu_item2 = Component::check_box_menu_item("", false);
        let radio_button_menu_item2 = Component::radio_button_menu_item("", false);
        let panel3 = Component::panel(FlowLayout::centered());
        let menu3 = Component::menu("");
        let menu_item3 = Component::menu_item("");
        let check_box_menu_item3 = Component::check_box_menu_item("", false);
        let radio_button_menu_item3 = Component::radio_button_menu_item("", false);
        let check_box_menu_item9 = Component::check_box_menu_item("", false);
        let radio_button_menu_item7 = Component::radio_button_menu_item("", false);
        let panel4 = Component::panel(FlowLayout::centered());
        let menu4 = Component::menu("");
        let menu_item4 = Component::menu_item("");
        let check_box_menu_item4 = Component::check_box_menu_item("", false);
        let radio_button_menu_item4 = Component::radio_button_menu_item("", false);
        let check_box_menu_item10 = Component::check_box_menu_item("", false);
        let radio_button_menu_item11 = Component::radio_button_menu_item("", false);
        let popup_menu_label = Component::label("");
        let show_popup_menu_button = Component::button("");
        let show_scrolling_popup_menu_button = Component::button("");
        let label1 = Component::label("");
        let armed_check_box = Component::check_box("");
        let vertical_menu_bar = Component::menu_bar();
        let menu14 = Component::menu("");
        let menu_item53 = Component::menu_item("");
        let menu15 = Component::menu("");
        let menu_item54 = Component::menu_item("");
        let menu16 = Component::menu("");
        let menu_item55 = Component::menu_item("");
        let underline_check_box = Component::check_box("");
        let popup_menubackground_check_box = Component::check_box("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[125][][][][]",
            "[][top][][][][]",
        )));
        menu_bar_label.set_text("JMenuBar:");
        this.add_to(menu_bar_label, "cell 0 0");
        menu5.set_text("text");
        menu5.set_mnemonic('T');
        menu5.set_icon(test_icon("disabled_icons_test/intellij-showReadAccess.png"));
        menu_item35.set_text("text");
        menu5.add(menu_item35);
        menu_item7.set_text("text");
        menu_item7.set_mnemonic('X');
        menu_item7.set_icon(test_icon("disabled_icons_test/intellij-showWriteAccess.png"));
        menu_item7.set_accelerator("shift ctrl J");
        menu5.add(menu_item7);
        menu_item34.set_text("longer text longer text");
        menu_item34.set_mnemonic('E');
        menu_item34.set_accelerator("F4");
        menu5.add(menu_item34);
        menu_item8.set_text("longer text longer text longer");
        menu_item8.set_mnemonic('E');
        menu5.add(menu_item8);
        menu_item38.set_text("<html>some <b color=\"red\">HTML</b> <i color=\"blue\">text</i></html>");
        menu5.add(menu_item38);
        menu11.set_text("sub menu");
        menu_item36.set_text("text");
        menu11.add(menu_item36);
        menu_item37.set_text("text");
        menu11.add(menu_item37);
        menu5.add(menu11);
        menu5.add_separator();
        check_box_menu_item6.set_text("check");
        check_box_menu_item6.set_selected(true);
        menu5.add(check_box_menu_item6);
        check_box_menu_item7.set_text("check with icon");
        check_box_menu_item7.set_selected(true);
        check_box_menu_item7.set_icon(test_icon("disabled_icons_test/intellij-showReadAccess.png"));
        menu5.add(check_box_menu_item7);
        check_box_menu_item8.set_text("check with larger icon");
        check_box_menu_item8.set_selected(true);
        check_box_menu_item8.set_icon(larger_icon());
        menu5.add(check_box_menu_item8);
        menu5.add_separator();
        radio_button_menu_item5.set_text("radio 1");
        radio_button_menu_item5.set_selected(true);
        menu5.add(radio_button_menu_item5);
        radio_button_menu_item6.set_text("radio 2");
        menu5.add(radio_button_menu_item6);
        menu5.add_separator();
        radio_button_menu_item8.set_text("radio with icon 1");
        radio_button_menu_item8.set_selected(true);
        radio_button_menu_item8.set_icon(test_icon("disabled_icons_test/intellij-showReadAccess.png"));
        menu5.add(radio_button_menu_item8);
        radio_button_menu_item9.set_text("radio with icon 2");
        radio_button_menu_item9.set_icon(test_icon("disabled_icons_test/intellij-showWriteAccess.png"));
        menu5.add(radio_button_menu_item9);
        radio_button_menu_item10.set_text("radio with larger icon");
        radio_button_menu_item10.set_icon(larger_icon());
        menu5.add(radio_button_menu_item10);
        menu_bar1.add(menu5);
        menu6.set_text("text");
        menu_item5.set_text("text");
        menu6.add(menu_item5);
        menu_item6.set_text("text");
        menu6.add(menu_item6);
        menu_bar1.add(menu6);
        menu_with_accelerator1.set_text("text");
        menu_with_accelerator1.set_accelerator("F11");
        menu_with_accelerator2.set_text("text");
        menu_with_accelerator2.set_accelerator("ctrl H");
        menu_item40.set_text("text");
        menu_with_accelerator2.add(menu_item40);
        menu_with_accelerator1.add(menu_with_accelerator2);
        menu_item39.set_text("text");
        menu_item39.set_accelerator("ctrl H");
        menu_with_accelerator1.add(menu_item39);
        menu_bar1.add(menu_with_accelerator1);
        menu12.set_text("icons");
        menu_item41.set_text("selected icon");
        menu_item41.set_icon(test_icon("disabled_icons_test/intellij-menu-cut.png"));
        menu_item41.set_prop("selectedIcon", icon_value(test_icon("disabled_icons_test/intellij-show_dark.png")));
        menu12.add(menu_item41);
        menu_item42.set_text("disabled icon");
        menu_item42.set_icon(test_icon("disabled_icons_test/intellij-menu-cut.png"));
        menu_item42.set_prop("disabledIcon", icon_value(test_icon("disabled_icons_test/intellij-menu-paste.png")));
        menu_item42.set_enabled(false);
        menu12.add(menu_item42);
        menu12.add_separator();
        menu_item43.set_text("text");
        menu_item43.set_icon(test_icon("test16.png"));
        menu12.add(menu_item43);
        menu_item44.set_text("text");
        menu_item44.set_icon(test_icon("test24.png"));
        menu12.add(menu_item44);
        menu_item45.set_text("text");
        menu_item45.set_icon(test_icon("test32.png"));
        menu12.add(menu_item45);
        menu_item46.set_text("text");
        menu_item46.set_icon(test_icon("test48.png"));
        menu12.add(menu_item46);
        menu_item47.set_text("text");
        menu_item47.set_icon(test_icon("test64.png"));
        menu12.add(menu_item47);
        menu_bar1.add(menu12);
        menu13.set_text("HTML");
        menu_item48.set_text("<html>some <b color=\"red\">HTML</b> <i color=\"blue\">text</i></html>");
        menu13.add(menu_item48);
        menu_item49.set_text("<html>some longer <b color=\"red\">HTML</b> <i color=\"blue\">text</i></html>");
        menu13.add(menu_item49);
        menu_item50.set_text("<html>another <b color=\"red\">HTML</b> <i color=\"blue\">text</i></html>");
        menu13.add(menu_item50);
        menu_bar1.add(menu13);
        this.add_to(menu_bar1, "cell 1 0 2 1,growx");
        menu8.set_text("text position");
        menu8.set_icon(test_icon("disabled_icons_test/intellij-menu-paste.png"));
        menu8.set_prop("horizontalTextPosition", CENTER);
        menu8.set_prop("verticalTextPosition", BOTTOM);
        menu_item13.set_text("vert top");
        menu_item13.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item13.set_prop("verticalTextPosition", TOP);
        menu8.add(menu_item13);
        menu_item14.set_text("vert bottom");
        menu_item14.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item14.set_prop("verticalTextPosition", BOTTOM);
        menu8.add(menu_item14);
        menu_item27.set_text("horz leading");
        menu_item27.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item27.set_prop("horizontalTextPosition", LEADING);
        menu8.add(menu_item27);
        menu_item15.set_text("horz left");
        menu_item15.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item15.set_prop("horizontalTextPosition", LEFT);
        menu8.add(menu_item15);
        menu_item16.set_text("horz right");
        menu_item16.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item16.set_prop("horizontalTextPosition", RIGHT);
        menu8.add(menu_item16);
        menu_item28.set_text("horz trailing");
        menu_item28.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu8.add(menu_item28);
        menu_item18.set_text("horz center / vert top");
        menu_item18.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item18.set_prop("horizontalTextPosition", CENTER);
        menu_item18.set_prop("verticalTextPosition", TOP);
        menu8.add(menu_item18);
        menu_item17.set_text("horz center / vert bottom");
        menu_item17.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item17.set_prop("horizontalTextPosition", CENTER);
        menu_item17.set_prop("verticalTextPosition", BOTTOM);
        menu8.add(menu_item17);
        menu_item19.set_text("horz center / vert center");
        menu_item19.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item19.set_prop("horizontalTextPosition", CENTER);
        menu8.add(menu_item19);
        menu_item31.set_text("1234567890123456789012345678901234567890");
        menu8.add(menu_item31);
        menu_bar2.add(menu8);
        menu9.set_text("alignment");
        menu9.set_icon(test_icon("disabled_icons_test/intellij-menu-paste.png"));
        menu9.set_prop("horizontalTextPosition", CENTER);
        menu9.set_prop("verticalTextPosition", TOP);
        menu_item20.set_text("vert top");
        menu_item20.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item20.set_prop("verticalAlignment", TOP);
        menu9.add(menu_item20);
        menu_item21.set_text("vert bottom");
        menu_item21.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item21.set_prop("verticalAlignment", BOTTOM);
        menu9.add(menu_item21);
        menu_item29.set_text("horz leading");
        menu_item29.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu9.add(menu_item29);
        menu_item22.set_text("horz left");
        menu_item22.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item22.set_prop("horizontalAlignment", LEFT);
        menu9.add(menu_item22);
        menu_item23.set_text("horz right");
        menu_item23.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item23.set_prop("horizontalAlignment", RIGHT);
        menu9.add(menu_item23);
        menu_item30.set_text("horz trailing");
        menu_item30.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item30.set_prop("horizontalAlignment", TRAILING);
        menu9.add(menu_item30);
        menu_item25.set_text("horz center / vert top");
        menu_item25.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item25.set_prop("horizontalAlignment", CENTER);
        menu_item25.set_prop("verticalAlignment", TOP);
        menu9.add(menu_item25);
        menu_item24.set_text("horz center / vert bottom");
        menu_item24.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item24.set_prop("horizontalAlignment", CENTER);
        menu_item24.set_prop("verticalAlignment", BOTTOM);
        menu9.add(menu_item24);
        menu_item26.set_text("horz center / vert center");
        menu_item26.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu_item26.set_prop("horizontalAlignment", CENTER);
        menu9.add(menu_item26);
        menu_item32.set_text("1234567890123456789012345678901234567890");
        menu9.add(menu_item32);
        menu_bar2.add(menu9);
        menu10.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu10.set_prop("horizontalTextPosition", CENTER);
        menu10.set_prop("verticalTextPosition", TOP);
        menu_item33.set_icon(test_icon("disabled_icons_test/intellij-menu-paste@2x.png"));
        menu10.add(menu_item33);
        menu_bar2.add(menu10);
        this.add_to(menu_bar2, "cell 3 0 2 1,growx");
        panel5.set_layout(Some(MigLayout::new(
            "ltr,insets 0,hidemode 3",
            "[]",
            "[]0[]",
        )));
        larger_check_box.set_text("larger");
        panel5.add_to(larger_check_box, "cell 0 0");
        accel_check_box.set_text("accel");
        panel5.add_to(accel_check_box, "cell 0 1");
        this.add_to(panel5, "cell 3 0 2 1");
        panel1.set_opaque(false);
        panel1.set_layout(Some(MigLayout::new(
            "ltr,insets 0,hidemode 3",
            "[125,left][fill]",
            "[][][][][]",
        )));
        menu_label.set_text("JMenu:");
        panel1.add_to(menu_label, "cell 0 0");
        menu1.set_text("enabled");
        menu1.set_mnemonic('E');
        panel1.add_to(menu1, "cell 1 0");
        menu_item_label.set_text("JMenuItem:");
        panel1.add_to(menu_item_label, "cell 0 1");
        menu_item1.set_text("enabled");
        menu_item1.set_accelerator("ctrl A");
        menu_item1.set_mnemonic('N');
        panel1.add_to(menu_item1, "cell 1 1");
        check_box_menu_item_label.set_text("JCheckBoxMenuItem:");
        panel1.add_to(check_box_menu_item_label, "cell 0 2");
        check_box_menu_item1.set_text("<html>en<b>abl</b>ed</html>");
        check_box_menu_item1.set_accelerator("F1");
        check_box_menu_item1.set_mnemonic('A');
        panel1.add_to(check_box_menu_item1, "cell 1 2");
        radio_button_menu_item_label.set_text("JRadioButtonMenuItem:");
        panel1.add_to(radio_button_menu_item_label, "cell 0 3");
        radio_button_menu_item1.set_text("<html>en<b color=\"red\">abl</b><i color=\"blue\">ed</i></html>");
        radio_button_menu_item1.set_accelerator("F1");
        radio_button_menu_item1.set_mnemonic('B');
        panel1.add_to(radio_button_menu_item1, "cell 1 3");
        popup_menu_separator_label.set_text("JPopupMenu.Separator:");
        panel1.add_to(popup_menu_separator_label, "cell 0 4");
        panel1.add_to(separator1, "cell 1 4");
        this.add_to(panel1, "cell 0 1 2 1");
        panel2.set_opaque(false);
        panel2.set_layout(Some(MigLayout::new(
            "insets 0",
            "[fill]",
            "[][][][][]",
        )));
        menu2.set_text("disabled");
        menu2.set_enabled(false);
        menu2.set_mnemonic('D');
        panel2.add_to(menu2, "cell 0 0");
        menu_item2.set_text("disabled");
        menu_item2.set_enabled(false);
        menu_item2.set_accelerator("shift alt D");
        menu_item2.set_mnemonic('I');
        panel2.add_to(menu_item2, "cell 0 1");
        check_box_menu_item2.set_text("disabled");
        check_box_menu_item2.set_enabled(false);
        check_box_menu_item2.set_accelerator("F1");
        check_box_menu_item2.set_mnemonic('S');
        panel2.add_to(check_box_menu_item2, "cell 0 2");
        radio_button_menu_item2.set_text("disabled");
        radio_button_menu_item2.set_enabled(false);
        radio_button_menu_item2.set_accelerator("F1");
        radio_button_menu_item2.set_mnemonic('L');
        panel2.add_to(radio_button_menu_item2, "cell 0 3");
        this.add_to(panel2, "cell 2 1");
        panel3.set_opaque(false);
        panel3.set_layout(Some(MigLayout::new(
            "insets 0",
            "[fill]",
            "[][][][][][]",
        )));
        menu3.set_text("text");
        menu3.set_visible(false);
        panel3.add_to(menu3, "cell 0 0");
        menu_item3.set_text("selected");
        menu_item3.set_selected(true);
        menu_item3.set_accelerator("F1");
        panel3.add_to(menu_item3, "cell 0 1");
        check_box_menu_item3.set_text("selected");
        check_box_menu_item3.set_selected(true);
        check_box_menu_item3.set_accelerator("F1");
        panel3.add_to(check_box_menu_item3, "cell 0 2");
        radio_button_menu_item3.set_text("selected");
        radio_button_menu_item3.set_selected(true);
        radio_button_menu_item3.set_accelerator("F1");
        panel3.add_to(radio_button_menu_item3, "cell 0 3");
        check_box_menu_item9.set_text("selected");
        check_box_menu_item9.set_selected(true);
        check_box_menu_item9.set_accelerator("F1");
        check_box_menu_item9.set_icon(test_icon("disabled_icons_test/intellij-showReadAccess.png"));
        panel3.add_to(check_box_menu_item9, "cell 0 4");
        radio_button_menu_item7.set_text("selected");
        radio_button_menu_item7.set_selected(true);
        radio_button_menu_item7.set_accelerator("F1");
        radio_button_menu_item7.set_icon(test_icon("disabled_icons_test/intellij-showReadAccess.png"));
        panel3.add_to(radio_button_menu_item7, "cell 0 5");
        this.add_to(panel3, "cell 3 1");
        panel4.set_opaque(false);
        panel4.set_layout(Some(MigLayout::new(
            "insets 0",
            "[fill]",
            "[][][][][][]",
        )));
        menu4.set_text("text");
        menu4.set_visible(false);
        panel4.add_to(menu4, "cell 0 0");
        menu_item4.set_text("selected disabled");
        menu_item4.set_selected(true);
        menu_item4.set_enabled(false);
        menu_item4.set_accelerator("F1");
        panel4.add_to(menu_item4, "cell 0 1");
        check_box_menu_item4.set_text("selected disabled");
        check_box_menu_item4.set_enabled(false);
        check_box_menu_item4.set_selected(true);
        check_box_menu_item4.set_accelerator("F1");
        panel4.add_to(check_box_menu_item4, "cell 0 2");
        radio_button_menu_item4.set_text("selected disabled");
        radio_button_menu_item4.set_enabled(false);
        radio_button_menu_item4.set_selected(true);
        radio_button_menu_item4.set_accelerator("F1");
        panel4.add_to(radio_button_menu_item4, "cell 0 3");
        check_box_menu_item10.set_text("selected disabled");
        check_box_menu_item10.set_enabled(false);
        check_box_menu_item10.set_selected(true);
        check_box_menu_item10.set_accelerator("F1");
        check_box_menu_item10.set_icon(test_icon("disabled_icons_test/intellij-showReadAccess.png"));
        panel4.add_to(check_box_menu_item10, "cell 0 4");
        radio_button_menu_item11.set_text("selected disabled");
        radio_button_menu_item11.set_enabled(false);
        radio_button_menu_item11.set_selected(true);
        radio_button_menu_item11.set_accelerator("F1");
        radio_button_menu_item11.set_icon(test_icon("disabled_icons_test/intellij-showReadAccess.png"));
        panel4.add_to(radio_button_menu_item11, "cell 0 5");
        this.add_to(panel4, "cell 4 1");
        popup_menu_label.set_text("JPopupMenu:");
        popup_menu_label.put_client_property("FlatLaf.internal.testing.ignore", true);
        this.add_to(popup_menu_label, "cell 0 2");
        show_popup_menu_button.set_text("show JPopupMenu");
        show_popup_menu_button.put_client_property("FlatLaf.internal.testing.ignore", true);
        this.add_to(show_popup_menu_button, "cell 1 2");
        show_scrolling_popup_menu_button.set_text("show scrolling JPopupMenu");
        show_scrolling_popup_menu_button.put_client_property("FlatLaf.internal.testing.ignore", true);
        this.add_to(show_scrolling_popup_menu_button, "cell 2 2");
        label1.set_text("Vertical JMenuBar:");
        this.add_to(label1, "cell 4 2");
        armed_check_box.set_text("armed");
        armed_check_box.set_mnemonic('A');
        armed_check_box.put_client_property("FlatLaf.internal.testing.ignore", true);
        this.add_to(armed_check_box, "cell 0 3");
        menu14.set_text("menu");
        menu_item53.set_text("text");
        menu14.add(menu_item53);
        vertical_menu_bar.add(menu14);
        menu15.set_text("another menu");
        menu_item54.set_text("text");
        menu15.add(menu_item54);
        vertical_menu_bar.add(menu15);
        menu16.set_text("menu 3");
        menu16.set_icon(test_icon("test16.png"));
        menu_item55.set_text("text");
        menu16.add(menu_item55);
        vertical_menu_bar.add(menu16);
        this.add_to(vertical_menu_bar, "cell 4 3 1 3");
        underline_check_box.set_text("underline menu selection");
        underline_check_box.put_client_property("FlatLaf.internal.testing.ignore", true);
        this.add_to(underline_check_box, "cell 0 4 2 1");
        popup_menubackground_check_box.set_text("yellow popup menu background");
        popup_menubackground_check_box.put_client_property("FlatLaf.internal.testing.ignore", true);
        this.add_to(popup_menubackground_check_box, "cell 0 5 2 1");
        let button_group1 = ButtonGroup::new();
        button_group1.add(radio_button_menu_item5);
        button_group1.add(radio_button_menu_item6);
        let button_group2 = ButtonGroup::new();
        button_group2.add(radio_button_menu_item8);
        button_group2.add(radio_button_menu_item9);
        button_group2.add(radio_button_menu_item10);
        Form {
            this,
            menu_bar2,
            larger_check_box,
            accel_check_box,
            show_scrolling_popup_menu_button,
            armed_check_box,
            vertical_menu_bar,
            underline_check_box,
            popup_menubackground_check_box,
            show_popup_menu_button,
        }
    }
}

pub struct FlatMenusTest {
    form: Form,
    larger_size: Rc<Cell<bool>>,
}

impl Deref for FlatMenusTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatMenusTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [larger_check_box] => larger_changed);
        connect!(self, on_action, [accel_check_box] => accel_changed);
        connect!(self, on_action, [show_popup_menu_button] => show_popup_menu);
        connect!(self, on_action, [show_scrolling_popup_menu_button] => show_scrolling_popup_menu);
        connect!(self, on_action, [armed_check_box] => armed_changed);
        connect!(self, on_action, [underline_check_box] => underline_changed);
        connect!(self, on_action, [popup_menubackground_check_box] => popup_menubackground_changed);
    }
}

impl FlatMenusTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.use_apply_component_orientation.set(true);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatMenusTest> {
        let larger_size = Rc::new(Cell::new(true));
        let t = Rc::new(FlatMenusTest { form: Form::new(test_panel(), larger_size.clone()), larger_size });
        t.connect();
        t.larger_check_box.set_selected(true);
        t.vertical_menu_bar.set_layout(Some(GridLayout::new(0, 1, 0, 0)));
        t
    }
    fn armed_changed(&self) {
        let armed = self.armed_check_box.is_selected();
        for_each_component(self.this, &mut |c| {
            if matches!(c.kind(), Kind::Menu | Kind::MenuItem | Kind::CheckBoxMenuItem | Kind::RadioButtonMenuItem) {
                c.set_armed(armed);
            }
        });
    }
    fn underline_changed(&self) {
        ui_manager::put("MenuItem.selectionType", if self.underline_check_box.is_selected() { "underline".into() } else { Value::Null });
        if self.armed_check_box.is_selected() {
            laf::update_ui_later();
        }
    }
    fn popup_menubackground_changed(&self) {
        let background = if self.popup_menubackground_check_box.is_selected() { Color::rgb(255, 255, 0).into() } else { Value::Null };
        ui_manager::put("PopupMenu.background", background);
        laf::update_ui_later();
    }
    fn show_popup_menu(&self) {
        let popup_menu = Component::new_popup_menu();
        popup_menu.add(Component::menu_item("text"));
        popup_menu.add(Component::menu_item("text"));
        popup_menu.add_separator();
        popup_menu.add(Component::check_box_menu_item("text", true));
        let menu = Component::menu("text");
        menu.add(Component::menu_item("text"));
        menu.add(Component::menu_item("text"));
        popup_menu.add(menu);
        self.show_popup(popup_menu, self.show_popup_menu_button);
    }
    fn show_scrolling_popup_menu(&self) {
        let popup_menu = Component::new_popup_menu();
        for i in 1..=100 {
            let item = Component::menu_item(&format!("menu item {i}{}", if i % 5 == 0 { " test" } else { "" }));
            item.on_action(|c| println!("{}", c.text()));
            popup_menu.add(item);
        }
        self.show_popup(popup_menu, self.show_scrolling_popup_menu_button);
    }
    fn show_popup(&self, popup_menu: Component, invoker: Component) {
        popup_menu.set_left_to_right_tree(self.this.is_left_to_right());
        popup_menu.show_popup(invoker, 0, invoker.height());
    }
    fn larger_changed(&self) {
        self.larger_size.set(self.larger_check_box.is_selected());
        for_each_component(self.menu_bar2, &mut |c| c.revalidate());
    }
    fn accel_changed(&self) {
        update_accelerators(self.menu_bar2, self.accel_check_box.is_selected());
    }
}

fn update_accelerators(c: Component, set: bool) {
    const KEY_STROKES: [&str; 9] = ["F2", "ctrl A", "ctrl shift B", "BACK_SPACE", "PAGE_UP", "alt C", "ENTER", "F10", "0"];
    let mut key_strokes = KEY_STROKES.iter().cycle();
    let container = if c.kind() == Kind::Menu { c.popup_menu() } else { c };
    for item in container.children() {
        match item.kind() {
            Kind::Menu => update_accelerators(item, set),
            Kind::MenuItem => item.set_prop("accelerator", key_strokes.next().filter(|_| set).map_or(Value::Null, |k| Value::str(k))),
            _ => {}
        }
    }
}

/// Creates a menu item that may use a larger size and paints lines at its top and bottom.
fn larger_menu_item(larger_size: &Rc<Cell<bool>>) -> Component {
    let c = Component::menu_item("");
    let larger_size = larger_size.clone();
    c.set_size_filter(move |_, kind, d| {
        if matches!(kind, SizeKind::Preferred) && larger_size.get() { Dimension::new(d.width + scale(40), d.height + scale(30)) } else { d }
    });
    c.set_painter(|g, c| {
        c.paint_ui(g);
        g.set_color(ui_manager::get_color("Separator.foreground").unwrap_or(Color::GRAY));
        g.draw_line(0, 0, c.width(), 0);
        g.draw_line(0, c.height(), c.width(), c.height());
    });
    c
}

/// Icon that is larger than other icons if scaled.
fn larger_icon() -> Option<Rc<dyn Icon>> {
    Some(Rc::new(FlatIcon::new("LargerIcon", 16, 16, Some(Color::ORANGE), |_, g| g.fill_rect(0, 0, 16, 16))))
}
