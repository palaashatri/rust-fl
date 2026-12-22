//! Components and icons of FlatLaf Extras (port of `FlatExtrasTest`).

use super::prelude::*;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub label1: Component,
    pub tri_state_check_box1: FlatTriStateCheckBox,
    pub tri_state_label1: Component,
    pub tri_state_check_box3: FlatTriStateCheckBox,
    pub tri_state_label3: Component,
    pub tri_state_check_box2: FlatTriStateCheckBox,
    pub tri_state_label2: Component,
    pub label2: Component,
    pub svg_icons_panel: Component,
    pub label3: Component,
    pub label4: Component,
    pub disabled_label: Component,
    pub disabled_button: Component,
    pub disabled_tabbed_pane: Component,
    pub label5: Component,
    pub disabled_check_box: Component,
    pub disabled_label2: Component,
    pub disabled_button2: Component,
    pub disabled_tabbed_pane2: Component,
    pub label6: Component,
    pub gradient_icons_panel: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label1 = Component::label("");
        let tri_state_check_box1 = FlatTriStateCheckBox::new("");
        let tri_state_label1 = Component::label("");
        let tri_state_check_box3 = FlatTriStateCheckBox::new("");
        let tri_state_label3 = Component::label("");
        let tri_state_check_box2 = FlatTriStateCheckBox::new("");
        let tri_state_label2 = Component::label("");
        let label2 = Component::label("");
        let svg_icons_panel = Component::panel(FlowLayout::centered());
        let label3 = Component::label("");
        let label4 = Component::label("");
        let disabled_label = Component::label("");
        let disabled_button = Component::button("");
        let disabled_tabbed_pane = Component::tabbed_pane();
        let label5 = Component::label("");
        let disabled_check_box = Component::check_box("");
        let disabled_label2 = Component::label("");
        let disabled_button2 = Component::button("");
        let disabled_tabbed_pane2 = Component::tabbed_pane();
        let label6 = Component::label("");
        let gradient_icons_panel = Component::panel(FlowLayout::centered());
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][][left]",
            "[][][][][][][][]",
        )));
        label1.set_text("TriStateCheckBox:");
        this.add_to(label1, "cell 0 0");
        tri_state_check_box1.set_text("three states");
        this.add_to(*tri_state_check_box1, "cell 1 0");
        tri_state_label1.set_text("text");
        tri_state_label1.set_enabled(false);
        this.add_to(tri_state_label1, "cell 2 0,gapx 30");
        tri_state_check_box3.set_text("alt state cycle order");
        tri_state_check_box3.set_alt_state_cycle_order(true);
        this.add_to(*tri_state_check_box3, "cell 1 1");
        tri_state_label3.set_text("text");
        tri_state_label3.set_enabled(false);
        this.add_to(tri_state_label3, "cell 2 1,gapx 30");
        tri_state_check_box2.set_text("third state disabled");
        tri_state_check_box2.set_allow_indeterminate(false);
        this.add_to(*tri_state_check_box2, "cell 1 2");
        tri_state_label2.set_text("text");
        tri_state_label2.set_enabled(false);
        this.add_to(tri_state_label2, "cell 2 2,gapx 30");
        label2.set_text("SVG Icons:");
        this.add_to(label2, "cell 0 3");
        svg_icons_panel.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill]",
            "[grow,center]",
        )));
        this.add_to(svg_icons_panel, "cell 1 3 2 1");
        label3.set_text("The icons may change colors when switching to another theme.");
        this.add_to(label3, "cell 1 4 2 1");
        label4.set_text("Disabled SVG Icons:");
        this.add_to(label4, "cell 0 5");
        disabled_label.set_text("label");
        this.add_to(disabled_label, "cell 1 5 2 1");
        disabled_button.set_text("button");
        this.add_to(disabled_button, "cell 1 5 2 1");
        this.add_to(disabled_tabbed_pane, "cell 1 5 2 1");
        label5.set_text("only setIcon()");
        label5.set_enabled(false);
        this.add_to(label5, "cell 1 5 2 1,gapx 20");
        disabled_check_box.set_text("disabled");
        disabled_check_box.set_selected(true);
        disabled_check_box.set_mnemonic('D');
        this.add_to(disabled_check_box, "cell 0 6,alignx left,growx 0");
        disabled_label2.set_text("label");
        this.add_to(disabled_label2, "cell 1 6 2 1");
        disabled_button2.set_text("button");
        this.add_to(disabled_button2, "cell 1 6 2 1");
        this.add_to(disabled_tabbed_pane2, "cell 1 6 2 1");
        label6.set_text("setIcon() and setDisabledIcon()");
        label6.set_enabled(false);
        this.add_to(label6, "cell 1 6 2 1,gapx 20");
        gradient_icons_panel.set_layout(Some(FlowLayout::centered()));
        this.add_to(gradient_icons_panel, "cell 1 7 2 1");
        Form {
            this,
            label1,
            tri_state_check_box1,
            tri_state_label1,
            tri_state_check_box3,
            tri_state_label3,
            tri_state_check_box2,
            tri_state_label2,
            label2,
            svg_icons_panel,
            label3,
            label4,
            disabled_label,
            disabled_button,
            disabled_tabbed_pane,
            label5,
            disabled_check_box,
            disabled_label2,
            disabled_button2,
            disabled_tabbed_pane2,
            label6,
            gradient_icons_panel,
        }
    }
}

pub struct FlatExtrasTest {
    form: Form,
}

impl Deref for FlatExtrasTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatExtrasTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [tri_state_check_box1] => tri_state_check_box1_changed);
        connect!(self, on_action, [tri_state_check_box3] => tri_state_check_box3_changed);
        connect!(self, on_action, [tri_state_check_box2] => tri_state_check_box2_changed);
        connect!(self, on_action, [disabled_check_box] => disabled_changed);
    }
}

impl FlatExtrasTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatExtrasTest> {
        let t = Rc::new(FlatExtrasTest { form: Form::new(test_panel()) });
        t.connect();
        t.tri_state_check_box1_changed();
        t.tri_state_check_box2_changed();

        for name in [
            "actions/copy",
            "actions/colors",
            "actions/execute",
            "actions/suspend",
            "actions/intentionBulb",
            "actions/quickfixOffBulb",
            "objects/abstractClass",
            "objects/abstractMethod",
            "objects/annotationtype",
            "objects/annotationtype",
            "objects/css",
            "objects/javaScript",
            "objects/xhtml",
            "errorDialog",
            "informationDialog",
            "warningDialog",
        ] {
            t.svg_icons_panel.add(icon_label(svg_icon(&format!("com/formdev/flatlaf/demo/extras/svg/{name}.svg"))));
        }

        let icon = Rc::new(FlatSVGIcon::new("com/formdev/flatlaf/demo/extras/svg/warningDialog.svg"));
        let disabled_icon = icon.disabled_icon();
        t.disabled_label.set_icon(Some(icon.clone()));
        t.disabled_button.set_icon(Some(icon.clone()));
        t.disabled_tabbed_pane.insert_tab(0, Tab::without_component("tab").icon(icon.clone()));
        t.disabled_label2.set_icon(Some(icon.clone()));
        t.disabled_label2.set_prop("disabledIcon", icon_value(disabled_icon.clone()));
        t.disabled_button2.set_icon(Some(icon.clone()));
        t.disabled_button2.set_prop("disabledIcon", icon_value(disabled_icon.clone()));
        t.disabled_tabbed_pane2.insert_tab(0, Tab::without_component("tab").icon(icon));
        t.disabled_tabbed_pane2.set_tab_disabled_icon_at(0, disabled_icon);

        for (name, width, height) in [
            ("linearGradient", 64, 128),
            ("stripes", 128, 128),
            ("gradientText0", 128, 128),
            ("gradientText1", 128, 128),
            ("gradientText2", 128, 128),
        ] {
            let icon = FlatSVGIcon::with_size(&format!("com/formdev/flatlaf/testing/extras/jsvg/{name}.svg"), width, height);
            t.gradient_icons_panel.add(icon_label(Some(Rc::new(icon))));
        }

        t.disabled_changed();
        t
    }
    fn tri_state_check_box1_changed(&self) {
        self.tri_state_label1.set_text(state_text(&self.tri_state_check_box1));
    }
    fn tri_state_check_box2_changed(&self) {
        self.tri_state_label2.set_text(state_text(&self.tri_state_check_box2));
    }
    fn tri_state_check_box3_changed(&self) {
        self.tri_state_label3.set_text(state_text(&self.tri_state_check_box3));
    }
    fn disabled_changed(&self) {
        let enabled = !self.disabled_check_box.is_selected();
        for c in [self.disabled_label, self.disabled_button, self.disabled_label2, self.disabled_button2] {
            c.set_enabled(enabled);
        }
        self.disabled_tabbed_pane.set_tab_enabled_at(0, enabled);
        self.disabled_tabbed_pane2.set_tab_enabled_at(0, enabled);
        for c in self.gradient_icons_panel.children() {
            c.set_enabled(enabled);
        }
    }
}

fn icon_label(icon: Option<Rc<dyn Icon>>) -> Component {
    let l = Component::label("");
    l.set_icon(icon);
    l
}

fn state_text(c: &FlatTriStateCheckBox) -> &'static str {
    match c.state() {
        State::Unselected => "UNSELECTED",
        State::Indeterminate => "INDETERMINATE",
        State::Selected => "SELECTED",
    }
}
