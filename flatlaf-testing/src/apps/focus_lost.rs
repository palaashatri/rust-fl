//! Selection of lists, trees and tables that lost the focus (port of `FlatFocusLostTest`).

use super::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub list1: Component,
    pub list2: Component,
    pub list3: Component,
    pub tree1: Component,
    pub tree2: Component,
    pub tree3: Component,
    pub table1: Component,
    pub table2: Component,
    pub table3: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label2 = Component::label("");
        let label3 = Component::label("");
        let label4 = Component::label("");
        let label1 = Component::label("");
        let list1 = Component::list([] as [&str; 0]);
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let list2 = Component::list([] as [&str; 0]);
        let scroll_pane2 = Component::new(Kind::ScrollPane);
        let list3 = Component::list([] as [&str; 0]);
        let label5 = Component::label("");
        let tree1 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let scroll_pane3 = Component::new(Kind::ScrollPane);
        let tree2 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let scroll_pane4 = Component::new(Kind::ScrollPane);
        let tree3 = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let label6 = Component::label("");
        let table1 = Component::table(Rc::new(DefaultTableModel::default()));
        let scroll_pane5 = Component::new(Kind::ScrollPane);
        let table2 = Component::table(Rc::new(DefaultTableModel::default()));
        let scroll_pane6 = Component::new(Kind::ScrollPane);
        let table3 = Component::table(Rc::new(DefaultTableModel::default()));
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[fill][sizegroup 1,fill][sizegroup 1,fill][sizegroup 1,fill]",
            "[][150,fill][150,fill][150,fill]",
        )));
        label2.set_text("no scroll pane");
        this.add_to(label2, "cell 1 0");
        label3.set_text("scroll pane");
        this.add_to(label3, "cell 2 0");
        label4.set_text("scroll pane with empty border");
        this.add_to(label4, "cell 3 0");
        label1.set_text("JList:");
        this.add_to(label1, "cell 0 1");
        this.add_to(list1, "cell 1 1");
        scroll_pane1.set_viewport_view(Some(list2));
        this.add_to(scroll_pane1, "cell 2 1");
        scroll_pane2.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(5, 5, 5, 5)))));
        scroll_pane2.set_viewport_view(Some(list3));
        this.add_to(scroll_pane2, "cell 3 1");
        label5.set_text("JTree:");
        this.add_to(label5, "cell 0 2");
        this.add_to(tree1, "cell 1 2");
        scroll_pane3.set_viewport_view(Some(tree2));
        this.add_to(scroll_pane3, "cell 2 2");
        scroll_pane4.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(5, 5, 5, 5)))));
        scroll_pane4.set_viewport_view(Some(tree3));
        this.add_to(scroll_pane4, "cell 3 2");
        label6.set_text("JTable:");
        this.add_to(label6, "cell 0 3");
        table1.set_preferred_scrollable_viewport_size(Dimension::new(100, 150));
        this.add_to(table1, "cell 1 3");
        table2.set_preferred_scrollable_viewport_size(Dimension::new(100, 150));
        scroll_pane5.set_viewport_view(Some(table2));
        this.add_to(scroll_pane5, "cell 2 3");
        scroll_pane6.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(5, 5, 5, 5)))));
        table3.set_preferred_scrollable_viewport_size(Dimension::new(100, 150));
        scroll_pane6.set_viewport_view(Some(table3));
        this.add_to(scroll_pane6, "cell 3 3");
        Form {
            this,
            list1,
            list2,
            list3,
            tree1,
            tree2,
            tree3,
            table1,
            table2,
            table3,
        }
    }
}

pub struct FlatFocusLostTest {
    form: Form,
}

impl Deref for FlatFocusLostTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatFocusLostTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatFocusLostTest> {
        let t = Rc::new(FlatFocusLostTest { form: Form::new(test_panel()) });
        for list in [t.list1, t.list2, t.list3] {
            list.set_list_items((1..=8).map(|i| Value::from(format!("item {i}"))).collect());
            list.list_selection().set_interval(2, 5);
        }
        for tree in [t.tree1, t.tree2, t.tree3] {
            tree.expand_row(1);
            tree.set_selected_rows(2, 5);
        }
        let rows = (0..8).map(|r| (0..2).map(|c| Value::from(format!("item {r},{c}"))).collect()).collect();
        let model = Rc::new(DefaultTableModel::new(&["A", "B"], rows));
        for table in [t.table1, t.table2, t.table3] {
            table.set_table_model(model.clone());
            table.row_selection().set_interval(2, 5);
        }
        t
    }
}
