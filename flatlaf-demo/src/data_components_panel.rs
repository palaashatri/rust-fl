use flatlaf::laf::is_laf_dark;
use flatlaf::swing::table::{ColumnClass, DefaultCellEditor, RowSorter};
use flatlaf::util::color_functions::{darken, lighten};

use flatlaf::swing::dnd::{self, DropMode, Transfer, TransferData, TransferHandler};

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub list1: Component,
    pub list3: Component,
    pub list2: Component,
    pub list_alternating_rows_check_box: Component,
    pub tree1: Component,
    pub tree3: Component,
    pub tree2: Component,
    pub tree_wide_selection_check_box: Component,
    pub tree_alternating_rows_check_box: Component,
    pub table1: Component,
    pub rounded_selection_check_box: Component,
    pub show_horizontal_lines_check_box: Component,
    pub show_vertical_lines_check_box: Component,
    pub intercell_spacing_check_box: Component,
    pub red_grid_color_check_box: Component,
    pub row_selection_check_box: Component,
    pub column_selection_check_box: Component,
    pub alternating_rows_check_box: Component,
    pub dnd_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label1 = Component::label("");
        let label2 = Component::label("");
        let label3 = Component::label("");
        let list_label = Component::label("");
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let list1 = Component::list([] as [&str; 0]);
        let scroll_pane6 = Component::new(Kind::ScrollPane);
        let list3 = Component::list([] as [&str; 0]);
        let scroll_pane2 = Component::new(Kind::ScrollPane);
        let list2 = Component::list([] as [&str; 0]);
        let list_options_panel = Component::panel(FlowLayout::centered());
        let list_alternating_rows_check_box = Component::check_box("");
        let tree_label = Component::label("");
        let scroll_pane3 = Component::new(Kind::ScrollPane);
        let tree1 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let scroll_pane7 = Component::new(Kind::ScrollPane);
        let tree3 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let scroll_pane4 = Component::new(Kind::ScrollPane);
        let tree2 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let tree_options_panel = Component::panel(FlowLayout::centered());
        let tree_wide_selection_check_box = Component::check_box("");
        let tree_alternating_rows_check_box = Component::check_box("");
        let table_label = Component::label("");
        let scroll_pane5 = Component::new(Kind::ScrollPane);
        let table1 = Component::table(Rc::new(DefaultTableModel::default()));
        let table_options_panel = Component::panel(FlowLayout::centered());
        let rounded_selection_check_box = Component::check_box("");
        let show_horizontal_lines_check_box = Component::check_box("");
        let show_vertical_lines_check_box = Component::check_box("");
        let intercell_spacing_check_box = Component::check_box("");
        let red_grid_color_check_box = Component::check_box("");
        let row_selection_check_box = Component::check_box("");
        let column_selection_check_box = Component::check_box("");
        let alternating_rows_check_box = Component::check_box("");
        let dnd_check_box = Component::check_box("");
        let popup_menu2 = Component::new_popup_menu();
        let menu_item3 = Component::menu_item("");
        let menu_item4 = Component::menu_item("");
        let menu_item5 = Component::menu_item("");
        let menu_item6 = Component::menu_item("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[][150,fill][150,fill][150,fill][fill]",
            "[][150,grow,sizegroup 1,fill][150,grow,sizegroup 1,fill][150,grow,fill]",
        )));
        label1.set_text("Square Selection");
        this.add_to(label1, "cell 1 0");
        label2.set_text("Rounded Selection");
        this.add_to(label2, "cell 2 0");
        label3.set_text("Disabled");
        this.add_to(label3, "cell 3 0");
        list_label.set_text("JList:");
        this.add_to(list_label, "cell 0 1,aligny top,growy 0");
        list1.set_list_items((1..=15).map(|i| Value::str(&format!("item {i}"))).collect());
        list1.set_component_popup_menu(Some(popup_menu2));
        scroll_pane1.set_viewport_view(Some(list1));
        this.add_to(scroll_pane1, "cell 1 1");
        list3.set_component_popup_menu(Some(popup_menu2));
        scroll_pane6.set_viewport_view(Some(list3));
        this.add_to(scroll_pane6, "cell 2 1");
        list2.set_enabled(false);
        scroll_pane2.set_viewport_view(Some(list2));
        this.add_to(scroll_pane2, "cell 3 1");
        list_options_panel.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill]",
            "[]",
        )));
        list_alternating_rows_check_box.set_text("alternating rows");
        list_options_panel.add_to(list_alternating_rows_check_box, "cell 0 0");
        this.add_to(list_options_panel, "cell 4 1");
        tree_label.set_text("JTree:");
        this.add_to(tree_label, "cell 0 2,aligny top,growy 0");
        tree1.set_prop("showsRootHandles", true);
        tree1.set_editable(true);
        tree1.set_tree_model(Rc::new(create_tree_model()));
        tree1.set_component_popup_menu(Some(popup_menu2));
        scroll_pane3.set_viewport_view(Some(tree1));
        this.add_to(scroll_pane3, "cell 1 2");
        tree3.set_prop("showsRootHandles", true);
        tree3.set_editable(true);
        tree3.set_component_popup_menu(Some(popup_menu2));
        scroll_pane7.set_viewport_view(Some(tree3));
        this.add_to(scroll_pane7, "cell 2 2");
        tree2.set_enabled(false);
        scroll_pane4.set_viewport_view(Some(tree2));
        this.add_to(scroll_pane4, "cell 3 2");
        tree_options_panel.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill]",
            "[]0[]",
        )));
        tree_wide_selection_check_box.set_text("wide selection");
        tree_wide_selection_check_box.set_selected(true);
        tree_options_panel.add_to(tree_wide_selection_check_box, "cell 0 0");
        tree_alternating_rows_check_box.set_text("alternating rows");
        tree_options_panel.add_to(tree_alternating_rows_check_box, "cell 0 1");
        this.add_to(tree_options_panel, "cell 4 2");
        table_label.set_text("JTable:");
        this.add_to(table_label, "cell 0 3,aligny top,growy 0");
        table1.set_table_model(Rc::new(create_table_model()));
        set_month_editor(table1, 2, false);
        set_month_editor(table1, 3, true);
        table1.set_row_sorter(Some(Rc::new(RowSorter::new())));
        table1.set_component_popup_menu(Some(popup_menu2));
        scroll_pane5.set_viewport_view(Some(table1));
        this.add_to(scroll_pane5, "cell 1 3 3 1,width 300");
        table_options_panel.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[]",
            "[]0[]0[]0[]0[]0[]0[]0[]0[]0",
        )));
        rounded_selection_check_box.set_text("rounded selection");
        table_options_panel.add_to(rounded_selection_check_box, "cell 0 0");
        show_horizontal_lines_check_box.set_text("show horizontal lines");
        table_options_panel.add_to(show_horizontal_lines_check_box, "cell 0 1");
        show_vertical_lines_check_box.set_text("show vertical lines");
        table_options_panel.add_to(show_vertical_lines_check_box, "cell 0 2");
        intercell_spacing_check_box.set_text("intercell spacing");
        table_options_panel.add_to(intercell_spacing_check_box, "cell 0 3");
        red_grid_color_check_box.set_text("red grid color");
        table_options_panel.add_to(red_grid_color_check_box, "cell 0 4");
        row_selection_check_box.set_text("row selection");
        row_selection_check_box.set_selected(true);
        table_options_panel.add_to(row_selection_check_box, "cell 0 5");
        column_selection_check_box.set_text("column selection");
        table_options_panel.add_to(column_selection_check_box, "cell 0 6");
        alternating_rows_check_box.set_text("alternating rows");
        table_options_panel.add_to(alternating_rows_check_box, "cell 0 7");
        dnd_check_box.set_text("enable drag and drop");
        dnd_check_box.set_mnemonic('D');
        table_options_panel.add_to(dnd_check_box, "cell 0 8");
        this.add_to(table_options_panel, "cell 4 3");
        menu_item3.set_text("Some Action");
        popup_menu2.add(menu_item3);
        menu_item4.set_text("More Action");
        popup_menu2.add(menu_item4);
        popup_menu2.add_separator();
        menu_item5.set_text("No Action");
        popup_menu2.add(menu_item5);
        menu_item6.set_text("Noop Action");
        popup_menu2.add(menu_item6);
        Form {
            this,
            list1,
            list3,
            list2,
            list_alternating_rows_check_box,
            tree1,
            tree3,
            tree2,
            tree_wide_selection_check_box,
            tree_alternating_rows_check_box,
            table1,
            rounded_selection_check_box,
            show_horizontal_lines_check_box,
            show_vertical_lines_check_box,
            intercell_spacing_check_box,
            red_grid_color_check_box,
            row_selection_check_box,
            column_selection_check_box,
            alternating_rows_check_box,
            dnd_check_box,
        }
    }
}

pub struct DataComponentsPanel {
    form: Form,
}

impl Deref for DataComponentsPanel {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl DataComponentsPanel {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [list_alternating_rows_check_box] => list_alternating_rows_changed);
        connect!(self, on_action, [tree_wide_selection_check_box] => tree_wide_selection_changed);
        connect!(self, on_action, [tree_alternating_rows_check_box] => tree_alternating_rows_changed);
        connect!(self, on_action, [rounded_selection_check_box] => rounded_selection_changed);
        connect!(self, on_action, [show_horizontal_lines_check_box] => show_horizontal_lines_changed);
        connect!(self, on_action, [show_vertical_lines_check_box] => show_vertical_lines_changed);
        connect!(self, on_action, [intercell_spacing_check_box] => intercell_spacing_changed);
        connect!(self, on_action, [red_grid_color_check_box] => red_grid_color_changed);
        connect!(self, on_action, [row_selection_check_box] => row_selection_changed);
        connect!(self, on_action, [column_selection_check_box] => column_selection_changed);
        connect!(self, on_action, [alternating_rows_check_box] => alternating_rows_changed);
        connect!(self, on_action, [dnd_check_box] => dnd_changed);
    }
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

fn create_tree_model() -> DefaultTreeModel {
    let m = DefaultTreeModel::new("JTree");
    let root = 0;
    let add = |name: &str, children: &[&str]| {
        let n = m.add(root, name);
        for c in children {
            m.add(n, *c);
        }
        n
    };
    add("colors", &["blue", "violet", "red", "yellow"]);
    add("sports", &["basketball", "soccer", "football", "hockey"]);
    let food = add("food", &["hot dogs"]);
    let pizza = m.add(food, "pizza");
    m.add(pizza, "pizza aglio e olio");
    m.add(pizza, "pizza margherita bianca");
    m.add(food, "ravioli");
    m.add(food, "bananas");
    m
}

fn create_table_model() -> DefaultTableModel {
    let rows = MONTHS.iter().enumerate().map(|(i, month)| {
        let mut row = vec![Value::str(&format!("item {}", i + 1)), Value::Null, Value::str(month), Value::Null, Value::Null, Value::Null];
        match i {
            0 => {
                row[1] = Value::str("item 1b");
                row[3] = Value::str("July");
                row[4] = Value::Int(123);
            }
            1 => {
                row[1] = Value::str("item 2b");
                row[3] = Value::str("August");
                row[4] = Value::Int(456);
                row[5] = Value::Bool(true);
            }
            _ => {}
        }
        row
    });
    use ColumnClass::*;
    DefaultTableModel::new(&["Not editable", "Text", "Combo", "Combo Editable", "Integer", "Boolean"], rows.collect())
        .with_classes(&[Object, Object, Object, Object, Number, Boolean])
        .with_editable(&[false, true, true, true, true, true])
}

fn set_month_editor(table: Component, column: usize, editable: bool) {
    let combo_box = Component::combo_box(MONTHS);
    combo_box.set_prop("editable", editable);
    if let Some(c) = table.table_column(column) {
        *c.editor.borrow_mut() = Some(Rc::new(DefaultCellEditor::new(combo_box)));
    }
}

impl DataComponentsPanel {
    pub fn new() -> Rc<DataComponentsPanel> {
        let t = Rc::new(DataComponentsPanel { form: Form::new(Component::panel(FlowLayout::centered())) });
        t.connect();
        let weak = Rc::downgrade(&t);
        t.table1.add_property_listener(Rc::new(move |_, name, _, _| {
            let Some(t) = weak.upgrade() else { return };
            match name {
                "showHorizontalLines" => t.show_horizontal_lines_check_box.set_selected(t.table1.prop_bool("showHorizontalLines")),
                "showVerticalLines" => t.show_vertical_lines_check_box.set_selected(t.table1.prop_bool("showVerticalLines")),
                "intercellSpacing" => t.intercell_spacing_check_box.set_selected(flatlaf::swing::table::spacing(t.table1).height != 0),
                _ => {}
            }
        }));

        // copy models from the first list and tree
        for l in [t.list2, t.list3] {
            l.set_list_items(t.list1.list_items());
        }
        for tr in [t.tree2, t.tree3] {
            tr.set_tree_model(t.tree1.tree_model());
        }

        // select some items to better see differences between LaFs
        for l in [t.list1, t.list3] {
            let sel = l.list_selection();
            sel.set_interval(1, 1);
            sel.add_interval(4, 5);
        }
        for tr in [t.tree1, t.tree3] {
            tr.expand_row(1);
            let nodes: Vec<_> = [1, 4, 5].iter().filter_map(|&row| tr.node_of_row(row)).collect();
            tr.set_selected_nodes(&nodes);
        }
        t.tree2.expand_row(1);
        t.table1.row_selection().add_interval(1, 1);

        // rounded selection
        for c in [t.list3, t.tree3] {
            c.put_client_property(STYLE, "selectionInsets: 0,1,0,1; selectionArc: 6");
        }
        t
    }

    fn list_alternating_rows_changed(&self) {
        put_alternate_row_color("List.alternateRowColor", self.list_alternating_rows_check_box, self.list1);
        for c in [self.list1, self.list2, self.list3] {
            c.update_ui();
            c.repaint();
        }
    }

    fn tree_wide_selection_changed(&self) {
        for c in [self.tree1, self.tree2, self.tree3] {
            c.put_client_property(TREE_WIDE_SELECTION, self.tree_wide_selection_check_box.is_selected());
        }
    }

    fn tree_alternating_rows_changed(&self) {
        put_alternate_row_color("Tree.alternateRowColor", self.tree_alternating_rows_check_box, self.tree1);
        for c in [self.tree1, self.tree2, self.tree3] {
            c.update_ui();
            c.repaint();
        }
    }

    fn dnd_changed(&self) {
        let dnd = self.dnd_check_box.is_selected();
        for c in [self.list1, self.list2, self.list3, self.tree1, self.tree2, self.tree3, self.table1] {
            c.set_prop("dragEnabled", dnd);
            c.set_drop_mode(if dnd { DropMode::OnOrInsert } else { DropMode::UseSelection });
            c.set_transfer_handler(dnd.then(|| Rc::new(DummyTransferHandler) as Rc<dyn TransferHandler>));
        }
    }

    fn row_selection_changed(&self) {
        self.table1.set_prop("rowSelectionAllowed", self.row_selection_check_box.is_selected());
        self.rounded_selection_changed();
    }

    fn column_selection_changed(&self) {
        self.table1.set_prop("columnSelectionAllowed", self.column_selection_check_box.is_selected());
        self.rounded_selection_changed();
    }

    fn show_horizontal_lines_changed(&self) {
        self.table1.set_prop("showHorizontalLines", self.show_horizontal_lines_check_box.is_selected());
    }

    fn show_vertical_lines_changed(&self) {
        self.table1.set_prop("showVerticalLines", self.show_vertical_lines_check_box.is_selected());
    }

    fn intercell_spacing_changed(&self) {
        let s = if self.intercell_spacing_check_box.is_selected() { 1 } else { 0 };
        self.table1.set_prop("intercellSpacing", Dimension::new(s, s));
    }

    fn red_grid_color_changed(&self) {
        let color = if self.red_grid_color_check_box.is_selected() { Some(Color::RED) } else { ui_manager::get_color("Table.gridColor") };
        self.table1.set_prop("gridColor", color);
    }

    fn rounded_selection_changed(&self) {
        let style = self.rounded_selection_check_box.is_selected().then(|| {
            if self.row_selection_check_box.is_selected() {
                "selectionArc: 6; selectionInsets: 0,1,0,1"
            } else {
                "selectionArc: 6"
            }
        });
        self.table1.put_client_property(STYLE, style);
    }

    fn alternating_rows_changed(&self) {
        put_alternate_row_color("Table.alternateRowColor", self.alternating_rows_check_box, self.table1);
        self.table1.repaint();
    }
}

/// Uses a color that depends on the background of a component.
fn put_alternate_row_color(key: &str, check_box: Component, c: Component) {
    let value = if check_box.is_selected() {
        Value::active(move || {
            let background = if c.is_alive() { c.background() } else { None };
            background.map_or(Value::Null, |b| Value::color(if is_laf_dark() { lighten(b, 0.05) } else { darken(b, 0.05) }))
        })
    } else {
        Value::Null
    };
    ui_manager::put(key, value);
}

/// Shows a message with the drop location.
struct DummyTransferHandler;

impl TransferHandler for DummyTransferHandler {
    fn create_transferable(&self, c: Component) -> Option<TransferData> {
        dnd::selected_text(c).map(|_| TransferData::text("dummy"))
    }
    fn can_import(&self, t: &Transfer) -> bool {
        t.data.text.is_some()
    }
    fn import_data(&self, t: &Transfer) -> bool {
        let message = format!("{:?}", t.location);
        invoke_later(move || {
            option_pane::show_message_dialog(None, message.as_str(), Some("Drop"), PLAIN_MESSAGE);
        });
        false
    }
}
