//! File chooser (port of `FlatFileChooserTest`).

use super::prelude::*;
use std::cell::Cell;
use std::path::PathBuf;
use flatlaf::icons::Icon;
use flatlaf::laf::resources::set_locale;
use flatlaf::swing::file_chooser::{default_shortcut_files, home_directory, roots, set_shortcuts, FileDialogType, FileFilter, FileSelectionMode, Shortcuts};
use super::container::MatteBorder;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub file_chooser1: Component,
    pub current_directory_field: Component,
    pub selected_file_field: Component,
    pub selected_files_field: Component,
    pub dialog_type_field: Component,
    pub show_control_buttons_check_box: Component,
    pub show_shortcuts_check_box: Component,
    pub show_accessory_check_box: Component,
    pub file_selection_mode_field: Component,
    pub multi_selection_check_box: Component,
    pub file_hiding_check_box: Component,
    pub drag_check_box: Component,
    pub filter_all_files_check_box: Component,
    pub filter_text_files_check_box: Component,
    pub filter_images_check_box: Component,
    pub filter_long_desc_check_box: Component,
    pub filter_extra_long_desc_check_box: Component,
    pub print_shortcut_files_button: Component,
    pub print_combo_box_files_button: Component,
    pub print_roots_button: Component,
    pub locales_field: Component,
    pub shortcuts_count_field: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let file_chooser_label = Component::label("");
        let panel1 = Component::panel(FlowLayout::centered());
        let file_chooser1 = Component::file_chooser(None);
        let current_directory_label = Component::label("");
        let current_directory_field = Component::text_field("", 0);
        let selected_file_label = Component::label("");
        let selected_file_field = Component::text_field("", 0);
        let selected_files_label = Component::label("");
        let selected_files_field = Component::text_field("", 0);
        let dialog_type_label = Component::label("");
        let dialog_type_field = enum_selector();
        let show_control_buttons_check_box = Component::check_box("");
        let show_shortcuts_check_box = Component::check_box("");
        let show_accessory_check_box = Component::check_box("");
        let file_selection_mode_label = Component::label("");
        let file_selection_mode_field = enum_selector();
        let multi_selection_check_box = Component::check_box("");
        let file_hiding_check_box = Component::check_box("");
        let drag_check_box = Component::check_box("");
        let filters_label = Component::label("");
        let filter_all_files_check_box = Component::check_box("");
        let filter_text_files_check_box = Component::check_box("");
        let filter_images_check_box = Component::check_box("");
        let filter_long_desc_check_box = Component::check_box("");
        let filter_extra_long_desc_check_box = Component::check_box("");
        let print_shortcut_files_button = Component::button("");
        let print_combo_box_files_button = Component::button("");
        let print_roots_button = Component::button("");
        let locales_label = Component::label("");
        let locales_field = enum_selector();
        let label12 = Component::label("");
        let shortcuts_count_field = enum_selector();
        let label1 = Component::label("");
        let label2 = Component::label("");
        let label3 = Component::label("");
        let label4 = Component::label("");
        let label5 = Component::label("");
        let label6 = Component::label("");
        let label7 = Component::label("");
        let label8 = Component::label("");
        let label9 = Component::label("");
        let label10 = Component::label("");
        let label11 = Component::label("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][][grow]",
            "[grow,fill][][][][][][][][][]para[]",
        )));
        file_chooser_label.set_text("JFileChooser:");
        this.add_to(file_chooser_label, "cell 0 0,aligny top,growy 0");
        panel1.set_border(Some(Rc::new(MatteBorder { insets: Insets::new(4, 4, 4, 4), color: Color::RED })));
        panel1.set_layout(Some(BorderLayout::new(0, 0)));
        panel1.add_to(file_chooser1, BORDER_CENTER);
        this.add_to(panel1, "cell 1 0 2 1,growx");
        current_directory_label.set_text("Current Directory:");
        this.add_to(current_directory_label, "cell 0 1");
        current_directory_field.set_editable(false);
        this.add_to(current_directory_field, "cell 1 1 2 1,growx");
        selected_file_label.set_text("Selected File:");
        this.add_to(selected_file_label, "cell 0 2");
        selected_file_field.set_editable(false);
        this.add_to(selected_file_field, "cell 1 2 2 1,growx");
        selected_files_label.set_text("Selected Files:");
        this.add_to(selected_files_label, "cell 0 3");
        selected_files_field.set_editable(false);
        this.add_to(selected_files_field, "cell 1 3 2 1,growx");
        dialog_type_label.set_text("Dialog Type:");
        this.add_to(dialog_type_label, "cell 0 4");
        this.add_to(dialog_type_field, "cell 1 4");
        show_control_buttons_check_box.set_text("Show Control Buttons");
        this.add_to(show_control_buttons_check_box, "cell 2 4");
        show_shortcuts_check_box.set_text("Show Shortcuts");
        show_shortcuts_check_box.set_selected(true);
        this.add_to(show_shortcuts_check_box, "cell 2 4");
        show_accessory_check_box.set_text("Show Accessory");
        this.add_to(show_accessory_check_box, "cell 2 4");
        file_selection_mode_label.set_text("File Selection Mode:");
        this.add_to(file_selection_mode_label, "cell 0 5");
        this.add_to(file_selection_mode_field, "cell 1 5");
        multi_selection_check_box.set_text("Multi Selection");
        this.add_to(multi_selection_check_box, "cell 2 5");
        file_hiding_check_box.set_text("File Hiding");
        this.add_to(file_hiding_check_box, "cell 2 5");
        drag_check_box.set_text("Drag");
        this.add_to(drag_check_box, "cell 2 5");
        filters_label.set_text("Filters:");
        this.add_to(filters_label, "cell 0 6");
        filter_all_files_check_box.set_text("All Files");
        this.add_to(filter_all_files_check_box, "cell 1 6 2 1");
        filter_text_files_check_box.set_text("Text Files");
        this.add_to(filter_text_files_check_box, "cell 1 6 2 1");
        filter_images_check_box.set_text("Images");
        this.add_to(filter_images_check_box, "cell 1 6 2 1");
        filter_long_desc_check_box.set_text("Long description");
        this.add_to(filter_long_desc_check_box, "cell 1 6 2 1");
        filter_extra_long_desc_check_box.set_text("Extra Long description");
        this.add_to(filter_extra_long_desc_check_box, "cell 1 6 2 1");
        print_shortcut_files_button.set_text("Print Shortcut Files");
        this.add_to(print_shortcut_files_button, "cell 1 7 2 1");
        print_combo_box_files_button.set_text("Print ComboBox Files");
        this.add_to(print_combo_box_files_button, "cell 1 7 2 1");
        print_roots_button.set_text("Print Roots");
        this.add_to(print_roots_button, "cell 1 7 2 1");
        locales_label.set_text("Locales:");
        this.add_to(locales_label, "cell 0 8");
        this.add_to(locales_field, "cell 1 8 2 1");
        label12.set_text("Shortcuts:");
        this.add_to(label12, "cell 0 9");
        this.add_to(shortcuts_count_field, "cell 1 9 2 1");
        label1.set_text("icons:");
        this.add_to(label1, "cell 0 10");
        label2.set_icon(ui_manager::get_icon("FileView.directoryIcon"));
        this.add_to(label2, "cell 1 10 2 1");
        label3.set_icon(ui_manager::get_icon("FileView.fileIcon"));
        this.add_to(label3, "cell 1 10 2 1");
        label4.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        this.add_to(label4, "cell 1 10 2 1");
        label5.set_icon(ui_manager::get_icon("FileView.hardDriveIcon"));
        this.add_to(label5, "cell 1 10 2 1");
        label6.set_icon(ui_manager::get_icon("FileView.floppyDriveIcon"));
        this.add_to(label6, "cell 1 10 2 1");
        label7.set_icon(ui_manager::get_icon("FileChooser.newFolderIcon"));
        this.add_to(label7, "cell 1 10 2 1");
        label8.set_icon(ui_manager::get_icon("FileChooser.upFolderIcon"));
        this.add_to(label8, "cell 1 10 2 1");
        label9.set_icon(ui_manager::get_icon("FileChooser.homeFolderIcon"));
        this.add_to(label9, "cell 1 10 2 1");
        label10.set_icon(ui_manager::get_icon("FileChooser.detailsViewIcon"));
        this.add_to(label10, "cell 1 10 2 1");
        label11.set_icon(ui_manager::get_icon("FileChooser.listViewIcon"));
        this.add_to(label11, "cell 1 10 2 1");
        Form {
            this,
            file_chooser1,
            current_directory_field,
            selected_file_field,
            selected_files_field,
            dialog_type_field,
            show_control_buttons_check_box,
            show_shortcuts_check_box,
            show_accessory_check_box,
            file_selection_mode_field,
            multi_selection_check_box,
            file_hiding_check_box,
            drag_check_box,
            filter_all_files_check_box,
            filter_text_files_check_box,
            filter_images_check_box,
            filter_long_desc_check_box,
            filter_extra_long_desc_check_box,
            print_shortcut_files_button,
            print_combo_box_files_button,
            print_roots_button,
            locales_field,
            shortcuts_count_field,
        }
    }
}

pub struct FlatFileChooserTest {
    form: Form,
}

impl Deref for FlatFileChooserTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatFileChooserTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [dialog_type_field] => dialog_type_changed);
        connect!(self, on_action, [show_control_buttons_check_box] => show_control_buttons);
        connect!(self, on_action, [show_shortcuts_check_box] => show_shortcuts);
        connect!(self, on_action, [show_accessory_check_box] => show_accessory);
        connect!(self, on_action, [file_selection_mode_field] => file_selection_mode_changed);
        connect!(self, on_action, [multi_selection_check_box] => multi_selection);
        connect!(self, on_action, [file_hiding_check_box] => file_hiding);
        connect!(self, on_action, [drag_check_box] => drag);
        connect!(self, on_action, [filter_all_files_check_box, filter_text_files_check_box, filter_images_check_box, filter_long_desc_check_box, filter_extra_long_desc_check_box] => filter_changed);
        connect!(self, on_action, [print_shortcut_files_button] => print_shortcut_files);
        connect!(self, on_action, [print_combo_box_files_button] => print_combo_box_files);
        connect!(self, on_action, [print_roots_button] => print_roots);
        connect!(self, on_action, [locales_field] => locales_changed);
        connect!(self, on_action, [shortcuts_count_field] => shortcuts_count_changed);
    }
}

thread_local! {
    /// Number of shortcuts added to the default ones; -1 for no shortcuts, -2 for home directory
    static SHORTCUTS_COUNT: Cell<Option<i32>> = const { Cell::new(Some(HOME)) };
}
const EMPTY: i32 = -1;
const HOME: i32 = -2;

const SHORTCUTS_COUNTS: [(&str, i32); 11] =
    [("empty", EMPTY), ("home", HOME), ("zero", 0), ("one", 1), ("two", 2), ("three", 3), ("four", 4), ("five", 5), ("ten", 10), ("twenty", 20), ("thirty", 30)];

/// Locales supported by Swing. FlatLaf (and this port) has localized texts only for some of them.
const LOCALES: [(&str, &str); 11] = [
    ("english", "en"),
    ("german", "de"),
    ("spanish", "es"),
    ("french", "fr"),
    ("italian", "it"),
    ("japanese", "ja"),
    ("korean", "ko"),
    ("brazilian_portuguese", "pt"),
    ("swedish", "sv"),
    ("simplified_chinese", "zh"),
    ("traditional_chinese", "zh"),
];

impl FlatFileChooserTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        install_shortcuts();
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatFileChooserTest> {
        let t = Rc::new(FlatFileChooserTest { form: Form::new(test_panel()) });
        t.connect();
        init_enum_selector(t.dialog_type_field, &["open", "save", "custom"], false);
        init_enum_selector(t.file_selection_mode_field, &["files_only", "directories_only", "files_and_directories"], false);
        init_enum_selector(t.locales_field, &LOCALES.map(|l| l.0), false);
        init_enum_selector(t.shortcuts_count_field, &SHORTCUTS_COUNTS.map(|s| s.0), true);
        let name = SHORTCUTS_COUNT.get().and_then(|n| SHORTCUTS_COUNTS.iter().find(|s| s.1 == n)).map(|s| s.0);
        set_selected_enum_button(t.shortcuts_count_field, name);

        let fc = t.file_chooser1;
        t.show_control_buttons_check_box.set_selected(fc.is_control_buttons_shown());
        t.multi_selection_check_box.set_selected(fc.is_multi_file_selection());
        t.file_hiding_check_box.set_selected(!fc.is_show_hidden_files());
        t.drag_check_box.set_selected(fc.is_file_drag_enabled());
        t.filter_all_files_check_box.set_selected(fc.is_accept_all_file_filter_used());

        let t2 = t.clone();
        fc.on_change(move |_| t2.update_output());
        let t2 = t.clone();
        fc.on_selection(move |_| t2.update_output());
        t.update_output();
        t
    }
    fn update_output(&self) {
        let fc = self.file_chooser1;
        self.current_directory_field.set_text(&fc.current_directory().to_string_lossy());
        self.selected_file_field.set_text(&fc.selected_file().map_or("null".into(), |f| f.to_string_lossy().into_owned()));
        let files: Vec<_> = if fc.is_multi_file_selection() { fc.selected_files() } else { Vec::new() };
        self.selected_files_field.set_text(&format!("[{}]", files.iter().map(|f| f.to_string_lossy()).collect::<Vec<_>>().join(", ")));
    }
    fn dialog_type_changed(&self) {
        let dialog_type = match selected_enum_button(self.dialog_type_field).as_deref() {
            Some("save") => FileDialogType::Save,
            Some("custom") => {
                self.file_chooser1.set_approve_button_text(Some("Custom"));
                FileDialogType::Custom
            }
            _ => FileDialogType::Open,
        };
        self.file_chooser1.set_file_dialog_type(dialog_type);
    }
    fn file_selection_mode_changed(&self) {
        self.file_chooser1.set_file_selection_mode(match selected_enum_button(self.file_selection_mode_field).as_deref() {
            Some("directories_only") => FileSelectionMode::DirectoriesOnly,
            Some("files_and_directories") => FileSelectionMode::FilesAndDirectories,
            _ => FileSelectionMode::FilesOnly,
        });
    }
    fn show_control_buttons(&self) {
        self.file_chooser1.set_control_buttons_shown(self.show_control_buttons_check_box.is_selected());
    }
    fn show_shortcuts(&self) {
        ui_manager::put("FileChooser.noPlacesBar", if self.show_shortcuts_check_box.is_selected() { Value::Null } else { Value::Bool(true) });
        self.file_chooser1.update_ui();
    }
    fn show_accessory(&self) {
        self.file_chooser1.set_accessory(self.show_accessory_check_box.is_selected().then(|| {
            let accessory = Component::panel(BorderLayout::new(0, 0));
            accessory.set_background(Some(Color::GREEN));
            accessory.add_to(Component::label("  Accessory  "), BORDER_CENTER);
            accessory
        }));
    }
    fn multi_selection(&self) {
        self.file_chooser1.set_multi_file_selection(self.multi_selection_check_box.is_selected());
    }
    fn file_hiding(&self) {
        self.file_chooser1.set_show_hidden_files(!self.file_hiding_check_box.is_selected());
    }
    fn drag(&self) {
        self.file_chooser1.set_file_drag_enabled(self.drag_check_box.is_selected());
    }
    fn filter_changed(&self) {
        let fc = self.file_chooser1;
        let all = self.filter_all_files_check_box.is_selected();
        if all != fc.is_accept_all_file_filter_used() {
            fc.set_accept_all_file_filter_used(all);
        }
        for (check_box, description, extensions) in [
            (self.filter_text_files_check_box, "Text Files", &["txt", "md"][..]),
            (self.filter_images_check_box, "Images", &["png", "gif", "jpg", "jpeg"]),
            (self.filter_long_desc_check_box, "Some long description (.abc, .def, .ghi, .jkl)", &["dummy"]),
            (self.filter_extra_long_desc_check_box, "Some super extra long description (.abc, .def, .ghi, .jkl, .mno, .pqr, .stu)", &["dummy"]),
        ] {
            let added = fc.choosable_file_filters().iter().any(|f| f.description == description);
            match (check_box.is_selected(), added) {
                (true, false) => fc.add_choosable_file_filter(FileFilter::extensions(description, extensions)),
                (false, true) => fc.remove_choosable_file_filter(description),
                _ => {}
            }
        }
    }
    fn locales_changed(&self) {
        let locale = selected_enum_button(self.locales_field).and_then(|n| LOCALES.iter().find(|l| l.0 == n)).map_or("en", |l| l.1);
        invoke_later(move || {
            set_locale(Some(locale));
            if let Some(laf) = ui_manager::look_and_feel() {
                ui_manager::set_look_and_feel(laf);
                flatlaf::laf::update_ui();
            }
        });
    }
    fn shortcuts_count_changed(&self) {
        let name = selected_enum_button(self.shortcuts_count_field);
        SHORTCUTS_COUNT.set(name.and_then(|n| SHORTCUTS_COUNTS.iter().find(|s| s.0 == n)).map(|s| s.1));
        self.file_chooser1.update_ui();
    }
    fn print_shortcut_files(&self) {
        print_files(&default_shortcut_files());
    }
    fn print_combo_box_files(&self) {
        print_files(&roots().into_iter().chain(home_directory()).collect::<Vec<_>>());
    }
    fn print_roots(&self) {
        let roots = roots();
        print_files(&roots);
        for root in roots {
            print_files(&files_of(&root));
        }
    }
}

fn install_shortcuts() {
    let is_home = |f: &std::path::Path| home_directory().is_some_and(|h| h == f);
    set_shortcuts(Shortcuts {
        files: Some(Rc::new(|mut files| match SHORTCUTS_COUNT.get() {
            None => files,
            Some(EMPTY) => Vec::new(),
            Some(HOME) => home_directory().into_iter().chain(files).collect(),
            Some(count) => {
                let home_files = home_directory().map(|h| files_of(&h)).unwrap_or_default();
                files.extend((0..count).map(|i| home_files.get(i as usize).cloned().unwrap_or_else(|| PathBuf::from(format!("Dummy {i}")))));
                files
            }
        })),
        display_name: Some(Rc::new(move |f| is_home(f).then(|| "Home".to_string()))),
        icon: Some(Rc::new(move |f| -> Option<Rc<dyn Icon>> { is_home(f).then(|| ui_manager::get_icon("FileChooser.homeFolderIcon")).flatten() })),
    });
}

/// Files of a directory, sorted by name.
fn files_of(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    files.sort();
    files
}

fn print_files(files: &[PathBuf]) {
    println!("--------------------------------");
    let roots = roots();
    for f in files {
        let hidden = f.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
        let flags = [("fileSystem", f.exists()), ("fileSystemRoot", roots.contains(f)), ("hiddenFile", hidden), ("traversable", f.is_dir())];
        let flags: Vec<_> = flags.iter().filter(|x| x.1).map(|x| x.0).collect();
        println!("{:<30}   {}", f.display(), flags.join(" "));
    }
}
