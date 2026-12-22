//! GTK file dialogs (port of `FlatSystemFileChooserLinuxTest`).

use super::native_dialogs::*;
use super::prelude::*;
use super::system_file_chooser::{add_listeners, show_with_owner};
use flatlaf_extras::components::State;
use flatlaf_winit::native::linux::{self, *};

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub owner_frame_radio_button: Component,
    pub owner_dialog_radio_button: Component,
    pub owner_null_radio_button: Component,
    pub title_field: Component,
    pub select_folder_check_box: FlatTriStateCheckBox,
    pub select_multiple_check_box: FlatTriStateCheckBox,
    pub do_overwrite_confirmation_check_box: FlatTriStateCheckBox,
    pub create_folders_check_box: FlatTriStateCheckBox,
    pub show_hidden_check_box: FlatTriStateCheckBox,
    pub local_only_check_box: FlatTriStateCheckBox,
    pub ok_button_label_field: Component,
    pub current_name_field: Component,
    pub current_folder_field: Component,
    pub file_types_field: Component,
    pub file_type_index_slider: Component,
    pub show_message_dialog_on_ok_check_box: Component,
    pub files_field: Component,
    pub open_button: Component,
    pub save_button: Component,
    pub open_direct_button: Component,
    pub save_direct_button: Component,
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
        let select_folder_check_box = FlatTriStateCheckBox::new("");
        let select_multiple_check_box = FlatTriStateCheckBox::new("");
        let do_overwrite_confirmation_check_box = FlatTriStateCheckBox::new("");
        let create_folders_check_box = FlatTriStateCheckBox::new("");
        let show_hidden_check_box = FlatTriStateCheckBox::new("");
        let local_only_check_box = FlatTriStateCheckBox::new("");
        let ok_button_label_label = Component::label("");
        let ok_button_label_field = Component::text_field("", 0);
        let current_name_label = Component::label("");
        let current_name_field = Component::text_field("", 0);
        let current_folder_label = Component::label("");
        let current_folder_field = Component::text_field("", 0);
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
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[left][grow,fill][fill]",
            "[][][][][][][][][grow,fill]",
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
            "[]0[]0[]0[]0[]0[]",
        )));
        select_folder_check_box.set_text("select_folder");
        select_folder_check_box.set_allow_indeterminate(false);
        select_folder_check_box.set_state(State::Unselected);
        panel1.add_to(*select_folder_check_box, "cell 0 0");
        select_multiple_check_box.set_text("select_multiple");
        select_multiple_check_box.set_state(State::Unselected);
        select_multiple_check_box.set_allow_indeterminate(false);
        panel1.add_to(*select_multiple_check_box, "cell 0 1");
        do_overwrite_confirmation_check_box.set_text("do_overwrite_confirmation");
        panel1.add_to(*do_overwrite_confirmation_check_box, "cell 0 2");
        create_folders_check_box.set_text("create_folders");
        panel1.add_to(*create_folders_check_box, "cell 0 3");
        show_hidden_check_box.set_text("show_hidden");
        panel1.add_to(*show_hidden_check_box, "cell 0 4");
        local_only_check_box.set_text("local_only");
        panel1.add_to(*local_only_check_box, "cell 0 5");
        this.add_to(panel1, "cell 2 1 1 6,aligny top,growy 0");
        ok_button_label_label.set_text("okButtonLabel");
        this.add_to(ok_button_label_label, "cell 0 2");
        this.add_to(ok_button_label_field, "cell 1 2");
        current_name_label.set_text("currentName");
        this.add_to(current_name_label, "cell 0 3");
        this.add_to(current_name_field, "cell 1 3");
        current_folder_label.set_text("currentFolder");
        this.add_to(current_folder_label, "cell 0 4");
        this.add_to(current_folder_field, "cell 1 4");
        file_types_label.set_text("fileTypes");
        this.add_to(file_types_label, "cell 0 5");
        file_types_field.set_editable(true);
        file_types_field.set_combo_items(strings(&["Text Files,*.txt,null", "All Files,*,null", "Text Files,*.txt,null,PDF Files,*.pdf,null,All Files,*,null", "Text and PDF Files,*.txt,*.pdf,null"]));
        this.add_to(file_types_field, "cell 1 5");
        file_type_index_label.set_text("fileTypeIndex");
        this.add_to(file_type_index_label, "cell 0 6");
        file_type_index_slider.set_prop("maximum", 10);
        file_type_index_slider.set_prop("majorTickSpacing", 1);
        file_type_index_slider.set_value(0);
        file_type_index_slider.set_prop("paintLabels", true);
        file_type_index_slider.set_prop("snapToTicks", true);
        this.add_to(file_type_index_slider, "cell 1 6");
        open_button.set_text("Open...");
        this.add_to(open_button, "cell 0 7 3 1");
        save_button.set_text("Save...");
        this.add_to(save_button, "cell 0 7 3 1");
        open_direct_button.set_text("Open (no-thread)...");
        this.add_to(open_direct_button, "cell 0 7 3 1");
        save_direct_button.set_text("Save (no-thread)...");
        this.add_to(save_direct_button, "cell 0 7 3 1");
        show_message_dialog_on_ok_check_box.set_text("show message dialog on OK");
        this.add_to(show_message_dialog_on_ok_check_box, "cell 0 7 3 1");
        files_field.set_prop("rows", 8);
        files_scroll_pane.set_viewport_view(Some(files_field));
        this.add_to(files_scroll_pane, "cell 0 8 3 1,growx");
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
            select_folder_check_box,
            select_multiple_check_box,
            do_overwrite_confirmation_check_box,
            create_folders_check_box,
            show_hidden_check_box,
            local_only_check_box,
            ok_button_label_field,
            current_name_field,
            current_folder_field,
            file_types_field,
            file_type_index_slider,
            show_message_dialog_on_ok_check_box,
            files_field,
            open_button,
            save_button,
            open_direct_button,
            save_direct_button,
        }
    }
}

pub struct FlatSystemFileChooserLinuxTest {
    form: Form,
}

impl Deref for FlatSystemFileChooserLinuxTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatSystemFileChooserLinuxTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [open_button] => open);
        connect!(self, on_action, [save_button] => save);
        connect!(self, on_action, [open_direct_button] => open_direct);
        connect!(self, on_action, [save_direct_button] => save_direct);
    }
}

impl FlatSystemFileChooserLinuxTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        add_listeners(frame.this);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatSystemFileChooserLinuxTest> {
        let t = Rc::new(FlatSystemFileChooserLinuxTest { form: Form::new(test_panel()) });
        t.connect();
        combo::set_selected_index(t.file_types_field, None);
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
            (FC_SELECT_FOLDER, &self.select_folder_check_box),
            (FC_SELECT_MULTIPLE, &self.select_multiple_check_box),
            (FC_SHOW_HIDDEN, &self.show_hidden_check_box),
            (FC_LOCAL_ONLY, &self.local_only_check_box),
            (FC_DO_OVERWRITE_CONFIRMATION, &self.do_overwrite_confirmation_check_box),
            (FC_CREATE_FOLDERS, &self.create_folders_check_box),
        ]);
        let params = FileChooserParams {
            owner: None,
            dark: Some(laf::is_laf_dark()),
            open,
            title: text(self.title_field),
            ok_button_label: text(self.ok_button_label_field),
            current_name: text(self.current_name_field),
            current_folder: path(self.current_folder_field),
            options_set,
            options_clear,
            file_type_index: self.file_type_index_slider.value() as usize,
            file_types: file_types(self.file_types_field),
        };
        let show_message = self.show_message_dialog_on_ok_check_box.is_selected();
        let output = self.files_field;
        show_with_owner(self.this, self.owner_frame_radio_button, self.owner_dialog_radio_button, Rc::new(move |owner| {
            println!("GTK 3 available: {}", linux::is_gtk3_available());
            if !linux::is_gtk3_available() {
                return show_not_available(owner);
            }
            let params = FileChooserParams { owner: owner.and_then(linux::window_id), ..params.clone() };
            let callback: FileChooserCallback = Box::new(move |files, index, dialog| {
                println!("  -- callback {dialog}  {files:?}  {index}");
                if show_message {
                    println!("{}", linux::show_message_dialog(dialog, INFORMATION_MESSAGE, "primary text", Some("secondary text"), 1, &["Yes", "No"]));
                }
                true
            });
            run(direct, output, move || linux::show_file_chooser(params, Some(callback)));
        }));
    }
}
