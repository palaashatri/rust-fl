use flatlaf::icons::FlatTabbedPaneCloseIcon;
use flatlaf::swing::input;

use crate::prelude::*;
use crate::scrollable_panel::ScrollablePanel;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub tab_placement_tool_bar: Component,
    pub top_placement_button: Component,
    pub bottom_placement_button: Component,
    pub left_placement_button: Component,
    pub right_placement_button: Component,
    pub scroll_button: Component,
    pub border_button: Component,
    pub tab_placement_tabbed_pane: Component,
    pub tab_layout_tool_bar: Component,
    pub scroll_tab_layout_button: Component,
    pub wrap_tab_layout_button: Component,
    pub scroll_layout_note_label: Component,
    pub wrap_layout_note_label: Component,
    pub scroll_layout_tabbed_pane: Component,
    pub wrap_layout_tabbed_pane: Component,
    pub closable_tabs_tool_bar: Component,
    pub square_close_button: Component,
    pub circle_close_button: Component,
    pub red_cross_close_button: Component,
    pub closable_tabs_tabbed_pane: Component,
    pub tab_area_components_tool_bar: Component,
    pub leading_component_button: Component,
    pub trailing_component_button: Component,
    pub custom_components_tabbed_pane: Component,
    pub icon_top_tabbed_pane: Component,
    pub icon_bottom_tabbed_pane: Component,
    pub icon_leading_tabbed_pane: Component,
    pub icon_trailing_tabbed_pane: Component,
    pub align_leading_tabbed_pane: Component,
    pub align_center_tabbed_pane: Component,
    pub align_trailing_tabbed_pane: Component,
    pub align_fill_tabbed_pane: Component,
    pub width_preferred_tabbed_pane: Component,
    pub width_equal_tabbed_pane: Component,
    pub width_compact_tabbed_pane: Component,
    pub width_icon_only_tabbed_pane: Component,
    pub minimum_tab_width_tabbed_pane: Component,
    pub maximum_tab_width_tabbed_pane: Component,
    pub panel5: Component,
    pub tab_align_leading_tabbed_pane: Component,
    pub tab_align_vertical_tabbed_pane: Component,
    pub tab_align_center_tabbed_pane: Component,
    pub tab_align_trailing_tabbed_pane: Component,
    pub separator2: Component,
    pub scroll_buttons_policy_label: Component,
    pub scroll_buttons_policy_tool_bar: Component,
    pub scroll_as_needed_single_button: Component,
    pub scroll_as_needed_button: Component,
    pub scroll_never_button: Component,
    pub tabs_popup_policy_label: Component,
    pub tabs_popup_policy_tool_bar: Component,
    pub popup_as_needed_button: Component,
    pub popup_never_button: Component,
    pub show_tab_separators_check_box: Component,
    pub scroll_buttons_placement_label: Component,
    pub scroll_buttons_placement_tool_bar: Component,
    pub scroll_both_button: Component,
    pub scroll_trailing_button: Component,
    pub tab_type_label: Component,
    pub tab_type_tool_bar: Component,
    pub underlined_tab_type_button: Component,
    pub card_tab_type_button: Component,
    pub tab_rotation_label: Component,
    pub tab_rotation_tool_bar: Component,
    pub rotation_none_button: Component,
    pub rotation_auto_button: Component,
    pub rotation_left_button: Component,
    pub rotation_right_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let tabs_scroll_pane = Component::new(Kind::ScrollPane);
        let panel6 = ScrollablePanel::new();
        let panel1 = Component::panel(FlowLayout::centered());
        let tab_placement_label = Component::label("");
        let tab_placement_tool_bar = Component::tool_bar(HORIZONTAL);
        let top_placement_button = Component::toggle_button("");
        let bottom_placement_button = Component::toggle_button("");
        let left_placement_button = Component::toggle_button("");
        let right_placement_button = Component::toggle_button("");
        let scroll_button = Component::toggle_button("");
        let border_button = Component::toggle_button("");
        let tab_placement_tabbed_pane = Component::tabbed_pane();
        let tab_layout_label = Component::label("");
        let tab_layout_tool_bar = Component::tool_bar(HORIZONTAL);
        let scroll_tab_layout_button = Component::toggle_button("");
        let wrap_tab_layout_button = Component::toggle_button("");
        let scroll_layout_note_label = Component::label("");
        let wrap_layout_note_label = Component::label("");
        let scroll_layout_tabbed_pane = Component::tabbed_pane();
        let wrap_layout_tabbed_pane = Component::tabbed_pane();
        let closable_tabs_label = Component::label("");
        let closable_tabs_tool_bar = Component::tool_bar(HORIZONTAL);
        let square_close_button = Component::toggle_button("");
        let circle_close_button = Component::toggle_button("");
        let red_cross_close_button = Component::toggle_button("");
        let closable_tabs_tabbed_pane = Component::tabbed_pane();
        let tab_area_components_label = Component::label("");
        let tab_area_components_tool_bar = Component::tool_bar(HORIZONTAL);
        let leading_component_button = Component::toggle_button("");
        let trailing_component_button = Component::toggle_button("");
        let custom_components_tabbed_pane = Component::tabbed_pane();
        let panel2 = Component::panel(FlowLayout::centered());
        let tab_icon_placement_label = Component::label("");
        let tab_icon_placement_node_label = Component::label("");
        let icon_top_tabbed_pane = Component::tabbed_pane();
        let icon_bottom_tabbed_pane = Component::tabbed_pane();
        let icon_leading_tabbed_pane = Component::tabbed_pane();
        let icon_trailing_tabbed_pane = Component::tabbed_pane();
        let tab_area_alignment_label = Component::label("");
        let tab_area_alignment_note_label = Component::label("");
        let align_leading_tabbed_pane = Component::tabbed_pane();
        let align_center_tabbed_pane = Component::tabbed_pane();
        let align_trailing_tabbed_pane = Component::tabbed_pane();
        let align_fill_tabbed_pane = Component::tabbed_pane();
        let panel3 = Component::panel(FlowLayout::centered());
        let tab_width_mode_label = Component::label("");
        let tab_width_mode_note_label = Component::label("");
        let width_preferred_tabbed_pane = Component::tabbed_pane();
        let width_equal_tabbed_pane = Component::tabbed_pane();
        let width_compact_tabbed_pane = Component::tabbed_pane();
        let width_icon_only_tabbed_pane = Component::tabbed_pane();
        let min_max_tab_width_label = Component::label("");
        let minimum_tab_width_tabbed_pane = Component::tabbed_pane();
        let maximum_tab_width_tabbed_pane = Component::tabbed_pane();
        let tab_alignment_label = Component::label("");
        let panel5 = Component::panel(FlowLayout::centered());
        let tab_alignment_note_label = Component::label("");
        let tab_alignment_note_label2 = Component::label("");
        let tab_align_leading_tabbed_pane = Component::tabbed_pane();
        let tab_align_vertical_tabbed_pane = Component::tabbed_pane();
        let tab_align_center_tabbed_pane = Component::tabbed_pane();
        let tab_align_trailing_tabbed_pane = Component::tabbed_pane();
        let separator2 = Component::separator(HORIZONTAL);
        let panel4 = Component::panel(FlowLayout::centered());
        let scroll_buttons_policy_label = Component::label("");
        let scroll_buttons_policy_tool_bar = Component::tool_bar(HORIZONTAL);
        let scroll_as_needed_single_button = Component::toggle_button("");
        let scroll_as_needed_button = Component::toggle_button("");
        let scroll_never_button = Component::toggle_button("");
        let tabs_popup_policy_label = Component::label("");
        let tabs_popup_policy_tool_bar = Component::tool_bar(HORIZONTAL);
        let popup_as_needed_button = Component::toggle_button("");
        let popup_never_button = Component::toggle_button("");
        let show_tab_separators_check_box = Component::check_box("");
        let scroll_buttons_placement_label = Component::label("");
        let scroll_buttons_placement_tool_bar = Component::tool_bar(HORIZONTAL);
        let scroll_both_button = Component::toggle_button("");
        let scroll_trailing_button = Component::toggle_button("");
        let tab_type_label = Component::label("");
        let tab_type_tool_bar = Component::tool_bar(HORIZONTAL);
        let underlined_tab_type_button = Component::toggle_button("");
        let card_tab_type_button = Component::toggle_button("");
        let tab_rotation_label = Component::label("");
        let tab_rotation_tool_bar = Component::tool_bar(HORIZONTAL);
        let rotation_none_button = Component::toggle_button("");
        let rotation_auto_button = Component::toggle_button("");
        let rotation_left_button = Component::toggle_button("");
        let rotation_right_button = Component::toggle_button("");
        this.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[grow,fill]",
            "[grow,fill]0[]0[]",
        )));
        tabs_scroll_pane.set_border(empty_border());
        panel6.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[grow,fill]para[fill]para[fill]",
            "[grow,fill]",
        )));
        panel1.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[grow,fill]",
            "[][fill]para[]0[][]para[][]para[][]",
        )));
        tab_placement_label.set_text("Tab placement");
        tab_placement_label.put_client_property(STYLE_CLASS, "h3");
        panel1.add_to(tab_placement_label, "cell 0 0");
        tab_placement_tool_bar.set_floatable(false);
        tab_placement_tool_bar.set_border(empty_border());
        top_placement_button.set_text("top");
        top_placement_button.set_selected(true);
        top_placement_button.put_client_property(STYLE_CLASS, "small");
        tab_placement_tool_bar.add(top_placement_button);
        bottom_placement_button.set_text("bottom");
        bottom_placement_button.put_client_property(STYLE_CLASS, "small");
        tab_placement_tool_bar.add(bottom_placement_button);
        left_placement_button.set_text("left");
        left_placement_button.put_client_property(STYLE_CLASS, "small");
        tab_placement_tool_bar.add(left_placement_button);
        right_placement_button.set_text("right");
        right_placement_button.put_client_property(STYLE_CLASS, "small");
        tab_placement_tool_bar.add(right_placement_button);
        tab_placement_tool_bar.add_separator();
        scroll_button.set_text("scroll");
        scroll_button.put_client_property(STYLE_CLASS, "small");
        tab_placement_tool_bar.add(scroll_button);
        border_button.set_text("border");
        border_button.put_client_property(STYLE_CLASS, "small");
        tab_placement_tool_bar.add(border_button);
        panel1.add_to(tab_placement_tool_bar, "cell 0 0,alignx right,growx 0");
        panel1.add_to(tab_placement_tabbed_pane, "cell 0 1,width 300:300,height 100:100");
        tab_layout_label.set_text("Tab layout");
        tab_layout_label.put_client_property(STYLE_CLASS, "h3");
        panel1.add_to(tab_layout_label, "cell 0 2");
        tab_layout_tool_bar.set_floatable(false);
        tab_layout_tool_bar.set_border(empty_border());
        scroll_tab_layout_button.set_text("scroll");
        scroll_tab_layout_button.set_selected(true);
        scroll_tab_layout_button.put_client_property(STYLE_CLASS, "small");
        tab_layout_tool_bar.add(scroll_tab_layout_button);
        wrap_tab_layout_button.set_text("wrap");
        wrap_tab_layout_button.put_client_property(STYLE_CLASS, "small");
        tab_layout_tool_bar.add(wrap_tab_layout_button);
        panel1.add_to(tab_layout_tool_bar, "cell 0 2,alignx right,growx 0");
        scroll_layout_note_label.set_text("(use mouse wheel to scroll; arrow button shows hidden tabs)");
        scroll_layout_note_label.set_enabled(false);
        scroll_layout_note_label.put_client_property(STYLE_CLASS, "small");
        panel1.add_to(scroll_layout_note_label, "cell 0 3");
        wrap_layout_note_label.set_text("(probably better to use scroll layout?)");
        wrap_layout_note_label.set_enabled(false);
        wrap_layout_note_label.put_client_property(STYLE_CLASS, "small");
        panel1.add_to(wrap_layout_note_label, "cell 0 3");
        panel1.add_to(scroll_layout_tabbed_pane, "cell 0 4");
        panel1.add_to(wrap_layout_tabbed_pane, "cell 0 4,width 100:100,height pref*2px");
        closable_tabs_label.set_text("Closable tabs");
        closable_tabs_label.put_client_property(STYLE_CLASS, "h3");
        panel1.add_to(closable_tabs_label, "cell 0 5");
        closable_tabs_tool_bar.set_floatable(false);
        closable_tabs_tool_bar.set_border(empty_border());
        square_close_button.set_text("square");
        square_close_button.set_selected(true);
        square_close_button.put_client_property(STYLE_CLASS, "small");
        closable_tabs_tool_bar.add(square_close_button);
        circle_close_button.set_text("circle");
        circle_close_button.put_client_property(STYLE_CLASS, "small");
        closable_tabs_tool_bar.add(circle_close_button);
        red_cross_close_button.set_text("red cross");
        red_cross_close_button.put_client_property(STYLE_CLASS, "small");
        closable_tabs_tool_bar.add(red_cross_close_button);
        panel1.add_to(closable_tabs_tool_bar, "cell 0 5,alignx right,growx 0");
        panel1.add_to(closable_tabs_tabbed_pane, "cell 0 6");
        tab_area_components_label.set_text("Custom tab area components");
        tab_area_components_label.put_client_property(STYLE_CLASS, "h3");
        panel1.add_to(tab_area_components_label, "cell 0 7");
        tab_area_components_tool_bar.set_floatable(false);
        tab_area_components_tool_bar.set_border(empty_border());
        leading_component_button.set_text("leading");
        leading_component_button.set_selected(true);
        leading_component_button.put_client_property(STYLE_CLASS, "small");
        tab_area_components_tool_bar.add(leading_component_button);
        trailing_component_button.set_text("trailing");
        trailing_component_button.set_selected(true);
        trailing_component_button.put_client_property(STYLE_CLASS, "small");
        tab_area_components_tool_bar.add(trailing_component_button);
        panel1.add_to(tab_area_components_tool_bar, "cell 0 7,alignx right,growx 0");
        panel1.add_to(custom_components_tabbed_pane, "cell 0 8");
        panel6.add_to(panel1, "cell 0 0");
        panel2.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[grow,fill]",
            "[]0[][fill][center][center][center]para[center]0[][center][center][center][]",
        )));
        tab_icon_placement_label.set_text("Tab icon placement");
        tab_icon_placement_label.put_client_property(STYLE_CLASS, "h3");
        panel2.add_to(tab_icon_placement_label, "cell 0 0");
        tab_icon_placement_node_label.set_text("(top/bottom/leading/trailing)");
        tab_icon_placement_node_label.set_enabled(false);
        tab_icon_placement_node_label.put_client_property(STYLE_CLASS, "small");
        panel2.add_to(tab_icon_placement_node_label, "cell 0 1");
        panel2.add_to(icon_top_tabbed_pane, "cell 0 2");
        panel2.add_to(icon_bottom_tabbed_pane, "cell 0 3");
        panel2.add_to(icon_leading_tabbed_pane, "cell 0 4");
        panel2.add_to(icon_trailing_tabbed_pane, "cell 0 5");
        tab_area_alignment_label.set_text("Tab area alignment");
        tab_area_alignment_label.put_client_property(STYLE_CLASS, "h3");
        panel2.add_to(tab_area_alignment_label, "cell 0 6");
        tab_area_alignment_note_label.set_text("(leading/center/trailing/fill)");
        tab_area_alignment_note_label.set_enabled(false);
        tab_area_alignment_note_label.put_client_property(STYLE_CLASS, "small");
        panel2.add_to(tab_area_alignment_note_label, "cell 0 7");
        panel2.add_to(align_leading_tabbed_pane, "cell 0 8");
        panel2.add_to(align_center_tabbed_pane, "cell 0 9");
        panel2.add_to(align_trailing_tabbed_pane, "cell 0 10");
        panel2.add_to(align_fill_tabbed_pane, "cell 0 11");
        panel6.add_to(panel2, "cell 1 0,growy");
        panel3.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[grow,fill]",
            "[]0[][][][][]para[][][]para[]0[]",
        )));
        tab_width_mode_label.set_text("Tab width mode");
        tab_width_mode_label.put_client_property(STYLE_CLASS, "h3");
        panel3.add_to(tab_width_mode_label, "cell 0 0");
        tab_width_mode_note_label.set_text("(preferred/equal/compact/iconOnly)");
        tab_width_mode_note_label.set_enabled(false);
        tab_width_mode_note_label.put_client_property(STYLE_CLASS, "small");
        panel3.add_to(tab_width_mode_note_label, "cell 0 1");
        width_preferred_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel3.add_to(width_preferred_tabbed_pane, "cell 0 2");
        width_equal_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel3.add_to(width_equal_tabbed_pane, "cell 0 3");
        width_compact_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel3.add_to(width_compact_tabbed_pane, "cell 0 4");
        width_icon_only_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel3.add_to(width_icon_only_tabbed_pane, "cell 0 5");
        min_max_tab_width_label.set_text("Minimum/maximum tab width");
        min_max_tab_width_label.put_client_property(STYLE_CLASS, "h3");
        panel3.add_to(min_max_tab_width_label, "cell 0 6");
        minimum_tab_width_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel3.add_to(minimum_tab_width_tabbed_pane, "cell 0 7");
        maximum_tab_width_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel3.add_to(maximum_tab_width_tabbed_pane, "cell 0 8");
        tab_alignment_label.set_text("Tab title alignment");
        tab_alignment_label.put_client_property(STYLE_CLASS, "h3");
        panel3.add_to(tab_alignment_label, "cell 0 9");
        panel5.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[grow,fill]para[fill]",
            "[][][][][]",
        )));
        tab_alignment_note_label.set_text("(leading/center/trailing)");
        tab_alignment_note_label.set_enabled(false);
        tab_alignment_note_label.put_client_property(STYLE_CLASS, "small");
        panel5.add_to(tab_alignment_note_label, "cell 0 0");
        tab_alignment_note_label2.set_text("(trailing)");
        tab_alignment_note_label2.set_enabled(false);
        tab_alignment_note_label2.put_client_property(STYLE_CLASS, "small");
        panel5.add_to(tab_alignment_note_label2, "cell 1 0,alignx right,growx 0");
        tab_align_leading_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel5.add_to(tab_align_leading_tabbed_pane, "cell 0 1");
        tab_align_vertical_tabbed_pane.set_tab_placement(LEFT);
        tab_align_vertical_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel5.add_to(tab_align_vertical_tabbed_pane, "cell 1 1 1 4,growy");
        tab_align_center_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel5.add_to(tab_align_center_tabbed_pane, "cell 0 2");
        tab_align_trailing_tabbed_pane.put_client_property(TABBED_PANE_TAB_HEIGHT, 28);
        panel5.add_to(tab_align_trailing_tabbed_pane, "cell 0 3");
        panel3.add_to(panel5, "cell 0 10");
        panel6.add_to(panel3, "cell 2 0");
        tabs_scroll_pane.set_viewport_view(Some(panel6));
        this.add_to(tabs_scroll_pane, "cell 0 0");
        this.add_to(separator2, "cell 0 1");
        panel4.set_layout(Some(MigLayout::new(
            "insets panel,hidemode 3",
            "[][fill]para[fill][fill]para[fill][fill]",
            "[][center]",
        )));
        scroll_buttons_policy_label.set_text("Scroll buttons policy:");
        panel4.add_to(scroll_buttons_policy_label, "cell 0 0");
        scroll_buttons_policy_tool_bar.set_floatable(false);
        scroll_buttons_policy_tool_bar.set_border(empty_border());
        scroll_as_needed_single_button.set_text("asNeededSingle");
        scroll_as_needed_single_button.set_selected(true);
        scroll_as_needed_single_button.put_client_property(STYLE_CLASS, "small");
        scroll_buttons_policy_tool_bar.add(scroll_as_needed_single_button);
        scroll_as_needed_button.set_text("asNeeded");
        scroll_as_needed_button.put_client_property(STYLE_CLASS, "small");
        scroll_buttons_policy_tool_bar.add(scroll_as_needed_button);
        scroll_never_button.set_text("never");
        scroll_never_button.put_client_property(STYLE_CLASS, "small");
        scroll_buttons_policy_tool_bar.add(scroll_never_button);
        panel4.add_to(scroll_buttons_policy_tool_bar, "cell 1 0");
        tabs_popup_policy_label.set_text("Tabs popup policy:");
        panel4.add_to(tabs_popup_policy_label, "cell 2 0");
        tabs_popup_policy_tool_bar.set_floatable(false);
        tabs_popup_policy_tool_bar.set_border(empty_border());
        popup_as_needed_button.set_text("asNeeded");
        popup_as_needed_button.set_selected(true);
        popup_as_needed_button.put_client_property(STYLE_CLASS, "small");
        tabs_popup_policy_tool_bar.add(popup_as_needed_button);
        popup_never_button.set_text("never");
        popup_never_button.put_client_property(STYLE_CLASS, "small");
        tabs_popup_policy_tool_bar.add(popup_never_button);
        panel4.add_to(tabs_popup_policy_tool_bar, "cell 3 0");
        show_tab_separators_check_box.set_text("Show tab separators");
        panel4.add_to(show_tab_separators_check_box, "cell 4 0 2 1,alignx left,growx 0");
        scroll_buttons_placement_label.set_text("Scroll buttons placement:");
        panel4.add_to(scroll_buttons_placement_label, "cell 0 1");
        scroll_buttons_placement_tool_bar.set_floatable(false);
        scroll_buttons_placement_tool_bar.set_border(empty_border());
        scroll_both_button.set_text("both");
        scroll_both_button.set_selected(true);
        scroll_both_button.put_client_property(STYLE_CLASS, "small");
        scroll_buttons_placement_tool_bar.add(scroll_both_button);
        scroll_trailing_button.set_text("trailing");
        scroll_trailing_button.put_client_property(STYLE_CLASS, "small");
        scroll_buttons_placement_tool_bar.add(scroll_trailing_button);
        panel4.add_to(scroll_buttons_placement_tool_bar, "cell 1 1");
        tab_type_label.set_text("Tab type:");
        panel4.add_to(tab_type_label, "cell 2 1");
        tab_type_tool_bar.set_floatable(false);
        underlined_tab_type_button.set_text("underlined");
        underlined_tab_type_button.set_selected(true);
        underlined_tab_type_button.put_client_property(STYLE_CLASS, "small");
        tab_type_tool_bar.add(underlined_tab_type_button);
        card_tab_type_button.set_text("card");
        card_tab_type_button.put_client_property(STYLE_CLASS, "small");
        tab_type_tool_bar.add(card_tab_type_button);
        panel4.add_to(tab_type_tool_bar, "cell 3 1");
        tab_rotation_label.set_text("Tab rotation:");
        panel4.add_to(tab_rotation_label, "cell 4 1");
        tab_rotation_tool_bar.set_floatable(false);
        tab_rotation_tool_bar.set_border(empty_border());
        rotation_none_button.set_text("none");
        rotation_none_button.set_selected(true);
        rotation_none_button.put_client_property(STYLE_CLASS, "small");
        tab_rotation_tool_bar.add(rotation_none_button);
        rotation_auto_button.set_text("auto");
        rotation_auto_button.put_client_property(STYLE_CLASS, "small");
        tab_rotation_tool_bar.add(rotation_auto_button);
        rotation_left_button.set_text("left");
        rotation_left_button.put_client_property(STYLE_CLASS, "small");
        tab_rotation_tool_bar.add(rotation_left_button);
        rotation_right_button.set_text("right");
        rotation_right_button.put_client_property(STYLE_CLASS, "small");
        tab_rotation_tool_bar.add(rotation_right_button);
        panel4.add_to(tab_rotation_tool_bar, "cell 5 1");
        this.add_to(panel4, "cell 0 2");
        let tab_placement_button_group = ButtonGroup::new();
        tab_placement_button_group.add(top_placement_button);
        tab_placement_button_group.add(bottom_placement_button);
        tab_placement_button_group.add(left_placement_button);
        tab_placement_button_group.add(right_placement_button);
        let tab_layout_button_group = ButtonGroup::new();
        tab_layout_button_group.add(scroll_tab_layout_button);
        tab_layout_button_group.add(wrap_tab_layout_button);
        let closable_tabs_button_group = ButtonGroup::new();
        closable_tabs_button_group.add(square_close_button);
        closable_tabs_button_group.add(circle_close_button);
        closable_tabs_button_group.add(red_cross_close_button);
        let scroll_buttons_policy_button_group = ButtonGroup::new();
        scroll_buttons_policy_button_group.add(scroll_as_needed_single_button);
        scroll_buttons_policy_button_group.add(scroll_as_needed_button);
        scroll_buttons_policy_button_group.add(scroll_never_button);
        let tabs_popup_policy_button_group = ButtonGroup::new();
        tabs_popup_policy_button_group.add(popup_as_needed_button);
        tabs_popup_policy_button_group.add(popup_never_button);
        let scroll_buttons_placement_button_group = ButtonGroup::new();
        scroll_buttons_placement_button_group.add(scroll_both_button);
        scroll_buttons_placement_button_group.add(scroll_trailing_button);
        let tab_type_button_group = ButtonGroup::new();
        tab_type_button_group.add(underlined_tab_type_button);
        tab_type_button_group.add(card_tab_type_button);
        let tab_rotation_button_group = ButtonGroup::new();
        tab_rotation_button_group.add(rotation_none_button);
        tab_rotation_button_group.add(rotation_auto_button);
        tab_rotation_button_group.add(rotation_left_button);
        tab_rotation_button_group.add(rotation_right_button);
        Form {
            this,
            tab_placement_tool_bar,
            top_placement_button,
            bottom_placement_button,
            left_placement_button,
            right_placement_button,
            scroll_button,
            border_button,
            tab_placement_tabbed_pane,
            tab_layout_tool_bar,
            scroll_tab_layout_button,
            wrap_tab_layout_button,
            scroll_layout_note_label,
            wrap_layout_note_label,
            scroll_layout_tabbed_pane,
            wrap_layout_tabbed_pane,
            closable_tabs_tool_bar,
            square_close_button,
            circle_close_button,
            red_cross_close_button,
            closable_tabs_tabbed_pane,
            tab_area_components_tool_bar,
            leading_component_button,
            trailing_component_button,
            custom_components_tabbed_pane,
            icon_top_tabbed_pane,
            icon_bottom_tabbed_pane,
            icon_leading_tabbed_pane,
            icon_trailing_tabbed_pane,
            align_leading_tabbed_pane,
            align_center_tabbed_pane,
            align_trailing_tabbed_pane,
            align_fill_tabbed_pane,
            width_preferred_tabbed_pane,
            width_equal_tabbed_pane,
            width_compact_tabbed_pane,
            width_icon_only_tabbed_pane,
            minimum_tab_width_tabbed_pane,
            maximum_tab_width_tabbed_pane,
            panel5,
            tab_align_leading_tabbed_pane,
            tab_align_vertical_tabbed_pane,
            tab_align_center_tabbed_pane,
            tab_align_trailing_tabbed_pane,
            separator2,
            scroll_buttons_policy_label,
            scroll_buttons_policy_tool_bar,
            scroll_as_needed_single_button,
            scroll_as_needed_button,
            scroll_never_button,
            tabs_popup_policy_label,
            tabs_popup_policy_tool_bar,
            popup_as_needed_button,
            popup_never_button,
            show_tab_separators_check_box,
            scroll_buttons_placement_label,
            scroll_buttons_placement_tool_bar,
            scroll_both_button,
            scroll_trailing_button,
            tab_type_label,
            tab_type_tool_bar,
            underlined_tab_type_button,
            card_tab_type_button,
            tab_rotation_label,
            tab_rotation_tool_bar,
            rotation_none_button,
            rotation_auto_button,
            rotation_left_button,
            rotation_right_button,
        }
    }
}

pub struct TabsPanel {
    form: Form,
}

impl Deref for TabsPanel {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl TabsPanel {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [top_placement_button, bottom_placement_button, left_placement_button, right_placement_button] => tab_placement_changed);
        connect!(self, on_action, [scroll_button] => scroll_changed);
        connect!(self, on_action, [border_button] => border_changed);
        connect!(self, on_action, [scroll_tab_layout_button, wrap_tab_layout_button] => tab_layout_changed);
        connect!(self, on_action, [square_close_button, circle_close_button, red_cross_close_button] => close_button_style_changed);
        connect!(self, on_action, [leading_component_button, trailing_component_button] => custom_components_changed);
        connect!(self, on_action, [scroll_as_needed_single_button, scroll_as_needed_button, scroll_never_button] => scroll_buttons_policy_changed);
        connect!(self, on_action, [popup_as_needed_button, popup_never_button] => tabs_popup_policy_changed);
        connect!(self, on_action, [show_tab_separators_check_box] => show_tab_separators_changed);
        connect!(self, on_action, [scroll_both_button, scroll_trailing_button] => scroll_buttons_placement_changed);
        connect!(self, on_action, [underlined_tab_type_button, card_tab_type_button] => tab_type_changed);
        connect!(self, on_action, [rotation_none_button, rotation_auto_button, rotation_left_button, rotation_right_button] => tab_rotation_changed);
    }
}

impl TabsPanel {
    pub fn new() -> Rc<TabsPanel> {
        let t = Rc::new(TabsPanel { form: Form::new(Component::panel(FlowLayout::centered())) });
        t.connect();

        init_tab_placement_tabs(t.tab_placement_tabbed_pane);
        t.scroll_layout_tabbed_pane.set_tab_layout_policy(SCROLL_TAB_LAYOUT);
        add_default_tabs(t.scroll_layout_tabbed_pane, 9);
        t.wrap_layout_tabbed_pane.set_tab_layout_policy(WRAP_TAB_LAYOUT);
        add_default_tabs(t.wrap_layout_tabbed_pane, 9);
        t.wrap_layout_tabbed_pane.set_visible(false);
        t.wrap_layout_note_label.set_visible(false);

        init_closable_tabs(t.closable_tabs_tabbed_pane);
        add_default_tabs(t.custom_components_tabbed_pane, 2);
        t.custom_components_changed();

        init_minimum_tab_width(t.minimum_tab_width_tabbed_pane);
        init_maximum_tab_width(t.maximum_tab_width_tabbed_pane);

        init_tab_icon_placement(t.icon_top_tabbed_pane, TOP);
        init_tab_icon_placement(t.icon_bottom_tabbed_pane, BOTTOM);
        init_tab_icon_placement(t.icon_leading_tabbed_pane, LEADING);
        init_tab_icon_placement(t.icon_trailing_tabbed_pane, TRAILING);

        init_tab_area_alignment(t.align_leading_tabbed_pane, TABBED_PANE_ALIGN_LEADING);
        init_tab_area_alignment(t.align_center_tabbed_pane, TABBED_PANE_ALIGN_CENTER);
        init_tab_area_alignment(t.align_trailing_tabbed_pane, TABBED_PANE_ALIGN_TRAILING);
        init_tab_area_alignment(t.align_fill_tabbed_pane, TABBED_PANE_ALIGN_FILL);

        init_tab_alignment(t.tab_align_leading_tabbed_pane, LEADING);
        init_tab_alignment(t.tab_align_center_tabbed_pane, CENTER);
        init_tab_alignment(t.tab_align_trailing_tabbed_pane, TRAILING);
        init_tab_alignment(t.tab_align_vertical_tabbed_pane, TRAILING);

        init_tab_width_mode(t.width_preferred_tabbed_pane, TABBED_PANE_TAB_WIDTH_MODE_PREFERRED);
        init_tab_width_mode(t.width_equal_tabbed_pane, TABBED_PANE_TAB_WIDTH_MODE_EQUAL);
        init_tab_width_mode(t.width_compact_tabbed_pane, TABBED_PANE_TAB_WIDTH_MODE_COMPACT);
        init_tab_width_mode(t.width_icon_only_tabbed_pane, TABBED_PANE_TAB_WIDTH_MODE_ICON_ONLY);
        t
    }

    fn tab_placement_changed(&self) {
        let placement = if self.bottom_placement_button.is_selected() {
            BOTTOM
        } else if self.left_placement_button.is_selected() {
            LEFT
        } else if self.right_placement_button.is_selected() {
            RIGHT
        } else {
            TOP
        };
        self.tab_placement_tabbed_pane.set_tab_placement(placement);
    }

    fn scroll_changed(&self) {
        let tabs = self.tab_placement_tabbed_pane;
        let scroll = self.scroll_button.is_selected();
        tabs.set_tab_layout_policy(if scroll { SCROLL_TAB_LAYOUT } else { WRAP_TAB_LAYOUT });
        let extra_tab_count = 7;
        let tab_count = tabs.tab_count();
        if scroll {
            for i in tab_count + 1..=tab_count + extra_tab_count {
                add_text_tab(tabs, &format!("Tab {i}"), &format!("tab content {i}"));
            }
        } else {
            for i in (tab_count - extra_tab_count..tab_count).rev() {
                tabs.remove_tab(i);
            }
        }
    }

    fn border_changed(&self) {
        self.tab_placement_tabbed_pane.put_client_property(TABBED_PANE_HAS_FULL_BORDER, self.border_button.is_selected().then_some(true));
    }

    fn tab_layout_changed(&self) {
        let scroll = self.scroll_tab_layout_button.is_selected();
        self.scroll_layout_tabbed_pane.set_visible(scroll);
        self.scroll_layout_note_label.set_visible(scroll);
        self.wrap_layout_tabbed_pane.set_visible(!scroll);
        self.wrap_layout_note_label.set_visible(!scroll);
    }

    fn custom_components_changed(&self) {
        let tool_bar = |icons: &[Option<&str>]| {
            let tb = Component::tool_bar(HORIZONTAL);
            tb.set_prop("floatable", false);
            tb.set_border(None);
            for icon in icons {
                match icon {
                    Some(icon) => {
                        let b = Component::button("");
                        b.set_icon(demo_icon(icon));
                        tb.add(b);
                    }
                    None => tb.add(Component::horizontal_glue()),
                }
            }
            tb
        };
        let leading = self.leading_component_button.is_selected().then(|| tool_bar(&[Some("project")]));
        let trailing = self.trailing_component_button.is_selected().then(|| tool_bar(&[Some("buildLoadChanges"), None, Some("commit"), Some("diff"), Some("listFiles")]));
        let tabs = FlatTabbedPane::wrap(self.custom_components_tabbed_pane);
        tabs.set_leading_component(leading);
        tabs.set_trailing_component(trailing);
    }

    fn close_button_style_changed(&self) {
        // change UI defaults temporarily while the UI delegate is created
        let values: Vec<(&str, Value)> = if self.circle_close_button.is_selected() {
            vec![("TabbedPane.closeArc", 999.into()), ("TabbedPane.closeCrossFilledSize", 5.5.into())]
        } else if self.red_cross_close_button.is_selected() {
            vec![
                ("TabbedPane.closeHoverForeground", Color::RED.into()),
                ("TabbedPane.closePressedForeground", Color::RED.into()),
                ("TabbedPane.closeHoverBackground", Color::TRANSPARENT.into()),
            ]
        } else {
            vec![]
        };
        for (key, value) in &values {
            ui_manager::put(key, value.clone());
        }
        if !values.is_empty() {
            ui_manager::put("TabbedPane.closeIcon", icon_value(Some(Rc::new(FlatTabbedPaneCloseIcon::new()))));
        }
        self.closable_tabs_tabbed_pane.update_ui();
        for (key, _) in &values {
            ui_manager::put(key, Value::Null);
        }
        ui_manager::put("TabbedPane.closeIcon", Value::Null);
    }

    fn tabs_popup_policy_changed(&self) {
        self.put_tabbed_panes_client_property(TABBED_PANE_TABS_POPUP_POLICY, self.popup_never_button.is_selected().then_some(TABBED_PANE_POLICY_NEVER));
    }

    fn scroll_buttons_policy_changed(&self) {
        let policy = if self.scroll_as_needed_button.is_selected() {
            Some(TABBED_PANE_POLICY_AS_NEEDED)
        } else {
            self.scroll_never_button.is_selected().then_some(TABBED_PANE_POLICY_NEVER)
        };
        self.put_tabbed_panes_client_property(TABBED_PANE_SCROLL_BUTTONS_POLICY, policy);
    }

    fn scroll_buttons_placement_changed(&self) {
        let placement = self.scroll_trailing_button.is_selected().then_some(TABBED_PANE_PLACEMENT_TRAILING);
        self.put_tabbed_panes_client_property(TABBED_PANE_SCROLL_BUTTONS_PLACEMENT, placement);
    }

    fn tab_type_changed(&self) {
        self.put_tabbed_panes_client_property(TABBED_PANE_TAB_TYPE, self.card_tab_type_button.is_selected().then_some(TABBED_PANE_TAB_TYPE_CARD));
    }

    fn show_tab_separators_changed(&self) {
        self.put_tabbed_panes_client_property(TABBED_PANE_SHOW_TAB_SEPARATORS, self.show_tab_separators_check_box.is_selected().then_some(true));
    }

    fn tab_rotation_changed(&self) {
        let rotation = if self.rotation_auto_button.is_selected() {
            Some(TABBED_PANE_TAB_ROTATION_AUTO)
        } else if self.rotation_left_button.is_selected() {
            Some(TABBED_PANE_TAB_ROTATION_LEFT)
        } else {
            self.rotation_right_button.is_selected().then_some(TABBED_PANE_TAB_ROTATION_RIGHT)
        };
        self.put_tabbed_panes_client_property(TABBED_PANE_TAB_ROTATION, rotation);
    }

    /// Sets a client property of all tabbed panes in this panel.
    fn put_tabbed_panes_client_property(&self, key: &str, value: impl Into<Value>) {
        fn recur(container: Component, key: &str, value: &Value) {
            for c in container.children() {
                if c.kind() == Kind::TabbedPane {
                    c.put_client_property(key, value.clone());
                }
                recur(c, key, value);
            }
        }
        recur(self.this, key, &value.into());
    }
}

fn add_empty_tab(tabbed_pane: Component, title: &str, icon: Option<Rc<dyn Icon>>) {
    tabbed_pane.insert_tab(tabbed_pane.tab_count(), Tab { icon, ..Tab::without_component(title) });
}

fn add_text_tab(tabbed_pane: Component, title: &str, text: &str) -> Component {
    let label = Component::label(text);
    label.set_prop("horizontalAlignment", CENTER);
    let tab = Component::panel(BorderLayout::new(0, 0));
    tab.add_with(label, BORDER_CENTER);
    tabbed_pane.add_tab(title, tab);
    tab
}

fn add_default_tabs(tabbed_pane: Component, count: usize) {
    for i in 1..=count {
        let title = match i {
            2 => "Second Tab".to_string(),
            3 => "3rd Tab".to_string(),
            _ => format!("Tab {i}"),
        };
        add_empty_tab(tabbed_pane, &title, None);
    }
}

fn init_tab_placement_tabs(tabbed_pane: Component) {
    add_text_tab(tabbed_pane, "Tab 1", "tab content 1");
    let tab2 = add_text_tab(tabbed_pane, "Second Tab", "tab content 2");
    tab2.set_border(Some(Rc::new(LineBorder::new(Color::MAGENTA, 1))));
    add_text_tab(tabbed_pane, "Disabled", "tab content 3");
    tabbed_pane.set_tab_enabled_at(2, false);
}

fn init_closable_tabs(tabbed_pane: Component) {
    tabbed_pane.put_client_property(TABBED_PANE_TAB_CLOSABLE, true);
    tabbed_pane.put_client_property(TABBED_PANE_TAB_CLOSE_TOOLTIPTEXT, "Close");
    tabbed_pane.set_tab_close_callback(|tabbed_pane, index| {
        let title = tabbed_pane.tab(index).and_then(|t| t.title).unwrap_or_default();
        let message = format!("Closed tab '{title}'.\n\n(modifiers: {})", input::current_modifiers_text());
        option_pane::show_message_dialog(tabbed_pane.window(), message, Some("Tab Closed"), PLAIN_MESSAGE);
    });
    add_default_tabs(tabbed_pane, 3);
}

fn init_tab_icon_placement(tabbed_pane: Component, icon_placement: i32) {
    let top_or_bottom = icon_placement == TOP || icon_placement == BOTTOM;
    let icon = |name: &str| demo_icon_with_size(name, if top_or_bottom { 24 } else { 16 });
    tabbed_pane.put_client_property(TABBED_PANE_TAB_ICON_PLACEMENT, icon_placement);
    if top_or_bottom {
        tabbed_pane.put_client_property(TABBED_PANE_TAB_AREA_ALIGNMENT, TABBED_PANE_ALIGN_FILL);
        tabbed_pane.put_client_property(TABBED_PANE_TAB_WIDTH_MODE, TABBED_PANE_TAB_WIDTH_MODE_EQUAL);
    }
    add_empty_tab(tabbed_pane, "Search", icon("search"));
    add_empty_tab(tabbed_pane, "Recents", icon("RecentlyUsed"));
    if top_or_bottom {
        add_empty_tab(tabbed_pane, "Favorites", icon("favorite"));
    }
}

fn init_tab_area_alignment(tabbed_pane: Component, alignment: &str) {
    tabbed_pane.put_client_property(TABBED_PANE_TAB_AREA_ALIGNMENT, alignment);
    add_empty_tab(tabbed_pane, "Search", None);
    add_empty_tab(tabbed_pane, "Recents", None);
}

fn init_tab_alignment(tabbed_pane: Component, alignment: i32) {
    let vertical = matches!(tabbed_pane.tab_placement(), LEFT | RIGHT);
    tabbed_pane.put_client_property(TABBED_PANE_TAB_ALIGNMENT, alignment);
    if !vertical {
        tabbed_pane.put_client_property(TABBED_PANE_MINIMUM_TAB_WIDTH, 80);
    }
    add_empty_tab(tabbed_pane, "A", None);
    if vertical {
        add_empty_tab(tabbed_pane, "Search", None);
        add_empty_tab(tabbed_pane, "Recents", None);
    }
}

fn init_tab_width_mode(tabbed_pane: Component, mode: &str) {
    tabbed_pane.put_client_property(TABBED_PANE_TAB_WIDTH_MODE, mode);
    if mode == TABBED_PANE_TAB_WIDTH_MODE_COMPACT || mode == TABBED_PANE_TAB_WIDTH_MODE_ICON_ONLY {
        add_empty_tab(tabbed_pane, "Search", demo_icon_with_size("search", 16));
        add_empty_tab(tabbed_pane, "Recents", demo_icon_with_size("RecentlyUsed", 16));
        add_empty_tab(tabbed_pane, "Favorites", demo_icon_with_size("favorite", 16));
    } else {
        add_empty_tab(tabbed_pane, "Short", None);
        add_empty_tab(tabbed_pane, "Longer Title", None);
    }
}

fn init_minimum_tab_width(tabbed_pane: Component) {
    tabbed_pane.put_client_property(TABBED_PANE_MINIMUM_TAB_WIDTH, 80);
    add_empty_tab(tabbed_pane, "A", None);
    add_empty_tab(tabbed_pane, "Very long title", None);
}

fn init_maximum_tab_width(tabbed_pane: Component) {
    tabbed_pane.put_client_property(TABBED_PANE_MAXIMUM_TAB_WIDTH, 80);
    add_empty_tab(tabbed_pane, "Very long title", None);
    add_empty_tab(tabbed_pane, "B", None);
    add_empty_tab(tabbed_pane, "C", None);
}
