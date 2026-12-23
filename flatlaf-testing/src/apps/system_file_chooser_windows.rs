//! Windows file dialogs (port of `FlatSystemFileChooserWindowsTest`).

use super::native_dialogs::*;
use super::prelude::*;
use super::system_file_chooser::{add_listeners, show_with_owner};
use flatlaf_demo::demo_prefs;
use flatlaf_winit::native::windows::{self, options::*, FileChooserCallback, FileChooserParams};

const MESSAGE_KEY: &str = "systemfilechooser.windows.message";
const BUTTONS_KEY: &str = "systemfilechooser.windows.buttons";

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub owner_frame_radio_button: Component,
    pub owner_dialog_radio_button: Component,
    pub owner_null_radio_button: Component,
    pub title_field: Component,
    pub overwrite_prompt_check_box: FlatTriStateCheckBox,
    pub path_must_exist_check_box: FlatTriStateCheckBox,
    pub no_dereference_links_check_box: FlatTriStateCheckBox,
    pub strict_file_types_check_box: FlatTriStateCheckBox,
    pub file_must_exist_check_box: FlatTriStateCheckBox,
    pub ok_button_needs_interaction_check_box: FlatTriStateCheckBox,
    pub no_change_dir_check_box: FlatTriStateCheckBox,
    pub create_prompt_check_box: FlatTriStateCheckBox,
    pub dont_add_to_recent_check_box: FlatTriStateCheckBox,
    pub pick_folders_check_box: FlatTriStateCheckBox,
    pub share_aware_check_box: FlatTriStateCheckBox,
    pub force_show_hidden_check_box: FlatTriStateCheckBox,
    pub force_file_system_check_box: FlatTriStateCheckBox,
    pub no_read_only_return_check_box: FlatTriStateCheckBox,
    pub default_no_mini_mode_check_box: FlatTriStateCheckBox,
    pub all_non_storage_items_check_box: FlatTriStateCheckBox,
    pub no_test_file_create_check_box: FlatTriStateCheckBox,
    pub force_preview_paneon_check_box: FlatTriStateCheckBox,
    pub no_validate_check_box: FlatTriStateCheckBox,
    pub hide_mru_places_check_box: FlatTriStateCheckBox,
    pub support_streamable_items_check_box: FlatTriStateCheckBox,
    pub allow_multi_select_check_box: FlatTriStateCheckBox,
    pub hide_pinned_places_check_box: FlatTriStateCheckBox,
    pub message_field: Component,
    pub buttons_field: Component,
    pub ok_button_label_field: Component,
    pub file_name_label_field: Component,
    pub file_name_field: Component,
    pub folder_field: Component,
    pub save_as_item_field: Component,
    pub default_folder_field: Component,
    pub default_extension_field: Component,
    pub file_types_field: Component,
    pub file_type_index_slider: Component,
    pub show_message_dialog_on_ok_check_box: Component,
    pub files_field: Component,
    pub open_button: Component,
    pub save_button: Component,
    pub open_direct_button: Component,
    pub save_direct_button: Component,
    pub message_dialog_button: Component,
    pub message_box_button: Component,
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
        let overwrite_prompt_check_box = FlatTriStateCheckBox::new("");
        let path_must_exist_check_box = FlatTriStateCheckBox::new("");
        let no_dereference_links_check_box = FlatTriStateCheckBox::new("");
        let strict_file_types_check_box = FlatTriStateCheckBox::new("");
        let file_must_exist_check_box = FlatTriStateCheckBox::new("");
        let ok_button_needs_interaction_check_box = FlatTriStateCheckBox::new("");
        let no_change_dir_check_box = FlatTriStateCheckBox::new("");
        let create_prompt_check_box = FlatTriStateCheckBox::new("");
        let dont_add_to_recent_check_box = FlatTriStateCheckBox::new("");
        let pick_folders_check_box = FlatTriStateCheckBox::new("");
        let share_aware_check_box = FlatTriStateCheckBox::new("");
        let force_show_hidden_check_box = FlatTriStateCheckBox::new("");
        let force_file_system_check_box = FlatTriStateCheckBox::new("");
        let no_read_only_return_check_box = FlatTriStateCheckBox::new("");
        let default_no_mini_mode_check_box = FlatTriStateCheckBox::new("");
        let all_non_storage_items_check_box = FlatTriStateCheckBox::new("");
        let no_test_file_create_check_box = FlatTriStateCheckBox::new("");
        let force_preview_paneon_check_box = FlatTriStateCheckBox::new("");
        let no_validate_check_box = FlatTriStateCheckBox::new("");
        let hide_mru_places_check_box = FlatTriStateCheckBox::new("");
        let support_streamable_items_check_box = FlatTriStateCheckBox::new("");
        let allow_multi_select_check_box = FlatTriStateCheckBox::new("");
        let hide_pinned_places_check_box = FlatTriStateCheckBox::new("");
        let message_dialog_panel = Component::panel(FlowLayout::centered());
        let message_label = Component::label("");
        let message_scroll_pane = Component::new(Kind::ScrollPane);
        let message_field = Component::text_area("", 0, 0);
        let buttons_label = Component::label("");
        let buttons_field = Component::text_field("", 0);
        let ok_button_label_label = Component::label("");
        let ok_button_label_field = Component::text_field("", 0);
        let file_name_label_label = Component::label("");
        let file_name_label_field = Component::text_field("", 0);
        let file_name_label = Component::label("");
        let file_name_field = Component::text_field("", 0);
        let folder_label = Component::label("");
        let folder_field = Component::text_field("", 0);
        let save_as_item_label = Component::label("");
        let save_as_item_field = Component::text_field("", 0);
        let default_folder_label = Component::label("");
        let default_folder_field = Component::text_field("", 0);
        let default_extension_label = Component::label("");
        let default_extension_field = Component::text_field("", 0);
        let file_types_label = Component::label("");
        let file_types_field = Component::combo_box([] as [&str; 0]);
        let file_type_index_label = Component::label("");
        let file_type_index_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let open_button = Component::button("");
        let save_button = Component::button("");
        let open_direct_button = Component::button("");
        let save_direct_button = Component::button("");
        let show_message_dialog_on_ok_check_box = Component::check_box("");
        let h_spacer1 = null_panel();
        let message_dialog_button = Component::button("");
        let message_box_button = Component::button("");
        let files_scroll_pane = Component::new(Kind::ScrollPane);
        let files_field = Component::text_area("", 0, 0);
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
            "[left]para[left]para[left]",
            "[]0[]0[]0[][]0[]0[]0[]0[grow]",
        )));
        overwrite_prompt_check_box.set_text("overwritePrompt");
        panel1.add_to(*overwrite_prompt_check_box, "cell 0 0");
        path_must_exist_check_box.set_text("pathMustExist");
        panel1.add_to(*path_must_exist_check_box, "cell 1 0");
        no_dereference_links_check_box.set_text("noDereferenceLinks");
        panel1.add_to(*no_dereference_links_check_box, "cell 2 0");
        strict_file_types_check_box.set_text("strictFileTypes");
        panel1.add_to(*strict_file_types_check_box, "cell 0 1");
        file_must_exist_check_box.set_text("fileMustExist");
        panel1.add_to(*file_must_exist_check_box, "cell 1 1");
        ok_button_needs_interaction_check_box.set_text("okButtonNeedsInteraction");
        panel1.add_to(*ok_button_needs_interaction_check_box, "cell 2 1");
        no_change_dir_check_box.set_text("noChangeDir");
        panel1.add_to(*no_change_dir_check_box, "cell 0 2");
        create_prompt_check_box.set_text("createPrompt");
        panel1.add_to(*create_prompt_check_box, "cell 1 2");
        dont_add_to_recent_check_box.set_text("dontAddToRecent");
        panel1.add_to(*dont_add_to_recent_check_box, "cell 2 2");
        pick_folders_check_box.set_text("pickFolders");
        set_bold(*pick_folders_check_box);
        panel1.add_to(*pick_folders_check_box, "cell 0 3");
        share_aware_check_box.set_text("shareAware");
        panel1.add_to(*share_aware_check_box, "cell 1 3");
        force_show_hidden_check_box.set_text("forceShowHidden");
        set_bold(*force_show_hidden_check_box);
        panel1.add_to(*force_show_hidden_check_box, "cell 2 3");
        force_file_system_check_box.set_text("forceFileSystem");
        panel1.add_to(*force_file_system_check_box, "cell 0 4");
        no_read_only_return_check_box.set_text("noReadOnlyReturn");
        panel1.add_to(*no_read_only_return_check_box, "cell 1 4");
        default_no_mini_mode_check_box.set_text("defaultNoMiniMode");
        panel1.add_to(*default_no_mini_mode_check_box, "cell 2 4");
        all_non_storage_items_check_box.set_text("allNonStorageItems");
        panel1.add_to(*all_non_storage_items_check_box, "cell 0 5");
        no_test_file_create_check_box.set_text("noTestFileCreate");
        panel1.add_to(*no_test_file_create_check_box, "cell 1 5");
        force_preview_paneon_check_box.set_text("forcePreviewPaneon");
        panel1.add_to(*force_preview_paneon_check_box, "cell 2 5");
        no_validate_check_box.set_text("noValidate");
        panel1.add_to(*no_validate_check_box, "cell 0 6");
        hide_mru_places_check_box.set_text("hideMruPlaces");
        panel1.add_to(*hide_mru_places_check_box, "cell 1 6");
        support_streamable_items_check_box.set_text("supportStreamableItems");
        panel1.add_to(*support_streamable_items_check_box, "cell 2 6");
        allow_multi_select_check_box.set_text("allowMultiSelect");
        set_bold(*allow_multi_select_check_box);
        panel1.add_to(*allow_multi_select_check_box, "cell 0 7");
        hide_pinned_places_check_box.set_text("hidePinnedPlaces");
        panel1.add_to(*hide_pinned_places_check_box, "cell 1 7");
        message_dialog_panel.set_border(titled_border("MessageDialog"));
        message_dialog_panel.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][grow,fill]",
            "[grow,fill][]",
        )));
        message_label.set_text("Message");
        message_dialog_panel.add_to(message_label, "cell 0 0,aligny top,growy 0");
        message_field.set_prop("columns", 40);
        message_field.set_prop("rows", 4);
        message_scroll_pane.set_viewport_view(Some(message_field));
        message_dialog_panel.add_to(message_scroll_pane, "cell 1 0");
        buttons_label.set_text("Buttons:");
        message_dialog_panel.add_to(buttons_label, "cell 0 1");
        message_dialog_panel.add_to(buttons_field, "cell 1 1");
        panel1.add_to(message_dialog_panel, "cell 0 8 3 1,grow");
        this.add_to(panel1, "cell 2 1 1 10,growy");
        ok_button_label_label.set_text("okButtonLabel");
        this.add_to(ok_button_label_label, "cell 0 2");
        this.add_to(ok_button_label_field, "cell 1 2");
        file_name_label_label.set_text("fileNameLabel");
        this.add_to(file_name_label_label, "cell 0 3");
        this.add_to(file_name_label_field, "cell 1 3");
        file_name_label.set_text("fileName");
        this.add_to(file_name_label, "cell 0 4");
        this.add_to(file_name_field, "cell 1 4");
        folder_label.set_text("folder");
        this.add_to(folder_label, "cell 0 5");
        this.add_to(folder_field, "cell 1 5");
        save_as_item_label.set_text("saveAsItem");
        this.add_to(save_as_item_label, "cell 0 6");
        this.add_to(save_as_item_field, "cell 1 6");
        default_folder_label.set_text("defaultFolder");
        this.add_to(default_folder_label, "cell 0 7");
        this.add_to(default_folder_field, "cell 1 7");
        default_extension_label.set_text("defaultExtension");
        this.add_to(default_extension_label, "cell 0 8");
        this.add_to(default_extension_field, "cell 1 8");
        file_types_label.set_text("fileTypes");
        this.add_to(file_types_label, "cell 0 9");
        file_types_field.set_editable(true);
        file_types_field.set_combo_items(strings(&["Text Files,*.txt", "All Files,*.*", "Text Files,*.txt,PDF Files,*.pdf,All Files,*.*", "Text and PDF Files,*.txt;*.pdf"]));
        this.add_to(file_types_field, "cell 1 9");
        file_type_index_label.set_text("fileTypeIndex");
        this.add_to(file_type_index_label, "cell 0 10");
        file_type_index_slider.set_prop("maximum", 10);
        file_type_index_slider.set_prop("majorTickSpacing", 1);
        file_type_index_slider.set_value(0);
        file_type_index_slider.set_prop("paintLabels", true);
        file_type_index_slider.set_prop("snapToTicks", true);
        this.add_to(file_type_index_slider, "cell 1 10");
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
        this.add_to(h_spacer1, "cell 0 11 3 1,growx");
        message_dialog_button.set_text("MessageDialog...");
        this.add_to(message_dialog_button, "cell 0 11 3 1,alignx right,growx 0");
        message_box_button.set_text("MessageBox...");
        this.add_to(message_box_button, "cell 0 11 3 1");
        files_field.set_prop("rows", 8);
        files_scroll_pane.set_viewport_view(Some(files_field));
        this.add_to(files_scroll_pane, "cell 0 12 3 1,growx");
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
            overwrite_prompt_check_box,
            path_must_exist_check_box,
            no_dereference_links_check_box,
            strict_file_types_check_box,
            file_must_exist_check_box,
            ok_button_needs_interaction_check_box,
            no_change_dir_check_box,
            create_prompt_check_box,
            dont_add_to_recent_check_box,
            pick_folders_check_box,
            share_aware_check_box,
            force_show_hidden_check_box,
            force_file_system_check_box,
            no_read_only_return_check_box,
            default_no_mini_mode_check_box,
            all_non_storage_items_check_box,
            no_test_file_create_check_box,
            force_preview_paneon_check_box,
            no_validate_check_box,
            hide_mru_places_check_box,
            support_streamable_items_check_box,
            allow_multi_select_check_box,
            hide_pinned_places_check_box,
            message_field,
            buttons_field,
            ok_button_label_field,
            file_name_label_field,
            file_name_field,
            folder_field,
            save_as_item_field,
            default_folder_field,
            default_extension_field,
            file_types_field,
            file_type_index_slider,
            show_message_dialog_on_ok_check_box,
            files_field,
            open_button,
            save_button,
            open_direct_button,
            save_direct_button,
            message_dialog_button,
            message_box_button,
        }
    }
}

pub struct FlatSystemFileChooserWindowsTest {
    form: Form,
}

impl Deref for FlatSystemFileChooserWindowsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatSystemFileChooserWindowsTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [open_button] => open);
        connect!(self, on_action, [save_button] => save);
        connect!(self, on_action, [open_direct_button] => open_direct);
        connect!(self, on_action, [save_direct_button] => save_direct);
        connect!(self, on_action, [message_dialog_button] => message_dialog);
        connect!(self, on_action, [message_box_button] => message_box);
    }
}

impl FlatSystemFileChooserWindowsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        add_listeners(frame.this);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatSystemFileChooserWindowsTest> {
        let t = Rc::new(FlatSystemFileChooserWindowsTest { form: Form::new(test_panel()) });
        t.connect();
        combo::set_selected_index(t.file_types_field, None);
        let state = demo_prefs::state();
        t.message_field.set_text(&state.get_or(MESSAGE_KEY, "some message"));
        t.buttons_field.set_text(&state.get_or(BUTTONS_KEY, "OK"));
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

    fn open_or_save(&self, open: bool, direct: bool) {
        let (options_set, options_clear) = options(&[
            (FOS_OVERWRITEPROMPT, &self.overwrite_prompt_check_box),
            (FOS_STRICTFILETYPES, &self.strict_file_types_check_box),
            (FOS_NOCHANGEDIR, &self.no_change_dir_check_box),
            (FOS_PICKFOLDERS, &self.pick_folders_check_box),
            (FOS_FORCEFILESYSTEM, &self.force_file_system_check_box),
            (FOS_ALLNONSTORAGEITEMS, &self.all_non_storage_items_check_box),
            (FOS_NOVALIDATE, &self.no_validate_check_box),
            (FOS_ALLOWMULTISELECT, &self.allow_multi_select_check_box),
            (FOS_PATHMUSTEXIST, &self.path_must_exist_check_box),
            (FOS_FILEMUSTEXIST, &self.file_must_exist_check_box),
            (FOS_CREATEPROMPT, &self.create_prompt_check_box),
            (FOS_SHAREAWARE, &self.share_aware_check_box),
            (FOS_NOREADONLYRETURN, &self.no_read_only_return_check_box),
            (FOS_NOTESTFILECREATE, &self.no_test_file_create_check_box),
            (FOS_HIDEMRUPLACES, &self.hide_mru_places_check_box),
            (FOS_HIDEPINNEDPLACES, &self.hide_pinned_places_check_box),
            (FOS_NODEREFERENCELINKS, &self.no_dereference_links_check_box),
            (FOS_OKBUTTONNEEDSINTERACTION, &self.ok_button_needs_interaction_check_box),
            (FOS_DONTADDTORECENT, &self.dont_add_to_recent_check_box),
            (FOS_FORCESHOWHIDDEN, &self.force_show_hidden_check_box),
            (FOS_DEFAULTNOMINIMODE, &self.default_no_mini_mode_check_box),
            (FOS_FORCEPREVIEWPANEON, &self.force_preview_paneon_check_box),
            (FOS_SUPPORTSTREAMABLEITEMS, &self.support_streamable_items_check_box),
        ]);
        let types = self.file_types_field.selected_item();
        let types: Vec<&str> = types.as_str().unwrap_or_default().trim().split(',').filter(|s| !s.is_empty()).collect();
        let params = FileChooserParams {
            owner: None,
            open,
            title: text(self.title_field),
            ok_button_label: text(self.ok_button_label_field),
            file_name_label: text(self.file_name_label_field),
            file_name: text(self.file_name_field),
            folder: path(self.folder_field),
            save_as_item: path(self.save_as_item_field),
            default_folder: path(self.default_folder_field),
            default_extension: text(self.default_extension_field),
            options_set,
            options_clear,
            file_type_index: self.file_type_index_slider.value() as usize,
            file_types: types.as_chunks::<2>().0.iter().map(|[n, p]| FileType { name: n.to_string(), patterns: p.split(';').map(str::to_string).collect() }).collect(),
        };
        let show_message = self.show_message_dialog_on_ok_check_box.is_selected();
        let output = self.files_field;
        show_with_owner(self.this, self.owner_frame_radio_button, self.owner_dialog_radio_button, Rc::new(move |owner| {
            if !cfg!(windows) {
                return show_not_available(owner);
            }
            let params = FileChooserParams { owner: owner.and_then(windows::hwnd), ..params.clone() };
            let callback: FileChooserCallback = Box::new(move |files, index, dialog| {
                println!("  -- callback {dialog}  {files:?}  {index}");
                if show_message {
                    println!("{}", windows::show_message_dialog(dialog, INFORMATION_MESSAGE, None, "some text", 1, &["Yes", "No"]));
                }
                true
            });
            run(direct, output, move || windows::show_file_chooser(params, Some(callback)));
        }));
    }
    fn message_dialog(&self) {
        let (message, buttons) = (self.message_field.text(), self.buttons_field.text());
        demo_prefs::state().put(MESSAGE_KEY, &message);
        demo_prefs::state().put(BUTTONS_KEY, &buttons);
        let Some(hwnd) = self.hwnd() else { return };
        let buttons: Vec<&str> = buttons.trim().split(',').filter(|s| !s.is_empty()).collect();
        println!("{}", windows::show_message_dialog(hwnd, WARNING_MESSAGE, None, &message, 1, &buttons));
    }
    fn message_box(&self) {
        const MB_ICONINFORMATION: u32 = 0x40;
        const MB_YESNO: u32 = 0x4;
        let Some(hwnd) = self.hwnd() else { return };
        println!("{}", windows::show_message_box(hwnd, &self.message_field.text(), "", MB_ICONINFORMATION | MB_YESNO));
    }
    fn hwnd(&self) -> Option<isize> {
        let w = self.this.window();
        let hwnd = w.and_then(windows::hwnd);
        if hwnd.is_none() {
            show_not_available(w);
        }
        hwnd
    }
}
