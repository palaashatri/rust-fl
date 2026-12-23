//! Highlighters change the look of cells depending on a predicate
//! (`org.jdesktop.swingx.decorator`).

use std::cell::RefCell;
use std::rc::Rc;

use flatlaf::icons::Icon;
use flatlaf::swing::renderer::value_text;
use flatlaf::ui::border::{Border, CompoundBorder};
use flatlaf::ui::Kind;
use flatlaf::util::font::Font;
use flatlaf::{ui_manager, Color, Component, Value};
use regex::Regex;

use crate::paint_utils;
use crate::paintable::{background_painter, set_background_painter};
use crate::painter::Painter;
use crate::renderer::StringValue;

/// Describes the cell that is painted (`ComponentAdapter`).
#[derive(Clone)]
pub struct ComponentAdapter {
    /// The table or tree.
    pub component: Component,
    /// Row in the view.
    pub row: usize,
    /// Column in the view.
    pub column: usize,
    pub selected: bool,
    pub focused: bool,
    pub editable: bool,
    /// Whether the cell shows the nodes of a tree.
    pub hierarchical: bool,
    pub leaf: bool,
    pub expanded: bool,
    /// Depth of the node; zero for the root and for tables.
    pub depth: usize,
    /// Row and column at the mouse location.
    pub rollover: Option<(usize, usize)>,
    pub(crate) value: Value,
}

impl ComponentAdapter {
    pub fn value(&self) -> Value {
        self.value.clone()
    }
    /// Column in the model.
    pub fn model_column(&self) -> usize {
        match self.component.kind() {
            Kind::Table => self.component.convert_column_to_model(self.column),
            _ => self.column,
        }
    }
    /// Value in the same row and the given column of the model.
    pub fn value_at(&self, model_column: usize) -> Value {
        match self.component.kind() {
            Kind::Table => self.component.table_model().value_at(self.component.convert_row_to_model(self.row), model_column),
            _ => self.value(),
        }
    }
}

/// Decides whether a cell is highlighted (`HighlightPredicate`).
pub type HighlightPredicate = Rc<dyn Fn(Component, &ComponentAdapter) -> bool>;

/// Predicates (constants and nested classes of `HighlightPredicate`).
pub mod predicate {
    use super::*;

    fn p(f: impl Fn(&ComponentAdapter) -> bool + 'static) -> HighlightPredicate {
        Rc::new(move |_, a| f(a))
    }
    pub fn always() -> HighlightPredicate {
        p(|_| true)
    }
    pub fn never() -> HighlightPredicate {
        p(|_| false)
    }
    /// Row at the mouse location.
    pub fn rollover_row() -> HighlightPredicate {
        p(|a| a.rollover.is_some_and(|r| r.0 == a.row))
    }
    pub fn rollover_column() -> HighlightPredicate {
        p(|a| a.rollover.is_some_and(|r| r.1 == a.column))
    }
    pub fn rollover_cell() -> HighlightPredicate {
        p(|a| a.rollover == Some((a.row, a.column)))
    }
    pub fn editable() -> HighlightPredicate {
        p(|a| a.editable)
    }
    pub fn read_only() -> HighlightPredicate {
        p(|a| !a.editable)
    }
    pub fn is_leaf() -> HighlightPredicate {
        p(|a| a.leaf)
    }
    pub fn is_folder() -> HighlightPredicate {
        p(|a| !a.leaf)
    }
    pub fn is_selected() -> HighlightPredicate {
        p(|a| a.selected)
    }
    pub fn has_focus() -> HighlightPredicate {
        p(|a| a.focused)
    }
    /// Rows with even index (the first row has index zero).
    pub fn even() -> HighlightPredicate {
        p(|a| a.row.is_multiple_of(2))
    }
    pub fn odd() -> HighlightPredicate {
        p(|a| !a.row.is_multiple_of(2))
    }
    /// Every second group of rows.
    pub fn row_group(rows: usize) -> HighlightPredicate {
        let rows = rows.max(1);
        p(move |a| !(a.row / rows).is_multiple_of(2))
    }
    /// Columns of the model.
    pub fn column(columns: &[usize]) -> HighlightPredicate {
        let columns = columns.to_vec();
        p(move |a| columns.contains(&a.model_column()))
    }
    pub fn depth(depths: &[usize]) -> HighlightPredicate {
        let depths = depths.to_vec();
        p(move |a| depths.contains(&a.depth))
    }
    pub fn equals(value: impl Into<Value>) -> HighlightPredicate {
        let value = value.into();
        p(move |a| a.value == value)
    }
    /// Searches for a regular expression in the text of a cell (`PatternPredicate`).
    ///
    /// `test_column` is the column of the model that is searched (`None` for the painted cell),
    /// and `highlight_column` the one that is highlighted (`None` for the whole row).
    pub fn pattern(regex: Regex, test_column: Option<usize>, highlight_column: Option<usize>) -> HighlightPredicate {
        p(move |a| {
            highlight_column.is_none_or(|c| c == a.model_column()) && regex.is_match(&value_text(&test_column.map_or_else(|| a.value(), |c| a.value_at(c))))
        })
    }
    /// Row and column of the model (`SearchPredicate` with a row and column).
    pub fn cell(row: usize, model_column: usize) -> HighlightPredicate {
        p(move |a| a.row == row && a.model_column() == model_column)
    }
    /// Texts that match a pattern (`SearchPredicate`). The row is a row of the view.
    /// All rows or columns are searched if `row` or `model_column` is `None`.
    pub fn search(pattern: Option<Regex>, row: Option<usize>, model_column: Option<usize>) -> HighlightPredicate {
        p(move |a| {
            pattern.as_ref().is_some_and(|p| row.is_none_or(|r| r == a.row) && model_column.is_none_or(|c| c == a.model_column()) && p.is_match(&value_text(&a.value)))
        })
    }
    /// The renderer component is wider than the cell (`IS_TEXT_TRUNCATED`).
    pub fn is_text_truncated() -> HighlightPredicate {
        Rc::new(|r, a| {
            let c = a.component;
            let width = match c.kind() {
                Kind::Table => flatlaf::swing::table::cell_rect(c, a.row, a.column, false).width,
                Kind::Tree => return false,
                _ => c.width(),
            };
            r.preferred_size().width > width
        })
    }
    /// Numbers that are less than zero (`BIG_DECIMAL_NEGATIVE` and `INTEGER_NEGATIVE`).
    pub fn is_negative() -> HighlightPredicate {
        p(|a| match &a.value {
            Value::Int(i) => *i < 0,
            Value::Float(f) => *f < 0.0,
            v => v.as_object::<f64>().is_some_and(|f| *f < 0.0),
        })
    }
    pub fn not(x: HighlightPredicate) -> HighlightPredicate {
        Rc::new(move |r, a| !x(r, a))
    }
    pub fn and(x: Vec<HighlightPredicate>) -> HighlightPredicate {
        Rc::new(move |r, a| !x.is_empty() && x.iter().all(|x| x(r, a)))
    }
    pub fn or(x: Vec<HighlightPredicate>) -> HighlightPredicate {
        Rc::new(move |r, a| x.iter().any(|x| x(r, a)))
    }
}

/// Changes the renderer component of the cells selected by a predicate.
#[derive(Clone)]
pub struct Highlighter {
    predicate: HighlightPredicate,
    #[allow(clippy::type_complexity)]
    effect: Rc<dyn Fn(Component, &ComponentAdapter)>,
}

impl Highlighter {
    /// Creates a highlighter that invokes a function to modify the renderer component.
    pub fn new(predicate: HighlightPredicate, effect: impl Fn(Component, &ComponentAdapter) + 'static) -> Highlighter {
        Highlighter { predicate, effect: Rc::new(effect) }
    }
    /// Sets colors of cells that are not selected (`ColorHighlighter`). Translucent colors are blended.
    pub fn color(predicate: HighlightPredicate, background: Option<Color>, foreground: Option<Color>) -> Highlighter {
        Highlighter::colors(predicate, background, foreground, None, None)
    }
    /// Sets colors of normal and selected cells (`ColorHighlighter`).
    pub fn colors(
        predicate: HighlightPredicate,
        background: Option<Color>,
        foreground: Option<Color>,
        selected_background: Option<Color>,
        selected_foreground: Option<Color>,
    ) -> Highlighter {
        Highlighter::new(predicate, move |r, a| {
            let (bg, fg) = if a.selected { (selected_background, selected_foreground) } else { (background, foreground) };
            if let Some(c) = bg {
                set_background(r, paint_utils::blend(r.background(), c));
            }
            if let Some(c) = fg {
                r.set_foreground(Some(paint_utils::blend(r.foreground(), c)));
            }
        })
    }
    /// Makes the background darker (`ShadingColorHighlighter`).
    pub fn shading(predicate: HighlightPredicate) -> Highlighter {
        const FACTOR: f64 = 0.95;
        Highlighter::new(predicate, |r, a| {
            if let Some(c) = r.background().filter(|_| !a.selected) {
                let f = |v: u8| (v as f64 * FACTOR) as u8;
                set_background(r, Color { r: f(c.r), g: f(c.g), b: f(c.b), a: c.a });
            }
        })
    }
    /// Replaces the border (`BorderHighlighter`).
    pub fn border(predicate: HighlightPredicate, border: Rc<dyn Border>) -> Highlighter {
        Highlighter::new(predicate, move |r, _| r.set_border(Some(border.clone())))
    }
    /// Adds a border outside or inside of the existing one (`BorderHighlighter`).
    pub fn compound_border(predicate: HighlightPredicate, border: Rc<dyn Border>, inner: bool) -> Highlighter {
        Highlighter::new(predicate, move |r, _| {
            let b = Some(border.clone());
            r.set_border(match r.border() {
                Some(old) if inner => Some(Rc::new(CompoundBorder::new(Some(old), b))),
                Some(old) => Some(Rc::new(CompoundBorder::new(b, Some(old)))),
                None => b,
            });
        })
    }
    /// Paints a painter below the content of the cell (`PainterHighlighter`).
    pub fn painter(predicate: HighlightPredicate, painter: Rc<dyn Painter>) -> Highlighter {
        Highlighter::new(predicate, move |r, _| set_background_painter(r, Some(painter.clone())))
    }
    /// Applies highlighters one after the other (`CompoundHighlighter`).
    pub fn compound(predicate: HighlightPredicate, highlighters: Vec<Highlighter>) -> Highlighter {
        Highlighter::new(predicate, move |r, a| highlighters.iter().for_each(|h| h.highlight(r, a)))
    }
    /// Enables or disables the renderer component (`EnabledHighlighter`).
    pub fn enabled(predicate: HighlightPredicate, enabled: bool) -> Highlighter {
        Highlighter::new(predicate, move |r, _| r.set_enabled(enabled))
    }
    /// Sets the tool tip (`ToolTipHighlighter`).
    pub fn tool_tip(predicate: HighlightPredicate, text: StringValue) -> Highlighter {
        Highlighter::new(predicate, move |r, a| r.set_tooltip_text(Some(&text(&a.value))))
    }
    /// Sets the orientation (`ComponentOrientationHighlighter`).
    pub fn orientation(predicate: HighlightPredicate, left_to_right: bool) -> Highlighter {
        Highlighter::new(predicate, move |r, _| r.set_left_to_right_tree(left_to_right))
    }
    /// Black or white text, depending on the background
    /// (`HighlighterFactory.createComputedForegroundHighlighter()`).
    pub fn computed_foreground(predicate: HighlightPredicate) -> Highlighter {
        Highlighter::new(predicate, |r, _| {
            if let Some(c) = r.background() {
                r.set_foreground(Some(paint_utils::compute_foreground(c)));
            }
        })
    }
    pub fn font(predicate: HighlightPredicate, font: Font) -> Highlighter {
        Highlighter::new(predicate, move |r, _| r.set_font(Some(font.clone())))
    }
    /// Sets the horizontal alignment of texts (`AlignmentHighlighter`).
    pub fn alignment(predicate: HighlightPredicate, horizontal_alignment: i32) -> Highlighter {
        Highlighter::new(predicate, move |r, _| {
            if has_alignment(r) {
                r.set_prop(ALIGNMENT, horizontal_alignment);
            }
        })
    }
    pub fn icon(predicate: HighlightPredicate, icon: Rc<dyn Icon>) -> Highlighter {
        Highlighter::new(predicate, move |r, _| {
            if r.kind() == Kind::Label {
                r.set_icon(Some(icon.clone()));
            }
        })
    }
    pub(crate) fn highlight(&self, r: Component, a: &ComponentAdapter) {
        if (self.predicate)(r, a) {
            (self.effect)(r, a);
        }
    }
}

/// Every second row has another background color, which depends on the
/// look and feel (`HighlighterFactory.createSimpleStriping()`).
pub fn simple_striping() -> Highlighter {
    simple_striping_rows(1)
}
/// Like [`simple_striping`], but for groups of rows.
pub fn simple_striping_rows(rows: usize) -> Highlighter {
    Highlighter::new(predicate::row_group(rows), |r, a| {
        if let Some(c) = ui_manager::get_color("UIColorHighlighter.stripingBackground").filter(|_| !a.selected) {
            set_background(r, c);
        }
    })
}
/// Background colors for [`color_striping`] (`HighlighterFactory`).
pub mod colors {
    use flatlaf::Color;

    pub const BEIGE: Color = Color::rgb(245, 245, 220);
    pub const LINE_PRINTER: Color = Color::rgb(0xcc, 0xcc, 0xff);
    pub const CLASSIC_LINE_PRINTER: Color = Color::rgb(0xcc, 0xff, 0xcc);
    pub const FLORAL_WHITE: Color = Color::rgb(255, 250, 240);
    pub const QUICKSILVER: Color = Color::rgb(0xf0, 0xf0, 0xe0);
    pub const GENERIC_GRAY: Color = Color::rgb(229, 229, 229);
    pub const LEDGER: Color = Color::rgb(0xf5, 0xff, 0xf5);
    pub const NOTEPAD: Color = Color::rgb(0xff, 0xff, 0xcc);
}

pub fn color_striping(color: Color) -> Highlighter {
    Highlighter::color(predicate::row_group(1), Some(color), None)
}
/// `HighlighterFactory.createAlternateStriping()`
pub fn alternate_striping(base: Color, alternate: Color, rows: usize) -> Highlighter {
    let odd = predicate::row_group(rows);
    Highlighter::new(predicate::always(), move |r, a| {
        if !a.selected {
            let c = if odd(r, a) { alternate } else { base };
            set_background(r, paint_utils::blend(r.background(), c));
        }
    })
}

const ALIGNMENT: &str = "horizontalAlignment";

fn has_alignment(r: Component) -> bool {
    matches!(r.kind(), Kind::Label | Kind::CheckBox | Kind::Button)
}

fn set_background(r: Component, c: Color) {
    r.set_background(Some(c));
    r.set_opaque(true);
}

/// Properties of a renderer component that may be changed by highlighters.
#[derive(Clone)]
struct Look {
    background: Option<Color>,
    foreground: Option<Color>,
    font: Option<Font>,
    border: Option<Rc<dyn Border>>,
    opaque: bool,
    enabled: bool,
    left_to_right: bool,
    tool_tip: Option<String>,
    alignment: Option<i32>,
    painter: Option<Rc<dyn Painter>>,
}

impl Look {
    fn of(r: Component) -> Look {
        Look {
            background: r.background(),
            foreground: r.foreground(),
            font: r.font(),
            border: r.border(),
            opaque: r.is_opaque(),
            enabled: r.is_enabled(),
            left_to_right: r.is_left_to_right(),
            tool_tip: r.tooltip_text(),
            alignment: has_alignment(r).then(|| r.prop_int(ALIGNMENT)),
            painter: background_painter(r),
        }
    }
}

fn same_border(a: &Option<Rc<dyn Border>>, b: &Option<Rc<dyn Border>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// Highlighters of a component.
#[derive(Default)]
pub(crate) struct Highlighters {
    pub list: RefCell<Vec<Highlighter>>,
    /// marks the text that was found by a search
    pub found: RefCell<Option<Highlighter>>,
    /// Look of renderer components before and after they were changed.
    changed: RefCell<Vec<(Component, Look, Look)>>,
}

impl Highlighters {
    /// Reverts changes made for another cell, unless the renderer has set another value since then.
    fn reset(&self, r: Component) {
        let mut changed = self.changed.borrow_mut();
        changed.retain(|(c, ..)| c.is_alive());
        let Some(i) = changed.iter().position(|(c, ..)| *c == r) else { return };
        let (_, before, after) = changed.swap_remove(i);
        let now = Look::of(r);
        if before.background != after.background && now.background == after.background {
            r.set_background(before.background);
        }
        if before.foreground != after.foreground && now.foreground == after.foreground {
            r.set_foreground(before.foreground);
        }
        if before.font != after.font && now.font == after.font {
            r.set_font(before.font);
        }
        if !same_border(&before.border, &after.border) && same_border(&now.border, &after.border) {
            r.set_border(before.border);
        }
        if before.opaque != after.opaque && now.opaque == after.opaque {
            r.set_opaque(before.opaque);
        }
        if before.enabled != after.enabled && now.enabled == after.enabled {
            r.set_enabled(before.enabled);
        }
        if before.left_to_right != after.left_to_right && now.left_to_right == after.left_to_right {
            r.set_left_to_right_tree(before.left_to_right);
        }
        if before.tool_tip != after.tool_tip && now.tool_tip == after.tool_tip {
            r.set_tooltip_text(before.tool_tip.as_deref());
        }
        if let Some(a) = before.alignment.filter(|a| Some(*a) != after.alignment && now.alignment == after.alignment) {
            r.set_prop(ALIGNMENT, a);
        }
        let same = |a: &Option<Rc<dyn Painter>>, b: &Option<Rc<dyn Painter>>| match (a, b) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if !same(&before.painter, &after.painter) && same(&now.painter, &after.painter) {
            set_background_painter(r, before.painter);
        }
    }
    pub fn apply(&self, r: Component, a: &ComponentAdapter) {
        self.apply_with(r, a, &[]);
    }
    /// Also applies the highlighters of a column.
    pub fn apply_with(&self, r: Component, a: &ComponentAdapter, column: &[Highlighter]) {
        self.reset(r);
        let mut list = self.list.borrow().clone();
        list.extend_from_slice(column);
        list.extend(self.found.borrow().clone());
        if list.is_empty() {
            return;
        }
        let before = Look::of(r);
        list.iter().for_each(|h| h.highlight(r, a));
        self.changed.borrow_mut().push((r, before, Look::of(r)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::string_values;

    /// Compares colors and other properties with those of SwingX for Java.
    #[test]
    fn effects() {
        let c = Color::rgba;
        let all = predicate::always;
        let highlighters: Vec<(&str, Vec<Highlighter>)> = vec![
            ("ShadingColorHighlighter", vec![Highlighter::shading(all())]),
            (
                "ColorHighlighter",
                vec![Highlighter::colors(all(), Some(c(255, 0, 0, 100)), Some(c(0, 0, 255, 50)), Some(c(0, 255, 0, 77)), None), color_striping(colors::LEDGER)],
            ),
            ("Computed", vec![Highlighter::computed_foreground(all())]),
            ("EnabledHighlighter", vec![Highlighter::enabled(all(), false)]),
            ("AlignmentHighlighter", vec![Highlighter::alignment(all(), flatlaf::swing::constants::RIGHT)]),
            ("ToolTipHighlighter", vec![Highlighter::tool_tip(all(), string_values::to_string())]),
            ("ComponentOrientationHighlighter", vec![Highlighter::orientation(all(), false)]),
        ];
        let java = include_str!("../tests/data/java_models.txt");
        let table = Component::table(Rc::new(flatlaf::swing::table::DefaultTableModel::new(&["a"], Vec::new())));
        let mut count = 0;
        for (name, list) in highlighters {
            let lines = java.lines().filter(|l| l.starts_with(&format!("hl {name} ")));
            for (n, line) in lines.enumerate() {
                let r = Component::label("t");
                r.set_prop(ALIGNMENT, flatlaf::swing::constants::LEADING);
                let white = n % 4 >= 2;
                r.set_background(Some(if white { Color::rgb(255, 255, 255) } else { Color::rgb(200, 150, 100) }));
                r.set_foreground(Some(if white { Color::rgb(0, 0, 0) } else { Color::rgb(20, 40, 60) }));
                let a = ComponentAdapter {
                    component: table,
                    row: 1,
                    column: 0,
                    selected: n % 2 == 1,
                    focused: false,
                    editable: true,
                    hierarchical: false,
                    leaf: true,
                    expanded: false,
                    depth: 0,
                    rollover: None,
                    value: Value::str("x"),
                };
                let h = Highlighters::default();
                h.list.borrow_mut().push(list[n / 4].clone());
                let before = format!("{:?}", (r.background(), r.foreground(), r.is_enabled(), r.tooltip_text(), r.is_left_to_right(), r.prop_int(ALIGNMENT)));
                h.apply(r, &a);
                let hex = |c: Option<Color>| format!("{:08x}", c.unwrap().argb());
                let actual = format!(
                    "hl {name} {} {} {} {} {} {} {}",
                    n % 4,
                    hex(r.background()),
                    hex(r.foreground()),
                    r.is_enabled(),
                    r.prop_int(ALIGNMENT),
                    r.tooltip_text().unwrap_or("null".into()),
                    r.is_left_to_right()
                );
                assert_eq!(actual, line);
                h.reset(r);
                assert_eq!(before, format!("{:?}", (r.background(), r.foreground(), r.is_enabled(), r.tooltip_text(), r.is_left_to_right(), r.prop_int(ALIGNMENT))));
                count += 1;
            }
        }
        assert_eq!(count, 32);
    }
}
