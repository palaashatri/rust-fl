use flatlaf::swing::button;

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub dialog_pane: Component,
    pub content_panel: Component,
    pub label1: Component,
    pub text_field1: Component,
    pub label3: Component,
    pub combo_box2: Component,
    pub label2: Component,
    pub combo_box1: Component,
    pub button_bar: Component,
    pub ok_button: Component,
    pub cancel_button: Component,
    pub menu_bar1: Component,
    pub menu1: Component,
    pub menu_item8: Component,
    pub menu_item7: Component,
    pub menu_item6: Component,
    pub menu_item5: Component,
    pub menu_item4: Component,
    pub menu_item3: Component,
    pub menu_item2: Component,
    pub menu_item1: Component,
    pub menu2: Component,
    pub menu_item18: Component,
    pub menu_item17: Component,
    pub menu_item16: Component,
    pub menu_item15: Component,
    pub menu_item14: Component,
    pub menu_item13: Component,
    pub menu_item12: Component,
    pub menu_item11: Component,
    pub menu_item10: Component,
    pub menu_item9: Component,
    pub menu3: Component,
    pub menu_item25: Component,
    pub menu_item26: Component,
    pub menu_item24: Component,
    pub menu_item23: Component,
    pub menu_item22: Component,
    pub menu_item21: Component,
    pub menu_item20: Component,
    pub menu_item19: Component,
    pub popup_menu1: Component,
    pub cut_menu_item: Component,
    pub copy_menu_item: Component,
    pub paste_menu_item: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let dialog_pane = Component::panel(FlowLayout::centered());
        let content_panel = Component::panel(FlowLayout::centered());
        let label1 = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let label3 = Component::label("");
        let combo_box2 = Component::combo_box([] as [&str; 0]);
        let label2 = Component::label("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let button_bar = Component::panel(FlowLayout::centered());
        let ok_button = Component::button("");
        let cancel_button = Component::button("");
        let menu_bar1 = Component::menu_bar();
        let menu1 = Component::menu("");
        let menu_item8 = Component::menu_item("");
        let menu_item7 = Component::menu_item("");
        let menu_item6 = Component::menu_item("");
        let menu_item5 = Component::menu_item("");
        let menu_item4 = Component::menu_item("");
        let menu_item3 = Component::menu_item("");
        let menu_item2 = Component::menu_item("");
        let menu_item1 = Component::menu_item("");
        let menu2 = Component::menu("");
        let menu_item18 = Component::menu_item("");
        let menu_item17 = Component::menu_item("");
        let menu_item16 = Component::menu_item("");
        let menu_item15 = Component::menu_item("");
        let menu_item14 = Component::menu_item("");
        let menu_item13 = Component::menu_item("");
        let menu_item12 = Component::menu_item("");
        let menu_item11 = Component::menu_item("");
        let menu_item10 = Component::menu_item("");
        let menu_item9 = Component::menu_item("");
        let menu3 = Component::menu("");
        let menu_item25 = Component::menu_item("");
        let menu_item26 = Component::menu_item("");
        let menu_item24 = Component::menu_item("");
        let menu_item23 = Component::menu_item("");
        let menu_item22 = Component::menu_item("");
        let menu_item21 = Component::menu_item("");
        let menu_item20 = Component::menu_item("");
        let menu_item19 = Component::menu_item("");
        let popup_menu1 = Component::new_popup_menu();
        let cut_menu_item = Component::menu_item("");
        let copy_menu_item = Component::menu_item("");
        let paste_menu_item = Component::menu_item("");
        this.set_prop("title", "New");
        let content_pane = window::content_pane(this);
        content_pane.set_layout(Some(BorderLayout::new(0, 0)));
        dialog_pane.set_layout(Some(BorderLayout::new(0, 0)));
        content_panel.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[fill][grow,fill]",
            "[][][]",
        )));
        label1.set_text("Name:");
        content_panel.add_to(label1, "cell 0 0");
        text_field1.set_component_popup_menu(Some(popup_menu1));
        content_panel.add_to(text_field1, "cell 1 0");
        label3.set_text("Package:");
        content_panel.add_to(label3, "cell 0 1");
        combo_box2.set_editable(true);
        combo_box2.set_combo_items(strings(&["com.myapp", "com.myapp.core", "com.myapp.ui", "com.myapp.util", "com.myapp.extras", "com.myapp.components", "com.myapp.dialogs", "com.myapp.windows"]));
        content_panel.add_to(combo_box2, "cell 1 1");
        label2.set_text("Type:");
        content_panel.add_to(label2, "cell 0 2");
        combo_box1.set_combo_items(strings(&["Class", "Interface", "Package", "Annotation", "Enum", "Record", "Java Project", "Project", "Folder", "File"]));
        content_panel.add_to(combo_box1, "cell 1 2");
        dialog_pane.add_to(content_panel, BORDER_CENTER);
        button_bar.set_layout(Some(MigLayout::new(
            "insets dialog,alignx right",
            "[button,fill][button,fill]",
            "",
        )));
        ok_button.set_text("OK");
        button_bar.add_to(ok_button, "cell 0 0");
        cancel_button.set_text("Cancel");
        button_bar.add_to(cancel_button, "cell 1 0");
        dialog_pane.add_to(button_bar, SOUTH);
        menu1.set_text("text");
        menu_item8.set_text("text");
        menu1.add(menu_item8);
        menu_item7.set_text("text");
        menu1.add(menu_item7);
        menu_item6.set_text("text");
        menu1.add(menu_item6);
        menu_item5.set_text("text");
        menu1.add(menu_item5);
        menu_item4.set_text("text");
        menu1.add(menu_item4);
        menu_item3.set_text("text");
        menu1.add(menu_item3);
        menu_item2.set_text("text");
        menu1.add(menu_item2);
        menu_item1.set_text("text");
        menu1.add(menu_item1);
        menu_bar1.add(menu1);
        menu2.set_text("text");
        menu_item18.set_text("text");
        menu2.add(menu_item18);
        menu_item17.set_text("text");
        menu2.add(menu_item17);
        menu_item16.set_text("text");
        menu2.add(menu_item16);
        menu_item15.set_text("text");
        menu2.add(menu_item15);
        menu_item14.set_text("text");
        menu2.add(menu_item14);
        menu_item13.set_text("text");
        menu2.add(menu_item13);
        menu_item12.set_text("text");
        menu2.add(menu_item12);
        menu_item11.set_text("text");
        menu2.add(menu_item11);
        menu_item10.set_text("text");
        menu2.add(menu_item10);
        menu_item9.set_text("text");
        menu2.add(menu_item9);
        menu_bar1.add(menu2);
        menu3.set_text("text");
        menu_item25.set_text("text");
        menu3.add(menu_item25);
        menu_item26.set_text("text");
        menu3.add(menu_item26);
        menu_item24.set_text("text");
        menu3.add(menu_item24);
        menu_item23.set_text("text");
        menu3.add(menu_item23);
        menu_item22.set_text("text");
        menu3.add(menu_item22);
        menu_item21.set_text("text");
        menu3.add(menu_item21);
        menu_item20.set_text("text");
        menu3.add(menu_item20);
        menu_item19.set_text("text");
        menu3.add(menu_item19);
        menu_bar1.add(menu3);
        dialog_pane.add_to(menu_bar1, NORTH);
        content_pane.add_to(dialog_pane, BORDER_CENTER);
        cut_menu_item.set_text("Cut");
        cut_menu_item.set_mnemonic('C');
        popup_menu1.add(cut_menu_item);
        copy_menu_item.set_text("Copy");
        copy_menu_item.set_mnemonic('O');
        popup_menu1.add(copy_menu_item);
        paste_menu_item.set_text("Paste");
        paste_menu_item.set_mnemonic('P');
        text_action(cut_menu_item, Component::cut);
        text_action(copy_menu_item, Component::copy);
        text_action(paste_menu_item, Component::paste);
        popup_menu1.add(paste_menu_item);
        Form {
            this,
            dialog_pane,
            content_panel,
            label1,
            text_field1,
            label3,
            combo_box2,
            label2,
            combo_box1,
            button_bar,
            ok_button,
            cancel_button,
            menu_bar1,
            menu1,
            menu_item8,
            menu_item7,
            menu_item6,
            menu_item5,
            menu_item4,
            menu_item3,
            menu_item2,
            menu_item1,
            menu2,
            menu_item18,
            menu_item17,
            menu_item16,
            menu_item15,
            menu_item14,
            menu_item13,
            menu_item12,
            menu_item11,
            menu_item10,
            menu_item9,
            menu3,
            menu_item25,
            menu_item26,
            menu_item24,
            menu_item23,
            menu_item22,
            menu_item21,
            menu_item20,
            menu_item19,
            popup_menu1,
            cut_menu_item,
            copy_menu_item,
            paste_menu_item,
        }
    }
}

pub struct NewDialog {
    form: Form,
}

impl Deref for NewDialog {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl NewDialog {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [ok_button] => ok_action_performed);
        connect!(self, on_action, [cancel_button] => cancel_action_performed);
    }
}

impl NewDialog {
    pub fn new(owner: Component) -> Rc<NewDialog> {
        let d = window::dialog(Some(owner), "New", true);
        window::set_close_operation(d, window::CloseOperation::Dispose);
        let t = Rc::new(NewDialog { form: Form::new(d) });
        t.connect();

        // hide menu bar, which is here for testing
        t.menu_bar1.set_visible(false);
        if let Some(rp) = window::root_pane(d) {
            button::set_default_button(rp, Some(t.ok_button));
        }
        window::pack(d);
        window::set_location_relative_to(d, Some(owner));

        // register ESC key to close dialog
        register_key(window::content_pane(d), "ESCAPE", move || window::request_close(d));
        t
    }
    fn ok_action_performed(&self) {
        println!("ok");
        window::request_close(self.this);
    }
    fn cancel_action_performed(&self) {
        println!("cancel");
        window::request_close(self.this);
    }
}
