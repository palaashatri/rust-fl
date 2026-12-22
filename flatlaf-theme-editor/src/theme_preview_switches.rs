//! Previews check boxes and radio buttons (port of `FlatThemePreviewSwitches`).

use crate::prefs;
use crate::prelude::*;
use crate::test_states::*;

const KEY_SWITCHES_ZOOM: &str = "preview.switchesZoom";
const KEY_SHOW_INDETERMINATE: &str = "preview.showIndeterminate";

const COLUMNS: &str = "[fill][sizegroup 1,center][sizegroup 1,center][sizegroup 1,center]para[sizegroup 2,center][sizegroup 2,center][sizegroup 2,center]0[grow,fill]";
const COLUMNS_WITHOUT_INDETERMINATE: &str = "[fill][sizegroup 1,center][sizegroup 1,center]0[center]para[sizegroup 2,center][sizegroup 2,center]0[center]0[grow,fill]";

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub zoom1x_button: Component,
    pub zoom2x_button: Component,
    pub zoom3x_button: Component,
    pub zoom4x_button: Component,
    pub indeterminate_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel1 = Component::panel(BorderLayout::new(0, 0));
        let zoom_label = Component::label("");
        let zoom_tool_bar = Component::tool_bar(HORIZONTAL);
        let zoom1x_button = Component::toggle_button("");
        let zoom2x_button = Component::toggle_button("");
        let zoom3x_button = Component::toggle_button("");
        let zoom4x_button = Component::toggle_button("");
        let indeterminate_button = Component::toggle_button("");
        let label22 = Component::label("");
        let label1 = Component::label("");
        let label2 = Component::label("");
        let label23 = Component::label("");
        let label28 = Component::label("");
        let label37 = Component::label("");
        let label24 = Component::label("");
        let label29 = Component::label("");
        let label38 = Component::label("");
        let label17 = Component::label("");
        let test_state_check_box1 = test_state_check_box();
        let test_state_check_box8 = test_state_check_box();
        let test_state_check_box15 = test_state_check_box();
        let test_state_check_box5 = test_state_check_box();
        let test_state_check_box12 = test_state_check_box();
        let test_state_check_box20 = test_state_check_box();
        let label18 = Component::label("");
        let test_state_check_box2 = test_state_check_box();
        let test_state_check_box9 = test_state_check_box();
        let test_state_check_box16 = test_state_check_box();
        let test_state_check_box6 = test_state_check_box();
        let test_state_check_box13 = test_state_check_box();
        let test_state_check_box21 = test_state_check_box();
        let label19 = Component::label("");
        let test_state_check_box3 = test_state_check_box();
        let test_state_check_box10 = test_state_check_box();
        let test_state_check_box17 = test_state_check_box();
        let test_state_check_box7 = test_state_check_box();
        let test_state_check_box14 = test_state_check_box();
        let test_state_check_box22 = test_state_check_box();
        let label20 = Component::label("");
        let test_state_check_box4 = test_state_check_box();
        let test_state_check_box11 = test_state_check_box();
        let test_state_check_box18 = test_state_check_box();
        let label21 = Component::label("");
        let check_box1 = Component::check_box("");
        let check_box2 = Component::check_box("");
        let tri_state_check_box1 = *FlatTriStateCheckBox::new("");
        let label27 = Component::label("");
        let label3 = Component::label("");
        let label4 = Component::label("");
        let label25 = Component::label("");
        let label30 = Component::label("");
        let label26 = Component::label("");
        let label31 = Component::label("");
        let label36 = Component::label("");
        let test_state_radio_button1 = test_state_radio_button();
        let test_state_radio_button8 = test_state_radio_button();
        let test_state_radio_button5 = test_state_radio_button();
        let test_state_radio_button9 = test_state_radio_button();
        let label35 = Component::label("");
        let test_state_radio_button2 = test_state_radio_button();
        let test_state_radio_button10 = test_state_radio_button();
        let test_state_radio_button6 = test_state_radio_button();
        let test_state_radio_button11 = test_state_radio_button();
        let label34 = Component::label("");
        let test_state_radio_button3 = test_state_radio_button();
        let test_state_radio_button12 = test_state_radio_button();
        let test_state_radio_button7 = test_state_radio_button();
        let test_state_radio_button13 = test_state_radio_button();
        let label33 = Component::label("");
        let test_state_radio_button4 = test_state_radio_button();
        let test_state_radio_button14 = test_state_radio_button();
        let label32 = Component::label("");
        let radio_button1 = Component::radio_button("");
        let radio_button2 = Component::radio_button("");
        let label39 = Component::label("");
        let label5 = Component::label("");
        let label6 = Component::label("");
        let large_label = Component::label("");
        let large_check_box = Component::check_box("");
        let large_radio_button = Component::radio_button("");
        let default_label = Component::label("");
        let default_check_box = Component::check_box("");
        let default_radio_button = Component::radio_button("");
        let medium_label = Component::label("");
        let medium_check_box = Component::check_box("");
        let medium_radio_button = Component::radio_button("");
        let small_label = Component::label("");
        let small_check_box = Component::check_box("");
        let small_radio_button = Component::radio_button("");
        let mini_label = Component::label("");
        let mini_check_box = Component::check_box("");
        let mini_radio_button = Component::radio_button("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            COLUMNS,
            "[]para[][]3[][][][][]unrel[]para[][]3[][][][][]unrel[]para[][][][][][][]",
        )));
        panel1.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill][fill]",
            "[]0",
        )));
        zoom_label.set_text("Zoom:");
        panel1.add_to(zoom_label, "cell 0 0");
        zoom_tool_bar.set_floatable(false);
        zoom_tool_bar.set_border(empty_border());
        zoom1x_button.set_text("1x");
        zoom1x_button.set_selected(true);
        zoom1x_button.put_client_property(STYLE_CLASS, "small");
        zoom_tool_bar.add(zoom1x_button);
        zoom2x_button.set_text("2x");
        zoom2x_button.put_client_property(STYLE_CLASS, "small");
        zoom_tool_bar.add(zoom2x_button);
        zoom3x_button.set_text("3x");
        zoom3x_button.put_client_property(STYLE_CLASS, "small");
        zoom_tool_bar.add(zoom3x_button);
        zoom4x_button.set_text("4x");
        zoom4x_button.put_client_property(STYLE_CLASS, "small");
        zoom_tool_bar.add(zoom4x_button);
        zoom_tool_bar.add_separator();
        indeterminate_button.set_text("indeterminate");
        indeterminate_button.set_selected(true);
        indeterminate_button.put_client_property(STYLE_CLASS, "small");
        zoom_tool_bar.add(indeterminate_button);
        panel1.add_to(zoom_tool_bar, "cell 1 0");
        this.add_to(panel1, "cell 0 0 8 1,alignx right,growx 0");
        label22.set_text("JCheckBox");
        label22.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label22, "cell 0 1 3 1");
        label1.set_text("unfocused");
        this.add_to(label1, "cell 1 2 3 1,alignx center,growx 0");
        label2.set_text("focused");
        this.add_to(label2, "cell 4 2 3 1,alignx center,growx 0");
        label23.set_text("unsel.");
        label23.put_client_property(STYLE_CLASS, "small");
        this.add_to(label23, "cell 1 3,alignx center,growx 0");
        label28.set_text("sel.");
        label28.put_client_property(STYLE_CLASS, "small");
        this.add_to(label28, "cell 2 3,alignx center,growx 0");
        label37.set_text("ind.");
        label37.put_client_property(STYLE_CLASS, "small");
        this.add_to(label37, "cell 3 3,alignx center,growx 0");
        label24.set_text("unsel.");
        label24.put_client_property(STYLE_CLASS, "small");
        this.add_to(label24, "cell 4 3,alignx center,growx 0");
        label29.set_text("sel.");
        label29.put_client_property(STYLE_CLASS, "small");
        this.add_to(label29, "cell 5 3,alignx center,growx 0");
        label38.set_text("ind.");
        label38.put_client_property(STYLE_CLASS, "small");
        this.add_to(label38, "cell 6 3,alignx center,growx 0");
        label17.set_text("none");
        this.add_to(label17, "cell 0 4");
        this.add_to(test_state_check_box1, "cell 1 4");
        test_state_check_box8.set_state_selected(true);
        this.add_to(test_state_check_box8, "cell 2 4");
        test_state_check_box15.set_state_indeterminate(true);
        this.add_to(test_state_check_box15, "cell 3 4");
        test_state_check_box5.set_state_focused(true);
        this.add_to(test_state_check_box5, "cell 4 4");
        test_state_check_box12.set_state_focused(true);
        test_state_check_box12.set_state_selected(true);
        this.add_to(test_state_check_box12, "cell 5 4");
        test_state_check_box20.set_state_indeterminate(true);
        test_state_check_box20.set_state_focused(true);
        this.add_to(test_state_check_box20, "cell 6 4");
        label18.set_text("hover");
        this.add_to(label18, "cell 0 5");
        test_state_check_box2.set_state_hover(true);
        this.add_to(test_state_check_box2, "cell 1 5");
        test_state_check_box9.set_state_hover(true);
        test_state_check_box9.set_state_selected(true);
        this.add_to(test_state_check_box9, "cell 2 5");
        test_state_check_box16.set_state_indeterminate(true);
        test_state_check_box16.set_state_hover(true);
        this.add_to(test_state_check_box16, "cell 3 5");
        test_state_check_box6.set_state_focused(true);
        test_state_check_box6.set_state_hover(true);
        this.add_to(test_state_check_box6, "cell 4 5");
        test_state_check_box13.set_state_focused(true);
        test_state_check_box13.set_state_hover(true);
        test_state_check_box13.set_state_selected(true);
        this.add_to(test_state_check_box13, "cell 5 5");
        test_state_check_box21.set_state_indeterminate(true);
        test_state_check_box21.set_state_hover(true);
        test_state_check_box21.set_state_focused(true);
        this.add_to(test_state_check_box21, "cell 6 5");
        label19.set_text("pressed");
        this.add_to(label19, "cell 0 6");
        test_state_check_box3.set_state_pressed(true);
        this.add_to(test_state_check_box3, "cell 1 6");
        test_state_check_box10.set_state_pressed(true);
        test_state_check_box10.set_state_selected(true);
        this.add_to(test_state_check_box10, "cell 2 6");
        test_state_check_box17.set_state_indeterminate(true);
        test_state_check_box17.set_state_pressed(true);
        this.add_to(test_state_check_box17, "cell 3 6");
        test_state_check_box7.set_state_focused(true);
        test_state_check_box7.set_state_pressed(true);
        this.add_to(test_state_check_box7, "cell 4 6");
        test_state_check_box14.set_state_focused(true);
        test_state_check_box14.set_state_pressed(true);
        test_state_check_box14.set_state_selected(true);
        this.add_to(test_state_check_box14, "cell 5 6");
        test_state_check_box22.set_state_indeterminate(true);
        test_state_check_box22.set_state_pressed(true);
        test_state_check_box22.set_state_focused(true);
        this.add_to(test_state_check_box22, "cell 6 6");
        label20.set_text("disabled");
        this.add_to(label20, "cell 0 7");
        test_state_check_box4.set_enabled(false);
        this.add_to(test_state_check_box4, "cell 1 7");
        test_state_check_box11.set_enabled(false);
        test_state_check_box11.set_state_selected(true);
        this.add_to(test_state_check_box11, "cell 2 7");
        test_state_check_box18.set_state_indeterminate(true);
        test_state_check_box18.set_enabled(false);
        this.add_to(test_state_check_box18, "cell 3 7");
        label21.set_text("try me");
        this.add_to(label21, "cell 0 8");
        this.add_to(check_box1, "cell 1 8");
        check_box2.set_selected(true);
        this.add_to(check_box2, "cell 2 8");
        this.add_to(tri_state_check_box1, "cell 3 8");
        label27.set_text("JRadioButton");
        label27.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label27, "cell 0 9 3 1");
        label3.set_text("unfocused");
        this.add_to(label3, "cell 1 10 2 1,alignx center,growx 0");
        label4.set_text("focused");
        this.add_to(label4, "cell 4 10 2 1,alignx center,growx 0");
        label25.set_text("unsel.");
        label25.put_client_property(STYLE_CLASS, "small");
        this.add_to(label25, "cell 1 11,alignx center,growx 0");
        label30.set_text("sel.");
        label30.put_client_property(STYLE_CLASS, "small");
        this.add_to(label30, "cell 2 11,alignx center,growx 0");
        label26.set_text("unsel.");
        label26.put_client_property(STYLE_CLASS, "small");
        this.add_to(label26, "cell 4 11,alignx center,growx 0");
        label31.set_text("sel.");
        label31.put_client_property(STYLE_CLASS, "small");
        this.add_to(label31, "cell 5 11,alignx center,growx 0");
        label36.set_text("none");
        this.add_to(label36, "cell 0 12");
        this.add_to(test_state_radio_button1, "cell 1 12");
        test_state_radio_button8.set_state_selected(true);
        this.add_to(test_state_radio_button8, "cell 2 12");
        test_state_radio_button5.set_state_focused(true);
        this.add_to(test_state_radio_button5, "cell 4 12");
        test_state_radio_button9.set_state_focused(true);
        test_state_radio_button9.set_state_selected(true);
        this.add_to(test_state_radio_button9, "cell 5 12");
        label35.set_text("hover");
        this.add_to(label35, "cell 0 13");
        test_state_radio_button2.set_state_hover(true);
        this.add_to(test_state_radio_button2, "cell 1 13");
        test_state_radio_button10.set_state_hover(true);
        test_state_radio_button10.set_state_selected(true);
        this.add_to(test_state_radio_button10, "cell 2 13");
        test_state_radio_button6.set_state_focused(true);
        test_state_radio_button6.set_state_hover(true);
        this.add_to(test_state_radio_button6, "cell 4 13");
        test_state_radio_button11.set_state_focused(true);
        test_state_radio_button11.set_state_hover(true);
        test_state_radio_button11.set_state_selected(true);
        this.add_to(test_state_radio_button11, "cell 5 13");
        label34.set_text("pressed");
        this.add_to(label34, "cell 0 14");
        test_state_radio_button3.set_state_pressed(true);
        this.add_to(test_state_radio_button3, "cell 1 14");
        test_state_radio_button12.set_state_pressed(true);
        test_state_radio_button12.set_state_selected(true);
        this.add_to(test_state_radio_button12, "cell 2 14");
        test_state_radio_button7.set_state_focused(true);
        test_state_radio_button7.set_state_pressed(true);
        this.add_to(test_state_radio_button7, "cell 4 14");
        test_state_radio_button13.set_state_focused(true);
        test_state_radio_button13.set_state_pressed(true);
        test_state_radio_button13.set_state_selected(true);
        this.add_to(test_state_radio_button13, "cell 5 14");
        label33.set_text("disabled");
        this.add_to(label33, "cell 0 15");
        test_state_radio_button4.set_enabled(false);
        this.add_to(test_state_radio_button4, "cell 1 15");
        test_state_radio_button14.set_enabled(false);
        test_state_radio_button14.set_state_selected(true);
        this.add_to(test_state_radio_button14, "cell 2 15");
        label32.set_text("try me");
        this.add_to(label32, "cell 0 16");
        this.add_to(radio_button1, "cell 1 16");
        radio_button2.set_selected(true);
        this.add_to(radio_button2, "cell 2 16");
        label39.set_text("Sizes");
        label39.put_client_property(STYLE_CLASS, "h3");
        this.add_to(label39, "cell 0 17 3 1");
        label5.set_text("JCheckBox");
        this.add_to(label5, "cell 1 18 3 1,alignx left,growx 0");
        label6.set_text("JRadioButton");
        this.add_to(label6, "cell 4 18 3 1,alignx left,growx 0");
        large_label.set_text("large");
        large_label.put_client_property(STYLE_CLASS, "large");
        this.add_to(large_label, "cell 0 19");
        large_check_box.set_text("Text");
        large_check_box.put_client_property(STYLE_CLASS, "large");
        this.add_to(large_check_box, "cell 1 19 3 1,alignx left,growx 0");
        large_radio_button.set_text("Text");
        large_radio_button.put_client_property(STYLE_CLASS, "large");
        this.add_to(large_radio_button, "cell 4 19 3 1,alignx left,growx 0");
        default_label.set_text("default");
        this.add_to(default_label, "cell 0 20");
        default_check_box.set_text("Text");
        this.add_to(default_check_box, "cell 1 20 3 1,alignx left,growx 0");
        default_radio_button.set_text("Text");
        this.add_to(default_radio_button, "cell 4 20 3 1,alignx left,growx 0");
        medium_label.set_text("medium");
        medium_label.put_client_property(STYLE_CLASS, "medium");
        this.add_to(medium_label, "cell 0 21");
        medium_check_box.set_text("Text");
        medium_check_box.put_client_property(STYLE_CLASS, "medium");
        this.add_to(medium_check_box, "cell 1 21 3 1,alignx left,growx 0");
        medium_radio_button.set_text("Text");
        medium_radio_button.put_client_property(STYLE_CLASS, "medium");
        this.add_to(medium_radio_button, "cell 4 21 3 1,alignx left,growx 0");
        small_label.set_text("small");
        small_label.put_client_property(STYLE_CLASS, "small");
        this.add_to(small_label, "cell 0 22");
        small_check_box.set_text("Text");
        small_check_box.put_client_property(STYLE_CLASS, "small");
        this.add_to(small_check_box, "cell 1 22 3 1,alignx left,growx 0");
        small_radio_button.set_text("Text");
        small_radio_button.put_client_property(STYLE_CLASS, "small");
        this.add_to(small_radio_button, "cell 4 22 3 1,alignx left,growx 0");
        mini_label.set_text("mini");
        mini_label.put_client_property(STYLE_CLASS, "mini");
        this.add_to(mini_label, "cell 0 23");
        mini_check_box.set_text("Text");
        mini_check_box.put_client_property(STYLE_CLASS, "mini");
        this.add_to(mini_check_box, "cell 1 23 3 1,alignx left,growx 0");
        mini_radio_button.set_text("Text");
        mini_radio_button.put_client_property(STYLE_CLASS, "mini");
        this.add_to(mini_radio_button, "cell 4 23 3 1,alignx left,growx 0");
        let button_group1 = ButtonGroup::new();
        button_group1.add(zoom1x_button);
        button_group1.add(zoom2x_button);
        button_group1.add(zoom3x_button);
        button_group1.add(zoom4x_button);
        let button_group2 = ButtonGroup::new();
        button_group2.add(radio_button1);
        button_group2.add(radio_button2);
        Form {
            this,
            zoom1x_button,
            zoom2x_button,
            zoom3x_button,
            zoom4x_button,
            indeterminate_button,
        }
    }
}

pub struct FlatThemePreviewSwitches {
    form: Form,
}

impl Deref for FlatThemePreviewSwitches {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatThemePreviewSwitches {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [zoom1x_button, zoom2x_button, zoom3x_button, zoom4x_button] => zoom_changed);
        connect!(self, on_action, [indeterminate_button] => indeterminate_changed);
    }
}

impl FlatThemePreviewSwitches {
    pub fn new() -> Rc<FlatThemePreviewSwitches> {
        let t = Rc::new(FlatThemePreviewSwitches { form: Form::new(Component::panel(BorderLayout::new(0, 0))) });
        t.connect();
        t
    }

    pub fn activated(&self) {
        let zoom = prefs::state().get_float(KEY_SWITCHES_ZOOM, 1.0);
        let show_indeterminate = prefs::state().get_bool(KEY_SHOW_INDETERMINATE, true);
        if zoom != self.zoom() {
            let button = match zoom as i32 {
                2 => self.zoom2x_button,
                3 => self.zoom3x_button,
                4 => self.zoom4x_button,
                _ => self.zoom1x_button,
            };
            button.set_selected(true);
            self.zoom_changed();
        }
        if show_indeterminate != self.indeterminate_button.is_selected() {
            self.indeterminate_button.set_selected(show_indeterminate);
            self.indeterminate_changed();
        }
    }

    fn zoom(&self) -> f32 {
        let buttons = [(self.zoom2x_button, 2.0), (self.zoom3x_button, 3.0), (self.zoom4x_button, 4.0)];
        buttons.iter().find(|(b, _)| b.is_selected()).map_or(1.0, |(_, zoom)| *zoom)
    }

    fn zoom_changed(&self) {
        let zoom = self.zoom();
        for c in self.this.children() {
            // buttons with text show sizes of style classes
            if matches!(c.kind(), Kind::CheckBox | Kind::RadioButton) && c.text().is_empty() {
                c.put_client_property(STYLE, (zoom != 1.0).then(|| format!("icon.scale: {zoom}")));
            }
        }
        self.this.revalidate();
        self.this.repaint();
        if zoom != 1.0 {
            prefs::state().put_float(KEY_SWITCHES_ZOOM, zoom);
        } else {
            prefs::state().remove(KEY_SWITCHES_ZOOM);
        }
    }

    fn indeterminate_changed(&self) {
        let show = self.indeterminate_button.is_selected();

        // show/hide indeterminate check boxes
        for c in self.this.children() {
            if c.is_state_indeterminate() || !c.client_property("FlatTriStateCheckBox.data").is_null() || (c.kind() == Kind::Label && c.text().starts_with("ind")) {
                c.set_visible(show);
            }
        }

        // update layout
        if let Some(l) = self.this.layout().as_ref().and_then(|l| l.as_any()).and_then(|l| l.downcast_ref::<MigLayout>()) {
            l.set_column_constraints(if show { COLUMNS } else { COLUMNS_WITHOUT_INDETERMINATE });
        }
        self.this.revalidate();
        self.this.repaint();
        prefs::put_bool(KEY_SHOW_INDETERMINATE, show, true);
    }
}
