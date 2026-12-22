//! Buttons and labels of JIDE (port of `FlatJideOssTest`).

use super::prelude::*;
use super::frame::update_components_recur;
use flatlaf::icons::{ImageIcon, ScaledImageIcon};
use flatlaf_jide_oss::{popup_menu, ButtonStyle, JideButton, JideLabel, JidePopup, JideSplitButton, StyledLabel, TristateCheckBox, TristateState};

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub tristate_check_box1: Component,
    pub tri_state_label1: Component,
    pub vertical_check_box: Component,
    pub clockwise_check_box: Component,
    pub icon_check_box: Component,
    pub html_check_box: Component,
    pub always_dropdown_check_box: Component,
    pub button_enabled_check_box: Component,
    pub show_jide_popup_button: Component,
    pub show_jide_popup_menu_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let jide_popup_label = Component::label("");
        let show_jide_popup_button = Component::button("");
        let jide_popup_menu_label = Component::label("");
        let show_jide_popup_menu_button = Component::button("");
        let label9 = Component::label("");
        let tristate_check_box1 = TristateCheckBox::new("");
        let tri_state_label1 = Component::label("");
        let jide_button_label = Component::label("");
        let jide_button1 = JideButton::new("");
        let jide_button2 = JideButton::new("");
        let jide_button3 = JideButton::new("");
        let jide_button4 = JideButton::new("");
        let tool_bar1 = Component::tool_bar(HORIZONTAL);
        let jide_button9 = JideButton::new("");
        let button1 = Component::button("");
        let vertical_check_box = Component::check_box("");
        let clockwise_check_box = Component::check_box("");
        let label1 = Component::label("");
        let jide_button5 = JideButton::new("");
        let jide_button6 = JideButton::new("");
        let jide_button7 = JideButton::new("");
        let jide_button8 = JideButton::new("");
        let tool_bar2 = Component::tool_bar(HORIZONTAL);
        let jide_button10 = JideButton::new("");
        let icon_check_box = Component::check_box("");
        let html_check_box = Component::check_box("");
        let jide_toggle_button_label = Component::label("");
        let jide_toggle_button1 = JideButton::toggle("");
        let jide_toggle_button2 = JideButton::toggle("");
        let jide_toggle_button3 = JideButton::toggle("");
        let jide_toggle_button4 = JideButton::toggle("");
        let tool_bar3 = Component::tool_bar(HORIZONTAL);
        let jide_toggle_button9 = JideButton::toggle("");
        let toggle_button1 = Component::toggle_button("");
        let label2 = Component::label("");
        let jide_toggle_button5 = JideButton::toggle("");
        let jide_toggle_button6 = JideButton::toggle("");
        let jide_toggle_button7 = JideButton::toggle("");
        let jide_toggle_button8 = JideButton::toggle("");
        let tool_bar4 = Component::tool_bar(HORIZONTAL);
        let jide_toggle_button10 = JideButton::toggle("");
        let toggle_button2 = Component::toggle_button("");
        let jide_split_button_label = Component::label("");
        let jide_split_button1 = JideSplitButton::new("");
        let jide_split_button2 = JideSplitButton::new("");
        let jide_split_button3 = JideSplitButton::new("");
        let always_dropdown_check_box = Component::check_box("");
        let label3 = Component::label("");
        let jide_split_button5 = JideSplitButton::new("");
        let jide_split_button6 = JideSplitButton::new("");
        let jide_split_button7 = JideSplitButton::new("");
        let button_enabled_check_box = Component::check_box("");
        let jide_toggle_split_button_label2 = Component::label("");
        let jide_toggle_split_button1 = JideSplitButton::toggle("");
        let jide_toggle_split_button2 = JideSplitButton::toggle("");
        let jide_toggle_split_button3 = JideSplitButton::toggle("");
        let label4 = Component::label("");
        let jide_toggle_split_button4 = JideSplitButton::toggle("");
        let jide_toggle_split_button5 = JideSplitButton::toggle("");
        let jide_toggle_split_button6 = JideSplitButton::toggle("");
        let jide_label_label = Component::label("");
        let jide_label1 = JideLabel::new("").component();
        let jide_label2 = JideLabel::new("").component();
        let styled_label_label = Component::label("");
        let styled_label1 = StyledLabel::new("");
        let styled_label2 = StyledLabel::new("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[][left][fill][fill][fill]",
            "[][][]para[][][][]para[][][][]para[][]",
        )));
        jide_popup_label.set_text("JidePopup:");
        this.add_to(jide_popup_label, "cell 0 0");
        show_jide_popup_button.set_text("show JidePopup");
        this.add_to(show_jide_popup_button, "cell 1 0,growx");
        jide_popup_menu_label.set_text("JidePopupMenu:");
        this.add_to(jide_popup_menu_label, "cell 0 1");
        show_jide_popup_menu_button.set_text("show JidePopupMenu");
        this.add_to(show_jide_popup_menu_button, "cell 1 1,growx");
        label9.set_text("TristateCheckBox:");
        this.add_to(label9, "cell 0 2");
        tristate_check_box1.set_text("three states");
        this.add_to(tristate_check_box1.component(), "cell 1 2");
        tri_state_label1.set_text("text");
        tri_state_label1.set_enabled(false);
        this.add_to(tri_state_label1, "cell 2 2");
        jide_button_label.set_text("JideButton:");
        this.add_to(jide_button_label, "cell 0 3");
        jide_button1.set_text("TOOLBAR");
        this.add_to(jide_button1.component(), "cell 1 3 3 1");
        jide_button2.set_text("TOOLBOX");
        jide_button2.set_button_style(ButtonStyle::Toolbox);
        this.add_to(jide_button2.component(), "cell 1 3 3 1");
        jide_button3.set_text("FLAT");
        jide_button3.set_button_style(ButtonStyle::Flat);
        this.add_to(jide_button3.component(), "cell 1 3 3 1");
        jide_button4.set_text("HYPERLINK");
        jide_button4.set_button_style(ButtonStyle::Hyperlink);
        this.add_to(jide_button4.component(), "cell 1 3 3 1");
        jide_button9.set_text("JideButton");
        tool_bar1.add(jide_button9.component());
        button1.set_text("JButton");
        tool_bar1.add(button1);
        this.add_to(tool_bar1, "cell 1 3 3 1");
        vertical_check_box.set_text("vertical");
        this.add_to(vertical_check_box, "cell 4 3");
        clockwise_check_box.set_text("clockwise");
        clockwise_check_box.set_selected(true);
        this.add_to(clockwise_check_box, "cell 4 3");
        label1.set_text("selected");
        label1.set_enabled(false);
        this.add_to(label1, "cell 0 4,alignx right,growx 0");
        jide_button5.set_text("TOOLBAR");
        jide_button5.set_selected(true);
        this.add_to(jide_button5.component(), "cell 1 4 3 1");
        jide_button6.set_text("TOOLBOX");
        jide_button6.set_button_style(ButtonStyle::Toolbox);
        jide_button6.set_selected(true);
        this.add_to(jide_button6.component(), "cell 1 4 3 1");
        jide_button7.set_text("FLAT");
        jide_button7.set_button_style(ButtonStyle::Flat);
        jide_button7.set_selected(true);
        this.add_to(jide_button7.component(), "cell 1 4 3 1");
        jide_button8.set_text("HYPERLINK");
        jide_button8.set_button_style(ButtonStyle::Hyperlink);
        jide_button8.set_selected(true);
        this.add_to(jide_button8.component(), "cell 1 4 3 1");
        jide_button10.set_text("JideButton");
        jide_button10.set_selected(true);
        tool_bar2.add(jide_button10.component());
        this.add_to(tool_bar2, "cell 1 4 3 1");
        icon_check_box.set_text("icon");
        this.add_to(icon_check_box, "cell 4 4");
        html_check_box.set_text("HTML");
        this.add_to(html_check_box, "cell 4 4");
        jide_toggle_button_label.set_text("JideToggleButton:");
        this.add_to(jide_toggle_button_label, "cell 0 5");
        jide_toggle_button1.set_text("TOOLBAR");
        this.add_to(jide_toggle_button1.component(), "cell 1 5 3 1");
        jide_toggle_button2.set_text("TOOLBOX");
        jide_toggle_button2.set_button_style(ButtonStyle::Toolbox);
        this.add_to(jide_toggle_button2.component(), "cell 1 5 3 1");
        jide_toggle_button3.set_text("FLAT");
        jide_toggle_button3.set_button_style(ButtonStyle::Flat);
        this.add_to(jide_toggle_button3.component(), "cell 1 5 3 1");
        jide_toggle_button4.set_text("HYPERLINK");
        jide_toggle_button4.set_button_style(ButtonStyle::Hyperlink);
        this.add_to(jide_toggle_button4.component(), "cell 1 5 3 1");
        jide_toggle_button9.set_text("JideToggleButton");
        tool_bar3.add(jide_toggle_button9.component());
        toggle_button1.set_text("JToggleButton");
        tool_bar3.add(toggle_button1);
        this.add_to(tool_bar3, "cell 1 5 3 1");
        label2.set_text("selected");
        label2.set_enabled(false);
        this.add_to(label2, "cell 0 6,alignx right,growx 0");
        jide_toggle_button5.set_text("TOOLBAR");
        jide_toggle_button5.set_selected(true);
        this.add_to(jide_toggle_button5.component(), "cell 1 6 3 1");
        jide_toggle_button6.set_text("TOOLBOX");
        jide_toggle_button6.set_selected(true);
        jide_toggle_button6.set_button_style(ButtonStyle::Toolbox);
        this.add_to(jide_toggle_button6.component(), "cell 1 6 3 1");
        jide_toggle_button7.set_text("FLAT");
        jide_toggle_button7.set_selected(true);
        jide_toggle_button7.set_button_style(ButtonStyle::Flat);
        this.add_to(jide_toggle_button7.component(), "cell 1 6 3 1");
        jide_toggle_button8.set_text("HYPERLINK");
        jide_toggle_button8.set_selected(true);
        jide_toggle_button8.set_button_style(ButtonStyle::Hyperlink);
        this.add_to(jide_toggle_button8.component(), "cell 1 6 3 1");
        jide_toggle_button10.set_text("JideToggleButton");
        jide_toggle_button10.set_selected(true);
        tool_bar4.add(jide_toggle_button10.component());
        toggle_button2.set_text("JToggleButton");
        toggle_button2.set_selected(true);
        tool_bar4.add(toggle_button2);
        this.add_to(tool_bar4, "cell 1 6 3 1");
        jide_split_button_label.set_text("JideSplitButton:");
        this.add_to(jide_split_button_label, "cell 0 7");
        jide_split_button1.set_text("TOOLBAR");
        this.add_to(jide_split_button1.component(), "cell 1 7 3 1");
        jide_split_button2.set_text("TOOLBOX");
        jide_split_button2.set_button_style(ButtonStyle::Toolbox);
        this.add_to(jide_split_button2.component(), "cell 1 7 3 1");
        jide_split_button3.set_text("FLAT");
        jide_split_button3.set_button_style(ButtonStyle::Flat);
        this.add_to(jide_split_button3.component(), "cell 1 7 3 1");
        always_dropdown_check_box.set_text("always dropdown");
        this.add_to(always_dropdown_check_box, "cell 4 7");
        label3.set_text("selected");
        label3.set_enabled(false);
        this.add_to(label3, "cell 0 8,alignx right,growx 0");
        jide_split_button5.set_text("TOOLBAR");
        jide_split_button5.set_button_selected(true);
        this.add_to(jide_split_button5.component(), "cell 1 8 3 1");
        jide_split_button6.set_text("TOOLBOX");
        jide_split_button6.set_button_style(ButtonStyle::Toolbox);
        jide_split_button6.set_button_selected(true);
        this.add_to(jide_split_button6.component(), "cell 1 8 3 1");
        jide_split_button7.set_text("FLAT");
        jide_split_button7.set_button_style(ButtonStyle::Flat);
        jide_split_button7.set_button_selected(true);
        this.add_to(jide_split_button7.component(), "cell 1 8 3 1");
        button_enabled_check_box.set_text("button enabled");
        button_enabled_check_box.set_selected(true);
        this.add_to(button_enabled_check_box, "cell 4 8");
        jide_toggle_split_button_label2.set_text("JideToggleSplitButton:");
        this.add_to(jide_toggle_split_button_label2, "cell 0 9");
        jide_toggle_split_button1.set_text("TOOLBAR");
        this.add_to(jide_toggle_split_button1.component(), "cell 1 9");
        jide_toggle_split_button2.set_text("TOOLBOX");
        jide_toggle_split_button2.set_button_style(ButtonStyle::Toolbox);
        this.add_to(jide_toggle_split_button2.component(), "cell 1 9");
        jide_toggle_split_button3.set_text("FLAT");
        jide_toggle_split_button3.set_button_style(ButtonStyle::Flat);
        this.add_to(jide_toggle_split_button3.component(), "cell 1 9");
        label4.set_text("selected");
        label4.set_enabled(false);
        this.add_to(label4, "cell 0 10,alignx right,growx 0");
        jide_toggle_split_button4.set_text("TOOLBAR");
        jide_toggle_split_button4.set_button_selected(true);
        this.add_to(jide_toggle_split_button4.component(), "cell 1 10");
        jide_toggle_split_button5.set_text("TOOLBOX");
        jide_toggle_split_button5.set_button_style(ButtonStyle::Toolbox);
        jide_toggle_split_button5.set_button_selected(true);
        this.add_to(jide_toggle_split_button5.component(), "cell 1 10");
        jide_toggle_split_button6.set_text("FLAT");
        jide_toggle_split_button6.set_button_style(ButtonStyle::Flat);
        jide_toggle_split_button6.set_button_selected(true);
        this.add_to(jide_toggle_split_button6.component(), "cell 1 10");
        jide_label_label.set_text("JideLabel:");
        this.add_to(jide_label_label, "cell 0 11");
        jide_label1.set_text("enabled");
        this.add_to(jide_label1, "cell 1 11");
        jide_label2.set_text("disabled");
        jide_label2.set_enabled(false);
        this.add_to(jide_label2, "cell 1 11");
        styled_label_label.set_text("StyledLabel:");
        this.add_to(styled_label_label, "cell 0 12");
        styled_label1.set_text("enabled");
        this.add_to(styled_label1.component(), "cell 1 12");
        styled_label2.set_text("disabled");
        styled_label2.set_enabled(false);
        this.add_to(styled_label2.component(), "cell 1 12");
        Form {
            this,
            tristate_check_box1: tristate_check_box1.component(),
            tri_state_label1,
            vertical_check_box,
            clockwise_check_box,
            icon_check_box,
            html_check_box,
            always_dropdown_check_box,
            button_enabled_check_box,
            show_jide_popup_button,
            show_jide_popup_menu_button,
        }
    }
}

pub struct FlatJideOssTest {
    form: Form,
}

impl Deref for FlatJideOssTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatJideOssTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [show_jide_popup_button] => show_jide_popup(c));
        connect!(self, on_action, [show_jide_popup_menu_button] => show_jide_popup_menu(c));
        connect!(self, on_action, [tristate_check_box1] => tristate_check_box1_changed);
        connect!(self, on_action, [vertical_check_box] => vertical_changed);
        connect!(self, on_action, [clockwise_check_box] => clockwise_changed);
        connect!(self, on_action, [icon_check_box] => icon_changed);
        connect!(self, on_action, [html_check_box] => html_changed);
        connect!(self, on_action, [always_dropdown_check_box] => always_dropdown_changed);
        connect!(self, on_action, [button_enabled_check_box] => button_enabled_changed);
    }
}

impl FlatJideOssTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatJideOssTest> {
        let t = Rc::new(FlatJideOssTest { form: Form::new(test_panel()) });
        t.connect();
        t.tristate_check_box1_changed();
        t.for_each(JideSplitButton::of, |b| {
            for i in 1..=3 {
                b.add_item(Component::menu_item(&format!("Item {i}")));
            }
        });
        t
    }
    /// Invokes a function for all components of a type.
    fn for_each<T>(&self, of: fn(Component) -> Option<T>, f: impl Fn(T)) {
        update_components_recur(self.this, &mut |c, _| {
            if let Some(c) = of(c) {
                f(c);
            }
        });
        self.this.revalidate();
    }
    /// Invokes a function for all buttons, split buttons and labels.
    fn for_each_component(&self, f: impl Fn(Component)) {
        self.for_each(JideButton::of, |b| f(b.component()));
        self.for_each(JideSplitButton::of, |b| f(b.component()));
        self.for_each(JideLabel::of, |l| f(l.component()));
    }
    fn show_jide_popup(&self, invoker: Component) {
        let panel = Component::panel(MigLayout::new("", "", ""));
        panel.add(Component::label("Name:"));
        panel.add(Component::text_field("", 20));
        let popup = JidePopup::new();
        popup.content_pane().add(panel);
        popup.set_movable(true);
        popup.show_popup(invoker);
    }
    fn show_jide_popup_menu(&self, invoker: Component) {
        let menu = popup_menu();
        for i in 1..=100 {
            menu.add(Component::menu_item(&format!("menu item {i}")));
        }
        menu.show_popup(invoker, 0, invoker.height());
    }
    fn tristate_check_box1_changed(&self) {
        self.tri_state_label1.set_text(match TristateCheckBox::of(self.tristate_check_box1).map(|c| c.state()) {
            Some(TristateState::Selected) => "SELECTED",
            Some(TristateState::Mixed) => "MIXED",
            _ => "UNSELECTED",
        });
    }
    fn vertical_changed(&self) {
        let orientation = if self.vertical_check_box.is_selected() { VERTICAL } else { HORIZONTAL };
        self.for_each(JideButton::of, |b| b.set_orientation(orientation));
        self.for_each(JideSplitButton::of, |b| b.set_orientation(orientation));
        self.for_each(JideLabel::of, |l| l.set_orientation(orientation));
    }
    fn clockwise_changed(&self) {
        let clockwise = self.clockwise_check_box.is_selected();
        self.for_each(JideLabel::of, |l| l.set_clockwise(clockwise));
    }
    fn icon_changed(&self) {
        let icon = self.icon_check_box.is_selected().then(|| test_icon("test16.png")).flatten();
        let icon = icon.and_then(|i| Some(Rc::new(ScaledImageIcon::new(i.as_any().downcast_ref::<ImageIcon>()?)) as Rc<dyn Icon>));
        self.for_each_component(|c| c.set_icon(icon.clone()));
    }
    fn html_changed(&self) {
        let html = self.html_check_box.is_selected();
        self.for_each_component(|c| c.set_text(&html_text(&c.text(), html)));
    }
    fn always_dropdown_changed(&self) {
        let always = self.always_dropdown_check_box.is_selected();
        self.for_each(JideSplitButton::of, |b| b.set_always_dropdown(always));
    }
    fn button_enabled_changed(&self) {
        let enabled = self.button_enabled_check_box.is_selected();
        self.for_each(JideSplitButton::of, |b| b.set_button_enabled(enabled));
    }
}

fn html_text(text: &str, html: bool) -> String {
    let (prefix, suffix) = ("<html>", " <i>italic</i></html>");
    let plain = text.strip_prefix(prefix).and_then(|s| s.strip_suffix(suffix)).unwrap_or(text);
    if html { format!("{prefix}{plain}{suffix}") } else { plain.to_string() }
}
