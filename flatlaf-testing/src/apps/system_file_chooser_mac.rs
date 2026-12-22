//! macOS file dialogs (port of `FlatSystemFileChooserMacTest`).
//!
//! The dialogs must be shown on the main thread, so both kinds of buttons do the same.

use super::native_dialogs::*;
use super::prelude::*;
use super::system_file_chooser::{add_listeners, show_with_owner};
use flatlaf_extras::components::State;
use flatlaf_winit::native::macos::{self, options::*, FileChooserCallback, FileChooserParams};

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub owner_frame_radio_button: Component,
    pub owner_dialog_radio_button: Component,
    pub owner_null_radio_button: Component,
    pub title_field: Component,
    pub can_choose_files_check_box: Component,
    pub can_choose_directories_check_box: Component,
    pub resolves_aliases_check_box: FlatTriStateCheckBox,
    pub allows_multiple_selection_check_box: FlatTriStateCheckBox,
    pub accessory_view_disclosed_check_box: Component,
    pub shows_tag_field_check_box: FlatTriStateCheckBox,
    pub can_create_directories_check_box: FlatTriStateCheckBox,
    pub can_select_hidden_extension_check_box: FlatTriStateCheckBox,
    pub shows_hidden_files_check_box: FlatTriStateCheckBox,
    pub extension_hidden_check_box: FlatTriStateCheckBox,
    pub allows_other_file_types_check_box: FlatTriStateCheckBox,
    pub treats_file_packages_as_directories_check_box: FlatTriStateCheckBox,
    pub show_single_filter_field_check_box: Component,
    pub prompt_field: Component,
    pub message_field: Component,
    pub filter_field_label_field: Component,
    pub name_field_label_field: Component,
    pub name_field_string_value_field: Component,
    pub directory_url_field: Component,
    pub file_types_field: Component,
    pub file_type_index_slider: Component,
    pub show_message_dialog_on_ok_check_box: Component,
    pub files_field: Component,
    pub menu_bar1: Component,
    pub open_button: Component,
    pub save_button: Component,
    pub open_direct_button: Component,
    pub save_direct_button: Component,
    pub menu_item1: Component,
    pub menu_item2: Component,
    pub menu_item3: Component,
    pub menu_item4: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let owner_label = Component::label("");
        let owner_frame_radio_button = Component::radio_button("");
        let owner_dialog_radio_button = Component::radio_button("");
        let owner_null_radio_button = Component::radio_button("");
        let owner_spacer = null_panel();
        let title_label = Component::label("");
        let title_field = Component::text_field("", 0);
        let panel1 = Component::panel(FlowLayout::centered());
        let options1_label = Component::label("");
        let can_choose_files_check_box = Component::check_box("");
        let can_choose_directories_check_box = Component::check_box("");
        let resolves_aliases_check_box = FlatTriStateCheckBox::new("");
        let allows_multiple_selection_check_box = FlatTriStateCheckBox::new("");
        let accessory_view_disclosed_check_box = Component::check_box("");
        let options2_label = Component::label("");
        let shows_tag_field_check_box = FlatTriStateCheckBox::new("");
        let can_create_directories_check_box = FlatTriStateCheckBox::new("");
        let can_select_hidden_extension_check_box = FlatTriStateCheckBox::new("");
        let shows_hidden_files_check_box = FlatTriStateCheckBox::new("");
        let extension_hidden_check_box = FlatTriStateCheckBox::new("");
        let allows_other_file_types_check_box = FlatTriStateCheckBox::new("");
        let treats_file_packages_as_directories_check_box = FlatTriStateCheckBox::new("");
        let options3_label = Component::label("");
        let show_single_filter_field_check_box = Component::check_box("");
        let prompt_label = Component::label("");
        let prompt_field = Component::text_field("", 0);
        let message_label = Component::label("");
        let message_field = Component::text_field("", 0);
        let filter_field_label_label = Component::label("");
        let filter_field_label_field = Component::text_field("", 0);
        let name_field_label_label = Component::label("");
        let name_field_label_field = Component::text_field("", 0);
        let name_field_string_value_label = Component::label("");
        let name_field_string_value_field = Component::text_field("", 0);
        let directory_url_label = Component::label("");
        let directory_url_field = Component::text_field("", 0);
        let file_types_label = Component::label("");
        let file_types_field = Component::combo_box([] as [&str; 0]);
        let file_type_index_label = Component::label("");
        let file_type_index_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let open_button = Component::button("");
        let save_button = Component::button("");
        let open_direct_button = Component::button("");
        let save_direct_button = Component::button("");
        let show_message_dialog_on_ok_check_box = Component::check_box("");
        let files_scroll_pane = Component::new(Kind::ScrollPane);
        let files_field = Component::text_area("", 0, 0);
        let menu_bar1 = Component::menu_bar();
        let menu1 = Component::menu("");
        let menu_item1 = Component::menu_item("");
        let menu_item2 = Component::menu_item("");
        let menu2 = Component::menu("");
        let menu_item3 = Component::menu_item("");
        let menu_item4 = Component::menu_item("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[left][grow,fill][fill]",
            "[][][][][][][][][][][][][grow,fill]",
        )));
        owner_label.set_text("owner");
        this.add_to(owner_label, "cell 0 0");
        owner_frame_radio_button.set_text("JFrame");
        owner_frame_radio_button.set_selected(true);
        this.add_to(owner_frame_radio_button, "cell 1 0");
        owner_dialog_radio_button.set_text("JDialog");
        this.add_to(owner_dialog_radio_button, "cell 1 0");
        owner_null_radio_button.set_text("null");
        this.add_to(owner_null_radio_button, "cell 1 0");
        this.add_to(owner_spacer, "cell 1 0,growx");
        title_label.set_text("title");
        this.add_to(title_label, "cell 0 1");
        this.add_to(title_field, "cell 1 1");
        panel1.set_layout(Some(MigLayout::new(
            "insets 2,hidemode 3",
            "[left]",
            "[][]0[]0[]0[]0[]para[][]0[]0[]0[]0[]0[]0[]para[][]",
        )));
        options1_label.set_text("NSOpenPanel options:");
        panel1.add_to(options1_label, "cell 0 0");
        can_choose_files_check_box.set_text("canChooseFiles");
        can_choose_files_check_box.set_selected(true);
        panel1.add_to(can_choose_files_check_box, "cell 0 1");
        can_choose_directories_check_box.set_text("canChooseDirectories");
        panel1.add_to(can_choose_directories_check_box, "cell 0 2");
        resolves_aliases_check_box.set_text("resolvesAliases");
        resolves_aliases_check_box.set_state(State::Selected);
        panel1.add_to(*resolves_aliases_check_box, "cell 0 3");
        allows_multiple_selection_check_box.set_text("allowsMultipleSelection");
        panel1.add_to(*allows_multiple_selection_check_box, "cell 0 4");
        accessory_view_disclosed_check_box.set_text("accessoryViewDisclosed");
        panel1.add_to(accessory_view_disclosed_check_box, "cell 0 5");
        options2_label.set_text("NSOpenPanel and NSSavePanel options:");
        panel1.add_to(options2_label, "cell 0 6");
        shows_tag_field_check_box.set_text("showsTagField");
        panel1.add_to(*shows_tag_field_check_box, "cell 0 7");
        can_create_directories_check_box.set_text("canCreateDirectories");
        panel1.add_to(*can_create_directories_check_box, "cell 0 8");
        can_select_hidden_extension_check_box.set_text("canSelectHiddenExtension");
        panel1.add_to(*can_select_hidden_extension_check_box, "cell 0 9");
        shows_hidden_files_check_box.set_text("showsHiddenFiles");
        panel1.add_to(*shows_hidden_files_check_box, "cell 0 10");
        extension_hidden_check_box.set_text("extensionHidden");
        panel1.add_to(*extension_hidden_check_box, "cell 0 11");
        allows_other_file_types_check_box.set_text("allowsOtherFileTypes");
        panel1.add_to(*allows_other_file_types_check_box, "cell 0 12");
        treats_file_packages_as_directories_check_box.set_text("treatsFilePackagesAsDirectories");
        panel1.add_to(*treats_file_packages_as_directories_check_box, "cell 0 13");
        options3_label.set_text("Custom options:");
        panel1.add_to(options3_label, "cell 0 14");
        show_single_filter_field_check_box.set_text("showSingleFilterField");
        panel1.add_to(show_single_filter_field_check_box, "cell 0 15");
        this.add_to(panel1, "cell 2 1 1 10,aligny top,growy 0");
        prompt_label.set_text("prompt");
        this.add_to(prompt_label, "cell 0 2");
        this.add_to(prompt_field, "cell 1 2");
        message_label.set_text("message");
        this.add_to(message_label, "cell 0 3");
        this.add_to(message_field, "cell 1 3");
        filter_field_label_label.set_text("filterFieldLabel");
        this.add_to(filter_field_label_label, "cell 0 4");
        this.add_to(filter_field_label_field, "cell 1 4");
        name_field_label_label.set_text("nameFieldLabel");
        this.add_to(name_field_label_label, "cell 0 5");
        this.add_to(name_field_label_field, "cell 1 5");
        name_field_string_value_label.set_text("nameFieldStringValue");
        this.add_to(name_field_string_value_label, "cell 0 6");
        this.add_to(name_field_string_value_field, "cell 1 6");
        directory_url_label.set_text("directoryURL");
        this.add_to(directory_url_label, "cell 0 7");
        this.add_to(directory_url_field, "cell 1 7");
        file_types_label.set_text("fileTypes");
        this.add_to(file_types_label, "cell 0 8");
        file_types_field.set_editable(true);
        file_types_field.set_combo_items(strings(&["Text Files,txt,null", "All Files,*,null", "Text Files,txt,null,PDF Files,pdf,null,All Files,*,null", "Text and PDF Files,txt,pdf,null", "Compressed,zip,gz,null,Disk Images,dmg,null"]));
        this.add_to(file_types_field, "cell 1 8");
        file_type_index_label.set_text("fileTypeIndex");
        this.add_to(file_type_index_label, "cell 0 9");
        file_type_index_slider.set_prop("maximum", 10);
        file_type_index_slider.set_prop("majorTickSpacing", 1);
        file_type_index_slider.set_value(0);
        file_type_index_slider.set_prop("paintLabels", true);
        file_type_index_slider.set_prop("snapToTicks", true);
        this.add_to(file_type_index_slider, "cell 1 9");
        open_button.set_text("Open...");
        this.add_to(open_button, "cell 0 11 3 1");
        save_button.set_text("Save...");
        this.add_to(save_button, "cell 0 11 3 1");
        open_direct_button.set_text("Open (no-thread)...");
        this.add_to(open_direct_button, "cell 0 11 3 1");
        save_direct_button.set_text("Save (no-thread)...");
        this.add_to(save_direct_button, "cell 0 11 3 1");
        show_message_dialog_on_ok_check_box.set_text("show message dialog on OK");
        this.add_to(show_message_dialog_on_ok_check_box, "cell 0 11 3 1");
        files_field.set_prop("rows", 8);
        files_scroll_pane.set_viewport_view(Some(files_field));
        this.add_to(files_scroll_pane, "cell 0 12 3 1,growx");
        menu1.set_text("text");
        menu_item1.set_text("text");
        menu1.add(menu_item1);
        menu_item2.set_text("text");
        menu1.add(menu_item2);
        menu_bar1.add(menu1);
        menu2.set_text("text");
        menu_item3.set_text("text");
        menu2.add(menu_item3);
        menu_item4.set_text("text");
        menu2.add(menu_item4);
        menu_bar1.add(menu2);
        let owner_button_group = ButtonGroup::new();
        owner_button_group.add(owner_frame_radio_button);
        owner_button_group.add(owner_dialog_radio_button);
        owner_button_group.add(owner_null_radio_button);
        Form {
            this,
            owner_frame_radio_button,
            owner_dialog_radio_button,
            owner_null_radio_button,
            title_field,
            can_choose_files_check_box,
            can_choose_directories_check_box,
            resolves_aliases_check_box,
            allows_multiple_selection_check_box,
            accessory_view_disclosed_check_box,
            shows_tag_field_check_box,
            can_create_directories_check_box,
            can_select_hidden_extension_check_box,
            shows_hidden_files_check_box,
            extension_hidden_check_box,
            allows_other_file_types_check_box,
            treats_file_packages_as_directories_check_box,
            show_single_filter_field_check_box,
            prompt_field,
            message_field,
            filter_field_label_field,
            name_field_label_field,
            name_field_string_value_field,
            directory_url_field,
            file_types_field,
            file_type_index_slider,
            show_message_dialog_on_ok_check_box,
            files_field,
            menu_bar1,
            open_button,
            save_button,
            open_direct_button,
            save_direct_button,
            menu_item1,
            menu_item2,
            menu_item3,
            menu_item4,
        }
    }
}

pub struct FlatSystemFileChooserMacTest {
    form: Form,
}

impl Deref for FlatSystemFileChooserMacTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatSystemFileChooserMacTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [open_button] => open);
        connect!(self, on_action, [save_button] => save);
        connect!(self, on_action, [open_direct_button] => open_direct);
        connect!(self, on_action, [save_direct_button] => save_direct);
        connect!(self, on_action, [menu_item1, menu_item2, menu_item3, menu_item4] => menu_item_action);
    }
}

impl FlatSystemFileChooserMacTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        add_listeners(frame.this);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatSystemFileChooserMacTest> {
        let t = Rc::new(FlatSystemFileChooserMacTest { form: Form::new(test_panel()) });
        t.connect();
        combo::set_selected_index(t.file_types_field, None);
        t.this.put_client_property(FRAME_MENU_BAR, Value::Object(Rc::new(t.menu_bar1)));
        t
    }
    fn open(&self) {
        self.open_or_save(true, false);
    }
    fn save(&self) {
        self.open_or_save(false, false);
    }
    fn open_direct(&self) {
        self.open_or_save(true, true);
    }
    fn save_direct(&self) {
        self.open_or_save(false, true);
    }

    fn open_or_save(&self, open: bool, _direct: bool) {
        // NSOpenPanel and NSSavePanel
        let (mut options_set, options_clear) = options(&[
            (FC_RESOLVES_ALIASES, &self.resolves_aliases_check_box),
            (FC_ALLOWS_MULTIPLE_SELECTION, &self.allows_multiple_selection_check_box),
            (FC_SHOWS_TAG_FIELD, &self.shows_tag_field_check_box),
            (FC_CAN_CREATE_DIRECTORIES, &self.can_create_directories_check_box),
            (FC_CAN_SELECT_HIDDEN_EXTENSION, &self.can_select_hidden_extension_check_box),
            (FC_SHOWS_HIDDEN_FILES, &self.shows_hidden_files_check_box),
            (FC_EXTENSION_HIDDEN, &self.extension_hidden_check_box),
            (FC_ALLOWS_OTHER_FILE_TYPES, &self.allows_other_file_types_check_box),
            (FC_TREATS_FILE_PACKAGES_AS_DIRECTORIES, &self.treats_file_packages_as_directories_check_box),
        ]);
        for (option, c) in [
            (FC_CAN_CHOOSE_FILES, self.can_choose_files_check_box),
            (FC_CAN_CHOOSE_DIRECTORIES, self.can_choose_directories_check_box),
            (FC_ACCESSORY_VIEW_DISCLOSED, self.accessory_view_disclosed_check_box),
            // custom
            (FC_SHOW_SINGLE_FILTER_FIELD, self.show_single_filter_field_check_box),
        ] {
            if c.is_selected() {
                options_set |= option;
            }
        }
        let params = FileChooserParams {
            dark: Some(laf::is_laf_dark()),
            open,
            title: text(self.title_field),
            prompt: text(self.prompt_field),
            message: text(self.message_field),
            filter_field_label: text(self.filter_field_label_field),
            name_field_label: text(self.name_field_label_field),
            name_field_string_value: text(self.name_field_string_value_field),
            directory: path(self.directory_url_field),
            options_set,
            options_clear,
            file_type_index: self.file_type_index_slider.value() as usize,
            file_types: file_types(self.file_types_field),
        };
        let show_message = self.show_message_dialog_on_ok_check_box.is_selected();
        let output = self.files_field;
        show_with_owner(self.this, self.owner_frame_radio_button, self.owner_dialog_radio_button, Rc::new(move |owner| {
            let params = params.clone();
            let callback: FileChooserCallback = Box::new(move |files, index, dialog| {
                println!("  -- callback {dialog}  {files:?}  {index}");
                if !show_message {
                    return true;
                }
                let result = macos::show_message_dialog(dialog, INFORMATION_MESSAGE, "primary text", Some("secondary text"), 0, &["Yes", "No"]);
                println!("     result   {result}");
                result == 0
            });
            let shown = macos::run_on_main_loop(move || {
                let result = macos::show_file_chooser(params, Some(callback));
                invoke_later(move || output_result(output, result));
            });
            if !shown {
                show_not_available(owner);
            }
        }));
    }
    fn menu_item_action(&self) {
        println!("menu item action");
    }
}
