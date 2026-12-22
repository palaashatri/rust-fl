//! Components with own borders (port of `FlatCustomBordersTest`).

use super::prelude::*;
use flatlaf::swing::combo;
use flatlaf::swing::list::ListCellRenderer;
use flatlaf::swing::renderer;
use flatlaf::ui::border::CompoundBorder;
use flatlaf::ui_manager::get_border;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub label1: Component,
    pub label3: Component,
    pub label4: Component,
    pub label2: Component,
    pub label8: Component,
    pub label9: Component,
    pub label10: Component,
    pub label7: Component,
    pub button1: Component,
    pub button2: Component,
    pub button3: Component,
    pub button4: Component,
    pub button5: Component,
    pub button6: Component,
    pub button7: Component,
    pub button8: Component,
    pub label5: Component,
    pub combo_box1: Component,
    pub combo_box2: Component,
    pub combo_box3: Component,
    pub combo_box4: Component,
    pub combo_box23: Component,
    pub combo_box25: Component,
    pub combo_box27: Component,
    pub combo_box5: Component,
    pub combo_box6: Component,
    pub combo_box7: Component,
    pub combo_box8: Component,
    pub combo_box24: Component,
    pub combo_box26: Component,
    pub combo_box28: Component,
    pub combo_box9: Component,
    pub combo_box10: Component,
    pub combo_box11: Component,
    pub combo_box12: Component,
    pub combo_box17: Component,
    pub combo_box19: Component,
    pub combo_box21: Component,
    pub combo_box13: Component,
    pub combo_box14: Component,
    pub combo_box15: Component,
    pub combo_box16: Component,
    pub combo_box18: Component,
    pub combo_box20: Component,
    pub combo_box22: Component,
    pub label6: Component,
    pub spinner1: Component,
    pub spinner2: Component,
    pub spinner3: Component,
    pub spinner4: Component,
    pub spinner5: Component,
    pub spinner6: Component,
    pub spinner7: Component,
    pub spinner8: Component,
    pub text_field_label: Component,
    pub text_field1: Component,
    pub text_field2: Component,
    pub text_field3: Component,
    pub text_field4: Component,
    pub text_field5: Component,
    pub text_field6: Component,
    pub text_field7: Component,
    pub text_field8: Component,
    pub label11: Component,
    pub label12: Component,
    pub combo_box29: Component,
    pub combo_box30: Component,
    pub combo_box31: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label1 = Component::label("");
        let label3 = Component::label("");
        let label4 = Component::label("");
        let label2 = Component::label("");
        let label8 = Component::label("");
        let label9 = Component::label("");
        let label10 = Component::label("");
        let label7 = Component::label("");
        let button1 = Component::button("");
        let button2 = Component::button("");
        let button3 = Component::button("");
        let button4 = Component::button("");
        let button5 = Component::button("");
        let button6 = Component::button("");
        let button7 = Component::button("");
        let button8 = Component::button("");
        let label5 = Component::label("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let combo_box2 = Component::combo_box([] as [&str; 0]);
        let combo_box3 = Component::combo_box([] as [&str; 0]);
        let combo_box4 = Component::combo_box([] as [&str; 0]);
        let combo_box23 = Component::combo_box([] as [&str; 0]);
        let combo_box25 = Component::combo_box([] as [&str; 0]);
        let combo_box27 = Component::combo_box([] as [&str; 0]);
        let combo_box5 = Component::combo_box([] as [&str; 0]);
        let combo_box6 = Component::combo_box([] as [&str; 0]);
        let combo_box7 = Component::combo_box([] as [&str; 0]);
        let combo_box8 = Component::combo_box([] as [&str; 0]);
        let combo_box24 = Component::combo_box([] as [&str; 0]);
        let combo_box26 = Component::combo_box([] as [&str; 0]);
        let combo_box28 = Component::combo_box([] as [&str; 0]);
        let combo_box9 = Component::combo_box([] as [&str; 0]);
        let combo_box10 = Component::combo_box([] as [&str; 0]);
        let combo_box11 = Component::combo_box([] as [&str; 0]);
        let combo_box12 = Component::combo_box([] as [&str; 0]);
        let combo_box17 = Component::combo_box([] as [&str; 0]);
        let combo_box19 = Component::combo_box([] as [&str; 0]);
        let combo_box21 = Component::combo_box([] as [&str; 0]);
        let combo_box13 = Component::combo_box([] as [&str; 0]);
        let combo_box14 = Component::combo_box([] as [&str; 0]);
        let combo_box15 = Component::combo_box([] as [&str; 0]);
        let combo_box16 = Component::combo_box([] as [&str; 0]);
        let combo_box18 = Component::combo_box([] as [&str; 0]);
        let combo_box20 = Component::combo_box([] as [&str; 0]);
        let combo_box22 = Component::combo_box([] as [&str; 0]);
        let label6 = Component::label("");
        let spinner1 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner2 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner3 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner4 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner5 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner6 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner7 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let spinner8 = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let text_field_label = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let text_field2 = Component::text_field("", 0);
        let text_field3 = Component::text_field("", 0);
        let text_field4 = Component::text_field("", 0);
        let text_field5 = Component::text_field("", 0);
        let text_field6 = Component::text_field("", 0);
        let text_field7 = Component::text_field("", 0);
        let text_field8 = Component::text_field("", 0);
        let label11 = Component::label("");
        let label12 = Component::label("");
        let combo_box29 = Component::combo_box([] as [&str; 0]);
        let combo_box30 = Component::combo_box([] as [&str; 0]);
        let combo_box31 = Component::combo_box([] as [&str; 0]);
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][fill][fill][fill][fill][fill][fill][fill]",
            "[][][][][][][][][][][]para[][]",
        )));
        label1.set_text("plain");
        this.add_to(label1, "cell 1 0");
        label3.set_text("custom inside");
        this.add_to(label3, "cell 2 0");
        label4.set_text("custom outside");
        this.add_to(label4, "cell 3 0");
        label2.set_text("LineBorder");
        this.add_to(label2, "cell 4 0");
        label8.set_text("custom editor");
        this.add_to(label8, "cell 5 0");
        label9.set_text("with icon");
        this.add_to(label9, "cell 6 0");
        label10.set_text("with default border");
        this.add_to(label10, "cell 7 0");
        label7.set_text("JButton:");
        this.add_to(label7, "cell 0 1");
        button1.set_text("text");
        this.add_to(button1, "cell 1 1");
        button2.set_text("text");
        this.add_to(button2, "cell 2 1");
        button3.set_text("text");
        this.add_to(button3, "cell 3 1");
        button4.set_text("text");
        this.add_to(button4, "cell 4 1");
        button5.set_text("text");
        button5.put_client_property(BUTTON_TYPE, BUTTON_TYPE_ROUND_RECT);
        this.add_to(button5, "cell 1 2");
        button6.set_text("text");
        button6.put_client_property(BUTTON_TYPE, BUTTON_TYPE_ROUND_RECT);
        this.add_to(button6, "cell 2 2");
        button7.set_text("text");
        button7.put_client_property(BUTTON_TYPE, BUTTON_TYPE_ROUND_RECT);
        this.add_to(button7, "cell 3 2");
        button8.set_text("text");
        button8.put_client_property(BUTTON_TYPE, BUTTON_TYPE_ROUND_RECT);
        this.add_to(button8, "cell 4 2");
        label5.set_text("JComboBox:");
        this.add_to(label5, "cell 0 3");
        this.add_to(combo_box1, "cell 1 3");
        this.add_to(combo_box2, "cell 2 3");
        this.add_to(combo_box3, "cell 3 3");
        this.add_to(combo_box4, "cell 4 3");
        this.add_to(combo_box23, "cell 5 3");
        this.add_to(combo_box25, "cell 6 3");
        this.add_to(combo_box27, "cell 7 3");
        combo_box5.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(combo_box5, "cell 1 4");
        combo_box6.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(combo_box6, "cell 2 4");
        combo_box7.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(combo_box7, "cell 3 4");
        combo_box8.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(combo_box8, "cell 4 4");
        combo_box24.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(combo_box24, "cell 5 4");
        combo_box26.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(combo_box26, "cell 6 4");
        combo_box28.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(combo_box28, "cell 7 4");
        combo_box9.set_editable(true);
        this.add_to(combo_box9, "cell 1 5");
        combo_box10.set_editable(true);
        this.add_to(combo_box10, "cell 2 5");
        combo_box11.set_editable(true);
        this.add_to(combo_box11, "cell 3 5");
        combo_box12.set_editable(true);
        this.add_to(combo_box12, "cell 4 5");
        combo_box17.set_editable(true);
        this.add_to(combo_box17, "cell 5 5");
        combo_box19.set_editable(true);
        this.add_to(combo_box19, "cell 6 5");
        combo_box21.set_editable(true);
        this.add_to(combo_box21, "cell 7 5");
        combo_box13.put_client_property(COMPONENT_ROUND_RECT, true);
        combo_box13.set_editable(true);
        this.add_to(combo_box13, "cell 1 6");
        combo_box14.put_client_property(COMPONENT_ROUND_RECT, true);
        combo_box14.set_editable(true);
        this.add_to(combo_box14, "cell 2 6");
        combo_box15.put_client_property(COMPONENT_ROUND_RECT, true);
        combo_box15.set_editable(true);
        this.add_to(combo_box15, "cell 3 6");
        combo_box16.put_client_property(COMPONENT_ROUND_RECT, true);
        combo_box16.set_editable(true);
        this.add_to(combo_box16, "cell 4 6");
        combo_box18.put_client_property(COMPONENT_ROUND_RECT, true);
        combo_box18.set_editable(true);
        this.add_to(combo_box18, "cell 5 6");
        combo_box20.put_client_property(COMPONENT_ROUND_RECT, true);
        combo_box20.set_editable(true);
        this.add_to(combo_box20, "cell 6 6");
        combo_box22.put_client_property(COMPONENT_ROUND_RECT, true);
        combo_box22.set_editable(true);
        this.add_to(combo_box22, "cell 7 6");
        label6.set_text("JSpinner:");
        this.add_to(label6, "cell 0 7");
        this.add_to(spinner1, "cell 1 7");
        this.add_to(spinner2, "cell 2 7");
        this.add_to(spinner3, "cell 3 7");
        this.add_to(spinner4, "cell 4 7");
        spinner5.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(spinner5, "cell 1 8");
        spinner6.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(spinner6, "cell 2 8");
        spinner7.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(spinner7, "cell 3 8");
        spinner8.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(spinner8, "cell 4 8");
        text_field_label.set_text("JTextField:");
        this.add_to(text_field_label, "cell 0 9");
        text_field1.set_text("text");
        text_field1.put_client_property(COMPONENT_ROUND_RECT, false);
        this.add_to(text_field1, "cell 1 9,growx");
        text_field2.put_client_property(COMPONENT_ROUND_RECT, false);
        text_field2.set_text("text");
        this.add_to(text_field2, "cell 2 9");
        text_field3.set_text("text");
        this.add_to(text_field3, "cell 3 9");
        text_field4.put_client_property(COMPONENT_ROUND_RECT, false);
        text_field4.set_text("text");
        this.add_to(text_field4, "cell 4 9");
        text_field5.set_text("text");
        text_field5.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(text_field5, "cell 1 10,growx");
        text_field6.put_client_property(COMPONENT_ROUND_RECT, true);
        text_field6.set_text("text");
        this.add_to(text_field6, "cell 2 10");
        text_field7.set_text("text");
        text_field7.put_client_property(COMPONENT_ROUND_RECT, true);
        this.add_to(text_field7, "cell 3 10");
        text_field8.put_client_property(COMPONENT_ROUND_RECT, true);
        text_field8.set_text("text");
        this.add_to(text_field8, "cell 4 10");
        label11.set_text("JComboBox with shared renderer:");
        this.add_to(label11, "cell 1 11 2 1");
        label12.set_text("JComboBox with renderer that uses varying components:");
        this.add_to(label12, "cell 3 11 3 1");
        this.add_to(combo_box29, "cell 1 12");
        this.add_to(combo_box30, "cell 2 12");
        this.add_to(combo_box31, "cell 3 12");
        Form {
            this,
            label1,
            label3,
            label4,
            label2,
            label8,
            label9,
            label10,
            label7,
            button1,
            button2,
            button3,
            button4,
            button5,
            button6,
            button7,
            button8,
            label5,
            combo_box1,
            combo_box2,
            combo_box3,
            combo_box4,
            combo_box23,
            combo_box25,
            combo_box27,
            combo_box5,
            combo_box6,
            combo_box7,
            combo_box8,
            combo_box24,
            combo_box26,
            combo_box28,
            combo_box9,
            combo_box10,
            combo_box11,
            combo_box12,
            combo_box17,
            combo_box19,
            combo_box21,
            combo_box13,
            combo_box14,
            combo_box15,
            combo_box16,
            combo_box18,
            combo_box20,
            combo_box22,
            label6,
            spinner1,
            spinner2,
            spinner3,
            spinner4,
            spinner5,
            spinner6,
            spinner7,
            spinner8,
            text_field_label,
            text_field1,
            text_field2,
            text_field3,
            text_field4,
            text_field5,
            text_field6,
            text_field7,
            text_field8,
            label11,
            label12,
            combo_box29,
            combo_box30,
            combo_box31,
        }
    }
}

pub struct FlatCustomBordersTest {
    form: Form,
}

impl Deref for FlatCustomBordersTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

const RED: Color = Color::from_argb(0x60ff0000);
const GREEN: Color = Color::from_argb(0x6000ff00);
const MAGENTA: Color = Color::from_argb(0x60ff00ff);
const BLUE: Color = Color::from_argb(0x300000ff);

impl FlatCustomBordersTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatCustomBordersTest> {
        let t = Rc::new(FlatCustomBordersTest { form: Form::new(test_panel()) });
        t.apply_custom_borders();
        t.apply_special_combo_box_renderers();
        for c in t.this.children().into_iter().filter(|c| c.kind() == Kind::ComboBox) {
            c.set_combo_items(strings(&["text", "123", "4567", "abc", "def"]));
        }
        let this = Rc::downgrade(&t);
        on_update_ui(t.this, move || {
            let this = this.clone();
            // children are updated after this component
            invoke_later(move || {
                if let Some(this) = this.upgrade() {
                    this.apply_custom_borders();
                }
            });
        });
        t
    }
    fn apply_custom_borders(&self) {
        let magenta = || line_border(MAGENTA, 3);
        for (key, inside, outside, custom) in [
            ("Button.border", [self.button2, self.button6], [self.button3, self.button7], [self.button4, self.button8]),
            ("ComboBox.border", [self.combo_box2, self.combo_box6], [self.combo_box3, self.combo_box7], [self.combo_box4, self.combo_box8]),
            ("ComboBox.border", [self.combo_box10, self.combo_box14], [self.combo_box11, self.combo_box15], [self.combo_box12, self.combo_box16]),
            ("Spinner.border", [self.spinner2, self.spinner6], [self.spinner3, self.spinner7], [self.spinner4, self.spinner8]),
            ("TextField.border", [self.text_field2, self.text_field6], [self.text_field3, self.text_field7], [self.text_field4, self.text_field8]),
        ] {
            for c in inside {
                c.set_border(Some(Rc::new(CompoundBorder::new(get_border(key), Some(line_border(RED, 3))))));
            }
            for c in outside {
                c.set_border(Some(Rc::new(CompoundBorder::new(Some(line_border(GREEN, 3)), get_border(key)))));
            }
            for c in custom {
                c.set_border(Some(magenta()));
            }
        }

        // editors
        for (combo_box, border) in [
            (self.combo_box17, Some(line_border(BLUE, 6))),
            (self.combo_box18, Some(line_border(BLUE, 6))),
            (self.combo_box19, Some(BorderWithIcon::create())),
            (self.combo_box20, Some(BorderWithIcon::create())),
            (self.combo_box21, None),
            (self.combo_box22, None),
        ] {
            let editor = Component::text_field("", 0);
            if border.is_some() {
                editor.set_border(border);
            }
            combo::set_editor(combo_box, editor);
        }

        // renderers
        for (combo_box, border) in [
            (self.combo_box23, Some(line_border(BLUE, 6))),
            (self.combo_box24, Some(line_border(BLUE, 6))),
            (self.combo_box25, Some(BorderWithIcon::create())),
            (self.combo_box26, Some(BorderWithIcon::create())),
            (self.combo_box27, None),
            (self.combo_box28, None),
        ] {
            combo_box.set_combo_renderer(Some(basic_renderer(border)));
        }
    }
    fn apply_special_combo_box_renderers(&self) {
        let shared = basic_renderer(Some(line_border(BLUE, 2)));
        self.combo_box29.set_combo_renderer(Some(shared.clone()));
        self.combo_box30.set_combo_renderer(Some(shared));

        // returns different components for even and odd rows
        let labels = [(Component::label(""), GREEN), (Component::label(""), RED)];
        for (l, _) in labels {
            l.set_opaque(true);
        }
        self.combo_box31.set_combo_renderer(Some(Rc::new(move |list, value, st| {
            let (l, color) = labels[if st.index.is_multiple_of(2) { 0 } else { 1 }];
            l.set_text(value.as_str().unwrap_or_default());
            l.set_border(Some(line_border(color, 2)));
            let (bg, fg) = if st.selected { renderer::selection_colors(list) } else { (list.background(), list.foreground()) };
            l.set_background(bg);
            l.set_foreground(fg);
            l.set_font(list.font());
            l
        })));
    }
}

fn line_border(color: Color, thickness: i32) -> Rc<dyn Border> {
    Rc::new(LineBorder::new(color, scale(thickness)))
}

/// Renderer that shows the text (like `BasicComboBoxRenderer`).
fn basic_renderer(border: Option<Rc<dyn Border>>) -> ListCellRenderer {
    let r = Component::label("");
    r.set_opaque(true);
    r.set_border(border);
    Rc::new(move |list, value, st| {
        let (bg, fg) = if st.selected { renderer::selection_colors(list) } else { (list.background(), list.foreground()) };
        r.set_background(bg);
        r.set_foreground(fg);
        r.set_font(list.font());
        r.set_text(value.as_str().unwrap_or_default());
        r
    })
}

/// Border that shows an icon at the right side.
#[derive(Debug)]
struct BorderWithIcon(Rc<dyn Icon>);

impl BorderWithIcon {
    fn create() -> Rc<dyn Border> {
        Rc::new(BorderWithIcon(ui_manager::get_icon("FileView.floppyDriveIcon").expect("floppy icon")))
    }
}

impl Border for BorderWithIcon {
    fn border_insets(&self, _c: Component) -> Insets {
        Insets::new(0, 0, 0, self.0.icon_width() + 4)
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        self.0.paint_icon(Some(c), g, x + width - self.0.icon_width() - 2, y + (height - self.0.icon_height()) / 2);
        g.set_color(RED);
        g.draw_rect(x, y, width - 1, height - 1);
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
