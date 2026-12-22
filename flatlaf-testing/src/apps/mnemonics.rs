//! Mnemonics (port of `FlatMnemonicsTest`).

use super::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub always_show_mnemonics_check_box: Component,
    pub menu_bar: Component,
    pub button2: Component,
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
        let label1 = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let label2 = Component::label("");
        let text_field2 = Component::text_field("", 0);
        let label3 = Component::label("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let check_box1 = Component::check_box("");
        let button1 = Component::button("");
        let label4 = Component::label("");
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let text_area1 = Component::text_area("", 0, 0);
        let tabbed_pane1 = Component::tabbed_pane();
        let panel1 = Component::panel(FlowLayout::centered());
        let label7 = Component::label("");
        let panel2 = Component::panel(FlowLayout::centered());
        let label6 = Component::label("");
        let panel3 = Component::panel(FlowLayout::centered());
        let label5 = Component::label("");
        let always_show_mnemonics_check_box = Component::check_box("");
        let button2 = Component::button("");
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
        let popup_menu1 = Component::new_popup_menu();
        let cut_menu_item2 = Component::menu_item("");
        let copy_menu_item2 = Component::menu_item("");
        let paste_menu_item2 = Component::menu_item("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[fill][150,fill]para[300,grow,fill]",
            "[][][][][]para[][]para[]",
        )));
        label1.set_text("Name");
        label1.set_label_for(Some(text_field1));
        label1.set_mnemonic('N');
        this.add_to(label1, "cell 0 0,alignx left,growx 0");
        text_field1.set_component_popup_menu(Some(popup_menu1));
        this.add_to(text_field1, "cell 1 0");
        label2.set_text("Phone");
        label2.set_label_for(Some(text_field2));
        label2.set_mnemonic('P');
        this.add_to(label2, "cell 0 1");
        text_field2.set_component_popup_menu(Some(popup_menu1));
        this.add_to(text_field2, "cell 1 1");
        label3.set_text("Planet");
        label3.set_mnemonic('A');
        label3.set_label_for(Some(combo_box1));
        this.add_to(label3, "cell 0 2");
        combo_box1.set_combo_items(strings(&["Earth", "Moon", "Mars"]));
        combo_box1.set_component_popup_menu(Some(popup_menu1));
        this.add_to(combo_box1, "cell 1 2");
        check_box1.set_text("Astronaut");
        check_box1.set_mnemonic('S');
        check_box1.set_component_popup_menu(Some(popup_menu1));
        this.add_to(check_box1, "cell 1 3");
        button1.set_text("Lift off");
        button1.set_mnemonic('L');
        button1.set_component_popup_menu(Some(popup_menu1));
        this.add_to(button1, "cell 1 4,alignx left,growx 0");
        label4.set_text("Text area that consumes Alt key:");
        label4.set_label_for(Some(text_area1));
        label4.set_mnemonic('T');
        this.add_to(label4, "cell 1 5");
        text_area1.set_prop("rows", 4);
        text_area1.set_component_popup_menu(Some(popup_menu1));
        flatlaf::ui::add_event_handler(
            text_area1,
            Rc::new(|_, e| {
                // consume Alt key on release
                matches!(e, Event::Key(k) if k.kind == KeyEventKind::Released && k.key == "ALT")
            }),
        );
        scroll_pane1.set_viewport_view(Some(text_area1));
        this.add_to(scroll_pane1, "cell 1 6,grow");
        panel1.set_layout(Some(FlowLayout::centered()));
        label7.set_text("Guitar");
        panel1.add(label7);
        tabbed_pane1.add_tab("Guitar", panel1);
        tabbed_pane1.set_tab_mnemonic_at(0, Some('G'));
        panel2.set_layout(Some(FlowLayout::centered()));
        label6.set_text("Drums");
        panel2.add(label6);
        tabbed_pane1.add_tab("Drums", panel2);
        tabbed_pane1.set_tab_mnemonic_at(1, Some('D'));
        panel3.set_layout(Some(FlowLayout::centered()));
        label5.set_text("Keyboard");
        panel3.add(label5);
        tabbed_pane1.add_tab("Keyboard", panel3);
        tabbed_pane1.set_tab_mnemonic_at(2, Some('K'));
        this.add_to(tabbed_pane1, "cell 2 6,aligny top,growy 0");
        always_show_mnemonics_check_box.set_text("Always show mnemonics");
        always_show_mnemonics_check_box.set_mnemonic('M');
        always_show_mnemonics_check_box.put_client_property("FlatLaf.internal.testing.ignore", true);
        this.add_to(always_show_mnemonics_check_box, "cell 0 7 2 1,alignx left,growx 0");
        button2.set_text("Open Dialog");
        button2.put_client_property("FlatLaf.internal.testing.ignore", true);
        this.add_to(button2, "cell 2 7,alignx left,growx 0");
        file_menu.set_text("File");
        file_menu.set_mnemonic('F');
        new_menu_item.set_text("New");
        new_menu_item.set_accelerator("ctrl J");
        new_menu_item.set_mnemonic('N');
        file_menu.add(new_menu_item);
        open_menu_item.set_text("Open");
        open_menu_item.set_accelerator("alt J");
        open_menu_item.set_mnemonic('O');
        file_menu.add(open_menu_item);
        file_menu.add_separator();
        close_menu_item.set_text("Close");
        close_menu_item.set_accelerator("alt ctrl J");
        close_menu_item.set_mnemonic('C');
        file_menu.add(close_menu_item);
        close_menu_item2.set_text("Close All");
        close_menu_item2.set_accelerator("shift alt J");
        file_menu.add(close_menu_item2);
        file_menu.add_separator();
        exit_menu_item.set_text("Exit");
        exit_menu_item.set_accelerator(&menu_key("shift alt J"));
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
        cut_menu_item2.set_text("Cut");
        cut_menu_item2.set_mnemonic('C');
        popup_menu1.add(cut_menu_item2);
        copy_menu_item2.set_text("Copy");
        copy_menu_item2.set_mnemonic('O');
        popup_menu1.add(copy_menu_item2);
        paste_menu_item2.set_text("Paste");
        paste_menu_item2.set_mnemonic('P');
        popup_menu1.add(paste_menu_item2);
        Form {
            this,
            always_show_mnemonics_check_box,
            menu_bar,
            button2,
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

pub struct FlatMnemonicsTest {
    form: Form,
}

impl Deref for FlatMnemonicsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatMnemonicsTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [always_show_mnemonics_check_box] => always_show_mnemonics_changed);
        connect!(self, on_action, [button2] => open_dialog);
        connect!(self, on_action, [new_menu_item, open_menu_item, close_menu_item, close_menu_item2, exit_menu_item, undo_menu_item, redo_menu_item, delete_menu_item, check_box_menu_item1, error_log_view_menu_item, search_view_menu_item, project_view_menu_item, structure_view_menu_item, properties_view_menu_item, about_menu_item] => menu_item_action_performed(c));
    }
}

impl FlatMnemonicsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatMnemonicsTest> {
        let t = Rc::new(FlatMnemonicsTest { form: Form::new(test_panel()) });
        t.connect();
        put_component(t.this, FRAME_MENU_BAR, t.menu_bar);
        t
    }
    fn menu_item_action_performed(&self, item: Component) {
        show_message_dialog(Some(self.this), item.action_command(), Some("Menu Item"), PLAIN_MESSAGE);
    }
    fn always_show_mnemonics_changed(&self) {
        ui_manager::put("Component.hideMnemonics", !self.always_show_mnemonics_check_box.is_selected());
        if let Some(w) = self.this.window() {
            w.repaint();
        }
    }
    fn open_dialog(&self) {
        show_message_dialog(Some(self.this), FlatMnemonicsTest::new().this, None, INFORMATION_MESSAGE);
    }
}
