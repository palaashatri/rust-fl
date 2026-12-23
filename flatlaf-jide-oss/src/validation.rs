//! Validation of changed values (`com.jidesoft.validation`).

use std::rc::Rc;

use flatlaf::{Component, Value};

/// What an editor does if its value is not valid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FailBehavior {
    /// Stops editing and uses the old value.
    #[default]
    Revert,
    /// Continues editing.
    Persist,
    /// Stops editing and removes the value.
    Reset,
}

/// Result of a validation.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidationResult {
    pub id: i32,
    pub valid: bool,
    pub message: Option<String>,
    pub fail_behavior: FailBehavior,
    /// Value that is used instead of the validated one; can be `Some(Value::Null)`.
    pub new_value: Option<Value>,
    /// Columns with wrong values, if a row was validated.
    pub invalid_columns: Vec<usize>,
}
impl ValidationResult {
    pub fn ok() -> ValidationResult {
        ValidationResult { id: 0, valid: true, message: None, fail_behavior: FailBehavior::Revert, new_value: None, invalid_columns: Vec::new() }
    }
    pub fn error(message: &str, fail_behavior: FailBehavior) -> ValidationResult {
        ValidationResult { valid: false, message: Some(message.into()), fail_behavior, ..ValidationResult::ok() }
    }
}

/// A changed value.
#[derive(Clone, Debug)]
pub struct ValidationObject {
    /// The component whose value was changed.
    pub source: Component,
    pub old_value: Value,
    pub new_value: Value,
    /// Row and column of a cell in a table (`TableValidationObject`).
    pub cell: Option<(usize, usize)>,
}
/// Validates a changed value.
pub type Validator = Rc<dyn Fn(&ValidationObject) -> ValidationResult>;

/// Validates the row of a table.
pub type RowValidator = Rc<dyn Fn(Component, usize) -> ValidationResult>;

/// Result of the first validator that does not accept a value, or the last result.
pub fn validate(validators: &[Validator], o: &ValidationObject) -> ValidationResult {
    let mut result = ValidationResult::ok();
    for v in validators {
        result = v(o);
        if !result.valid {
            break;
        }
    }
    result
}
