//! Split panes and tabbed panes (port of `FlatContainerTest`).

use super::prelude::*;
use flatlaf::icons::disabled_icon;
use flatlaf::icons::{ImageIcon, ScaledImageIcon};
use flatlaf::swing::input;
use flatlaf::swing::spinner::ListModel;
use flatlaf::swing::tabbed_pane::Tab;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub continuous_layout_check_box: Component,
    pub one_touch_buttons_placement_field: Component,
    pub split_pane3: Component,
    pub split_pane1: Component,
    pub split_pane2: Component,
    pub show_only_one_check_box: Component,
    pub tabbed_pane1: Component,
    pub tabbed_pane3: Component,
    pub tabbed_pane2: Component,
    pub tabbed_pane4: Component,
    pub tab_scroll_check_box: Component,
    pub tab_count_spinner: Component,
    pub custom_tabs_check_box: Component,
    pub html_tabs_check_box: Component,
    pub multi_line_tabs_check_box: Component,
    pub tab_placement_field: Component,
    pub tab_back_foreground_check_box: Component,
    pub tabs_popup_policy_field: Component,
    pub tab_icons_check_box: Component,
    pub tab_icon_size_spinner: Component,
    pub icon_placement_field: Component,
    pub scroll_buttons_policy_field: Component,
    pub tabs_closable_check_box: Component,
    pub scroll_buttons_placement_field: Component,
    pub second_tab_closable_check_box: FlatTriStateCheckBox,
    pub tab_area_alignment_field: Component,
    pub tab_width_mode_field: Component,
    pub tab_alignment_field: Component,
    pub tab_rotation_field: Component,
    pub tab_type_combo_box: Component,
    pub leading_component_check_box: Component,
    pub custom_border_check_box: Component,
    pub tab_area_insets_check_box: Component,
    pub trailing_component_check_box: Component,
    pub has_full_border_check_box: Component,
    pub smaller_tab_height_check_box: Component,
    pub minimum_tab_width_check_box: Component,
    pub hide_content_separator_check_box: Component,
    pub smaller_insets_check_box: Component,
    pub maximum_tab_width_check_box: Component,
    pub show_tab_separators_check_box: Component,
    pub second_tab_wider_check_box: Component,
    pub hide_tab_area_with_one_tab_check_box: Component,
    pub custom_wheel_scrolling_check_box: Component,
    pub context_menu_check_box: Component,
    pub tab_enable_disable_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel9 = Component::panel(FlowLayout::centered());
        let panel3 = Component::panel(FlowLayout::centered());
        let split_pane_label = Component::label("");
        let continuous_layout_check_box = Component::check_box("");
        let one_touch_buttons_placement_label = Component::label("");
        let one_touch_buttons_placement_field = enum_selector();
        let split_pane3 = Component::new(Kind::SplitPane);
        let split_pane1 = Component::new(Kind::SplitPane);
        let panel15 = panel1();
        let panel21 = panel2();
        let split_pane2 = Component::new(Kind::SplitPane);
        let panel12 = Component::panel(FlowLayout::centered());
        let label3 = Component::label("");
        let panel13 = Component::panel(FlowLayout::centered());
        let label4 = Component::label("");
        let tabbed_pane_label = Component::label("");
        let show_only_one_check_box = Component::check_box("");
        let tabbed_pane1 = *FlatTabbedPane::new();
        let tabbed_pane3 = *FlatTabbedPane::new();
        let tabbed_pane2 = *FlatTabbedPane::new();
        let tabbed_pane4 = *FlatTabbedPane::new();
        let tabbed_pane_control_panel = Component::panel(FlowLayout::centered());
        let tab_scroll_check_box = Component::check_box("");
        let tab_count_label = Component::label("");
        let tab_count_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let custom_tabs_check_box = Component::check_box("");
        let html_tabs_check_box = Component::check_box("");
        let multi_line_tabs_check_box = Component::check_box("");
        let tab_placement_label = Component::label("");
        let tab_placement_field = enum_selector();
        let tab_back_foreground_check_box = Component::check_box("");
        let tab_enable_disable_check_box = Component::check_box("");
        let tabs_popup_policy_label = Component::label("");
        let tabs_popup_policy_field = enum_selector();
        let tab_icons_check_box = Component::check_box("");
        let tab_icon_size_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let icon_placement_field = enum_selector();
        let scroll_buttons_policy_label = Component::label("");
        let scroll_buttons_policy_field = enum_selector();
        let tabs_closable_check_box = Component::check_box("");
        let scroll_buttons_placement_label = Component::label("");
        let scroll_buttons_placement_field = enum_selector();
        let second_tab_closable_check_box = FlatTriStateCheckBox::new("");
        let tab_area_alignment_label = Component::label("");
        let tab_area_alignment_field = enum_selector();
        let tab_width_mode_label = Component::label("");
        let tab_width_mode_field = enum_selector();
        let tab_alignment_label = Component::label("");
        let tab_alignment_field = enum_selector();
        let tab_rotation_label = Component::label("");
        let tab_rotation_field = enum_selector();
        let tab_type_label = Component::label("");
        let tab_type_combo_box = enum_selector();
        let leading_component_check_box = Component::check_box("");
        let custom_border_check_box = Component::check_box("");
        let tab_area_insets_check_box = Component::check_box("");
        let trailing_component_check_box = Component::check_box("");
        let has_full_border_check_box = Component::check_box("");
        let smaller_tab_height_check_box = Component::check_box("");
        let minimum_tab_width_check_box = Component::check_box("");
        let hide_content_separator_check_box = Component::check_box("");
        let smaller_insets_check_box = Component::check_box("");
        let maximum_tab_width_check_box = Component::check_box("");
        let show_tab_separators_check_box = Component::check_box("");
        let second_tab_wider_check_box = Component::check_box("");
        let hide_tab_area_with_one_tab_check_box = Component::check_box("");
        let custom_wheel_scrolling_check_box = Component::check_box("");
        let context_menu_check_box = Component::check_box("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[grow,fill]",
            "[grow,fill]",
        )));
        panel9.set_opaque(false);
        panel9.set_layout(Some(MigLayout::new("insets 0,hidemode 3", "[118:,grow,fill]15[118:,grow,fill]", "[]5[123!,fill]16[]5[140:140,grow,fill]12[140:140,grow,fill]16[]")));
        panel3.set_layout(Some(MigLayout::new("insets 0", "[grow,fill]6[]15[]6[]", "[]")));
        split_pane_label.set_text("JSplitPane:");
        panel3.add_to(split_pane_label, "cell 0 0");
        continuous_layout_check_box.set_text("Continuous Layout");
        continuous_layout_check_box.set_selected(true);
        panel3.add_to(continuous_layout_check_box, "cell 1 0,alignx right");
        one_touch_buttons_placement_label.set_text("Buttons Placement:");
        panel3.add_to(one_touch_buttons_placement_label, "cell 2 0");
        panel3.add_to(one_touch_buttons_placement_field, "cell 3 0");
        panel9.add_to(panel3, "cell 0 0 2 1");
        split_pane3.set_resize_weight(0.5);
        split_pane1.set_resize_weight(0.5);
        split_pane1.set_prop("oneTouchExpandable", true);
        panel15.set_background(Some(Color::from_rgb_u32(0xd9a343)));
        split_pane1.set_left_component(Some(panel15));
        panel21.set_background(Some(Color::from_rgb_u32(0x62b543)));
        split_pane1.set_right_component(Some(panel21));
        split_pane3.set_left_component(Some(split_pane1));
        split_pane2.set_orientation(VERTICAL_SPLIT);
        split_pane2.set_resize_weight(0.5);
        split_pane2.set_prop("oneTouchExpandable", true);
        panel12.set_background(Some(Color::from_rgb_u32(0xf26522)));
        panel12.set_layout(Some(BorderLayout::new(0, 0)));
        label3.set_text("TOP");
        label3.set_prop("horizontalAlignment", CENTER);
        label3.set_foreground(Some(Color::WHITE));
        panel12.add_to(label3, BORDER_CENTER);
        split_pane2.set_left_component(Some(panel12));
        panel13.set_background(Some(Color::from_rgb_u32(0x40b6e0)));
        panel13.set_layout(Some(BorderLayout::new(0, 0)));
        label4.set_text("BOTTOM");
        label4.set_prop("horizontalAlignment", CENTER);
        label4.set_foreground(Some(Color::WHITE));
        panel13.add_to(label4, BORDER_CENTER);
        split_pane2.set_right_component(Some(panel13));
        split_pane3.set_right_component(Some(split_pane2));
        panel9.add_to(split_pane3, "cell 0 1 2 1");
        tabbed_pane_label.set_text("JTabbedPane:");
        panel9.add_to(tabbed_pane_label, "cell 0 2");
        show_only_one_check_box.set_text("show only one tabbed pane");
        show_only_one_check_box.set_mnemonic('W');
        panel9.add_to(show_only_one_check_box, "cell 1 2,alignx right,growx 0");
        panel9.add_to(tabbed_pane1, "cell 0 3");
        tabbed_pane3.set_tab_placement(LEFT);
        panel9.add_to(tabbed_pane3, "cell 1 3");
        tabbed_pane2.set_tab_placement(BOTTOM);
        panel9.add_to(tabbed_pane2, "cell 0 4");
        tabbed_pane4.set_tab_placement(RIGHT);
        panel9.add_to(tabbed_pane4, "cell 1 4");
        tabbed_pane_control_panel.set_opaque(false);
        tabbed_pane_control_panel.put_client_property("FlatLaf.internal.testing.ignore", true);
        tabbed_pane_control_panel.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[][][][]",
            "[center][][][][][][][]para[][]para[][][][]",
        )));
        tab_scroll_check_box.set_text("Use scroll layout");
        tab_scroll_check_box.set_mnemonic('S');
        tabbed_pane_control_panel.add_to(tab_scroll_check_box, "cell 0 0,alignx left,growx 0");
        tab_count_label.set_text("Tab count:");
        tabbed_pane_control_panel.add_to(tab_count_label, "cell 1 0");
        tab_count_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(4, Some(0), None, 1)));
        tabbed_pane_control_panel.add_to(tab_count_spinner, "cell 1 0,width 80");
        custom_tabs_check_box.set_text("Custom tabs");
        tabbed_pane_control_panel.add_to(custom_tabs_check_box, "cell 2 0 2 1");
        html_tabs_check_box.set_text("HTML");
        tabbed_pane_control_panel.add_to(html_tabs_check_box, "cell 2 0 2 1");
        multi_line_tabs_check_box.set_text("multi-line");
        tabbed_pane_control_panel.add_to(multi_line_tabs_check_box, "cell 2 0 2 1");
        tab_placement_label.set_text("Tab placement:");
        tabbed_pane_control_panel.add_to(tab_placement_label, "cell 0 1");
        tabbed_pane_control_panel.add_to(tab_placement_field, "cell 1 1");
        tab_back_foreground_check_box.set_text("Tab back/foreground");
        tabbed_pane_control_panel.add_to(tab_back_foreground_check_box, "cell 2 1 2 1");
        tab_enable_disable_check_box.set_text("Tab enable/disable");
        tab_enable_disable_check_box.set_selected(true);
        tabbed_pane_control_panel.add_to(tab_enable_disable_check_box, "cell 2 1 2 1");
        tabs_popup_policy_label.set_text("Tabs popup policy:");
        tabbed_pane_control_panel.add_to(tabs_popup_policy_label, "cell 0 2");
        tabbed_pane_control_panel.add_to(tabs_popup_policy_field, "cell 1 2");
        tab_icons_check_box.set_text("Tab icons");
        tabbed_pane_control_panel.add_to(tab_icons_check_box, "cell 2 2 2 1");
        tab_icon_size_spinner.set_spinner_model(Rc::new(ListModel::new(["16", "24", "32", "48", "64"])));
        tab_icon_size_spinner.set_enabled(false);
        tabbed_pane_control_panel.add_to(tab_icon_size_spinner, "cell 2 2 2 1");
        icon_placement_field.set_enabled(false);
        tabbed_pane_control_panel.add_to(icon_placement_field, "cell 2 2 2 1");
        scroll_buttons_policy_label.set_text("Scroll buttons policy:");
        tabbed_pane_control_panel.add_to(scroll_buttons_policy_label, "cell 0 3");
        tabbed_pane_control_panel.add_to(scroll_buttons_policy_field, "cell 1 3");
        tabs_closable_check_box.set_text("Tabs closable");
        tabbed_pane_control_panel.add_to(tabs_closable_check_box, "cell 2 3 2 1");
        scroll_buttons_placement_label.set_text("Scroll buttons placement:");
        tabbed_pane_control_panel.add_to(scroll_buttons_placement_label, "cell 0 4");
        tabbed_pane_control_panel.add_to(scroll_buttons_placement_field, "cell 1 4");
        second_tab_closable_check_box.set_text("Second Tab closable");
        tabbed_pane_control_panel.add_to(*second_tab_closable_check_box, "cell 2 4 2 1");
        tab_area_alignment_label.set_text("Tab area alignment:");
        tabbed_pane_control_panel.add_to(tab_area_alignment_label, "cell 0 5");
        tabbed_pane_control_panel.add_to(tab_area_alignment_field, "cell 1 5");
        tab_width_mode_label.set_text("Tab width mode:");
        tabbed_pane_control_panel.add_to(tab_width_mode_label, "cell 2 5");
        tabbed_pane_control_panel.add_to(tab_width_mode_field, "cell 3 5");
        tab_alignment_label.set_text("Tab title alignment:");
        tabbed_pane_control_panel.add_to(tab_alignment_label, "cell 0 6");
        tabbed_pane_control_panel.add_to(tab_alignment_field, "cell 1 6");
        tab_rotation_label.set_text("Tab rotation:");
        tabbed_pane_control_panel.add_to(tab_rotation_label, "cell 2 6");
        tabbed_pane_control_panel.add_to(tab_rotation_field, "cell 3 6");
        tab_type_label.set_text("Tab type:");
        tabbed_pane_control_panel.add_to(tab_type_label, "cell 0 7");
        tabbed_pane_control_panel.add_to(tab_type_combo_box, "cell 1 7");
        leading_component_check_box.set_text("Leading component");
        tabbed_pane_control_panel.add_to(leading_component_check_box, "cell 0 8");
        custom_border_check_box.set_text("Custom border");
        tabbed_pane_control_panel.add_to(custom_border_check_box, "cell 1 8");
        tab_area_insets_check_box.set_text("Tab area insets (5,5,10,10)");
        tabbed_pane_control_panel.add_to(tab_area_insets_check_box, "cell 2 8 2 1");
        trailing_component_check_box.set_text("Trailing component");
        tabbed_pane_control_panel.add_to(trailing_component_check_box, "cell 0 9");
        has_full_border_check_box.set_text("Show content border");
        tabbed_pane_control_panel.add_to(has_full_border_check_box, "cell 1 9,alignx left,growx 0");
        smaller_tab_height_check_box.set_text("Smaller tab height (26)");
        tabbed_pane_control_panel.add_to(smaller_tab_height_check_box, "cell 2 9 2 1");
        minimum_tab_width_check_box.set_text("Minimum tab width (100)");
        tabbed_pane_control_panel.add_to(minimum_tab_width_check_box, "cell 0 10");
        hide_content_separator_check_box.set_text("Hide content separator");
        tabbed_pane_control_panel.add_to(hide_content_separator_check_box, "cell 1 10");
        smaller_insets_check_box.set_text("Smaller tab insets (2,2,2,2)");
        tabbed_pane_control_panel.add_to(smaller_insets_check_box, "cell 2 10 2 1");
        maximum_tab_width_check_box.set_text("Maximum tab width (60)");
        tabbed_pane_control_panel.add_to(maximum_tab_width_check_box, "cell 0 11");
        show_tab_separators_check_box.set_text("Show tab separators");
        tabbed_pane_control_panel.add_to(show_tab_separators_check_box, "cell 1 11");
        second_tab_wider_check_box.set_text("Second Tab insets wider (4,20,4,20)");
        tabbed_pane_control_panel.add_to(second_tab_wider_check_box, "cell 2 11 2 1");
        hide_tab_area_with_one_tab_check_box.set_text("Hide tab area with one tab");
        tabbed_pane_control_panel.add_to(hide_tab_area_with_one_tab_check_box, "cell 1 12");
        custom_wheel_scrolling_check_box.set_text("Custom wheel scrolling");
        tabbed_pane_control_panel.add_to(custom_wheel_scrolling_check_box, "cell 2 12 2 1");
        context_menu_check_box.set_text("Context menu on tabs");
        tabbed_pane_control_panel.add_to(context_menu_check_box, "cell 2 13 2 1");
        panel9.add_to(tabbed_pane_control_panel, "cell 0 5 2 1");
        this.add_to(panel9, "cell 0 0");
        Form {
            this,
            continuous_layout_check_box,
            one_touch_buttons_placement_field,
            split_pane3,
            split_pane1,
            split_pane2,
            show_only_one_check_box,
            tabbed_pane1,
            tabbed_pane3,
            tabbed_pane2,
            tabbed_pane4,
            tab_scroll_check_box,
            tab_count_spinner,
            custom_tabs_check_box,
            html_tabs_check_box,
            multi_line_tabs_check_box,
            tab_placement_field,
            tab_back_foreground_check_box,
            tabs_popup_policy_field,
            tab_icons_check_box,
            tab_icon_size_spinner,
            icon_placement_field,
            scroll_buttons_policy_field,
            tabs_closable_check_box,
            scroll_buttons_placement_field,
            second_tab_closable_check_box,
            tab_area_alignment_field,
            tab_width_mode_field,
            tab_alignment_field,
            tab_rotation_field,
            tab_type_combo_box,
            leading_component_check_box,
            custom_border_check_box,
            tab_area_insets_check_box,
            trailing_component_check_box,
            has_full_border_check_box,
            smaller_tab_height_check_box,
            minimum_tab_width_check_box,
            hide_content_separator_check_box,
            smaller_insets_check_box,
            maximum_tab_width_check_box,
            show_tab_separators_check_box,
            second_tab_wider_check_box,
            hide_tab_area_with_one_tab_check_box,
            custom_wheel_scrolling_check_box,
            context_menu_check_box,
            tab_enable_disable_check_box,
        }
    }
}

pub struct FlatContainerTest {
    form: Form,
}

impl Deref for FlatContainerTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatContainerTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [continuous_layout_check_box] => continuous_layout_changed);
        connect!(self, on_action, [one_touch_buttons_placement_field] => one_touch_buttons_placement_changed);
        connect!(self, on_action, [show_only_one_check_box] => show_only_one);
        connect!(self, on_action, [tab_scroll_check_box] => tab_scroll_changed);
        connect!(self, on_change, [tab_count_spinner] => tab_count_changed);
        connect!(self, on_action, [custom_tabs_check_box] => custom_tabs_changed);
        connect!(self, on_action, [html_tabs_check_box, multi_line_tabs_check_box] => html_tabs_changed);
        connect!(self, on_action, [tab_placement_field] => tab_placement_changed);
        connect!(self, on_action, [tab_back_foreground_check_box] => tab_back_foreground_changed);
        connect!(self, on_action, [tab_enable_disable_check_box] => tab_enable_disable_changed);
        connect!(self, on_action, [tabs_popup_policy_field] => tabs_popup_policy_changed);
        connect!(self, on_action, [tab_icons_check_box] => tab_icons_changed);
        connect!(self, on_change, [tab_icon_size_spinner] => tab_icons_changed);
        connect!(self, on_action, [icon_placement_field] => icon_placement_changed);
        connect!(self, on_action, [scroll_buttons_policy_field] => scroll_buttons_policy_changed);
        connect!(self, on_action, [tabs_closable_check_box] => tabs_closable_changed);
        connect!(self, on_action, [scroll_buttons_placement_field] => scroll_buttons_placement_changed);
        connect!(self, on_action, [second_tab_closable_check_box] => second_tab_closable_changed);
        connect!(self, on_action, [tab_area_alignment_field] => tab_area_alignment_changed);
        connect!(self, on_action, [tab_width_mode_field] => tab_width_mode_changed);
        connect!(self, on_action, [tab_alignment_field] => tab_alignment_changed);
        connect!(self, on_action, [tab_rotation_field] => tab_rotation_changed);
        connect!(self, on_action, [tab_type_combo_box] => tab_type_changed);
        connect!(self, on_action, [leading_component_check_box] => leading_component_changed);
        connect!(self, on_action, [custom_border_check_box] => custom_border_changed);
        connect!(self, on_action, [tab_area_insets_check_box] => tab_area_insets_changed);
        connect!(self, on_action, [trailing_component_check_box] => trailing_component_changed);
        connect!(self, on_action, [has_full_border_check_box] => has_full_border_changed);
        connect!(self, on_action, [smaller_tab_height_check_box] => smaller_tab_height_changed);
        connect!(self, on_action, [minimum_tab_width_check_box] => minimum_tab_width_changed);
        connect!(self, on_action, [hide_content_separator_check_box] => hide_content_separator_changed);
        connect!(self, on_action, [smaller_insets_check_box] => smaller_insets_changed);
        connect!(self, on_action, [maximum_tab_width_check_box] => maximum_tab_width_changed);
        connect!(self, on_action, [show_tab_separators_check_box] => show_tab_separators_changed);
        connect!(self, on_action, [second_tab_wider_check_box] => second_tab_wider_changed);
        connect!(self, on_action, [hide_tab_area_with_one_tab_check_box] => hide_tab_area_with_one_tab_changed);
        connect!(self, on_action, [custom_wheel_scrolling_check_box] => custom_wheel_scrolling_changed);
        connect!(self, on_action, [context_menu_check_box] => context_menu_changed);
    }
}

impl FlatContainerTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.use_apply_component_orientation.set(true);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatContainerTest> {
        let t = Rc::new(FlatContainerTest { form: Form::new(test_panel()) });
        t.connect();
        for (selector, values) in [
            (t.one_touch_buttons_placement_field, &["leading", "center", "trailing"] as &[&str]),
            (t.tab_type_combo_box, &["underlined", "card"]),
            (t.tab_placement_field, &["top", "bottom", "left", "right"]),
            (t.icon_placement_field, &["leading", "trailing", "top", "bottom"]),
            (t.tabs_popup_policy_field, &["never", "asNeeded"]),
            (t.scroll_buttons_policy_field, &["never", "asNeeded", "asNeededSingle"]),
            (t.scroll_buttons_placement_field, &["both", "trailing"]),
            (t.tab_area_alignment_field, &["leading", "trailing", "center", "fill"]),
            (t.tab_alignment_field, &["leading", "trailing", "center"]),
            (t.tab_width_mode_field, &["preferred", "equal", "compact", "iconOnly"]),
            (t.tab_rotation_field, &["none", "auto", "left", "right"]),
        ] {
            init_enum_selector(selector, values, true);
        }
        t.tab_count_changed();
        t.tabs_closable_check_box.set_selected(true);
        t.tabs_closable_changed();
        t.put_property(TABBED_PANE_TAB_CLOSE_TOOLTIPTEXT, "Close");
        t.tab_scroll_check_box.set_selected(true);
        t.tab_scroll_changed();

        for p in t.all_tabbed_panes() {
            let this = Rc::downgrade(&t);
            flatlaf::ui::add_event_handler(p, Rc::new(move |p, e| this.upgrade().is_some_and(|this| this.handle_event(p, e))));
        }
        t
    }
    fn all_tabbed_panes(&self) -> [Component; 4] {
        [self.tabbed_pane1, self.tabbed_pane2, self.tabbed_pane3, self.tabbed_pane4]
    }
    fn put_property(&self, key: &str, value: impl Into<Value>) {
        let value = value.into();
        self.all_tabbed_panes().iter().for_each(|p| p.put_client_property(key, value.clone()));
    }
    fn put_enum_property(&self, key: &str, selector: Component) {
        self.put_property(key, selected_enum_button(selector).map_or(Value::Null, |s| Value::str(&s)));
    }
    /// Custom wheel scrolling and context menu.
    fn handle_event(&self, p: Component, e: &Event) -> bool {
        match e {
            Event::Wheel(e) if self.custom_wheel_scrolling_check_box.is_selected() => {
                p.perform_action(if e.delta_y < 0.0 { "scrollTabsBackwardAction" } else { "scrollTabsForwardAction" });
                true
            }
            Event::Mouse(e) if self.context_menu_check_box.is_selected() && e.popup_trigger && p.tab_at(e.x, e.y).is_some() => {
                let menu = Component::new_popup_menu();
                for i in 1..=3 {
                    menu.add(Component::menu_item(&format!("item {i}")));
                }
                menu.show_popup(p, e.x, e.y);
                true
            }
            _ => false,
        }
    }

    //---- split panes ----

    fn split_panes(&self) -> [Component; 3] {
        [self.split_pane1, self.split_pane2, self.split_pane3]
    }
    fn continuous_layout_changed(&self) {
        let continuous = self.continuous_layout_check_box.is_selected();
        self.split_panes().iter().for_each(|s| s.set_prop("continuousLayout", continuous));
    }
    fn one_touch_buttons_placement_changed(&self) {
        let style = selected_enum_button(self.one_touch_buttons_placement_field).map(|p| Value::str(&format!("oneTouchButtonsPlacement: {p}")));
        self.split_panes().iter().for_each(|s| s.put_client_property(STYLE, style.clone().unwrap_or(Value::Null)));
    }

    //---- tabbed panes ----

    fn show_only_one(&self) {
        let show_only_one = self.show_only_one_check_box.is_selected();
        for p in [self.tabbed_pane2, self.tabbed_pane3, self.tabbed_pane4] {
            p.set_visible(!show_only_one);
        }
        self.tabbed_pane1.set_layout_constraints(Some(Value::str(if show_only_one { "cell 0 3 2 2" } else { "cell 0 3" })));
    }
    fn tab_scroll_changed(&self) {
        let scroll = self.tab_scroll_check_box.is_selected();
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
    fn hide_content_separator_changed(&self) {
        self.put_property(TABBED_PANE_SHOW_CONTENT_SEPARATOR, self.hide_content_separator_check_box.is_selected().then_some(false));
    }
    fn hide_tab_area_with_one_tab_changed(&self) {
        self.put_property(TABBED_PANE_HIDE_TAB_AREA_WITH_ONE_TAB, self.hide_tab_area_with_one_tab_check_box.is_selected().then_some(true));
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
        let show = self.tab_icons_check_box.is_selected();
        self.tab_icon_size_spinner.set_enabled(show);
        self.icon_placement_field.set_enabled(show);
    }
    fn set_tab_icons(&self) {
        let size = self.tab_icon_size_spinner.spinner_value();
        let icon = self.tab_icons_check_box.is_selected().then(|| test_icon(&format!("test{}.png", size.as_str().unwrap_or("16")))).flatten();
        self.all_tabbed_panes().iter().for_each(|p| set_icons(*p, icon.clone()));
    }
    fn icon_placement_changed(&self) {
        let placement = selected_enum_button(self.icon_placement_field).map(|p| match p.as_str() {
            "leading" => LEADING,
            "trailing" => TRAILING,
            "top" => TOP,
            _ => BOTTOM,
        });
        self.put_property(TABBED_PANE_TAB_ICON_PLACEMENT, placement);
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
            for (index, title) in [
                (0, format!("{s}1")),
                (2, if html { "<html>Disa<b>bl</b>ed</html>" } else { "Disabled" }.to_string()),
                (3, format!("{s}4")),
            ] {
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
    fn tabs_popup_policy_changed(&self) {
        self.put_enum_property(TABBED_PANE_TABS_POPUP_POLICY, self.tabs_popup_policy_field);
    }
    fn scroll_buttons_policy_changed(&self) {
        self.put_enum_property(TABBED_PANE_SCROLL_BUTTONS_POLICY, self.scroll_buttons_policy_field);
    }
    fn scroll_buttons_placement_changed(&self) {
        self.put_enum_property(TABBED_PANE_SCROLL_BUTTONS_PLACEMENT, self.scroll_buttons_placement_field);
    }
    fn tab_area_alignment_changed(&self) {
        self.put_enum_property(TABBED_PANE_TAB_AREA_ALIGNMENT, self.tab_area_alignment_field);
    }
    fn tab_alignment_changed(&self) {
        self.put_enum_property(TABBED_PANE_TAB_ALIGNMENT, self.tab_alignment_field);
    }
    fn tab_width_mode_changed(&self) {
        self.put_enum_property(TABBED_PANE_TAB_WIDTH_MODE, self.tab_width_mode_field);
    }
    fn tab_rotation_changed(&self) {
        self.put_enum_property(TABBED_PANE_TAB_ROTATION, self.tab_rotation_field);
    }
    fn tab_type_changed(&self) {
        self.put_enum_property(TABBED_PANE_TAB_TYPE, self.tab_type_combo_box);
    }
    fn tab_back_foreground_changed(&self) {
        let color = self.tab_back_foreground_check_box.is_selected().then_some(Color::RED);
        self.all_tabbed_panes().iter().for_each(|p| set_colors(*p, color));
    }
    fn tab_enable_disable_changed(&self) {
        for p in self.all_tabbed_panes() {
            (0..p.tab_count()).for_each(|i| p.set_tab_enabled_at(i, !p.is_tab_enabled_at(i)));
        }
    }
    fn leading_component_changed(&self) {
        self.set_tab_area_component(self.leading_component_check_box, TABBED_PANE_LEADING_COMPONENT, "L", Color::CYAN, 4);
    }
    fn trailing_component_changed(&self) {
        self.set_tab_area_component(self.trailing_component_check_box, TABBED_PANE_TRAILING_COMPONENT, "Trailing", Color::ORANGE, 12);
    }
    fn set_tab_area_component(&self, check_box: Component, key: &str, text: &str, color: Color, gap: i32) {
        for p in self.all_tabbed_panes() {
            let c = check_box.is_selected().then(|| {
                let c = Component::label(text);
                c.set_opaque(true);
                c.set_background(Some(color));
                c.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(gap, gap, gap, gap)))));
                c
            });
            p.put_client_property(key, c.map_or(Value::Null, |c| Value::Object(Rc::new(c))));
        }
    }
    fn tabs_closable_changed(&self) {
        let closable = self.tabs_closable_check_box.is_selected();
        self.put_property(TABBED_PANE_TAB_CLOSABLE, closable);
        if !closable {
            return;
        }
        for p in self.all_tabbed_panes() {
            p.set_tab_close_callback(|p, index| {
                let title = p.tab_title_at(index).unwrap_or_default();
                let modifiers = input::current_modifiers_text();
                p.remove_tab(index);
                show_message_dialog(p.window(), format!("Closed tab '{title}'.\n\n(modifiers: {modifiers})"), Some("Tab Closed"), PLAIN_MESSAGE);
            });
        }
    }
    /// Sets a client property of the content of the second tab.
    fn put_second_tab_property(&self, key: &str, value: impl Into<Value>) {
        let value = value.into();
        for c in self.all_tabbed_panes().iter().filter_map(|p| p.tab(1)?.component) {
            c.put_client_property(key, value.clone());
        }
    }
    fn second_tab_closable_changed(&self) {
        self.put_second_tab_property(TABBED_PANE_TAB_CLOSABLE, match self.second_tab_closable_check_box.state() {
            State::Selected => Some(true),
            State::Unselected => Some(false),
            State::Indeterminate => None,
        });
    }
    fn second_tab_wider_changed(&self) {
        self.put_second_tab_property(TABBED_PANE_TAB_INSETS, self.second_tab_wider_check_box.is_selected().then(|| Insets::new(4, 20, 4, 20)));
    }
    fn tab_area_insets_changed(&self) {
        self.put_property(TABBED_PANE_TAB_AREA_INSETS, self.tab_area_insets_check_box.is_selected().then(|| Insets::new(5, 5, 10, 10)));
    }
    fn smaller_tab_height_changed(&self) {
        self.put_property(TABBED_PANE_TAB_HEIGHT, self.smaller_tab_height_check_box.is_selected().then_some(26));
    }
    fn smaller_insets_changed(&self) {
        self.put_property(TABBED_PANE_TAB_INSETS, self.smaller_insets_check_box.is_selected().then(|| Insets::new(2, 2, 2, 2)));
    }
    fn minimum_tab_width_changed(&self) {
        self.put_property(TABBED_PANE_MINIMUM_TAB_WIDTH, self.minimum_tab_width_check_box.is_selected().then_some(100));
    }
    fn maximum_tab_width_changed(&self) {
        self.put_property(TABBED_PANE_MAXIMUM_TAB_WIDTH, self.maximum_tab_width_check_box.is_selected().then_some(60));
    }
    // these check boxes are used when the event occurs
    fn custom_wheel_scrolling_changed(&self) {}
    fn context_menu_changed(&self) {}
}

pub(super) fn add_tab(p: Component, index: usize) {
    let centered = |text: &str| {
        let label = Component::label(text);
        label.set_prop("horizontalAlignment", CENTER);
        label
    };
    let content = |text: &str| {
        let tab = Component::panel(BorderLayout::new(0, 0));
        tab.add_to(centered(text), BORDER_CENTER);
        tab
    };
    match index {
        0 => p.insert_tab(0, Tab::new("Tab 1", panel1()).tooltip("First tab.")),
        1 => {
            let tab = panel2();
            tab.set_border(Some(Rc::new(LineBorder::new(Color::MAGENTA, 1))));
            tab.put_client_property(TABBED_PANE_TAB_CLOSE_TOOLTIPTEXT, "Close Second Tab");
            p.insert_tab(1, Tab::new("Second Tab", tab).tooltip("This is the second tab."));
        }
        2 => {
            let tab = content("tab content 3");
            tab.put_client_property(TABBED_PANE_TAB_CLOSE_TOOLTIPTEXT, "Close Disabled tab");
            p.insert_tab(2, Tab::new("Disabled", tab).tooltip("Disabled tab."));
            p.set_tab_enabled_at(2, false);
        }
        3 => p.add_tab("Tab 4", centered("non-opaque content")),
        4 => {
            let label = centered("random background content");
            let state = Cell::new(1u32);
            label.set_painter(move |g, c| {
                state.set(state.get().wrapping_mul(1664525).wrapping_add(1013904223));
                g.set_color(Color::from_rgb_u32(state.get() >> 8));
                g.fill_rect(0, 0, c.width(), c.height());
                c.paint_ui(g);
            });
            p.add_tab("Tab 5", label);
        }
        _ => p.add_tab(&format!("Tab {}", index + 1), content(&format!("tab content {}", index + 1))),
    }
}

/// Sets the icon of all tabs.
pub(super) fn set_icons(p: Component, icon: Option<Rc<dyn Icon>>) {
    let scaled = icon.as_ref().map(|i| match i.as_any().downcast_ref::<ImageIcon>() {
        Some(image) => Rc::new(ScaledImageIcon::new(image)) as Rc<dyn Icon>,
        None => i.clone(),
    });
    let disabled = icon.and_then(|i| disabled_icon(p, i));
    for i in 0..p.tab_count() {
        p.set_tab_icon_at(i, scaled.clone());
        p.set_tab_disabled_icon_at(i, disabled.clone());
    }
}

/// Uses components for some tabs.
pub(super) fn set_custom_tabs(p: Component, custom: bool) {
    let creators: [(usize, fn(&str) -> Component); 3] = [(1, |t| Component::button(t)), (3, custom_tab), (5, |t| Component::check_box(t))];
    for (index, create) in creators {
        if index < p.tab_count() {
            p.set_tab_component_at(index, custom.then(|| create(&p.tab_title_at(index).unwrap_or_default())));
        }
    }
}

pub(super) fn set_colors(p: Component, color: Option<Color>) {
    if p.tab_count() > 0 {
        p.set_tab_background_at(0, color);
    }
    if p.tab_count() > 1 {
        p.set_tab_foreground_at(1, color);
    }
}

fn custom_tab(title: &str) -> Component {
    let close_button = Component::button("");
    close_button.set_icon(ui_manager::get_icon("InternalFrame.closeIcon"));
    close_button.set_prop("contentAreaFilled", false);
    close_button.set_border(None);
    let tab = Component::panel(BorderLayout::new(5, 0));
    tab.set_opaque(false);
    tab.add_to(close_button, EAST);
    tab.add_to(Component::label(title), BORDER_CENTER);
    tab
}

fn panel1() -> Component {
    let p = Component::panel(MigLayout::new("hidemode 3,align center center", "[fill][fill][fill]", "[fill]"));
    p.add_to(Component::label("text"), "cell 0 0");
    p.add_to(Component::text_field("some text", 0), "cell 1 0");
    p.add_to(Component::button("..."), "cell 2 0");
    p
}
fn panel2() -> Component {
    let p = Component::panel(MigLayout::new("insets 0,hidemode 3,align center center", "[fill][fill]", "[fill]"));
    p.add_to(Component::text_field("more text", 0), "cell 0 0");
    p.add_to(Component::button("..."), "cell 1 0");
    p
}

#[derive(Debug)]
pub(super) struct MatteBorder {
    pub insets: Insets,
    pub color: Color,
}

impl Border for MatteBorder {
    fn border_insets(&self, _c: Component) -> Insets {
        self.insets
    }
    fn paint_border(&self, _c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        let i = self.insets;
        g.set_color(self.color);
        g.fill_rect(x, y, width, i.top);
        g.fill_rect(x, y + height - i.bottom, width, i.bottom);
        g.fill_rect(x, y + i.top, i.left, height - i.top - i.bottom);
        g.fill_rect(x + width - i.right, y + i.top, i.right, height - i.top - i.bottom);
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
