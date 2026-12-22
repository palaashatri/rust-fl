//! Lists, trees and tables (port of `FlatComponents2Test`).
//! 
//! The tree table of SwingX is not included, because FlatLaf has no own support for it.

use super::prelude::*;
use std::collections::HashSet;
use flatlaf::swing::dnd::{DropLocation, DropMode, Transfer, TransferData, TransferHandler};
use flatlaf::swing::list::{self, CellState};
use flatlaf::swing::renderer;
use flatlaf::swing::scroll::{ROW_HEADER, UPPER_LEFT_CORNER, UPPER_RIGHT_CORNER};
use flatlaf::swing::selection::SelectionModel;
use flatlaf::swing::table::{self, ColumnClass, DefaultCellEditor, RowSorter, TableCellState, TableModel};
use flatlaf::swing::tree::{self, NodeId, TreeCellState, TreeModel};
use flatlaf::ui::border::FlatEmptyBorder;
use flatlaf::ui::flat;
use flatlaf::util::geom::Rectangle;
use flatlaf_jide_oss::{StyledLabel, TristateCheckBox, TristateState};
use flatlaf_swingx::set_column_control_visible;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub list_row_count_spinner: Component,
    pub list1: Component,
    pub list2: Component,
    pub table_row_count_spinner: Component,
    pub table1_scroll_pane: Component,
    pub table1: Component,
    pub tree_row_count_spinner: Component,
    pub tree1: Component,
    pub tree2: Component,
    pub x_table1_scroll_pane: Component,
    pub x_table1: Component,
    pub x_tree1: Component,
    pub check_box_tree1: Component,
    pub general_options_panel: Component,
    pub rounded_selection_check_box: Component,
    pub top_selection_insets_check_box: Component,
    pub bottom_selection_insets_check_box: Component,
    pub left_selection_insets_check_box: Component,
    pub right_selection_insets_check_box: Component,
    pub dnd_check_box: Component,
    pub drop_mode_combo_box: Component,
    pub list_options_panel: Component,
    pub list_renderer_combo_box: Component,
    pub list_layout_orientation_field: Component,
    pub list_visible_row_count_spinner: Component,
    pub list_alternating_rows_check_box: Component,
    pub tree_options_panel: Component,
    pub tree_renderer_combo_box: Component,
    pub tree_wide_selection_check_box: Component,
    pub tree_wide_cell_renderer_check_box: Component,
    pub tree_paint_selection_check_box: Component,
    pub tree_alternating_rows_check_box: Component,
    pub tree_paint_lines_check_box: Component,
    pub tree_red_lines_check_box: Component,
    pub tree_editable_check_box: Component,
    pub tree_show_default_icons_check_box: Component,
    pub table_options_panel: Component,
    pub auto_resize_mode_field: Component,
    pub sort_icon_position_combo_box: Component,
    pub show_horizontal_lines_check_box: Component,
    pub row_selection_check_box: Component,
    pub focus_cell_editor_check_box: Component,
    pub show_vertical_lines_check_box: Component,
    pub column_selection_check_box: Component,
    pub alternating_rows_check_box: Component,
    pub intercell_spacing_check_box: Component,
    pub row_header_check_box: Component,
    pub paint_outside_alternate_rows_check_box: Component,
    pub red_grid_color_check_box: Component,
    pub table_header_button_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let text_field1 = Component::text_field("", 0);
        let text_field2 = Component::text_field("", 0);
        let text_field3 = Component::text_field("", 0);
        let panel1 = Component::panel(FlowLayout::centered());
        let list_label = Component::label("");
        let list_row_count_label = Component::label("");
        let list_row_count_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let list1 = Component::list([] as [&str; 0]);
        let scroll_pane2 = Component::new(Kind::ScrollPane);
        let list2 = Component::list([] as [&str; 0]);
        let panel3 = Component::panel(FlowLayout::centered());
        let table_label = Component::label("");
        let table_row_count_label = Component::label("");
        let table_row_count_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let table1_scroll_pane = Component::new(Kind::ScrollPane);
        let table1 = Component::table(Rc::new(DefaultTableModel::default()));
        let panel2 = Component::panel(FlowLayout::centered());
        let tree_label = Component::label("");
        let tree_row_count_label = Component::label("");
        let tree_row_count_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let scroll_pane3 = Component::new(Kind::ScrollPane);
        let tree1 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let scroll_pane4 = Component::new(Kind::ScrollPane);
        let tree2 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let label1 = Component::label("");
        let x_table1_scroll_pane = Component::new(Kind::ScrollPane);
        let x_table1 = Component::table(Rc::new(DefaultTableModel::default()));
        let panel4 = Component::panel(FlowLayout::centered());
        let label3 = Component::label("");
        let label4 = Component::label("");
        let label5 = Component::label("");
        let scroll_pane5 = Component::new(Kind::ScrollPane);
        let x_tree1 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let scroll_pane6 = Component::new(Kind::ScrollPane);
        let check_box_tree1 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let general_options_panel = Component::panel(FlowLayout::centered());
        let rounded_selection_check_box = Component::check_box("");
        let label6 = Component::label("");
        let top_selection_insets_check_box = Component::check_box("");
        let bottom_selection_insets_check_box = Component::check_box("");
        let left_selection_insets_check_box = Component::check_box("");
        let right_selection_insets_check_box = Component::check_box("");
        let dnd_check_box = Component::check_box("");
        let drop_mode_combo_box = Component::combo_box(strings(&[]));
        let list_options_panel = Component::panel(FlowLayout::centered());
        let list_renderer_label = Component::label("");
        let list_renderer_combo_box = Component::combo_box([] as [&str; 0]);
        let list_layout_orientation_label = Component::label("");
        let list_layout_orientation_field = Component::combo_box([] as [&str; 0]);
        let list_visible_row_count_label = Component::label("");
        let list_visible_row_count_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let list_alternating_rows_check_box = Component::check_box("");
        let tree_options_panel = Component::panel(FlowLayout::centered());
        let tree_renderer_label = Component::label("");
        let tree_renderer_combo_box = Component::combo_box([] as [&str; 0]);
        let tree_wide_selection_check_box = Component::check_box("");
        let tree_wide_cell_renderer_check_box = Component::check_box("");
        let tree_paint_selection_check_box = Component::check_box("");
        let tree_alternating_rows_check_box = Component::check_box("");
        let tree_paint_lines_check_box = Component::check_box("");
        let tree_red_lines_check_box = Component::check_box("");
        let tree_editable_check_box = Component::check_box("");
        let tree_show_default_icons_check_box = Component::check_box("");
        let table_options_panel = Component::panel(FlowLayout::centered());
        let auto_resize_mode_label = Component::label("");
        let auto_resize_mode_field = Component::combo_box([] as [&str; 0]);
        let sort_icon_position_label = Component::label("");
        let sort_icon_position_combo_box = Component::combo_box([] as [&str; 0]);
        let show_horizontal_lines_check_box = Component::check_box("");
        let row_selection_check_box = Component::check_box("");
        let focus_cell_editor_check_box = Component::check_box("");
        let show_vertical_lines_check_box = Component::check_box("");
        let column_selection_check_box = Component::check_box("");
        let alternating_rows_check_box = Component::check_box("");
        let intercell_spacing_check_box = Component::check_box("");
        let row_header_check_box = Component::check_box("");
        let paint_outside_alternate_rows_check_box = Component::check_box("");
        let red_grid_color_check_box = Component::check_box("");
        let table_header_button_check_box = Component::check_box("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][200,grow,sizegroup 1,fill][200,grow,sizegroup 1,fill]para[fill][200,grow,sizegroup 1,fill][200,grow,sizegroup 1,fill]",
            "[][150,grow,sizegroup 1,fill][150,grow,sizegroup 1,fill][150,grow,sizegroup 1,fill][fill]",
        )));
        text_field1.set_text("item");
        this.add_to(text_field1, "cell 1 0,growx");
        text_field2.set_text("item (check vertical text alignment)");
        text_field2.set_enabled(false);
        this.add_to(text_field2, "cell 2 0,growx");
        text_field3.set_text("item");
        this.add_to(text_field3, "cell 4 0 2 1,growx");
        panel1.put_client_property("FlatLaf.internal.testing.ignore", true);
        panel1.set_layout(Some(MigLayout::new(
            "ltr,insets 0,hidemode 3",
            "[fill]",
            "[][grow][]0[]",
        )));
        list_label.set_text("JList:");
        panel1.add_to(list_label, "cell 0 0,aligny top,growy 0");
        list_row_count_label.set_text("Row count:");
        panel1.add_to(list_row_count_label, "cell 0 2");
        list_row_count_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(20, Some(0), None, 10)));
        panel1.add_to(list_row_count_spinner, "cell 0 3");
        this.add_to(panel1, "cell 0 1");
        scroll_pane1.set_viewport_view(Some(list1));
        this.add_to(scroll_pane1, "cell 1 1");
        list2.set_enabled(false);
        scroll_pane2.set_viewport_view(Some(list2));
        this.add_to(scroll_pane2, "cell 2 1");
        panel3.put_client_property("FlatLaf.internal.testing.ignore", true);
        panel3.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill]",
            "[][grow][]0[]",
        )));
        table_label.set_text("JTable:");
        panel3.add_to(table_label, "cell 0 0");
        table_row_count_label.set_text("Row count:");
        panel3.add_to(table_row_count_label, "cell 0 2");
        table_row_count_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(20, Some(0), None, 5)));
        panel3.add_to(table_row_count_spinner, "cell 0 3");
        this.add_to(panel3, "cell 3 1");
        table1.set_row_sorter(Some(Rc::new(RowSorter::new())));
        table1_scroll_pane.set_viewport_view(Some(table1));
        this.add_to(table1_scroll_pane, "cell 4 1 2 1,width 300");
        panel2.put_client_property("FlatLaf.internal.testing.ignore", true);
        panel2.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill]",
            "[][grow][]0[]",
        )));
        tree_label.set_text("JTree:");
        panel2.add_to(tree_label, "cell 0 0,aligny top,growy 0");
        tree_row_count_label.set_text("Row count:");
        panel2.add_to(tree_row_count_label, "cell 0 2");
        tree_row_count_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(20, Some(20), None, 20)));
        panel2.add_to(tree_row_count_spinner, "cell 0 3");
        this.add_to(panel2, "cell 0 2");
        tree1.set_prop("showsRootHandles", true);
        on_tree_click(tree1);
        scroll_pane3.set_viewport_view(Some(tree1));
        this.add_to(scroll_pane3, "cell 1 2");
        tree2.set_enabled(false);
        on_tree_click(tree2);
        scroll_pane4.set_viewport_view(Some(tree2));
        this.add_to(scroll_pane4, "cell 2 2");
        label1.set_text("JXTable:");
        this.add_to(label1, "cell 3 2,aligny top,growy 0");
        x_table1_scroll_pane.set_viewport_view(Some(x_table1));
        this.add_to(x_table1_scroll_pane, "cell 4 2 2 1");
        panel4.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill]",
            "[][]0[]",
        )));
        label3.set_text("JXTree:");
        panel4.add_to(label3, "cell 0 0");
        label4.set_text("CheckBoxTree:");
        panel4.add_to(label4, "cell 0 1");
        label5.set_text("(JIDE)");
        panel4.add_to(label5, "cell 0 2");
        this.add_to(panel4, "cell 0 3");
        on_tree_click(x_tree1);
        scroll_pane5.set_viewport_view(Some(x_tree1));
        this.add_to(scroll_pane5, "cell 1 3");
        on_tree_click(check_box_tree1);
        scroll_pane6.set_viewport_view(Some(check_box_tree1));
        this.add_to(scroll_pane6, "cell 2 3");
        general_options_panel.set_border(titled_border("General Control"));
        general_options_panel.put_client_property("FlatLaf.internal.testing.ignore", true);
        general_options_panel.set_layout(Some(MigLayout::new(
            "insets 8,hidemode 3",
            "[left]",
            "[][]0[]0[]rel[][]",
        )));
        rounded_selection_check_box.set_text("rounded selection");
        rounded_selection_check_box.set_mnemonic('D');
        general_options_panel.add_to(rounded_selection_check_box, "cell 0 0");
        label6.set_text("Selection insets:");
        general_options_panel.add_to(label6, "cell 0 1");
        top_selection_insets_check_box.set_text("top");
        top_selection_insets_check_box.set_mnemonic('D');
        general_options_panel.add_to(top_selection_insets_check_box, "cell 0 2,gapx ind");
        bottom_selection_insets_check_box.set_text("bottom");
        bottom_selection_insets_check_box.set_mnemonic('D');
        general_options_panel.add_to(bottom_selection_insets_check_box, "cell 0 2");
        left_selection_insets_check_box.set_text("left");
        left_selection_insets_check_box.set_mnemonic('D');
        general_options_panel.add_to(left_selection_insets_check_box, "cell 0 3,gapx ind");
        right_selection_insets_check_box.set_text("right");
        right_selection_insets_check_box.set_mnemonic('D');
        general_options_panel.add_to(right_selection_insets_check_box, "cell 0 3");
        dnd_check_box.set_text("drag and drop");
        dnd_check_box.set_mnemonic('D');
        general_options_panel.add_to(dnd_check_box, "cell 0 4");
        general_options_panel.add_to(drop_mode_combo_box, "cell 0 5");
        this.add_to(general_options_panel, "cell 0 4 4 1");
        list_options_panel.set_border(titled_border("JList Control"));
        list_options_panel.set_layout(Some(MigLayout::new(
            "insets 8,hidemode 3",
            "[fill][fill]",
            "[][][][]",
        )));
        list_renderer_label.set_text("Renderer:");
        list_options_panel.add_to(list_renderer_label, "cell 0 0");
        list_renderer_combo_box.set_combo_items(strings(&["default", "defaultSubclass", "label", "labelRounded"]));
        list_options_panel.add_to(list_renderer_combo_box, "cell 1 0");
        list_layout_orientation_label.set_text("Orientation:");
        list_options_panel.add_to(list_layout_orientation_label, "cell 0 1");
        list_layout_orientation_field.set_combo_items(strings(&["vertical", "vertical wrap", "horzontal wrap"]));
        list_options_panel.add_to(list_layout_orientation_field, "cell 1 1");
        list_visible_row_count_label.set_text("Visible row count:");
        list_options_panel.add_to(list_visible_row_count_label, "cell 0 2");
        list_visible_row_count_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(8, Some(0), None, 1)));
        list_options_panel.add_to(list_visible_row_count_spinner, "cell 1 2");
        list_alternating_rows_check_box.set_text("alternating rows");
        list_options_panel.add_to(list_alternating_rows_check_box, "cell 0 3 2 1,alignx left,growx 0");
        this.add_to(list_options_panel, "cell 0 4 4 1");
        tree_options_panel.set_border(titled_border("JTree Control"));
        tree_options_panel.put_client_property("FlatLaf.internal.testing.ignore", true);
        tree_options_panel.set_layout(Some(MigLayout::new(
            "insets 8,hidemode 3",
            "[left]",
            "[][]0[]0[]0[]",
        )));
        tree_renderer_label.set_text("Renderer:");
        tree_options_panel.add_to(tree_renderer_label, "cell 0 0");
        tree_renderer_combo_box.set_combo_items(strings(&["default", "defaultSubclass", "defaultWithIcons", "defaultWithIcon", "label", "wide", "jideCheckBox", "jideStyled"]));
        tree_options_panel.add_to(tree_renderer_combo_box, "cell 0 0");
        tree_wide_selection_check_box.set_text("wide selection");
        tree_options_panel.add_to(tree_wide_selection_check_box, "cell 0 1");
        tree_wide_cell_renderer_check_box.set_text("wide cell renderer");
        tree_options_panel.add_to(tree_wide_cell_renderer_check_box, "cell 0 1");
        tree_paint_selection_check_box.set_text("paint selection");
        tree_paint_selection_check_box.set_selected(true);
        tree_options_panel.add_to(tree_paint_selection_check_box, "cell 0 2");
        tree_alternating_rows_check_box.set_text("alternating rows");
        tree_options_panel.add_to(tree_alternating_rows_check_box, "cell 0 2");
        tree_paint_lines_check_box.set_text("paint lines");
        tree_options_panel.add_to(tree_paint_lines_check_box, "cell 0 3");
        tree_red_lines_check_box.set_text("red lines");
        tree_red_lines_check_box.set_enabled(false);
        tree_options_panel.add_to(tree_red_lines_check_box, "cell 0 3");
        tree_editable_check_box.set_text("editable");
        tree_options_panel.add_to(tree_editable_check_box, "cell 0 4");
        tree_show_default_icons_check_box.set_text("show default icons");
        tree_options_panel.add_to(tree_show_default_icons_check_box, "cell 0 4");
        this.add_to(tree_options_panel, "cell 0 4 4 1");
        table_options_panel.set_border(titled_border("JTable Control"));
        table_options_panel.put_client_property("FlatLaf.internal.testing.ignore", true);
        table_options_panel.set_layout(Some(MigLayout::new(
            "insets 8,hidemode 3",
            "[][fill][fill]",
            "[][]0[]0[]0[]0",
        )));
        auto_resize_mode_label.set_text("Auto resize mode:");
        table_options_panel.add_to(auto_resize_mode_label, "cell 0 0 3 1");
        auto_resize_mode_field.set_combo_items(strings(&["off", "nextColumn", "subsequentColumns", "lastColumn", "allColumns"]));
        combo::set_selected_index(auto_resize_mode_field, Some(2));
        table_options_panel.add_to(auto_resize_mode_field, "cell 0 0 3 1");
        sort_icon_position_label.set_text("Sort icon:");
        table_options_panel.add_to(sort_icon_position_label, "cell 0 0 3 1");
        sort_icon_position_combo_box.set_combo_items(strings(&["right", "left", "top", "bottom"]));
        table_options_panel.add_to(sort_icon_position_combo_box, "cell 0 0 3 1");
        show_horizontal_lines_check_box.set_text("show horizontal lines");
        table_options_panel.add_to(show_horizontal_lines_check_box, "cell 0 1");
        row_selection_check_box.set_text("row selection");
        row_selection_check_box.set_selected(true);
        table_options_panel.add_to(row_selection_check_box, "cell 1 1");
        focus_cell_editor_check_box.set_text("focus cell editor");
        table_options_panel.add_to(focus_cell_editor_check_box, "cell 2 1");
        show_vertical_lines_check_box.set_text("show vertical lines");
        table_options_panel.add_to(show_vertical_lines_check_box, "cell 0 2");
        column_selection_check_box.set_text("column selection");
        table_options_panel.add_to(column_selection_check_box, "cell 1 2");
        alternating_rows_check_box.set_text("alternating rows");
        table_options_panel.add_to(alternating_rows_check_box, "cell 2 2");
        intercell_spacing_check_box.set_text("intercell spacing");
        table_options_panel.add_to(intercell_spacing_check_box, "cell 0 3");
        row_header_check_box.set_text("row header");
        table_options_panel.add_to(row_header_check_box, "cell 1 3");
        paint_outside_alternate_rows_check_box.set_text("outside alternating rows");
        table_options_panel.add_to(paint_outside_alternate_rows_check_box, "cell 2 3");
        red_grid_color_check_box.set_text("red grid color");
        table_options_panel.add_to(red_grid_color_check_box, "cell 0 4");
        table_header_button_check_box.set_text("show button in table header");
        table_options_panel.add_to(table_header_button_check_box, "cell 1 4 2 1");
        this.add_to(table_options_panel, "cell 4 4 2 1");
        Form {
            this,
            list_row_count_spinner,
            list1,
            list2,
            table_row_count_spinner,
            table1_scroll_pane,
            table1,
            tree_row_count_spinner,
            tree1,
            tree2,
            x_table1_scroll_pane,
            x_table1,
            x_tree1,
            check_box_tree1,
            general_options_panel,
            rounded_selection_check_box,
            top_selection_insets_check_box,
            bottom_selection_insets_check_box,
            left_selection_insets_check_box,
            right_selection_insets_check_box,
            dnd_check_box,
            drop_mode_combo_box,
            list_options_panel,
            list_renderer_combo_box,
            list_layout_orientation_field,
            list_visible_row_count_spinner,
            list_alternating_rows_check_box,
            tree_options_panel,
            tree_renderer_combo_box,
            tree_wide_selection_check_box,
            tree_wide_cell_renderer_check_box,
            tree_paint_selection_check_box,
            tree_alternating_rows_check_box,
            tree_paint_lines_check_box,
            tree_red_lines_check_box,
            tree_editable_check_box,
            tree_show_default_icons_check_box,
            table_options_panel,
            auto_resize_mode_field,
            sort_icon_position_combo_box,
            show_horizontal_lines_check_box,
            row_selection_check_box,
            focus_cell_editor_check_box,
            show_vertical_lines_check_box,
            column_selection_check_box,
            alternating_rows_check_box,
            intercell_spacing_check_box,
            row_header_check_box,
            paint_outside_alternate_rows_check_box,
            red_grid_color_check_box,
            table_header_button_check_box,
        }
    }
}

pub struct FlatComponents2Test {
    form: Form,
    tree_model: Rc<TestTreeModel>,
    table_model: Rc<TestTableModel>,
    row_header_table1: Cell<Option<Component>>,
}

impl Deref for FlatComponents2Test {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatComponents2Test {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_change, [list_row_count_spinner] => list_row_count_changed);
        connect!(self, on_change, [table_row_count_spinner] => table_row_count_changed);
        connect!(self, on_change, [tree_row_count_spinner] => tree_row_count_changed);
        connect!(self, on_action, [rounded_selection_check_box, top_selection_insets_check_box, bottom_selection_insets_check_box, left_selection_insets_check_box, right_selection_insets_check_box] => rounded_selection_changed);
        connect!(self, on_action, [dnd_check_box] => dnd_changed);
        connect!(self, on_action, [drop_mode_combo_box] => drop_mode_changed);
        connect!(self, on_action, [list_renderer_combo_box] => list_renderer_changed);
        connect!(self, on_action, [list_layout_orientation_field] => list_layout_orientation_changed);
        connect!(self, on_change, [list_visible_row_count_spinner] => list_visible_row_count_changed);
        connect!(self, on_action, [list_alternating_rows_check_box] => list_alternating_rows_changed);
        connect!(self, on_action, [tree_renderer_combo_box] => tree_renderer_changed);
        connect!(self, on_action, [tree_wide_selection_check_box] => tree_wide_selection_changed);
        connect!(self, on_action, [tree_wide_cell_renderer_check_box] => tree_wide_cell_renderer_changed);
        connect!(self, on_action, [tree_paint_selection_check_box] => tree_paint_selection_changed);
        connect!(self, on_action, [tree_alternating_rows_check_box] => tree_alternating_rows_changed);
        connect!(self, on_action, [tree_paint_lines_check_box] => tree_paint_lines_changed);
        connect!(self, on_action, [tree_red_lines_check_box] => tree_red_lines_changed);
        connect!(self, on_action, [tree_editable_check_box] => tree_editable_changed);
        connect!(self, on_action, [tree_show_default_icons_check_box] => tree_show_default_icons_changed);
        connect!(self, on_action, [auto_resize_mode_field] => auto_resize_mode_changed);
        connect!(self, on_action, [sort_icon_position_combo_box] => sort_icon_position_changed);
        connect!(self, on_action, [show_horizontal_lines_check_box] => show_horizontal_lines_changed);
        connect!(self, on_action, [row_selection_check_box] => row_selection_changed);
        connect!(self, on_action, [focus_cell_editor_check_box] => focus_cell_editor_changed);
        connect!(self, on_action, [show_vertical_lines_check_box] => show_vertical_lines_changed);
        connect!(self, on_action, [column_selection_check_box] => column_selection_changed);
        connect!(self, on_action, [alternating_rows_check_box] => alternating_rows_changed);
        connect!(self, on_action, [intercell_spacing_check_box] => intercell_spacing_changed);
        connect!(self, on_action, [row_header_check_box] => row_header_changed);
        connect!(self, on_action, [paint_outside_alternate_rows_check_box] => paint_outside_alternate_rows_changed);
        connect!(self, on_action, [red_grid_color_check_box] => red_grid_color_changed);
        connect!(self, on_action, [table_header_button_check_box] => table_header_button_changed);
    }
}

impl FlatComponents2Test {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.use_apply_component_orientation.set(true);
        ui_manager::put("FlatLaf.experimental.tree.widePathForLocation", true);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatComponents2Test> {
        let form = Form::new(test_panel());
        let row_count = |spinner: Component| spinner.spinner_value().as_int().unwrap_or(0) as usize;
        let t = Rc::new(FlatComponents2Test {
            tree_model: Rc::new(TestTreeModel::new(row_count(form.tree_row_count_spinner))),
            table_model: Rc::new(TestTableModel::new(row_count(form.table_row_count_spinner))),
            row_header_table1: Cell::new(None),
            form,
        });
        t.connect();
        t.tree_wide_selection_check_box.set_selected(ui_manager::get_bool("Tree.wideSelection"));
        t.list_row_count_changed();
        for tree in t.all_trees() {
            tree.set_tree_model(t.tree_model.clone());
            expand_rows(tree, 0);
        }
        init_check_box_tree(t.check_box_tree1);
        // JXTree always shows icons
        for (prop, key) in [("leafIcon", "Tree.leafIcon"), ("openIcon", "Tree.openIcon"), ("closedIcon", "Tree.closedIcon")] {
            t.x_tree1.set_prop(prop, icon(key));
        }
        for table in t.all_tables() {
            table.set_table_model(t.table_model.clone());
            init_table_editors(table);
        }

        // table header popup menu
        let popup_menu = Component::new_popup_menu();
        for (text, add) in [("Add column", true), ("Remove last column", false)] {
            let item = Component::menu_item(text);
            let this = t.clone();
            item.on_action(move |_| this.change_column_count(add));
            popup_menu.add(item);
        }
        if let Some(h) = t.table1.table_header() {
            h.set_component_popup_menu(Some(popup_menu));
        }

        // table selection listeners
        for (name, selection) in [("row sel    ", t.table1.row_selection()), ("column sel ", t.table1.column_selection())] {
            let s = Rc::downgrade(&selection);
            selection.add_listener(move || {
                if let Some(s) = s.upgrade() {
                    println!("{name} {:?}", s.indices());
                }
            });
        }

        init_highlighters(t.x_table1);
        set_column_control_visible(t.x_table1, true);

        // drop mode
        init_enum_combo_box(t.drop_mode_combo_box, &DROP_MODES.map(|m| m.name()), false);
        t.drop_mode_combo_box.set_selected_item(DropMode::OnOrInsert.name());
        t.drop_mode_changed();

        let this = t.clone();
        on_update_ui(t.this, move || {
            let this = this.clone();
            invoke_later(move || {
                this.drop_mode_changed();
                this.show_horizontal_lines_changed();
                this.show_vertical_lines_changed();
                this.intercell_spacing_changed();
            });
        });
        let this = Rc::downgrade(&t);
        t.this.add_property_listener(Rc::new(move |_, name, _, _| {
            if let Some(this) = this.upgrade().filter(|_| name == "componentOrientation") {
                invoke_later(move || this.orientation_changed());
            }
        }));
        t
    }
    fn all_lists(&self) -> [Component; 2] {
        [self.list1, self.list2]
    }
    fn all_trees(&self) -> [Component; 4] {
        [self.tree1, self.tree2, self.x_tree1, self.check_box_tree1]
    }
    fn all_tables(&self) -> [Component; 2] {
        [self.table1, self.x_table1]
    }
    fn all_tables_incl_row_header(&self) -> impl Iterator<Item = Component> {
        self.all_tables().into_iter().chain(self.row_header_table1.get())
    }
    fn orientation_changed(&self) {
        // always use left-to-right for options panels
        for panel in [self.general_options_panel, self.list_options_panel, self.tree_options_panel, self.table_options_panel] {
            panel.set_left_to_right_tree(true);
        }
        // swap upper right and left corners (other corners are not used in this app)
        let sp = self.table1_scroll_pane;
        let (left, right) = (sp.scroll_part(UPPER_LEFT_CORNER), sp.scroll_part(UPPER_RIGHT_CORNER));
        sp.set_corner(UPPER_LEFT_CORNER, None);
        sp.set_corner(UPPER_RIGHT_CORNER, None);
        sp.set_corner(UPPER_LEFT_CORNER, right);
        sp.set_corner(UPPER_RIGHT_CORNER, left);
    }
    fn leading_corner(&self, leading: bool) -> &'static str {
        if self.this.is_left_to_right() == leading { UPPER_LEFT_CORNER } else { UPPER_RIGHT_CORNER }
    }

    //---- general ----

    fn list_row_count_changed(&self) {
        let count = self.list_row_count_spinner.spinner_value().as_int().unwrap_or(0) as usize;
        for list in self.all_lists() {
            for i in list.list_len()..count {
                list.insert_list_item(i, list_item(i));
            }
            for i in (count..list.list_len()).rev() {
                list.remove_list_item(i);
            }
        }
    }
    fn tree_row_count_changed(&self) {
        let row_count = self.tree_row_count_spinner.spinner_value().as_int().unwrap_or(0);
        // round to 20
        if row_count % 20 != 0 {
            self.tree_row_count_spinner.set_spinner_value((row_count + 20 - row_count % 20).into());
            return;
        }
        let old_counts = self.all_trees().map(|t| t.tree_rows().len());
        self.tree_model.set_row_count(row_count as usize);
        for (tree, old_count) in self.all_trees().into_iter().zip(old_counts) {
            tree.tree_changed();
            // expand added rows
            expand_rows(tree, old_count);
        }
    }
    fn table_row_count_changed(&self) {
        self.table_model.row_count.set(self.table_row_count_spinner.spinner_value().as_int().unwrap_or(0) as usize);
        self.all_tables_incl_row_header().for_each(|t| t.table_data_changed());
    }
    fn change_column_count(&self, add: bool) {
        let count = &self.table_model.column_count;
        count.set(if add { (count.get() + 1).min(COLUMNS.len()) } else { count.get().saturating_sub(1) });
        self.all_tables().iter().for_each(|t| t.set_table_model(self.table_model.clone()));
    }
    fn rounded_selection_changed(&self) {
        let mut style = String::new();
        if self.rounded_selection_check_box.is_selected() {
            style.push_str("selectionArc: 12; ");
        }
        let inset = |c: Component| if c.is_selected() { 2 } else { 0 };
        let insets = [self.top_selection_insets_check_box, self.left_selection_insets_check_box, self.bottom_selection_insets_check_box, self.right_selection_insets_check_box].map(inset);
        if insets != [0; 4] {
            let [top, left, bottom, right] = insets;
            style.push_str(&format!("selectionInsets: {top},{left},{bottom},{right}"));
        }
        for c in self.all_lists().into_iter().chain(self.all_trees()).chain(self.all_tables()) {
            c.put_client_property(STYLE, if style.is_empty() { Value::Null } else { Value::str(&style) });
            // initial selection
            if !style.is_empty() {
                init_selection(c);
            }
        }
        if self.paint_outside_alternate_rows_check_box.is_selected() {
            self.table1_scroll_pane.repaint();
        }
    }
    fn dnd_changed(&self) {
        let dnd = self.dnd_check_box.is_selected();
        for c in [self.list1, self.list2, self.tree1, self.tree2, self.table1, self.x_table1] {
            c.set_prop("dragEnabled", dnd);
        }
        for c in [self.list1, self.tree1, self.table1, self.x_table1] {
            c.set_transfer_handler(if dnd { Some(Rc::new(DummyTransferHandler)) } else { None });
        }
    }
    fn drop_mode_changed(&self) {
        let Some(drop_mode) = selected_enum(self.drop_mode_combo_box).and_then(|n| DropMode::from_name(&n)) else { return };
        let drop_mode2 = match drop_mode {
            DropMode::InsertRows | DropMode::InsertCols => DropMode::Insert,
            DropMode::OnOrInsertRows | DropMode::OnOrInsertCols => DropMode::OnOrInsert,
            m => m,
        };
        self.list1.set_drop_mode(drop_mode2);
        self.tree1.set_drop_mode(drop_mode2);
        self.all_tables().iter().for_each(|t| t.set_drop_mode(drop_mode));
    }

    //---- lists ----

    fn list_renderer_changed(&self) {
        let sel = self.list_renderer_combo_box.selected_item();
        let sel = sel.as_str().unwrap_or_default();
        let style = if sel == "labelRounded" { Value::str("selectionArc: 6; selectionInsets: 0,1,0,1") } else { Value::Null };
        for list in self.all_lists() {
            list.set_list_renderer(match sel {
                "defaultSubclass" => Some(test_default_list_cell_renderer()),
                "label" => Some(label_list_cell_renderer(false)),
                "labelRounded" => Some(label_list_cell_renderer(true)),
                _ => None,
            });
            list.put_client_property(STYLE, style.clone());
        }
    }
    fn list_layout_orientation_changed(&self) {
        let orientation = match self.list_layout_orientation_field.selected_item().as_str() {
            Some("vertical wrap") => list::LAYOUT_VERTICAL_WRAP,
            Some("horzontal wrap") => list::LAYOUT_HORIZONTAL_WRAP,
            _ => list::LAYOUT_VERTICAL,
        };
        self.all_lists().iter().for_each(|l| l.set_prop("layoutOrientation", orientation));
    }
    fn list_visible_row_count_changed(&self) {
        let count = self.list_visible_row_count_spinner.spinner_value().as_int().unwrap_or(0);
        self.all_lists().iter().for_each(|l| l.set_prop("visibleRowCount", count));
    }
    fn list_alternating_rows_changed(&self) {
        put_color("List.alternateRowColor", self.list_alternating_rows_check_box, Color::YELLOW);
        laf::update_ui_later();
    }

    //---- trees ----

    fn tree_renderer_changed(&self) {
        let sel = self.tree_renderer_combo_box.selected_item();
        let sel = sel.as_str().unwrap_or_default();
        for tree in [self.tree1, self.tree2, self.x_tree1] {
            tree.set_tree_renderer(match sel {
                "defaultSubclass" => Some(test_default_tree_cell_renderer(None)),
                "defaultWithIcons" => Some(test_default_tree_cell_renderer(Some(true))),
                "defaultWithIcon" => Some(test_default_tree_cell_renderer(Some(false))),
                "label" => Some(label_tree_cell_renderer()),
                "wide" => Some(wide_tree_cell_renderer()),
                "jideCheckBox" => Some(check_box_tree_cell_renderer(|_| TristateState::Unselected)),
                "jideStyled" => Some(styled_tree_cell_renderer()),
                _ => None,
            });
        }
    }
    fn put_tree_property(&self, key: &str, value: bool) {
        self.all_trees().iter().for_each(|t| t.put_client_property(key, value));
    }
    fn tree_wide_selection_changed(&self) {
        self.put_tree_property(TREE_WIDE_SELECTION, self.tree_wide_selection_check_box.is_selected());
    }
    fn tree_wide_cell_renderer_changed(&self) {
        self.put_tree_property(TREE_WIDE_CELL_RENDERER, self.tree_wide_cell_renderer_check_box.is_selected());
    }
    fn tree_paint_selection_changed(&self) {
        self.put_tree_property(TREE_PAINT_SELECTION, self.tree_paint_selection_check_box.is_selected());
    }
    fn tree_alternating_rows_changed(&self) {
        put_color("Tree.alternateRowColor", self.tree_alternating_rows_check_box, Color::CYAN);
        laf::update_ui_later();
    }
    fn tree_paint_lines_changed(&self) {
        put_bool("Tree.paintLines", self.tree_paint_lines_check_box);
        self.all_trees().iter().for_each(|t| t.update_ui());
        self.tree_red_lines_check_box.set_enabled(self.tree_paint_lines_check_box.is_selected());
    }
    fn tree_red_lines_changed(&self) {
        put_color("Tree.hash", self.tree_red_lines_check_box, Color::RED);
        self.all_trees().iter().for_each(|t| t.update_ui());
    }
    fn tree_editable_changed(&self) {
        let editable = self.tree_editable_check_box.is_selected();
        self.all_trees().iter().for_each(|t| t.set_prop("editable", editable));
    }
    fn tree_show_default_icons_changed(&self) {
        put_bool("Tree.showDefaultIcons", self.tree_show_default_icons_check_box);
        self.all_trees().iter().for_each(|t| t.update_ui());
        self.tree_renderer_changed();
    }

    //---- tables ----

    fn auto_resize_mode_changed(&self) {
        let mode = match self.auto_resize_mode_field.selected_item().as_str() {
            Some("off") => table::AUTO_RESIZE_OFF,
            Some("nextColumn") => table::AUTO_RESIZE_NEXT_COLUMN,
            Some("lastColumn") => table::AUTO_RESIZE_LAST_COLUMN,
            Some("allColumns") => table::AUTO_RESIZE_ALL_COLUMNS,
            _ => table::AUTO_RESIZE_SUBSEQUENT_COLUMNS,
        };
        self.all_tables().iter().for_each(|t| t.set_prop("autoResizeMode", mode));
    }
    fn sort_icon_position_changed(&self) {
        let sel = self.sort_icon_position_combo_box.selected_item();
        ui_manager::put("TableHeader.sortIconPosition", if sel.as_str() == Some("right") { Value::Null } else { sel });
        laf::update_ui_later();
    }
    fn table_header_button_changed(self: &Rc<Self>) {
        for sp in [self.table1_scroll_pane, self.x_table1_scroll_pane] {
            let button = self.table_header_button_check_box.is_selected().then(|| {
                let button = Component::button("");
                button.set_icon(icon("Menu.arrowIcon"));
                button.set_left_to_right(self.this.is_left_to_right());
                let this = self.this;
                button.on_action(move |_| {
                    show_message_dialog(Some(this), "hello", None, INFORMATION_MESSAGE);
                });
                button
            });
            sp.set_corner(self.leading_corner(false), button);
        }
    }
    fn row_selection_changed(&self) {
        let allowed = self.row_selection_check_box.is_selected();
        self.all_tables().iter().for_each(|t| t.set_prop("rowSelectionAllowed", allowed));
    }
    fn column_selection_changed(&self) {
        let allowed = self.column_selection_check_box.is_selected();
        self.all_tables().iter().for_each(|t| t.set_prop("columnSelectionAllowed", allowed));
    }
    fn show_horizontal_lines_changed(&self) {
        let show = self.show_horizontal_lines_check_box.is_selected();
        self.all_tables_incl_row_header().for_each(|t| t.set_prop("showHorizontalLines", show));
    }
    fn show_vertical_lines_changed(&self) {
        let show = self.show_vertical_lines_check_box.is_selected();
        self.all_tables_incl_row_header().for_each(|t| t.set_prop("showVerticalLines", show));
    }
    fn intercell_spacing_changed(&self) {
        let size = if self.intercell_spacing_check_box.is_selected() { 1 } else { 0 };
        self.all_tables_incl_row_header().for_each(|t| t.set_prop("intercellSpacing", Dimension::new(size, size)));
    }
    fn red_grid_color_changed(&self) {
        let color = if self.red_grid_color_check_box.is_selected() { Some(Color::RED) } else { ui_manager::get_color("Table.gridColor") };
        self.all_tables_incl_row_header().for_each(|t| t.set_prop("gridColor", color.map_or(Value::Null, Value::from)));
    }
    fn focus_cell_editor_changed(&self) {
        let focus = self.focus_cell_editor_check_box.is_selected();
        self.all_tables().iter().for_each(|t| t.set_prop("surrendersFocusOnKeystroke", focus));
    }
    fn alternating_rows_changed(&self) {
        put_color("Table.alternateRowColor", self.alternating_rows_check_box, Color::ORANGE);
        self.table1_scroll_pane.repaint();
    }
    fn paint_outside_alternate_rows_changed(&self) {
        put_bool("Table.paintOutsideAlternateRows", self.paint_outside_alternate_rows_check_box);
        self.table1_scroll_pane.repaint();
    }
    fn row_header_changed(&self) {
        let sp = self.table1_scroll_pane;
        let corner = self.leading_corner(true);
        if !self.row_header_check_box.is_selected() {
            sp.set_corner(corner, None);
            sp.set_header_view(ROW_HEADER, None);
            if let Some(t) = self.row_header_table1.take() {
                t.dispose();
            }
            return;
        }
        let table = Component::table(Rc::new(TestTableRowHeaderModel(self.table_model.clone())));
        table.set_preferred_scrollable_viewport_size(Dimension::new(scale(50), scale(50)));
        sync_selection(self.table1.row_selection(), table.row_selection());
        sync_selection(table.row_selection(), self.table1.row_selection());
        let r = renderer::new_default_renderer();
        table.set_default_table_renderer(
            ColumnClass::Object,
            Some(Rc::new(move |t, value, st| {
                table::configure_default_renderer(r, t, value, st, ColumnClass::Object);
                r.set_prop("horizontalAlignment", CENTER);
                r
            })),
        );
        sp.set_header_view(ROW_HEADER, Some(table));
        sp.set_corner(corner, table.table_header());
        sp.set_left_to_right_tree(self.this.is_left_to_right());
        self.row_header_table1.set(Some(table));
        self.show_horizontal_lines_changed();
        self.show_vertical_lines_changed();
        self.intercell_spacing_changed();
        self.red_grid_color_changed();
    }
}

const DROP_MODES: [DropMode; 8] = [
    DropMode::UseSelection,
    DropMode::On,
    DropMode::Insert,
    DropMode::InsertRows,
    DropMode::InsertCols,
    DropMode::OnOrInsert,
    DropMode::OnOrInsertRows,
    DropMode::OnOrInsertCols,
];

/// Puts a color into UI defaults if a check box is selected.
fn put_color(key: &str, check_box: Component, color: Color) {
    ui_manager::put(key, if check_box.is_selected() { color.into() } else { Value::Null });
}
fn put_bool(key: &str, check_box: Component) {
    ui_manager::put(key, if check_box.is_selected() { true.into() } else { Value::Null });
}

fn expand_rows(tree: Component, first: usize) {
    for i in (first..tree.tree_rows().len()).rev() {
        tree.expand_row(i);
    }
}

/// Selects some rows if nothing is selected.
fn init_selection(c: Component) {
    let selection = match c.kind() {
        Kind::List => c.list_selection(),
        Kind::Table => c.row_selection(),
        _ => {
            if c.selected_nodes().is_empty() {
                let nodes: Vec<NodeId> = [1, 2, 5].iter().filter_map(|r| c.node_of_row(*r)).collect();
                c.set_selected_nodes(&nodes);
            }
            return;
        }
    };
    if selection.is_empty() {
        selection.add_interval(1, 2);
        selection.add_interval(5, 5);
    }
}

/// Selects the same rows in another table if the selection changes.
fn sync_selection(from: Rc<SelectionModel>, to: Rc<SelectionModel>) {
    let source = Rc::downgrade(&from);
    let to = Rc::downgrade(&to);
    from.add_listener(move || {
        let (Some(from), Some(to)) = (source.upgrade(), to.upgrade()) else { return };
        let indices = from.indices();
        if to.indices() == indices {
            return;
        }
        for i in to.indices().into_iter().filter(|i| !indices.contains(i)) {
            to.remove_interval(i, i);
        }
        for i in indices.into_iter().filter(|i| !to.is_selected(*i)) {
            to.add_interval(i, i);
        }
    });
}

fn random_row_string(row: usize) -> String {
    // the same row always has the same text
    let mut state = (row as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut random = |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 8) % n
    };
    let len = 3 + random(12) as usize;
    let char_at = |i: usize, r: u64| match i {
        0 => (b'A' + r as u8) as char,
        i if len > 6 && i == len / 2 => ' ',
        _ => (b'a' + r as u8) as char,
    };
    (0..len).map(|i| char_at(i, random(26))).collect()
}

fn on_tree_click(tree: Component) {
    flatlaf::ui::add_event_handler(
        tree,
        Rc::new(|tree, e| {
            if let Event::Mouse(m) = e {
                if m.kind == MouseEventKind::Clicked {
                    let closest = tree::closest_row(tree, m.y);
                    let row = closest.filter(|r| tree::row_bounds(tree, *r).is_some_and(|b| b.contains(m.x, m.y)));
                    println!("---- tree mouse clicked {},{} ----", m.x, m.y);
                    println!("        row:   {row:?}");
                    println!("closest row:   {closest:?}");
                }
            }
            false
        }),
    );
}

//---- drag and drop ----

struct DummyTransferHandler;

impl TransferHandler for DummyTransferHandler {
    fn create_transferable(&self, c: Component) -> Option<TransferData> {
        flatlaf::swing::dnd::selected_text(c).map(|_| TransferData::text("dummy"))
    }
    fn can_import(&self, t: &Transfer) -> bool {
        t.data.text.is_some()
    }
    fn import_data(&self, t: &Transfer) -> bool {
        let location: DropLocation = t.location;
        println!("{location:?}");
        false
    }
}

//---- lists ----

fn list_item(index: usize) -> String {
    let n = index + 1;
    match index {
        0..20 if n.is_multiple_of(5) => format!("item {n} ####"),
        0..20 => format!("item {n}"),
        _ => format!("item {n}   {}", random_row_string(index)),
    }
}

/// Colors that depend on the text of the item.
fn test_default_list_cell_renderer() -> list::ListCellRenderer {
    let r = renderer::new_default_renderer();
    Rc::new(move |list, value, st: CellState| {
        list::configure_default_renderer(r, list, value, st);
        let (bg, fg) = match value.as_str() {
            Some("item 2") => (None, Some(Color::BLUE)),
            Some("item 4") => (None, Some(Color::RED)),
            Some("item 3") => (Some(Color::YELLOW), None),
            Some("item 5") => (Some(Color::MAGENTA), None),
            _ => (None, None),
        };
        r.set_background(if st.selected { Some(Color::GREEN) } else { bg.or(list.background()) });
        r.set_foreground(if st.selected { Some(Color::BLUE) } else { fg.or(list.foreground()) });
        r
    })
}

/// Label with own selection colors, and optionally with rounded selection painted by the renderer.
fn label_list_cell_renderer(rounded: bool) -> list::ListCellRenderer {
    let r = Component::label("");
    let state: Rc<Cell<Option<(Component, CellState)>>> = Rc::default();
    if rounded {
        r.set_border(Some(Rc::new(FlatEmptyBorder::new(Insets::new(1, 6, 1, 6)))));
        let state = state.clone();
        r.set_painter(move |g, r| {
            if let Some((list, st)) = state.get().filter(|(_, st)| st.selected) {
                g.set_color(r.background().unwrap_or(Color::GREEN));
                flat::list::paint_cell_selection(list, g, st.index, Rectangle::new(0, 0, r.width(), r.height()));
            }
            r.paint_ui(g);
        });
    } else {
        r.set_opaque(true);
    }
    Rc::new(move |list, value, st| {
        state.set(Some((list, st)));
        r.set_text(value.as_str().unwrap_or_default());
        r.set_background(if st.selected { Some(Color::GREEN) } else { list.background() });
        r.set_foreground(if st.selected { Some(Color::BLUE) } else { list.foreground() });
        r
    })
}

//---- trees ----

fn icon(key: &str) -> Option<Rc<dyn Icon>> {
    ui_manager::get_icon(key)
}

/// Default renderer with colors that depend on the text.
/// Uses icons if `icons` is `Some(true)` or a single icon if it is `Some(false)`.
fn test_default_tree_cell_renderer(icons: Option<bool>) -> tree::TreeCellRenderer {
    Rc::new(move |tree, value, st| {
        let r = tree::configure_default_renderer(tree, value, st);
        let (bg, fg) = match value.as_str() {
            Some("blue") => (None, Some(Color::BLUE)),
            Some("red") => (None, Some(Color::RED)),
            Some("yellow") => (Some(Color::YELLOW), None),
            Some("violet") => (Some(Color::MAGENTA), None),
            _ => (None, None),
        };
        r.put_client_property(tree::BACKGROUND_SELECTION_COLOR, Color::GREEN);
        r.put_client_property(tree::BACKGROUND_NON_SELECTION_COLOR, bg.map_or(Value::Null, Value::from));
        r.set_foreground(if st.selected { Some(Color::BLUE) } else { fg.or_else(|| ui_manager::get_color("Tree.textForeground")) });
        match icons {
            Some(true) if st.leaf => r.set_icon(icon("FileView.floppyDriveIcon")),
            Some(true) if st.expanded => r.set_icon(icon("FileView.computerIcon")),
            Some(true) => r.set_icon(icon("FileView.hardDriveIcon")),
            Some(false) => r.set_icon(icon("FileView.floppyDriveIcon")),
            None => {}
        }
        r
    })
}

fn label_tree_cell_renderer() -> tree::TreeCellRenderer {
    let r = Component::label("");
    Rc::new(move |_, value, _| {
        r.set_text(value.as_str().unwrap_or_default());
        r
    })
}

fn wide_tree_cell_renderer() -> tree::TreeCellRenderer {
    let r = Component::panel(BorderLayout::new(0, 0));
    r.set_opaque(false);
    let label = Component::label("");
    r.add_to(label, BORDER_CENTER);
    let icon_label = Component::label("");
    icon_label.set_icon(icon("FileView.floppyDriveIcon"));
    r.add_to(icon_label, EAST);
    r.set_border(Some(Rc::new(LineBorder::new(Color::RED, 1))));
    Rc::new(move |_, value, _| {
        label.set_text(value.as_str().unwrap_or_default());
        r
    })
}

fn styled_tree_cell_renderer() -> tree::TreeCellRenderer {
    let r = StyledLabel::new("").component();
    Rc::new(move |tree, value, st: TreeCellState| {
        r.set_text(value.as_str().unwrap_or_default());
        r.set_foreground(if st.selected { renderer::selection_colors(tree).1 } else { tree.foreground() });
        r
    })
}

/// Shows a check box before the text.
fn check_box_tree_cell_renderer(state: impl Fn(NodeId) -> TristateState + 'static) -> tree::TreeCellRenderer {
    let r = Component::panel(BorderLayout::new(0, 0));
    r.set_opaque(false);
    let check_box = TristateCheckBox::new("");
    check_box.set_opaque(false);
    r.add_to(check_box.component(), WEST);
    let label = Component::label("");
    r.add_to(label, BORDER_CENTER);
    Rc::new(move |tree, value, st| {
        check_box.set_state(state(st.node));
        check_box.set_enabled(tree.is_enabled());
        label.set_enabled(tree.is_enabled());
        label.set_text(value.as_str().unwrap_or_default());
        label.set_foreground(if st.selected { renderer::selection_colors(tree).1 } else { tree.foreground() });
        r
    })
}

/// Shows check boxes that can be clicked (like `CheckBoxTree` of JIDE).
/// A folder is checked if all its nodes are checked.
fn init_check_box_tree(tree: Component) {
    fn leafs(m: &dyn TreeModel, node: NodeId, result: &mut Vec<NodeId>) {
        if m.is_leaf(node) {
            result.push(node);
        }
        (0..m.child_count(node)).filter_map(|i| m.child(node, i)).for_each(|c| leafs(m, c, result));
    }
    let checked: Rc<RefCell<HashSet<NodeId>>> = Rc::default();
    let state = {
        let checked = checked.clone();
        move |node| {
            let mut nodes = Vec::new();
            leafs(&*tree.tree_model(), node, &mut nodes);
            let checked = checked.borrow();
            match nodes.iter().filter(|n| checked.contains(n)).count() {
                0 => TristateState::Unselected,
                n if n == nodes.len() => TristateState::Selected,
                _ => TristateState::Mixed,
            }
        }
    };
    tree.set_tree_renderer(Some(check_box_tree_cell_renderer(state.clone())));
    let check_box_width = Component::check_box("").preferred_size().width;
    flatlaf::ui::add_event_handler(
        tree,
        Rc::new(move |tree, e| {
            let Event::Mouse(m) = e else { return false };
            if m.kind != MouseEventKind::Pressed || !m.is_left() || !tree.is_enabled() {
                return false;
            }
            let Some(row) = tree::closest_row(tree, m.y) else { return false };
            let (Some(b), Some(node)) = (tree::row_bounds(tree, row), tree.node_of_row(row)) else { return false };
            if !Rectangle::new(b.x, b.y, check_box_width, b.height).contains(m.x, m.y) {
                return false;
            }
            let mut nodes = Vec::new();
            leafs(&*tree.tree_model(), node, &mut nodes);
            if state(node) == TristateState::Selected {
                checked.borrow_mut().retain(|n| !nodes.contains(n));
            } else {
                checked.borrow_mut().extend(nodes);
            }
            tree.repaint();
            true
        }),
    );
}

/// Tree model that adds or removes nodes in steps of 20.
struct TestTreeModel {
    model: DefaultTreeModel,
    row_count: Cell<usize>,
}

impl TestTreeModel {
    fn new(row_count: usize) -> TestTreeModel {
        let m = TestTreeModel { model: DefaultTreeModel::new("JTree"), row_count: Cell::new(0) };
        m.set_row_count(row_count);
        m
    }
    fn set_row_count(&self, row_count: usize) {
        let row_count = row_count.max(20);
        while row_count > self.row_count.get() {
            self.add_twenty_nodes(self.row_count.get());
            self.row_count.set(self.row_count.get() + 20);
        }
        while row_count < self.row_count.get() {
            if let Some(last) = self.model.child(0, self.model.child_count(0) - 1) {
                self.model.remove(last);
            }
            self.row_count.set(self.row_count.get() - 20);
        }
    }
    fn add_twenty_nodes(&self, first_row: usize) {
        let m = &self.model;
        let item = |row| format!("item {row}   {}", random_row_string(row));
        if first_row > 0 {
            let n = m.add(0, item(first_row));
            (1..20).for_each(|i| {
                m.add(n, item(first_row + i));
            });
            return;
        }
        for (name, children) in [
            ("colors", ["blue", "violet", "red", "yellow"]),
            ("sports", ["basketball", "soccer", "football", "hockey"]),
            ("food", ["hot dogs", "pizza", "ravioli", "bananas"]),
        ] {
            let n = m.add(0, name);
            for c in children {
                let n2 = m.add(n, c);
                if c == "pizza" {
                    for p in ["aglio e olio", "calabrese", "infernale", "margherita bianca", "quattro stagioni"] {
                        m.add(n2, format!("pizza {p}"));
                    }
                }
            }
        }
    }
}

impl TreeModel for TestTreeModel {
    fn root(&self) -> Option<NodeId> {
        self.model.root()
    }
    fn parent(&self, node: NodeId) -> Option<NodeId> {
        self.model.parent(node)
    }
    fn child_count(&self, node: NodeId) -> usize {
        self.model.child_count(node)
    }
    fn child(&self, node: NodeId, index: usize) -> Option<NodeId> {
        self.model.child(node, index)
    }
    fn value(&self, node: NodeId) -> Value {
        self.model.value(node)
    }
    fn set_value(&self, node: NodeId, value: Value) {
        self.model.set_value(node, value);
    }
}

//---- tables ----

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];

/// Name, class and whether editable.
const COLUMNS: [(&str, ColumnClass, bool); 6] = [
    ("Not editable", ColumnClass::Object, false),
    ("Text", ColumnClass::Object, true),
    ("Combo", ColumnClass::Object, true),
    ("Combo Editable", ColumnClass::Object, true),
    ("Integer", ColumnClass::Number, true),
    ("Boolean", ColumnClass::Boolean, true),
];

struct TestTableModel {
    row_count: Cell<usize>,
    column_count: Cell<usize>,
    rows: RefCell<Vec<Vec<Value>>>,
}

impl TestTableModel {
    fn new(row_count: usize) -> TestTableModel {
        TestTableModel { row_count: Cell::new(row_count), column_count: Cell::new(COLUMNS.len()), rows: RefCell::default() }
    }
    fn with_row<R>(&self, row: usize, f: impl FnOnce(&mut Vec<Value>) -> R) -> R {
        let mut rows = self.rows.borrow_mut();
        for i in rows.len()..=row {
            let text = if i < 12 { format!("item {}", i + 1) } else { format!("item {}   {}", i + 1, random_row_string(i)) };
            let mut r = vec![Value::Null; COLUMNS.len()];
            r[0] = Value::str(&text);
            if let Some(month) = MONTHS.get(i) {
                r[2] = Value::str(month);
            }
            if i < 2 {
                r[1] = Value::str(&format!("item {}b", i + 1));
                r[3] = Value::str(MONTHS[6 + i]);
                r[4] = Value::Int([123, 456][i]);
            }
            if i == 1 {
                r[5] = true.into();
            }
            rows.push(r);
        }
        f(&mut rows[row])
    }
}

impl TableModel for TestTableModel {
    fn row_count(&self) -> usize {
        self.row_count.get()
    }
    fn column_count(&self) -> usize {
        self.column_count.get()
    }
    fn column_name(&self, column: usize) -> String {
        COLUMNS[column].0.to_string()
    }
    fn column_class(&self, column: usize) -> ColumnClass {
        COLUMNS[column].1
    }
    fn value_at(&self, row: usize, column: usize) -> Value {
        self.with_row(row, |r| r[column].clone())
    }
    fn is_cell_editable(&self, _row: usize, column: usize) -> bool {
        COLUMNS[column].2
    }
    fn set_value_at(&self, value: Value, row: usize, column: usize) {
        self.with_row(row, |r| r[column] = value);
    }
}

/// Shows row numbers.
struct TestTableRowHeaderModel(Rc<TestTableModel>);

impl TableModel for TestTableRowHeaderModel {
    fn row_count(&self) -> usize {
        self.0.row_count()
    }
    fn column_count(&self) -> usize {
        1
    }
    fn column_name(&self, _column: usize) -> String {
        "Row #".to_string()
    }
    fn value_at(&self, row: usize, _column: usize) -> Value {
        Value::Int(row as i32 + 1)
    }
}

fn init_table_editors(table: Component) {
    let combo_box = |editable: bool| {
        let c = Component::combo_box(strings(&MONTHS));
        c.set_editable(editable);
        Rc::new(DefaultCellEditor::new(c))
    };
    if let Some(c) = table.table_column(2) {
        *c.renderer.borrow_mut() = Some(combo_box_table_cell_renderer());
        *c.editor.borrow_mut() = Some(combo_box(false));
    }
    if let Some(c) = table.table_column(3) {
        *c.editor.borrow_mut() = Some(combo_box(true));
    }
}

fn combo_box_table_cell_renderer() -> table::TableCellRenderer {
    let r = Component::combo_box(strings(&[]));
    Rc::new(move |table, value, st: TableCellState| {
        r.set_combo_items(vec![value.clone()]);
        let (bg, fg) = if st.selected { renderer::selection_colors(table) } else { (table.background(), table.foreground()) };
        r.set_background(bg);
        r.set_foreground(fg);
        r.set_border(None);
        r
    })
}

/// Colors some cells of a table (like `JXTable.setHighlighters()`).
fn init_highlighters(table: Component) {
    for class in [ColumnClass::Object, ColumnClass::Number, ColumnClass::Boolean] {
        let r = renderer::new_default_renderer();
        table.set_default_table_renderer(
            class,
            Some(Rc::new(move |table, value, st| {
                table::configure_default_renderer(r, table, value, st, class);
                r.set_prop("horizontalAlignment", match class {
                    ColumnClass::Number => RIGHT,
                    ColumnClass::Boolean => CENTER,
                    _ => LEADING,
                });
                let row = st.row.unwrap_or(0);
                let starts_with_j = table.table_model().value_at(table.convert_row_to_model(row), 2).as_str().is_some_and(|s| s.starts_with('J'));
                if starts_with_j {
                    r.set_foreground(Some(Color::MAGENTA));
                }
                if !st.selected && row % 2 == 1 {
                    r.set_background(ui_manager::get_color("UIColorHighlighter.stripingBackground"));
                    r.set_opaque(true);
                }
                r
            })),
        );
    }
}
