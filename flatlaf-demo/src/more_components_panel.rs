use crate::prelude::*;
use crate::resources::image_icon;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub progress_bar3: Component,
    pub progress_bar4: Component,
    pub slider3: Component,
    pub progress_bar1: Component,
    pub progress_bar2: Component,
    pub indeterminate_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let scroll_pane_label = Component::label("");
        let scroll_pane13 = Component::new(Kind::ScrollPane);
        let panel1 = Component::panel(FlowLayout::centered());
        let scroll_bar2 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar3 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar7 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar8 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let separator2 = Component::separator(HORIZONTAL);
        let slider2 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider4 = Component::slider(HORIZONTAL, 0, 100, 50);
        let progress_bar3 = Component::progress_bar(HORIZONTAL, 0, 100);
        let progress_bar4 = Component::progress_bar(HORIZONTAL, 0, 100);
        let tool_bar2 = Component::tool_bar(HORIZONTAL);
        let button9 = Component::button("");
        let button10 = Component::button("");
        let button11 = Component::button("");
        let toggle_button7 = Component::toggle_button("");
        let panel2 = Component::panel(FlowLayout::centered());
        let scroll_bar_label = Component::label("");
        let scroll_bar1 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar4 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let panel3 = Component::panel(FlowLayout::centered());
        let label4 = Component::label("");
        let label3 = Component::label("");
        let scroll_pane15 = Component::new(Kind::ScrollPane);
        let editor_pane6 = Component::new(Kind::EditorPane);
        let scroll_pane16 = Component::new(Kind::ScrollPane);
        let text_pane6 = Component::new(Kind::TextPane);
        let scroll_bar5 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let scroll_bar6 = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let separator_label = Component::label("");
        let separator1 = Component::separator(HORIZONTAL);
        let slider_label = Component::label("");
        let slider1 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider6 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider3 = Component::slider(HORIZONTAL, 0, 100, 50);
        let slider5 = Component::slider(HORIZONTAL, 0, 100, 50);
        let progress_bar_label = Component::label("");
        let progress_bar1 = Component::progress_bar(HORIZONTAL, 0, 100);
        let progress_bar2 = Component::progress_bar(HORIZONTAL, 0, 100);
        let indeterminate_check_box = Component::check_box("");
        let tool_tip_label = Component::label("");
        let tool_tip1 = Component::tooltip("");
        let tool_tip2 = Component::tooltip("");
        let tool_bar_label = Component::label("");
        let tool_bar1 = Component::tool_bar(HORIZONTAL);
        let button4 = Component::button("");
        let button6 = Component::button("");
        let button7 = Component::button("");
        let button8 = Component::button("");
        let toggle_button6 = Component::toggle_button("");
        let button1 = Component::button("");
        let label7 = Component::label("");
        let toggle_button1 = Component::toggle_button("");
        let toggle_button2 = Component::toggle_button("");
        let toggle_button3 = Component::toggle_button("");
        let toggle_button4 = Component::toggle_button("");
        let split_pane_label = Component::label("");
        let split_pane3 = Component::new(Kind::SplitPane);
        let split_pane1 = Component::new(Kind::SplitPane);
        let panel10 = Component::panel(FlowLayout::centered());
        let label1 = Component::label("");
        let panel11 = Component::panel(FlowLayout::centered());
        let label2 = Component::label("");
        let split_pane2 = Component::new(Kind::SplitPane);
        let panel12 = Component::panel(FlowLayout::centered());
        let label5 = Component::label("");
        let panel13 = Component::panel(FlowLayout::centered());
        let label6 = Component::label("");
        let panel_label = Component::label("");
        let panel5 = Component::panel(FlowLayout::centered());
        let label9 = Component::label("");
        let panel4 = Component::panel(FlowLayout::centered());
        let label8 = Component::label("");
        let label_label = Component::label("");
        let label13 = Component::label("");
        let label10 = Component::label("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[][][][][]",
            "[][][][][][][][][][][][100,top][50,top][]",
        )));
        scroll_pane_label.set_text("JScrollPane:");
        this.add_to(scroll_pane_label, "cell 0 0");
        scroll_pane13.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_ALWAYS);
        scroll_pane13.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_ALWAYS);
        panel1.set_preferred_size(Some(Dimension::new(200, 200)));
        panel1.set_layout(Some(BorderLayout::new(0, 0)));
        scroll_pane13.set_viewport_view(Some(panel1));
        this.add_to(scroll_pane13, "cell 1 0,grow,width 70,height 40");
        this.add_to(scroll_bar2, "cell 2 0 1 6,growy");
        scroll_bar3.set_enabled(false);
        this.add_to(scroll_bar3, "cell 2 0 1 6,growy");
        scroll_bar7.put_client_property(SCROLL_BAR_SHOW_BUTTONS, true);
        this.add_to(scroll_bar7, "cell 2 0 1 6,growy");
        scroll_bar8.set_enabled(false);
        scroll_bar8.put_client_property(SCROLL_BAR_SHOW_BUTTONS, true);
        this.add_to(scroll_bar8, "cell 2 0 1 6,growy");
        separator2.set_orientation(VERTICAL);
        this.add_to(separator2, "cell 2 0 1 6,growy");
        slider2.set_orientation(VERTICAL);
        slider2.set_value(30);
        this.add_to(slider2, "cell 2 0 1 6,growy,height 100");
        slider4.set_prop("minorTickSpacing", 10);
        slider4.set_prop("paintTicks", true);
        slider4.set_prop("majorTickSpacing", 50);
        slider4.set_prop("paintLabels", true);
        slider4.set_orientation(VERTICAL);
        slider4.set_value(30);
        this.add_to(slider4, "cell 2 0 1 6,growy,height 100");
        progress_bar3.set_orientation(VERTICAL);
        progress_bar3.set_value(60);
        this.add_to(progress_bar3, "cell 2 0 1 6,growy");
        progress_bar4.set_orientation(VERTICAL);
        progress_bar4.set_value(60);
        progress_bar4.set_prop("stringPainted", true);
        this.add_to(progress_bar4, "cell 2 0 1 6,growy");
        tool_bar2.set_orientation(VERTICAL);
        button9.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        tool_bar2.add(button9);
        button10.set_icon(ui_manager::get_icon("Tree.openIcon"));
        tool_bar2.add(button10);
        tool_bar2.add_separator();
        button11.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        tool_bar2.add(button11);
        toggle_button7.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        tool_bar2.add(toggle_button7);
        this.add_to(tool_bar2, "cell 2 0 1 6,growy");
        panel2.set_border(titled_border("TitledBorder"));
        panel2.set_layout(Some(FlowLayout::centered()));
        this.add_to(panel2, "cell 3 0 1 6,grow");
        scroll_bar_label.set_text("JScrollBar:");
        this.add_to(scroll_bar_label, "cell 0 1");
        scroll_bar1.set_orientation(HORIZONTAL);
        this.add_to(scroll_bar1, "cell 1 1,growx");
        scroll_bar4.set_orientation(HORIZONTAL);
        scroll_bar4.set_enabled(false);
        this.add_to(scroll_bar4, "cell 1 2,growx");
        panel3.set_opaque(false);
        panel3.set_layout(Some(MigLayout::new(
            "ltr,insets 0,hidemode 3",
            "[]",
            "[][][][]",
        )));
        label4.set_text("HTML:");
        panel3.add_to(label4, "cell 0 0");
        label3.set_text("<html>JLabel HTML<br>Sample <b>content</b><br> <u>text</u> with <a href=\"#\">link</a></html>");
        panel3.add_to(label3, "cell 0 1");
        editor_pane6.set_prop("contentType", "text/html");
        editor_pane6.set_text("JEditorPane HTML<br>Sample <b>content</b><br> <u>text</u> with <a href=\"#\">link</a>");
        scroll_pane15.set_viewport_view(Some(editor_pane6));
        panel3.add_to(scroll_pane15, "cell 0 2,grow");
        text_pane6.set_prop("contentType", "text/html");
        text_pane6.set_text("JTextPane HTML<br>Sample <b>content</b><br> <u>text</u> with <a href=\"#\">link</a>");
        scroll_pane16.set_viewport_view(Some(text_pane6));
        panel3.add_to(scroll_pane16, "cell 0 3,grow");
        this.add_to(panel3, "cell 4 0 1 8,aligny top,growy 0");
        scroll_bar5.set_orientation(HORIZONTAL);
        scroll_bar5.put_client_property(SCROLL_BAR_SHOW_BUTTONS, true);
        this.add_to(scroll_bar5, "cell 1 3,growx");
        scroll_bar6.set_orientation(HORIZONTAL);
        scroll_bar6.set_enabled(false);
        scroll_bar6.put_client_property(SCROLL_BAR_SHOW_BUTTONS, true);
        this.add_to(scroll_bar6, "cell 1 4,growx");
        separator_label.set_text("JSeparator:");
        this.add_to(separator_label, "cell 0 5");
        this.add_to(separator1, "cell 1 5,growx");
        slider_label.set_text("JSlider:");
        this.add_to(slider_label, "cell 0 6");
        slider1.set_value(30);
        this.add_to(slider1, "cell 1 6 3 1,aligny top,grow 100 0");
        slider6.set_enabled(false);
        slider6.set_value(30);
        this.add_to(slider6, "cell 1 6 3 1,aligny top,growy 0");
        slider3.set_prop("minorTickSpacing", 10);
        slider3.set_prop("paintTicks", true);
        slider3.set_prop("majorTickSpacing", 50);
        slider3.set_prop("paintLabels", true);
        slider3.set_value(30);
        this.add_to(slider3, "cell 1 7 3 1,aligny top,grow 100 0");
        slider5.set_prop("minorTickSpacing", 10);
        slider5.set_prop("paintTicks", true);
        slider5.set_prop("majorTickSpacing", 50);
        slider5.set_prop("paintLabels", true);
        slider5.set_enabled(false);
        slider5.set_value(30);
        this.add_to(slider5, "cell 1 7 3 1,aligny top,growy 0");
        progress_bar_label.set_text("JProgressBar:");
        this.add_to(progress_bar_label, "cell 0 8");
        progress_bar1.set_value(60);
        this.add_to(progress_bar1, "cell 1 8 3 1,growx");
        progress_bar2.set_prop("stringPainted", true);
        progress_bar2.set_value(60);
        this.add_to(progress_bar2, "cell 1 8 3 1,growx");
        indeterminate_check_box.set_text("indeterminate");
        this.add_to(indeterminate_check_box, "cell 4 8");
        tool_tip_label.set_text("JToolTip:");
        this.add_to(tool_tip_label, "cell 0 9");
        tool_tip1.set_prop("tipText", "Some text in tool tip.");
        this.add_to(tool_tip1, "cell 1 9 3 1");
        tool_tip2.set_prop("tipText", "Tool tip with\nmultiple\nlines.");
        this.add_to(tool_tip2, "cell 1 9 3 1");
        tool_bar_label.set_text("JToolBar:");
        this.add_to(tool_bar_label, "cell 0 10");
        button4.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        tool_bar1.add(button4);
        button6.set_icon(ui_manager::get_icon("Tree.openIcon"));
        tool_bar1.add(button6);
        tool_bar1.add_separator();
        button7.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        tool_bar1.add(button7);
        tool_bar1.add_separator();
        button8.set_text("Text");
        button8.set_icon(ui_manager::get_icon("Tree.expandedIcon"));
        tool_bar1.add(button8);
        toggle_button6.set_text("Toggle");
        toggle_button6.set_icon(ui_manager::get_icon("Tree.leafIcon"));
        toggle_button6.set_selected(true);
        tool_bar1.add(toggle_button6);
        button1.set_icon(image_icon("icons/intellij-showWriteAccess.png"));
        button1.set_enabled(false);
        tool_bar1.add(button1);
        tool_bar1.add_separator();
        label7.set_text("Button group hover:");
        tool_bar1.add(label7);
        toggle_button1.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        toggle_button1.set_selected(true);
        tool_bar1.add(toggle_button1);
        toggle_button2.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        tool_bar1.add(toggle_button2);
        toggle_button3.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        tool_bar1.add(toggle_button3);
        toggle_button4.set_icon(ui_manager::get_icon("FileView.computerIcon"));
        tool_bar1.add(toggle_button4);
        this.add_to(tool_bar1, "cell 1 10 4 1,growx");
        split_pane_label.set_text("JSplitPane:");
        this.add_to(split_pane_label, "cell 0 11");
        split_pane3.set_resize_weight(0.5);
        split_pane1.set_resize_weight(0.5);
        panel10.set_background(Some(Color::from_rgb_u32(0xd9a343)));
        panel10.set_layout(Some(BorderLayout::new(0, 0)));
        label1.set_text("LEFT");
        label1.set_prop("horizontalAlignment", CENTER);
        label1.set_foreground(Some(Color::WHITE));
        panel10.add_to(label1, BORDER_CENTER);
        split_pane1.set_left_component(Some(panel10));
        panel11.set_background(Some(Color::from_rgb_u32(0x62b543)));
        panel11.set_layout(Some(BorderLayout::new(0, 0)));
        label2.set_text("RIGHT");
        label2.set_prop("horizontalAlignment", CENTER);
        label2.set_foreground(Some(Color::WHITE));
        panel11.add_to(label2, BORDER_CENTER);
        split_pane1.set_right_component(Some(panel11));
        split_pane3.set_left_component(Some(split_pane1));
        split_pane2.set_orientation(VERTICAL_SPLIT);
        split_pane2.set_resize_weight(0.5);
        panel12.set_background(Some(Color::from_rgb_u32(0xf26522)));
        panel12.set_layout(Some(BorderLayout::new(0, 0)));
        label5.set_text("TOP");
        label5.set_prop("horizontalAlignment", CENTER);
        label5.set_foreground(Some(Color::WHITE));
        panel12.add_to(label5, BORDER_CENTER);
        split_pane2.set_left_component(Some(panel12));
        panel13.set_background(Some(Color::from_rgb_u32(0x40b6e0)));
        panel13.set_layout(Some(BorderLayout::new(0, 0)));
        label6.set_text("BOTTOM");
        label6.set_prop("horizontalAlignment", CENTER);
        label6.set_foreground(Some(Color::WHITE));
        panel13.add_to(label6, BORDER_CENTER);
        split_pane2.set_right_component(Some(panel13));
        split_pane3.set_right_component(Some(split_pane2));
        this.add_to(split_pane3, "cell 1 11 4 1,grow");
        panel_label.set_text("JPanel:");
        this.add_to(panel_label, "cell 0 12");
        panel5.put_client_property(STYLE, "arc: 16; background: darken($Panel.background,5%)");
        panel5.set_layout(Some(BorderLayout::new(0, 0)));
        label9.set_text("rounded background");
        label9.set_prop("horizontalAlignment", CENTER);
        panel5.add_to(label9, BORDER_CENTER);
        this.add_to(panel5, "cell 1 12 4 1,growy,width 150");
        panel4.put_client_property(STYLE, "border: 1,1,1,1,@disabledForeground,1,16; background: darken($Panel.background,5%)");
        panel4.set_layout(Some(BorderLayout::new(0, 0)));
        label8.set_text("rounded border");
        label8.set_prop("horizontalAlignment", CENTER);
        panel4.add_to(label8, BORDER_CENTER);
        this.add_to(panel4, "cell 1 12 4 1,growy,width 150");
        label_label.set_text("JLabel:");
        this.add_to(label_label, "cell 0 13");
        label13.set_text("rounded background");
        label13.put_client_property(STYLE, "arc: 999; border: 2,10,2,10");
        label13.set_background(Some(Color::from_rgb_u32(0xb8e4f3)));
        label13.set_foreground(Some(Color::from_rgb_u32(0x135b76)));
        this.add_to(label13, "cell 1 13 4 1");
        label10.set_text("rounded border");
        label10.put_client_property(STYLE, "arc: 999; border: 2,10,2,10,#135b76");
        label10.set_background(Some(Color::from_rgb_u32(0xb8e4f3)));
        label10.set_foreground(Some(Color::from_rgb_u32(0x135b76)));
        this.add_to(label10, "cell 1 13 4 1");
        let button_group1 = ButtonGroup::new();
        button_group1.add(toggle_button1);
        button_group1.add(toggle_button2);
        button_group1.add(toggle_button3);
        button_group1.add(toggle_button4);
        Form {
            this,
            progress_bar3,
            progress_bar4,
            slider3,
            progress_bar1,
            progress_bar2,
            indeterminate_check_box,
        }
    }
}

pub struct MoreComponentsPanel {
    form: Form,
}

impl Deref for MoreComponentsPanel {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl MoreComponentsPanel {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_change, [slider3] => change_progress);
        connect!(self, on_action, [indeterminate_check_box] => indeterminate_check_box_action_performed);
    }
}

impl MoreComponentsPanel {
    pub fn new() -> Rc<MoreComponentsPanel> {
        let t = Rc::new(MoreComponentsPanel { form: Form::new(Component::panel(FlowLayout::centered())) });
        t.connect();
        t
    }
    fn progress_bars(&self) -> [Component; 4] {
        [self.progress_bar1, self.progress_bar2, self.progress_bar3, self.progress_bar4]
    }
    fn change_progress(&self) {
        for p in self.progress_bars() {
            p.set_prop("value", self.slider3.prop_int("value"));
        }
    }
    fn indeterminate_check_box_action_performed(&self) {
        for p in self.progress_bars() {
            p.set_prop("indeterminate", self.indeterminate_check_box.is_selected());
        }
    }
}
