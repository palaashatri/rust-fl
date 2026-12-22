//! HTML text in various components (port of `FlatHtmlTest`).

use super::prelude::*;
use flatlaf::swing::renderer;
use flatlaf_jide_oss::{JideButton, JideLabel};
use flatlaf_swingx::{JXBusyLabel, JXHyperlink};

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub label1: Component,
    pub editor_pane1: Component,
    pub text_pane1: Component,
    pub tool_tip1: Component,
    pub label2: Component,
    pub editor_pane2: Component,
    pub text_pane2: Component,
    pub tool_tip2: Component,
    pub panel2: Component,
    pub change_html_text_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label_label = Component::label("");
        let editor_pane_label = Component::label("");
        let text_pane_label = Component::label("");
        let tool_tip_label = Component::label("");
        let panel1 = Component::panel(FlowLayout::centered());
        let label5 = Component::label("");
        let label6 = Component::label("");
        let label7 = Component::label("");
        let label3 = Component::label("");
        let button1 = Component::button("");
        let button2 = Component::button("");
        let label11 = Component::label("");
        let toggle_button1 = Component::toggle_button("");
        let toggle_button2 = Component::toggle_button("");
        let label12 = Component::label("");
        let check_box1 = Component::check_box("");
        let check_box2 = Component::check_box("");
        let label13 = Component::label("");
        let radio_button1 = Component::radio_button("");
        let radio_button2 = Component::radio_button("");
        let label8 = Component::label("");
        let menu1 = Component::menu("");
        let menu2 = Component::menu("");
        let label4 = Component::label("");
        let menu_item1 = Component::menu_item("");
        let menu_item2 = Component::menu_item("");
        let label9 = Component::label("");
        let check_box_menu_item1 = Component::check_box_menu_item("", false);
        let check_box_menu_item2 = Component::check_box_menu_item("", false);
        let label10 = Component::label("");
        let radio_button_menu_item1 = Component::radio_button_menu_item("", false);
        let radio_button_menu_item2 = Component::radio_button_menu_item("", false);
        let label14 = Component::label("");
        let tool_tip3 = Component::tooltip("");
        let tool_tip4 = Component::tooltip("");
        let label17 = Component::label("");
        let combo_box1 = Component::combo_box([] as [&str; 0]);
        let combo_box2 = Component::combo_box([] as [&str; 0]);
        let label56 = Component::label("");
        let x_busy_label1 = JXBusyLabel::new("").component();
        let x_busy_label2 = JXBusyLabel::new("").component();
        let label18 = Component::label("");
        let x_hyperlink1 = JXHyperlink::new("").component();
        let x_hyperlink2 = JXHyperlink::new("").component();
        let label33 = Component::label("");
        let jide_label1 = JideLabel::new("").component();
        let jide_label2 = JideLabel::new("").component();
        let label16 = Component::label("");
        let jide_button1 = JideButton::new("").component();
        let jide_button2 = JideButton::new("").component();
        let label54 = Component::label("");
        let jide_toggle_button1 = JideButton::toggle("").component();
        let jide_toggle_button2 = JideButton::toggle("").component();
        let change_html_text_button = Component::button("");
        let label15 = Component::label("");
        let label1 = Component::label("");
        let scroll_pane15 = Component::new(Kind::ScrollPane);
        let editor_pane1 = Component::new(Kind::EditorPane);
        let scroll_pane16 = Component::new(Kind::ScrollPane);
        let text_pane1 = Component::new(Kind::TextPane);
        let tool_tip1 = Component::tooltip("");
        let label2 = Component::label("");
        let scroll_pane17 = Component::new(Kind::ScrollPane);
        let editor_pane2 = Component::new(Kind::EditorPane);
        let scroll_pane18 = Component::new(Kind::ScrollPane);
        let text_pane2 = Component::new(Kind::TextPane);
        let tool_tip2 = Component::tooltip("");
        let panel2 = Component::panel(FlowLayout::centered());
        let label22 = Component::label("");
        let label19 = Component::label("");
        let label20 = Component::label("");
        let label25 = Component::label("");
        let label28 = Component::label("");
        let label31 = Component::label("");
        let label23 = Component::label("");
        let label35 = Component::label("");
        let label41 = Component::label("");
        let label37 = Component::label("");
        let label32 = Component::label("");
        let label36 = Component::label("");
        let label30 = Component::label("");
        let label29 = Component::label("");
        let label34 = Component::label("");
        let label40 = Component::label("");
        let label39 = Component::label("");
        let label49 = Component::label("");
        let label50 = Component::label("");
        let label43 = Component::label("");
        let label42 = Component::label("");
        let label51 = Component::label("");
        let label26 = Component::label("");
        let label38 = Component::label("");
        let label27 = Component::label("");
        let label45 = Component::label("");
        let label52 = Component::label("");
        let label44 = Component::label("");
        let label21 = Component::label("");
        let label24 = Component::label("");
        let label46 = Component::label("");
        let label47 = Component::label("");
        let label53 = Component::label("");
        let label48 = Component::label("");
        this.set_layout(Some(MigLayout::new(
            "flowy,ltr,insets dialog,hidemode 3",
            "[grow,sizegroup 1,fill][grow,sizegroup 1,fill][grow,sizegroup 1,fill][grow,sizegroup 1,fill][fill]",
            "[][fill][grow,fill]",
        )));
        label_label.set_text("JLabel:");
        this.add_to(label_label, "cell 0 0");
        editor_pane_label.set_text("JEditorPane:");
        this.add_to(editor_pane_label, "cell 1 0");
        text_pane_label.set_text("JTextPane:");
        this.add_to(text_pane_label, "cell 2 0");
        tool_tip_label.set_text("JToolTip:");
        this.add_to(tool_tip_label, "cell 3 0");
        panel1.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill][fill][fill]",
            "[][][][][][][][][][][]unrel[][]unrel[][][]para[][]",
        )));
        label5.set_text("JLabel:");
        panel1.add_to(label5, "cell 0 0");
        label6.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(label6, "cell 1 0");
        label7.set_text("Some text");
        panel1.add_to(label7, "cell 2 0");
        label3.set_text("JButton:");
        panel1.add_to(label3, "cell 0 1");
        button1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(button1, "cell 1 1");
        button2.set_text("Some text");
        panel1.add_to(button2, "cell 2 1");
        label11.set_text("JToggleButton:");
        panel1.add_to(label11, "cell 0 2");
        toggle_button1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        toggle_button1.set_selected(true);
        panel1.add_to(toggle_button1, "cell 1 2");
        toggle_button2.set_text("Some text");
        toggle_button2.set_selected(true);
        panel1.add_to(toggle_button2, "cell 2 2");
        label12.set_text("JCheckBox:");
        panel1.add_to(label12, "cell 0 3");
        check_box1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(check_box1, "cell 1 3");
        check_box2.set_text("Some text");
        panel1.add_to(check_box2, "cell 2 3");
        label13.set_text("JRadioButton:");
        panel1.add_to(label13, "cell 0 4");
        radio_button1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(radio_button1, "cell 1 4");
        radio_button2.set_text("Some text");
        panel1.add_to(radio_button2, "cell 2 4");
        label8.set_text("JMenu:");
        panel1.add_to(label8, "cell 0 5");
        menu1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(menu1, "cell 1 5");
        menu2.set_text("Some text");
        panel1.add_to(menu2, "cell 2 5");
        label4.set_text("JMenuItem:");
        panel1.add_to(label4, "cell 0 6");
        menu_item1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(menu_item1, "cell 1 6");
        menu_item2.set_text("Some text");
        panel1.add_to(menu_item2, "cell 2 6");
        label9.set_text("JCheckBoxMenuItem:");
        panel1.add_to(label9, "cell 0 7");
        check_box_menu_item1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        check_box_menu_item1.set_selected(true);
        panel1.add_to(check_box_menu_item1, "cell 1 7");
        check_box_menu_item2.set_text("Some text");
        check_box_menu_item2.set_selected(true);
        panel1.add_to(check_box_menu_item2, "cell 2 7");
        label10.set_text("JRadioButtonMenuItem:");
        panel1.add_to(label10, "cell 0 8");
        radio_button_menu_item1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        radio_button_menu_item1.set_selected(true);
        panel1.add_to(radio_button_menu_item1, "cell 1 8");
        radio_button_menu_item2.set_text("Some text");
        radio_button_menu_item2.set_selected(true);
        panel1.add_to(radio_button_menu_item2, "cell 2 8");
        label14.set_text("JToolTip:");
        panel1.add_to(label14, "cell 0 9");
        tool_tip3.set_prop("tipText", "<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(tool_tip3, "cell 1 9");
        tool_tip4.set_prop("tipText", "Some text");
        panel1.add_to(tool_tip4, "cell 2 9");
        label17.set_text("JComboBox:");
        panel1.add_to(label17, "cell 0 10");
        combo_box1.set_combo_items(strings(&["<html>Some <b>Bold</b> Text <kbd>kbd</kbd>", "abc", "def"]));
        panel1.add_to(combo_box1, "cell 1 10");
        combo_box2.set_combo_items(strings(&["Some Text", "abc", "def"]));
        panel1.add_to(combo_box2, "cell 2 10");
        label56.set_text("JXBusyLabel:");
        panel1.add_to(label56, "cell 0 11");
        x_busy_label1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(x_busy_label1, "cell 1 11");
        x_busy_label2.set_text("Some text");
        panel1.add_to(x_busy_label2, "cell 2 11");
        label18.set_text("JXHyperlink:");
        panel1.add_to(label18, "cell 0 12");
        x_hyperlink1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(x_hyperlink1, "cell 1 12");
        x_hyperlink2.set_text("Some text");
        panel1.add_to(x_hyperlink2, "cell 2 12");
        label33.set_text("JideLabel:");
        panel1.add_to(label33, "cell 0 13");
        jide_label1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(jide_label1, "cell 1 13");
        jide_label2.set_text("Some text");
        panel1.add_to(jide_label2, "cell 2 13");
        label16.set_text("JideButton:");
        panel1.add_to(label16, "cell 0 14");
        jide_button1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(jide_button1, "cell 1 14");
        jide_button2.set_text("Some text");
        panel1.add_to(jide_button2, "cell 2 14");
        label54.set_text("JideToggleButton:");
        panel1.add_to(label54, "cell 0 15");
        jide_toggle_button1.set_text("<html>Some <b>Bold</b> Text <kbd>kbd</kbd>");
        panel1.add_to(jide_toggle_button1, "cell 1 15");
        jide_toggle_button2.set_text("Some text");
        panel1.add_to(jide_toggle_button2, "cell 2 15");
        change_html_text_button.set_text("Change HTML Text");
        panel1.add_to(change_html_text_button, "cell 0 16");
        label15.set_text("(use to check whether CSS is updated on text changes)");
        panel1.add_to(label15, "cell 0 17 3 1");
        this.add_to(panel1, "cell 4 0 1 3,aligny top,growy 0");
        label1.set_text("<html>HTML<br>Sample <b>content</b><br> <u>text</u> with <a href=\"#\">link</a><h1>Header 1</h1><h2>Header 2</h2><h3>Header 3</h3><h4>Header 4</h4><h5>Header 5</h5><h6>Header 6</h6><p>Paragraph</p><address>Address</address><hr><table border=\"1\"><tr><th>Col 1</th><th>Col 2</th></tr><tr><td>abc</td><td>def</td></tr></table><ul><li>item 1</li><li>item 2</li></ul></html>");
        label1.set_prop("verticalAlignment", TOP);
        this.add_to(label1, "cell 0 1");
        editor_pane1.set_prop("contentType", "text/html");
        editor_pane1.set_text("text");
        scroll_pane15.set_viewport_view(Some(editor_pane1));
        this.add_to(scroll_pane15, "cell 1 1,grow");
        text_pane1.set_prop("contentType", "text/html");
        text_pane1.set_text("text");
        scroll_pane16.set_viewport_view(Some(text_pane1));
        this.add_to(scroll_pane16, "cell 2 1");
        tool_tip1.set_prop("tipText", "text");
        this.add_to(tool_tip1, "cell 3 1");
        label2.set_text("text");
        label2.set_prop("verticalAlignment", TOP);
        this.add_to(label2, "cell 0 2");
        editor_pane2.set_prop("contentType", "text/html");
        editor_pane2.set_text("text");
        scroll_pane17.set_viewport_view(Some(editor_pane2));
        this.add_to(scroll_pane17, "cell 1 2");
        text_pane2.set_prop("contentType", "text/html");
        text_pane2.set_text("text");
        scroll_pane18.set_viewport_view(Some(text_pane2));
        this.add_to(scroll_pane18, "cell 2 2");
        tool_tip2.set_prop("tipText", "text");
        this.add_to(tool_tip2, "cell 3 2");
        panel2.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill]para[fill][fill][fill][fill][fill][fill]",
            "[][][][][][]",
        )));
        label22.set_text("plain");
        panel2.add_to(label22, "cell 0 0");
        label19.set_text("<html><h1>h1</h1></html>");
        panel2.add_to(label19, "cell 1 0");
        label20.set_text("<html><h2>h2</h2></html>");
        panel2.add_to(label20, "cell 2 0");
        label25.set_text("<html><h3>h3</h3></html>");
        panel2.add_to(label25, "cell 3 0");
        label28.set_text("<html><h4>h4</h4></html>");
        panel2.add_to(label28, "cell 4 0");
        label31.set_text("<html><h5>h5</h5></html>");
        panel2.add_to(label31, "cell 5 0");
        label23.set_text("<html><h6>h6</h6></html>");
        panel2.add_to(label23, "cell 6 0");
        label35.set_text("plain");
        panel2.add_to(label35, "cell 0 1");
        label41.set_text("<html><strong>strong</strong></html>");
        panel2.add_to(label41, "cell 1 1");
        label37.set_text("<html><b>b</b></html>");
        panel2.add_to(label37, "cell 2 1");
        label32.set_text("<html><em>em</em></html>");
        panel2.add_to(label32, "cell 3 1");
        label36.set_text("<html><i>i</i></html>");
        panel2.add_to(label36, "cell 4 1");
        label30.set_text("<html><cite>cite</cite></html>");
        panel2.add_to(label30, "cell 5 1");
        label29.set_text("<html><dfn>dfn</dfn></html>");
        panel2.add_to(label29, "cell 6 1");
        label34.set_text("plain");
        panel2.add_to(label34, "cell 0 2");
        label40.set_text("<html><strike>strike</strike></html>");
        panel2.add_to(label40, "cell 1 2");
        label39.set_text("<html><s>s</s></html>");
        panel2.add_to(label39, "cell 2 2");
        label49.set_text("<html><body>body</body></html>");
        panel2.add_to(label49, "cell 3 2");
        label50.set_text("<html><a href=\"#\">a</a></html>");
        panel2.add_to(label50, "cell 4 2");
        label43.set_text("<html><u>u</u></html>");
        panel2.add_to(label43, "cell 5 2");
        label42.set_text("<html><var>var</var></html>");
        panel2.add_to(label42, "cell 6 2");
        label51.set_text("plain");
        panel2.add_to(label51, "cell 0 3");
        label26.set_text("<html><code>code</code></html>");
        panel2.add_to(label26, "cell 1 3");
        label38.set_text("<html><kbd>kbd</kbd></html>");
        panel2.add_to(label38, "cell 2 3");
        label27.set_text("<html><samp>samp</samp></html>");
        panel2.add_to(label27, "cell 3 3");
        label45.set_text("<html><tt>tt</tt></html>");
        panel2.add_to(label45, "cell 4 3");
        label52.set_text("plain");
        panel2.add_to(label52, "cell 0 4");
        label44.set_text("<html><pre>pre</pre></html>");
        panel2.add_to(label44, "cell 1 4");
        label21.set_text("<html><big>big</big></html>");
        panel2.add_to(label21, "cell 2 4");
        label24.set_text("<html><small>small</small></html>");
        panel2.add_to(label24, "cell 3 4");
        label46.set_text("<html><sub>sub</sub></html>");
        panel2.add_to(label46, "cell 4 4");
        label47.set_text("<html><sup>sup</sup></html>");
        panel2.add_to(label47, "cell 5 4");
        label53.set_text("plain");
        panel2.add_to(label53, "cell 0 5");
        label48.set_text("<html><address>address</address></html>");
        panel2.add_to(label48, "cell 1 5");
        this.add_to(panel2, "cell 4 0 1 3");
        Form {
            this,
            label1,
            editor_pane1,
            text_pane1,
            tool_tip1,
            label2,
            editor_pane2,
            text_pane2,
            tool_tip2,
            panel2,
            change_html_text_button,
        }
    }
}

pub struct FlatHtmlTest {
    form: Form,
}

impl Deref for FlatHtmlTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatHtmlTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [change_html_text_button] => change_html_text);
    }
}

impl FlatHtmlTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatHtmlTest> {
        let t = Rc::new(FlatHtmlTest { form: Form::new(test_panel()) });
        t.connect();
        let html = t.label1.text();
        t.label2.set_text(&html);
        t.tool_tip1.set_prop("tipText", html.as_str());
        t.tool_tip2.set_prop("tipText", html.as_str());
        let html2 = html.strip_prefix("<html>").unwrap_or(&html);
        let html2 = html2.strip_suffix("</html>").unwrap_or(html2);
        for c in [t.editor_pane1, t.editor_pane2, t.text_pane1, t.text_pane2] {
            c.set_text(html2);
        }
        t.increase_font_size();
        let weak = Rc::downgrade(&t);
        on_update_ui(t.this, move || {
            let weak = weak.clone();
            invoke_later(move || {
                if let Some(t) = weak.upgrade().filter(|t| t.this.is_alive()) {
                    t.increase_font_size();
                }
            });
        });
        t
    }
    fn change_html_text(&self) {
        for_each_component(self.this, &mut |c| match c.kind() {
            Kind::ComboBox => {
                let text = renderer::value_text(&c.combo_item(0).unwrap_or(Value::Null));
                let new_text = insert_text(&text);
                if new_text != text {
                    c.insert_combo_item(1, new_text);
                    c.remove_combo_item(0);
                }
            }
            Kind::ToolTip => c.set_prop("tipText", insert_text(&c.prop_str("tipText").unwrap_or_default())),
            k if k.is_button() || k.is_text_component() || k == Kind::Label => c.set_text(&insert_text(&c.text())),
            _ => {}
        });
    }
    fn increase_font_size(&self) {
        let increase = |f: Font| f.derive(Font::PLAIN, f.size2d() + scale_f(10.0));
        for (c, base) in [
            (self.label2, self.label1),
            (self.editor_pane2, self.editor_pane1),
            (self.text_pane2, self.text_pane1),
            (self.tool_tip2, self.tool_tip1),
        ] {
            c.set_font(Some(increase(base.font_or_default())));
        }
        if let Some(f) = ui_manager::get_font("Label.font") {
            for c in self.panel2.children() {
                c.set_font(Some(increase(f.clone())));
            }
        }
    }
}

/// Inserts an "X" at the beginning of the text.
fn insert_text(text: &str) -> String {
    if !text.starts_with("<html>") {
        return text.to_string();
    }
    let body = text.find("<body>").map_or("<html>".len(), |i| i + "<body>".len());
    let index = text[body..].find('>').map_or(body, |i| body + i + 1);
    format!("{}X{}", &text[..index], &text[index..])
}
