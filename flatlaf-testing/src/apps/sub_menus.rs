//! Many nested menus (port of `FlatSubMenusTest`).

use super::prelude::*;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub menu_bar: Component,
    pub show_popup_menu_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let show_popup_menu_button = Component::button("");
        let menu_bar = Component::menu_bar();
        let menu3 = Component::menu("");
        let menu_item1 = Component::menu_item("");
        let menu_item50 = Component::menu_item("");
        let menu4 = Component::menu("");
        let menu_item9 = Component::menu_item("");
        let menu_item10 = Component::menu_item("");
        let menu_item11 = Component::menu_item("");
        let menu8 = Component::menu("");
        let menu21 = Component::menu("");
        let menu_item81 = Component::menu_item("");
        let menu_item82 = Component::menu_item("");
        let menu_item83 = Component::menu_item("");
        let menu_item41 = Component::menu_item("");
        let menu_item42 = Component::menu_item("");
        let menu_item43 = Component::menu_item("");
        let menu_item44 = Component::menu_item("");
        let menu_item45 = Component::menu_item("");
        let menu_item46 = Component::menu_item("");
        let menu_item12 = Component::menu_item("");
        let menu_item13 = Component::menu_item("");
        let menu_item14 = Component::menu_item("");
        let menu_item2 = Component::menu_item("");
        let menu5 = Component::menu("");
        let menu_item15 = Component::menu_item("");
        let menu_item16 = Component::menu_item("");
        let menu_item17 = Component::menu_item("");
        let menu_item18 = Component::menu_item("");
        let menu_item19 = Component::menu_item("");
        let menu_item20 = Component::menu_item("");
        let menu_item21 = Component::menu_item("");
        let menu_item22 = Component::menu_item("");
        let menu_item23 = Component::menu_item("");
        let menu_item24 = Component::menu_item("");
        let menu_item25 = Component::menu_item("");
        let menu_item26 = Component::menu_item("");
        let menu_item27 = Component::menu_item("");
        let menu_item28 = Component::menu_item("");
        let menu_item29 = Component::menu_item("");
        let menu6 = Component::menu("");
        let menu_item30 = Component::menu_item("");
        let menu_item31 = Component::menu_item("");
        let menu_item32 = Component::menu_item("");
        let menu9 = Component::menu("");
        let menu_item47 = Component::menu_item("");
        let menu_item48 = Component::menu_item("");
        let menu_item49 = Component::menu_item("");
        let menu_item33 = Component::menu_item("");
        let menu_item34 = Component::menu_item("");
        let menu_item3 = Component::menu_item("");
        let menu_item4 = Component::menu_item("");
        let menu_item5 = Component::menu_item("");
        let menu_item6 = Component::menu_item("");
        let menu_item7 = Component::menu_item("");
        let menu_item8 = Component::menu_item("");
        let menu7 = Component::menu("");
        let menu_item35 = Component::menu_item("");
        let menu_item37 = Component::menu_item("");
        let menu_item36 = Component::menu_item("");
        let menu_item38 = Component::menu_item("");
        let menu_item39 = Component::menu_item("");
        let menu_item40 = Component::menu_item("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[]",
            "[]",
        )));
        show_popup_menu_button.set_text("show JPopupMenu");
        this.add_to(show_popup_menu_button, "cell 0 0");
        menu3.set_text("main menu");
        menu_item1.set_text("text");
        menu3.add(menu_item1);
        menu_item50.set_text("text");
        menu3.add(menu_item50);
        menu4.set_text("text");
        menu_item9.set_text("text");
        menu4.add(menu_item9);
        menu_item10.set_text("text text");
        menu4.add(menu_item10);
        menu_item11.set_text("text");
        menu4.add(menu_item11);
        menu8.set_text("text");
        menu21.set_text("text");
        menu_item81.set_text("text");
        menu21.add(menu_item81);
        menu_item82.set_text("text");
        menu21.add(menu_item82);
        menu_item83.set_text("text");
        menu21.add(menu_item83);
        menu8.add(menu21);
        menu_item41.set_text("text");
        menu8.add(menu_item41);
        menu_item42.set_text("text");
        menu8.add(menu_item42);
        menu_item43.set_text("text");
        menu8.add(menu_item43);
        menu_item44.set_text("text");
        menu8.add(menu_item44);
        menu_item45.set_text("text");
        menu8.add(menu_item45);
        menu_item46.set_text("text");
        menu8.add(menu_item46);
        menu4.add(menu8);
        menu_item12.set_text("text");
        menu4.add(menu_item12);
        menu_item13.set_text("text");
        menu4.add(menu_item13);
        menu_item14.set_text("text");
        menu4.add(menu_item14);
        menu3.add(menu4);
        menu_item2.set_text("text");
        menu3.add(menu_item2);
        menu5.set_text("text");
        menu_item15.set_text("text bla bla");
        menu5.add(menu_item15);
        menu_item16.set_text("text");
        menu5.add(menu_item16);
        menu_item17.set_text("text");
        menu5.add(menu_item17);
        menu_item18.set_text("text");
        menu5.add(menu_item18);
        menu_item19.set_text("text");
        menu5.add(menu_item19);
        menu_item20.set_text("text");
        menu5.add(menu_item20);
        menu_item21.set_text("text");
        menu5.add(menu_item21);
        menu_item22.set_text("text");
        menu5.add(menu_item22);
        menu_item23.set_text("text");
        menu5.add(menu_item23);
        menu_item24.set_text("text");
        menu5.add(menu_item24);
        menu_item25.set_text("text");
        menu5.add(menu_item25);
        menu_item26.set_text("text");
        menu5.add(menu_item26);
        menu_item27.set_text("text");
        menu5.add(menu_item27);
        menu_item28.set_text("text");
        menu5.add(menu_item28);
        menu_item29.set_text("text");
        menu5.add(menu_item29);
        menu3.add(menu5);
        menu6.set_text("text");
        menu_item30.set_text("text o text");
        menu6.add(menu_item30);
        menu_item31.set_text("text");
        menu6.add(menu_item31);
        menu_item32.set_text("text");
        menu6.add(menu_item32);
        menu9.set_text("text");
        menu_item47.set_text("text");
        menu9.add(menu_item47);
        menu_item48.set_text("text");
        menu9.add(menu_item48);
        menu_item49.set_text("text");
        menu9.add(menu_item49);
        menu6.add(menu9);
        menu_item33.set_text("text");
        menu6.add(menu_item33);
        menu_item34.set_text("text");
        menu6.add(menu_item34);
        menu3.add(menu6);
        menu_item3.set_text("text");
        menu3.add(menu_item3);
        menu_item4.set_text("longer text");
        menu3.add(menu_item4);
        menu_item5.set_text("text");
        menu3.add(menu_item5);
        menu_item6.set_text("text");
        menu3.add(menu_item6);
        menu_item7.set_text("text");
        menu3.add(menu_item7);
        menu_item8.set_text("text");
        menu3.add(menu_item8);
        menu7.set_text("text");
        menu_item35.set_text("text abc");
        menu7.add(menu_item35);
        menu_item37.set_text("text");
        menu7.add(menu_item37);
        menu_item36.set_text("text");
        menu7.add(menu_item36);
        menu_item38.set_text("text");
        menu7.add(menu_item38);
        menu_item39.set_text("text");
        menu7.add(menu_item39);
        menu_item40.set_text("text");
        menu7.add(menu_item40);
        menu3.add(menu7);
        menu_bar.add(menu3);
        Form {
            this,
            menu_bar,
            show_popup_menu_button,
        }
    }
}

pub struct FlatSubMenusTest {
    form: Form,
}

impl Deref for FlatSubMenusTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatSubMenusTest {
    fn connect(self: &Rc<Self>) {
                connect!(self, on_action, [show_popup_menu_button] => show_popup_menu);
    }
}

impl FlatSubMenusTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        ui_manager::put("FlatLaf.debug.menu.showSafeTriangle", true);
        frame.apply_component_orientation_to_frame.set(true);
        frame.set_content(|| {
            let t = Self::new();
            t.this.put_client_property(FRAME_MENU_BAR, Value::Object(Rc::new(t.menu_bar)));
            t.this
        });
    }
    pub fn new() -> Rc<FlatSubMenusTest> {
        let t = Rc::new(FlatSubMenusTest { form: Form::new(test_panel()) });
        t.connect();
        t
    }
    fn show_popup_menu(&self) {
        let invoker = self.show_popup_menu_button;
        let popup_menu = Component::new_popup_menu();
        for text in ["text", "text text"] {
            popup_menu.add(Component::menu_item(text));
        }
        let menu = |before: usize, menus: Vec<Component>, after: usize| {
            let menu = Component::menu("text");
            let items = |n| (0..n).map(|_| Component::menu_item("text"));
            items(before).chain(menus).chain(items(after)).for_each(|c| menu.add(c));
            menu
        };
        popup_menu.add(menu(2, vec![menu(0, vec![menu(0, vec![menu(3, vec![], 0), menu(3, vec![], 0)], 2)], 3)], 2));
        popup_menu.add(Component::menu_item("text"));
        popup_menu.add(menu(3, vec![], 0));
        popup_menu.add(menu(3, vec![], 0));
        for _ in 0..3 {
            popup_menu.add(Component::menu_item("text"));
        }
        popup_menu.add(menu(3, vec![], 0));
        popup_menu.set_left_to_right_tree(self.this.is_left_to_right());
        popup_menu.show_popup(invoker, 0, invoker.height());
    }
}
