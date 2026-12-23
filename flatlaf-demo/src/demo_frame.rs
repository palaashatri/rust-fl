use std::cell::Cell;

use flatlaf::graphics::shape::Shape;
use flatlaf::icons::FlatIcon;
use flatlaf::laf::{self, system_properties};
use flatlaf::laf::themes::{create_core_laf, FlatLightLaf};
use flatlaf::laf::LookAndFeel;
use flatlaf::swing::file_chooser::FileSelectionMode;
use flatlaf::swing::system_file_chooser::{FileFilter, SystemFileChooser};
use flatlaf::ui::popup::screen_bounds;
use flatlaf::util::color_functions::{shade, tint};
use flatlaf::util::{system_info, ui_scale};
use flatlaf::Rectangle;
use flatlaf_extras::{animated_laf_change, desktop, svg_utils, ui_defaults_inspector};

use crate::basic_components_panel::BasicComponentsPanel;
use crate::control_bar::ControlBar;
use crate::data_components_panel::DataComponentsPanel;
use crate::extras_panel::ExtrasPanel;
use crate::hint_manager::{self, Hint};
use crate::intellijthemes::IJThemesPanel;
use crate::more_components_panel::MoreComponentsPanel;
use crate::new_dialog::NewDialog;
use crate::option_pane_panel::OptionPanePanel;
use crate::prelude::*;
use crate::tabs_panel::TabsPanel;
use crate::{demo_prefs, KEY_TAB};

pub struct Form {
    pub this: Component,
    pub menu_bar: Component,
    pub exit_menu_item: Component,
    pub scrolling_popup_menu: Component,
    pub html_menu_item: Component,
    pub zoom_menu: Component,
    pub font_menu: Component,
    pub options_menu: Component,
    pub window_decorations_check_box_menu_item: Component,
    pub menu_bar_embedded_check_box_menu_item: Component,
    pub unified_title_bar_menu_item: Component,
    pub show_title_bar_icon_menu_item: Component,
    pub underline_menu_selection_menu_item: Component,
    pub always_show_mnemonics_menu_item: Component,
    pub animated_laf_change_menu_item: Component,
    pub about_menu_item: Component,
    pub tool_bar: Component,
    pub tabbed_pane: Component,
    pub control_bar: Rc<ControlBar>,
    pub themes_panel: Rc<IJThemesPanel>,
    pub new_menu_item: Component,
    pub open_menu_item: Component,
    pub save_as_menu_item: Component,
    pub open_system_menu_item: Component,
    pub save_as_system_menu_item: Component,
    pub select_folder_system_menu_item: Component,
    pub clone_window_menu_item: Component,
    pub close_window_menu_item: Component,
    pub undo_menu_item: Component,
    pub redo_menu_item: Component,
    pub delete_menu_item: Component,
    pub check_box_menu_item1: Component,
    pub error_log_view_menu_item: Component,
    pub search_view_menu_item: Component,
    pub project_view_menu_item: Component,
    pub structure_view_menu_item: Component,
    pub properties_view_menu_item: Component,
    pub radio_button_menu_item1: Component,
    pub radio_button_menu_item2: Component,
    pub radio_button_menu_item3: Component,
    pub reset_zoom_menu_item: Component,
    pub incr_zoom_menu_item: Component,
    pub decr_zoom_menu_item: Component,
    pub restore_font_menu_item: Component,
    pub incr_font_menu_item: Component,
    pub decr_font_menu_item: Component,
    pub show_hints_menu_item: Component,
    pub show_uidefaults_inspector_menu_item: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let menu_bar = Component::menu_bar();
        let file_menu = Component::menu("");
        let new_menu_item = Component::menu_item("");
        let open_menu_item = Component::menu_item("");
        let save_as_menu_item = Component::menu_item("");
        let open_system_menu_item = Component::menu_item("");
        let save_as_system_menu_item = Component::menu_item("");
        let select_folder_system_menu_item = Component::menu_item("");
        let clone_window_menu_item = Component::menu_item("");
        let close_window_menu_item = Component::menu_item("");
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
        let scrolling_popup_menu = Component::menu("");
        let menu_item2 = Component::menu_item("");
        let html_menu_item = Component::menu_item("");
        let radio_button_menu_item1 = Component::radio_button_menu_item("", false);
        let radio_button_menu_item2 = Component::radio_button_menu_item("", false);
        let radio_button_menu_item3 = Component::radio_button_menu_item("", false);
        let zoom_menu = Component::menu("");
        let reset_zoom_menu_item = Component::menu_item("");
        let incr_zoom_menu_item = Component::menu_item("");
        let decr_zoom_menu_item = Component::menu_item("");
        let font_menu = Component::menu("");
        let restore_font_menu_item = Component::menu_item("");
        let incr_font_menu_item = Component::menu_item("");
        let decr_font_menu_item = Component::menu_item("");
        let options_menu = Component::menu("");
        let window_decorations_check_box_menu_item = Component::check_box_menu_item("", false);
        let menu_bar_embedded_check_box_menu_item = Component::check_box_menu_item("", false);
        let unified_title_bar_menu_item = Component::check_box_menu_item("", false);
        let show_title_bar_icon_menu_item = Component::check_box_menu_item("", false);
        let underline_menu_selection_menu_item = Component::check_box_menu_item("", false);
        let always_show_mnemonics_menu_item = Component::check_box_menu_item("", false);
        let animated_laf_change_menu_item = Component::check_box_menu_item("", false);
        let show_hints_menu_item = Component::menu_item("");
        let show_uidefaults_inspector_menu_item = Component::menu_item("");
        let help_menu = Component::menu("");
        let about_menu_item = Component::menu_item("");
        let tool_bar_panel = Component::panel(FlowLayout::centered());
        let mac_full_window_content_buttons_placeholder = Component::panel(FlowLayout::centered());
        let tool_bar = Component::tool_bar(HORIZONTAL);
        let back_button = Component::button("");
        let forward_button = Component::button("");
        let cut_button = Component::button("");
        let copy_button = Component::button("");
        let paste_button = Component::button("");
        let refresh_button = Component::button("");
        let show_toggle_button = Component::toggle_button("");
        let content_panel = Component::panel(FlowLayout::centered());
        let tabbed_pane = Component::tabbed_pane();
        let basic_components_panel = BasicComponentsPanel::new().this;
        let more_components_panel = MoreComponentsPanel::new().this;
        let data_components_panel = DataComponentsPanel::new().this;
        let tabs_panel = TabsPanel::new().this;
        let option_pane_panel = OptionPanePanel::new().this;
        let extras_panel = ExtrasPanel::new().this;
        let control_bar = ControlBar::new();
        let themes_panel_panel = Component::panel(FlowLayout::centered());
        let win_full_window_content_buttons_placeholder = Component::panel(FlowLayout::centered());
        let themes_panel = IJThemesPanel::new();
        this.set_prop("title", "FlatLaf Demo");
        let content_pane = window::content_pane(this);
        content_pane.set_layout(Some(BorderLayout::new(0, 0)));
        file_menu.set_text("File");
        file_menu.set_mnemonic('F');
        new_menu_item.set_text("New");
        new_menu_item.set_accelerator(&menu_key("N"));
        new_menu_item.set_mnemonic('N');
        file_menu.add(new_menu_item);
        open_menu_item.set_text("Open...");
        open_menu_item.set_accelerator(&menu_key("O"));
        open_menu_item.set_mnemonic('O');
        file_menu.add(open_menu_item);
        save_as_menu_item.set_text("Save As...");
        save_as_menu_item.set_accelerator(&menu_key("S"));
        save_as_menu_item.set_mnemonic('S');
        file_menu.add(save_as_menu_item);
        file_menu.add_separator();
        open_system_menu_item.set_text("Open (System)...");
        open_system_menu_item.set_accelerator(&menu_key("shift O"));
        file_menu.add(open_system_menu_item);
        save_as_system_menu_item.set_text("Save As (System)...");
        save_as_system_menu_item.set_accelerator(&menu_key("shift S"));
        file_menu.add(save_as_system_menu_item);
        select_folder_system_menu_item.set_text("Select Folder (System)...");
        select_folder_system_menu_item.set_accelerator(&menu_key("shift F"));
        file_menu.add(select_folder_system_menu_item);
        file_menu.add_separator();
        clone_window_menu_item.set_text("Clone Window");
        file_menu.add(clone_window_menu_item);
        close_window_menu_item.set_text("Close Window");
        close_window_menu_item.set_accelerator(&menu_key("W"));
        close_window_menu_item.set_mnemonic('C');
        file_menu.add(close_window_menu_item);
        file_menu.add_separator();
        exit_menu_item.set_text("Exit");
        exit_menu_item.set_accelerator(&menu_key("Q"));
        exit_menu_item.set_mnemonic('X');
        file_menu.add(exit_menu_item);
        menu_bar.add(file_menu);
        edit_menu.set_text("Edit");
        edit_menu.set_mnemonic('E');
        undo_menu_item.set_text("Undo");
        undo_menu_item.set_accelerator(&menu_key("Z"));
        undo_menu_item.set_mnemonic('U');
        undo_menu_item.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/undo.svg"));
        edit_menu.add(undo_menu_item);
        redo_menu_item.set_text("Redo");
        redo_menu_item.set_accelerator(&menu_key("Y"));
        redo_menu_item.set_mnemonic('R');
        redo_menu_item.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/redo.svg"));
        edit_menu.add(redo_menu_item);
        edit_menu.add_separator();
        cut_menu_item.set_text("Cut");
        cut_menu_item.set_accelerator(&menu_key("X"));
        cut_menu_item.set_mnemonic('C');
        cut_menu_item.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/menu-cut.svg"));
        edit_menu.add(cut_menu_item);
        copy_menu_item.set_text("Copy");
        copy_menu_item.set_accelerator(&menu_key("C"));
        copy_menu_item.set_mnemonic('O');
        copy_menu_item.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/copy.svg"));
        edit_menu.add(copy_menu_item);
        paste_menu_item.set_text("Paste");
        paste_menu_item.set_accelerator(&menu_key("V"));
        paste_menu_item.set_mnemonic('P');
        paste_menu_item.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/menu-paste.svg"));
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
        scrolling_popup_menu.set_text("Scrolling Popup Menu");
        view_menu.add(scrolling_popup_menu);
        menu_item2.set_text("Disabled Item");
        menu_item2.set_enabled(false);
        view_menu.add(menu_item2);
        html_menu_item.set_text("<html>some <b color=\"red\">HTML</b> <i color=\"blue\">text</i></html>");
        view_menu.add(html_menu_item);
        view_menu.add_separator();
        radio_button_menu_item1.set_text("Details");
        radio_button_menu_item1.set_selected(true);
        radio_button_menu_item1.set_mnemonic('D');
        view_menu.add(radio_button_menu_item1);
        radio_button_menu_item2.set_text("Small Icons");
        radio_button_menu_item2.set_mnemonic('S');
        view_menu.add(radio_button_menu_item2);
        radio_button_menu_item3.set_text("Large Icons");
        radio_button_menu_item3.set_mnemonic('L');
        view_menu.add(radio_button_menu_item3);
        menu_bar.add(view_menu);
        zoom_menu.set_text("Zoom");
        reset_zoom_menu_item.set_text("Reset Zoom");
        reset_zoom_menu_item.set_accelerator(&menu_key("0"));
        zoom_menu.add(reset_zoom_menu_item);
        incr_zoom_menu_item.set_text("Zoom In");
        incr_zoom_menu_item.set_accelerator(&menu_key("PLUS"));
        zoom_menu.add(incr_zoom_menu_item);
        decr_zoom_menu_item.set_text("Zoom Out");
        decr_zoom_menu_item.set_accelerator(&menu_key("MINUS"));
        zoom_menu.add(decr_zoom_menu_item);
        menu_bar.add(zoom_menu);
        font_menu.set_text("Font");
        restore_font_menu_item.set_text("Restore Font");
        restore_font_menu_item.set_accelerator(&menu_key("alt 0"));
        font_menu.add(restore_font_menu_item);
        incr_font_menu_item.set_text("Increase Font Size");
        incr_font_menu_item.set_accelerator(&menu_key("alt PLUS"));
        font_menu.add(incr_font_menu_item);
        decr_font_menu_item.set_text("Decrease Font Size");
        decr_font_menu_item.set_accelerator(&menu_key("alt MINUS"));
        font_menu.add(decr_font_menu_item);
        menu_bar.add(font_menu);
        options_menu.set_text("Options");
        window_decorations_check_box_menu_item.set_text("Window decorations");
        options_menu.add(window_decorations_check_box_menu_item);
        menu_bar_embedded_check_box_menu_item.set_text("Embedded menu bar");
        options_menu.add(menu_bar_embedded_check_box_menu_item);
        unified_title_bar_menu_item.set_text("Unified window title bar");
        options_menu.add(unified_title_bar_menu_item);
        show_title_bar_icon_menu_item.set_text("Show window title bar icon");
        options_menu.add(show_title_bar_icon_menu_item);
        underline_menu_selection_menu_item.set_text("Use underline menu selection");
        options_menu.add(underline_menu_selection_menu_item);
        always_show_mnemonics_menu_item.set_text("Always show mnemonics");
        options_menu.add(always_show_mnemonics_menu_item);
        animated_laf_change_menu_item.set_text("Animated Laf Change");
        animated_laf_change_menu_item.set_selected(true);
        options_menu.add(animated_laf_change_menu_item);
        show_hints_menu_item.set_text("Show hints");
        options_menu.add(show_hints_menu_item);
        show_uidefaults_inspector_menu_item.set_text("Show UI Defaults Inspector");
        options_menu.add(show_uidefaults_inspector_menu_item);
        menu_bar.add(options_menu);
        help_menu.set_text("Help");
        help_menu.set_mnemonic('H');
        about_menu_item.set_text("About");
        about_menu_item.set_mnemonic('A');
        help_menu.add(about_menu_item);
        menu_bar.add(help_menu);
        window::set_menu_bar(this, Some(menu_bar));
        tool_bar_panel.set_layout(Some(BorderLayout::new(0, 0)));
        mac_full_window_content_buttons_placeholder.set_layout(Some(FlowLayout::centered()));
        tool_bar_panel.add_to(mac_full_window_content_buttons_placeholder, WEST);
        tool_bar.set_prop("margin", Insets::new(3, 3, 3, 3));
        back_button.set_tooltip_text(Some("Back"));
        back_button.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/back.svg"));
        tool_bar.add(back_button);
        forward_button.set_tooltip_text(Some("Forward"));
        forward_button.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/forward.svg"));
        tool_bar.add(forward_button);
        tool_bar.add_separator();
        cut_button.set_tooltip_text(Some("Cut"));
        cut_button.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/menu-cut.svg"));
        tool_bar.add(cut_button);
        copy_button.set_tooltip_text(Some("Copy"));
        copy_button.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/copy.svg"));
        tool_bar.add(copy_button);
        paste_button.set_tooltip_text(Some("Paste"));
        paste_button.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/menu-paste.svg"));
        tool_bar.add(paste_button);
        tool_bar.add_separator();
        refresh_button.set_tooltip_text(Some("Refresh"));
        refresh_button.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/refresh.svg"));
        tool_bar.add(refresh_button);
        tool_bar.add_separator();
        show_toggle_button.set_selected(true);
        show_toggle_button.set_tooltip_text(Some("Show Details"));
        show_toggle_button.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/show.svg"));
        tool_bar.add(show_toggle_button);
        tool_bar_panel.add_to(tool_bar, BORDER_CENTER);
        content_pane.add_to(tool_bar_panel, NORTH);
        content_panel.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[grow,fill]",
            "[grow,fill]",
        )));
        tabbed_pane.set_tab_layout_policy(SCROLL_TAB_LAYOUT);
        tabbed_pane.add_tab("Basic Components", basic_components_panel);
        tabbed_pane.add_tab("More Components", more_components_panel);
        tabbed_pane.add_tab("Data Components", data_components_panel);
        tabbed_pane.add_tab("Tabs", tabs_panel);
        tabbed_pane.add_tab("Option Pane", option_pane_panel);
        tabbed_pane.add_tab("Extras", extras_panel);
        content_panel.add_to(tabbed_pane, "cell 0 0");
        content_pane.add_to(content_panel, BORDER_CENTER);
        content_pane.add_to(control_bar.this, SOUTH);
        themes_panel_panel.set_layout(Some(BorderLayout::new(0, 0)));
        win_full_window_content_buttons_placeholder.set_layout(Some(FlowLayout::centered()));
        themes_panel_panel.add_to(win_full_window_content_buttons_placeholder, NORTH);
        themes_panel_panel.add_to(themes_panel.this, BORDER_CENTER);
        content_pane.add_to(themes_panel_panel, EAST);
        let button_group1 = ButtonGroup::new();
        button_group1.add(radio_button_menu_item1);
        button_group1.add(radio_button_menu_item2);
        button_group1.add(radio_button_menu_item3);
        text_action(cut_menu_item, Component::cut);
        text_action(copy_menu_item, Component::copy);
        text_action(paste_menu_item, Component::paste);

        // on macOS, panel left to toolBar is a placeholder for title bar buttons in fullWindowContent mode
        mac_full_window_content_buttons_placeholder.put_client_property(FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER, "mac zeroInFullScreen");
        // on Windows/Linux, panel above themesPanel is a placeholder for title bar buttons in fullWindowContent mode
        win_full_window_content_buttons_placeholder.put_client_property(FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER, "win");

        // remove contentPanel bottom insets
        with_mig_layout(content_panel, |l| l.set_layout_constraints("insets dialog dialog 0 dialog,hidemode 3"));
        Form {
            this,
            menu_bar,
            exit_menu_item,
            scrolling_popup_menu,
            html_menu_item,
            zoom_menu,
            font_menu,
            options_menu,
            window_decorations_check_box_menu_item,
            menu_bar_embedded_check_box_menu_item,
            unified_title_bar_menu_item,
            show_title_bar_icon_menu_item,
            underline_menu_selection_menu_item,
            always_show_mnemonics_menu_item,
            animated_laf_change_menu_item,
            about_menu_item,
            tool_bar,
            tabbed_pane,
            control_bar,
            themes_panel,
            new_menu_item,
            open_menu_item,
            save_as_menu_item,
            open_system_menu_item,
            save_as_system_menu_item,
            select_folder_system_menu_item,
            clone_window_menu_item,
            close_window_menu_item,
            undo_menu_item,
            redo_menu_item,
            delete_menu_item,
            check_box_menu_item1,
            error_log_view_menu_item,
            search_view_menu_item,
            project_view_menu_item,
            structure_view_menu_item,
            properties_view_menu_item,
            radio_button_menu_item1,
            radio_button_menu_item2,
            radio_button_menu_item3,
            reset_zoom_menu_item,
            incr_zoom_menu_item,
            decr_zoom_menu_item,
            restore_font_menu_item,
            incr_font_menu_item,
            decr_font_menu_item,
            show_hints_menu_item,
            show_uidefaults_inspector_menu_item,
        }
    }
}

pub struct DemoFrame {
    form: Form,
    initial_font_menu_item_count: usize,
    accent_color_label: Component,
    accent_color_buttons: Vec<Component>,
}

impl Deref for DemoFrame {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl DemoFrame {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [new_menu_item] => new_action_performed);
        connect!(self, on_action, [open_menu_item] => open_action_performed);
        connect!(self, on_action, [save_as_menu_item] => save_as_action_performed);
        connect!(self, on_action, [open_system_menu_item] => open_system_action_performed);
        connect!(self, on_action, [save_as_system_menu_item] => save_as_system_action_performed);
        connect!(self, on_action, [select_folder_system_menu_item] => select_folder_system_action_performed);
        connect!(self, on_action, [clone_window_menu_item] => clone_window_action_performed);
        connect!(self, on_action, [close_window_menu_item] => close_window_action_performed);
        connect!(self, on_action, [exit_menu_item] => exit_action_performed);
        connect!(self, on_action, [undo_menu_item, redo_menu_item, delete_menu_item, check_box_menu_item1, error_log_view_menu_item, search_view_menu_item, project_view_menu_item, structure_view_menu_item, properties_view_menu_item, radio_button_menu_item1, radio_button_menu_item2, radio_button_menu_item3] => menu_item_action_performed(c));
        connect!(self, on_action, [reset_zoom_menu_item] => zoom_reset);
        connect!(self, on_action, [incr_zoom_menu_item] => zoom_in);
        connect!(self, on_action, [decr_zoom_menu_item] => zoom_out);
        connect!(self, on_action, [restore_font_menu_item] => restore_font);
        connect!(self, on_action, [incr_font_menu_item] => incr_font);
        connect!(self, on_action, [decr_font_menu_item] => decr_font);
        connect!(self, on_action, [window_decorations_check_box_menu_item] => window_decorations_changed);
        connect!(self, on_action, [menu_bar_embedded_check_box_menu_item] => menu_bar_embedded_changed);
        connect!(self, on_action, [unified_title_bar_menu_item] => unified_title_bar);
        connect!(self, on_action, [show_title_bar_icon_menu_item] => show_title_bar_icon);
        connect!(self, on_action, [underline_menu_selection_menu_item] => underline_menu_selection);
        connect!(self, on_action, [always_show_mnemonics_menu_item] => always_show_mnemonics);
        connect!(self, on_action, [animated_laf_change_menu_item] => animated_laf_change_changed);
        connect!(self, on_action, [show_hints_menu_item] => show_hints_changed);
        connect!(self, on_action, [show_uidefaults_inspector_menu_item] => show_uidefaults_inspector);
        connect!(self, on_action, [about_menu_item] => about_action_performed);
        connect!(self, on_change, [tabbed_pane] => selected_tab_changed);
    }
}

const ACCENT_COLORS: [(&str, &str); 7] = [
    ("Demo.accent.default", "Default"),
    ("Demo.accent.blue", "Blue"),
    ("Demo.accent.purple", "Purple"),
    ("Demo.accent.red", "Red"),
    ("Demo.accent.orange", "Orange"),
    ("Demo.accent.yellow", "Yellow"),
    ("Demo.accent.green", "Green"),
];

thread_local! {
    static ACCENT_COLOR: Cell<Option<Color>> = const { Cell::new(None) };
    static NEXT_WINDOW_NUMBER: Cell<i32> = const { Cell::new(2) };
}

impl DemoFrame {
    pub fn new() -> Rc<DemoFrame> {
        let tab_index = demo_prefs::state().get_int(KEY_TAB, 0);
        let form = Form::new(window::frame("FlatLaf Demo"));
        let mut t = DemoFrame { initial_font_menu_item_count: form.font_menu.popup_menu().child_count(), form, accent_color_label: Component::label("Accent color: "), accent_color_buttons: Vec::new() };
        t.init_accent_color_buttons();
        t.init_menus();
        t.init_full_window_content();
        let t = Rc::new(t);
        t.connect();
        for b in &t.accent_color_buttons {
            let weak = Rc::downgrade(&t);
            b.on_action(move |_| {
                if let Some(t) = weak.upgrade() {
                    t.accent_color_changed();
                }
            });
        }
        t.init_zoom_menu_items();
        t.update_font_menu_items();
        t.control_bar.initialize(&t, t.tabbed_pane);
        t.themes_panel.install_window_listener(t.this);
        t.update_accent_color_buttons();
        let weak = Rc::downgrade(&t);
        on_ui_manager_change(t.this, move |name| {
            if name == "lookAndFeel" {
                if let Some(t) = weak.upgrade() {
                    t.update_accent_color_buttons();
                }
            }
        });

        window::set_close_operation(t.this, window::CloseOperation::Dispose);
        window::set_icon_images(t.this, svg_utils::create_window_icon_images("com/formdev/flatlaf/demo/FlatLaf.svg"));
        if let Some(i) = usize::try_from(tab_index).ok().filter(|&i| i < t.tabbed_pane.tab_count()) {
            t.tabbed_pane.set_selected_tab(Some(i));
        }

        // macOS  (see https://www.formdev.com/flatlaf/macos/)
        if system_info::is_macos() {
            // hide menu items that are in macOS application menu
            t.exit_menu_item.set_visible(false);
            t.about_menu_item.set_visible(false);
            // do not use HTML text in menu items because this is not supported in macOS screen menu
            t.html_menu_item.set_text("some text");
        }

        // integrate into macOS screen menu
        let w = t.this;
        desktop::set_about_handler(move || about(w));
        desktop::set_preferences_handler(move || show_preferences(w));
        // here we could show a "Do you really want to quit?" dialog
        desktop::set_quit_handler(|response| response.perform_quit());

        let weak = Rc::downgrade(&t);
        invoke_later(move || {
            if let Some(t) = weak.upgrade().filter(|t| t.this.is_alive()) {
                t.show_hints();
            }
        });
        t
    }

    fn init_menus(&self) {
        // add "Users" button to menubar
        let users_button = FlatButton::new("");
        users_button.set_icon(demo_icon("users"));
        users_button.set_button_type(ButtonType::ToolBarButton);
        users_button.set_focusable(false);
        let w = self.this;
        users_button.on_action(move |_| {
            option_pane::show_message_dialog(Some(w), "Hello User! How are you?", Some("User"), INFORMATION_MESSAGE);
        });
        self.menu_bar.add(Component::glue());
        self.menu_bar.add(*users_button);

        for s in ["Large menus are scrollable", "Use mouse wheel to scroll", "Or use up/down arrows at top/bottom"] {
            self.scrolling_popup_menu.add(Component::menu_item(s));
        }
        for i in 1..=100 {
            self.scrolling_popup_menu.add(Component::menu_item(&format!("Item {i}")));
        }

        if supports_window_decorations() {
            self.window_decorations_check_box_menu_item.set_selected(if system_info::is_linux() { window::is_default_frame_decorated() } else { laf::is_use_native_window_decorations() });
            self.menu_bar_embedded_check_box_menu_item.set_selected(ui_manager::get_bool("TitlePane.menuBarEmbedded"));
            self.unified_title_bar_menu_item.set_selected(ui_manager::get_bool("TitlePane.unifiedBackground"));
            self.show_title_bar_icon_menu_item.set_selected(ui_manager::get_bool("TitlePane.showIcon"));
        } else {
            for c in self.window_decoration_menu_items() {
                unsupported(c);
            }
        }
        if system_info::is_macos() {
            unsupported(self.underline_menu_selection_menu_item);
        }
        self.animated_laf_change_menu_item.set_selected(system_properties::get_boolean("flatlaf.animatedLafChange", true));
    }

    fn window_decoration_menu_items(&self) -> [Component; 4] {
        [self.window_decorations_check_box_menu_item, self.menu_bar_embedded_check_box_menu_item, self.unified_title_bar_menu_item, self.show_title_bar_icon_menu_item]
    }

    //---- hints ----

    fn show_hints(&self) {
        let hint = |message, owner, position, prefs_key, next: Option<Hint>| Hint { message, owner, position, prefs_key, next: next.map(Box::new) };
        let font_menu = hint("Use 'Font' menu to increase/decrease font size or try different fonts.", self.font_menu, BOTTOM, "hint.fontMenu", None);
        let options_menu = hint("Use 'Options' menu to try out various FlatLaf options.", self.options_menu, BOTTOM, "hint.optionsMenu", Some(font_menu));
        hint_manager::show_hint(hint("Use 'Themes' list to try out various themes.", self.themes_panel.this, LEFT, "hint.themesPanel", Some(options_menu)));
    }

    fn show_hints_changed(&self) {
        hint_manager::hide_all_hints();
        for key in ["hint.fontMenu", "hint.optionsMenu", "hint.themesPanel"] {
            demo_prefs::state().remove(key);
        }
        self.show_hints();
    }

    fn show_uidefaults_inspector(&self) {
        ui_defaults_inspector::show();
    }

    //---- file menu ----

    fn new_action_performed(&self) {
        window::show(NewDialog::new(self.this).this);
    }
    fn open_action_performed(&self) {
        Component::file_chooser(None).show_open_dialog(Some(self.this), |c, _| c.dispose());
    }
    fn save_as_action_performed(&self) {
        Component::file_chooser(None).show_save_dialog(Some(self.this), |c, _| c.dispose());
    }
    fn open_system_action_performed(&self) {
        let c = SystemFileChooser::new();
        c.set_multi_selection(true);
        c.add_choosable_file_filter(FileFilter::extensions("Text Files", &["txt", "md"]));
        c.add_choosable_file_filter(FileFilter::extensions("PDF Files", &["pdf"]));
        c.add_choosable_file_filter(FileFilter::extensions("Archives", &["zip", "tar", "jar", "7z"]));
        c.show_open_dialog(Some(self.this), |c, approved| {
            for f in c.selected_files().iter().filter(|_| approved) {
                println!("{}", f.display());
            }
        });
    }
    fn save_as_system_action_performed(&self) {
        let c = SystemFileChooser::new();
        c.add_choosable_file_filter(FileFilter::extensions("Text Files", &["txt", "md"]));
        c.add_choosable_file_filter(FileFilter::extensions("Images", &["png", "gif", "jpg"]));
        c.show_save_dialog(Some(self.this), print_selected_file);
    }
    fn select_folder_system_action_performed(&self) {
        let c = SystemFileChooser::new();
        c.set_file_selection_mode(FileSelectionMode::DirectoriesOnly);
        c.show_open_dialog(Some(self.this), print_selected_file);
    }
    fn clone_window_action_performed(&self) {
        let f = DemoFrame::new();
        let n = NEXT_WINDOW_NUMBER.replace(NEXT_WINDOW_NUMBER.get() + 1);
        f.this.set_prop("title", format!("FlatLaf Demo {n}"));
        for (from, to) in [
            (self.window_decorations_check_box_menu_item, f.window_decorations_check_box_menu_item),
            (self.menu_bar_embedded_check_box_menu_item, f.menu_bar_embedded_check_box_menu_item),
            (self.unified_title_bar_menu_item, f.unified_title_bar_menu_item),
            (self.show_title_bar_icon_menu_item, f.show_title_bar_icon_menu_item),
            (self.underline_menu_selection_menu_item, f.underline_menu_selection_menu_item),
            (self.always_show_mnemonics_menu_item, f.always_show_mnemonics_menu_item),
            (self.animated_laf_change_menu_item, f.animated_laf_change_menu_item),
        ] {
            share_state(from, to);
        }
        window::pack(f.this);
        f.this.set_location(self.this.x() + 100, self.this.y() + 50);
        window::show(f.this);
    }
    fn close_window_action_performed(&self) {
        window::request_close(self.this);
    }
    fn exit_action_performed(&self) {
        flatlaf_winit::exit();
    }
    fn about_action_performed(&self) {
        about(self.this);
    }

    fn selected_tab_changed(&self) {
        demo_prefs::state().put_int(KEY_TAB, self.tabbed_pane.selected_tab().map_or(-1, |i| i as i32));
    }

    fn menu_item_action_performed(&self, item: Component) {
        let (w, message) = (self.this, item.action_command());
        invoke_later(move || {
            option_pane::show_message_dialog(Some(w), message, Some("Menu Item"), PLAIN_MESSAGE);
        });
    }

    //---- options menu ----

    fn window_decorations_changed(&self) {
        let decorated = self.window_decorations_check_box_menu_item.is_selected();

        // change window decoration of all frames and dialogs
        if system_info::is_linux() {
            // enable custom window decorations
            window::set_default_frame_decorated(decorated);
            window::set_default_dialog_decorated(decorated);

            // the undecorated state of a frame can only be changed while it is not visible
            for w in window::windows().into_iter().filter(|w| w.kind() == Kind::Frame) {
                window::set_decorated(w, decorated);
            }
        } else {
            laf::set_use_native_window_decorations(decorated);
        }
        for c in &self.window_decoration_menu_items()[1..] {
            c.set_enabled(decorated);
        }
    }
    fn menu_bar_embedded_changed(&self) {
        ui_manager::put("TitlePane.menuBarEmbedded", self.menu_bar_embedded_check_box_menu_item.is_selected());
        laf::revalidate_and_repaint_all_frames_and_dialogs();
    }
    fn unified_title_bar(&self) {
        ui_manager::put("TitlePane.unifiedBackground", self.unified_title_bar_menu_item.is_selected());
        laf::repaint_all_frames_and_dialogs();
    }
    fn show_title_bar_icon(&self) {
        let show_icon = self.show_title_bar_icon_menu_item.is_selected();
        // for main frame (because already created)
        if let Some(rp) = window::root_pane(self.this) {
            rp.put_client_property(TITLE_BAR_SHOW_ICON, show_icon);
        }
        // for other not yet created frames/dialogs
        ui_manager::put("TitlePane.showIcon", show_icon);
    }
    fn underline_menu_selection(&self) {
        ui_manager::put("MenuItem.selectionType", self.underline_menu_selection_menu_item.is_selected().then_some("underline"));
    }
    fn always_show_mnemonics(&self) {
        ui_manager::put("Component.hideMnemonics", !self.always_show_mnemonics_menu_item.is_selected());
        self.this.repaint();
    }
    fn animated_laf_change_changed(&self) {
        system_properties::set("flatlaf.animatedLafChange", &self.animated_laf_change_menu_item.is_selected().to_string());
    }

    //---- zoom menu ----

    fn init_zoom_menu_items(&self) {
        // add supported zoom factors to "Zoom" menu
        ui_scale::set_supported_zoom_factors(&[0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.75, 2.0]);
        let group = ButtonGroup::new();
        let mut items = Vec::new();
        self.zoom_menu.add_separator();
        for f in ui_scale::supported_zoom_factors() {
            let item = Component::check_box_menu_item(&format!("{}%", (f * 100.0).round() as i32), f == ui_scale::zoom_factor());
            item.on_action(move |_| {
                if ui_scale::set_zoom_factor(f) {
                    laf::update_ui();
                }
            });
            self.zoom_menu.add(item);
            group.add(item);
            items.push((f, item));
        }

        // update menu item selection if zoom factor changed
        let w = self.this;
        on_scale_change(w, move |name, old, new| {
            if name == ui_scale::PROP_ZOOM_FACTOR {
                let zoom_factor = ui_scale::zoom_factor();
                if let Some((_, item)) = items.iter().find(|(f, _)| *f == zoom_factor) {
                    item.set_selected(true);
                }
                zoom_window_bounds(w, old, new);
            }
        });
    }
    fn zoom_reset(&self) {
        if ui_scale::zoom_reset() {
            laf::update_ui();
        }
    }
    fn zoom_in(&self) {
        if ui_scale::zoom_in() {
            laf::update_ui();
        }
    }
    fn zoom_out(&self) {
        if ui_scale::zoom_out() {
            laf::update_ui();
        }
    }

    //---- font menu ----

    fn restore_font(&self) {
        ui_manager::put("defaultFont", Value::Null);
        self.update_font_menu_items();
        laf::update_ui();
    }
    fn incr_font(&self) {
        self.change_font_size(1);
    }
    fn decr_font(&self) {
        self.change_font_size(-1);
    }
    fn change_font_size(&self, delta: i32) {
        if let Some(font) = ui_manager::get_font("defaultFont") {
            let size = font.size() + delta;
            ui_manager::put("defaultFont", font.derive_size(if delta < 0 { size.max(10) } else { size } as f32));
            self.update_font_menu_items();
            laf::update_ui();
        }
    }

    pub fn update_font_menu_items(&self) {
        // remove old items
        let menu = self.font_menu.popup_menu();
        for c in menu.children().split_off(self.initial_font_menu_item_count) {
            c.dispose();
        }

        // get current font
        let Some(current_font) = ui_manager::get_font("Label.font") else { return };
        let current_family = current_font.family().to_string();
        let current_size = current_font.size();

        // add font families
        menu.add_separator();
        let available = flatlaf::fonts::available_families();
        let mut families = vec![
            "Arial", "Cantarell", "Comic Sans MS", "DejaVu Sans", "Dialog", "Inter", "Liberation Sans", "Noto Sans", "Open Sans", "Roboto", "SansSerif", "Segoe UI", "Serif", "Tahoma", "Ubuntu", "Verdana",
        ];
        if !families.contains(&current_family.as_str()) {
            families.push(&current_family);
        }
        families.sort_by_key(|f| f.to_lowercase());
        let group = ButtonGroup::new();
        for family in families.into_iter().filter(|f| available.iter().any(|a| a == f)) {
            let item = Component::check_box_menu_item(family, family == current_family);
            let family = family.to_string();
            item.on_action(move |_| {
                animated_laf_change::show_snapshot();
                if let Some(font) = ui_manager::get_font("defaultFont") {
                    ui_manager::put("defaultFont", laf::create_composite_font(&family, font.style(), font.size()));
                }
                laf::update_ui();
                animated_laf_change::hide_snapshot_with_animation();
            });
            menu.add(item);
            group.add(item);
        }

        // add font sizes
        menu.add_separator();
        let mut sizes = vec![10, 11, 12, 14, 16, 18, 20, 24, 28];
        if !sizes.contains(&current_size) {
            sizes.push(current_size);
        }
        sizes.sort_unstable();
        let group = ButtonGroup::new();
        for size in sizes {
            let item = Component::check_box_menu_item(&size.to_string(), size == current_size);
            item.on_action(move |_| {
                if let Some(font) = ui_manager::get_font("defaultFont") {
                    ui_manager::put("defaultFont", font.derive_size(size as f32));
                }
                laf::update_ui();
            });
            menu.add(item);
            group.add(item);
        }

        // enabled/disable items
        let enabled = laf::current_flatlaf().is_some();
        for c in menu.children() {
            c.set_enabled(enabled);
        }
    }

    //---- accent colors ----

    // the real colors are defined in
    // resources/FlatLightLaf.properties and resources/FlatDarkLaf.properties
    fn init_accent_color_buttons(&mut self) {
        self.tool_bar.add(Component::horizontal_glue());
        self.tool_bar.add(self.accent_color_label);
        let group = ButtonGroup::new();
        for (key, name) in ACCENT_COLORS {
            let b = Component::toggle_button("");
            b.set_icon(Some(Rc::new(accent_color_icon(key))));
            b.set_tooltip_text(Some(name));
            self.tool_bar.add(b);
            group.add(b);
            self.accent_color_buttons.push(b);
        }
        let current = ACCENT_COLOR.get();
        let selected = ACCENT_COLORS.iter().position(|(key, _)| current.is_some() && ui_manager::get_color(key) == current).unwrap_or(0);
        self.accent_color_buttons[selected].set_selected(true);
        laf::set_system_color_getter(Some(Box::new(|name| ACCENT_COLOR.get().filter(|_| name == "accent"))));
    }

    fn accent_color_changed(&self) {
        let i = self.accent_color_buttons.iter().position(|b| b.is_selected()).unwrap_or(0);
        ACCENT_COLOR.set(if i > 0 { ui_manager::get_color(ACCENT_COLORS[i].0) } else { None });
        if let Some(l) = ui_manager::look_and_feel().and_then(|l| create_core_laf(&l.class_name())) {
            laf::setup(Rc::new(l));
            laf::update_ui();
        }
    }

    fn update_accent_color_buttons(&self) {
        let supported = ui_manager::look_and_feel().is_some_and(|l| create_core_laf(&l.class_name()).is_some());
        self.accent_color_label.set_visible(supported);
        for b in &self.accent_color_buttons {
            b.set_visible(supported);
        }
    }

    //---- full window content ----

    fn init_full_window_content(&self) {
        if !supports_window_decorations() {
            return;
        }

        // create fullWindowContent mode toggle button
        let button = Component::toggle_button("");
        button.set_icon(demo_icon("expand"));
        button.set_tooltip_text(Some("Toggle full window content"));
        let (w, menu_bar, tool_bar) = (self.this, self.menu_bar, self.tool_bar);
        button.on_action(move |b| {
            let full = b.is_selected();
            b.set_icon(demo_icon(if full { "collapse" } else { "expand" }));
            menu_bar.set_visible(!full);
            tool_bar.set_visible(!full);
            if let Some(rp) = window::root_pane(w) {
                rp.put_client_property(FULL_WINDOW_CONTENT, full);
            }
        });

        // add fullWindowContent mode toggle button to tabbed pane
        let trailing_tool_bar = Component::tool_bar(HORIZONTAL);
        trailing_tool_bar.add(Component::glue());
        trailing_tool_bar.add(button);
        put_component(self.tabbed_pane, TABBED_PANE_TRAILING_COMPONENT, trailing_tool_bar);
    }
}

/// Whether the current platform supports title bars painted by FlatLaf.
fn supports_window_decorations() -> bool {
    !system_info::is_macos() && FlatLightLaf::new().supports_window_decorations()
}

fn unsupported(menu_item: Component) {
    menu_item.set_enabled(false);
    menu_item.set_selected(false);
    menu_item.set_tooltip_text(Some("Not supported on this platform."));
}

/// Keeps the selected and enabled state of two menu items in sync.
fn share_state(a: Component, b: Component) {
    b.set_selected(a.is_selected());
    b.set_enabled(a.is_enabled());
    for (from, to) in [(a, b), (b, a)] {
        from.add_property_listener(Rc::new(move |c, name, _, _| {
            if name == "enabled" && to.is_alive() {
                to.set_enabled(c.is_enabled());
            }
        }));
        from.on_change(move |c| {
            if to.is_alive() && to.is_selected() != c.is_selected() {
                to.set_selected(c.is_selected());
            }
        });
    }
}

fn print_selected_file(c: &SystemFileChooser, approved: bool) {
    if let Some(f) = c.selected_file().filter(|_| approved) {
        println!("{}", f.display());
    }
}

fn about(owner: Component) {
    let title_label = Component::label("FlatLaf Demo");
    title_label.put_client_property(STYLE_CLASS, "h1");
    let link = "https://www.formdev.com/flatlaf/";
    let link_label = link_label(link, move |l| {
        if desktop::browse(link).is_err() {
            option_pane::show_message_dialog(l.window(), format!("Failed to open '{link}' in browser."), Some("About"), PLAIN_MESSAGE);
        }
    });
    let message = Message::List(vec![
        title_label.into(),
        "Demonstrates the Rust port of the FlatLaf look and feel".into(),
        " ".into(),
        "FlatLaf: Copyright 2019 FormDev Software GmbH".into(),
        link_label.into(),
    ]);
    option_pane::show_message_dialog(Some(owner), message, Some("About"), PLAIN_MESSAGE);
}

fn show_preferences(owner: Component) {
    let message = "Sorry, but FlatLaf Demo does not have preferences. :(\nThis dialog is here to demonstrate usage of 'flatlaf_extras::desktop' on macOS.";
    option_pane::show_message_dialog(Some(owner), message, Some("Preferences"), PLAIN_MESSAGE);
}

/// Changes the size of a window when the zoom factor changes.
fn zoom_window_bounds(w: Component, old_zoom_factor: f32, new_zoom_factor: f32) {
    if window::is_maximized(w) || w.prop_bool("iconified") {
        return;
    }
    let old = w.bounds();
    let max = screen_bounds(w);

    // calculate new window size and keep window center
    let factor = 1.0 / old_zoom_factor * new_zoom_factor;
    let new_width = ((old.width as f32 * factor) as i32).min(max.width);
    let new_height = ((old.height as f32 * factor) as i32).min(max.height);
    let new_x = old.x - (new_width - old.width) / 2;
    let new_y = old.y - (new_height - old.height) / 2;

    // limit new window to the screen
    let new_x = new_x.min(max.x + max.width - new_width).max(max.x);
    let new_y = new_y.min(max.y + max.height - new_height).max(max.y);
    w.set_bounds(Rectangle::new(new_x, new_y, new_width, new_height));
}

/// Icon that is filled with an accent color.
fn accent_color_icon(key: &'static str) -> FlatIcon {
    FlatIcon::new("AccentColorIcon", 16, 16, None, move |c, g| {
        let color = match ui_manager::get_color(key) {
            None => Color::LIGHT_GRAY,
            Some(color) if c.is_some_and(|c| !c.is_enabled()) => {
                if laf::is_laf_dark() {
                    shade(color, 0.5)
                } else {
                    tint(color, 0.6)
                }
            }
            Some(color) => color,
        };
        g.set_color(color);
        g.fill(&Shape::round_rect(1.0, 1.0, 14.0, 14.0, 5.0, 5.0));
    })
}
