//! Row heights that fit to the content, and an editor for numbers (`TableUtilities`, `TableRowHeightController`, `NumberEditorExt`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::swing::constants::RIGHT;
use flatlaf::swing::table::{self, TableCellEditor};
use flatlaf::swing::text::Formatter;
use flatlaf::ui::border::LineBorder;
use flatlaf::{Color, Component, Value};

use crate::number_format::StrictNumberFormatter;

/// Height that is needed for the highest cell of a row.
pub fn preferred_row_height(t: Component, row: usize) -> i32 {
    let gap = t.prop("intercellSpacing").as_dimension().map_or(0, |d| d.height);
    let cells = (0..t.column_count()).map(|c| table::prepare_renderer(t, row, c).preferred_size().height + gap);
    cells.max().filter(|h| *h > 0).unwrap_or_else(|| t.row_height(row))
}
pub fn set_preferred_row_height(t: Component, row: usize) {
    let h = preferred_row_height(t, row);
    if h != t.row_height(row) {
        t.set_row_height(row, h);
    }
}
pub fn set_preferred_row_heights(t: Component) {
    (0..t.row_count()).for_each(|r| set_preferred_row_height(t, r));
}

/// Keeps the heights of all rows of a table at their preferred heights if the data is changed (`TableRowHeightController`).
/// This is slow for tables with many rows.
pub struct RowHeightController {
    active: Rc<Cell<bool>>,
}

impl RowHeightController {
    pub fn install(t: Component) -> RowHeightController {
        let active = Rc::new(Cell::new(true));
        let a = active.clone();
        t.on_change(move |t| {
            if a.get() {
                set_preferred_row_heights(t);
            }
        });
        let a = active.clone();
        t.add_property_listener(Rc::new(move |t, name, _, _| {
            if a.get() && matches!(name, "model" | "font" | "UI") {
                set_preferred_row_heights(t);
            }
        }));
        set_preferred_row_heights(t);
        RowHeightController { active }
    }
    /// Stops updating. The current heights are kept.
    pub fn release(self) {
        self.active.set(false);
    }
}

/// Uses a formatted text field to edit numbers (`NumberEditorExt`). Invalid numbers, and numbers that are not in the range
/// of the formatter, can not be entered. An empty text is [`Value::Null`].
pub struct NumberCellEditor {
    field: Component,
    formatter: StrictNumberFormatter,
}

impl NumberCellEditor {
    pub fn new(formatter: StrictNumberFormatter) -> NumberCellEditor {
        let field = Component::formatted_text_field(Rc::new(formatter), Value::Null);
        field.set_prop("horizontalAlignment", RIGHT);
        field.set_name(Some("Table.editor"));
        NumberCellEditor { field, formatter }
    }
}

impl TableCellEditor for NumberCellEditor {
    fn component(&self, _table: Component, value: &Value, _row: usize, _column: usize) -> Component {
        self.field.set_border(Some(Rc::new(LineBorder::new(Color::BLACK, 1))));
        self.field.set_field_value(value.clone());
        // also for invalid values
        self.field.set_text(&self.formatter.value_to_string(value));
        self.field
    }
    fn value(&self) -> Option<Value> {
        let text = self.field.text();
        if text.is_empty() {
            return Some(Value::Null);
        }
        let v = self.formatter.string_to_value(&text);
        if v.is_none() {
            self.field.set_border(Some(Rc::new(LineBorder::new(Color::RED, 1))));
        }
        v
    }
    fn dispose(&self) {
        self.field.dispose();
    }
}
