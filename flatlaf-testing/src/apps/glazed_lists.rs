//! Table that can be sorted by several columns (port of `FlatGlazedListsTest`).
//!
//! The Java version uses the library Glazed Lists. Here, the sorting strategy `MULTIPLE_COLUMN_MOUSE` of that library
//! is implemented with the row sorter: a click on a column header adds the column to the sort columns or
//! reverses its order; a double-click sorts only by that column.

use super::prelude::*;
use flatlaf::swing::table::{RowSorter, SortOrder};
use flatlaf::swing::table_header;

struct Item(&'static str, Option<&'static str>, &'static str, Option<i32>, Option<bool>);

const ITEMS: &[Item] = &[
    Item("item 1", Some("item 1b"), "January", Some(123), None),
    Item("item 2", Some("item 2b"), "February", Some(456), Some(true)),
    Item("item 3", None, "March", None, Some(false)),
    Item("item 4", None, "April", Some(234), Some(true)),
    Item("item 5", None, "May", None, Some(false)),
    Item("item 6", None, "June", None, None),
    Item("item 7", None, "July", None, None),
    Item("item 8", None, "August", None, None),
    Item("item 9", None, "September", None, None),
    Item("item 10", None, "October", None, None),
    Item("item 11", None, "November", None, None),
    Item("item 12", None, "December", None, None),
];
const COLUMN_NAMES: [&str; 5] = ["Name", "Description", "Month", "Integer", "Boolean"];

impl Item {
    fn values(&self) -> Vec<Value> {
        let text = |s: Option<&str>| s.map_or(Value::Null, Value::str);
        vec![text(Some(self.0)), text(self.1), text(Some(self.2)), self.3.map_or(Value::Null, Value::Int), self.4.map_or(Value::Null, Value::Bool)]
    }
}

/// New sort columns after a click on the header of a column (model index).
fn sort_keys_after_click(mut keys: Vec<(usize, SortOrder)>, column: usize, click_count: i32) -> Vec<(usize, SortOrder)> {
    if click_count == 2 {
        return vec![(column, SortOrder::Ascending)];
    }
    match keys.iter_mut().find(|k| k.0 == column) {
        Some(k) => {
            k.1 = if k.1 == SortOrder::Ascending { SortOrder::Descending } else { SortOrder::Ascending };
            keys
        }
        None => {
            keys.push((column, SortOrder::Ascending));
            keys
        }
    }
}

/// `TableComparatorChooser.install()`
fn install_multiple_column_sorting(table: Component) {
    let sorter = Rc::new(RowSorter::new());
    for column in 0..table.column_count() {
        // sorting is not changed by the table header
        sorter.set_sortable(column, false);
    }
    table.set_row_sorter(Some(sorter.clone()));
    let Some(header) = table.table_header() else { return };
    flatlaf::ui::add_event_handler(
        header,
        Rc::new(move |h, e| {
            if let Event::Mouse(m) = e {
                if m.kind == MouseEventKind::Clicked && m.is_left() {
                    if let Some(c) = table_header::column_at(h, m.x) {
                        table.set_sort_keys(sort_keys_after_click(sorter.sort_keys(), table.convert_column_to_model(c), m.click_count));
                        h.repaint();
                    }
                }
            }
            false
        }),
    );
}

pub struct FlatGlazedListsTest;

impl FlatGlazedListsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| {
            let items_table = Component::table(Rc::new(DefaultTableModel::new(&COLUMN_NAMES, ITEMS.iter().map(Item::values).collect())));
            install_multiple_column_sorting(items_table);
            items_table.set_sort_keys(vec![(0, SortOrder::Ascending)]);

            let this = test_panel();
            this.set_layout(Some(MigLayout::new("insets dialog,hidemode 3", "[grow,fill]", "[grow,fill]")));
            this.add_to(Component::scroll_pane(items_table), "cell 0 0,growx,width 300");
            this
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SortOrder::{Ascending, Descending};

    #[test]
    fn click_on_header() {
        let keys = sort_keys_after_click(vec![(0, Ascending)], 4, 1);
        assert_eq!(keys, vec![(0, Ascending), (4, Ascending)]);
        let keys = sort_keys_after_click(keys, 0, 1);
        assert_eq!(keys, vec![(0, Descending), (4, Ascending)]);
        let keys = sort_keys_after_click(keys, 4, 1);
        assert_eq!(keys, vec![(0, Descending), (4, Descending)]);
        assert_eq!(sort_keys_after_click(keys, 4, 2), vec![(4, Ascending)]);
    }
}
