//! Assistance for entering the parameters of functions and templates
//! (`ParameterizedCompletionContext`, `ParameterizedCompletionDescriptionToolTip` and `ParameterizedCompletionChoicesWindow`).

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::laf::provide_error_feedback;
use flatlaf::swing::document::DocumentEvent;
use flatlaf::ui::event::{KeyEvent, KeyEventKind};
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::ui::popup::{self, Popup};
use flatlaf::ui::timer::invoke_later;
use flatlaf::util::ui_scale::scale;
use flatlaf::{Color, Component, Dimension, Insets};

use super::completion::{Completion, CompletionKind, Parameter, TemplatePiece};
use super::popup_window::{clamp_x, completion_list, dispose_later};
use super::provider::{sort_by_relevance, starts_with_ignore_case, CompletionProvider};
use super::renderer::value;
use super::{caret_rect, insertion_info, replace_selection, AutoCompletion, WeakAutoCompletion};
use crate::html_util;
use crate::tips::tool_tip_panel;
use crate::RSyntaxTextArea;

const FIELDS: &str = "autocomplete.parameters";
const COPIES: &str = "autocomplete.copies";

/// Colors for the parts of inserted code (`AutoCompletionStyleContext`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParameterColors {
    /// Border around parameters.
    pub outline: Color,
    /// Background of copies of parameters.
    pub copy: Color,
    /// Border of the location where the caret is placed at the end, or of the last parameter if there is no such location.
    pub end: Color,
}
impl Default for ParameterColors {
    fn default() -> ParameterColors {
        ParameterColors { outline: Color::rgb(128, 128, 128), copy: Color::rgb(0xb4, 0xd7, 0xff), end: Color::rgb(0, 0xb4, 0) }
    }
}
thread_local! {
    static COLORS: Cell<Option<ParameterColors>> = const { Cell::new(None) };
}
/// Colors that are used for all text components.
pub fn parameter_colors() -> ParameterColors {
    COLORS.get().unwrap_or_default()
}
/// Sets the colors that are used for all text components. The default colors are made for light themes.
pub fn set_parameter_colors(colors: ParameterColors) {
    COLORS.set(Some(colors));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FieldKind {
    Param(usize),
    /// always has the text of a parameter
    Copy(usize),
    /// final location of the caret
    End,
}

#[derive(Clone, Debug)]
struct Field {
    range: Range<usize>,
    kind: FieldKind,
}

struct Tip {
    popup: Popup,
    label: Component,
    /// y location of the caret
    caret_y: i32,
    html: String,
}

struct Choices {
    list: Component,
    contents: Component,
    popup: Option<Popup>,
    /// all choices for each parameter
    all: Vec<Vec<Rc<Completion>>>,
    visible: Vec<Rc<Completion>>,
}

/// State while the user enters parameters.
pub(super) struct ParameterContext {
    ac: WeakAutoCompletion,
    component: Component,
    completion: Rc<Completion>,
    provider: Rc<dyn CompletionProvider>,
    /// in the order of the text
    fields: RefCell<Vec<Field>>,
    current: Cell<Option<usize>>,
    /// range in which the caret has to stay
    min: usize,
    max: Cell<usize>,
    end: Cell<usize>,
    active: Cell<bool>,
    copying: Cell<bool>,
    update_pending: Cell<bool>,
    marks_occurrences: bool,
    tip: RefCell<Option<Tip>>,
    choices: RefCell<Option<Choices>>,
}

/// New location after a change. `inclusive` locations are moved if text is inserted at them.
fn shift(pos: usize, e: &DocumentEvent, inclusive: bool) -> usize {
    if pos < e.offset || (pos == e.offset && !inclusive) {
        pos
    } else if pos >= e.offset + e.removed {
        pos - e.removed + e.inserted
    } else {
        e.offset
    }
}

impl ParameterContext {
    /// Inserts the parameters of a completion. Returns `None` if there is nothing to enter.
    pub fn start(ac: &AutoCompletion, c: Component, completion: Rc<Completion>, provider: Rc<dyn CompletionProvider>) -> Option<Rc<ParameterContext>> {
        let info = insertion_info(c, &completion);
        let start = c.selection_start();
        replace_selection(c, &info.text);
        if completion.params().is_empty() {
            c.set_caret_position(start + info.end);
            return None;
        }

        let kinds: Vec<FieldKind> = match completion.kind() {
            CompletionKind::Template { pieces, .. } => {
                let index = |name: &str| completion.params().iter().position(|p| p.name.as_deref() == Some(name)).unwrap_or(0);
                let kind = |p: &TemplatePiece| match p {
                    TemplatePiece::Text(_) => None,
                    TemplatePiece::Param(n) if n == "cursor" => Some(FieldKind::End),
                    TemplatePiece::Param(n) => Some(FieldKind::Param(index(n))),
                    TemplatePiece::ParamCopy(n) => Some(FieldKind::Copy(index(n))),
                };
                pieces.iter().filter_map(kind).collect()
            }
            _ => (0..completion.params().len()).map(FieldKind::Param).chain([FieldKind::End]).collect(),
        };
        // if the final location is used several times, then the last one counts
        let last_end = kinds.iter().rposition(|k| *k == FieldKind::End);
        let (mut replacements, mut copies) = (info.replacements.iter(), info.copies.iter());
        let mut fields = Vec::new();
        for (i, kind) in kinds.into_iter().enumerate() {
            let range = match kind {
                FieldKind::Param(_) => replacements.next().cloned(),
                FieldKind::Copy(_) => copies.next().map(|c| c.1.clone()),
                FieldKind::End => (Some(i) == last_end).then_some(info.end..info.end),
            };
            fields.extend(range.map(|r| Field { range: start + r.start..start + r.end, kind }));
        }

        let area = RSyntaxTextArea::of(c);
        let marks_occurrences = area.as_ref().is_some_and(|a| a.is_marking_occurrences());
        if let Some(a) = area.filter(|_| marks_occurrences) {
            a.set_marking_occurrences(false);
        }
        let context = Rc::new(ParameterContext {
            ac: ac.downgrade(),
            component: c,
            completion,
            provider,
            current: Cell::new(fields.iter().position(|f| f.kind == FieldKind::Param(0))),
            fields: RefCell::new(fields),
            min: start + info.caret_range.start,
            max: Cell::new(start + info.caret_range.end),
            end: Cell::new(start + info.end),
            active: Cell::new(true),
            copying: Cell::new(false),
            update_pending: Cell::new(false),
            marks_occurrences,
            tip: RefCell::default(),
            choices: RefCell::default(),
        });
        c.select(start + info.selection.start, start + info.selection.end);
        context.paint_fields();
        Some(context)
    }
    fn paint_fields(&self) {
        let fields = self.fields.borrow();
        let last = fields.iter().rposition(|f| f.kind == FieldKind::End).or(fields.iter().rposition(|f| matches!(f.kind, FieldKind::Param(_))));
        let colors = parameter_colors();
        let is_copy = |f: &Field| matches!(f.kind, FieldKind::Copy(_));
        let outlines = fields.iter().enumerate().filter(|(_, f)| !is_copy(f)).map(|(i, f)| (f.range.start, f.range.end, if Some(i) == last { colors.end } else { colors.outline }));
        self.component.set_text_outlines(FIELDS, outlines.collect());
        self.component.set_text_highlights(COPIES, fields.iter().filter(|f| is_copy(f)).map(|f| (f.range.start, f.range.end, colors.copy)).collect());
    }
    pub fn deactivate(&self) {
        if !self.active.replace(false) {
            return;
        }
        self.close_tip();
        self.close_choices();
        if let Some(ac) = self.ac.upgrade() {
            ac.0.parameters.take();
        }
        if self.component.is_alive() {
            self.component.set_text_outlines(FIELDS, Vec::new());
            self.component.set_text_highlights(COPIES, Vec::new());
            if let Some(a) = RSyntaxTextArea::of(self.component).filter(|_| self.marks_occurrences) {
                a.set_marking_occurrences(true);
            }
        }
    }

    //---- events ----

    /// Updates all locations after the text was changed.
    pub fn adjust(&self, e: &DocumentEvent) {
        let current = self.current.get();
        for (i, f) in self.fields.borrow_mut().iter_mut().enumerate() {
            // text that is inserted between two fields belongs to the current one
            let (start, end) = (current.is_none_or(|c| i > c), current.is_none_or(|c| i >= c));
            f.range = shift(f.range.start, e, start)..shift(f.range.end, e, end);
        }
        self.max.set(shift(self.max.get(), e, true));
        self.end.set(shift(self.end.get(), e, true));
        self.paint_fields();
    }
    /// Changes the copies of the current parameter.
    pub fn text_changed(self: &Rc<Self>) {
        if self.copying.get() || self.update_pending.replace(true) {
            return;
        }
        // the caret may already be in another field when the copies are updated
        let (context, changed) = (self.clone(), self.current.get());
        invoke_later(move || {
            context.update_pending.set(false);
            if context.active.get() && context.component.is_alive() {
                context.update_copies(changed);
            }
        });
    }
    fn update_copies(&self, changed: Option<usize>) {
        let current = self.current.get();
        let field = changed.and_then(|i| self.fields.borrow().get(i).cloned());
        let (Some(Field { range, kind: FieldKind::Param(param) }), Some(doc)) = (field, self.component.document()) else { return self.deactivate() };
        if self.completion.params()[param].is_end_param {
            return self.deactivate();
        }
        let text = doc.text_range(range.start, range.end);
        let copies: Vec<usize> = self.fields.borrow().iter().enumerate().filter(|(_, f)| f.kind == FieldKind::Copy(param)).map(|(i, _)| i).collect();
        self.copying.set(true);
        for i in copies {
            let r = self.fields.borrow()[i].range.clone();
            if doc.text_range(r.start, r.end) != text {
                self.current.set(Some(i));
                doc.replace(r.start, r.len(), &text);
            }
        }
        self.current.set(current);
        self.copying.set(false);
    }
    pub fn caret_moved(&self) {
        if self.copying.get() {
            return;
        }
        let dot = self.component.caret_position();
        if dot < self.min || dot > self.max.get() {
            return self.deactivate();
        }
        let contains = |f: &Field| !matches!(f.kind, FieldKind::Copy(_)) && f.range.start <= dot && dot <= f.range.end;
        let fields = self.fields.borrow();
        let current = self.current.get().filter(|i| fields.get(*i).is_some_and(contains)).or_else(|| fields.iter().position(contains));
        drop(fields);
        self.current.set(current);
        self.update_tip();
        self.update_choices();
    }
    /// Range and index of the parameter with the caret.
    fn current_param(&self) -> Option<(Range<usize>, usize)> {
        match self.fields.borrow().get(self.current.get()?)? {
            Field { range, kind: FieldKind::Param(i) } => Some((range.clone(), *i)),
            _ => None,
        }
    }

    /// Selects the next or previous field.
    fn move_to_field(&self, next: bool) {
        let fields: Vec<(usize, Range<usize>)> = self.fields.borrow().iter().enumerate().filter(|(_, f)| !matches!(f.kind, FieldKind::Copy(_))).map(|(i, f)| (i, f.range.clone())).collect();
        let (dot, start, n) = (self.component.caret_position(), self.component.selection_start(), fields.len());
        let current = fields.iter().position(|f| Some(f.0) == self.current.get());
        let i = match current {
            Some(i) if next => (i + 1) % n,
            // to the start of the current one
            Some(i) if start > fields[i].1.start => i,
            Some(i) => (i + n - 1) % n,
            None if next => fields.iter().position(|f| f.1.start > dot).unwrap_or(0),
            None => fields.iter().rposition(|f| f.1.end < dot).unwrap_or(n - 1),
        };
        self.current.set(Some(fields[i].0));
        self.component.select(fields[i].1.start, fields[i].1.end);
    }

    pub fn handle_key(&self, k: &KeyEvent) -> bool {
        let c = self.component;
        if k.kind == KeyEventKind::Typed {
            let Some(s) = self.provider.parameter_syntax().filter(|s| s.end.is_some() && s.end == k.ch) else { return false };
            let dot = c.caret_position();
            if dot + 2 < self.max.get() {
                return false;
            }
            let count = |text: &str, ch: char| text.chars().filter(|c| *c == ch).count();
            if let (Some((r, _)), Some(doc), Some(end)) = (self.current_param(), c.document(), s.end) {
                let text = doc.text_range(r.start, r.end);
                if count(&text, s.start) > count(&text, end) {
                    // the bracket belongs to the parameter
                    return false;
                }
            }
            // type over the existing bracket
            c.set_caret_position((dot + 1).min(c.document().map_or(0, |d| d.len())));
            self.deactivate();
            return true;
        }
        if k.kind != KeyEventKind::Pressed || k.modifiers & !KeyStroke::SHIFT != 0 {
            return false;
        }
        let shift = k.modifiers != 0;
        let choices = self.choices.borrow().as_ref().filter(|c| c.popup.is_some()).map(|c| (c.list, c.visible.clone()));
        match (k.key.as_str(), choices) {
            ("TAB", _) => self.move_to_field(!shift),
            _ if shift => return false,
            ("UP" | "DOWN", Some((list, visible))) => {
                let (i, n) = (list.selected_index().unwrap_or(0), visible.len());
                let i = (i + if k.key == "UP" { n - 1 } else { 1 }) % n;
                list.set_selected_index(Some(i));
                list.ensure_index_is_visible(i);
            }
            ("ENTER", Some((list, visible))) if list.selected_index().is_some_and(|i| i < visible.len()) => self.insert_choice(),
            ("ENTER", _) => {
                let end = self.end.get();
                self.deactivate();
                if c.caret_position() == end {
                    return false;
                }
                c.set_caret_position(end);
            }
            ("ESCAPE", Some(_)) => self.close_choices(),
            ("ESCAPE", None) => self.deactivate(),
            _ => return false,
        }
        true
    }

    //---- tooltip with parameters ----

    pub fn show_windows(self: &Rc<Self>) {
        if matches!(self.completion.kind(), CompletionKind::Function { .. }) {
            let contents = tool_tip_panel(Insets::new(3, 5, 3, 5));
            let label = Component::label("");
            label.set_font(ui_manager::get_font("ToolTip.font").or_else(|| ui_manager::get_font("Label.font")));
            label.set_foreground(ui_manager::get_color("ToolTip.foreground").or_else(|| ui_manager::get_color("Label.foreground")));
            contents.add_with(label, "Center");
            let r = caret_rect(self.component, self.min);
            let popup = popup::show(Some(self.component), contents, r.x, r.y);
            *self.tip.borrow_mut() = Some(Tip { popup, label, caret_y: r.y, html: String::new() });
            self.update_tip();
        }
        if let Some(p) = self.provider.parameter_choices() {
            let sorted = |mut v: Vec<Rc<Completion>>| {
                sort_by_relevance(&mut v);
                v
            };
            let all: Vec<_> = self.completion.params().iter().map(|param| sorted(p(self.component, param))).collect();
            if all.iter().any(|a| !a.is_empty()) {
                let context = Rc::downgrade(self);
                let (list, contents) = completion_list(move || {
                    if let Some(c) = context.upgrade() {
                        c.insert_choice();
                    }
                });
                list.set_list_renderer(self.ac.upgrade().map(|ac| ac.parameter_renderer()));
                contents.set_size_filter(|_, _, d| Dimension::new(d.width.max(scale(150)), d.height));
                *self.choices.borrow_mut() = Some(Choices { list, contents, popup: None, all, visible: Vec::new() });
                self.update_choices();
            }
        }
    }
    /// HTML text with the parameters of the function.
    fn tip_html(&self, current: usize) -> String {
        let params = self.completion.params();
        let separator = self.provider.parameter_syntax().map_or(", ".into(), |s| s.separator);
        let escape = |p: &Parameter| html_util::escape(&p.to_string(), "<br>", false);
        let length = params.iter().map(|p| p.to_string().chars().count() + separator.chars().count()).sum::<usize>();
        let threshold = self.ac.upgrade().map_or(300, |ac| ac.parameter_description_truncate_threshold());
        let mut html = if length > threshold {
            let dots = |visible: bool| if visible { "..." } else { "" };
            format!("<html>{}<b>{}</b>{}", dots(current > 0), escape(&params[current]), dots(current + 1 < params.len()))
        } else {
            let parts: Vec<String> = params.iter().enumerate().map(|(i, p)| if i == current { format!("<b>{}</b>", escape(p)) } else { escape(p) }).collect();
            format!("<html>{}", parts.join(&separator))
        };
        if let Some(d) = &params[current].description {
            html.push_str("<br>");
            html.push_str(d);
        }
        html
    }
    /// Shows the current parameter. The window is closed at the final location.
    fn update_tip(&self) {
        let html = self.current_param().map(|(_, i)| self.tip_html(i));
        let Some(html) = html else {
            if self.current.get().is_some() {
                self.close_tip();
            }
            return;
        };
        if let Some(t) = self.tip.borrow_mut().as_mut().filter(|t| t.html != html) {
            t.label.set_text(&html);
            t.popup.pack();
            t.html = html;
            let (b, screen) = (t.popup.bounds(), popup::screen_bounds(self.component));
            let mut y = t.caret_y - scale(5) - b.height;
            if y < screen.y {
                y = t.caret_y + caret_rect(self.component, self.min).height + scale(5);
            }
            t.popup.set_location(clamp_x(b.x, b.width, screen), y);
        }
    }
    fn close_tip(&self) {
        let tip = self.tip.take();
        if let Some(t) = tip {
            t.popup.hide();
            dispose_later(t.popup.contents());
        }
    }
    pub fn tip_text(&self) -> Option<String> {
        self.tip.borrow().as_ref().map(|t| t.html.clone())
    }

    //---- window with choices ----

    pub fn visible_choices(&self) -> Vec<Rc<Completion>> {
        self.choices.borrow().as_ref().filter(|c| c.popup.is_some()).map(|c| c.visible.clone()).unwrap_or_default()
    }
    fn close_choices(&self) {
        let choices = self.choices.take();
        if let Some(c) = choices {
            if let Some(p) = c.popup {
                p.hide();
            }
            dispose_later(c.contents);
        }
    }
    /// Shows the choices for the current parameter that start with the text before the caret.
    fn update_choices(&self) {
        let c = self.component;
        let Some(mut choices) = self.choices.take() else { return };
        let mut visible = Vec::new();
        let param = self.current_param();
        if let (Some((r, i)), Some(doc)) = (&param, c.document()) {
            let start = c.selection_start();
            let all_selected = start == r.start && c.selection_end() == r.end;
            let prefix = if all_selected || start < r.start { String::new() } else { doc.text_range(r.start, start) };
            visible.extend(choices.all[*i].iter().filter(|c| starts_with_ignore_case(c.replacement_text(), &prefix)).cloned());
        }
        let same = visible.len() == choices.visible.len() && visible.iter().zip(&choices.visible).all(|(a, b)| Rc::ptr_eq(a, b));
        if !same {
            choices.list.set_list_items(visible.iter().map(value).collect());
            choices.list.set_prop("visibleRowCount", visible.len().min(10) as i32);
            choices.visible = visible;
        }
        match param.filter(|_| !choices.visible.is_empty()) {
            Some((r, _)) => {
                if !same || choices.popup.is_none() {
                    choices.list.set_selected_index(Some(0));
                    choices.list.ensure_index_is_visible(0);
                }
                let r = caret_rect(c, r.start);
                let (size, screen) = (choices.contents.preferred_size(), popup::screen_bounds(c));
                let mut y = r.y + r.height + scale(5);
                if y + size.height > screen.y + screen.height && r.y - scale(5) - size.height >= screen.y {
                    y = r.y - scale(5) - size.height;
                }
                let x = clamp_x(if c.is_left_to_right() { r.x } else { r.x - size.width }, size.width, screen);
                match &choices.popup {
                    Some(p) => {
                        p.pack();
                        p.set_location(x, y);
                    }
                    None => choices.popup = Some(popup::show(Some(c), choices.contents, x, y)),
                }
            }
            None => {
                if let Some(p) = choices.popup.take() {
                    p.hide();
                }
            }
        }
        *self.choices.borrow_mut() = Some(choices);
    }
    /// Replaces the current parameter with the selected choice.
    fn insert_choice(&self) {
        let choice = self.choices.borrow().as_ref().filter(|c| c.popup.is_some()).and_then(|c| c.visible.get(c.list.selected_index()?).cloned());
        let Some(choice) = choice else { return };
        match self.current_param() {
            Some((r, _)) => {
                self.component.select(r.start, r.end);
                replace_selection(self.component, choice.replacement_text());
                if self.active.get() {
                    self.move_to_field(true);
                }
            }
            None => provide_error_feedback(Some(self.component)),
        }
    }
}
