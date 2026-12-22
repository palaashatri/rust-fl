//! Title bars that are painted by the look and feel (port of `FlatWindowDecorationsTest`).

use super::prelude::*;
use flatlaf::util::geom::Rectangle;
use flatlaf::util::system_info;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub window_decorations_check_box: Component,
    pub resizable_check_box: Component,
    pub undecorated_check_box: Component,
    pub full_screen_check_box: Component,
    pub maximized_bounds_check_box: Component,
    pub show_icon_check_box: FlatTriStateCheckBox,
    pub title_bar_height_check_box: Component,
    pub show_title_check_box: Component,
    pub title_bar_height_field: Component,
    pub show_iconify_check_box: Component,
    pub show_maximize_check_box: Component,
    pub show_close_check_box: Component,
    pub full_window_content_check_box: Component,
    pub full_window_content_buttons_bounds_label: Component,
    pub full_window_content_buttons_bounds_field: Component,
    pub menu_bar_check_box: Component,
    pub menu_bar_embedded_check_box: Component,
    pub menu_bar_visible_check_box: Component,
    pub right_comp_check_box: Component,
    pub right_stretch_comp_check_box: Component,
    pub tall_comp_check_box: Component,
    pub add_menu_button: Component,
    pub add_glue_button: Component,
    pub add_caption_button: Component,
    pub add_text_field_button: Component,
    pub remove_menu_button: Component,
    pub change_menu_button: Component,
    pub change_title_button: Component,
    pub style_none_radio_button: Component,
    pub style_frame_radio_button: Component,
    pub style_plain_radio_button: Component,
    pub style_info_radio_button: Component,
    pub style_error_radio_button: Component,
    pub style_question_radio_button: Component,
    pub style_warning_radio_button: Component,
    pub style_color_chooser_radio_button: Component,
    pub style_file_chooser_radio_button: Component,
    pub icon_none_radio_button: Component,
    pub icon_test_all_radio_button: Component,
    pub icon_test_random_radio_button: Component,
    pub icon_test_mriradio_button: Component,
    pub icon_test_dyn_mriradio_button: Component,
    pub unified_background_check_box: Component,
    pub colorize_title_bar_check_box: Component,
    pub colorize_menu_bar_check_box: Component,
    pub colorize_menus_check_box: Component,
    pub translucent_window_background_check_box: Component,
    pub type_normal_radio_button: Component,
    pub type_utility_radio_button: Component,
    pub type_small_radio_button: Component,
    pub show_rectangles_check_box: Component,
    pub frame_state_field: Component,
    pub menu_bar: Component,
    pub open_dialog_button: Component,
    pub open_frame_button: Component,
    pub new_menu_item: Component,
    pub open_menu_item: Component,
    pub close_menu_item: Component,
    pub close_menu_item2: Component,
    pub exit_menu_item: Component,
    pub undo_menu_item: Component,
    pub redo_menu_item: Component,
    pub delete_menu_item: Component,
    pub check_box_menu_item1: Component,
    pub error_log_view_menu_item: Component,
    pub search_view_menu_item: Component,
    pub project_view_menu_item: Component,
    pub structure_view_menu_item: Component,
    pub properties_view_menu_item: Component,
    pub about_menu_item: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel7 = Component::panel(FlowLayout::centered());
        let window_decorations_check_box = Component::check_box("");
        let resizable_check_box = Component::check_box("");
        let undecorated_check_box = Component::check_box("");
        let full_screen_check_box = Component::check_box("");
        let maximized_bounds_check_box = Component::check_box("");
        let panel4 = Component::panel(FlowLayout::centered());
        let show_icon_check_box = FlatTriStateCheckBox::new("");
        let title_bar_height_check_box = Component::check_box("");
        let show_title_check_box = Component::check_box("");
        let title_bar_height_field = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let show_iconify_check_box = Component::check_box("");
        let show_maximize_check_box = Component::check_box("");
        let show_close_check_box = Component::check_box("");
        let full_window_content_check_box = Component::check_box("");
        let full_window_content_buttons_bounds_label = Component::label("");
        let full_window_content_buttons_bounds_field = Component::label("");
        let panel6 = Component::panel(FlowLayout::centered());
        let menu_bar_check_box = Component::check_box("");
        let menu_bar_embedded_check_box = Component::check_box("");
        let menu_bar_visible_check_box = Component::check_box("");
        let right_comp_check_box = Component::check_box("");
        let right_stretch_comp_check_box = Component::check_box("");
        let tall_comp_check_box = Component::check_box("");
        let panel3 = Component::panel(FlowLayout::centered());
        let add_menu_button = Component::button("");
        let add_glue_button = Component::button("");
        let add_caption_button = Component::button("");
        let add_text_field_button = Component::button("");
        let remove_menu_button = Component::button("");
        let change_menu_button = Component::button("");
        let change_title_button = Component::button("");
        let panel1 = Component::panel(FlowLayout::centered());
        let style_none_radio_button = Component::radio_button("");
        let style_frame_radio_button = Component::radio_button("");
        let style_plain_radio_button = Component::radio_button("");
        let style_info_radio_button = Component::radio_button("");
        let style_error_radio_button = Component::radio_button("");
        let style_question_radio_button = Component::radio_button("");
        let style_warning_radio_button = Component::radio_button("");
        let style_color_chooser_radio_button = Component::radio_button("");
        let style_file_chooser_radio_button = Component::radio_button("");
        let panel2 = Component::panel(FlowLayout::centered());
        let icon_none_radio_button = Component::radio_button("");
        let icon_test_all_radio_button = Component::radio_button("");
        let icon_test_random_radio_button = Component::radio_button("");
        let icon_test_mriradio_button = Component::radio_button("");
        let icon_test_dyn_mriradio_button = Component::radio_button("");
        let panel5 = Component::panel(FlowLayout::centered());
        let unified_background_check_box = Component::check_box("");
        let colorize_title_bar_check_box = Component::check_box("");
        let colorize_menu_bar_check_box = Component::check_box("");
        let colorize_menus_check_box = Component::check_box("");
        let translucent_window_background_check_box = Component::check_box("");
        let open_dialog_button = Component::button("");
        let open_frame_button = Component::button("");
        let type_normal_radio_button = Component::radio_button("");
        let type_utility_radio_button = Component::radio_button("");
        let type_small_radio_button = Component::radio_button("");
        let show_rectangles_check_box = Component::check_box("");
        let h_spacer1 = null_panel();
        let frame_state_label = Component::label("");
        let frame_state_field = Component::label("");
        let menu_bar = Component::menu_bar();
        let file_menu = Component::menu("");
        let new_menu_item = Component::menu_item("");
        let open_menu_item = Component::menu_item("");
        let close_menu_item = Component::menu_item("");
        let close_menu_item2 = Component::menu_item("");
        let exit_menu_item = Component::menu_item("");
        let edit_menu = Component::menu("");
        let undo_menu_item = Component::menu_item("");
        let redo_menu_item = Component::menu_item("");
        let cut_menu_item = Component::menu_item("");
        let copy_menu_item = Component::menu_item("");
        let paste_menu_item = Component::menu_item("");
        let delete_menu_item = Component::menu_item("");
        let view_menu = Component::menu("");
        let check_box_menu_item1 = Component::check_box_menu_item("", false);
        let menu1 = Component::menu("");
        let sub_views_menu = Component::menu("");
        let sub_sub_views_menu = Component::menu("");
        let error_log_view_menu_item = Component::menu_item("");
        let search_view_menu_item = Component::menu_item("");
        let project_view_menu_item = Component::menu_item("");
        let structure_view_menu_item = Component::menu_item("");
        let properties_view_menu_item = Component::menu_item("");
        let help_menu = Component::menu("");
        let about_menu_item = Component::menu_item("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[left][fill][fill][fill]",
            "[fill][fill][][][40]",
        )));
        panel7.set_border(titled_border("Window"));
        panel7.set_layout(Some(MigLayout::new(
            "ltr,hidemode 3,gap 0 0",
            "[left]",
            "[][][][][]",
        )));
        window_decorations_check_box.set_text("FlatLaf window decorations");
        window_decorations_check_box.set_selected(true);
        panel7.add_to(window_decorations_check_box, "cell 0 0");
        resizable_check_box.set_text("resizable");
        resizable_check_box.set_selected(true);
        panel7.add_to(resizable_check_box, "cell 0 1");
        undecorated_check_box.set_text("undecorated");
        panel7.add_to(undecorated_check_box, "cell 0 2");
        full_screen_check_box.set_text("full screen");
        panel7.add_to(full_screen_check_box, "cell 0 3");
        maximized_bounds_check_box.set_text("maximized bounds (50,100, 1000,700)");
        panel7.add_to(maximized_bounds_check_box, "cell 0 4");
        this.add_to(panel7, "cell 0 0,growx");
        panel4.set_border(titled_border("Title Bar"));
        panel4.set_layout(Some(MigLayout::new(
            "ltr,hidemode 3,gap 0 0",
            "[grow,left][fill]",
            "[][][][][]rel[]rel[]",
        )));
        show_icon_check_box.set_text("show icon");
        panel4.add_to(*show_icon_check_box, "cell 0 0");
        title_bar_height_check_box.set_text("Height:");
        panel4.add_to(title_bar_height_check_box, "cell 1 0");
        show_title_check_box.set_text("show title");
        show_title_check_box.set_selected(true);
        panel4.add_to(show_title_check_box, "cell 0 1");
        title_bar_height_field.set_enabled(false);
        title_bar_height_field.set_spinner_model(Rc::new(SpinnerNumberModel::int(44, None, None, 2)));
        panel4.add_to(title_bar_height_field, "cell 1 1");
        show_iconify_check_box.set_text("show iconfiy");
        show_iconify_check_box.set_selected(true);
        panel4.add_to(show_iconify_check_box, "cell 0 2");
        show_maximize_check_box.set_text("show maximize");
        show_maximize_check_box.set_selected(true);
        panel4.add_to(show_maximize_check_box, "cell 0 3");
        show_close_check_box.set_text("show close");
        show_close_check_box.set_selected(true);
        panel4.add_to(show_close_check_box, "cell 0 4");
        full_window_content_check_box.set_text("full window content");
        panel4.add_to(full_window_content_check_box, "cell 0 5");
        full_window_content_buttons_bounds_label.set_text("Buttons bounds:");
        full_window_content_buttons_bounds_label.set_enabled(false);
        panel4.add_to(full_window_content_buttons_bounds_label, "cell 0 6");
        full_window_content_buttons_bounds_field.set_text("null");
        full_window_content_buttons_bounds_field.set_enabled(false);
        panel4.add_to(full_window_content_buttons_bounds_field, "cell 0 6");
        this.add_to(panel4, "cell 1 0");
        panel6.set_border(titled_border("Menu Bar"));
        panel6.set_layout(Some(MigLayout::new(
            "ltr,hidemode 3,gap 0 0",
            "[left]",
            "[][][][][][]",
        )));
        menu_bar_check_box.set_text("menu bar");
        menu_bar_check_box.set_selected(true);
        panel6.add_to(menu_bar_check_box, "cell 0 0");
        menu_bar_embedded_check_box.set_text("embedded menu bar");
        menu_bar_embedded_check_box.set_selected(true);
        panel6.add_to(menu_bar_embedded_check_box, "cell 0 1");
        menu_bar_visible_check_box.set_text("menu bar visible");
        menu_bar_visible_check_box.set_selected(true);
        panel6.add_to(menu_bar_visible_check_box, "cell 0 2");
        right_comp_check_box.set_text("right aligned component");
        panel6.add_to(right_comp_check_box, "cell 0 3");
        right_stretch_comp_check_box.set_text("right aligned stretching component");
        panel6.add_to(right_stretch_comp_check_box, "cell 0 4");
        tall_comp_check_box.set_text("tall component");
        panel6.add_to(tall_comp_check_box, "cell 0 5");
        this.add_to(panel6, "cell 2 0");
        panel3.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill]",
            "[][][][][][]unrel[]",
        )));
        add_menu_button.set_text("Add menu");
        panel3.add_to(add_menu_button, "cell 0 0");
        add_glue_button.set_text("Add glue");
        panel3.add_to(add_glue_button, "cell 0 1");
        add_caption_button.set_text("Add caption");
        panel3.add_to(add_caption_button, "cell 0 2");
        add_text_field_button.set_text("Add text field");
        panel3.add_to(add_text_field_button, "cell 0 3");
        remove_menu_button.set_text("Remove menu");
        panel3.add_to(remove_menu_button, "cell 0 4");
        change_menu_button.set_text("Change menu");
        panel3.add_to(change_menu_button, "cell 0 5");
        change_title_button.set_text("Change title");
        panel3.add_to(change_title_button, "cell 0 6");
        this.add_to(panel3, "cell 3 0 1 2,aligny top,growy 0");
        panel1.set_border(titled_border("Window Decoration Style"));
        panel1.set_layout(Some(MigLayout::new(
            "ltr,hidemode 3,gap 0 0",
            "[left]",
            "[][][][][][][][][]",
        )));
        style_none_radio_button.set_text("none");
        panel1.add_to(style_none_radio_button, "cell 0 0");
        style_frame_radio_button.set_text("frame");
        style_frame_radio_button.set_selected(true);
        panel1.add_to(style_frame_radio_button, "cell 0 1");
        style_plain_radio_button.set_text("plain dialog");
        panel1.add_to(style_plain_radio_button, "cell 0 2");
        style_info_radio_button.set_text("info dialog");
        panel1.add_to(style_info_radio_button, "cell 0 3");
        style_error_radio_button.set_text("error dialog");
        panel1.add_to(style_error_radio_button, "cell 0 4");
        style_question_radio_button.set_text("question dialog");
        panel1.add_to(style_question_radio_button, "cell 0 5");
        style_warning_radio_button.set_text("warning dialog");
        panel1.add_to(style_warning_radio_button, "cell 0 6");
        style_color_chooser_radio_button.set_text("color chooser dialog");
        panel1.add_to(style_color_chooser_radio_button, "cell 0 7");
        style_file_chooser_radio_button.set_text("file chooser dialog");
        panel1.add_to(style_file_chooser_radio_button, "cell 0 8");
        this.add_to(panel1, "cell 0 1,growx");
        panel2.set_border(titled_border("Window Icon"));
        panel2.set_layout(Some(MigLayout::new(
            "ltr,hidemode 3,gap 0 0",
            "[left]",
            "[][][][][]",
        )));
        icon_none_radio_button.set_text("none");
        panel2.add_to(icon_none_radio_button, "cell 0 0");
        icon_test_all_radio_button.set_text("test all");
        icon_test_all_radio_button.set_selected(true);
        panel2.add_to(icon_test_all_radio_button, "cell 0 1");
        icon_test_random_radio_button.set_text("test random");
        panel2.add_to(icon_test_random_radio_button, "cell 0 2");
        icon_test_mriradio_button.set_text("test multi-resolution (Java 9+)");
        panel2.add_to(icon_test_mriradio_button, "cell 0 3");
        icon_test_dyn_mriradio_button.set_text("test dynamic multi-resolution (Java 9+)");
        panel2.add_to(icon_test_dyn_mriradio_button, "cell 0 4");
        this.add_to(panel2, "cell 1 1");
        panel5.set_border(titled_border("Color"));
        panel5.set_layout(Some(MigLayout::new(
            "ltr,hidemode 3,gap 0 0",
            "[left]",
            "[][][][]para[]",
        )));
        unified_background_check_box.set_text("unified background");
        panel5.add_to(unified_background_check_box, "cell 0 0");
        colorize_title_bar_check_box.set_text("colorize title bar");
        panel5.add_to(colorize_title_bar_check_box, "cell 0 1");
        colorize_menu_bar_check_box.set_text("colorize menu bar");
        panel5.add_to(colorize_menu_bar_check_box, "cell 0 2");
        colorize_menus_check_box.set_text("colorize menus");
        panel5.add_to(colorize_menus_check_box, "cell 0 3");
        translucent_window_background_check_box.set_text("translucent window background");
        panel5.add_to(translucent_window_background_check_box, "cell 0 4");
        this.add_to(panel5, "cell 2 1");
        open_dialog_button.set_text("Open Dialog");
        this.add_to(open_dialog_button, "cell 0 2 3 1");
        open_frame_button.set_text("Open Frame");
        open_frame_button.set_mnemonic('A');
        this.add_to(open_frame_button, "cell 0 2 3 1");
        type_normal_radio_button.set_text("Normal");
        type_normal_radio_button.set_selected(true);
        this.add_to(type_normal_radio_button, "cell 0 2 3 1");
        type_utility_radio_button.set_text("Utility");
        this.add_to(type_utility_radio_button, "cell 0 2 3 1");
        type_small_radio_button.set_text("Small");
        this.add_to(type_small_radio_button, "cell 0 2 3 1");
        show_rectangles_check_box.set_text("Show debug title bar rectangles");
        show_rectangles_check_box.set_selected(true);
        this.add_to(show_rectangles_check_box, "cell 0 3");
        this.add_to(h_spacer1, "cell 2 3 2 1");
        frame_state_label.set_text("Frame state:");
        this.add_to(frame_state_label, "cell 2 3 2 1,alignx right,growx 0");
        frame_state_field.set_text("n/a");
        set_bold(frame_state_field);
        this.add_to(frame_state_field, "cell 2 3 2 1,alignx right,growx 0");
        file_menu.set_text("File");
        file_menu.set_mnemonic('F');
        new_menu_item.set_text("New");
        new_menu_item.set_mnemonic('N');
        file_menu.add(new_menu_item);
        open_menu_item.set_text("Open");
        open_menu_item.set_mnemonic('O');
        file_menu.add(open_menu_item);
        file_menu.add_separator();
        close_menu_item.set_text("Close");
        close_menu_item.set_mnemonic('C');
        file_menu.add(close_menu_item);
        close_menu_item2.set_text("Close All");
        file_menu.add(close_menu_item2);
        file_menu.add_separator();
        exit_menu_item.set_text("Exit");
        exit_menu_item.set_mnemonic('X');
        file_menu.add(exit_menu_item);
        menu_bar.add(file_menu);
        edit_menu.set_text("Edit");
        edit_menu.set_mnemonic('E');
        undo_menu_item.set_text("Undo");
        undo_menu_item.set_accelerator(&menu_key("Z"));
        undo_menu_item.set_mnemonic('U');
        edit_menu.add(undo_menu_item);
        redo_menu_item.set_text("Redo");
        redo_menu_item.set_accelerator(&menu_key("Y"));
        redo_menu_item.set_mnemonic('R');
        edit_menu.add(redo_menu_item);
        edit_menu.add_separator();
        cut_menu_item.set_text("Cut");
        cut_menu_item.set_accelerator(&menu_key("X"));
        cut_menu_item.set_mnemonic('C');
        edit_menu.add(cut_menu_item);
        copy_menu_item.set_text("Copy");
        copy_menu_item.set_accelerator(&menu_key("C"));
        copy_menu_item.set_mnemonic('O');
        edit_menu.add(copy_menu_item);
        paste_menu_item.set_text("Paste");
        paste_menu_item.set_accelerator(&menu_key("V"));
        paste_menu_item.set_mnemonic('P');
        edit_menu.add(paste_menu_item);
        edit_menu.add_separator();
        delete_menu_item.set_text("Delete");
        delete_menu_item.set_accelerator("DELETE");
        delete_menu_item.set_mnemonic('D');
        edit_menu.add(delete_menu_item);
        menu_bar.add(edit_menu);
        view_menu.set_text("View");
        view_menu.set_mnemonic('V');
        check_box_menu_item1.set_text("Show Toolbar");
        check_box_menu_item1.set_selected(true);
        check_box_menu_item1.set_mnemonic('T');
        view_menu.add(check_box_menu_item1);
        menu1.set_text("Show View");
        menu1.set_mnemonic('V');
        sub_views_menu.set_text("Sub Views");
        sub_views_menu.set_mnemonic('S');
        sub_sub_views_menu.set_text("Sub sub Views");
        sub_sub_views_menu.set_mnemonic('U');
        error_log_view_menu_item.set_text("Error Log");
        error_log_view_menu_item.set_mnemonic('E');
        sub_sub_views_menu.add(error_log_view_menu_item);
        sub_views_menu.add(sub_sub_views_menu);
        search_view_menu_item.set_text("Search");
        search_view_menu_item.set_mnemonic('S');
        sub_views_menu.add(search_view_menu_item);
        menu1.add(sub_views_menu);
        project_view_menu_item.set_text("Project");
        project_view_menu_item.set_mnemonic('P');
        menu1.add(project_view_menu_item);
        structure_view_menu_item.set_text("Structure");
        structure_view_menu_item.set_mnemonic('T');
        menu1.add(structure_view_menu_item);
        properties_view_menu_item.set_text("Properties");
        properties_view_menu_item.set_mnemonic('O');
        menu1.add(properties_view_menu_item);
        view_menu.add(menu1);
        menu_bar.add(view_menu);
        help_menu.set_text("Help");
        help_menu.set_mnemonic('H');
        about_menu_item.set_text("About");
        about_menu_item.set_mnemonic('A');
        help_menu.add(about_menu_item);
        menu_bar.add(help_menu);
        let style_button_group = ButtonGroup::new();
        style_button_group.add(style_none_radio_button);
        style_button_group.add(style_frame_radio_button);
        style_button_group.add(style_plain_radio_button);
        style_button_group.add(style_info_radio_button);
        style_button_group.add(style_error_radio_button);
        style_button_group.add(style_question_radio_button);
        style_button_group.add(style_warning_radio_button);
        style_button_group.add(style_color_chooser_radio_button);
        style_button_group.add(style_file_chooser_radio_button);
        let icon_button_group = ButtonGroup::new();
        icon_button_group.add(icon_none_radio_button);
        icon_button_group.add(icon_test_all_radio_button);
        icon_button_group.add(icon_test_random_radio_button);
        icon_button_group.add(icon_test_mriradio_button);
        icon_button_group.add(icon_test_dyn_mriradio_button);
        let type_button_group = ButtonGroup::new();
        type_button_group.add(type_normal_radio_button);
        type_button_group.add(type_utility_radio_button);
        type_button_group.add(type_small_radio_button);
        Form {
            this,
            window_decorations_check_box,
            resizable_check_box,
            undecorated_check_box,
            full_screen_check_box,
            maximized_bounds_check_box,
            show_icon_check_box,
            title_bar_height_check_box,
            show_title_check_box,
            title_bar_height_field,
            show_iconify_check_box,
            show_maximize_check_box,
            show_close_check_box,
            full_window_content_check_box,
            full_window_content_buttons_bounds_label,
            full_window_content_buttons_bounds_field,
            menu_bar_check_box,
            menu_bar_embedded_check_box,
            menu_bar_visible_check_box,
            right_comp_check_box,
            right_stretch_comp_check_box,
            tall_comp_check_box,
            add_menu_button,
            add_glue_button,
            add_caption_button,
            add_text_field_button,
            remove_menu_button,
            change_menu_button,
            change_title_button,
            style_none_radio_button,
            style_frame_radio_button,
            style_plain_radio_button,
            style_info_radio_button,
            style_error_radio_button,
            style_question_radio_button,
            style_warning_radio_button,
            style_color_chooser_radio_button,
            style_file_chooser_radio_button,
            icon_none_radio_button,
            icon_test_all_radio_button,
            icon_test_random_radio_button,
            icon_test_mriradio_button,
            icon_test_dyn_mriradio_button,
            unified_background_check_box,
            colorize_title_bar_check_box,
            colorize_menu_bar_check_box,
            colorize_menus_check_box,
            translucent_window_background_check_box,
            type_normal_radio_button,
            type_utility_radio_button,
            type_small_radio_button,
            show_rectangles_check_box,
            frame_state_field,
            menu_bar,
            open_dialog_button,
            open_frame_button,
            new_menu_item,
            open_menu_item,
            close_menu_item,
            close_menu_item2,
            exit_menu_item,
            undo_menu_item,
            redo_menu_item,
            delete_menu_item,
            check_box_menu_item1,
            error_log_view_menu_item,
            search_view_menu_item,
            project_view_menu_item,
            structure_view_menu_item,
            properties_view_menu_item,
            about_menu_item,
        }
    }
}

pub struct FlatWindowDecorationsTest {
    form: Form,
    images: RefCell<Option<Vec<Image>>>,
}

impl Deref for FlatWindowDecorationsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatWindowDecorationsTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [window_decorations_check_box] => window_decorations_changed);
        connect!(self, on_action, [resizable_check_box] => resizable_changed);
        connect!(self, on_action, [undecorated_check_box] => undecorated_changed);
        connect!(self, on_action, [full_screen_check_box] => full_screen_changed);
        connect!(self, on_action, [maximized_bounds_check_box] => maximized_bounds_changed);
        connect!(self, on_action, [show_icon_check_box] => show_icon_changed);
        connect!(self, on_action, [title_bar_height_check_box] => title_bar_height_changed);
        connect!(self, on_action, [show_title_check_box] => show_title_changed);
        connect!(self, on_change, [title_bar_height_field] => title_bar_height_changed);
        connect!(self, on_action, [show_iconify_check_box] => show_iconify_changed);
        connect!(self, on_action, [show_maximize_check_box] => show_maximize_changed);
        connect!(self, on_action, [show_close_check_box] => show_close_changed);
        connect!(self, on_action, [full_window_content_check_box] => full_window_content_changed);
        connect!(self, on_action, [menu_bar_check_box] => menu_bar_changed);
        connect!(self, on_action, [menu_bar_embedded_check_box] => menu_bar_embedded_changed);
        connect!(self, on_action, [menu_bar_visible_check_box] => menu_bar_visible_changed);
        connect!(self, on_action, [right_comp_check_box] => right_comp_changed);
        connect!(self, on_action, [right_stretch_comp_check_box] => right_stretch_comp_changed);
        connect!(self, on_action, [tall_comp_check_box] => tall_comp_changed);
        connect!(self, on_action, [add_menu_button] => add_menu);
        connect!(self, on_action, [add_glue_button] => add_glue);
        connect!(self, on_action, [add_caption_button] => add_caption);
        connect!(self, on_action, [add_text_field_button] => add_text_field);
        connect!(self, on_action, [remove_menu_button] => remove_menu);
        connect!(self, on_action, [change_menu_button] => change_menu);
        connect!(self, on_action, [change_title_button] => change_title);
        connect!(self, on_action, [style_none_radio_button, style_frame_radio_button, style_plain_radio_button, style_info_radio_button, style_error_radio_button, style_question_radio_button, style_warning_radio_button, style_color_chooser_radio_button, style_file_chooser_radio_button] => decoration_style_changed);
        connect!(self, on_action, [icon_none_radio_button, icon_test_all_radio_button, icon_test_random_radio_button, icon_test_mriradio_button, icon_test_dyn_mriradio_button] => icon_changed);
        connect!(self, on_action, [unified_background_check_box] => unified_background_changed);
        connect!(self, on_action, [colorize_title_bar_check_box] => colorize_title_bar);
        connect!(self, on_action, [colorize_menu_bar_check_box] => colorize_menu_bar);
        connect!(self, on_action, [colorize_menus_check_box] => colorize_menus);
        connect!(self, on_action, [translucent_window_background_check_box] => translucent_window_background_changed);
        connect!(self, on_action, [open_dialog_button] => open_dialog);
        connect!(self, on_action, [open_frame_button] => open_frame);
        connect!(self, on_action, [show_rectangles_check_box] => show_rectangles);
        connect!(self, on_action, [new_menu_item, open_menu_item, close_menu_item, close_menu_item2, exit_menu_item, undo_menu_item, redo_menu_item, delete_menu_item, check_box_menu_item1, error_log_view_menu_item, search_view_menu_item, project_view_menu_item, structure_view_menu_item, properties_view_menu_item, about_menu_item] => menu_item_action_performed(c));
    }
}

const KEY_DEBUG_SHOW_RECTANGLES: &str = "FlatLaf.debug.titlebar.showRectangles";

fn random(n: usize) -> usize {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish() as usize % n
}

/// `Color.getHSBColor( hue, 1, 0.8f )`
fn hue_color(hue: f32) -> Color {
    let f = |n: f32| {
        let k = (n + hue.rem_euclid(1.0) * 6.0) % 6.0;
        (0.8 * (1.0 - k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
    };
    Color::rgb(f(5.0), f(3.0), f(1.0))
}

impl FlatWindowDecorationsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        if system_info::is_linux() {
            // enable custom window decorations
            window::set_default_frame_decorated(true);
            window::set_default_dialog_decorated(true);
            window::set_decorated(frame.this, true);
        }
        frame.apply_component_orientation_to_frame.set(true);

        ui_manager::put(KEY_DEBUG_SHOW_RECTANGLES, true);

        let mut images: Vec<Image> =
            ["test16.png", "test24.png", "test32.png", "test48.png", "test64.png", "test128.png"].iter().filter_map(|n| Some(image_icon(n)?.image.clone())).collect();
        // shuffle to test whether FlatLaf chooses the right size
        for i in (1..images.len()).rev() {
            images.swap(i, random(i + 1));
        }
        window::set_icon_images(frame.this, images);

        frame.set_content(|| {
            let t = Self::new();
            t.this.put_client_property(FRAME_MENU_BAR, Value::Object(Rc::new(t.menu_bar)));
            t.this
        });
    }

    pub fn new() -> Rc<FlatWindowDecorationsTest> {
        let t = Rc::new(FlatWindowDecorationsTest { form: Form::new(test_panel()), images: RefCell::default() });
        t.connect();
        let t2 = t.clone();
        on_update_ui(t.this, move || {
            if t2.translucent_window_background_check_box.is_selected() {
                t2.translucent_window_background_changed();
            }
        });
        // initialize when added to a window
        let t2 = t.clone();
        t.this.add_property_listener(Rc::new(move |_, name, old, new| {
            if name == "ancestor" && old.is_null() && !new.is_null() {
                let t = t2.clone();
                invoke_later(move || t.added_to_window());
            }
        }));
        t
    }

    fn window(&self) -> Option<Component> {
        self.this.window()
    }
    fn window_root_pane(&self) -> Option<Component> {
        window::root_pane(self.window()?)
    }
    fn put_root_property(&self, name: &str, value: impl Into<Value>) {
        if let Some(rp) = self.window_root_pane() {
            rp.put_client_property(name, value.into());
        }
    }

    fn added_to_window(self: Rc<Self>) {
        let Some(w) = self.this.is_alive().then(|| self.window()).flatten() else { return };
        let is_frame = w.kind() == Kind::Frame;

        self.menu_bar_check_box.set_selected(is_frame);
        self.maximized_bounds_check_box.set_enabled(is_frame);

        self.menu_bar_embedded_check_box.set_selected(ui_manager::get_bool("TitlePane.menuBarEmbedded"));
        self.unified_background_check_box.set_selected(ui_manager::get_bool("TitlePane.unifiedBackground"));

        for b in [self.add_menu_button, self.add_glue_button, self.remove_menu_button, self.change_menu_button, self.change_title_button] {
            b.set_enabled(self.menu_bar_check_box.is_enabled());
        }

        let has_icons = !window::icon_images(w).is_empty();
        for b in [self.icon_none_radio_button, self.icon_test_all_radio_button, self.icon_test_random_radio_button] {
            b.set_enabled(has_icons);
        }

        let Some(rp) = self.window_root_pane() else { return };
        // windows with title bars painted by the look and feel are also undecorated
        self.undecorated_check_box.set_selected(w.prop_bool("undecorated"));
        self.update_decoration_style_radio_buttons(rp);

        let t = self.clone();
        rp.add_property_listener(Rc::new(move |rp, name, _, new| {
            if !t.this.is_alive() {
                return;
            }
            match name {
                "windowDecorationStyle" => t.update_decoration_style_radio_buttons(rp),
                FULL_WINDOW_CONTENT_BUTTONS_BOUNDS => {
                    let bounds = new.as_object::<Rectangle>();
                    let s = bounds.map_or("null".to_string(), |b| format!("{}, {}   @ {}, {}", b.width, b.height, b.x, b.y));
                    t.full_window_content_buttons_bounds_field.set_text(&s);
                    t.full_window_content_buttons_bounds_label.set_enabled(bounds.is_some());
                    t.full_window_content_buttons_bounds_field.set_enabled(bounds.is_some());
                }
                _ => {}
            }
        }));

        if is_frame {
            self.update_frame_state();
            let t = self.clone();
            w.add_property_listener(Rc::new(move |_, name, _, _| {
                if t.this.is_alive() && matches!(name, "maximized" | "iconified" | "fullScreen") {
                    t.update_frame_state();
                }
            }));
        }
    }

    fn update_frame_state(&self) {
        let Some(w) = self.window() else { return };
        let states: Vec<&str> =
            [("iconified", "iconified"), ("maximized", "maximized"), ("fullScreen", "full-screen")].iter().filter(|(p, _)| w.prop_bool(p)).map(|s| s.1).collect();
        self.frame_state_field.set_text(&if states.is_empty() { "normal".to_string() } else { states.join(" ") });
    }

    fn decoration_style_buttons(&self) -> [(Component, i32); 9] {
        use window::decoration::*;
        [
            (self.style_none_radio_button, NONE),
            (self.style_frame_radio_button, FRAME),
            (self.style_plain_radio_button, PLAIN_DIALOG),
            (self.style_info_radio_button, INFORMATION_DIALOG),
            (self.style_error_radio_button, ERROR_DIALOG),
            (self.style_question_radio_button, QUESTION_DIALOG),
            (self.style_warning_radio_button, WARNING_DIALOG),
            (self.style_color_chooser_radio_button, COLOR_CHOOSER_DIALOG),
            (self.style_file_chooser_radio_button, FILE_CHOOSER_DIALOG),
        ]
    }
    fn update_decoration_style_radio_buttons(&self, root_pane: Component) {
        let style = root_pane.prop_int("windowDecorationStyle");
        if let Some((b, _)) = self.decoration_style_buttons().iter().find(|b| b.1 == style) {
            b.set_selected(true);
        }
    }

    fn window_decorations_changed(&self) {
        laf::set_use_native_window_decorations(self.window_decorations_check_box.is_selected());
    }

    fn unified_background_changed(&self) {
        ui_manager::put("TitlePane.unifiedBackground", self.unified_background_check_box.is_selected());
        if let Some(w) = self.window() {
            w.repaint();
        }
    }

    fn menu_bar_changed(&self) {
        if let Some(w) = self.window() {
            window::set_menu_bar(w, self.menu_bar_check_box.is_selected().then_some(self.menu_bar));
            w.revalidate();
            w.repaint();
        }
    }

    fn menu_bar_embedded_changed(&self) {
        self.put_root_property(MENU_BAR_EMBEDDED, self.menu_bar_embedded_check_box.is_selected());
    }

    fn menu_bar_visible_changed(&self) {
        self.menu_bar.set_visible(self.menu_bar_visible_check_box.is_selected());
    }

    fn right_comp_changed(&self) {
        self.remove_non_menus_from_menu_bar();

        if self.right_comp_check_box.is_selected() {
            self.right_stretch_comp_check_box.set_selected(false);
            self.tall_comp_check_box.set_selected(false);

            let my_button = Component::button("?");
            my_button.put_client_property(BUTTON_TYPE, BUTTON_TYPE_TOOLBAR_BUTTON);
            my_button.set_focusable(false);

            self.menu_bar.add(Component::glue());
            self.menu_bar.add(my_button);
        }

        self.menu_bar.revalidate();
        self.menu_bar.repaint();
    }

    fn right_stretch_comp_changed(&self) {
        self.remove_non_menus_from_menu_bar();

        if self.right_stretch_comp_check_box.is_selected() {
            self.right_comp_check_box.set_selected(false);
            self.tall_comp_check_box.set_selected(false);

            self.menu_bar.add(Component::glue());
            self.menu_bar.add(Component::progress_bar(0, 100, 0));
        }

        self.menu_bar.revalidate();
        self.menu_bar.repaint();
    }

    fn tall_comp_changed(&self) {
        self.remove_non_menus_from_menu_bar();

        if self.tall_comp_check_box.is_selected() {
            self.right_comp_check_box.set_selected(false);
            self.right_stretch_comp_check_box.set_selected(false);

            self.menu_bar.add(Component::button("<html>large<br>button<br>large<br>button</html>"));
        }

        self.menu_bar.revalidate();
        self.menu_bar.repaint();
    }

    fn remove_non_menus_from_menu_bar(&self) {
        for c in self.menu_bar.children().into_iter().rev().take_while(|c| c.kind() != Kind::Menu) {
            self.menu_bar.remove(c);
        }
    }

    fn colorize_title_bar(&self) {
        let color = |c: Color| if self.colorize_title_bar_check_box.is_selected() { Value::from(c) } else { Value::Null };
        self.put_root_property(TITLE_BAR_BACKGROUND, color(Color::GREEN));
        self.put_root_property(TITLE_BAR_FOREGROUND, color(Color::BLUE));
    }

    fn colorize_menu_bar(&self) {
        let colorize = self.colorize_menu_bar_check_box.is_selected();
        self.menu_bar.set_opaque(colorize);
        self.menu_bar.set_background(if colorize { Some(Color::from_rgb_u32(0xffccff)) } else { ui_manager::get_color("MenuBar.background") });
    }

    fn menus(&self) -> Vec<Component> {
        self.menu_bar.children().into_iter().filter(|c| c.kind() == Kind::Menu).collect()
    }

    fn colorize_menus(&self) {
        let colorize = self.colorize_menus_check_box.is_selected();
        for c in self.menus() {
            c.set_opaque(colorize);
            c.set_background(if colorize { Some(Color::from_rgb_u32(0xaaffff)) } else { ui_manager::get_color("Menu.background") });
        }
    }

    /// Native windows are always opaque; the translucent color is painted over black.
    fn translucent_window_background_changed(&self) {
        let selected = self.translucent_window_background_check_box.is_selected();
        if selected && !self.undecorated_check_box.is_selected() {
            self.undecorated_check_box.set_selected(true);
            self.undecorated_changed();
        }
        self.undecorated_check_box.set_enabled(!selected);

        let Some(w) = self.window() else { return };
        w.set_background(if selected { Some(Color::from_argb(0x64640000)) } else { ui_manager::get_color("control") });
        let mut c = Some(self.this);
        while let Some(x) = c.filter(|c| *c != w) {
            x.set_opaque(!selected);
            c = x.parent();
        }
    }

    fn add_menu(&self) {
        let menu = Component::menu("Hello");
        menu.add(Component::menu_item("world"));
        if self.colorize_menus_check_box.is_selected() {
            menu.set_opaque(true);
            menu.set_background(Some(Color::from_rgb_u32(0xaaffff)));
        }
        self.menu_bar.add(menu);
        self.menu_bar.revalidate();
    }

    fn add_glue(&self) {
        if self.menu_bar.children().iter().any(|c| c.kind() == Kind::Custom("")) {
            return;
        }
        self.menu_bar.add(Component::glue());
        self.menu_bar.revalidate();
    }

    fn add_caption(&self) {
        let caption = Component::label("Caption");
        caption.set_background(Some(Color::GREEN));
        caption.set_opaque(true);
        self.menu_bar.add(caption);
        self.menu_bar.revalidate();
    }

    fn add_text_field(&self) {
        let text_field = Component::text_field("text", 10);
        // centers the text field vertically
        let panel = Component::panel(MigLayout::new("insets 0", "[]", "[grow,center]"));
        panel.add_to(text_field, "cell 0 0");
        self.menu_bar.add(panel);
        self.menu_bar.revalidate();
    }

    fn remove_menu(&self) {
        if let Some(c) = self.menu_bar.children().last() {
            self.menu_bar.remove(*c);
            self.menu_bar.revalidate();
        }
    }

    fn change_menu(&self) {
        if let Some(m) = self.menu_bar.children().last().filter(|c| c.kind() == Kind::Menu) {
            m.set_text(&"1234567890abcdefghij"[..=random(20)]);
        }
    }

    fn change_title(&self) {
        if let Some(w) = self.window() {
            w.set_prop("title", format!("{} bla", w.prop_str("title").unwrap_or_default()));
        }
    }

    fn resizable_changed(&self) {
        if let Some(w) = self.window() {
            w.set_prop("resizable", self.resizable_check_box.is_selected());
        }
    }

    fn undecorated_changed(&self) {
        if let Some(w) = self.window() {
            w.set_prop("undecorated", self.undecorated_check_box.is_selected());
        }
    }

    fn maximized_bounds_changed(&self) {
        if let Some(w) = self.window().filter(|w| w.kind() == Kind::Frame) {
            window::set_maximized_bounds(w, self.maximized_bounds_check_box.is_selected().then_some(Rectangle::new(50, 100, 1000, 700)));
        }
    }

    fn full_screen_changed(&self) {
        if let Some(w) = self.window() {
            window::set_full_screen(w, self.full_screen_check_box.is_selected());
        }
    }

    fn menu_item_action_performed(&self, item: Component) {
        let this = self.this;
        invoke_later(move || {
            show_message_dialog(Some(this), item.text(), Some("Menu Item"), PLAIN_MESSAGE);
        });
    }

    fn open_dialog(&self) {
        let dialog = window::dialog(self.window(), "Dialog", true);
        self.init_window_type(dialog);
        self.open_window(dialog, &FlatWindowDecorationsTest::new());
    }
    fn open_frame(&self) {
        let comp = FlatWindowDecorationsTest::new();
        let frame = window::frame("Frame");
        self.init_window_type(frame);
        window::set_menu_bar(frame, Some(comp.menu_bar));
        self.open_window(frame, &comp);
    }
    fn open_window(&self, w: Component, content: &FlatWindowDecorationsTest) {
        window::set_close_operation(w, window::CloseOperation::Dispose);
        window::content_pane(w).add(content.this);
        window::pack(w);
        window::set_location_relative_to(w, Some(self.this));
        window::show(w);
    }

    fn init_window_type(&self, w: Component) {
        if self.type_utility_radio_button.is_selected() {
            window::set_window_type(w, window::WindowType::Utility);
        } else if self.type_small_radio_button.is_selected() {
            if let Some(rp) = window::root_pane(w) {
                rp.put_client_property(WINDOW_STYLE, WINDOW_STYLE_SMALL);
            }
        }
    }

    fn decoration_style_changed(&self) {
        let style = self.decoration_style_buttons().iter().find(|b| b.0.is_selected()).map_or(window::decoration::NONE, |b| b.1);
        if let Some(rp) = self.window_root_pane() {
            rp.set_prop("windowDecorationStyle", style);
        }
    }

    fn icon_changed(&self) {
        let Some(w) = self.window() else { return };
        let images = self.images.borrow_mut().get_or_insert_with(|| window::icon_images(w)).clone();

        if self.icon_none_radio_button.is_selected() {
            window::set_icon_images(w, vec![]);
        } else if self.icon_test_all_radio_button.is_selected() || self.icon_test_mriradio_button.is_selected() {
            window::set_icon_images(w, images);
        } else if self.icon_test_random_radio_button.is_selected() {
            if !images.is_empty() {
                window::set_icon_images(w, vec![images[random(images.len())].clone()]);
            }
        } else if self.icon_test_dyn_mriradio_button.is_selected() {
            // images show their size
            let image = |size: u32| {
                Image::paint(size, size, |g| {
                    g.set_color(hue_color((size as f32 - 16.0) / 64.0));
                    g.fill_rect(0, 0, size as i32, size as i32);
                    g.set_color(Color::WHITE);
                    g.set_font(&Font::new("Dialog", 0, (size as f32 * 0.8) as i32 as f32));
                    g.draw_string(&size.to_string(), 0.0, size as f32 - 2.0);
                })
            };
            window::set_icon_images(w, (8..=64).map(|i| i * 2).filter_map(image).collect());
        }
    }

    fn show_icon_changed(&self) {
        self.put_root_property(TITLE_BAR_SHOW_ICON, self.show_icon_check_box.checked().map_or(Value::Null, Value::Bool));
    }
    /// Shown by default.
    fn put_show(&self, name: &str, check_box: Component) {
        self.put_root_property(name, if check_box.is_selected() { Value::Null } else { Value::Bool(false) });
    }
    fn show_title_changed(&self) {
        self.put_show(TITLE_BAR_SHOW_TITLE, self.show_title_check_box);
    }
    fn show_iconify_changed(&self) {
        self.put_show(TITLE_BAR_SHOW_ICONIFFY, self.show_iconify_check_box);
    }
    fn show_maximize_changed(&self) {
        self.put_show(TITLE_BAR_SHOW_MAXIMIZE, self.show_maximize_check_box);
    }
    fn show_close_changed(&self) {
        self.put_show(TITLE_BAR_SHOW_CLOSE, self.show_close_check_box);
    }

    fn full_window_content_changed(&self) {
        let selected = self.full_window_content_check_box.is_selected();
        self.put_root_property(FULL_WINDOW_CONTENT, if selected { Value::Bool(true) } else { Value::Null });

        self.show_icon_check_box.set_enabled(!selected);
        self.show_title_check_box.set_enabled(!selected);
    }

    fn title_bar_height_changed(&self) {
        let enabled = self.title_bar_height_check_box.is_selected();
        self.title_bar_height_field.set_enabled(enabled);
        self.put_root_property(TITLE_BAR_HEIGHT, if enabled { self.title_bar_height_field.spinner_value() } else { Value::Null });
    }

    fn show_rectangles(&self) {
        if let Some(rp) = self.window_root_pane() {
            ui_manager::put(KEY_DEBUG_SHOW_RECTANGLES, self.show_rectangles_check_box.is_selected());
            rp.revalidate();
            rp.repaint();
        }
    }
}
