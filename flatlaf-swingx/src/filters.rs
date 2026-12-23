//! Row filters (`RowFilters` and `javax.swing.RowFilter`).

use std::cmp::Ordering;
use std::rc::Rc;

use flatlaf::swing::table::compare;
use flatlaf::Value;
use regex::Regex;

/// A row of the model.
pub struct RowEntry<'a> {
    pub row: usize,
    pub columns: usize,
    pub(crate) value: &'a dyn Fn(usize) -> Value,
    pub(crate) text: &'a dyn Fn(usize) -> String,
}

impl RowEntry<'_> {
    pub fn value(&self, column: usize) -> Value {
        (self.value)(column)
    }
    /// The text as shown in the table.
    pub fn text(&self, column: usize) -> String {
        (self.text)(column)
    }
}

/// Decides whether a row is shown.
pub type RowFilter = Rc<dyn Fn(&RowEntry) -> bool>;

fn any(e: &RowEntry, columns: &[usize], f: impl Fn(usize) -> bool) -> bool {
    if columns.is_empty() { (0..e.columns).any(f) } else { columns.iter().filter(|c| **c < e.columns).any(|c| f(*c)) }
}

/// Rows with a text that contains the expression in any of the columns
/// (all columns if none are given).
pub fn regex(regex: Regex, columns: &[usize]) -> RowFilter {
    let columns = columns.to_vec();
    Rc::new(move |e| any(e, &columns, |c| regex.is_match(&e.text(c))))
}
/// Rows with a value that is less than, equal to or greater than the given number or text.
pub fn compare_to(order: Ordering, value: impl Into<Value>, columns: &[usize]) -> RowFilter {
    let (value, columns) = (value.into(), columns.to_vec());
    Rc::new(move |e| any(e, &columns, |c| !e.value(c).is_null() && compare(&e.value(c), &value) == order))
}
pub fn not(f: RowFilter) -> RowFilter {
    Rc::new(move |e| !f(e))
}
pub fn and(f: Vec<RowFilter>) -> RowFilter {
    Rc::new(move |e| f.iter().all(|f| f(e)))
}
pub fn or(f: Vec<RowFilter>) -> RowFilter {
    Rc::new(move |e| f.iter().any(|f| f(e)))
}
