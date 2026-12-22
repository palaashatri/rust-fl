//! Baseline alignment of components (port of `FlatBaselineTest`).

use super::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label1 = Component::label("");
        let button1 = Component::button("");
        let toggle_button1 = Component::toggle_button("");
        let check_box1 = Component::check_box("");
        let radio_button1 = Component::radio_button("");
        let text_field4 = Component::text_field("", 0);
        let label2 = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let formatted_text_field1 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let password_field1 = Component::password_field("", 0);
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let combo_box2 = Component::combo_box([] as [&str; 0]);
        let spinner1 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let label6 = Component::label("");
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let text_area1 = Component::text_area("", 0, 0);
        let text_area2 = Component::text_area("", 0, 0);
        let text_field2 = Component::text_field("", 0);
        let label7 = Component::label("");
        let scroll_pane3 = Component::new(Kind::ScrollPane);
        let list1 = Component::list([] as [&str; 0]);
        let scroll_pane4 = Component::new(Kind::ScrollPane);
        let tree1 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let scroll_pane5 = Component::new(Kind::ScrollPane);
        let table1 = Component::table(Rc::new(DefaultTableModel::default()));
        let text_field3 = Component::text_field("", 0);
        let label3 = Component::label("");
        let slider1 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider6 = Component::slider(HORIZONTAL, 0, 100, 50);
        let label8 = Component::label("");
        let slider7 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider8 = Component::slider(HORIZONTAL, 0, 100, 50);
        let label4 = Component::label("");
        let progress_bar1 = Component::progress_bar(HORIZONTAL, 0, 100);
        let progress_bar3 = Component::progress_bar(HORIZONTAL, 0, 100);
        let separator1 = Component::separator(HORIZONTAL);
        let label5 = Component::label("");
        let slider2 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider3 = Component::slider(HORIZONTAL, 0, 100, 50);
        let progress_bar2 = Component::progress_bar(HORIZONTAL, 0, 100);
        let progress_bar4 = Component::progress_bar(HORIZONTAL, 0, 100);
        let h_spacer1 = null_panel();
        let label9 = Component::label("");
        let slider4 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider5 = Component::slider(HORIZONTAL, 0, 100, 50);
        let h_spacer2 = null_panel();
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[fill][fill][fill][fill][fill][fill][fill][fill]",
            "[][][50][::80][][][][][]",
        )));
        label1.set_text("Dext");
        this.add_to(label1, "cell 0 0");
        button1.set_text("Dext");
        this.add_to(button1, "cell 1 0");
        toggle_button1.set_text("Dext");
        this.add_to(toggle_button1, "cell 2 0");
        check_box1.set_text("Dext");
        this.add_to(check_box1, "cell 3 0");
        radio_button1.set_text("Dext");
        this.add_to(radio_button1, "cell 4 0");
        text_field4.set_text("Dext field");
        this.add_to(text_field4, "cell 7 0");
        label2.set_text("Dext");
        this.add_to(label2, "cell 0 1");
        text_field1.set_text("Dext");
        this.add_to(text_field1, "cell 1 1");
        formatted_text_field1.set_text("Dext");
        this.add_to(formatted_text_field1, "cell 2 1");
        password_field1.set_text("Dext");
        this.add_to(password_field1, "cell 3 1");
        combo_box1.set_combo_items(strings(&["Dext"]));
        this.add_to(combo_box1, "cell 4 1");
        combo_box2.set_combo_items(strings(&["Dext"]));
        combo_box2.set_editable(true);
        this.add_to(combo_box2, "cell 5 1");
        this.add_to(spinner1, "cell 6 1");
        label6.set_text("Dext");
        this.add_to(label6, "cell 0 2");
        text_area1.set_text("Dext");
        text_area1.set_prop("rows", 4);
        scroll_pane1.set_viewport_view(Some(text_area1));
        this.add_to(scroll_pane1, "cell 1 2");
        text_area2.set_text("Dext");
        text_area2.set_prop("rows", 4);
        this.add_to(text_area2, "cell 2 2");
        text_field2.set_text("Dext field");
        this.add_to(text_field2, "cell 7 2");
        label7.set_text("Dext");
        this.add_to(label7, "cell 0 3");
        list1.set_list_items(strings(&["Dext", "Dext", "Dext"]));
        scroll_pane3.set_viewport_view(Some(list1));
        this.add_to(scroll_pane3, "cell 1 3");
        let tree_model = DefaultTreeModel::new("Dext");
        tree_model.add(0, "Dext");
        tree_model.add(0, "Dext");
        tree1.set_tree_model(Rc::new(tree_model));
        scroll_pane4.set_viewport_view(Some(tree1));
        this.add_to(scroll_pane4, "cell 2 3");
        table1.set_table_model(Rc::new(DefaultTableModel::new(&["Dext", ""], vec![strings(&["Dext", "0"]), strings(&["Dext ", "1"])])));
        scroll_pane5.set_viewport_view(Some(table1));
        this.add_to(scroll_pane5, "cell 3 3,wmax 100");
        text_field3.set_text("Dext field");
        this.add_to(text_field3, "cell 7 3");
        label3.set_text("Dext");
        this.add_to(label3, "cell 0 4");
        this.add_to(slider1, "cell 1 4 7 1");
        slider6.set_prop("paintTicks", true);
        slider6.set_prop("majorTickSpacing", 25);
        slider6.set_prop("minorTickSpacing", 5);
        this.add_to(slider6, "cell 1 4 7 1");
        label8.set_text("Dext");
        this.add_to(label8, "cell 0 5");
        slider7.set_prop("paintLabels", true);
        slider7.set_prop("majorTickSpacing", 25);
        slider7.set_prop("minorTickSpacing", 5);
        this.add_to(slider7, "cell 1 5 7 1");
        slider8.set_prop("paintLabels", true);
        slider8.set_prop("paintTicks", true);
        slider8.set_prop("majorTickSpacing", 25);
        slider8.set_prop("minorTickSpacing", 5);
        this.add_to(slider8, "cell 1 5 7 1");
        label4.set_text("Dext");
        this.add_to(label4, "cell 0 6");
        progress_bar1.set_value(30);
        this.add_to(progress_bar1, "cell 1 6 7 1");
        progress_bar3.set_prop("stringPainted", true);
        progress_bar3.set_value(30);
        this.add_to(progress_bar3, "cell 1 6 7 1");
        this.add_to(separator1, "cell 1 6 7 1");
        label5.set_text("Dext");
        this.add_to(label5, "cell 0 7");
        slider2.set_orientation(VERTICAL);
        this.add_to(slider2, "cell 1 7 7 1");
        slider3.set_orientation(VERTICAL);
        slider3.set_prop("paintTicks", true);
        slider3.set_prop("majorTickSpacing", 25);
        slider3.set_prop("minorTickSpacing", 5);
        this.add_to(slider3, "cell 1 7 7 1");
        progress_bar2.set_orientation(VERTICAL);
        progress_bar2.set_value(30);
        this.add_to(progress_bar2, "cell 1 7 7 1");
        progress_bar4.set_orientation(VERTICAL);
        progress_bar4.set_prop("stringPainted", true);
        progress_bar4.set_value(30);
        this.add_to(progress_bar4, "cell 1 7 7 1");
        this.add_to(h_spacer1, "cell 1 7 7 1,growx");
        label9.set_text("Dext");
        this.add_to(label9, "cell 0 8");
        slider4.set_orientation(VERTICAL);
        slider4.set_prop("paintLabels", true);
        slider4.set_prop("majorTickSpacing", 25);
        slider4.set_prop("minorTickSpacing", 5);
        this.add_to(slider4, "cell 1 8 7 1");
        slider5.set_orientation(VERTICAL);
        slider5.set_prop("paintLabels", true);
        slider5.set_prop("paintTicks", true);
        slider5.set_prop("majorTickSpacing", 25);
        slider5.set_prop("minorTickSpacing", 5);
        this.add_to(slider5, "cell 1 8 7 1");
        this.add_to(h_spacer2, "cell 1 8 7 1,growx");
        Form {
            this,
        }
    }
}

pub struct FlatBaselineTest {
    form: Form,
}

impl Deref for FlatBaselineTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatBaselineTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatBaselineTest> {
        let t = Rc::new(FlatBaselineTest { form: Form::new(test_panel()) });
        t
    }
}
