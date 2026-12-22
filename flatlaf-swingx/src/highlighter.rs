//! Highlighters change the look of cells depending on a predicate
//! (`org.jdesktop.swingx.decorator`).

use std::cell::RefCell;
use std::rc::Rc;

use flatlaf::icons::Icon;
use flatlaf::swing::renderer::value_text;
use flatlaf::ui::border::Border;
use flatlaf::ui::Kind;
use flatlaf::util::font::Font;
use flatlaf::{ui_manager, Color, Component, Value};
use regex::Regex;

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
                set_background(r, blend(r.background(), c));
            }
            if let Some(c) = fg {
                r.set_foreground(Some(blend(r.foreground(), c)));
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
pub fn color_striping(color: Color) -> Highlighter {
    Highlighter::color(predicate::row_group(1), Some(color), None)
}
/// `HighlighterFactory.createAlternateStriping()`
pub fn alternate_striping(base: Color, alternate: Color, rows: usize) -> Highlighter {
    let odd = predicate::row_group(rows);
    Highlighter::new(predicate::always(), move |r, a| {
        if !a.selected {
            let c = if odd(r, a) { alternate } else { base };
            set_background(r, blend(r.background(), c));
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

fn blend(old: Option<Color>, c: Color) -> Color {
    let Some(old) = old.filter(|_| c.a < 255) else { return c };
    let f = |o: u8, n: u8| ((o as u32 * (255 - c.a as u32) + n as u32 * c.a as u32) / 255) as u8;
    Color { r: f(old.r, c.r), g: f(old.g, c.g), b: f(old.b, c.b), a: 255 }
}

/// Properties of a renderer component that may be changed by highlighters.
#[derive(Clone)]
struct Look {
    background: Option<Color>,
    foreground: Option<Color>,
    font: Option<Font>,
    border: Option<Rc<dyn Border>>,
    opaque: bool,
    alignment: Option<i32>,
}

impl Look {
    fn of(r: Component) -> Look {
        Look {
            background: r.background(),
            foreground: r.foreground(),
            font: r.font(),
            border: r.border(),
            opaque: r.is_opaque(),
            alignment: has_alignment(r).then(|| r.prop_int(ALIGNMENT)),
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
        if let Some(a) = before.alignment.filter(|a| Some(*a) != after.alignment && now.alignment == after.alignment) {
            r.set_prop(ALIGNMENT, a);
        }
    }
    pub fn apply(&self, r: Component, a: &ComponentAdapter) {
        self.reset(r);
        let list = self.list.borrow().clone();
        if list.is_empty() {
            return;
        }
        let before = Look::of(r);
        list.iter().for_each(|h| h.highlight(r, a));
        self.changed.borrow_mut().push((r, before, Look::of(r)));
    }
}
