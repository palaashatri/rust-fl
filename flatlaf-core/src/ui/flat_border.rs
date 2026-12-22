//! Flat component borders (port of `FlatBorder` and its subclasses and of the
//! other component specific borders).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::styling::{self, StyleFields, StyleResult};
use super::styles::*;
use crate::defaults::ui_manager;
use crate::defaults::value::{InstanceParams, UIColor, Value};
use crate::graphics::shape::Shape;
use crate::graphics::{Graphics2D, Image, Paint};
use crate::laf::client_properties::*;
use crate::swing::constants::*;
use crate::ui::border::{scale_insets, Border, FlatEmptyBorder, FlatLineBorder};
use crate::ui::component::{Component, Kind};
use crate::ui::flat::button as flat_button;
use crate::ui::flat_ui_utils as fuu;
use crate::util::color::Color;
use crate::util::geom::{Insets, Rectangle};
use crate::util::hidpi;
use crate::util::ui_scale::{self, scale, scale_f};

/// Value of a style key of the closest ancestor (or self) of the given kind.
pub fn ancestor_style(c: Component, kind: Kind, key: &str) -> Option<Value> {
    let a = if c.kind() == kind { Some(c) } else { c.ancestor_of_kind(kind) }?;
    styling::styleable_value(a, key).filter(|v| !v.is_null())
}

/// Insets from `BasicBorders.MarginBorder`: the component margin.
fn margin_insets(c: Component) -> Insets {
    match c.kind() {
        k if k.is_button() || k.is_text_component() || k == Kind::ToolBar => c.margin().unwrap_or_default(),
        _ => Insets::default(),
    }
}

/// View component of a scroll pane.
pub fn scroll_pane_view(sp: Component) -> Option<Component> {
    sp.children().into_iter().find(|c| c.kind() == Kind::Viewport && c.layout_constraints().map(|v| v.as_str() == Some("VIEWPORT")).unwrap_or(true)).and_then(|v| v.child(0))
}

//---- FlatBorder ----

enum Variant {
    Plain,
    Button(FlatButtonBorderStyle),
    Round { s: FlatRoundBorderStyle, arc_styled: Cell<bool> },
    Text(FlatTextBorderStyle),
    ScrollPane { s: FlatScrollPaneBorderStyle, arc_styled: Cell<bool>, list_arc: i32, table_arc: i32, text_arc: i32, tree_arc: i32 },
}

/// Border for various components (port of `FlatBorder`, `FlatButtonBorder`,
/// `FlatRoundBorder`, `FlatTextBorder` and `FlatScrollPaneBorder`).
pub struct FlatBorder {
    pub base: FlatBorderStyle,
    v: Variant,
}

impl std::fmt::Debug for FlatBorder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self.v {
            Variant::Plain => "FlatBorder",
            Variant::Button(_) => "FlatButtonBorder",
            Variant::Round { .. } => "FlatRoundBorder",
            Variant::Text(_) => "FlatTextBorder",
            Variant::ScrollPane { .. } => "FlatScrollPaneBorder",
        })
    }
}

impl FlatBorder {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatBorder {
        FlatBorder { base: FlatBorderStyle::new(), v: Variant::Plain }
    }
    pub fn button() -> FlatBorder {
        let base = FlatBorderStyle::new();
        base.inner_focus_width.set(ui_manager::get_float_or("Button.innerFocusWidth", base.inner_focus_width.get()));
        base.border_width.set(ui_manager::get_float_or("Button.borderWidth", base.border_width.get()));
        base.border_color.set(ui_manager::get_ui_color("Button.startBorderColor").or_else(|| ui_manager::get_ui_color("Button.borderColor")));
        base.disabled_border_color.set(ui_manager::get_ui_color("Button.disabledBorderColor"));
        base.focused_border_color.set(ui_manager::get_ui_color("Button.focusedBorderColor"));
        FlatBorder { base, v: Variant::Button(FlatButtonBorderStyle::new()) }
    }
    pub fn round() -> FlatBorder {
        FlatBorder { base: FlatBorderStyle::new(), v: Variant::Round { s: FlatRoundBorderStyle::new(), arc_styled: Cell::new(false) } }
    }
    pub fn text() -> FlatBorder {
        FlatBorder { base: FlatBorderStyle::new(), v: Variant::Text(FlatTextBorderStyle::new()) }
    }
    pub fn scroll_pane() -> FlatBorder {
        FlatBorder {
            base: FlatBorderStyle::new(),
            v: Variant::ScrollPane {
                s: FlatScrollPaneBorderStyle::new(),
                arc_styled: Cell::new(false),
                list_arc: ui_manager::get_int_or("ScrollPane.List.arc", -1),
                table_arc: ui_manager::get_int_or("ScrollPane.Table.arc", -1),
                text_arc: ui_manager::get_int_or("ScrollPane.TextComponent.arc", -1),
                tree_arc: ui_manager::get_int_or("ScrollPane.Tree.arc", -1),
            },
        }
    }
    /// Whether this is a `FlatButtonBorder`.
    pub fn is_button_border(&self) -> bool {
        matches!(self.v, Variant::Button(_))
    }
    pub fn is_scroll_pane_border(&self) -> bool {
        matches!(self.v, Variant::ScrollPane { .. })
    }
    /// `FlatButtonBorder.toolbarSpacingInsets` (unscaled).
    pub fn toolbar_spacing_insets(&self) -> Insets {
        match &self.v {
            Variant::Button(s) => s.toolbar_spacing_insets.get().unwrap_or_default(),
            _ => Insets::default(),
        }
    }

    fn fields(&self) -> Vec<&dyn StyleFields> {
        match &self.v {
            Variant::Plain => vec![&self.base],
            Variant::Button(s) => vec![s, &self.base],
            Variant::Round { s, .. } => vec![s, &self.base],
            Variant::Text(s) => vec![s, &self.base],
            Variant::ScrollPane { s, .. } => vec![s, &self.base],
        }
    }

    fn is_enabled(&self, c: Component) -> bool {
        if c.kind() == Kind::ScrollPane {
            if let Some(v) = scroll_pane_view(c) {
                if !v.is_enabled() {
                    return false;
                }
            }
        }
        c.is_enabled()
    }

    fn is_focused(&self, c: Component) -> bool {
        if self.is_button_border() && !flat_button::is_focus_painted(c) {
            return false;
        }
        is_border_focused(c)
    }

    /// Color of outline property (e.g. for error state).
    fn outline_color(&self, c: Component) -> Option<Color> {
        let b = &self.base;
        let mut outline = c.client_property(OUTLINE);
        if outline.is_null() {
            outline = b.outline.get().map(Value::from).unwrap_or(Value::Null);
        }
        let focused = self.is_focused(c);
        if outline.is_null() {
            let (oc, ofc) = (b.outline_color.get(), b.outline_focused_color.get());
            outline = match (oc, ofc) {
                (Some(oc), Some(ofc)) => return Some(if focused { ofc.color } else { oc.color }),
                (Some(c), None) | (None, Some(c)) => Value::Color(c),
                _ => return None,
            };
        }
        match &outline {
            Value::Str(s) => {
                let pick = |f: &styling::Field<Option<UIColor>>, n: &styling::Field<Option<UIColor>>| if focused { f.color() } else { n.color() };
                match &**s {
                    OUTLINE_ERROR => pick(&b.error_focused_border_color, &b.error_border_color),
                    OUTLINE_WARNING => pick(&b.warning_focused_border_color, &b.warning_border_color),
                    OUTLINE_SUCCESS => pick(&b.success_focused_border_color, &b.success_border_color),
                    _ => None,
                }
            }
            Value::Color(col) => {
                let mut color = col.color;
                // use color functions to compute color for unfocused state
                if !focused {
                    if let Some(cc) = b.custom_border_color.get().filter(|c| c.is_derived()) {
                        color = cc.derive(color);
                    }
                }
                Some(color)
            }
            Value::List(l) if l.len() >= 2 => l[if focused { 0 } else { 1 }].as_color(),
            _ => None,
        }
    }

    fn focus_color(&self, c: Component) -> Option<Color> {
        if let Variant::Button(s) = &self.v {
            if s.toolbar_focus_color.is_some() && flat_button::is_tool_bar_button(c) {
                return s.toolbar_focus_color.color();
            }
            if c.is_default_button() {
                return s.default_focus_color.color();
            }
        }
        self.base.focus_color.color()
    }

    fn border_color(&self, c: Component) -> Option<Paint> {
        let b = &self.base;
        if let Variant::Button(s) = &self.v {
            let def = c.is_default_button();
            let selected = c.is_selected();
            let sel = |f: &styling::Field<Option<UIColor>>, n: &styling::Field<Option<UIColor>>| if selected { f.color().or_else(|| n.color()) } else { n.color() };
            let start = if def { s.default_border_color.color() } else { b.border_color.color() };
            let color = flat_button::button_state(
                c,
                if def { s.default_border_color.color() } else { sel(&s.selected_border_color, &b.border_color) },
                sel(&s.disabled_selected_border_color, &b.disabled_border_color),
                if def { s.default_focused_border_color.color() } else { sel(&s.focused_selected_border_color, &b.focused_border_color) },
                if def { s.default_hover_border_color.color() } else { sel(&s.hover_selected_border_color, &s.hover_border_color) },
                if def { s.default_pressed_border_color.color() } else { sel(&s.pressed_selected_border_color, &s.pressed_border_color) },
            );
            // change to gradient paint if start/end colors are specified
            let end = ui_manager::get_color(if def { "Button.default.endBorderColor" } else { "Button.endBorderColor" });
            if let (Some(st), Some(en)) = (start, end) {
                if color == start && st != en {
                    return Some(Paint::vertical_gradient(st, 0.0, en, c.height() as f32));
                }
            }
            return color.map(Paint::Color);
        }
        let color = if self.is_enabled(c) {
            if self.is_focused(c) {
                b.focused_border_color.color()
            } else {
                b.border_color.color()
            }
        } else {
            b.disabled_border_color.color()
        };
        color.map(Paint::Color)
    }

    fn is_cell_editor(&self, c: Component) -> bool {
        fuu::is_cell_editor(Some(c))
    }

    /// Unscaled focus width.
    pub fn focus_width(&self, c: Component) -> i32 {
        if self.is_button_border() && flat_button::is_tab_button(c) || self.is_cell_editor(c) {
            return 0;
        }
        self.base.focus_width.get()
    }
    fn border_width(&self, c: Component) -> f32 {
        match &self.v {
            Variant::Button(s) if c.is_default_button() => s.default_border_width.get(),
            _ => self.base.border_width.get(),
        }
    }
    /// Unscaled arc.
    pub fn arc(&self, c: Component) -> i32 {
        const ROUND: i32 = i16::MAX as i32;
        match &self.v {
            Variant::Plain => 0,
            _ if self.is_cell_editor(c) => 0,
            Variant::Button(s) => {
                if !c.kind().is_button() {
                    return 0;
                }
                match flat_button::button_type(c).as_deref() {
                    Some(BUTTON_TYPE_SQUARE) => 0,
                    Some(BUTTON_TYPE_ROUND_RECT) => ROUND,
                    _ => s.arc.get(),
                }
            }
            Variant::Round { s, arc_styled } => match fuu::is_round_rect(c).or(s.round_rect.get()) {
                Some(true) => ROUND,
                Some(false) => 0,
                None if !arc_styled.get() && mac_style_spinner_width(c).is_some() => ui_manager::get_int("TextComponent.arc"),
                None => s.arc.get(),
            },
            Variant::Text(s) => {
                if !c.kind().is_text_component() {
                    return 0;
                }
                match fuu::is_round_rect(c).or(s.round_rect.get()) {
                    Some(true) => ROUND,
                    Some(false) => 0,
                    None => s.arc.get(),
                }
            }
            Variant::ScrollPane { s, arc_styled, list_arc, table_arc, text_arc, tree_arc } => {
                if c.kind() != Kind::ScrollPane {
                    return 0;
                }
                if !arc_styled.get() {
                    let a = match scroll_pane_view(c).map(|v| v.kind()) {
                        Some(Kind::List) => *list_arc,
                        Some(Kind::Table) => *table_arc,
                        Some(Kind::Tree) => *tree_arc,
                        Some(k) if k.is_text_component() => *text_arc,
                        _ => -1,
                    };
                    if a >= 0 {
                        return a;
                    }
                }
                s.arc.get()
            }
        }
    }

    /// `FlatScrollPaneBorder.getLeftRightPadding()`
    pub fn left_right_padding(&self, c: Component) -> i32 {
        let arc = self.arc(c);
        if arc > 0 {
            (scale_f((arc as f32 / 2.0 - 1.0) * 0.9).round() as i32).max(0)
        } else {
            0
        }
    }

    fn paint_impl(&self, c: Component, g: &mut Graphics2D, mut x: i32, y: i32, mut width: i32, height: i32) {
        // make mac style spinner border smaller (border does not surround arrow buttons)
        if matches!(self.v, Variant::Round { .. }) {
            if let Some(w) = mac_style_spinner_width(c) {
                width -= w;
                if !c.is_left_to_right() {
                    x += w;
                }
            }
        }
        g.save();
        fuu::set_rendering_hints(g);
        let focus_width = scale_f(self.focus_width(c) as f32);
        let border_width = scale_f(self.border_width(c));
        let arc = scale_f(self.arc(c) as f32);
        let outline = self.outline_color(c);
        let is_sp = c.kind() == Kind::ScrollPane;
        let mut focus_inner_width = 0.0;
        let mut focus_color = None;
        if outline.is_some() || self.is_focused(c) {
            let inner = if !self.is_cell_editor(c) && !is_sp {
                if outline.is_some() {
                    self.base.inner_outline_width.get()
                } else {
                    self.base.inner_focus_width.get()
                }
            } else {
                0.0
            };
            if focus_width > 0.0 || inner > 0.0 {
                focus_color = outline.or_else(|| self.focus_color(c));
                focus_inner_width = border_width + scale_f(inner);
            }
        }
        let border_color = outline.map(Paint::Color).or_else(|| self.border_color(c));
        fuu::paint_outlined_component_ex(
            g, x, y, width, height, focus_width, 1.0, focus_inner_width, border_width, arc, focus_color.map(Paint::Color), border_color, None, is_sp,
        );
        g.restore();
    }

    fn paint_tool_bar_focus(&self, s: &FlatButtonBorderStyle, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        g.save();
        fuu::set_rendering_hints(g);
        let focus_width = scale_f(s.toolbar_focus_width.get());
        let arc = scale_f(self.arc(c) as f32);
        let r = fuu::subtract_insets(Rectangle::new(x, y, width, height), ui_scale::scale_insets(self.toolbar_spacing_insets()));
        let color = self.outline_color(c).or_else(|| self.focus_color(c));
        fuu::paint_outlined_component(g, r.x, r.y, r.width, r.height, 0.0, 0.0, 0.0, focus_width, arc, None, color.map(Paint::Color), None);
        g.restore();
    }

    /// Insets of `FlatBorder.getBorderInsets()`.
    fn base_insets(&self, c: Component) -> Insets {
        let ow = (scale_f(self.focus_width(c) as f32) + scale_f(1.0)).round() as i32;
        let m = margin_insets(c);
        let mut i = Insets::new(scale(m.top) + ow, scale(m.left) + ow, scale(m.bottom) + ow, scale(m.right) + ow);
        if self.is_cell_editor(c) {
            i.top = 0;
            i.bottom = 0;
            if c.is_left_to_right() {
                i.right = 0;
            } else {
                i.left = 0;
            }
        }
        i
    }
}

/// Width of arrow buttons if component is a macOS style spinner.
fn mac_style_spinner_width(c: Component) -> Option<i32> {
    if c.kind() != Kind::Spinner {
        return None;
    }
    c.ui()?.mac_style_buttons_width(c)
}

/// Whether the component (or its editor/view) is the permanent focus owner.
pub fn is_border_focused(c: Component) -> bool {
    match c.kind() {
        Kind::ScrollPane => match scroll_pane_view(c) {
            Some(v) => {
                if fuu::is_permanent_focus_owner(v) {
                    return true;
                }
                // check whether focused component is a cell editor of the view
                matches!(v.kind(), Kind::Table | Kind::Tree) && v.has_focus_within() && fuu::is_in_active_window(v)
            }
            None => false,
        },
        Kind::ComboBox | Kind::Spinner | Kind::Custom(_) => fuu::is_permanent_focus_owner(c) || (c.has_focus_within() && fuu::is_in_active_window(c)),
        _ => fuu::is_permanent_focus_owner(c),
    }
}

impl Border for FlatBorder {
    fn border_insets(&self, c: Component) -> Insets {
        match &self.v {
            Variant::Button(s) => {
                if flat_button::is_tool_bar_button(c) {
                    // In toolbars, use button margin only if explicitly set.
                    // Otherwise, use toolbar margin specified in UI defaults.
                    let margin = if c.is_prop_set("margin") { c.margin() } else { None }.or(s.toolbar_margin.get()).unwrap_or_default();
                    return ui_scale::scale_insets(fuu::add_insets(self.toolbar_spacing_insets(), margin));
                }
                let mut i = self.base_insets(c);
                // use smaller left and right insets for icon-only or single-character buttons (so that they are square)
                if flat_button::is_icon_only_or_single_character_button(c) && !c.is_prop_set("margin") {
                    i.left = i.top.min(i.bottom);
                    i.right = i.left;
                }
                i
            }
            Variant::ScrollPane { .. } => {
                let mut i = self.base_insets(c);
                let p = self.left_right_padding(c);
                i.left += p;
                i.right += p;
                i
            }
            _ => self.base_insets(c),
        }
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        if let Variant::Button(s) = &self.v {
            let tb = flat_button::is_tool_bar_button(c);
            if flat_button::is_content_area_filled(c)
                && !tb
                && (!flat_button::is_borderless_button(c) || fuu::is_permanent_focus_owner(c))
                && !flat_button::is_help_button(c)
                && !flat_button::is_tab_button(c)
            {
                self.paint_impl(c, g, x, y, width, height);
            } else if tb && self.is_focused(c) {
                self.paint_tool_bar_focus(s, c, g, x, y, width, height);
            }
            return;
        }
        self.paint_impl(c, g, x, y, width, height);
    }
    fn flat_focus_width(&self, c: Component) -> Option<f32> {
        Some(self.focus_width(c) as f32)
    }
    fn flat_line_width(&self, _c: Component) -> Option<f32> {
        Some(1.0)
    }
    fn flat_arc(&self, c: Component) -> Option<f32> {
        Some(self.arc(c) as f32)
    }
    fn clone_border(&self) -> Option<Rc<dyn Border>> {
        Some(Rc::new(match self.v {
            Variant::Plain => FlatBorder::new(),
            Variant::Button(_) => FlatBorder::button(),
            Variant::Round { .. } => FlatBorder::round(),
            Variant::Text(_) => FlatBorder::text(),
            Variant::ScrollPane { .. } => FlatBorder::scroll_pane(),
        }))
    }
    fn is_styleable(&self) -> bool {
        true
    }
    fn apply_style_property(&self, key: &str, value: &Value) -> StyleResult {
        let r = styling::apply_chain(&self.fields(), key, value)?;
        if key == "arc" {
            if let Variant::Round { arc_styled, .. } | Variant::ScrollPane { arc_styled, .. } = &self.v {
                arc_styled.set(!styling::is_restoring_old_values());
            }
        }
        Ok(r)
    }
    fn styleable_infos(&self) -> Vec<(String, &'static str)> {
        styling::infos_chain(&self.fields())
    }
    fn styleable_value(&self, key: &str) -> Option<Value> {
        styling::value_chain(&self.fields(), key)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

macro_rules! as_any {
    () => {
        fn as_any(&self) -> &dyn Any {
            self
        }
    };
}

//---- FlatMarginBorder ----

fn margin_border_insets(c: Component, i: Insets) -> Insets {
    let m = margin_insets(c);
    Insets::new(scale(m.top + i.top), scale(m.left + i.left), scale(m.bottom + i.bottom), scale(m.right + i.right))
}

/// Border that includes the component margin (port of `FlatMarginBorder`).
#[derive(Debug, Default)]
pub struct FlatMarginBorder(pub Insets);

impl Border for FlatMarginBorder {
    fn border_insets(&self, c: Component) -> Insets {
        margin_border_insets(c, self.0)
    }
    as_any!();
}

/// Border of menu items (port of `FlatMenuItemBorder`).
#[derive(Debug)]
pub struct FlatMenuItemBorder {
    menu_bar_item_margins: Insets,
}

impl Border for FlatMenuItemBorder {
    fn border_insets(&self, c: Component) -> Insets {
        match c.parent() {
            Some(p) if p.kind() == Kind::MenuBar => {
                let m = styling::styleable_value(p, "itemMargins").and_then(|v| v.as_insets()).unwrap_or(self.menu_bar_item_margins);
                ui_scale::scale_insets(m)
            }
            _ => margin_border_insets(c, Insets::default()),
        }
    }
    as_any!();
}

/// Border of menu bars (port of `FlatMenuBarBorder`).
#[derive(Debug)]
pub struct FlatMenuBarBorder(FlatMenuBarBorderStyle);

impl Border for FlatMenuBarBorder {
    fn border_insets(&self, c: Component) -> Insets {
        let m = if c.kind() == Kind::MenuBar { c.margin().unwrap_or_default() } else { Insets::default() };
        Insets::new(scale(m.top), scale(m.left), scale(m.bottom + 1), scale(m.right))
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        if crate::ui::flat::menu::use_unified_background(c) {
            return;
        }
        let lh = scale_f(1.0);
        if let Some(col) = self.0.border_color.color() {
            fuu::paint_filled_rectangle(g, col, x as f32, (y + height) as f32 - lh, width as f32, lh);
        }
    }
    fn clone_border(&self) -> Option<Rc<dyn Border>> {
        Some(Rc::new(FlatMenuBarBorder(FlatMenuBarBorderStyle::new())))
    }
    fn is_styleable(&self) -> bool {
        true
    }
    fn apply_style_property(&self, key: &str, value: &Value) -> StyleResult {
        self.0.apply(key, value)
    }
    fn styleable_infos(&self) -> Vec<(String, &'static str)> {
        styling::infos_chain(&[&self.0])
    }
    fn styleable_value(&self, key: &str) -> Option<Value> {
        self.0.value(key)
    }
    as_any!();
}

//---- FlatPopupMenuBorder ----

/// Border of popup menus (port of `FlatPopupMenuBorder`).
#[derive(Debug)]
pub struct FlatPopupMenuBorder {
    insets: Cell<Insets>,
    line_color: Option<Color>,
    border_color: RefCell<Option<UIColor>>,
}

impl FlatPopupMenuBorder {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatPopupMenuBorder {
        FlatPopupMenuBorder {
            insets: Cell::new(ui_manager::get_insets("PopupMenu.borderInsets").unwrap_or_default()),
            line_color: ui_manager::get_color("PopupMenu.borderColor"),
            border_color: RefCell::new(None),
        }
    }
    pub fn line_color(&self) -> Option<Color> {
        self.border_color.borrow().as_ref().map(|c| c.color).or(self.line_color)
    }
}

impl Border for FlatPopupMenuBorder {
    fn border_insets(&self, c: Component) -> Insets {
        // e.g. for combobox popups
        if c.child(0).map(|ch| ch.kind() == Kind::ScrollPane).unwrap_or(false) {
            let i = scale(1);
            return Insets::new(i, i, i, i);
        }
        scale_insets(Some(c), self.insets.get())
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        FlatLineBorder::new(self.insets.get(), self.line_color(), 1.0, -1).paint_border(c, g, x, y, width, height);
    }
    fn clone_border(&self) -> Option<Rc<dyn Border>> {
        Some(Rc::new(FlatPopupMenuBorder::new()))
    }
    fn is_styleable(&self) -> bool {
        true
    }
    fn apply_style_property(&self, key: &str, value: &Value) -> StyleResult {
        match key {
            "borderInsets" => {
                let i = value.as_insets().ok_or_else(|| styling::StyleError::Illegal("borderInsets: Insets expected".into()))?;
                Ok(Value::Insets(self.insets.replace(i)))
            }
            "borderColor" => {
                let old = self.line_color().map(Value::color).unwrap_or(Value::Null);
                *self.border_color.borrow_mut() = value.as_ui_color().cloned();
                Ok(old)
            }
            _ => styling::unknown(key),
        }
    }
    fn styleable_infos(&self) -> Vec<(String, &'static str)> {
        vec![("borderInsets".into(), "java.awt.Insets"), ("borderColor".into(), "java.awt.Color")]
    }
    fn styleable_value(&self, key: &str) -> Option<Value> {
        match key {
            "borderInsets" => Some(Value::Insets(self.insets.get())),
            "borderColor" => Some(self.border_color.borrow().clone().map(Value::Color).unwrap_or(Value::Null)),
            _ => None,
        }
    }
    as_any!();
}

//---- FlatToolBarBorder ----

const GRIP_DOT_COUNT: i32 = 4;
const GRIP_DOT_SIZE: i32 = 2;
const GRIP_SIZE: i32 = GRIP_DOT_SIZE * 3;

/// Border of tool bars, which paints the grip (port of `FlatToolBarBorder`).
#[derive(Debug)]
pub struct FlatToolBarBorder {
    margins: Insets,
    grip_color: Option<Color>,
}

impl FlatToolBarBorder {
    fn insets_without_grip(&self, c: Component) -> Insets {
        let m = ancestor_style_self(c, Kind::ToolBar, "borderMargins").and_then(|v| v.as_insets()).unwrap_or(self.margins);
        margin_border_insets(c, m)
    }
}

/// Style value if component is of the given kind.
fn ancestor_style_self(c: Component, kind: Kind, key: &str) -> Option<Value> {
    if c.kind() == kind {
        styling::styleable_value(c, key).filter(|v| !v.is_null())
    } else {
        None
    }
}

fn is_floatable_tool_bar(c: Component) -> bool {
    c.kind() == Kind::ToolBar && c.prop_bool("floatable")
}

impl Border for FlatToolBarBorder {
    fn border_insets(&self, c: Component) -> Insets {
        let mut i = self.insets_without_grip(c);
        if is_floatable_tool_bar(c) {
            let grip = scale(GRIP_SIZE);
            if c.prop_int("orientation") == HORIZONTAL {
                if c.is_left_to_right() {
                    i.left += grip;
                } else {
                    i.right += grip;
                }
            } else {
                i.top += grip;
            }
        }
        i
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        if !is_floatable_tool_bar(c) {
            return;
        }
        let Some(color) = ancestor_style_self(c, Kind::ToolBar, "gripColor").and_then(|v| v.as_color()).or(self.grip_color) else { return };
        g.save();
        fuu::set_rendering_hints(g);
        g.set_color(color);
        // like upstream, the location of the grip does not depend on the style `borderMargins`
        let mut r = fuu::subtract_insets(Rectangle::new(x, y, width, height), margin_border_insets(c, self.margins));
        let grip = scale(GRIP_SIZE);
        let vertical = c.prop_int("orientation") == VERTICAL;
        if !vertical {
            if !c.is_left_to_right() {
                r.x += r.width - grip;
            }
            r.width = grip;
        } else {
            r.height = grip;
        }
        fuu::paint_grip(g, r.x, r.y, r.width, r.height, vertical, GRIP_DOT_COUNT, GRIP_DOT_SIZE, GRIP_DOT_SIZE, false);
        g.restore();
    }
    as_any!();
}

//---- FlatListCellBorder and FlatTableCellBorder ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CellState {
    Default,
    Focused,
    Selected,
}

/// Cell border of lists and tables (port of `FlatListCellBorder` and `FlatTableCellBorder`).
#[derive(Debug)]
pub struct FlatCellBorder {
    kind: Kind,
    state: CellState,
    insets: Insets,
    line_color: Option<Color>,
    show_cell_focus_indicator: bool,
}

impl FlatCellBorder {
    fn new(kind: Kind, state: CellState) -> FlatCellBorder {
        let p = kind.defaults_prefix();
        FlatCellBorder {
            kind,
            state,
            insets: ui_manager::get_insets(&format!("{}.cellMargins", p)).unwrap_or_default(),
            line_color: ui_manager::get_color(&format!("{}.cellFocusColor", p)),
            show_cell_focus_indicator: ui_manager::get_bool(&format!("{}.showCellFocusIndicator", p)),
        }
    }
}

impl Border for FlatCellBorder {
    fn border_insets(&self, c: Component) -> Insets {
        let m = ancestor_style(c, self.kind, "cellMargins").and_then(|v| v.as_insets()).unwrap_or(self.insets);
        scale_insets(Some(c), m)
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, mut x: i32, mut y: i32, mut width: i32, mut height: i32) {
        if self.state == CellState::Default {
            return;
        }
        if self.state == CellState::Selected {
            let show = ancestor_style(c, self.kind, "showCellFocusIndicator").and_then(|v| v.as_bool()).unwrap_or(self.show_cell_focus_indicator);
            let owner = c.ancestor_of_kind(self.kind);
            if self.kind == Kind::List {
                if !show || owner.map(|l| crate::swing::list::selected_count(l) <= 1).unwrap_or(false) {
                    return;
                }
            } else if !show && owner.map(|t| !crate::swing::table::should_show_cell_focus_indicator(t)).unwrap_or(false) {
                return;
            }
        }
        let mut arc = -1;
        if self.kind == Kind::Table {
            if let Some(i) = ancestor_style(c, self.kind, "selectionInsets").and_then(|v| v.as_insets()) {
                x += i.left;
                y += i.top;
                width -= i.left + i.right;
                height -= i.top + i.bottom;
            }
            if let Some(a) = ancestor_style(c, self.kind, "selectionArc").and_then(|v| v.as_int()) {
                arc = a;
            }
        }
        let color = ancestor_style(c, self.kind, "cellFocusColor").and_then(|v| v.as_color()).or(self.line_color);
        FlatLineBorder::new(self.insets, color, 1.0, arc).paint_border(c, g, x, y, width, height);
    }
    as_any!();
}

//---- FlatTableHeaderBorder ----

/// Border of table header cells (port of `FlatTableHeaderBorder`).
#[derive(Debug)]
pub struct FlatTableHeaderBorder {
    base: FlatEmptyBorder,
    separator_color: Option<Color>,
    bottom_separator_color: Option<Color>,
    show_trailing_vertical_line: bool,
}

impl FlatTableHeaderBorder {
    fn hide_trailing_vertical_line(&self, header: Component) -> bool {
        if let Some(b) = ancestor_style(header, Kind::TableHeader, "showTrailingVerticalLine").and_then(|v| v.as_bool()) {
            return !b;
        }
        if self.show_trailing_vertical_line {
            return false;
        }
        // do not hide if table header is not a child of a scroll pane
        let Some(viewport) = header.parent() else { return false };
        let Some(sp) = viewport.parent().filter(|p| p.kind() == Kind::ScrollPane) else { return false };
        if viewport.layout_constraints().map(|v| v.as_str() != Some("COLUMN_HEADER")).unwrap_or(true) {
            return false;
        }
        // hide if vertical scroll bar is not shown
        let vsb = sp.children().into_iter().find(|c| c.kind() == Kind::ScrollBar && c.prop_int("orientation") == VERTICAL);
        match vsb {
            Some(v) if v.is_visible() => v.y() == viewport.y(),
            _ => true,
        }
    }
}

impl Border for FlatTableHeaderBorder {
    fn border_insets(&self, c: Component) -> Insets {
        match ancestor_style(c, Kind::TableHeader, "cellMargins").and_then(|v| v.as_insets()) {
            Some(m) => scale_insets(Some(c), m),
            None => self.base.border_insets(c),
        }
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        let header = c.ancestor_of_kind(Kind::TableHeader);
        let ltr = header.unwrap_or(c).is_left_to_right();
        let (mut left, mut right) = (!ltr, ltr);
        let (mut sep, mut bottom) = (self.separator_color, self.bottom_separator_color);
        if let Some(h) = header {
            let hx = c.convert_point(crate::util::geom::Point::new(x, y), h).x;
            if crate::swing::table::is_dragged_column(h, hx) {
                left = true;
                right = true;
            } else {
                if hx <= 0 && !ltr && self.hide_trailing_vertical_line(h) {
                    left = false;
                }
                if hx + width >= h.width() && ltr && self.hide_trailing_vertical_line(h) {
                    right = false;
                }
            }
            sep = ancestor_style(h, Kind::TableHeader, "separatorColor").and_then(|v| v.as_color()).or(sep);
            bottom = ancestor_style(h, Kind::TableHeader, "bottomSeparatorColor").and_then(|v| v.as_color()).or(bottom);
        }
        let lw = scale_f(1.0);
        let (xf, yf, wf, hf) = (x as f32, y as f32, width as f32, height as f32);
        g.save();
        fuu::set_rendering_hints(g);
        if let Some(sep) = sep {
            g.set_color(sep);
            if left {
                g.fill(&Shape::rect(xf, yf, lw, hf - lw));
            }
            if right {
                g.fill(&Shape::rect(xf + wf - lw, yf, lw, hf - lw));
            }
        }
        if let Some(b) = bottom {
            g.set_color(b);
            g.fill(&Shape::rect(xf, yf + hf - lw, wf, lw));
        }
        g.restore();
    }
    as_any!();
}

//---- FlatDropShadowBorder ----

//---- window borders ----

/// Window border used for non-native window decorations (`FlatRootPaneUI.FlatWindowBorder`).
#[derive(Debug)]
pub struct FlatWindowBorder {
    active_border_color: Option<UIColor>,
    inactive_border_color: Option<UIColor>,
    base_border_color: Option<Color>,
}

impl FlatWindowBorder {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        FlatWindowBorder {
            active_border_color: ui_manager::get_ui_color("RootPane.activeBorderColor"),
            inactive_border_color: ui_manager::get_ui_color("RootPane.inactiveBorderColor"),
            base_border_color: ui_manager::get_color("Panel.background"),
        }
    }
}

fn hide_window_border(c: Component) -> bool {
    crate::swing::window::is_maximized(c) || crate::swing::window::is_full_screen(c)
}

impl Border for FlatWindowBorder {
    fn border_insets(&self, c: Component) -> Insets {
        if hide_window_border(c) {
            Insets::default()
        } else {
            scale_insets(Some(c), Insets::new(1, 1, 1, 1))
        }
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        if hide_window_border(c) {
            return;
        }
        let active = fuu::is_in_active_window(c);
        let col = if active { &self.active_border_color } else { &self.inactive_border_color };
        if let Some(col) = fuu::derive_color(col.as_ref(), self.base_border_color) {
            g.set_color(col);
        }
        hidpi::paint_at_scale_1x(g, x, y, width, height, &mut |g, x, y, w, h, sf| {
            let old = fuu::set_rendering_hints(g);
            let lw = scale_f(1.0) * sf as f32;
            g.fill(&fuu::create_rectangle(x as f32, y as f32, w as f32, h as f32, lw));
            fuu::reset_rendering_hints(g, old);
        });
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Border painted below the title bar if there is no menu bar (`FlatRootPaneUI.FlatWindowTitleBorder`).
#[derive(Debug)]
pub struct FlatWindowTitleBorder {
    pub border_color: Color,
}

impl FlatWindowTitleBorder {
    fn show(&self, c: Component) -> bool {
        matches!(c.parent().map(|w| w.kind()), Some(Kind::Frame | Kind::Dialog)) && !crate::swing::window::menu_bar(c).is_some_and(|m| m.is_visible())
    }
}
impl Border for FlatWindowTitleBorder {
    fn border_insets(&self, c: Component) -> Insets {
        Insets::new(self.show(c) as i32, 0, 0, 0)
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, _height: i32) {
        if self.show(c) {
            fuu::paint_filled_rectangle(g, self.border_color, x as f32, y as f32, width as f32, scale_f(1.0));
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Border of internal frames (`FlatInternalFrameUI.FlatInternalFrameBorder`).
#[derive(Debug)]
pub struct FlatInternalFrameBorder {
    pub s: FlatInternalFrameUIStyle,
    margins: styling::Field<Option<Insets>>,
    active: FlatDropShadowBorder,
    inactive: FlatDropShadowBorder,
}

impl FlatInternalFrameBorder {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let shadow = |p: &str| {
            FlatDropShadowBorder::new(
                ui_manager::get_ui_color(&format!("InternalFrame.{}DropShadowColor", p)),
                ui_manager::get_insets(&format!("InternalFrame.{}DropShadowInsets", p)).unwrap_or_default(),
                ui_manager::get_float_or(&format!("InternalFrame.{}DropShadowOpacity", p), 0.5),
            )
        };
        FlatInternalFrameBorder {
            s: FlatInternalFrameUIStyle::new(),
            margins: styling::Field::new(ui_manager::get_insets("InternalFrame.borderMargins")),
            active: shadow("active"),
            inactive: shadow("inactive"),
        }
    }
    fn split<'a>(&self, key: &'a str) -> Option<(&FlatDropShadowBorder, &'static str)> {
        let (b, k): (_, &'a str) = match key.strip_prefix("active") {
            Some(k) => (&self.active, k),
            None => (&self.inactive, key.strip_prefix("inactive")?),
        };
        let k = match k {
            "DropShadowColor" => "shadowColor",
            "DropShadowInsets" => "shadowInsets",
            "DropShadowOpacity" => "shadowOpacity",
            _ => return None,
        };
        Some((b, k))
    }
}

impl Border for FlatInternalFrameBorder {
    fn border_insets(&self, c: Component) -> Insets {
        let m = self.margins.get().unwrap_or_default();
        if c.prop_bool("maximum") {
            let lw = self.s.border_line_width.get();
            return Insets::new(scale(lw.min(m.top)), scale(lw.min(m.left)), scale(lw.min(m.bottom)), scale(lw.min(m.right)));
        }
        scale_insets(Some(c), m)
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        let i = self.border_insets(c);
        let lw = scale_f(self.s.border_line_width.get() as f32);
        let (rx, ry) = ((x + i.left) as f32 - lw, (y + i.top) as f32 - lw);
        let (rw, rh) = ((width - i.width()) as f32 + lw * 2.0, (height - i.height()) as f32 + lw * 2.0);
        g.save();
        fuu::set_rendering_hints(g);
        let selected = c.prop_bool("selected");
        if let Some(col) = if selected { self.s.active_border_color.color() } else { self.s.inactive_border_color.color() } {
            g.set_color(col);
        }
        // paint drop shadow
        if self.s.drop_shadow_painted.get() {
            let b = if selected { &self.active } else { &self.inactive };
            let di = b.border_insets(c);
            b.paint_border(c, g, rx as i32 - di.left, ry as i32 - di.top, rw as i32 + di.width(), rh as i32 + di.height());
        }
        // paint border
        g.fill(&fuu::create_rectangle(rx, ry, rw, rh, lw));
        g.restore();
    }
    fn clone_border(&self) -> Option<Rc<dyn Border>> {
        Some(Rc::new(FlatInternalFrameBorder::new()))
    }
    fn is_styleable(&self) -> bool {
        true
    }
    fn apply_style_property(&self, key: &str, value: &Value) -> StyleResult {
        if key == "borderMargins" {
            return styling::set_field(&self.margins, key, value);
        }
        if let Some((b, k)) = self.split(key) {
            return b.apply_style_property(k, value);
        }
        self.s.apply(key, value)
    }
    fn styleable_infos(&self) -> Vec<(String, &'static str)> {
        let mut v = styling::infos_chain(&[&self.s]);
        v.push(("borderMargins".into(), "java.awt.Insets"));
        for p in ["active", "inactive"] {
            v.push((format!("{}DropShadowColor", p), "java.awt.Color"));
            v.push((format!("{}DropShadowInsets", p), "java.awt.Insets"));
            v.push((format!("{}DropShadowOpacity", p), "float"));
        }
        v
    }
    fn styleable_value(&self, key: &str) -> Option<Value> {
        if key == "borderMargins" {
            return Some(self.margins.get().map(Value::Insets).unwrap_or(Value::Null));
        }
        if let Some((b, k)) = self.split(key) {
            return b.styleable_value(k);
        }
        self.s.value(key)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Drop shadow border (port of `FlatDropShadowBorder`).
#[derive(Debug)]
pub struct FlatDropShadowBorder {
    s: FlatDropShadowBorderStyle,
    #[allow(clippy::type_complexity)]
    cache: RefCell<Option<((Color, u32, i32, u32), Image)>>,
}

fn non_negative(i: Insets) -> Insets {
    Insets::new(i.top.max(0), i.left.max(0), i.bottom.max(0), i.right.max(0))
}

impl FlatDropShadowBorder {
    pub fn new(shadow_color: Option<UIColor>, shadow_insets: Insets, shadow_opacity: f32) -> FlatDropShadowBorder {
        let s = FlatDropShadowBorderStyle::new();
        s.shadow_color.set(shadow_color);
        s.shadow_insets.set(Some(shadow_insets));
        s.shadow_opacity.set(shadow_opacity.clamp(0.0, 1.0));
        FlatDropShadowBorder { s, cache: RefCell::new(None) }
    }
    pub fn with_size(shadow_color: Option<UIColor>, size: i32, opacity: f32) -> FlatDropShadowBorder {
        Self::new(shadow_color, Insets::new(-size, -size, size, size), opacity)
    }
    fn insets(&self) -> Insets {
        self.s.shadow_insets.get().unwrap_or_default()
    }
    fn shadow_size(&self) -> i32 {
        let i = self.insets();
        i.left.max(i.right).max(i.top.max(i.bottom))
    }

    fn create_shadow_image(color: Color, size: i32, opacity: f32, scale_factor: f32) -> Option<Image> {
        let wh = (size * 2 - 1).max(1);
        let center = (size - 1) as f32;
        let alpha = (255.0 * opacity) as i32;
        let rgb = |a: i32| Color::from_ints(color.red(), color.green(), color.blue(), a);
        let radius = size as f32 - 0.75 * scale_factor;
        let mut data = Vec::with_capacity((wh * wh * 4) as usize);
        let (c0, c1, c2) = (rgb(alpha), rgb(alpha / 2), rgb(0));
        for y in 0..wh {
            for x in 0..wh {
                // distance of pixel center from center of gradient
                let (dx, dy) = (x as f32 + 0.5 - center, y as f32 + 0.5 - center);
                let t = if radius > 0.0 { ((dx * dx + dy * dy).sqrt() / radius).min(1.0) } else { 1.0 };
                let lerp = |a: i32, b: i32, f: f32| a as f32 + (b - a) as f32 * f;
                let a = if t < 0.35 { lerp(c0.alpha(), c1.alpha(), t / 0.35) } else { lerp(c1.alpha(), c2.alpha(), (t - 0.35) / 0.65) };
                data.extend_from_slice(&[color.red() as u8, color.green() as u8, color.blue() as u8, a.round() as u8]);
            }
        }
        Image::from_rgba(wh as u32, wh as u32, &data)
    }

    fn paint_impl(&self, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32, sf: f64) {
        let sc = |v: i32| (scale(v) as f64 * sf).ceil() as i32;
        let color = self.s.shadow_color.color().unwrap_or_else(|| g.color());
        let size = sc(self.shadow_size());
        let usf = ui_scale::user_scale_factor();
        let key = (color, self.s.shadow_opacity.get().to_bits(), size, (sf as f32 * usf).to_bits());
        if self.cache.borrow().as_ref().map(|c| c.0 != key).unwrap_or(true) {
            let Some(img) = Self::create_shadow_image(color, size, self.s.shadow_opacity.get(), sf as f32 * usf) else { return };
            *self.cache.borrow_mut() = Some((key, img));
        }
        let cache = self.cache.borrow();
        let Some((_, img)) = cache.as_ref() else { return };
        let i = self.insets();
        let (left, right, top, bottom) = (sc(i.left), sc(i.right), sc(i.top), sc(i.bottom));
        // shadow outer coordinates
        let (x1o, y1o) = (x - left.min(0), y - top.min(0));
        let (x2o, y2o) = (x + width + right.min(0), y + height + bottom.min(0));
        // shadow inner coordinates
        let (x1i, y1i, x2i, y2i) = (x1o + size, y1o + size, x2o - size, y2o - size);
        let wh = size * 2 - 1;
        let ce = size - 1;
        let mut draw = |cond: bool, dx1, dy1, dx2, dy2, sx1, sy1, sx2, sy2| {
            if cond {
                g.draw_image_region(img, Rectangle::new(dx1, dy1, dx2 - dx1, dy2 - dy1), Rectangle::new(sx1, sy1, sx2 - sx1, sy2 - sy1));
            }
        };
        draw(left > 0 || top > 0, x1o, y1o, x1i, y1i, 0, 0, ce, ce);
        draw(top > 0, x1i, y1o, x2i, y1i, ce, 0, ce + 1, ce);
        draw(right > 0 || top > 0, x2i, y1o, x2o, y1i, ce, 0, wh, ce);
        draw(left > 0, x1o, y1i, x1i, y2i, 0, ce, ce, ce + 1);
        draw(right > 0, x2i, y1i, x2o, y2i, ce, ce, wh, ce + 1);
        draw(left > 0 || bottom > 0, x1o, y2i, x1i, y2o, 0, ce, ce, wh);
        draw(bottom > 0, x1i, y2i, x2i, y2o, ce, ce, ce + 1, wh);
        draw(right > 0 || bottom > 0, x2i, y2i, x2o, y2o, ce, ce, wh, wh);
    }
}

impl Border for FlatDropShadowBorder {
    fn border_insets(&self, c: Component) -> Insets {
        scale_insets(Some(c), non_negative(self.insets()))
    }
    fn paint_border(&self, _c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        if self.shadow_size() <= 0 {
            return;
        }
        hidpi::paint_at_scale_1x(g, x, y, width, height, &mut |g, x, y, w, h, sf| self.paint_impl(g, x, y, w, h, sf));
    }
    fn clone_border(&self) -> Option<Rc<dyn Border>> {
        Some(Rc::new(Self::new(self.s.shadow_color.get(), self.insets(), self.s.shadow_opacity.get())))
    }
    fn is_styleable(&self) -> bool {
        true
    }
    fn apply_style_property(&self, key: &str, value: &Value) -> StyleResult {
        self.s.apply(key, value)
    }
    fn styleable_infos(&self) -> Vec<(String, &'static str)> {
        styling::infos_chain(&[&self.s])
    }
    fn styleable_value(&self, key: &str) -> Option<Value> {
        self.s.value(key)
    }
    as_any!();
}

//---- registry ----

pub(crate) fn register_classes() {
    fn reg(class: &str, f: crate::registry::Factory) {
        crate::registry::register(&format!("com.formdev.flatlaf.ui.{}", class), f);
    }
    fn b(b: impl Border) -> Option<Value> {
        Some(Value::Border(Rc::new(b)))
    }
    reg("FlatBorder", |_| b(FlatBorder::new()));
    reg("FlatButtonBorder", |_| b(FlatBorder::button()));
    reg("FlatRoundBorder", |_| b(FlatBorder::round()));
    reg("FlatTextBorder", |_| b(FlatBorder::text()));
    reg("FlatScrollPaneBorder", |_| b(FlatBorder::scroll_pane()));
    reg("FlatMarginBorder", |_| b(FlatMarginBorder::default()));
    reg("FlatMenuItemBorder", |_| b(FlatMenuItemBorder { menu_bar_item_margins: ui_manager::get_insets("MenuBar.itemMargins").unwrap_or_default() }));
    reg("FlatMenuBarBorder", |_| b(FlatMenuBarBorder(FlatMenuBarBorderStyle::new())));
    reg("FlatPopupMenuBorder", |_| b(FlatPopupMenuBorder::new()));
    reg("FlatToolBarBorder", |_| {
        b(FlatToolBarBorder { margins: ui_manager::get_insets("ToolBar.borderMargins").unwrap_or_default(), grip_color: ui_manager::get_color("ToolBar.gripColor") })
    });
    reg("FlatListCellBorder$Default", |_| b(FlatCellBorder::new(Kind::List, CellState::Default)));
    reg("FlatListCellBorder$Focused", |_| b(FlatCellBorder::new(Kind::List, CellState::Focused)));
    reg("FlatListCellBorder$Selected", |_| b(FlatCellBorder::new(Kind::List, CellState::Selected)));
    reg("FlatTableCellBorder$Default", |_| b(FlatCellBorder::new(Kind::Table, CellState::Default)));
    reg("FlatTableCellBorder$Focused", |_| b(FlatCellBorder::new(Kind::Table, CellState::Focused)));
    reg("FlatTableCellBorder$Selected", |_| b(FlatCellBorder::new(Kind::Table, CellState::Selected)));
    reg("FlatTableHeaderBorder", |_| {
        b(FlatTableHeaderBorder {
            base: FlatEmptyBorder::new(ui_manager::get_insets("TableHeader.cellMargins").unwrap_or_default()),
            separator_color: ui_manager::get_color("TableHeader.separatorColor"),
            bottom_separator_color: ui_manager::get_color("TableHeader.bottomSeparatorColor"),
            show_trailing_vertical_line: ui_manager::get_bool("TableHeader.showTrailingVerticalLine"),
        })
    });
    reg("FlatRootPaneUI$FlatWindowBorder", |_| b(FlatWindowBorder::new()));
    reg("FlatInternalFrameUI$FlatInternalFrameBorder", |_| b(FlatInternalFrameBorder::new()));
    reg("FlatDropShadowBorder", |p: &InstanceParams| {
        let color = p.color(0).map(UIColor::plain);
        b(match p.len() {
            3 => FlatDropShadowBorder::with_size(color, p.int(1)?, p.float(2)?),
            _ => FlatDropShadowBorder::with_size(color, 4, 0.5),
        })
    });
}
