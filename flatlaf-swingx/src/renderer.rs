//! Converters of values, and cell renderers that use them (`org.jdesktop.swingx.renderer`).
//!
//! A [`ComponentProvider`] configures a component for a cell. It can be used in tables, lists
//! and trees with [`table_renderer`], [`list_renderer`] and [`tree_renderer`].

use std::path::Path;
use std::rc::Rc;

use chrono::NaiveDateTime;
use flatlaf::icons::Icon;
use flatlaf::swing::constants::LEADING;
use flatlaf::swing::list::{self, ListCellRenderer};
use flatlaf::swing::renderer::{self, value_text};
use flatlaf::swing::table::{self, ColumnClass, TableCellRenderer};
use flatlaf::swing::tree::{self, TreeCellRenderer};
use flatlaf::ui::Kind;
use flatlaf::{ui_manager, Component, Value};

use crate::calendar::format_date;
use crate::date_picker::DateCell;
use crate::hyperlink::JXHyperlink;
use crate::link::HyperlinkAction;
use crate::table::format_number;
use crate::tree::default_icon;

/// Converts a value to a text (`StringValue`).
pub type StringValue = Rc<dyn Fn(&Value) -> String>;
/// Converts a value to an icon (`IconValue`).
pub type IconValue = Rc<dyn Fn(&Value) -> Option<Rc<dyn Icon>>>;
/// Converts a value to a boolean (`BooleanValue`).
pub type BooleanValue = Rc<dyn Fn(&Value) -> bool>;

/// Common string converters (`StringValues`).
pub mod string_values {
    use super::*;

    pub fn empty() -> StringValue {
        Rc::new(|_| String::new())
    }
    /// The text of the value; empty for [`Value::Null`].
    pub fn to_string() -> StringValue {
        Rc::new(value_text)
    }
    /// The name of a file without the directory.
    pub fn file_name() -> StringValue {
        Rc::new(|v| match v.as_object::<std::path::PathBuf>() {
            Some(p) => p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned(),
            None => value_text(v),
        })
    }
    /// Describes the type of a file with its extension.
    pub fn file_type() -> StringValue {
        Rc::new(|v| match v.as_object::<std::path::PathBuf>() {
            Some(p) => file_type_name(p),
            None => value_text(v),
        })
    }
    /// Dates in the medium format, e.g. `Mar 5, 2024`. Other values are converted with [`to_string`].
    pub fn date_to_string() -> StringValue {
        date_format("MMM d, yyyy")
    }
    /// Numbers with grouping separators and at most three fraction digits.
    pub fn number_to_string() -> StringValue {
        Rc::new(|v| format_number(v).unwrap_or_else(|| value_text(v)))
    }
    /// Dates in a format like in `java.text.SimpleDateFormat` (`FormatStringValue`).
    pub fn date_format(pattern: &str) -> StringValue {
        let pattern = pattern.to_string();
        Rc::new(move |v| match (v.as_object::<DateCell>(), v.as_object::<NaiveDateTime>()) {
            (Some(d), _) => format_date(&pattern, d.0),
            (_, Some(d)) => format_date(&pattern, d.date()),
            _ => value_text(v),
        })
    }
    /// Texts for some values, and the text of the value itself for others (`LocalizableStringValue`).
    /// The texts are looked up in the UI defaults, with an optional prefix.
    pub fn localizable(keys: Vec<(Value, String)>, prefix: &str) -> StringValue {
        let prefix = prefix.to_string();
        Rc::new(move |v| match keys.iter().find(|k| k.0 == *v) {
            Some((_, key)) => ui_manager::get_string(&format!("{prefix}{key}")).unwrap_or_else(|| key.clone()),
            None => value_text(v),
        })
    }

    fn file_type_name(p: &Path) -> String {
        if p.is_dir() {
            return "Folder".to_string();
        }
        p.extension().map_or_else(|| "File".to_string(), |e| format!("{} File", e.to_string_lossy().to_uppercase()))
    }
}

/// Common icon converters (`IconValues`).
pub mod icon_values {
    use super::*;

    pub fn none() -> IconValue {
        Rc::new(|_| None)
    }
    /// The value itself if it is an icon.
    pub fn icon() -> IconValue {
        Rc::new(|v| v.as_icon())
    }
    /// An icon for a file or directory.
    pub fn file_icon() -> IconValue {
        Rc::new(|v| {
            let p = v.as_object::<std::path::PathBuf>()?;
            ui_manager::get_icon(if p.is_dir() { "FileView.directoryIcon" } else { "FileView.fileIcon" })
        })
    }
}

/// Combines converters (`MappedValue`). Missing converters return an empty text, no icon and `false`.
#[derive(Clone, Default)]
pub struct MappedValue {
    pub string: Option<StringValue>,
    pub icon: Option<IconValue>,
    pub boolean: Option<BooleanValue>,
}

impl MappedValue {
    /// Shows icons without text, and the text of other values (`MappedValues.STRING_OR_ICON_ONLY`).
    pub fn string_or_icon_only() -> MappedValue {
        MappedValue { string: Some(Rc::new(|v| if v.as_icon().is_some() { String::new() } else { value_text(v) })), icon: Some(icon_values::icon()), boolean: None }
    }
    pub fn string(&self, v: &Value) -> String {
        self.string.as_ref().map(|f| f(v)).unwrap_or_default()
    }
    pub fn icon(&self, v: &Value) -> Option<Rc<dyn Icon>> {
        self.icon.as_ref().and_then(|f| f(v))
    }
    pub fn boolean(&self, v: &Value) -> bool {
        self.boolean.as_ref().is_some_and(|f| f(v))
    }
}

/// The cell for which a component is configured (`CellContext`).
#[derive(Clone)]
pub struct CellContext {
    /// The table, list or tree.
    pub component: Component,
    pub value: Value,
    pub row: usize,
    pub column: usize,
    pub selected: bool,
    pub focused: bool,
    pub expanded: bool,
    pub leaf: bool,
    look: Look,
}

#[derive(Clone, Copy)]
enum Look {
    Table(table::TableCellState),
    List(list::CellState),
    Tree(tree::TreeCellState),
}

impl CellContext {
    /// Sets colors, font and border like the default renderer of the component.
    fn configure(&self, r: Component) {
        match self.look {
            Look::Table(st) => table::configure_default_renderer(r, self.component, &self.value, st, ColumnClass::Object),
            Look::List(st) => list::configure_default_renderer(r, self.component, &self.value, st),
            Look::Tree(st) => {
                let d = tree::configure_default_renderer(self.component, &self.value, st);
                r.set_foreground(d.foreground());
                r.set_background(d.background());
                r.set_font(d.font());
                r.set_border(d.border());
                r.set_opaque(d.is_opaque());
                r.set_enabled(d.is_enabled());
                r.set_left_to_right(d.is_left_to_right());
            }
        }
    }
}

/// Provides a configured component for cells (`ComponentProvider`).
pub trait ComponentProvider {
    fn component(&self, cell: &CellContext) -> Component;
    /// Text of a value as it is shown.
    fn string(&self, value: &Value) -> String;
    /// Invoked if the user clicks the cell. Returns whether the click was handled.
    fn click(&self, _cell: &CellContext) -> bool {
        false
    }
    /// Whether clicks are handled for the given value.
    fn is_clickable(&self, _value: &Value) -> bool {
        false
    }
    fn dispose(&self) {}
}

/// Shows text and icon (`LabelProvider`).
pub struct LabelProvider {
    label: Component,
    value: MappedValue,
}

impl LabelProvider {
    pub fn new(string: StringValue) -> LabelProvider {
        LabelProvider::with(MappedValue { string: Some(string), ..MappedValue::default() }, LEADING)
    }
    pub fn with(value: MappedValue, horizontal_alignment: i32) -> LabelProvider {
        let label = renderer::new_default_renderer();
        label.set_prop("horizontalAlignment", horizontal_alignment);
        LabelProvider { label, value }
    }
}

impl ComponentProvider for LabelProvider {
    fn component(&self, cell: &CellContext) -> Component {
        cell.configure(self.label);
        self.label.set_text(&self.string(&cell.value));
        self.label.set_icon(self.value.icon(&cell.value));
        self.label
    }
    fn string(&self, value: &Value) -> String {
        self.value.string(value)
    }
    fn dispose(&self) {
        self.label.dispose();
    }
}

/// Shows a check box (`CheckBoxProvider`).
pub struct CheckBoxProvider {
    check_box: Component,
    value: MappedValue,
}

impl CheckBoxProvider {
    /// Without boolean converter, boolean values are used as they are.
    pub fn new(value: MappedValue, horizontal_alignment: i32) -> CheckBoxProvider {
        let check_box = renderer::new_renderer(Kind::CheckBox);
        check_box.set_prop("horizontalAlignment", horizontal_alignment);
        check_box.set_prop("borderPainted", true);
        CheckBoxProvider { check_box, value }
    }
}

impl ComponentProvider for CheckBoxProvider {
    fn component(&self, cell: &CellContext) -> Component {
        cell.configure(self.check_box);
        self.check_box.set_text(&self.string(&cell.value));
        self.check_box.set_icon(None);
        self.check_box.set_selected(match &self.value.boolean {
            Some(f) => f(&cell.value),
            None => cell.value.as_bool().unwrap_or(false),
        });
        self.check_box
    }
    fn string(&self, value: &Value) -> String {
        self.value.string(value)
    }
    fn dispose(&self) {
        self.check_box.dispose();
    }
}

/// Shows a hyperlink that can be clicked if rollover is enabled (`HyperlinkProvider`).
pub struct HyperlinkProvider {
    link: JXHyperlink,
    action: HyperlinkAction,
}

impl HyperlinkProvider {
    pub fn new(action: HyperlinkAction) -> HyperlinkProvider {
        let link = JXHyperlink::new("");
        renderer::as_renderer(link.component());
        HyperlinkProvider { link, action }
    }
}

impl ComponentProvider for HyperlinkProvider {
    fn component(&self, cell: &CellContext) -> Component {
        let c = self.link.component();
        cell.configure(c);
        let color = if cell.selected { c.foreground() } else { None };
        c.set_foreground_ex(None, true);
        c.set_text(&self.action.text(&cell.value));
        c.set_icon(None);
        c.set_enabled(cell.component.is_enabled());
        self.link.set_clicked(self.action.is_visited(&cell.value));
        self.link.set_override_foreground(color);
        c
    }
    fn string(&self, value: &Value) -> String {
        self.action.text(value)
    }
    fn click(&self, cell: &CellContext) -> bool {
        self.action.perform(&cell.value)
    }
    fn is_clickable(&self, value: &Value) -> bool {
        self.action.is_target(value)
    }
    fn dispose(&self) {
        self.link.component().dispose();
    }
}

/// Shows an icon beside the component of another provider (`WrappingProvider`).
/// Colors of selected cells are only used for the wrapped component.
pub struct WrappingProvider {
    panel: Component,
    label: Component,
    icon: Option<IconValue>,
    wrapped: Rc<dyn ComponentProvider>,
}

impl WrappingProvider {
    /// Without icon converter, nodes of trees have the icons of the look and feel.
    pub fn new(icon: Option<IconValue>, wrapped: Rc<dyn ComponentProvider>) -> WrappingProvider {
        let panel = renderer::new_renderer(Kind::Panel);
        panel.set_layout(Some(flatlaf::swing::layout::BorderLayout::new(0, 0)));
        panel.set_opaque(false);
        let label = Component::label("");
        panel.add_with(label, "Before");
        WrappingProvider { panel, label, icon, wrapped }
    }
}

impl ComponentProvider for WrappingProvider {
    fn component(&self, cell: &CellContext) -> Component {
        let r = self.wrapped.component(cell);
        let icon = match (&self.icon, cell.look) {
            (Some(f), _) => f(&cell.value),
            (None, Look::Tree(st)) => default_icon(st.leaf, st.expanded),
            _ => None,
        };
        self.label.set_border(icon.is_some().then(|| ui_manager::get_border("List.cellNoFocusBorder")).flatten());
        self.label.set_icon(icon);
        if r.parent() != Some(self.panel) {
            self.panel.add_with(r, "Center");
        }
        self.panel.set_left_to_right_tree(cell.component.is_left_to_right());
        self.panel
    }
    fn string(&self, value: &Value) -> String {
        self.wrapped.string(value)
    }
    fn click(&self, cell: &CellContext) -> bool {
        self.wrapped.click(cell)
    }
    fn is_clickable(&self, value: &Value) -> bool {
        self.wrapped.is_clickable(value)
    }
    fn dispose(&self) {
        self.wrapped.dispose();
        self.panel.dispose();
    }
}

pub(crate) fn table_context(t: Component, value: &Value, st: table::TableCellState) -> CellContext {
    CellContext { component: t, value: value.clone(), row: st.row.unwrap_or(0), column: st.column, selected: st.selected, focused: st.focused, expanded: false, leaf: true, look: Look::Table(st) }
}
pub(crate) fn list_context(l: Component, value: &Value, st: list::CellState) -> CellContext {
    CellContext { component: l, value: value.clone(), row: st.index, column: 0, selected: st.selected, focused: st.focused, expanded: false, leaf: true, look: Look::List(st) }
}
pub(crate) fn tree_context(t: Component, value: &Value, st: tree::TreeCellState) -> CellContext {
    CellContext { component: t, value: value.clone(), row: st.row, column: 0, selected: st.selected, focused: st.focused, expanded: st.expanded, leaf: st.leaf, look: Look::Tree(st) }
}

/// Uses a provider for the cells of a table (`DefaultTableRenderer`).
pub fn table_renderer(p: Rc<dyn ComponentProvider>) -> TableCellRenderer {
    Rc::new(move |t, value, st| p.component(&table_context(t, value, st)))
}
/// Uses a provider for the cells of a list or combo box (`DefaultListRenderer`).
pub fn list_renderer(p: Rc<dyn ComponentProvider>) -> ListCellRenderer {
    Rc::new(move |l, value, st| p.component(&list_context(l, value, st)))
}
/// Uses a provider for the nodes of a tree (`DefaultTreeRenderer`).
pub fn tree_renderer(p: Rc<dyn ComponentProvider>) -> TreeCellRenderer {
    Rc::new(move |t, value, st| p.component(&tree_context(t, value, st)))
}
