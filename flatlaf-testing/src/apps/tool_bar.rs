//! Focusable buttons and arrow key navigation in tool bars (port of `FlatToolBarTest`).

use super::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub tool_bar1: Component,
    pub tool_bar2: Component,
    pub tool_bar3: Component,
    pub tool_bar4: Component,
    pub tool_bar5: Component,
    pub tool_bar6: Component,
    pub tool_bar7: Component,
    pub tool_bar8: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label9 = Component::label("");
        let label7 = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let label1 = Component::label("");
        let tool_bar1 = Component::tool_bar(HORIZONTAL);
        let button1 = Component::button("");
        let button2 = Component::button("");
        let label11 = Component::label("");
        let button3 = Component::button("");
        let button4 = Component::button("");
        let label3 = Component::label("");
        let tool_bar2 = Component::tool_bar(HORIZONTAL);
        let button5 = Component::button("");
        let button6 = Component::button("");
        let button7 = Component::button("");
        let button8 = Component::button("");
        let label2 = Component::label("");
        let tool_bar3 = Component::tool_bar(HORIZONTAL);
        let button9 = Component::button("");
        let button10 = Component::button("");
        let label10 = Component::label("");
        let button11 = Component::button("");
        let button12 = Component::button("");
        let label4 = Component::label("");
        let tool_bar4 = Component::tool_bar(HORIZONTAL);
        let button13 = Component::button("");
        let button14 = Component::button("");
        let button15 = Component::button("");
        let button16 = Component::button("");
        let label8 = Component::label("");
        let text_field2 = Component::text_field("", 0);
        let label5 = Component::label("");
        let tool_bar5 = Component::tool_bar(HORIZONTAL);
        let button17 = Component::button("");
        let button18 = Component::button("");
        let button19 = Component::button("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let button20 = Component::button("");
        let button33 = Component::button("");
        let button34 = Component::button("");
        let combo_box8 = Component::combo_box([] as [&str; 0]);
        let button41 = Component::button("");
        let button42 = Component::button("");
        let button43 = Component::button("");
        let tool_bar6 = Component::tool_bar(HORIZONTAL);
        let button21 = Component::button("");
        let button22 = Component::button("");
        let button23 = Component::button("");
        let combo_box2 = Component::combo_box([] as [&str; 0]);
        let combo_box3 = Component::combo_box([] as [&str; 0]);
        let combo_box7 = Component::combo_box([] as [&str; 0]);
        let button24 = Component::button("");
        let combo_box10 = Component::combo_box([] as [&str; 0]);
        let text_field3 = Component::text_field("", 0);
        let button37 = Component::button("");
        let button38 = Component::button("");
        let button44 = Component::button("");
        let button45 = Component::button("");
        let button46 = Component::button("");
        let label6 = Component::label("");
        let tool_bar7 = Component::tool_bar(HORIZONTAL);
        let button25 = Component::button("");
        let button26 = Component::button("");
        let button27 = Component::button("");
        let combo_box4 = Component::combo_box([] as [&str; 0]);
        let button28 = Component::button("");
        let button35 = Component::button("");
        let button36 = Component::button("");
        let combo_box9 = Component::combo_box([] as [&str; 0]);
        let button47 = Component::button("");
        let button48 = Component::button("");
        let button49 = Component::button("");
        let tool_bar8 = Component::tool_bar(HORIZONTAL);
        let button29 = Component::button("");
        let button30 = Component::button("");
        let button31 = Component::button("");
        let combo_box5 = Component::combo_box([] as [&str; 0]);
        let combo_box6 = Component::combo_box([] as [&str; 0]);
        let combo_box13 = Component::combo_box([] as [&str; 0]);
        let button32 = Component::button("");
        let button39 = Component::button("");
        let button40 = Component::button("");
        let combo_box12 = Component::combo_box([] as [&str; 0]);
        let text_field4 = Component::text_field("", 0);
        let button50 = Component::button("");
        let button51 = Component::button("");
        let button52 = Component::button("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[fill][fill]para[fill][fill]",
            "[]para[][][][][][][][]",
        )));
        label9.set_text("Use to test focus traversal. Tab key skips buttons within one toolbar. Arrow keys focus next/previous button.");
        this.add_to(label9, "cell 0 0 4 1");
        label7.set_text("Text field:");
        this.add_to(label7, "cell 0 1");
        this.add_to(text_field1, "cell 1 1");
        label1.set_text("Only buttons / not focusable:");
        this.add_to(label1, "cell 0 2");
        button1.set_text("A");
        tool_bar1.add(button1);
        button2.set_text("B");
        tool_bar1.add(button2);
        label11.set_text("label");
        tool_bar1.add(label11);
        button3.set_text("C");
        tool_bar1.add(button3);
        button4.set_text("D");
        tool_bar1.add(button4);
        this.add_to(tool_bar1, "cell 1 2");
        label3.set_text("2nd:");
        this.add_to(label3, "cell 2 2");
        button5.set_text("A");
        tool_bar2.add(button5);
        button6.set_text("B");
        tool_bar2.add(button6);
        tool_bar2.add_separator();
        button7.set_text("C");
        tool_bar2.add(button7);
        button8.set_text("D");
        tool_bar2.add(button8);
        this.add_to(tool_bar2, "cell 3 2,alignx left,growx 0");
        label2.set_text("Only buttons / focusable:");
        this.add_to(label2, "cell 0 3");
        button9.set_text("A");
        tool_bar3.add(button9);
        button10.set_text("B");
        tool_bar3.add(button10);
        label10.set_text("label");
        tool_bar3.add(label10);
        button11.set_text("C");
        tool_bar3.add(button11);
        button12.set_text("D");
        tool_bar3.add(button12);
        this.add_to(tool_bar3, "cell 1 3");
        label4.set_text("2nd:");
        this.add_to(label4, "cell 2 3");
        button13.set_text("A");
        tool_bar4.add(button13);
        button14.set_text("B");
        tool_bar4.add(button14);
        tool_bar4.add_separator();
        button15.set_text("C");
        tool_bar4.add(button15);
        button16.set_text("D");
        tool_bar4.add(button16);
        this.add_to(tool_bar4, "cell 3 3,alignx left,growx 0");
        label8.set_text("Text field:");
        this.add_to(label8, "cell 0 4");
        this.add_to(text_field2, "cell 1 4");
        label5.set_text("Combo boxes / not focusable:");
        this.add_to(label5, "cell 0 5");
        button17.set_text("A");
        tool_bar5.add(button17);
        button18.set_text("B");
        tool_bar5.add(button18);
        button19.set_text("C");
        tool_bar5.add(button19);
        combo_box1.set_combo_items(strings(&["read-only"]));
        tool_bar5.add(combo_box1);
        button20.set_text("D");
        tool_bar5.add(button20);
        button33.set_text("E");
        tool_bar5.add(button33);
        button34.set_text("F");
        tool_bar5.add(button34);
        combo_box8.set_editable(true);
        combo_box8.set_combo_items(strings(&["editable"]));
        tool_bar5.add(combo_box8);
        button41.set_text("G");
        tool_bar5.add(button41);
        button42.set_text("H");
        tool_bar5.add(button42);
        button43.set_text("I");
        tool_bar5.add(button43);
        this.add_to(tool_bar5, "cell 1 5 3 1,alignx left,growx 0");
        button21.set_text("A");
        tool_bar6.add(button21);
        button22.set_text("B");
        tool_bar6.add(button22);
        button23.set_text("C");
        tool_bar6.add(button23);
        combo_box2.set_combo_items(strings(&["read-only"]));
        tool_bar6.add(combo_box2);
        combo_box3.set_combo_items(strings(&["read-only"]));
        tool_bar6.add(combo_box3);
        combo_box7.set_combo_items(strings(&["read-only"]));
        tool_bar6.add(combo_box7);
        button24.set_text("D");
        tool_bar6.add(button24);
        combo_box10.set_editable(true);
        combo_box10.set_combo_items(strings(&["editable"]));
        tool_bar6.add(combo_box10);
        text_field3.set_text("text field");
        tool_bar6.add(text_field3);
        button37.set_text("E");
        tool_bar6.add(button37);
        button38.set_text("F");
        tool_bar6.add(button38);
        button44.set_text("G");
        tool_bar6.add(button44);
        button45.set_text("H");
        tool_bar6.add(button45);
        button46.set_text("I");
        tool_bar6.add(button46);
        this.add_to(tool_bar6, "cell 1 6 3 1,alignx left,growx 0");
        label6.set_text("Combo boxes / focusable:");
        this.add_to(label6, "cell 0 7");
        button25.set_text("A");
        tool_bar7.add(button25);
        button26.set_text("B");
        tool_bar7.add(button26);
        button27.set_text("C");
        tool_bar7.add(button27);
        combo_box4.set_combo_items(strings(&["read-only"]));
        tool_bar7.add(combo_box4);
        button28.set_text("D");
        tool_bar7.add(button28);
        button35.set_text("E");
        tool_bar7.add(button35);
        button36.set_text("F");
        tool_bar7.add(button36);
        combo_box9.set_editable(true);
        combo_box9.set_combo_items(strings(&["editable"]));
        tool_bar7.add(combo_box9);
        button47.set_text("G");
        tool_bar7.add(button47);
        button48.set_text("H");
        tool_bar7.add(button48);
        button49.set_text("I");
        tool_bar7.add(button49);
        this.add_to(tool_bar7, "cell 1 7 3 1,alignx left,growx 0");
        button29.set_text("A");
        tool_bar8.add(button29);
        button30.set_text("B");
        tool_bar8.add(button30);
        button31.set_text("C");
        tool_bar8.add(button31);
        combo_box5.set_combo_items(strings(&["read-only"]));
        tool_bar8.add(combo_box5);
        combo_box6.set_combo_items(strings(&["read-only"]));
        tool_bar8.add(combo_box6);
        combo_box13.set_combo_items(strings(&["read-only"]));
        tool_bar8.add(combo_box13);
        button32.set_text("D");
        tool_bar8.add(button32);
        button39.set_text("E");
        tool_bar8.add(button39);
        button40.set_text("F");
        tool_bar8.add(button40);
        combo_box12.set_editable(true);
        combo_box12.set_combo_items(strings(&["editable"]));
        tool_bar8.add(combo_box12);
        text_field4.set_text("text field");
        tool_bar8.add(text_field4);
        button50.set_text("G");
        tool_bar8.add(button50);
        button51.set_text("H");
        tool_bar8.add(button51);
        button52.set_text("I");
        tool_bar8.add(button52);
        this.add_to(tool_bar8, "cell 1 8 3 1,alignx left,growx 0");
        Form {
            this,
            tool_bar1,
            tool_bar2,
            tool_bar3,
            tool_bar4,
            tool_bar5,
            tool_bar6,
            tool_bar7,
            tool_bar8,
        }
    }
}

pub struct FlatToolBarTest {
    form: Form,
}

impl Deref for FlatToolBarTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatToolBarTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatToolBarTest> {
        let t = Rc::new(FlatToolBarTest { form: Form::new(test_panel()) });
        let not_focusable = "background: darken($Panel.background,3%); focusableButtons: false";
        let focusable = "background: darken($Panel.background,3%); focusableButtons: true; arrowKeysOnlyNavigation:true";
        for c in [t.tool_bar1, t.tool_bar2, t.tool_bar5, t.tool_bar6] {
            c.put_client_property(STYLE, not_focusable);
        }
        for c in [t.tool_bar3, t.tool_bar4, t.tool_bar7, t.tool_bar8] {
            c.put_client_property(STYLE, focusable);
        }
        t
    }
}
