//! Policies for selecting all text if text fields gain focus (port of `FlatTextSelectAllOnFocusTest`).

use super::prelude::*;
use flatlaf::swing::text::Formatter;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub panel: Component,
    pub label1: Component,
    pub label2: Component,
    pub label3: Component,
    pub label4: Component,
    pub label5: Component,
    pub label6: Component,
    pub label7: Component,
    pub text_field_label: Component,
    pub text_field1: Component,
    pub text_field2: Component,
    pub text_field3: Component,
    pub text_field4: Component,
    pub text_field5: Component,
    pub text_field6: Component,
    pub text_field7: Component,
    pub formatted_text_field_label: Component,
    pub formatted_text_field1: Component,
    pub formatted_text_field2: Component,
    pub formatted_text_field3: Component,
    pub formatted_text_field4: Component,
    pub formatted_text_field5: Component,
    pub formatted_text_field6: Component,
    pub combo_box_label: Component,
    pub combo_box1: Component,
    pub combo_box2: Component,
    pub combo_box3: Component,
    pub combo_box4: Component,
    pub combo_box5: Component,
    pub combo_box6: Component,
    pub combo_box7: Component,
    pub spinner_label: Component,
    pub spinner1: Component,
    pub spinner2: Component,
    pub spinner3: Component,
    pub spinner4: Component,
    pub spinner5: Component,
    pub spinner6: Component,
    pub scroll_pane1: Component,
    pub text_area1: Component,
    pub scroll_pane2: Component,
    pub text_pane1: Component,
    pub scroll_pane3: Component,
    pub editor_pane1: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel = test_panel();
        let label1 = Component::label("");
        let label2 = Component::label("");
        let label3 = Component::label("");
        let label4 = Component::label("");
        let label5 = Component::label("");
        let label6 = Component::label("");
        let label7 = Component::label("");
        let text_field_label = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let text_field2 = Component::text_field("", 0);
        let text_field3 = Component::text_field("", 0);
        let text_field4 = Component::text_field("", 0);
        let text_field5 = Component::text_field("", 0);
        let text_field6 = Component::text_field("", 0);
        let text_field7 = Component::text_field("", 0);
        let formatted_text_field_label = Component::label("");
        let formatted_text_field1 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field2 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field3 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field4 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field5 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field6 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let combo_box_label = Component::label("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let combo_box2 = Component::combo_box([] as [&str; 0]);
        let combo_box3 = Component::combo_box([] as [&str; 0]);
        let combo_box4 = Component::combo_box([] as [&str; 0]);
        let combo_box5 = Component::combo_box([] as [&str; 0]);
        let combo_box6 = Component::combo_box([] as [&str; 0]);
        let combo_box7 = Component::combo_box([] as [&str; 0]);
        let spinner_label = Component::label("");
        let spinner1 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner2 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner3 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner4 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner5 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner6 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let text_area1 = Component::text_area("", 0, 0);
        let scroll_pane2 = Component::new(Kind::ScrollPane);
        let text_pane1 = Component::new(Kind::TextPane);
        let scroll_pane3 = Component::new(Kind::ScrollPane);
        let editor_pane1 = Component::new(Kind::EditorPane);
        panel.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][100,sizegroup 1,fill][sizegroup 1,fill][sizegroup 1,fill][sizegroup 1,fill][sizegroup 1,fill][fill][fill]",
            "[][][][][][fill][30]",
        )));
        label1.set_text("default");
        panel.add_to(label1, "cell 1 0");
        label2.set_text("never");
        panel.add_to(label2, "cell 2 0");
        label3.set_text("once");
        panel.add_to(label3, "cell 3 0");
        label4.set_text("always");
        panel.add_to(label4, "cell 4 0");
        label5.set_text("once on click");
        panel.add_to(label5, "cell 5 0");
        label6.set_text("always on click");
        panel.add_to(label6, "cell 6 0");
        label7.set_text("custom selection");
        panel.add_to(label7, "cell 7 0");
        text_field_label.set_text("JTextField:");
        text_field_label.set_mnemonic('T');
        text_field_label.set_label_for(Some(text_field1));
        panel.add_to(text_field_label, "cell 0 1");
        text_field1.set_text("1234567890");
        panel.add_to(text_field1, "cell 1 1");
        text_field2.set_text("1234567890");
        panel.add_to(text_field2, "cell 2 1");
        text_field3.set_text("1234567890");
        panel.add_to(text_field3, "cell 3 1");
        text_field4.set_text("1234567890");
        panel.add_to(text_field4, "cell 4 1");
        text_field5.set_text("1234567890");
        panel.add_to(text_field5, "cell 5 1");
        text_field6.set_text("1234567890");
        panel.add_to(text_field6, "cell 6 1");
        text_field7.set_text("1234567890");
        panel.add_to(text_field7, "cell 7 1");
        formatted_text_field_label.set_text("JFormattedTextField:");
        formatted_text_field_label.set_mnemonic('F');
        formatted_text_field_label.set_label_for(Some(formatted_text_field1));
        panel.add_to(formatted_text_field_label, "cell 0 2");
        panel.add_to(formatted_text_field1, "cell 1 2");
        panel.add_to(formatted_text_field2, "cell 2 2");
        panel.add_to(formatted_text_field3, "cell 3 2");
        panel.add_to(formatted_text_field4, "cell 4 2");
        panel.add_to(formatted_text_field5, "cell 5 2");
        panel.add_to(formatted_text_field6, "cell 6 2");
        combo_box_label.set_text("JComboBox:");
        combo_box_label.set_mnemonic('C');
        combo_box_label.set_label_for(Some(combo_box1));
        panel.add_to(combo_box_label, "cell 0 3");
        combo_box1.set_editable(true);
        combo_box1.set_combo_items(strings(&["1234567890"]));
        panel.add_to(combo_box1, "cell 1 3");
        combo_box2.set_editable(true);
        combo_box2.set_combo_items(strings(&["1234567890"]));
        panel.add_to(combo_box2, "cell 2 3");
        combo_box3.set_editable(true);
        combo_box3.set_combo_items(strings(&["1234567890"]));
        panel.add_to(combo_box3, "cell 3 3");
        combo_box4.set_editable(true);
        combo_box4.set_combo_items(strings(&["1234567890"]));
        panel.add_to(combo_box4, "cell 4 3");
        combo_box5.set_editable(true);
        combo_box5.set_combo_items(strings(&["1234567890"]));
        panel.add_to(combo_box5, "cell 5 3");
        combo_box6.set_editable(true);
        combo_box6.set_combo_items(strings(&["1234567890"]));
        panel.add_to(combo_box6, "cell 6 3");
        combo_box7.set_editable(true);
        combo_box7.set_combo_items(strings(&["1234567890"]));
        panel.add_to(combo_box7, "cell 7 3");
        spinner_label.set_text("JSpinner:");
        spinner_label.set_mnemonic('S');
        spinner_label.set_label_for(Some(spinner1));
        panel.add_to(spinner_label, "cell 0 4");
        spinner1.set_spinner_model(Rc::new(SpinnerNumberModel::int(1234, None, None, 100)));
        panel.add_to(spinner1, "cell 1 4");
        spinner2.set_spinner_model(Rc::new(SpinnerNumberModel::int(1234, None, None, 100)));
        panel.add_to(spinner2, "cell 2 4");
        spinner3.set_spinner_model(Rc::new(SpinnerNumberModel::int(1234, None, None, 100)));
        panel.add_to(spinner3, "cell 3 4");
        spinner4.set_spinner_model(Rc::new(SpinnerNumberModel::int(1234, None, None, 100)));
        panel.add_to(spinner4, "cell 4 4");
        spinner5.set_spinner_model(Rc::new(SpinnerNumberModel::int(1234, None, None, 100)));
        panel.add_to(spinner5, "cell 5 4");
        spinner6.set_spinner_model(Rc::new(SpinnerNumberModel::int(1234, None, None, 100)));
        panel.add_to(spinner6, "cell 6 4");
        text_area1.set_prop("rows", 3);
        text_area1.set_text("1234567890\nabc");
        scroll_pane1.set_viewport_view(Some(text_area1));
        panel.add_to(scroll_pane1, "cell 1 5");
        text_pane1.set_text("1234567890\nabc");
        scroll_pane2.set_viewport_view(Some(text_pane1));
        panel.add_to(scroll_pane2, "cell 2 5");
        editor_pane1.set_text("1234567890\nabc");
        scroll_pane3.set_viewport_view(Some(editor_pane1));
        panel.add_to(scroll_pane3, "cell 3 5 2 1");
        Form {
            this,
            panel,
            label1,
            label2,
            label3,
            label4,
            label5,
            label6,
            label7,
            text_field_label,
            text_field1,
            text_field2,
            text_field3,
            text_field4,
            text_field5,
            text_field6,
            text_field7,
            formatted_text_field_label,
            formatted_text_field1,
            formatted_text_field2,
            formatted_text_field3,
            formatted_text_field4,
            formatted_text_field5,
            formatted_text_field6,
            combo_box_label,
            combo_box1,
            combo_box2,
            combo_box3,
            combo_box4,
            combo_box5,
            combo_box6,
            combo_box7,
            spinner_label,
            spinner1,
            spinner2,
            spinner3,
            spinner4,
            spinner5,
            spinner6,
            scroll_pane1,
            text_area1,
            scroll_pane2,
            text_pane1,
            scroll_pane3,
            editor_pane1,
        }
    }
}

pub struct FlatTextSelectAllOnFocusTest {
    form: Form,
}

impl Deref for FlatTextSelectAllOnFocusTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatTextSelectAllOnFocusTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().panel);
    }
    pub fn new() -> Rc<FlatTextSelectAllOnFocusTest> {
        let t = Rc::new(FlatTextSelectAllOnFocusTest { form: Form::new(test_panel()) });
        let formatter = Rc::new(MaskFormatter("###-####-###"));
        for c in [
            t.formatted_text_field1,
            t.formatted_text_field2,
            t.formatted_text_field3,
            t.formatted_text_field4,
            t.formatted_text_field5,
            t.formatted_text_field6,
        ] {
            c.set_formatter(Some(formatter.clone()));
            c.set_field_value(Value::str("123-4567-890"));
        }
        for [c2, c3, c4, c5, c6] in [
            [t.text_field2, t.text_field3, t.text_field4, t.text_field5, t.text_field6],
            [t.formatted_text_field2, t.formatted_text_field3, t.formatted_text_field4, t.formatted_text_field5, t.formatted_text_field6],
            [t.combo_box2, t.combo_box3, t.combo_box4, t.combo_box5, t.combo_box6],
            [t.spinner2, t.spinner3, t.spinner4, t.spinner5, t.spinner6],
        ] {
            c2.put_client_property(SELECT_ALL_ON_FOCUS_POLICY, SELECT_ALL_ON_FOCUS_POLICY_NEVER);
            c3.put_client_property(SELECT_ALL_ON_FOCUS_POLICY, SELECT_ALL_ON_FOCUS_POLICY_ONCE);
            c4.put_client_property(SELECT_ALL_ON_FOCUS_POLICY, SELECT_ALL_ON_FOCUS_POLICY_ALWAYS);
            c5.put_client_property(SELECT_ALL_ON_FOCUS_POLICY, SELECT_ALL_ON_FOCUS_POLICY_ONCE);
            c5.put_client_property(SELECT_ALL_ON_MOUSE_CLICK, true);
            c6.put_client_property(SELECT_ALL_ON_FOCUS_POLICY, SELECT_ALL_ON_FOCUS_POLICY_ALWAYS);
            c6.put_client_property(SELECT_ALL_ON_MOUSE_CLICK, true);
        }
        t.text_field7.select(5, 7);
        if let Some(e) = t.combo_box7.combo_editor() {
            e.select(5, 7);
        }
        t
    }
}

/// Formatter that uses a mask in which `#` is a placeholder for a digit.
struct MaskFormatter(&'static str);

impl Formatter for MaskFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        let matches = s.chars().count() == self.0.len() && s.chars().zip(self.0.chars()).all(|(c, m)| if m == '#' { c.is_ascii_digit() } else { c == m });
        matches.then(|| Value::str(s))
    }
    fn value_to_string(&self, v: &Value) -> String {
        v.as_str().map_or_else(|| self.0.replace('#', "_"), str::to_string)
    }
}
