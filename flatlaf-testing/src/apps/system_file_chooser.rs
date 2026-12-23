//! File dialogs of the operating system (port of `FlatSystemFileChooserTest`).
//! 
//! The buttons for AWT and JavaFX file dialogs are disabled, because there is nothing similar.

use super::prelude::*;
use std::path::{Path, PathBuf};
use flatlaf::laf::system_properties::{self, USE_SYSTEM_FILE_CHOOSER};
use flatlaf::swing::file_chooser::{self as fc, FileDialogType, FileSelectionMode};
use flatlaf::swing::system_file_chooser::{set_state_store, FileFilter, StateStore, SystemFileChooser};
use flatlaf_demo::demo_prefs;
use flatlaf::ui::add_event_handler;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub owner_frame_radio_button: Component,
    pub owner_dialog_radio_button: Component,
    pub owner_null_radio_button: Component,
    pub dialog_title_field: Component,
    pub directory_selection_check_box: Component,
    pub multi_selection_enabled_check_box: Component,
    pub use_file_hiding_check_box: Component,
    pub use_system_file_chooser_check_box: Component,
    pub persist_state_check_box: Component,
    pub state_store_id_field: Component,
    pub approve_button_text_field: Component,
    pub approve_button_mnemonic_field: Component,
    pub current_dir_check_box: Component,
    pub current_dir_field: Component,
    pub current_dir_choose_button: Component,
    pub selected_file_check_box: Component,
    pub selected_file_field: Component,
    pub selected_file_choose_button: Component,
    pub selected_files_check_box: Component,
    pub selected_files_field: Component,
    pub selected_files_choose_button: Component,
    pub file_types_field: Component,
    pub file_type_index_slider: Component,
    pub use_accept_all_file_filter_check_box: Component,
    pub javafx_open_button: Component,
    pub javafx_save_button: Component,
    pub output_field: Component,
    pub menu_bar1: Component,
    pub open_button: Component,
    pub save_button: Component,
    pub swing_open_button: Component,
    pub swing_save_button: Component,
    pub awt_open_button: Component,
    pub awt_save_button: Component,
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
        let dialog_title_label = Component::label("");
        let dialog_title_field = Component::text_field("", 0);
        let panel1 = Component::panel(FlowLayout::centered());
        let directory_selection_check_box = Component::check_box("");
        let multi_selection_enabled_check_box = Component::check_box("");
        let use_file_hiding_check_box = Component::check_box("");
        let use_system_file_chooser_check_box = Component::check_box("");
        let persist_state_check_box = Component::check_box("");
        let state_store_id_label = Component::label("");
        let state_store_id_field = Component::combo_box([] as [&str; 0]);
        let approve_button_text_label = Component::label("");
        let approve_button_text_field = Component::text_field("", 0);
        let approve_button_mnemonic_label = Component::label("");
        let approve_button_mnemonic_field = Component::text_field("", 0);
        let current_dir_check_box = Component::check_box("");
        let current_dir_field = Component::text_field("", 0);
        let current_dir_choose_button = Component::button("");
        let selected_file_check_box = Component::check_box("");
        let selected_file_field = Component::text_field("", 0);
        let selected_file_choose_button = Component::button("");
        let selected_files_check_box = Component::check_box("");
        let selected_files_field = Component::text_field("", 0);
        let selected_files_choose_button = Component::button("");
        let file_types_label = Component::label("");
        let file_types_field = Component::combo_box([] as [&str; 0]);
        let file_type_index_label = Component::label("");
        let file_type_index_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let use_accept_all_file_filter_check_box = Component::check_box("");
        let open_button = Component::button("");
        let save_button = Component::button("");
        let swing_open_button = Component::button("");
        let swing_save_button = Component::button("");
        let awt_open_button = Component::button("");
        let awt_save_button = Component::button("");
        let javafx_open_button = Component::button("");
        let javafx_save_button = Component::button("");
        let output_scroll_pane = Component::new(Kind::ScrollPane);
        let output_field = Component::text_area("", 0, 0);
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
            "[][][][][][][][][][grow,fill]",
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
        dialog_title_label.set_text("dialogTitle");
        this.add_to(dialog_title_label, "cell 0 1");
        this.add_to(dialog_title_field, "cell 1 1");
        panel1.set_layout(Some(MigLayout::new(
            "insets 2,hidemode 3",
            "[left]",
            "[]0[]0[][]para[][]",
        )));
        directory_selection_check_box.set_text("directorySelection");
        panel1.add_to(directory_selection_check_box, "cell 0 0");
        multi_selection_enabled_check_box.set_text("multiSelectionEnabled");
        panel1.add_to(multi_selection_enabled_check_box, "cell 0 1");
        use_file_hiding_check_box.set_text("useFileHiding");
        use_file_hiding_check_box.set_selected(true);
        panel1.add_to(use_file_hiding_check_box, "cell 0 2");
        use_system_file_chooser_check_box.set_text("use SystemFileChooser");
        use_system_file_chooser_check_box.set_selected(true);
        panel1.add_to(use_system_file_chooser_check_box, "cell 0 3");
        persist_state_check_box.set_text("persist state");
        panel1.add_to(persist_state_check_box, "cell 0 4");
        state_store_id_label.set_text("ID:");
        panel1.add_to(state_store_id_label, "cell 0 5");
        state_store_id_field.set_combo_items(strings(&["abc", "def"]));
        state_store_id_field.set_editable(true);
        combo::set_selected_index(state_store_id_field, None);
        panel1.add_to(state_store_id_field, "cell 0 5,growx");
        this.add_to(panel1, "cell 2 1 1 7,aligny top,growy 0");
        approve_button_text_label.set_text("approveButtonText");
        this.add_to(approve_button_text_label, "cell 0 2");
        this.add_to(approve_button_text_field, "cell 1 2,growx");
        approve_button_mnemonic_label.set_text("approveButtonMnemonic");
        this.add_to(approve_button_mnemonic_label, "cell 1 2");
        approve_button_mnemonic_field.set_prop("columns", 3);
        this.add_to(approve_button_mnemonic_field, "cell 1 2");
        current_dir_check_box.set_text("current directory");
        this.add_to(current_dir_check_box, "cell 0 3");
        this.add_to(current_dir_field, "cell 1 3,growx");
        current_dir_choose_button.set_text("...");
        this.add_to(current_dir_choose_button, "cell 1 3");
        selected_file_check_box.set_text("selected file");
        this.add_to(selected_file_check_box, "cell 0 4");
        this.add_to(selected_file_field, "cell 1 4,growx");
        selected_file_choose_button.set_text("...");
        this.add_to(selected_file_choose_button, "cell 1 4");
        selected_files_check_box.set_text("selected files");
        this.add_to(selected_files_check_box, "cell 0 5");
        this.add_to(selected_files_field, "cell 1 5,growx");
        selected_files_choose_button.set_text("...");
        this.add_to(selected_files_choose_button, "cell 1 5");
        file_types_label.set_text("fileTypes");
        this.add_to(file_types_label, "cell 0 6");
        file_types_field.set_editable(true);
        file_types_field.set_combo_items(strings(&["Text Files,txt", "All Files,*", "Text Files,txt,PDF Files,pdf,All Files,*", "Text and PDF Files,txt;pdf"]));
        this.add_to(file_types_field, "cell 1 6");
        file_type_index_label.set_text("fileTypeIndex");
        this.add_to(file_type_index_label, "cell 0 7");
        file_type_index_slider.set_prop("maximum", 10);
        file_type_index_slider.set_prop("majorTickSpacing", 1);
        file_type_index_slider.set_value(0);
        file_type_index_slider.set_prop("paintLabels", true);
        file_type_index_slider.set_prop("snapToTicks", true);
        this.add_to(file_type_index_slider, "cell 1 7,growx");
        use_accept_all_file_filter_check_box.set_text("useAcceptAllFileFilter");
        use_accept_all_file_filter_check_box.set_selected(true);
        this.add_to(use_accept_all_file_filter_check_box, "cell 1 7");
        open_button.set_text("Open...");
        this.add_to(open_button, "cell 0 8 3 1");
        save_button.set_text("Save...");
        this.add_to(save_button, "cell 0 8 3 1");
        swing_open_button.set_text("Swing Open...");
        this.add_to(swing_open_button, "cell 0 8 3 1");
        swing_save_button.set_text("Swing Save...");
        this.add_to(swing_save_button, "cell 0 8 3 1");
        awt_open_button.set_text("AWT Open...");
        this.add_to(awt_open_button, "cell 0 8 3 1");
        awt_save_button.set_text("AWT Save...");
        this.add_to(awt_save_button, "cell 0 8 3 1");
        javafx_open_button.set_text("JavaFX Open...");
        this.add_to(javafx_open_button, "cell 0 8 3 1");
        javafx_save_button.set_text("JavaFX Save...");
        this.add_to(javafx_save_button, "cell 0 8 3 1");
        output_field.set_prop("rows", 20);
        output_scroll_pane.set_viewport_view(Some(output_field));
        this.add_to(output_scroll_pane, "cell 0 9 3 1,growx");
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
            dialog_title_field,
            directory_selection_check_box,
            multi_selection_enabled_check_box,
            use_file_hiding_check_box,
            use_system_file_chooser_check_box,
            persist_state_check_box,
            state_store_id_field,
            approve_button_text_field,
            approve_button_mnemonic_field,
            current_dir_check_box,
            current_dir_field,
            current_dir_choose_button,
            selected_file_check_box,
            selected_file_field,
            selected_file_choose_button,
            selected_files_check_box,
            selected_files_field,
            selected_files_choose_button,
            file_types_field,
            file_type_index_slider,
            use_accept_all_file_filter_check_box,
            javafx_open_button,
            javafx_save_button,
            output_field,
            menu_bar1,
            open_button,
            save_button,
            swing_open_button,
            swing_save_button,
            awt_open_button,
            awt_save_button,
            menu_item1,
            menu_item2,
            menu_item3,
            menu_item4,
        }
    }
}

pub struct FlatSystemFileChooserTest {
    form: Form,
}

impl Deref for FlatSystemFileChooserTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatSystemFileChooserTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [persist_state_check_box] => persist_state_changed);
        connect!(self, on_action, [current_dir_check_box] => current_dir_changed);
        connect!(self, on_action, [current_dir_choose_button] => choose_current_dir);
        connect!(self, on_action, [selected_file_check_box] => selected_file_changed);
        connect!(self, on_action, [selected_file_choose_button] => choose_selected_file);
        connect!(self, on_action, [selected_files_check_box] => selected_files_changed);
        connect!(self, on_action, [selected_files_choose_button] => choose_selected_files);
        connect!(self, on_action, [open_button] => open);
        connect!(self, on_action, [save_button] => save);
        connect!(self, on_action, [swing_open_button] => swing_open);
        connect!(self, on_action, [swing_save_button] => swing_save);
        connect!(self, on_action, [menu_item1, menu_item2, menu_item3, menu_item4] => menu_item_action);
    }
}

pub(super) type Show = Rc<dyn Fn(Option<Component>)>;

impl FlatSystemFileChooserTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        add_listeners(frame.this);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatSystemFileChooserTest> {
        let t = Rc::new(FlatSystemFileChooserTest { form: Form::new(test_panel()) });
        t.connect();
        t.this.put_client_property(FRAME_MENU_BAR, Value::Object(Rc::new(t.menu_bar1)));
        for b in [t.awt_open_button, t.awt_save_button, t.javafx_open_button, t.javafx_save_button] {
            b.set_enabled(false);
        }
        for b in [t.open_button, t.save_button, t.swing_open_button, t.swing_save_button] {
            add_event_handler(
                b,
                Rc::new(|b, e| {
                    if let Event::Mouse(e) = e {
                        if !matches!(e.kind, MouseEventKind::Moved | MouseEventKind::Dragged) {
                            println!("{:?} {:?}", b.text(), e);
                        }
                    }
                    false
                }),
            );
        }

        let state = demo_prefs::state();
        t.current_dir_field.set_text(&state.get_or("systemfilechooser.currentdir", ""));
        t.selected_file_field.set_text(&state.get_or("systemfilechooser.selectedfile", ""));
        t.selected_files_field.set_text(&state.get_or("systemfilechooser.selectedfiles", ""));
        t.current_dir_check_box.set_selected(state.get_bool("systemfilechooser.currentdir.enabled", false));
        t.selected_file_check_box.set_selected(state.get_bool("systemfilechooser.selectedfile.enabled", false));
        t.selected_files_check_box.set_selected(state.get_bool("systemfilechooser.selectedfiles.enabled", false));
        t.persist_state_check_box.set_selected(state.get_bool("systemfilechooser.persistState.enabled", false));

        t.current_dir_changed();
        t.selected_file_changed();
        t.selected_files_changed();
        t.persist_state_changed();
        t
    }
    fn persist_state_changed(&self) {
        let persist = self.persist_state_check_box.is_selected();
        set_state_store(persist.then(|| Rc::new(PrefsStateStore) as Rc<dyn StateStore>));
        demo_prefs::state().put_bool("systemfilechooser.persistState.enabled", persist);
    }
    fn open(&self) {
        let (chooser, output) = (self.configure_system_file_chooser(), self.output_field);
        show_with_owner(self.this, self.owner_frame_radio_button, self.owner_dialog_radio_button, Rc::new(move |owner| chooser.show_open_dialog(owner, move |c, approved| output_system_file_chooser(output, "Open", c, approved))));
    }
    fn save(&self) {
        let (chooser, output) = (self.configure_system_file_chooser(), self.output_field);
        show_with_owner(self.this, self.owner_frame_radio_button, self.owner_dialog_radio_button, Rc::new(move |owner| chooser.show_save_dialog(owner, move |c, approved| output_system_file_chooser(output, "Save", c, approved))));
    }
    fn swing_open(&self) {
        self.show_swing_file_chooser(FileDialogType::Open);
    }
    fn swing_save(&self) {
        self.show_swing_file_chooser(FileDialogType::Save);
    }
    fn show_swing_file_chooser(&self, dialog_type: FileDialogType) {
        let (chooser, output) = (self.configure_swing_file_chooser(), self.output_field);
        chooser.set_file_dialog_type(dialog_type);
        show_with_owner(self.this, self.owner_frame_radio_button, self.owner_dialog_radio_button, Rc::new(move |owner| {
            chooser.show_file_dialog(owner, move |c, approved| {
                let files = c.selected_files();
                let filter = c.file_filter().map(|f| f.description);
                let directories = c.file_selection_mode() != FileSelectionMode::FilesOnly;
                let title = title("Swing", if dialog_type == FileDialogType::Open { "Open" } else { "Save" }, directories, c.is_multi_file_selection());
                append_output(output, &title, approved, Some(c.current_directory()), &files, c.is_multi_file_selection(), filter);
            });
        }));
    }

    fn configure_system_file_chooser(&self) -> SystemFileChooser {
        let c = SystemFileChooser::new();
        c.set_dialog_title(non_empty(&self.dialog_title_field.text()));
        c.set_approve_button_text(non_empty(&self.approve_button_text_field.text()));
        c.set_approve_button_mnemonic(self.approve_button_mnemonic_field.text().chars().next());

        // paths
        if self.current_dir_check_box.is_selected() {
            c.set_current_directory(non_empty(&self.current_dir_field.text()).map(Path::new));
        }
        if self.selected_file_check_box.is_selected() {
            c.set_selected_file(non_empty(&self.selected_file_field.text()).map(Path::new));
        }
        if self.selected_files_check_box.is_selected() {
            c.set_selected_files(to_files(&self.selected_files_field.text()));
        }

        // options
        if self.directory_selection_check_box.is_selected() {
            c.set_file_selection_mode(FileSelectionMode::DirectoriesOnly);
        }
        c.set_multi_selection(self.multi_selection_enabled_check_box.is_selected());
        c.set_show_hidden_files(!self.use_file_hiding_check_box.is_selected());
        let use_system = self.use_system_file_chooser_check_box.is_selected();
        system_properties::set(USE_SYSTEM_FILE_CHOOSER, if use_system { "true" } else { "false" });

        // filter
        if !self.use_accept_all_file_filter_check_box.is_selected() {
            c.set_accept_all_file_filter_used(false);
        }
        for (description, types) in self.file_types() {
            let types: Vec<_> = types.split(';').collect();
            c.add_choosable_file_filter(match types[..] {
                ["*"] => FileFilter::AcceptAll,
                _ if types.iter().any(|t| t.contains(['*', '?'])) => FileFilter::patterns(&description, &types),
                _ => FileFilter::extensions(&description, &types),
            });
        }
        let filters = c.choosable_file_filters();
        if !filters.is_empty() {
            c.set_file_filter(Some(filters[self.file_type_index(filters.len())].clone()));
        }

        c.set_state_store_id(non_empty(self.state_store_id_field.selected_item().as_str().unwrap_or_default()));
        c
    }
    fn configure_swing_file_chooser(&self) -> Component {
        let c = Component::file_chooser(None);
        c.set_file_dialog_title(non_empty(&self.dialog_title_field.text()));
        c.set_approve_button_text(non_empty(&self.approve_button_text_field.text()));
        c.set_approve_button_mnemonic(self.approve_button_mnemonic_field.text().chars().next());

        // options
        if self.directory_selection_check_box.is_selected() {
            c.set_file_selection_mode(FileSelectionMode::DirectoriesOnly);
        }
        c.set_multi_file_selection(self.multi_selection_enabled_check_box.is_selected());
        c.set_show_hidden_files(!self.use_file_hiding_check_box.is_selected());

        // paths
        if self.current_dir_check_box.is_selected() {
            if let Some(dir) = non_empty(&self.current_dir_field.text()) {
                c.set_current_directory(Path::new(dir));
            }
        }
        if self.selected_file_check_box.is_selected() {
            c.set_selected_file(non_empty(&self.selected_file_field.text()).map(Path::new));
        }
        if self.selected_files_check_box.is_selected() {
            c.set_selected_files(to_files(&self.selected_files_field.text()));
        }

        // filter
        if !self.use_accept_all_file_filter_check_box.is_selected() {
            c.set_accept_all_file_filter_used(false);
        }
        for (description, types) in self.file_types() {
            if types == "*" {
                c.set_accept_all_file_filter_used(true);
            } else {
                c.add_choosable_file_filter(fc::FileFilter::extensions(&description, &types.split(';').collect::<Vec<_>>()));
            }
        }
        let filters = c.choosable_file_filters();
        if !filters.is_empty() {
            c.set_file_filter(Some(filters[self.file_type_index(filters.len())].clone()));
        }
        c
    }
    /// Descriptions and types that the user has entered.
    fn file_types(&self) -> Vec<(String, String)> {
        let item = self.file_types_field.selected_item();
        let parts: Vec<_> = item.as_str().unwrap_or_default().trim().split(',').filter(|s| !s.is_empty()).map(str::to_string).collect();
        parts.as_chunks::<2>().0.iter().map(|[d, t]| (d.clone(), t.clone())).collect()
    }
    fn file_type_index(&self, filter_count: usize) -> usize {
        (self.file_type_index_slider.value().max(0) as usize).min(filter_count - 1)
    }

    fn current_dir_changed(&self) {
        enable(self.current_dir_check_box, self.current_dir_field, self.current_dir_choose_button, "currentdir");
    }
    fn selected_file_changed(&self) {
        enable(self.selected_file_check_box, self.selected_file_field, self.selected_file_choose_button, "selectedfile");
    }
    fn selected_files_changed(&self) {
        enable(self.selected_files_check_box, self.selected_files_field, self.selected_files_choose_button, "selectedfiles");
    }
    fn choose_current_dir(&self) {
        choose("Current Directory", self.current_dir_field, FileSelectionMode::DirectoriesOnly, false, "currentdir");
    }
    fn choose_selected_file(&self) {
        choose("Selected File", self.selected_file_field, FileSelectionMode::FilesOnly, false, "selectedfile");
    }
    fn choose_selected_files(&self) {
        choose("Selected Files", self.selected_files_field, FileSelectionMode::FilesOnly, true, "selectedfiles");
    }
    fn menu_item_action(&self) {
        println!("menu item action");
    }
}

/// Stores the state of file choosers in the preferences.
struct PrefsStateStore;

impl StateStore for PrefsStateStore {
    fn get(&self, key: &str) -> Option<String> {
        let value = demo_prefs::state().get(&format!("fileChooser.{key}"));
        println!("GET {key} = {value:?}");
        value
    }
    fn put(&self, key: &str, value: Option<&str>) {
        println!("PUT {key} = {value:?}");
        let key = format!("fileChooser.{key}");
        match value {
            Some(value) => demo_prefs::state().put(&key, value),
            None => demo_prefs::state().remove(&key),
        }
    }
}

fn non_empty(s: &str) -> Option<&str> {
    Some(s).filter(|s| !s.is_empty())
}
fn to_files(s: &str) -> Vec<PathBuf> {
    s.split(',').filter(|s| !s.is_empty()).map(PathBuf::from).collect()
}

fn enable(check_box: Component, field: Component, button: Component, key: &str) {
    let enabled = check_box.is_selected();
    field.set_editable(enabled);
    button.set_enabled(enabled);
    demo_prefs::state().put_bool(&format!("systemfilechooser.{key}.enabled"), enabled);
}

/// Lets the user choose files for a text field.
fn choose(title: &str, field: Component, mode: FileSelectionMode, multi: bool, key: &str) {
    let c = Component::file_chooser(None);
    c.set_file_dialog_title(Some(title));
    c.set_file_selection_mode(mode);
    c.set_multi_file_selection(multi);
    c.set_selected_files(to_files(&field.text()));
    let key = format!("systemfilechooser.{key}");
    c.show_open_dialog(Some(field), move |c, approved| {
        if approved {
            let files = c.selected_files().iter().map(|f| f.to_string_lossy().into_owned()).collect::<Vec<_>>().join(",");
            field.set_text(&files);
            demo_prefs::state().put_or_remove(&key, &files, "");
        }
    });
}

//---- output ----

fn title(kind: &str, dialog_type: &str, directories: bool, multi: bool) -> String {
    format!("---- {kind} {dialog_type} {}{}----", if directories { " directory-sel " } else { "" }, if multi { " multi-sel " } else { "" })
}
fn output_system_file_chooser(output: Component, dialog_type: &str, c: &SystemFileChooser, approved: bool) {
    let directories = c.file_selection_mode() != FileSelectionMode::FilesOnly;
    let title = title("System", dialog_type, directories, c.is_multi_selection());
    append_output(output, &title, approved, c.current_directory(), &c.selected_files(), c.is_multi_selection(), c.file_filter().map(|f| f.description()));
}
fn append_output(output: Component, title: &str, approved: bool, directory: Option<PathBuf>, files: &[PathBuf], multi: bool, filter: Option<String>) {
    let text = |f: Option<&PathBuf>| f.map_or("null".to_string(), |f| f.to_string_lossy().into_owned());
    let all: Vec<_> = files.iter().filter(|_| multi).map(|f| text(Some(f))).collect();
    let s = format!(
        "{}{title}\nresult = {}\ncurrentDirectory = {}\nselectedFile = {}\nselectedFiles = [{}]\nfileFilter = {}\n\n",
        output.text(),
        if approved { "approved" } else { "canceled" },
        text(directory.as_ref()),
        text(files.first()),
        all.join("\n    "),
        filter.unwrap_or("null".into()),
    );
    output.set_text(&s);
    output.set_caret_position(s.chars().count());
}

//---- window events ----

pub(super) fn add_listeners(w: Component) {
    let name = |w: Component| w.prop_str("title").unwrap_or_default();
    w.add_property_listener(Rc::new(move |w, property, _, new| {
        let event = match (property, new.as_bool()) {
            ("active", Some(true)) => "WINDOW_ACTIVATED",
            ("active", _) => "WINDOW_DEACTIVATED",
            ("visible", Some(true)) => "WINDOW_OPENED",
            ("maximized" | "iconified" | "fullScreen", _) => "WINDOW_STATE_CHANGED",
            _ => return,
        };
        println!("{event:<20}  source {}", name(w));
    }));
    window::on_closing(w, move |w| {
        println!("WINDOW_CLOSING        source {}", name(w));
        true
    });
    window::on_closed(w, move |w| println!("WINDOW_CLOSED         source {}", name(w)));
}

//---- owner ----

/// Shows a file dialog that is owned by the window of a component, by another dialog, or has no owner.
pub(super) fn show_with_owner(c: Component, owner_frame_radio_button: Component, owner_dialog_radio_button: Component, show: Show) {
    let frame = c.window();
    if owner_frame_radio_button.is_selected() {
        show(frame);
    } else if owner_dialog_radio_button.is_selected() {
        show_dummy_modal_dialog(frame, show);
    } else {
        show(None);
    }
}

/// Shows a modal dialog that owns the file dialog.
fn show_dummy_modal_dialog(owner: Option<Component>, show: Show) {
    let d = window::dialog(owner, "Dummy Modal Dialog", true);
    window::set_close_operation(d, window::CloseOperation::Dispose);
    let c = window::content_pane(d);
    c.set_layout(Some(MigLayout::new("hidemode 3", "[fill][fill]", "[]0[]0[]para[][198]")));

    c.add_to(Component::label("Modality type:"), "cell 0 0");
    let group = ButtonGroup::new();
    for (row, (text, modal)) in [("Application", true), ("modeless", false)].into_iter().enumerate() {
        let b = Component::radio_button(text);
        b.set_selected(modal);
        b.on_action(move |_| {
            d.set_prop("modal", modal);
            window::close(d);
            window::show(d);
        });
        group.add(b);
        c.add_to(b, format!("cell 1 {row}").as_str());
    }

    let modal_dialog_button = Component::button("Show Modal Dialog...");
    let s = show.clone();
    modal_dialog_button.on_action(move |_| show_dummy_modal_dialog(Some(d), s.clone()));
    c.add_to(modal_dialog_button, "cell 0 2 2 1");
    let file_dialog_button = Component::button("Show File Dialog...");
    let s = show.clone();
    file_dialog_button.on_action(move |_| s(Some(d)));
    c.add_to(file_dialog_button, "cell 0 3 2 1");

    window::pack(d);
    add_listeners(d);
    register_key(c, "ESCAPE", move || window::request_close(d));
    match owner {
        Some(o) => d.set_location(o.x() + d.width() / 2, o.y() + 40),
        None => window::set_location_relative_to(d, None),
    }
    window::show(d);
    invoke_later(move || show(Some(d)));
}
