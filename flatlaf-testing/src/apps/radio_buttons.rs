//! Radio buttons (port of `FlatRadioButtonsTest`).

use super::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub focus_all_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label5 = Component::label("");
        let label6 = Component::label("");
        let label1 = Component::label("");
        let label3 = Component::label("");
        let label13 = Component::label("");
        let label14 = Component::label("");
        let label7 = Component::label("");
        let radio_button1 = Component::radio_button("");
        let radio_button13 = Component::radio_button("");
        let radio_button7 = Component::radio_button("");
        let radio_button19 = Component::radio_button("");
        let radio_button25 = Component::radio_button("");
        let radio_button31 = Component::radio_button("");
        let label8 = Component::label("");
        let radio_button2 = Component::radio_button("");
        let radio_button14 = Component::radio_button("");
        let radio_button8 = Component::radio_button("");
        let radio_button20 = Component::radio_button("");
        let radio_button26 = Component::radio_button("");
        let radio_button32 = Component::radio_button("");
        let label9 = Component::label("");
        let radio_button3 = Component::radio_button("");
        let radio_button15 = Component::radio_button("");
        let radio_button9 = Component::radio_button("");
        let radio_button21 = Component::radio_button("");
        let radio_button27 = Component::radio_button("");
        let radio_button33 = Component::radio_button("");
        let label2 = Component::label("");
        let label4 = Component::label("");
        let label10 = Component::label("");
        let radio_button4 = Component::radio_button("");
        let radio_button16 = Component::radio_button("");
        let radio_button10 = Component::radio_button("");
        let radio_button22 = Component::radio_button("");
        let radio_button28 = Component::radio_button("");
        let radio_button34 = Component::radio_button("");
        let label11 = Component::label("");
        let radio_button5 = Component::radio_button("");
        let radio_button17 = Component::radio_button("");
        let radio_button11 = Component::radio_button("");
        let radio_button23 = Component::radio_button("");
        let radio_button29 = Component::radio_button("");
        let radio_button35 = Component::radio_button("");
        let label12 = Component::label("");
        let radio_button6 = Component::radio_button("");
        let radio_button18 = Component::radio_button("");
        let radio_button12 = Component::radio_button("");
        let radio_button24 = Component::radio_button("");
        let radio_button30 = Component::radio_button("");
        let radio_button36 = Component::radio_button("");
        let focus_all_check_box = Component::check_box("");
        this.set_background(Some(Color::from_rgb_u32(0xe0e0e0)));
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[fill][80,fill]para[]para[80,fill][]para[70,fill][70,fill]",
            "[][][][][]para[][][][][grow][]",
        )));
        label5.set_text("Default Border");
        this.add_to(label5, "cell 1 0");
        label6.set_text("Empty Border");
        this.add_to(label6, "cell 3 0");
        label1.set_text("horzTextPos TRAILING");
        this.add_to(label1, "cell 1 1 2 1");
        label3.set_text("horzTextPos TRAILING");
        this.add_to(label3, "cell 3 1 2 1");
        label13.set_text("left 20, right 0");
        this.add_to(label13, "cell 5 1");
        label14.set_text("left 0, right 20");
        this.add_to(label14, "cell 6 1");
        label7.set_text("hAlign LEADING");
        this.add_to(label7, "cell 0 2");
        radio_button1.set_text("text");
        radio_button1.set_opaque(true);
        this.add_to(radio_button1, "cell 1 2");
        radio_button13.set_text("text");
        radio_button13.set_opaque(true);
        this.add_to(radio_button13, "cell 2 2");
        radio_button7.set_text("text");
        radio_button7.set_opaque(true);
        radio_button7.set_border(empty_border());
        this.add_to(radio_button7, "cell 3 2");
        radio_button19.set_text("text");
        radio_button19.set_opaque(true);
        radio_button19.set_border(empty_border());
        this.add_to(radio_button19, "cell 4 2");
        radio_button25.set_text("text");
        radio_button25.set_opaque(true);
        radio_button25.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 20, 0, 0)))));
        this.add_to(radio_button25, "cell 5 2");
        radio_button31.set_text("text");
        radio_button31.set_opaque(true);
        radio_button31.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 0, 0, 20)))));
        this.add_to(radio_button31, "cell 6 2");
        label8.set_text("hAlign CENTER");
        this.add_to(label8, "cell 0 3");
        radio_button2.set_text("text");
        radio_button2.set_prop("horizontalAlignment", CENTER);
        radio_button2.set_opaque(true);
        this.add_to(radio_button2, "cell 1 3");
        radio_button14.set_text("text");
        radio_button14.set_prop("horizontalAlignment", CENTER);
        radio_button14.set_opaque(true);
        this.add_to(radio_button14, "cell 2 3");
        radio_button8.set_text("text");
        radio_button8.set_prop("horizontalAlignment", CENTER);
        radio_button8.set_opaque(true);
        radio_button8.set_border(empty_border());
        this.add_to(radio_button8, "cell 3 3");
        radio_button20.set_text("text");
        radio_button20.set_prop("horizontalAlignment", CENTER);
        radio_button20.set_opaque(true);
        radio_button20.set_border(empty_border());
        this.add_to(radio_button20, "cell 4 3");
        radio_button26.set_text("text");
        radio_button26.set_prop("horizontalAlignment", CENTER);
        radio_button26.set_opaque(true);
        radio_button26.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 20, 0, 0)))));
        this.add_to(radio_button26, "cell 5 3");
        radio_button32.set_text("text");
        radio_button32.set_prop("horizontalAlignment", CENTER);
        radio_button32.set_opaque(true);
        radio_button32.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 0, 0, 20)))));
        this.add_to(radio_button32, "cell 6 3");
        label9.set_text("hAlign TRAILING");
        this.add_to(label9, "cell 0 4");
        radio_button3.set_text("text");
        radio_button3.set_prop("horizontalAlignment", TRAILING);
        radio_button3.set_opaque(true);
        this.add_to(radio_button3, "cell 1 4");
        radio_button15.set_text("text");
        radio_button15.set_prop("horizontalAlignment", TRAILING);
        radio_button15.set_opaque(true);
        this.add_to(radio_button15, "cell 2 4");
        radio_button9.set_text("text");
        radio_button9.set_prop("horizontalAlignment", TRAILING);
        radio_button9.set_opaque(true);
        radio_button9.set_border(empty_border());
        this.add_to(radio_button9, "cell 3 4");
        radio_button21.set_text("text");
        radio_button21.set_prop("horizontalAlignment", TRAILING);
        radio_button21.set_opaque(true);
        radio_button21.set_border(empty_border());
        this.add_to(radio_button21, "cell 4 4");
        radio_button27.set_text("text");
        radio_button27.set_prop("horizontalAlignment", TRAILING);
        radio_button27.set_opaque(true);
        radio_button27.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 20, 0, 0)))));
        this.add_to(radio_button27, "cell 5 4");
        radio_button33.set_text("text");
        radio_button33.set_prop("horizontalAlignment", TRAILING);
        radio_button33.set_opaque(true);
        radio_button33.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 0, 0, 20)))));
        this.add_to(radio_button33, "cell 6 4");
        label2.set_text("horzTextPos LEADING");
        this.add_to(label2, "cell 1 5 2 1");
        label4.set_text("horzTextPos LEADING");
        this.add_to(label4, "cell 3 5 2 1");
        label10.set_text("hAlign LEADING");
        this.add_to(label10, "cell 0 6");
        radio_button4.set_text("text");
        radio_button4.set_opaque(true);
        radio_button4.set_prop("horizontalTextPosition", LEADING);
        this.add_to(radio_button4, "cell 1 6");
        radio_button16.set_text("text");
        radio_button16.set_opaque(true);
        radio_button16.set_prop("horizontalTextPosition", LEADING);
        this.add_to(radio_button16, "cell 2 6");
        radio_button10.set_text("text");
        radio_button10.set_opaque(true);
        radio_button10.set_prop("horizontalTextPosition", LEADING);
        radio_button10.set_border(empty_border());
        this.add_to(radio_button10, "cell 3 6");
        radio_button22.set_text("text");
        radio_button22.set_opaque(true);
        radio_button22.set_prop("horizontalTextPosition", LEADING);
        radio_button22.set_border(empty_border());
        this.add_to(radio_button22, "cell 4 6");
        radio_button28.set_text("text");
        radio_button28.set_opaque(true);
        radio_button28.set_prop("horizontalTextPosition", LEADING);
        radio_button28.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 20, 0, 0)))));
        this.add_to(radio_button28, "cell 5 6");
        radio_button34.set_text("text");
        radio_button34.set_opaque(true);
        radio_button34.set_prop("horizontalTextPosition", LEADING);
        radio_button34.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 0, 0, 20)))));
        this.add_to(radio_button34, "cell 6 6");
        label11.set_text("hAlign CENTER");
        this.add_to(label11, "cell 0 7");
        radio_button5.set_text("text");
        radio_button5.set_prop("horizontalAlignment", CENTER);
        radio_button5.set_opaque(true);
        radio_button5.set_prop("horizontalTextPosition", LEADING);
        this.add_to(radio_button5, "cell 1 7");
        radio_button17.set_text("text");
        radio_button17.set_prop("horizontalAlignment", CENTER);
        radio_button17.set_opaque(true);
        radio_button17.set_prop("horizontalTextPosition", LEADING);
        this.add_to(radio_button17, "cell 2 7");
        radio_button11.set_text("text");
        radio_button11.set_prop("horizontalAlignment", CENTER);
        radio_button11.set_opaque(true);
        radio_button11.set_prop("horizontalTextPosition", LEADING);
        radio_button11.set_border(empty_border());
        this.add_to(radio_button11, "cell 3 7");
        radio_button23.set_text("text");
        radio_button23.set_prop("horizontalAlignment", CENTER);
        radio_button23.set_opaque(true);
        radio_button23.set_prop("horizontalTextPosition", LEADING);
        radio_button23.set_border(empty_border());
        this.add_to(radio_button23, "cell 4 7");
        radio_button29.set_text("text");
        radio_button29.set_prop("horizontalAlignment", CENTER);
        radio_button29.set_opaque(true);
        radio_button29.set_prop("horizontalTextPosition", LEADING);
        radio_button29.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 20, 0, 0)))));
        this.add_to(radio_button29, "cell 5 7");
        radio_button35.set_text("text");
        radio_button35.set_prop("horizontalAlignment", CENTER);
        radio_button35.set_opaque(true);
        radio_button35.set_prop("horizontalTextPosition", LEADING);
        radio_button35.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 0, 0, 20)))));
        this.add_to(radio_button35, "cell 6 7");
        label12.set_text("hAlign TRAILING");
        this.add_to(label12, "cell 0 8");
        radio_button6.set_text("text");
        radio_button6.set_prop("horizontalAlignment", TRAILING);
        radio_button6.set_opaque(true);
        radio_button6.set_prop("horizontalTextPosition", LEADING);
        this.add_to(radio_button6, "cell 1 8");
        radio_button18.set_text("text");
        radio_button18.set_prop("horizontalAlignment", TRAILING);
        radio_button18.set_opaque(true);
        radio_button18.set_prop("horizontalTextPosition", LEADING);
        this.add_to(radio_button18, "cell 2 8");
        radio_button12.set_text("text");
        radio_button12.set_prop("horizontalAlignment", TRAILING);
        radio_button12.set_opaque(true);
        radio_button12.set_prop("horizontalTextPosition", LEADING);
        radio_button12.set_border(empty_border());
        this.add_to(radio_button12, "cell 3 8");
        radio_button24.set_text("text");
        radio_button24.set_prop("horizontalAlignment", TRAILING);
        radio_button24.set_opaque(true);
        radio_button24.set_prop("horizontalTextPosition", LEADING);
        radio_button24.set_border(empty_border());
        this.add_to(radio_button24, "cell 4 8");
        radio_button30.set_text("text");
        radio_button30.set_prop("horizontalAlignment", TRAILING);
        radio_button30.set_opaque(true);
        radio_button30.set_prop("horizontalTextPosition", LEADING);
        radio_button30.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 20, 0, 0)))));
        this.add_to(radio_button30, "cell 5 8");
        radio_button36.set_text("text");
        radio_button36.set_prop("horizontalAlignment", TRAILING);
        radio_button36.set_opaque(true);
        radio_button36.set_prop("horizontalTextPosition", LEADING);
        radio_button36.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 0, 0, 20)))));
        this.add_to(radio_button36, "cell 6 8");
        focus_all_check_box.set_text("focus all");
        focus_all_check_box.set_selected(true);
        this.add_to(focus_all_check_box, "cell 0 10,alignx left,growx 0");
        Form {
            this,
            focus_all_check_box,
        }
    }
}

pub struct FlatRadioButtonsTest {
    form: Form,
}

impl Deref for FlatRadioButtonsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatRadioButtonsTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [focus_all_check_box] => focus_all);
    }
}

impl FlatRadioButtonsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatRadioButtonsTest> {
        let t = Rc::new(FlatRadioButtonsTest { form: Form::new(test_panel()) });
        t.connect();
        t.focus_all();
        t
    }
    fn focus_all(&self) {
        let focus_all = self.focus_all_check_box.is_selected();
        for c in self.this.children() {
            if c.kind() == Kind::RadioButton {
                c.put_client_property(COMPONENT_FOCUS_OWNER, if focus_all { always_focused() } else { Value::Null });
            }
        }
        self.this.repaint();
    }
}
