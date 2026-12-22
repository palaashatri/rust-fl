//! Tabbed panes of JIDE (port of `FlatJideOssContainerTest`).

use super::prelude::*;
use super::container::{add_tab, set_colors, set_custom_tabs, set_icons, MatteBorder};
use flatlaf::swing::spinner::ListModel;
use flatlaf_jide_oss::{JideTabbedPane, TabResizeMode};

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub tabbed_pane1: Component,
    pub tabbed_pane3: Component,
    pub tabbed_pane2: Component,
    pub tabbed_pane4: Component,
    pub tab_scroll_check_box: Component,
    pub tab_count_spinner: Component,
    pub custom_tabs_check_box: Component,
    pub html_tabs_check_box: Component,
    pub multi_line_tabs_check_box: Component,
    pub tab_back_foreground_check_box: Component,
    pub tab_icons_check_box: Component,
    pub tab_icon_size_spinner: Component,
    pub tabs_closable_check_box: Component,
    pub show_close_button_on_tab_check_box: Component,
    pub show_close_button_on_selected_tab_check_box: Component,
    pub tab_placement_field: Component,
    pub second_tab_closable_check_box: Component,
    pub show_close_button_on_mouse_over_check_box: Component,
    pub tab_alignment_field: Component,
    pub tab_resize_mode_field: Component,
    pub tab_type_combo_box: Component,
    pub leading_component_check_box: Component,
    pub custom_border_check_box: Component,
    pub tab_area_insets_check_box: Component,
    pub trailing_component_check_box: Component,
    pub has_full_border_check_box: Component,
    pub bold_active_tab_check_box: Component,
    pub show_tab_buttons_check_box: Component,
    pub smaller_insets_check_box: Component,
    pub show_gripper_check_box: Component,
    pub show_tab_separators_check_box: Component,
    pub tab_editing_allowed_check_box: Component,
    pub hide_tab_area_with_one_tab_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel9 = Component::panel(FlowLayout::centered());
        let tabbed_pane_label = Component::label("");
        let tabbed_pane1 = JideTabbedPane::new().component();
        let tabbed_pane3 = JideTabbedPane::new().component();
        let tabbed_pane2 = JideTabbedPane::new().component();
        let tabbed_pane4 = JideTabbedPane::new().component();
        let tabbed_pane_control_panel = Component::panel(FlowLayout::centered());
        let tab_scroll_check_box = Component::check_box("");
        let tab_count_label = Component::label("");
        let tab_count_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let custom_tabs_check_box = Component::check_box("");
        let html_tabs_check_box = Component::check_box("");
        let multi_line_tabs_check_box = Component::check_box("");
        let tab_back_foreground_check_box = Component::check_box("");
        let tab_icons_check_box = Component::check_box("");
        let tab_icon_size_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let tabs_closable_check_box = Component::check_box("");
        let show_close_button_on_tab_check_box = Component::check_box("");
        let show_close_button_on_selected_tab_check_box = Component::check_box("");
        let tab_placement_label = Component::label("");
        let tab_placement_field = enum_selector();
        let second_tab_closable_check_box = Component::check_box("");
        let show_close_button_on_mouse_over_check_box = Component::check_box("");
        let tab_area_alignment_label = Component::label("");
        let tab_alignment_field = enum_selector();
        let tab_resize_mode_label = Component::label("");
        let tab_resize_mode_field = enum_selector();
        let tab_type_label = Component::label("");
        let tab_type_combo_box = enum_selector();
        let leading_component_check_box = Component::check_box("");
        let custom_border_check_box = Component::check_box("");
        let tab_area_insets_check_box = Component::check_box("");
        let trailing_component_check_box = Component::check_box("");
        let has_full_border_check_box = Component::check_box("");
        let bold_active_tab_check_box = Component::check_box("");
        let show_tab_buttons_check_box = Component::check_box("");
        let smaller_insets_check_box = Component::check_box("");
        let show_gripper_check_box = Component::check_box("");
        let show_tab_separators_check_box = Component::check_box("");
        let tab_editing_allowed_check_box = Component::check_box("");
        let hide_tab_area_with_one_tab_check_box = Component::check_box("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[grow,fill]",
            "[grow,fill]",
        )));
        panel9.set_opaque(false);
        panel9.set_layout(Some(MigLayout::new("insets 0,hidemode 3", "[118:,grow,fill]15[118:,grow,fill]", "[]5[140:140,grow,fill]12[140:140,grow,fill]16[]")));
        tabbed_pane_label.set_text("JideTabbedPane:");
        panel9.add_to(tabbed_pane_label, "cell 0 0");
        panel9.add_to(tabbed_pane1, "cell 0 1");
        tabbed_pane3.set_tab_placement(LEFT);
        panel9.add_to(tabbed_pane3, "cell 1 1");
        tabbed_pane2.set_tab_placement(BOTTOM);
        panel9.add_to(tabbed_pane2, "cell 0 2");
        tabbed_pane4.set_tab_placement(RIGHT);
        panel9.add_to(tabbed_pane4, "cell 1 2");
        tabbed_pane_control_panel.set_opaque(false);
        tabbed_pane_control_panel.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[][][]",
            "[center][][][][][][]para[][]para[][][]",
        )));
        tab_scroll_check_box.set_text("Use scroll layout");
        tab_scroll_check_box.set_mnemonic('S');
        tabbed_pane_control_panel.add_to(tab_scroll_check_box, "cell 0 0,alignx left,growx 0");
        tab_count_label.set_text("Tab count:");
        tabbed_pane_control_panel.add_to(tab_count_label, "cell 1 0");
        tab_count_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(4, Some(0), None, 1)));
        tabbed_pane_control_panel.add_to(tab_count_spinner, "cell 1 0,width 80");
        custom_tabs_check_box.set_text("Custom tabs");
        tabbed_pane_control_panel.add_to(custom_tabs_check_box, "cell 2 0");
        html_tabs_check_box.set_text("HTML");
        tabbed_pane_control_panel.add_to(html_tabs_check_box, "cell 2 0");
        multi_line_tabs_check_box.set_text("multi-line");
        tabbed_pane_control_panel.add_to(multi_line_tabs_check_box, "cell 2 0");
        tab_back_foreground_check_box.set_text("Tab back/foreground");
        tabbed_pane_control_panel.add_to(tab_back_foreground_check_box, "cell 2 1");
        tab_icons_check_box.set_text("Tab icons");
        tabbed_pane_control_panel.add_to(tab_icons_check_box, "cell 2 2");
        tab_icon_size_spinner.set_spinner_model(Rc::new(ListModel::new(["16", "24", "32", "48", "64"])));
        tab_icon_size_spinner.set_enabled(false);
        tabbed_pane_control_panel.add_to(tab_icon_size_spinner, "cell 2 2");
        tabs_closable_check_box.set_text("Tabs closable");
        tabbed_pane_control_panel.add_to(tabs_closable_check_box, "cell 2 3");
        show_close_button_on_tab_check_box.set_text("on tab");
        show_close_button_on_tab_check_box.set_selected(true);
        tabbed_pane_control_panel.add_to(show_close_button_on_tab_check_box, "cell 2 3");
        show_close_button_on_selected_tab_check_box.set_text("show on selected");
        tabbed_pane_control_panel.add_to(show_close_button_on_selected_tab_check_box, "cell 2 3");
        tab_placement_label.set_text("Tab placement:");
        tabbed_pane_control_panel.add_to(tab_placement_label, "cell 0 4");
        tabbed_pane_control_panel.add_to(tab_placement_field, "cell 1 4");
        second_tab_closable_check_box.set_text("Second Tab closable");
        second_tab_closable_check_box.set_selected(true);
        tabbed_pane_control_panel.add_to(second_tab_closable_check_box, "cell 2 4");
        show_close_button_on_mouse_over_check_box.set_text("show on hover");
        tabbed_pane_control_panel.add_to(show_close_button_on_mouse_over_check_box, "cell 2 4");
        tab_area_alignment_label.set_text("Tab alignment:");
        tabbed_pane_control_panel.add_to(tab_area_alignment_label, "cell 0 5");
        tabbed_pane_control_panel.add_to(tab_alignment_field, "cell 1 5");
        tab_resize_mode_label.set_text("Tab resize mode:");
        tabbed_pane_control_panel.add_to(tab_resize_mode_label, "cell 2 5");
        tabbed_pane_control_panel.add_to(tab_resize_mode_field, "cell 2 5");
        tab_type_label.set_text("Tab type:");
        tabbed_pane_control_panel.add_to(tab_type_label, "cell 0 6");
        tabbed_pane_control_panel.add_to(tab_type_combo_box, "cell 1 6");
        leading_component_check_box.set_text("Leading component");
        tabbed_pane_control_panel.add_to(leading_component_check_box, "cell 0 7");
        custom_border_check_box.set_text("Custom border");
        tabbed_pane_control_panel.add_to(custom_border_check_box, "cell 1 7");
        tab_area_insets_check_box.set_text("Tab area insets (5,5,10,10)");
        tabbed_pane_control_panel.add_to(tab_area_insets_check_box, "cell 2 7");
        trailing_component_check_box.set_text("Trailing component");
        tabbed_pane_control_panel.add_to(trailing_component_check_box, "cell 0 8");
        has_full_border_check_box.set_text("Show content border");
        tabbed_pane_control_panel.add_to(has_full_border_check_box, "cell 1 8,alignx left,growx 0");
        bold_active_tab_check_box.set_text("Bold active tab");
        tabbed_pane_control_panel.add_to(bold_active_tab_check_box, "cell 0 9");
        show_tab_buttons_check_box.set_text("Show tab buttons always");
        tabbed_pane_control_panel.add_to(show_tab_buttons_check_box, "cell 1 9");
        smaller_insets_check_box.set_text("Smaller tab insets (2,2,2,2)");
        tabbed_pane_control_panel.add_to(smaller_insets_check_box, "cell 2 9");
        show_gripper_check_box.set_text("Show gripper");
        tabbed_pane_control_panel.add_to(show_gripper_check_box, "cell 0 10");
        show_tab_separators_check_box.set_text("Show tab separators");
        tabbed_pane_control_panel.add_to(show_tab_separators_check_box, "cell 1 10");
        tab_editing_allowed_check_box.set_text("Tab editing allowed");
        tabbed_pane_control_panel.add_to(tab_editing_allowed_check_box, "cell 0 11");
        hide_tab_area_with_one_tab_check_box.set_text("Hide tab area with one tab");
        tabbed_pane_control_panel.add_to(hide_tab_area_with_one_tab_check_box, "cell 1 11");
        panel9.add_to(tabbed_pane_control_panel, "cell 0 3 2 1");
        this.add_to(panel9, "cell 0 0");
        Form {
            this,
            tabbed_pane1,
            tabbed_pane3,
            tabbed_pane2,
            tabbed_pane4,
            tab_scroll_check_box,
            tab_count_spinner,
            custom_tabs_check_box,
            html_tabs_check_box,
            multi_line_tabs_check_box,
            tab_back_foreground_check_box,
            tab_icons_check_box,
            tab_icon_size_spinner,
            tabs_closable_check_box,
            show_close_button_on_tab_check_box,
            show_close_button_on_selected_tab_check_box,
            tab_placement_field,
            second_tab_closable_check_box,
            show_close_button_on_mouse_over_check_box,
            tab_alignment_field,
            tab_resize_mode_field,
            tab_type_combo_box,
            leading_component_check_box,
            custom_border_check_box,
            tab_area_insets_check_box,
            trailing_component_check_box,
            has_full_border_check_box,
            bold_active_tab_check_box,
            show_tab_buttons_check_box,
            smaller_insets_check_box,
            show_gripper_check_box,
            show_tab_separators_check_box,
            tab_editing_allowed_check_box,
            hide_tab_area_with_one_tab_check_box,
        }
    }
}

pub struct FlatJideOssContainerTest {
    form: Form,
}

impl Deref for FlatJideOssContainerTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatJideOssContainerTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [tab_scroll_check_box] => tab_scroll_changed);
        connect!(self, on_change, [tab_count_spinner] => tab_count_changed);
        connect!(self, on_action, [custom_tabs_check_box] => custom_tabs_changed);
        connect!(self, on_action, [html_tabs_check_box, multi_line_tabs_check_box] => html_tabs_changed);
        connect!(self, on_action, [tab_back_foreground_check_box] => tab_back_foreground_changed);
        connect!(self, on_action, [tab_icons_check_box] => tab_icons_changed);
        connect!(self, on_change, [tab_icon_size_spinner] => tab_icons_changed);
        connect!(self, on_action, [tabs_closable_check_box, show_close_button_on_tab_check_box] => tabs_closable_changed);
        connect!(self, on_action, [show_close_button_on_selected_tab_check_box] => show_close_button_on_selected_tab_changed);
        connect!(self, on_action, [tab_placement_field] => tab_placement_changed);
        connect!(self, on_action, [second_tab_closable_check_box] => second_tab_closable_changed);
        connect!(self, on_action, [show_close_button_on_mouse_over_check_box] => show_close_button_on_mouse_over_changed);
        connect!(self, on_action, [tab_alignment_field] => tab_alignment_changed);
        connect!(self, on_action, [tab_resize_mode_field] => tab_resize_mode_changed);
        connect!(self, on_action, [tab_type_combo_box] => tab_type_changed);
        connect!(self, on_action, [leading_component_check_box] => leading_component_changed);
        connect!(self, on_action, [custom_border_check_box] => custom_border_changed);
        connect!(self, on_action, [tab_area_insets_check_box] => tab_area_insets_changed);
        connect!(self, on_action, [trailing_component_check_box] => trailing_component_changed);
        connect!(self, on_action, [has_full_border_check_box] => has_full_border_changed);
        connect!(self, on_action, [bold_active_tab_check_box] => bold_active_tab_changed);
        connect!(self, on_action, [show_tab_buttons_check_box] => show_tab_buttons_changed);
        connect!(self, on_action, [smaller_insets_check_box] => smaller_insets_changed);
        connect!(self, on_action, [show_gripper_check_box] => show_gripper_changed);
        connect!(self, on_action, [show_tab_separators_check_box] => show_tab_separators_changed);
        connect!(self, on_action, [tab_editing_allowed_check_box] => tab_editing_allowed_changed);
        connect!(self, on_action, [hide_tab_area_with_one_tab_check_box] => hide_tab_area_with_one_tab_changed);
    }
}

impl FlatJideOssContainerTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.use_apply_component_orientation.set(true);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatJideOssContainerTest> {
        let t = Rc::new(FlatJideOssContainerTest { form: Form::new(test_panel()) });
        t.connect();
        init_enum_selector(t.tab_type_combo_box, &["underlined", "card"], true);
        init_enum_selector(t.tab_placement_field, &["top", "bottom", "left", "right"], true);
        init_enum_selector(t.tab_alignment_field, &["leading", "center"], false);
        init_enum_selector(t.tab_resize_mode_field, &["none", "fit", "fixed", "compressed"], true);

        t.tab_count_changed();

        t.tabs_closable_check_box.set_selected(true);
        t.tabs_closable_changed();
        t.tab_scroll_check_box.set_selected(true);
        t.tab_scroll_changed();
        t
    }
    fn all_tabbed_panes(&self) -> [Component; 4] {
        [self.tabbed_pane1, self.tabbed_pane2, self.tabbed_pane3, self.tabbed_pane4]
    }
    fn jide_tabbed_panes(&self) -> impl Iterator<Item = JideTabbedPane> {
        self.all_tabbed_panes().into_iter().filter_map(JideTabbedPane::of)
    }
    fn put_property(&self, key: &str, value: impl Into<Value>) {
        let value = value.into();
        self.all_tabbed_panes().iter().for_each(|p| p.put_client_property(key, value.clone()));
    }
    fn tab_scroll_changed(&self) {
        let scroll = self.tab_scroll_check_box.is_selected();
        // tabs are closable only in scroll layout
        self.tabs_closable_changed();
        self.all_tabbed_panes().iter().for_each(|p| p.set_tab_layout_policy(if scroll { SCROLL_TAB_LAYOUT } else { WRAP_TAB_LAYOUT }));
        match (scroll, self.tab_count_spinner.spinner_value().as_int()) {
            (true, Some(4)) => self.tab_count_spinner.set_spinner_value(8.into()),
            (false, Some(8)) => self.tab_count_spinner.set_spinner_value(4.into()),
            _ => true,
        };
    }
    fn show_tab_separators_changed(&self) {
        self.put_property(TABBED_PANE_SHOW_TAB_SEPARATORS, self.show_tab_separators_check_box.is_selected().then_some(true));
    }
    fn hide_tab_area_with_one_tab_changed(&self) {
        let hide = self.hide_tab_area_with_one_tab_check_box.is_selected();
        self.jide_tabbed_panes().for_each(|p| p.set_hide_one_tab(hide));
    }
    fn has_full_border_changed(&self) {
        self.put_property(TABBED_PANE_HAS_FULL_BORDER, self.has_full_border_check_box.is_selected().then_some(true));
    }
    fn tab_count_changed(&self) {
        let count = self.tab_count_spinner.spinner_value().as_int().unwrap_or(0) as usize;
        for p in self.all_tabbed_panes() {
            for i in p.tab_count()..count {
                add_tab(p, i);
            }
            while p.tab_count() > count {
                p.remove_tab(p.tab_count() - 1);
            }
        }
        self.custom_tabs_changed();
        self.tab_back_foreground_changed();
        self.set_tab_icons();
    }
    fn tab_icons_changed(&self) {
        self.set_tab_icons();
        self.tab_icon_size_spinner.set_enabled(self.tab_icons_check_box.is_selected());
    }
    fn set_tab_icons(&self) {
        let size = self.tab_icon_size_spinner.spinner_value();
        let icon = self.tab_icons_check_box.is_selected().then(|| test_icon(&format!("test{}.png", size.as_str().unwrap_or("16")))).flatten();
        self.all_tabbed_panes().iter().for_each(|p| set_icons(*p, icon.clone()));
    }
    fn custom_border_changed(&self) {
        let custom = self.custom_border_check_box.is_selected();
        for p in self.all_tabbed_panes() {
            p.set_border(custom.then(|| Rc::new(MatteBorder { insets: Insets::new(10, 20, 25, 35), color: Color::GREEN }) as Rc<dyn Border>));
        }
    }
    fn custom_tabs_changed(&self) {
        let custom = self.custom_tabs_check_box.is_selected();
        self.all_tabbed_panes().iter().for_each(|p| set_custom_tabs(*p, custom));
    }
    fn html_tabs_changed(&self) {
        let html = self.html_tabs_check_box.is_selected();
        let s = match html {
            _ if self.multi_line_tabs_check_box.is_selected() => "<html><b>Bold</b> Tab<br>Second <i>Line</i> ",
            true => "<html><b>Bold</b> Tab ",
            false => "Tab ",
        };
        for p in self.all_tabbed_panes() {
            for (index, title) in [(0, format!("{s}1")), (3, format!("{s}4"))] {
                if index < p.tab_count() {
                    p.set_tab_title_at(index, Some(&title));
                }
            }
        }
    }
    fn tab_placement_changed(&self) {
        let placement = selected_enum_button(self.tab_placement_field).map(|p| match p.as_str() {
            "top" => TOP,
            "bottom" => BOTTOM,
            "left" => LEFT,
            _ => RIGHT,
        });
        for (p, default) in self.all_tabbed_panes().into_iter().zip([TOP, BOTTOM, LEFT, RIGHT]) {
            p.set_tab_placement(placement.unwrap_or(default));
        }
    }
    fn tab_alignment_changed(&self) {
        let center = selected_enum_button(self.tab_alignment_field).as_deref() == Some("center");
        self.jide_tabbed_panes().for_each(|p| p.set_center_tabs(center));
    }
    fn tab_resize_mode_changed(&self) {
        let mode = match selected_enum_button(self.tab_resize_mode_field).as_deref() {
            Some("fit") => TabResizeMode::Fit,
            Some("fixed") => TabResizeMode::Fixed,
            Some("compressed") => TabResizeMode::Compressed,
            _ => TabResizeMode::None,
        };
        self.jide_tabbed_panes().for_each(|p| p.set_tab_resize_mode(mode));
    }
    fn tab_type_changed(&self) {
        self.put_property(TABBED_PANE_TAB_TYPE, selected_enum_button(self.tab_type_combo_box).map_or(Value::Null, |s| Value::str(&s)));
    }
    fn tab_back_foreground_changed(&self) {
        let color = self.tab_back_foreground_check_box.is_selected().then_some(Color::RED);
        self.all_tabbed_panes().iter().for_each(|p| set_colors(*p, color));
    }
    fn leading_component_changed(&self) {
        for p in self.jide_tabbed_panes() {
            let c = self.leading_component_check_box.is_selected().then(|| tab_area_component("L", Color::CYAN, 4));
            if let Some(c) = c.filter(|_| matches!(p.tab_placement(), TOP | BOTTOM)) {
                c.set_preferred_size(Some(Dimension::new(20, 80)));
            }
            p.set_tab_leading_component(c);
        }
    }
    fn trailing_component_changed(&self) {
        for p in self.jide_tabbed_panes() {
            p.set_tab_trailing_component(self.trailing_component_check_box.is_selected().then(|| tab_area_component("Trailing", Color::ORANGE, 12)));
        }
    }
    fn tabs_closable_changed(&self) {
        let closable = self.tabs_closable_check_box.is_selected() && self.tab_scroll_check_box.is_selected();
        let on_tab = closable && self.show_close_button_on_tab_check_box.is_selected();
        for p in self.jide_tabbed_panes() {
            p.set_show_close_button_on_tab(on_tab);
            p.set_show_close_button(closable);
        }
    }
    fn second_tab_closable_changed(&self) {
        let closable = self.second_tab_closable_check_box.is_selected();
        self.jide_tabbed_panes().filter(|p| p.tab_count() > 1).for_each(|p| p.set_tab_closable_at(1, closable));
    }
    fn show_close_button_on_selected_tab_changed(&self) {
        let selected = self.show_close_button_on_selected_tab_check_box.is_selected();
        self.jide_tabbed_panes().for_each(|p| p.set_show_close_button_on_selected_tab(selected));
    }
    fn show_close_button_on_mouse_over_changed(&self) {
        let selected = self.show_close_button_on_mouse_over_check_box.is_selected();
        self.jide_tabbed_panes().for_each(|p| p.set_show_close_button_on_mouse_over(selected));
    }
    fn bold_active_tab_changed(&self) {
        let selected = self.bold_active_tab_check_box.is_selected();
        self.jide_tabbed_panes().for_each(|p| p.set_bold_active_tab(selected));
    }
    fn show_tab_buttons_changed(&self) {
        let selected = self.show_tab_buttons_check_box.is_selected();
        self.jide_tabbed_panes().for_each(|p| p.set_show_tab_buttons(selected));
    }
    fn show_gripper_changed(&self) {
        let selected = self.show_gripper_check_box.is_selected();
        self.jide_tabbed_panes().for_each(|p| p.set_show_gripper(selected));
    }
    fn tab_editing_allowed_changed(&self) {
        let selected = self.tab_editing_allowed_check_box.is_selected();
        self.jide_tabbed_panes().for_each(|p| p.set_tab_editing_allowed(selected));
    }
    fn tab_area_insets_changed(&self) {
        let insets = self.tab_area_insets_check_box.is_selected().then(|| Insets::new(5, 5, 10, 10));
        self.jide_tabbed_panes().for_each(|p| p.set_tab_area_insets(insets));
    }
    fn smaller_insets_changed(&self) {
        let insets = self.smaller_insets_check_box.is_selected().then(|| Insets::new(2, 2, 2, 2));
        self.jide_tabbed_panes().for_each(|p| p.set_tab_insets(insets));
    }
}

fn tab_area_component(text: &str, color: Color, gap: i32) -> Component {
    let c = Component::label(text);
    c.set_opaque(true);
    c.set_background(Some(color));
    c.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(gap, gap, gap, gap)))));
    c
}
