//! Text components with leading/trailing icons, components and buttons (port of `FlatTextComponentsTest`).

use super::prelude::*;
use flatlaf::ui::focus::permanent_focus_owner;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub text_field1: Component,
    pub control_panel: Component,
    pub editable_check_box: Component,
    pub left_padding_field: Component,
    pub right_padding_field: Component,
    pub top_padding_field: Component,
    pub bottom_padding_field: Component,
    pub leading_icon_check_box: Component,
    pub trailing_icon_check_box: Component,
    pub leading_component_check_box: Component,
    pub trailing_component_check_box: Component,
    pub leading_component_visible_check_box: Component,
    pub trailing_component_visible_check_box: Component,
    pub show_clear_button_check_box: Component,
    pub show_reveal_button_check_box: Component,
    pub placeholder_panel: Component,
    pub combo_box5: Component,
    pub spinner4: Component,
    pub combo_box6: Component,
    pub spinner5: Component,
    pub text_field: Component,
    pub drag_enabled_check_box: Component,
    pub text_area: Component,
    pub text_pane: Component,
    pub editor_pane: Component,
    pub button1: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let text_field_label = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let text_field3 = Component::text_field("", 0);
        let text_field2 = Component::text_field("", 0);
        let formatted_text_field_label = Component::label("");
        let formatted_text_field1 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let formatted_text_field3 = Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null);
        let control_panel = Component::panel(FlowLayout::centered());
        let editable_check_box = Component::check_box("");
        let button1 = Component::button("");
        let left_padding_label = Component::label("");
        let left_padding_field = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let right_padding_label = Component::label("");
        let right_padding_field = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let top_padding_label = Component::label("");
        let top_padding_field = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let bottom_padding_label = Component::label("");
        let bottom_padding_field = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let leading_icon_check_box = Component::check_box("");
        let trailing_icon_check_box = Component::check_box("");
        let leading_component_check_box = Component::check_box("");
        let trailing_component_check_box = Component::check_box("");
        let leading_component_visible_check_box = Component::check_box("");
        let trailing_component_visible_check_box = Component::check_box("");
        let show_clear_button_check_box = Component::check_box("");
        let show_reveal_button_check_box = Component::check_box("");
        let placeholder_panel = Component::panel(FlowLayout::centered());
        let label7 = Component::label("");
        let flat_text_field1 = *FlatTextField::new("", 0);
        let label8 = Component::label("");
        let flat_text_field2 = *FlatTextField::new("", 0);
        let label9 = Component::label("");
        let flat_text_field3 = *FlatTextField::new("", 0);
        let label10 = Component::label("");
        let flat_text_field4 = *FlatTextField::new("", 0);
        let label11 = Component::label("");
        let flat_text_field5 = *FlatTextField::new("", 0);
        let password_field_label = Component::label("");
        let password_field1 = Component::password_field("", 0);
        let password_field3 = Component::password_field("", 0);
        let text_area_label = Component::label("");
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let text_area1 = Component::text_area("", 0, 0);
        let scroll_pane3 = Component::new(Kind::ScrollPane);
        let text_area3 = Component::text_area("", 0, 0);
        let editor_pane_label = Component::label("");
        let scroll_pane5 = Component::new(Kind::ScrollPane);
        let editor_pane1 = Component::new(Kind::EditorPane);
        let scroll_pane7 = Component::new(Kind::ScrollPane);
        let editor_pane3 = Component::new(Kind::EditorPane);
        let text_pane_label = Component::label("");
        let scroll_pane9 = Component::new(Kind::ScrollPane);
        let text_pane1 = Component::new(Kind::TextPane);
        let scroll_pane11 = Component::new(Kind::ScrollPane);
        let text_pane3 = Component::new(Kind::TextPane);
        let combo_box_label = Component::label("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let combo_box3 = Component::combo_box([] as [&str; 0]);
        let spinner_label = Component::label("");
        let spinner1 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner6 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let label2 = Component::label("");
        let combo_box2 = Component::combo_box([] as [&str; 0]);
        let spinner2 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let label1 = Component::label("");
        let combo_box5 = Component::combo_box([] as [&str; 0]);
        let spinner4 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let label3 = Component::label("");
        let combo_box4 = Component::combo_box([] as [&str; 0]);
        let spinner3 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let label4 = Component::label("");
        let combo_box6 = Component::combo_box([] as [&str; 0]);
        let spinner5 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let label5 = Component::label("");
        let text_field = Component::text_field("", 0);
        let drag_enabled_check_box = Component::check_box("");
        let label6 = Component::label("");
        let scroll_pane2 = Component::new(Kind::ScrollPane);
        let text_area = Component::text_area("", 0, 0);
        let scroll_pane4 = Component::new(Kind::ScrollPane);
        let text_pane = Component::new(Kind::TextPane);
        let scroll_pane6 = Component::new(Kind::ScrollPane);
        let editor_pane = Component::new(Kind::EditorPane);
        let popup_menu1 = Component::new_popup_menu();
        let cut_menu_item = Component::menu_item("");
        let copy_menu_item = Component::menu_item("");
        let paste_menu_item = Component::menu_item("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][][::100][100,fill][fill][fill]",
            "[][][][50,fill][50,fill][50,fill][][]para[40][40][][][::14][::14][][]para[][90,fill]",
        )));
        text_field_label.set_text("JTextField:");
        text_field_label.set_mnemonic('T');
        text_field_label.set_label_for(Some(text_field1));
        this.add_to(text_field_label, "cell 0 0");
        text_field1.set_text("editable");
        text_field1.set_component_popup_menu(Some(popup_menu1));
        text_field1.put_client_property(PLACEHOLDER_TEXT, "place");
        this.add_to(text_field1, "cell 1 0,growx");
        text_field3.set_text("longer text for testing horizontal scrolling");
        text_field3.set_component_popup_menu(Some(popup_menu1));
        text_field3.put_client_property(PLACEHOLDER_TEXT, "place");
        this.add_to(text_field3, "cell 2 0,growx");
        text_field2.set_text("partly selected");
        text_field2.select(1, 4);
        text_field2.set_component_popup_menu(Some(popup_menu1));
        text_field2.put_client_property(PLACEHOLDER_TEXT, "place");
        this.add_to(text_field2, "cell 3 0");
        formatted_text_field_label.set_text("JFormattedTextField:");
        formatted_text_field_label.set_mnemonic('F');
        formatted_text_field_label.set_label_for(Some(formatted_text_field1));
        this.add_to(formatted_text_field_label, "cell 0 1");
        formatted_text_field1.set_text("editable");
        formatted_text_field1.set_component_popup_menu(Some(popup_menu1));
        formatted_text_field1.put_client_property(PLACEHOLDER_TEXT, "place");
        this.add_to(formatted_text_field1, "cell 1 1,growx");
        formatted_text_field3.set_text("longer text for testing horizontal scrolling");
        formatted_text_field3.set_component_popup_menu(Some(popup_menu1));
        formatted_text_field3.put_client_property(PLACEHOLDER_TEXT, "place");
        this.add_to(formatted_text_field3, "cell 2 1,growx");
        control_panel.set_border(titled_border("Control"));
        control_panel.put_client_property("FlatLaf.internal.testing.ignore", true);
        control_panel.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][fill]",
            "[][][][][][][]0[][]0[][]0[][][]",
        )));
        editable_check_box.set_text("editable");
        editable_check_box.set_selected(true);
        editable_check_box.set_focusable(false);
        control_panel.add_to(editable_check_box, "cell 0 0 2 1,alignx left,growx 0");
        button1.set_text("change text");
        button1.set_focusable(false);
        control_panel.add_to(button1, "cell 0 1 2 1,alignx left,growx 0");
        left_padding_label.set_text("Left padding:");
        control_panel.add_to(left_padding_label, "cell 0 2");
        control_panel.add_to(left_padding_field, "cell 1 2");
        right_padding_label.set_text("Right padding:");
        control_panel.add_to(right_padding_label, "cell 0 3");
        control_panel.add_to(right_padding_field, "cell 1 3");
        top_padding_label.set_text("Top padding:");
        control_panel.add_to(top_padding_label, "cell 0 4");
        control_panel.add_to(top_padding_field, "cell 1 4");
        bottom_padding_label.set_text("Bottom padding:");
        control_panel.add_to(bottom_padding_label, "cell 0 5");
        control_panel.add_to(bottom_padding_field, "cell 1 5");
        leading_icon_check_box.set_text("leading icon");
        leading_icon_check_box.set_focusable(false);
        control_panel.add_to(leading_icon_check_box, "cell 0 6 2 1,alignx left,growx 0");
        trailing_icon_check_box.set_text("trailing icon");
        trailing_icon_check_box.set_focusable(false);
        control_panel.add_to(trailing_icon_check_box, "cell 0 7 2 1,alignx left,growx 0");
        leading_component_check_box.set_text("leading component");
        leading_component_check_box.set_focusable(false);
        control_panel.add_to(leading_component_check_box, "cell 0 8 2 1,alignx left,growx 0");
        trailing_component_check_box.set_text("trailing component");
        trailing_component_check_box.set_focusable(false);
        control_panel.add_to(trailing_component_check_box, "cell 0 9 2 1,alignx left,growx 0");
        leading_component_visible_check_box.set_text("leading component visible");
        leading_component_visible_check_box.set_selected(true);
        leading_component_visible_check_box.set_focusable(false);
        control_panel.add_to(leading_component_visible_check_box, "cell 0 10 2 1,alignx left,growx 0");
        trailing_component_visible_check_box.set_text("trailing component visible");
        trailing_component_visible_check_box.set_selected(true);
        trailing_component_visible_check_box.set_focusable(false);
        control_panel.add_to(trailing_component_visible_check_box, "cell 0 11 2 1,alignx left,growx 0");
        show_clear_button_check_box.set_text("clear button");
        show_clear_button_check_box.set_focusable(false);
        control_panel.add_to(show_clear_button_check_box, "cell 0 12 2 1,alignx left,growx 0");
        show_reveal_button_check_box.set_text("password reveal button");
        show_reveal_button_check_box.set_focusable(false);
        control_panel.add_to(show_reveal_button_check_box, "cell 0 13 2 1,alignx left,growx 0");
        this.add_to(control_panel, "cell 4 0 1 10,aligny top,growy 0");
        placeholder_panel.set_border(titled_border("Placeholder"));
        placeholder_panel.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][fill]",
            "[][][][][]",
        )));
        label7.set_text("leading");
        placeholder_panel.add_to(label7, "cell 0 0");
        flat_text_field1.set_prop("horizontalAlignment", LEADING);
        flat_text_field1.put_client_property(PLACEHOLDER_TEXT, "text");
        flat_text_field1.set_prop("columns", 10);
        placeholder_panel.add_to(flat_text_field1, "cell 1 0");
        label8.set_text("left");
        placeholder_panel.add_to(label8, "cell 0 1");
        flat_text_field2.set_prop("horizontalAlignment", LEFT);
        flat_text_field2.put_client_property(PLACEHOLDER_TEXT, "text");
        flat_text_field2.set_prop("columns", 10);
        placeholder_panel.add_to(flat_text_field2, "cell 1 1");
        label9.set_text("center");
        placeholder_panel.add_to(label9, "cell 0 2");
        flat_text_field3.set_prop("horizontalAlignment", CENTER);
        flat_text_field3.put_client_property(PLACEHOLDER_TEXT, "text");
        flat_text_field3.set_prop("columns", 10);
        placeholder_panel.add_to(flat_text_field3, "cell 1 2");
        label10.set_text("right");
        placeholder_panel.add_to(label10, "cell 0 3");
        flat_text_field4.set_prop("horizontalAlignment", RIGHT);
        flat_text_field4.put_client_property(PLACEHOLDER_TEXT, "text");
        flat_text_field4.set_prop("columns", 10);
        placeholder_panel.add_to(flat_text_field4, "cell 1 3");
        label11.set_text("trailing");
        placeholder_panel.add_to(label11, "cell 0 4");
        flat_text_field5.set_prop("horizontalAlignment", TRAILING);
        flat_text_field5.put_client_property(PLACEHOLDER_TEXT, "text");
        flat_text_field5.set_prop("columns", 10);
        placeholder_panel.add_to(flat_text_field5, "cell 1 4");
        this.add_to(placeholder_panel, "cell 5 0 1 10,aligny top,growy 0");
        password_field_label.set_text("JPasswordField:");
        password_field_label.set_mnemonic('P');
        password_field_label.set_label_for(Some(password_field1));
        this.add_to(password_field_label, "cell 0 2");
        password_field1.set_text("editable");
        password_field1.set_component_popup_menu(Some(popup_menu1));
        password_field1.put_client_property(PLACEHOLDER_TEXT, "place");
        this.add_to(password_field1, "cell 1 2,growx");
        password_field3.set_text("longer text for testing horizontal scrolling");
        password_field3.set_component_popup_menu(Some(popup_menu1));
        password_field3.put_client_property(PLACEHOLDER_TEXT, "place");
        this.add_to(password_field3, "cell 2 2,growx");
        text_area_label.set_text("JTextArea:");
        text_area_label.set_mnemonic('A');
        text_area_label.set_label_for(Some(text_area1));
        this.add_to(text_area_label, "cell 0 3");
        text_area1.set_text("editable");
        text_area1.set_component_popup_menu(Some(popup_menu1));
        scroll_pane1.set_viewport_view(Some(text_area1));
        this.add_to(scroll_pane1, "cell 1 3,growx");
        text_area3.set_text("longer text for testing horizontal scrolling");
        text_area3.set_component_popup_menu(Some(popup_menu1));
        scroll_pane3.set_viewport_view(Some(text_area3));
        this.add_to(scroll_pane3, "cell 2 3,growx");
        editor_pane_label.set_text("JEditorPane");
        editor_pane_label.set_mnemonic('J');
        editor_pane_label.set_label_for(Some(editor_pane1));
        this.add_to(editor_pane_label, "cell 0 4");
        editor_pane1.set_text("editable");
        editor_pane1.set_component_popup_menu(Some(popup_menu1));
        scroll_pane5.set_viewport_view(Some(editor_pane1));
        this.add_to(scroll_pane5, "cell 1 4,growx");
        editor_pane3.set_text("longer text for testing horizontal scrolling");
        editor_pane3.set_component_popup_menu(Some(popup_menu1));
        scroll_pane7.set_viewport_view(Some(editor_pane3));
        this.add_to(scroll_pane7, "cell 2 4,growx");
        text_pane_label.set_text("JTextPane:");
        text_pane_label.set_mnemonic('N');
        text_pane_label.set_label_for(Some(text_pane1));
        this.add_to(text_pane_label, "cell 0 5");
        text_pane1.set_text("editable");
        text_pane1.set_component_popup_menu(Some(popup_menu1));
        scroll_pane9.set_viewport_view(Some(text_pane1));
        this.add_to(scroll_pane9, "cell 1 5,growx");
        text_pane3.set_text("longer text for testing horizontal scrolling");
        text_pane3.set_component_popup_menu(Some(popup_menu1));
        scroll_pane11.set_viewport_view(Some(text_pane3));
        this.add_to(scroll_pane11, "cell 2 5,growx");
        combo_box_label.set_text("JComboBox:");
        combo_box_label.set_mnemonic('C');
        combo_box_label.set_label_for(Some(combo_box1));
        this.add_to(combo_box_label, "cell 0 6");
        combo_box1.set_editable(true);
        combo_box1.set_combo_items(strings(&["editable", "a", "bb", "ccc"]));
        combo_box1.set_component_popup_menu(Some(popup_menu1));
        this.add_to(combo_box1, "cell 1 6,growx");
        combo_box3.set_combo_items(strings(&["longer text for testing horizontal scrolling", "a", "bb", "ccc"]));
        combo_box3.set_editable(true);
        combo_box3.set_prototype_display_value(Some(Value::str("12345")));
        combo_box3.set_component_popup_menu(Some(popup_menu1));
        this.add_to(combo_box3, "cell 2 6,growx,wmin 50");
        spinner_label.set_text("JSpinner:");
        spinner_label.set_mnemonic('S');
        spinner_label.set_label_for(Some(spinner1));
        this.add_to(spinner_label, "cell 0 7");
        spinner1.set_component_popup_menu(Some(popup_menu1));
        this.add_to(spinner1, "cell 1 7,growx");
        spinner6.set_border(empty_border());
        this.add_to(spinner6, "cell 2 7,growx");
        label2.set_text("<html>Large row height:<br>(default pref height)</html>");
        this.add_to(label2, "cell 0 8,aligny top,growy 0");
        combo_box2.set_editable(true);
        this.add_to(combo_box2, "cell 1 8,grow");
        this.add_to(spinner2, "cell 1 9,grow");
        label1.set_text("Large pref height:");
        this.add_to(label1, "cell 0 10,aligny top,growy 0");
        combo_box5.set_preferred_size(Some(Dimension::new(60, 40)));
        combo_box5.set_editable(true);
        this.add_to(combo_box5, "cell 1 10,growx");
        spinner4.set_preferred_size(Some(Dimension::new(60, 40)));
        this.add_to(spinner4, "cell 1 11,growx");
        label3.set_text("<html>Small row height:<br>(default pref height)</html>");
        this.add_to(label3, "cell 0 12 1 2,aligny top,growy 0");
        combo_box4.set_editable(true);
        this.add_to(combo_box4, "cell 1 12,growx");
        this.add_to(spinner3, "cell 1 13,growx");
        label4.set_text("Small pref height:");
        this.add_to(label4, "cell 0 14 1 2,aligny top,growy 0");
        combo_box6.set_editable(true);
        combo_box6.set_preferred_size(Some(Dimension::new(60, 14)));
        combo_box6.set_minimum_size(Some(Dimension::new(60, 14)));
        this.add_to(combo_box6, "cell 1 14,growx");
        spinner5.set_minimum_size(Some(Dimension::new(60, 14)));
        spinner5.set_preferred_size(Some(Dimension::new(60, 14)));
        this.add_to(spinner5, "cell 1 15,growx,hmax 14");
        label5.set_text("Double-click-and-drag:");
        this.add_to(label5, "cell 0 16");
        text_field.set_text("123 456 789 abc def");
        this.add_to(text_field, "cell 1 16 2 1,growx");
        drag_enabled_check_box.set_text("Drag enabled");
        this.add_to(drag_enabled_check_box, "cell 3 16 2 1,alignx left,growx 0");
        label6.set_text("<html>JTextArea<br>JTextPane<br>JEditorPane</html>");
        this.add_to(label6, "cell 0 17,align right top,grow 0 0");
        text_area.set_text("1 123 456 789 abc def\n2 123 456 789 abc def\n3 123 456 789 abc def\n4 123 456 789 abc def\n5 123 456 789 abc def\n6 123 456 789 abc def\n7 123 456 789 abc def\n8 123 456 789 abc def");
        scroll_pane2.set_viewport_view(Some(text_area));
        this.add_to(scroll_pane2, "cell 1 17 4 1,growx");
        text_pane.set_text("1 123 456 789 abc def\n2 123 456 789 abc def\n3 123 456 789 abc def\n4 123 456 789 abc def\n5 123 456 789 abc def\n6 123 456 789 abc def\n7 123 456 789 abc def\n8 123 456 789 abc def");
        scroll_pane4.set_viewport_view(Some(text_pane));
        this.add_to(scroll_pane4, "cell 1 17 4 1,growx");
        editor_pane.set_text("1 123 456 789 abc def\n2 123 456 789 abc def\n3 123 456 789 abc def\n4 123 456 789 abc def\n5 123 456 789 abc def\n6 123 456 789 abc def\n7 123 456 789 abc def\n8 123 456 789 abc def");
        scroll_pane6.set_viewport_view(Some(editor_pane));
        this.add_to(scroll_pane6, "cell 1 17 4 1,growx");
        cut_menu_item.set_text("Cut");
        popup_menu1.add(cut_menu_item);
        copy_menu_item.set_text("Copy");
        popup_menu1.add(copy_menu_item);
        paste_menu_item.set_text("Paste");
        popup_menu1.add(paste_menu_item);
        for (item, action) in [(cut_menu_item, "cut-to-clipboard"), (copy_menu_item, "copy-to-clipboard"), (paste_menu_item, "paste-from-clipboard")] {
            item.on_action(move |_| {
                permanent_focus_owner().map(|c| c.perform_action(action));
            });
        }
        Form {
            this,
            text_field1,
            control_panel,
            editable_check_box,
            left_padding_field,
            right_padding_field,
            top_padding_field,
            bottom_padding_field,
            leading_icon_check_box,
            trailing_icon_check_box,
            leading_component_check_box,
            trailing_component_check_box,
            leading_component_visible_check_box,
            trailing_component_visible_check_box,
            show_clear_button_check_box,
            show_reveal_button_check_box,
            placeholder_panel,
            combo_box5,
            spinner4,
            combo_box6,
            spinner5,
            text_field,
            drag_enabled_check_box,
            text_area,
            text_pane,
            editor_pane,
            button1,
        }
    }
}

pub struct FlatTextComponentsTest {
    form: Form,
}

impl Deref for FlatTextComponentsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatTextComponentsTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [editable_check_box] => editable_changed);
        connect!(self, on_action, [button1] => change_text);
        connect!(self, on_change, [left_padding_field, right_padding_field, top_padding_field, bottom_padding_field] => padding_changed);
        connect!(self, on_action, [leading_icon_check_box] => leading_icon);
        connect!(self, on_action, [trailing_icon_check_box] => trailing_icon);
        connect!(self, on_action, [leading_component_check_box] => leading_component);
        connect!(self, on_action, [trailing_component_check_box] => trailing_component);
        connect!(self, on_action, [leading_component_visible_check_box] => leading_component_visible);
        connect!(self, on_action, [trailing_component_visible_check_box] => trailing_component_visible);
        connect!(self, on_action, [show_clear_button_check_box] => show_clear_button);
        connect!(self, on_action, [show_reveal_button_check_box] => show_reveal_button);
        connect!(self, on_action, [drag_enabled_check_box] => drag_enabled_changed);
    }
}

impl FlatTextComponentsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatTextComponentsTest> {
        let t = Rc::new(FlatTextComponentsTest { form: Form::new(test_panel()) });
        t.connect();
        t.update_preferred_sizes();
        let this = Rc::downgrade(&t);
        on_update_ui(t.this, move || {
            if let Some(this) = this.upgrade() {
                this.update_preferred_sizes();
            }
        });
        // exclude from tab focus traversal
        t.control_panel.set_focus_traversal_excluded(true);
        t.placeholder_panel.set_focus_traversal_excluded(true);
        t
    }
    fn update_preferred_sizes(&self) {
        let large = Dimension::new(scale(60), scale(40));
        self.combo_box5.set_preferred_size(Some(large));
        self.spinner4.set_preferred_size(Some(large));

        let small = Dimension::new(scale(60), scale(14));
        for c in [self.combo_box6, self.spinner5] {
            c.set_preferred_size(Some(small));
            c.set_minimum_size(Some(small));
        }
    }
    fn editable_changed(&self) {
        let editable = self.editable_check_box.is_selected();
        self.this.children().iter().filter(|c| c.kind().is_text_component()).for_each(|c| c.set_editable(editable));
    }
    fn change_text(&self) {
        self.text_field1.set_text("new text");
    }

    //---- client properties ----

    fn text_fields(&self) -> impl Iterator<Item = Component> {
        self.this.children().into_iter().filter(|c| matches!(c.kind(), Kind::TextField | Kind::FormattedTextField | Kind::PasswordField))
    }
    fn put_property(&self, key: &str, value: impl Into<Value>) {
        let value = value.into();
        self.text_fields().for_each(|c| c.put_client_property(key, value.clone()));
    }
    fn padding_changed(&self) {
        let [top, left, bottom, right] = [self.top_padding_field, self.left_padding_field, self.bottom_padding_field, self.right_padding_field]
            .map(|f| f.spinner_value().as_int().unwrap_or(0));
        let padding = Insets::new(top, left, bottom, right);
        self.put_property(TEXT_FIELD_PADDING, (padding != Insets::default()).then_some(padding));
    }
    fn put_icon(&self, key: &str, check_box: Component, icon: TestIcon) {
        self.put_property(key, check_box.is_selected().then(|| Value::Icon(Rc::new(icon))).unwrap_or(Value::Null));
    }
    fn leading_icon(&self) {
        self.put_icon(TEXT_FIELD_LEADING_ICON, self.leading_icon_check_box, TestIcon { width: 8, height: 16, color: Color::BLUE });
    }
    fn trailing_icon(&self) {
        self.put_icon(TEXT_FIELD_TRAILING_ICON, self.trailing_icon_check_box, TestIcon { width: 24, height: 12, color: Color::MAGENTA });
    }
    fn put_component(&self, key: &str, check_box: Component, visible_check_box: Component, text: &str, color: Color) {
        for f in self.text_fields() {
            let label = check_box.is_selected().then(|| {
                let l = Component::label(text);
                l.set_opaque(true);
                l.set_background(Some(color));
                l.set_visible(visible_check_box.is_selected());
                l
            });
            f.put_client_property(key, label.map_or(Value::Null, |l| Value::Object(Rc::new(l))));
        }
    }
    fn leading_component(&self) {
        self.put_component(TEXT_FIELD_LEADING_COMPONENT, self.leading_component_check_box, self.leading_component_visible_check_box, "lead", Color::GREEN);
    }
    fn trailing_component(&self) {
        self.put_component(TEXT_FIELD_TRAILING_COMPONENT, self.trailing_component_check_box, self.trailing_component_visible_check_box, "tr", Color::MAGENTA);
    }
    fn leading_component_visible(&self) {
        self.set_component_visible(TEXT_FIELD_LEADING_COMPONENT, self.leading_component_visible_check_box.is_selected());
    }
    fn trailing_component_visible(&self) {
        self.set_component_visible(TEXT_FIELD_TRAILING_COMPONENT, self.trailing_component_visible_check_box.is_selected());
    }
    fn set_component_visible(&self, key: &str, visible: bool) {
        for f in self.text_fields() {
            if let Some(c) = f.client_property(key).as_object::<Component>() {
                c.set_visible(visible);
                f.revalidate();
                f.repaint();
            }
        }
    }
    fn show_clear_button(&self) {
        self.put_property(TEXT_FIELD_SHOW_CLEAR_BUTTON, self.show_clear_button_check_box.is_selected());
    }
    fn show_reveal_button(&self) {
        let style = self.show_reveal_button_check_box.is_selected().then_some("showRevealButton: true");
        self.text_fields().filter(|c| c.kind() == Kind::PasswordField).for_each(|c| c.put_client_property(STYLE, style));
    }
    fn drag_enabled_changed(&self) {
        let enabled = self.drag_enabled_check_box.is_selected();
        for c in [self.text_field, self.text_area, self.text_pane, self.editor_pane] {
            c.set_prop("dragEnabled", enabled);
        }
    }
}

/// Icon that paints a rectangle.
#[derive(Debug)]
struct TestIcon {
    width: i32,
    height: i32,
    color: Color,
}

impl Icon for TestIcon {
    fn icon_width(&self) -> i32 {
        scale(self.width)
    }
    fn icon_height(&self) -> i32 {
        scale(self.height)
    }
    fn paint_icon(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        g.set_color(self.color);
        g.draw_rect(x, y, self.icon_width() - 1, self.icon_height() - 1);
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
