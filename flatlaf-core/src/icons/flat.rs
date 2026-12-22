//! The Flat icons. All icons are painted with vector graphics in unscaled
//! coordinates and scaled with the user scale factor.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::f32::consts::{FRAC_PI_2, PI};
use std::fmt;
use std::rc::Rc;

use super::Icon;
use crate::defaults::ui_manager;
use crate::defaults::value::{UIColor, Value};
use crate::graphics::shape::{Path2D, Shape};
use crate::graphics::{Cap, Graphics2D, Join, Stroke};
use crate::laf::client_properties::{SELECTED_STATE, SELECTED_STATE_INDETERMINATE};
use crate::ui::component::{Component, Kind};
use crate::ui::flat::button::{button_state, is_focus_painted};
use crate::ui::flat_border::ancestor_style;
use crate::ui::flat_ui_utils::{self as fuu, create_path, create_path_ex, CLOSE_PATH, MOVE_TO, QUAD_TO, ROUNDED};
use crate::ui::styles::*;
use crate::ui::styling::{self, Field, StyleFields, StyleResult};
use crate::util::color::Color;
use crate::util::geom::{Dimension, Insets};
use crate::util::hidpi;
use crate::util::system_info;
use crate::util::ui_scale::{self, scale, scale_f};

type Col = Option<UIColor>;

/// `FlatCheckBoxIcon.getUIColor(key, style)`: color for icon style (e.g. `CheckBox.icon[filled].background`).
pub fn styled_color(key: &str, style: Option<&str>) -> Col {
    style.and_then(|s| ui_manager::get_ui_color(&style_key(key, s))).or_else(|| ui_manager::get_ui_color(key))
}
/// `FlatCheckBoxIcon.getUIFloat(key, default, style)`
pub fn styled_float(key: &str, default: f32, style: Option<&str>) -> f32 {
    style.and_then(|s| ui_manager::get(&style_key(key, s)).as_float()).unwrap_or_else(|| ui_manager::get_float_or(key, default))
}
fn style_key(key: &str, style: &str) -> String {
    key.replace(".icon.", &format!(".icon[{}].", style))
}

fn scaled_size(size: i32, icon_scale: f32) -> i32 {
    let s = scale(size);
    if icon_scale == 1.0 {
        s
    } else {
        (s as f32 * icon_scale).round() as i32
    }
}

/// `FlatAbstractIcon.paintIcon()`
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_flat(g: &mut Graphics2D, x: i32, y: i32, icon_scale: f32, offset: (f32, f32), color: Option<Color>, background: impl FnOnce(&mut Graphics2D), paint: impl FnOnce(&mut Graphics2D)) {
    g.save();
    fuu::set_rendering_hints(g);
    background(g);
    g.translate(x as f32, y as f32);
    if offset != (0.0, 0.0) {
        g.translate(scale_f(offset.0), scale_f(offset.1));
    }
    let f = ui_scale::user_scale_factor();
    if f != 1.0 {
        g.scale(f, f);
    }
    if icon_scale != 1.0 {
        g.scale(icon_scale, icon_scale);
    }
    g.set_stroke(Stroke::default());
    if let Some(c) = color {
        g.set_color(c);
    }
    paint(g);
    g.restore();
}

fn set_color(g: &mut Graphics2D, c: Option<Color>) {
    if let Some(c) = c {
        g.set_color(c);
    }
}
fn stroke(g: &mut Graphics2D, w: f32, cap: Cap, join: Join) {
    g.set_stroke(Stroke::with(w, cap, join));
}
fn round_stroke(g: &mut Graphics2D) {
    g.set_stroke_pure(true);
    stroke(g, 1.0, Cap::Round, Join::Round);
}
fn even_odd(shapes: &[Shape]) -> Shape {
    let mut p = Path2D::even_odd();
    for s in shapes {
        p.append(s);
    }
    Shape::Path(p)
}
fn cross(mx: f32, my: f32, r: f32) -> Shape {
    let mut p = Path2D::even_odd();
    p.move_to(mx - r, my - r);
    p.line_to(mx + r, my + r);
    p.move_to(mx - r, my + r);
    p.line_to(mx + r, my - r);
    Shape::Path(p)
}
fn color(key: &str) -> Option<Color> {
    ui_manager::get_color(key)
}

//---- simple icons ----

type PaintFn = Rc<dyn Fn(Option<Component>, &mut Graphics2D)>;

/// Icon painted by a function (used for all non-styleable Flat icons).
#[derive(Clone)]
pub struct FlatIcon {
    name: &'static str,
    width: i32,
    height: i32,
    color: Option<Color>,
    scale: f32,
    paint: PaintFn,
}

impl FlatIcon {
    /// Creates an icon (replacement for subclassing `FlatAbstractIcon`).
    ///
    /// `width`/`height` are unscaled; `paint` paints in unscaled coordinates.
    pub fn new(name: &'static str, width: i32, height: i32, color: Option<Color>, paint: impl Fn(Option<Component>, &mut Graphics2D) + 'static) -> FlatIcon {
        FlatIcon { name, width, height, color, scale: 1.0, paint: Rc::new(paint) }
    }
    pub fn with_scale(mut self, scale: f32) -> FlatIcon {
        self.scale = scale;
        self
    }
}
impl fmt::Debug for FlatIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}
impl Icon for FlatIcon {
    fn type_name(&self) -> &'static str {
        self.name
    }
    fn icon_width(&self) -> i32 {
        scaled_size(self.width, self.scale)
    }
    fn icon_height(&self) -> i32 {
        scaled_size(self.height, self.scale)
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        paint_flat(g, x, y, self.scale, (0.0, 0.0), self.color, |_| {}, |g| (self.paint)(c, g));
    }
    fn clone_icon(&self) -> Option<Rc<dyn Icon>> {
        Some(Rc::new(self.clone()))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

macro_rules! styleable_icon {
    ($t:ty, |$s:ident| $chain:expr, $new:expr) => {
        fn clone_icon(&self) -> Option<Rc<dyn Icon>> {
            let $s = self;
            Some(Rc::new($new))
        }
        fn is_styleable(&self) -> bool {
            true
        }
        fn apply_style_property(&self, key: &str, value: &Value) -> StyleResult {
            let $s = self;
            styling::apply_chain(&$chain, key, value)
        }
        fn styleable_infos(&self) -> Vec<(String, &'static str)> {
            let $s = self;
            styling::infos_chain(&$chain)
        }
        fn styleable_value(&self, key: &str) -> Option<Value> {
            let $s = self;
            styling::value_chain(&$chain, key)
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
    };
}

//---- check box and radio button ----

/// Icon for check boxes and radio buttons (port of `FlatCheckBoxIcon` and `FlatRadioButtonIcon`).
pub struct FlatCheckBoxIcon {
    pub s: FlatCheckBoxIconStyle,
    /// style of radio button icon
    pub radio: Option<FlatRadioButtonIconStyle>,
    /// overrides the selected state of the component (used for boolean table cells)
    pub selected: Option<bool>,
}

const ICON_SIZE: f32 = 15.0;
const UNSET: f32 = f32::MIN_POSITIVE;

impl fmt::Debug for FlatCheckBoxIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.radio.is_some() { "FlatRadioButtonIcon" } else { "FlatCheckBoxIcon" })
    }
}

impl FlatCheckBoxIcon {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatCheckBoxIcon {
        FlatCheckBoxIcon { s: FlatCheckBoxIconStyle::new(ui_manager::get_string("CheckBox.icon.style")), radio: None, selected: None }
    }
    pub fn radio() -> FlatCheckBoxIcon {
        let style = ui_manager::get_string("RadioButton.icon.style");
        FlatCheckBoxIcon { s: FlatCheckBoxIconStyle::new(style.clone()), radio: Some(FlatRadioButtonIconStyle::new(style)), selected: None }
    }
    /// Focus width including icon scale (not user scaled).
    pub fn focus_width(&self) -> f32 {
        self.s.focus_width.get() * self.s.scale.get()
    }

    /// Paints the icon for the given state; `state` picks a color for the button state.
    fn paint(&self, c: Option<Component>, g: &mut Graphics2D) {
        let s = &self.s;
        let indeterminate = c.map(|c| c.client_property_str(SELECTED_STATE).as_deref() == Some(SELECTED_STATE_INDETERMINATE)).unwrap_or(false);
        let selected = indeterminate || self.selected.unwrap_or_else(|| c.map(|c| c.is_selected()).unwrap_or(false));
        let focused = c.map(fuu::is_permanent_focus_owner).unwrap_or(false);
        let enabled = c.map(|c| c.is_enabled()).unwrap_or(true);

        let mut bw = UNSET;
        if !enabled {
            bw = if indeterminate && s.disabled_indeterminate_border_width.get() != UNSET {
                s.disabled_indeterminate_border_width.get()
            } else if selected {
                s.disabled_selected_border_width.get()
            } else {
                s.selected_border_width.get()
            };
        }
        if bw == UNSET {
            bw = if indeterminate && s.indeterminate_border_width.get() != UNSET {
                s.indeterminate_border_width.get()
            } else if selected && s.selected_border_width.get() != UNSET {
                s.selected_border_width.get()
            } else {
                s.border_width.get()
            };
        }

        // color for indeterminate, selected or normal state (with fallback)
        let pick = |i: &Field<Col>, sel: &Field<Col>, n: &Field<Col>| -> Col {
            if indeterminate && i.is_some() {
                i.get()
            } else if selected && sel.is_some() {
                sel.get()
            } else {
                n.get()
            }
        };
        let st = |a: Col, b: Col, f: Col, h: Col, p: Col| match c {
            Some(c) => button_state(c, a, b, f, h, p),
            None => a,
        };

        // paint focused border
        let fw = s.focus_width.get();
        if focused && fw > 0.0 && c.map(is_focus_painted).unwrap_or(false) {
            set_color(g, s.focus_color.color());
            if self.radio.is_some() {
                let wh = ICON_SIZE + fw * 2.0;
                g.fill(&Shape::ellipse(-fw, -fw, wh, wh));
            } else {
                let wh = ICON_SIZE - 1.0 + fw * 2.0;
                let a = s.arc.get() as f32 + fw * 2.0;
                g.fill(&Shape::round_rect(-fw + 1.0, -fw, wh, wh, a, a));
            }
        }

        // paint border
        let bc = st(
            pick(&s.indeterminate_border_color, &s.selected_border_color, &s.border_color),
            pick(&s.disabled_indeterminate_border_color, &s.disabled_selected_border_color, &s.disabled_border_color),
            pick(&s.focused_indeterminate_border_color, &s.focused_selected_border_color, &s.focused_border_color),
            pick(&s.hover_indeterminate_border_color, &s.hover_selected_border_color, &s.hover_border_color),
            pick(&s.pressed_indeterminate_border_color, &s.pressed_selected_border_color, &s.pressed_border_color),
        );
        set_color(g, bc.map(|c| c.color));
        if bw != 0.0 {
            if self.radio.is_some() {
                g.fill(&Shape::ellipse(0.0, 0.0, 15.0, 15.0));
            } else {
                let a = s.arc.get() as f32;
                g.fill(&Shape::round_rect(1.0, 0.0, 14.0, 14.0, a, a));
            }
        }

        // paint background
        let base_bg = pick(&s.indeterminate_background, &s.selected_background, &s.background).map(|c| c.color);
        let bg = st(
            pick(&s.indeterminate_background, &s.selected_background, &s.background),
            pick(&s.disabled_indeterminate_background, &s.disabled_selected_background, &s.disabled_background),
            pick(&s.focused_indeterminate_background, &s.focused_selected_background, &s.focused_background),
            pick(&s.hover_indeterminate_background, &s.hover_selected_background, &s.hover_background),
            pick(&s.pressed_indeterminate_background, &s.pressed_selected_background, &s.pressed_background),
        );
        let bg = fuu::derive_color(bg.as_ref(), base_bg);
        let bg_shape = if self.radio.is_some() {
            let wh = 15.0 - bw * 2.0;
            Shape::ellipse(bw, bw, wh, wh)
        } else {
            let wh = 14.0 - bw * 2.0;
            let a = s.arc.get() as f32 - bw;
            Shape::round_rect(1.0 + bw, bw, wh, wh, a, a)
        };
        if let Some(bg) = bg {
            if !bg.is_opaque() {
                // fill background with default color before filling with non-opaque background
                set_color(g, base_bg);
                g.fill(&bg_shape);
            }
            g.set_color(bg);
            g.fill(&bg_shape);
        }

        // paint checkmark
        if selected {
            let p2 = |i: &Field<Col>, n: &Field<Col>| if indeterminate && i.is_some() { i.get() } else { n.get() };
            let cc = st(
                p2(&s.indeterminate_checkmark_color, &s.checkmark_color),
                p2(&s.disabled_indeterminate_checkmark_color, &s.disabled_checkmark_color),
                p2(&s.focused_indeterminate_checkmark_color, &s.focused_checkmark_color),
                p2(&s.hover_indeterminate_checkmark_color, &s.hover_checkmark_color),
                p2(&s.pressed_indeterminate_checkmark_color, &s.pressed_checkmark_color),
            );
            set_color(g, cc.map(|c| c.color));
            if indeterminate {
                g.fill(&Shape::round_rect(3.75, 5.75, 8.5, 2.5, 2.0, 2.0));
            } else if let Some(r) = &self.radio {
                let d = r.center_diameter.get();
                let xy = (ICON_SIZE - d) / 2.0;
                g.fill(&Shape::ellipse(xy, xy, d, d));
            } else {
                paint_checkmark(g);
            }
        }
    }

    fn fields(&self) -> Vec<&dyn StyleFields> {
        match &self.radio {
            Some(r) => vec![r, &self.s],
            None => vec![&self.s],
        }
    }
}

fn paint_checkmark(g: &mut Graphics2D) {
    let mut p = Path2D::new();
    p.move_to(4.5, 7.5);
    p.line_to(6.6, 10.0);
    p.line_to(11.25, 3.5);
    stroke(g, 1.9, Cap::Round, Join::Round);
    g.draw(&Shape::Path(p));
}

impl Icon for FlatCheckBoxIcon {
    fn icon_width(&self) -> i32 {
        scaled_size(15, self.s.scale.get())
    }
    fn icon_height(&self) -> i32 {
        scaled_size(15, self.s.scale.get())
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        paint_flat(g, x, y, self.s.scale.get(), (self.s.x_offset.get(), self.s.y_offset.get()), None, |_| {}, |g| self.paint(c, g));
    }
    styleable_icon!(Self, |s| s.fields(), if s.radio.is_some() { FlatCheckBoxIcon::radio() } else { FlatCheckBoxIcon::new() });
}

//---- menu item icons ----

fn is_underline_selection() -> bool {
    ui_manager::get_string("MenuItem.selectionType").as_deref() == Some("underline")
}

/// Icon for check box and radio button menu items (port of `FlatCheckBoxMenuItemIcon`
/// and `FlatRadioButtonMenuItemIcon`).
#[derive(Debug)]
pub struct FlatCheckBoxMenuItemIcon {
    s: FlatCheckBoxMenuItemIconStyle,
    radio: bool,
}

impl FlatCheckBoxMenuItemIcon {
    pub fn new(radio: bool) -> Self {
        FlatCheckBoxMenuItemIcon { s: FlatCheckBoxMenuItemIconStyle::new(), radio }
    }
}

impl Icon for FlatCheckBoxMenuItemIcon {
    fn icon_width(&self) -> i32 {
        scaled_size(15, self.s.scale.get())
    }
    fn icon_height(&self) -> i32 {
        scaled_size(15, self.s.scale.get())
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        paint_flat(g, x, y, self.s.scale.get(), (0.0, 0.0), None, |_| {}, |g| {
            let Some(c) = c.filter(|c| c.is_selected()) else { return };
            let color = if c.kind().is_menu_item() && c.is_armed() && !is_underline_selection() {
                &self.s.selection_foreground
            } else if c.is_enabled() {
                &self.s.checkmark_color
            } else {
                &self.s.disabled_checkmark_color
            };
            set_color(g, color.color());
            if self.radio {
                g.fill(&Shape::ellipse(4.0, 4.0, 7.0, 7.0));
            } else {
                paint_checkmark(g);
            }
        });
    }
    styleable_icon!(Self, |s| [&s.s as &dyn StyleFields], FlatCheckBoxMenuItemIcon::new(s.radio));
}

/// Check mark shown in combo box popups (port of `FlatComboBoxUI.MacCheckedItemIcon`).
#[derive(Debug)]
pub struct MacCheckedItemIcon;

impl Icon for MacCheckedItemIcon {
    fn icon_width(&self) -> i32 {
        scaled_size(15, 1.0)
    }
    fn icon_height(&self) -> i32 {
        scaled_size(15, 1.0)
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        paint_flat(g, x, y, 1.0, (0.0, 0.0), None, |_| {}, |g| {
            set_color(g, c.and_then(|c| c.foreground()));
            paint_checkmark(g);
        });
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Arrow icon of menus (port of `FlatMenuArrowIcon`).
#[derive(Debug)]
pub struct FlatMenuArrowIcon(FlatMenuArrowIconStyle);

impl Icon for FlatMenuArrowIcon {
    fn icon_width(&self) -> i32 {
        scaled_size(6, self.0.scale.get())
    }
    fn icon_height(&self) -> i32 {
        scaled_size(10, self.0.scale.get())
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        paint_flat(g, x, y, self.0.scale.get(), (0.0, 0.0), None, |_| {}, |g| {
            if c.map(|c| !c.is_left_to_right()).unwrap_or(false) {
                g.rotate_around(PI, 3.0, 5.0);
            }
            let col = match c {
                Some(c) if c.kind() == Kind::Menu && c.is_selected() && !is_underline_selection() => &self.0.selection_foreground,
                Some(c) if !c.is_enabled() => &self.0.disabled_arrow_color,
                _ => &self.0.arrow_color,
            };
            set_color(g, col.color());
            if fuu::is_chevron(self.0.arrow_type.get().as_deref()) {
                g.set_stroke(Stroke::new(1.0));
                g.draw(&create_path_ex(false, &[1., 1., 5., 5., 1., 9.]));
            } else {
                g.fill(&create_path(&[0., 0.5, 5., 5., 0., 9.5]));
            }
        });
    }
    styleable_icon!(Self, |s| [&s.0 as &dyn StyleFields], {
        let _ = s;
        FlatMenuArrowIcon(FlatMenuArrowIconStyle::new())
    });
}

//---- help button ----

/// Icon of help buttons (port of `FlatHelpButtonIcon`).
#[derive(Debug)]
pub struct FlatHelpButtonIcon(pub FlatHelpButtonIconStyle);

impl FlatHelpButtonIcon {
    fn size(&self) -> i32 {
        22 + self.0.focus_width.get() * 2
    }
}

impl Icon for FlatHelpButtonIcon {
    fn icon_width(&self) -> i32 {
        scaled_size(self.size(), self.0.scale.get())
    }
    fn icon_height(&self) -> i32 {
        self.icon_width()
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let s = &self.0;
        paint_flat(g, x, y, s.scale.get(), (0.0, 0.0), None, |_| {}, |g| {
            let enabled = c.map(|c| c.is_enabled()).unwrap_or(true);
            let paint_focus = c.map(|c| fuu::is_permanent_focus_owner(c) && is_focus_painted(c)).unwrap_or(false);
            let fw = s.focus_width.get() as f32;
            let mut xy = 0.5;
            let mut wh = self.size() as f32 - 1.0;
            // paint outer focus border
            if paint_focus {
                set_color(g, s.focus_color.color());
                g.fill(&Shape::ellipse(xy, xy, wh, wh));
            }
            xy += fw;
            wh -= fw * 2.0;
            let st = |a: Col, b: Col, f: Col, h: Col, p: Col| match c {
                Some(c) => button_state(c, a, b, f, h, p),
                None => a,
            };
            // paint border
            let bc = st(s.border_color.get(), s.disabled_border_color.get(), s.focused_border_color.get(), s.hover_border_color.get(), None);
            set_color(g, bc.map(|c| c.color));
            g.fill(&Shape::ellipse(xy, xy, wh, wh));
            let bw = s.border_width.get() as f32;
            xy += bw;
            wh -= bw * 2.0;
            // paint inner focus border
            let ifw = s.inner_focus_width.get();
            if ifw > 0.0 && paint_focus {
                set_color(g, s.focus_color.color());
                g.fill(&Shape::ellipse(xy, xy, wh, wh));
                xy += ifw;
                wh -= ifw * 2.0;
            }
            // paint background
            let bg = st(s.background.get(), s.disabled_background.get(), s.focused_background.get(), s.hover_background.get(), s.pressed_background.get());
            set_color(g, fuu::derive_color(bg.as_ref(), s.background.color()));
            g.fill(&Shape::ellipse(xy, xy, wh, wh));
            // paint question mark
            let mut q = Path2D::new();
            q.move_to(8.0, 8.5);
            q.curve_to(8.25, 7.0, 9.665_85, 6.0, 11.0, 6.0);
            q.curve_to(12.5, 6.0, 14.0, 7.0, 14.0, 8.5);
            q.curve_to(14.0, 10.5, 11.0, 11.0, 11.0, 13.0);
            g.set_stroke_pure(true);
            stroke(g, 2.0, Cap::Round, Join::Round);
            g.translate(fw, fw);
            set_color(g, if enabled { s.question_mark_color.color() } else { s.disabled_question_mark_color.color() });
            g.draw(&Shape::Path(q));
            g.fill(&Shape::ellipse(9.8, 14.8, 2.4, 2.4));
        });
    }
    styleable_icon!(Self, |s| [&s.0 as &dyn StyleFields], {
        let _ = s;
        FlatHelpButtonIcon(FlatHelpButtonIconStyle::new())
    });
}

//---- text field icons ----

/// Search icon (port of `FlatSearchIcon` and `FlatSearchWithHistoryIcon`).
#[derive(Debug)]
pub struct FlatSearchIcon {
    s: FlatSearchIconStyle,
    ignore_button_state: bool,
    history: bool,
}

impl FlatSearchIcon {
    pub fn new(ignore_button_state: bool) -> Self {
        FlatSearchIcon { s: FlatSearchIconStyle::new(), ignore_button_state, history: false }
    }
    pub fn with_history(ignore_button_state: bool) -> Self {
        FlatSearchIcon { s: FlatSearchIconStyle::new(), ignore_button_state, history: true }
    }
}

impl Icon for FlatSearchIcon {
    fn icon_width(&self) -> i32 {
        scaled_size(16, self.s.scale.get())
    }
    fn icon_height(&self) -> i32 {
        scaled_size(16, self.s.scale.get())
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let s = &self.s;
        paint_flat(g, x, y, s.scale.get(), (0.0, 0.0), None, |_| {}, |g| {
            let n = s.search_icon_color.color();
            let col = match c {
                Some(c) if !self.ignore_button_state => button_state(c, n, n, None, s.search_icon_hover_color.color(), s.search_icon_pressed_color.color()),
                _ => n,
            };
            set_color(g, col);
            if self.history {
                g.translate(-2.0, 0.0);
            }
            // paint magnifier
            let mut p = Path2D::new();
            p.append(&Shape::ellipse(2.0, 2.0, 10.0, 10.0));
            p.append_reversed(&Shape::ellipse(3.0, 3.0, 8.0, 8.0));
            p.append(&create_path(&[10.813, 9.75, 14., 12.938, 12.938, 14., 9.75, 10.813]));
            g.fill(&Shape::Path(p));
            if self.history {
                g.translate(2.0, 0.0);
                g.fill(&create_path(&[11., 7., 16., 7., 13.5, 10.]));
            }
        });
    }
    styleable_icon!(Self, |s| [&s.s as &dyn StyleFields], FlatSearchIcon { s: FlatSearchIconStyle::new(), ignore_button_state: s.ignore_button_state, history: s.history });
}

/// Clear icon (port of `FlatClearIcon`).
#[derive(Debug)]
pub struct FlatClearIcon {
    s: FlatClearIconStyle,
    ignore_button_state: bool,
}

impl FlatClearIcon {
    pub fn new(ignore_button_state: bool) -> Self {
        FlatClearIcon { s: FlatClearIconStyle::new(), ignore_button_state }
    }
}

impl Icon for FlatClearIcon {
    fn icon_width(&self) -> i32 {
        scaled_size(16, self.s.scale.get())
    }
    fn icon_height(&self) -> i32 {
        scaled_size(16, self.s.scale.get())
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let s = &self.s;
        paint_flat(g, x, y, s.scale.get(), (0.0, 0.0), None, |_| {}, |g| {
            if let Some(c) = c.filter(|c| !self.ignore_button_state && (c.is_pressed() || c.is_rollover())) {
                // paint filled circle with cross
                set_color(g, if c.is_pressed() { s.clear_icon_pressed_color.color() } else { s.clear_icon_hover_color.color() });
                g.fill(&even_odd(&[
                    Shape::ellipse(1.75, 1.75, 12.5, 12.5),
                    create_path(&[4.5, 5.5, 5.5, 4.5, 8., 7., 10.5, 4.5, 11.5, 5.5, 9., 8., 11.5, 10.5, 10.5, 11.5, 8., 9., 5.5, 11.5, 4.5, 10.5, 7., 8.]),
                ]));
                return;
            }
            // paint cross
            set_color(g, s.clear_icon_color.color());
            g.draw(&cross(8.0, 8.0, 3.0));
        });
    }
    styleable_icon!(Self, |s| [&s.s as &dyn StyleFields], FlatClearIcon::new(s.ignore_button_state));
}

/// Caps lock icon for password fields (port of `FlatCapsLockIcon`).
#[derive(Debug)]
pub struct FlatCapsLockIcon(FlatCapsLockIconStyle);

impl FlatCapsLockIcon {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let s = FlatCapsLockIconStyle::new();
        s.color.set(ui_manager::get_ui_color("PasswordField.capsLockIconColor"));
        FlatCapsLockIcon(s)
    }
}

impl Icon for FlatCapsLockIcon {
    fn icon_width(&self) -> i32 {
        scaled_size(16, self.0.scale.get())
    }
    fn icon_height(&self) -> i32 {
        scaled_size(16, self.0.scale.get())
    }
    fn paint_icon(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        paint_flat(g, x, y, self.0.scale.get(), (0.0, 0.0), self.0.color.color(), |_| {}, |g| {
            let st = Stroke::with(1.0, Cap::Square, Join::Round);
            g.fill_subtracted(
                &Shape::round_rect(0.0, 0.0, 16.0, 16.0, 6.0, 6.0),
                &[
                    st.stroked_shape(&Shape::rect(5.5, 11.5, 5.0, 2.0)),
                    st.stroked_shape(&create_path(&[2.5, 7.5, 8., 2., 13.5, 7.5, 10.5, 7.5, 10.5, 9.5, 5.5, 9.5, 5.5, 7.5, 2.5, 7.5])),
                ],
            );
        });
    }
    styleable_icon!(Self, |s| [&s.0 as &dyn StyleFields], {
        let _ = s;
        FlatCapsLockIcon::new()
    });
}

fn reveal_icon() -> FlatIcon {
    FlatIcon::new("FlatRevealIcon", 16, 16, color("PasswordField.revealIconColor"), |_, g| {
        g.fill(&even_odd(&[Shape::ellipse(5.15, 6.15, 5.7, 5.7), Shape::ellipse(6.0, 7.0, 4.0, 4.0)]));
        g.fill_subtracted(&even_odd(&[Shape::ellipse(2.15, 4.15, 11.7, 11.7), Shape::ellipse(3.0, 5.0, 10.0, 10.0)]), &[Shape::rect(0.0, 9.5, 16.0, 16.0)]);
    })
}

//---- table header sort icons ----

fn sort_icon(ascending: bool) -> FlatIcon {
    let arrow_type = ui_manager::get_string("Component.arrowType");
    let sort_color = color("Table.sortIconColor");
    FlatIcon::new(if ascending { "FlatAscendingSortIcon" } else { "FlatDescendingSortIcon" }, 10, 5, None, move |c, g| {
        let style = |key: &str| c.and_then(|c| ancestor_style(c, Kind::TableHeader, key));
        let chevron = match style("arrowType").and_then(|v| v.as_str().map(|s| s.to_string())) {
            Some(t) => fuu::is_chevron(Some(&t)),
            None => fuu::is_chevron(arrow_type.as_deref()),
        };
        set_color(g, style("sortIconColor").and_then(|v| v.as_color()).or(sort_color));
        match (chevron, ascending) {
            (true, true) => g.draw(&create_path_ex(false, &[1., 4., 5., 0., 9., 4.])),
            (true, false) => g.draw(&create_path_ex(false, &[1., 0., 5., 4., 9., 0.])),
            (false, true) => g.fill(&create_path(&[0.5, 5., 5., 0., 9.5, 5.])),
            (false, false) => g.fill(&create_path(&[0.5, 0., 5., 5., 9.5, 0.])),
        }
    })
}

//---- option pane icons ----

fn option_pane_icon(name: &'static str, color_key: &str, default_key: &str, outside: Shape, inside: Shape) -> FlatIcon {
    let foreground = color("OptionPane.icon.foreground");
    FlatIcon::new(name, 32, 32, color(color_key).or_else(|| color(default_key)), move |_, g| {
        if let Some(fg) = foreground {
            g.fill(&outside);
            g.set_color(fg);
            g.fill(&inside);
        } else {
            g.fill(&even_odd(&[outside.clone(), inside.clone()]));
        }
    })
}

fn option_pane_error() -> FlatIcon {
    option_pane_icon(
        "FlatOptionPaneErrorIcon",
        "OptionPane.icon.errorColor",
        "Actions.Red",
        Shape::ellipse(2.0, 2.0, 28.0, 28.0),
        even_odd(&[Shape::round_rect(14.0, 7.0, 4.0, 12.0, 4.0, 4.0), Shape::ellipse(14.0, 21.0, 4.0, 4.0)]),
    )
}
fn option_pane_information() -> FlatIcon {
    option_pane_icon(
        "FlatOptionPaneInformationIcon",
        "OptionPane.icon.informationColor",
        "Actions.Blue",
        Shape::ellipse(2.0, 2.0, 28.0, 28.0),
        even_odd(&[Shape::round_rect(14.0, 13.0, 4.0, 12.0, 4.0, 4.0), Shape::ellipse(14.0, 7.0, 4.0, 4.0)]),
    )
}
fn option_pane_question() -> FlatIcon {
    let mut q = Path2D::new();
    q.move_to(11.5, 11.75);
    q.curve_to(11.75, 9.5, 13.75, 8.0, 16.0, 8.0);
    q.curve_to(18.25, 8.0, 20.5, 9.5, 20.5, 11.75);
    q.curve_to(20.5, 14.75, 16.0, 15.5, 16.0, 19.0);
    let st = Stroke::with(3.0, Cap::Round, Join::Miter);
    let mut inside = Path2D::new();
    inside.append(&Shape::ellipse(14.3, 22.3, 3.4, 3.4));
    inside.append(&st.stroked_shape(&Shape::Path(q)));
    option_pane_icon("FlatOptionPaneQuestionIcon", "OptionPane.icon.questionColor", "Actions.Blue", Shape::ellipse(2.0, 2.0, 28.0, 28.0), Shape::Path(inside))
}
fn option_pane_warning() -> FlatIcon {
    option_pane_icon(
        "FlatOptionPaneWarningIcon",
        "OptionPane.icon.warningColor",
        "Actions.Yellow",
        fuu::create_round_triangle_path(16.0, 0.0, 32.0, 28.0, 0.0, 28.0, 4.0),
        even_odd(&[Shape::round_rect(14.0, 8.0, 4.0, 11.0, 4.0, 4.0), Shape::ellipse(14.0, 21.0, 4.0, 4.0)]),
    )
}

//---- file chooser and file view icons ----

fn folder_path() -> Shape {
    let (a, a2) = (1.5, 0.5);
    create_path(&[
        14.5, 13.5 - a, QUAD_TO, 14.5, 13.5, 14.5 - a, 13.5,
        1.5 + a, 13.5, QUAD_TO, 1.5, 13.5, 1.5, 13.5 - a,
        1.5, 2.5 + a, QUAD_TO, 1.5, 2.5, 1.5 + a, 2.5,
        6.5 - a2, 2.5, QUAD_TO, 6.5, 2.5, 6.5 + a2, 2.5 + a2,
        8.5, 4.5,
        14.5 - a, 4.5, QUAD_TO, 14.5, 4.5, 14.5, 4.5 + a,
    ])
}

fn icon16(name: &'static str, color_key: &str, f: impl Fn(&mut Graphics2D) + 'static) -> FlatIcon {
    FlatIcon::new(name, 16, 16, color(color_key), move |_, g| {
        round_stroke(g);
        f(g)
    })
}

fn details_view() -> FlatIcon {
    icon16("FlatFileChooserDetailsViewIcon", "Actions.Grey", |g| {
        for y in [3.0, 6.0, 9.0, 12.0] {
            g.fill_round_rect(2.0, y, 2.0, 1.0, 1.0, 1.0);
            g.fill_round_rect(6.0, y, 8.0, 1.0, 1.0, 1.0);
        }
    })
}
fn home_folder() -> FlatIcon {
    icon16("FlatFileChooserHomeFolderIcon", "Actions.Grey", |g| {
        g.draw(&create_path_ex(false, &[6.5, 13., 6.5, 9.5, 9.5, 9.5, 9.5, 13.]));
        g.draw(&create_path_ex(
            false,
            &[3.5, 6.5, 3.5, 12.5, QUAD_TO, 3.5, 13.5, 4.5, 13.5, 11.5, 13.5, QUAD_TO, 12.5, 13.5, 12.5, 12.5, 12.5, 6.5],
        ));
        g.draw(&create_path_ex(false, &[1.5, 8.5, 8., 2., 14.5, 8.5]));
    })
}
fn list_view() -> FlatIcon {
    icon16("FlatFileChooserListViewIcon", "Actions.Grey", |g| {
        for (x, y) in [(2.5, 2.5), (2.5, 9.5), (9.5, 9.5), (9.5, 2.5)] {
            g.draw(&Shape::round_rect(x, y, 4.0, 4.0, 2.0, 2.0));
        }
    })
}
fn new_folder() -> FlatIcon {
    let green = color("Actions.Green");
    icon16("FlatFileChooserNewFolderIcon", "Actions.Grey", move |g| {
        g.draw(&folder_path());
        set_color(g, green);
        g.draw_line_f(5.5, 9.0, 10.5, 9.0);
        g.draw_line_f(8.0, 6.5, 8.0, 11.5);
    })
}
fn up_folder() -> FlatIcon {
    let blue = color("Actions.Blue");
    icon16("FlatFileChooserUpFolderIcon", "Actions.Grey", move |g| {
        g.draw(&folder_path());
        set_color(g, blue);
        g.draw_line_f(8.0, 6.5, 8.0, 11.5);
        g.draw(&create_path_ex(false, &[5.5, 9., 8., 6.5, 10.5, 9.]));
    })
}
fn computer() -> FlatIcon {
    icon16("FlatFileViewComputerIcon", "Objects.Grey", |g| {
        g.draw(&Shape::round_rect(2.5, 3.5, 11.0, 7.0, 2.0, 2.0));
        g.draw_line_f(8.0, 11.0, 8.0, 12.0);
        g.draw_line_f(4.5, 12.5, 11.5, 12.5);
    })
}
fn directory() -> FlatIcon {
    FlatIcon::new("FlatFileViewDirectoryIcon", 16, 16, color("Objects.Grey"), |_, g| {
        g.set_stroke_pure(true);
        g.draw(&folder_path());
    })
}
fn file() -> FlatIcon {
    icon16("FlatFileViewFileIcon", "Objects.Grey", |g| {
        let a = 1.5;
        g.draw(&create_path_ex(
            false,
            &[
                2.5, 1.5 + a, QUAD_TO, 2.5, 1.5, 2.5 + a, 1.5,
                8.8, 1.5, 13.5, 6.2,
                13.5, 14.5 - a, QUAD_TO, 13.5, 14.5, 13.5 - a, 14.5,
                2.5 + a, 14.5, QUAD_TO, 2.5, 14.5, 2.5, 14.5 - a,
                CLOSE_PATH,
                MOVE_TO, 8.5, 2.,
                8.5, 6.5 - a, QUAD_TO, 8.5, 6.5, 8.5 + a, 6.5,
                13., 6.5,
            ],
        ));
    })
}
fn floppy_drive() -> FlatIcon {
    icon16("FlatFileViewFloppyDriveIcon", "Objects.Grey", |g| {
        g.draw(&create_path(&[
            3.5, 2.5, 11.5, 2.5, 11.5, 2.5, 13.5, 4.5,
            13.5, 12.5, QUAD_TO, 13.5, 13.5, 12.5, 13.5,
            3.5, 13.5, QUAD_TO, 2.5, 13.5, 2.5, 12.5,
            2.5, 3.5, QUAD_TO, 2.5, 2.5, 3.5, 2.5,
        ]));
        g.draw(&create_path_ex(false, &[4.5, 13., 4.5, 9.5, 11.5, 9.5, 11.5, 13.]));
        g.draw(&create_path_ex(false, &[5.5, 3., 5.5, 5.5, 10.5, 5.5, 10.5, 3.]));
    })
}
fn hard_drive() -> FlatIcon {
    icon16("FlatFileViewHardDriveIcon", "Objects.Grey", |g| {
        g.draw(&Shape::round_rect(2.5, 5.5, 11.0, 5.0, 2.0, 2.0));
        g.fill(&Shape::ellipse(10.8, 7.8, 1.4, 1.4));
        g.fill(&Shape::ellipse(8.8, 7.8, 1.4, 1.4));
    })
}

//---- internal frame icons ----

fn internal_frame_icon(name: &'static str, close: bool, f: impl Fn(&mut Graphics2D, f32, f32) + 'static) -> FlatIcon {
    let size = ui_manager::get_dimension("InternalFrame.buttonSize").unwrap_or(Dimension::new(24, 24));
    let k = |s: &str, k: &str| ui_manager::get_ui_color(if close { k } else { s });
    let hover = k("InternalFrame.buttonHoverBackground", "InternalFrame.closeHoverBackground");
    let pressed = k("InternalFrame.buttonPressedBackground", "InternalFrame.closePressedBackground");
    let (hfg, pfg) = if close { (color("InternalFrame.closeHoverForeground"), color("InternalFrame.closePressedForeground")) } else { (None, None) };
    let (w, h) = (size.width as f32, size.height as f32);
    FlatIcon::new(name, size.width, size.height, None, move |c, g| {
        let Some(c) = c else { return };
        if let Some(bg) = button_state(c, None, None, None, hover.clone(), pressed.clone()) {
            set_color(g, fuu::derive_color(Some(&bg), c.background()));
            g.fill_rect_f(0.0, 0.0, w, h);
        }
        set_color(g, button_state(c, c.foreground(), None, None, hfg, pfg).or(c.foreground()));
        f(g, w, h);
    })
}
fn half(v: f32) -> f32 {
    (v as i32 / 2) as f32
}
fn internal_frame_close() -> FlatIcon {
    internal_frame_icon("FlatInternalFrameCloseIcon", true, |g, w, h| {
        g.set_stroke(Stroke::new(1.0));
        g.draw(&cross(w / 2.0, h / 2.0, 3.25));
    })
}
fn internal_frame_iconify() -> FlatIcon {
    internal_frame_icon("FlatInternalFrameIconifyIcon", false, |g, w, h| g.fill_rect_f(half(w) - 4.0, half(h), 8.0, 1.0))
}
fn internal_frame_maximize() -> FlatIcon {
    internal_frame_icon("FlatInternalFrameMaximizeIcon", false, |g, w, h| g.fill(&fuu::create_rectangle(half(w) - 4.0, half(h) - 4.0, 8.0, 8.0, 1.0)))
}
fn internal_frame_restore() -> FlatIcon {
    internal_frame_icon("FlatInternalFrameRestoreIcon", false, |g, w, h| {
        let (x, y) = (half(w) - 4.0, half(h) - 4.0);
        g.fill_subtracted(&fuu::create_rectangle(x + 1.0, y - 1.0, 8.0, 8.0, 1.0), &[Shape::rect(x - 1.0, y + 1.0, 8.0, 8.0)]);
        g.fill(&fuu::create_rectangle(x - 1.0, y + 1.0, 8.0, 8.0, 1.0));
    })
}

//---- tabbed pane close icon ----

/// Close icon of tabs (port of `FlatTabbedPaneCloseIcon`).
#[derive(Debug)]
pub struct FlatTabbedPaneCloseIcon(FlatTabbedPaneCloseIconStyle);

impl Default for FlatTabbedPaneCloseIcon {
    fn default() -> Self {
        Self::new()
    }
}

impl FlatTabbedPaneCloseIcon {
    /// Creates an icon that uses the current UI defaults.
    pub fn new() -> FlatTabbedPaneCloseIcon {
        FlatTabbedPaneCloseIcon(FlatTabbedPaneCloseIconStyle::new())
    }
}

impl Icon for FlatTabbedPaneCloseIcon {
    fn icon_width(&self) -> i32 {
        scaled_size(16, self.0.scale.get())
    }
    fn icon_height(&self) -> i32 {
        scaled_size(16, self.0.scale.get())
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let s = &self.0;
        paint_flat(g, x, y, s.scale.get(), (0.0, 0.0), None, |_| {}, |g| {
            let Some(c) = c else { return };
            // paint background
            let bg = button_state(c, s.close_background.get(), None, None, s.close_hover_background.get(), s.close_pressed_background.get());
            if let Some(bg) = &bg {
                set_color(g, fuu::derive_color(Some(bg), c.background()));
                let sz = s.close_size.get().unwrap_or(Dimension::new(16, 16));
                let a = s.close_arc.get() as f32;
                g.fill_round_rect(((16 - sz.width) / 2) as f32, ((16 - sz.height) / 2) as f32, sz.width as f32, sz.height as f32, a, a);
            }
            // paint cross
            let fg = button_state(c, s.close_foreground.get(), None, None, s.close_hover_foreground.get(), s.close_pressed_foreground.get());
            set_color(g, fuu::derive_color(fg.as_ref(), c.foreground()));
            let r = if bg.is_some() { s.close_cross_filled_size.get() } else { s.close_cross_plain_size.get() } / 2.0;
            g.set_stroke(Stroke::new(s.close_cross_line_width.get()));
            g.draw(&cross(8.0, 8.0, r));
        });
    }
    styleable_icon!(Self, |s| [&s.0 as &dyn StyleFields], {
        let _ = s;
        FlatTabbedPaneCloseIcon::new()
    });
}

//---- tree icons ----

fn tree_color(c: Option<Component>, g: &mut Graphics2D, key: &str) {
    if let Some(c) = c {
        let v = tree_wide_selection_color().or_else(|| ancestor_style(c, Kind::Tree, key).and_then(|v| v.as_color()));
        set_color(g, v);
    }
}

thread_local! {
    static WIDE_SELECTION_COLOR: Cell<Option<Color>> = const { Cell::new(None) };
}
fn tree_wide_selection_color() -> Option<Color> {
    WIDE_SELECTION_COLOR.with(|c| c.get())
}
/// Runs a function while tree icons are painted with the given color
/// (`FlatTreeUI.iconWideSelectionColor`).
pub fn with_tree_icon_color<R>(color: Option<Color>, f: impl FnOnce() -> R) -> R {
    let old = WIDE_SELECTION_COLOR.with(|c| c.replace(color));
    let r = f();
    WIDE_SELECTION_COLOR.with(|c| c.set(old));
    r
}

fn tree_expand_icon(expanded: bool) -> FlatIcon {
    let arrow_type = ui_manager::get_string("Component.arrowType");
    let (name, ckey, skey) = if expanded {
        ("FlatTreeExpandedIcon", "Tree.icon.expandedColor", "icon.expandedColor")
    } else {
        ("FlatTreeCollapsedIcon", "Tree.icon.collapsedColor", "icon.collapsedColor")
    };
    FlatIcon::new(name, 11, 11, color(ckey), move |c, g| {
        tree_color(c, g, skey);
        if expanded {
            g.rotate_around(FRAC_PI_2, 5.5, 5.5);
        } else if c.map(|c| !c.is_left_to_right()).unwrap_or(false) {
            g.rotate_around(PI, 5.5, 5.5);
        }
        let at = c.and_then(|c| ancestor_style(c, Kind::Tree, "icon.arrowType")).and_then(|v| v.as_str().map(|s| s.to_string()));
        if fuu::is_chevron(at.as_deref().or(arrow_type.as_deref())) {
            stroke(g, 1.0, Cap::Round, Join::Miter);
            g.draw(&create_path_ex(false, &[3.5, 1.5, 7.5, 5.5, 3.5, 9.5]));
        } else {
            g.fill(&create_path(&[2., 1., 2., 10., 10., 5.5]));
        }
    })
}
fn tree_closed() -> FlatIcon {
    FlatIcon::new("FlatTreeClosedIcon", 16, 16, color("Tree.icon.closedColor"), |c, g| {
        tree_color(c, g, "icon.closedColor");
        g.set_stroke_pure(true);
        g.draw(&folder_path());
    })
}
fn tree_leaf() -> FlatIcon {
    FlatIcon::new("FlatTreeLeafIcon", 16, 16, color("Tree.icon.leafColor"), |c, g| {
        tree_color(c, g, "icon.leafColor");
        round_stroke(g);
        g.draw(&Shape::round_rect(2.5, 1.5, 11.0, 13.0, 3.0, 3.0));
        g.set_color(crate::util::color_functions::fade(g.color(), 0.6));
        g.draw_line_f(5.5, 5.5, 10.5, 5.5);
        g.draw_line_f(5.5, 8.0, 10.5, 8.0);
        g.draw_line_f(5.5, 10.5, 10.5, 10.5);
    })
}
fn tree_open() -> FlatIcon {
    FlatIcon::new("FlatTreeOpenIcon", 16, 16, color("Tree.icon.openColor"), |c, g| {
        tree_color(c, g, "icon.openColor");
        g.set_stroke_pure(true);
        stroke(g, 1.0, Cap::Butt, Join::Miter);
        let (a, a2) = (1.5, 0.5);
        g.draw(&create_path_ex(
            false,
            &[
                2., 13.5,
                ROUNDED, 4.5, 7.5, a,
                ROUNDED, 15.5, 7.5, a2,
                ROUNDED, 13., 13.5, a,
                1.5 + a, 13.5, QUAD_TO, 1.5, 13.5, 1.5, 13.5 - a,
                1.5, 2.5 + a, QUAD_TO, 1.5, 2.5, 1.5 + a, 2.5,
                6.5 - a2, 2.5, QUAD_TO, 6.5, 2.5, 6.5 + a2, 2.5 + a2,
                8.5, 4.5,
                13.5 - a, 4.5, QUAD_TO, 13.5, 4.5, 13.5, 4.5 + a,
                13.5, 6.5,
            ],
        ));
    })
}

//---- window icons ----

/// Symbol of window title bar buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowIconKind {
    Close,
    Iconify,
    Maximize,
    Restore,
}

/// Icon of window title bar buttons (port of `FlatWindowAbstractIcon` and its subclasses).
#[derive(Debug)]
pub struct FlatWindowIcon {
    kind: WindowIconKind,
    size: Dimension,
    insets: Insets,
    arc: i32,
    symbol_height: i32,
    background: Col,
    foreground: Option<Color>,
    inactive_background: Col,
    inactive_foreground: Option<Color>,
    hover_background: Col,
    hover_foreground: Option<Color>,
    pressed_background: Col,
    pressed_foreground: Option<Color>,
}

impl FlatWindowIcon {
    /// `window_style` may be `small`.
    pub fn new(kind: WindowIconKind, window_style: Option<&str>) -> FlatWindowIcon {
        let col = |name: &str| -> Col {
            let sub = |key: String| -> Col {
                window_style.and_then(|s| ui_manager::get_ui_color(&key.replacen("TitlePane.", &format!("TitlePane.{}.", s), 1))).or_else(|| ui_manager::get_ui_color(&key))
            };
            let c = if kind == WindowIconKind::Close { sub(format!("TitlePane.close{}", name)) } else { None };
            c.or_else(|| sub(format!("TitlePane.button{}", name)))
        };
        let fg = |name: &str| col(name).map(|c| c.color);
        FlatWindowIcon {
            kind,
            size: fuu::sub_ui_dimension("TitlePane.buttonSize", window_style).unwrap_or(Dimension::new(44, 30)),
            insets: fuu::sub_ui_insets("TitlePane.buttonInsets", window_style).unwrap_or_default(),
            arc: fuu::sub_ui_int("TitlePane.buttonArc", window_style, 0),
            symbol_height: fuu::sub_ui_int("TitlePane.buttonSymbolHeight", window_style, 10),
            background: col("Background"),
            foreground: fg("Foreground"),
            inactive_background: col("InactiveBackground"),
            inactive_foreground: fg("InactiveForeground"),
            hover_background: col("HoverBackground"),
            hover_foreground: fg("HoverForeground"),
            pressed_background: col("PressedBackground"),
            pressed_foreground: fg("PressedForeground"),
        }
    }

    fn paint_background(&self, c: Component, g: &mut Graphics2D) {
        let bg = if fuu::is_in_active_window(c) { &self.background } else { &self.inactive_background };
        let Some(bg) = button_state(c, bg.clone(), None, None, self.hover_background.clone(), self.pressed_background.clone()) else { return };
        let i = ui_scale::scale_insets(self.insets);
        let base = match c.ancestor_of_kind(crate::ui::flat::title_pane::KIND) {
            Some(t) => crate::ui::flat::title_pane::background(t),
            None => c.background(),
        };
        set_color(g, fuu::derive_color(Some(&bg), base));
        fuu::paint_component_background(g, i.left, i.top, c.width() - i.width(), c.height() - i.height(), 0.0, scale_f(self.arc as f32));
    }

    fn paint_1x(&self, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32, sf: f64) {
        let win11 = system_info::is_windows_11_or_later();
        let win10 = system_info::is_windows_10_or_later() && !win11;
        let iwh = (self.symbol_height as f64 * sf) as i32;
        let ix = x + (width - iwh) / 2;
        let iy = y + (height - iwh) / 2;
        let thickness = (if win10 { (sf as i32) as f32 } else { sf as f32 }).max(1.0);
        let arc = ((1.5 * sf) as i32).max(2) as f32;
        let (ixf, iyf) = (ix as f32, iy as f32);
        match self.kind {
            WindowIconKind::Close => {
                let (x2, y2) = ((ix + iwh - 1) as f32, (iy + iwh - 1) as f32);
                let mut p = Path2D::even_odd();
                p.move_to(ixf, iyf);
                p.line_to(x2, y2);
                p.move_to(ixf, y2);
                p.line_to(x2, iyf);
                g.set_stroke(Stroke::new(thickness));
                g.draw(&Shape::Path(p));
            }
            WindowIconKind::Iconify => {
                let ih = (sf as i32).max(1);
                g.fill_rect(ix, y + (height - ih) / 2, iwh, ih);
            }
            WindowIconKind::Maximize => {
                let w = iwh as f32;
                g.fill(&if win11 { fuu::create_round_rectangle(ixf, iyf, w, w, thickness, arc, arc, arc, arc) } else { fuu::create_rectangle(ixf, iyf, w, w, thickness) });
            }
            WindowIconKind::Restore => {
                let arc_outer = (arc as f64 + 1.5 * sf) as i32 as f32;
                let rwh = ((self.symbol_height - 2) as f64 * sf) as i32;
                let ro2 = (iwh - rwh) as f32;
                let r = rwh as f32;
                let s = sf as f32;
                if win11 {
                    g.fill_subtracted(
                        &fuu::create_round_rectangle(ixf + ro2, iyf, r, r, thickness, arc, arc_outer, arc, arc),
                        &[Shape::rect(ixf, iyf + s, r, r), Shape::rect(ixf + s, iyf + ro2, r, r)],
                    );
                    g.fill(&fuu::create_round_rectangle(ixf, iyf + ro2, r, r, thickness, arc, arc, arc, arc));
                } else {
                    g.fill_subtracted(&fuu::create_rectangle(ixf + ro2, iyf, r, r, thickness), &[Shape::rect(ixf, iyf + ro2, r, r)]);
                    g.fill(&fuu::create_rectangle(ixf, iyf + ro2, r, r, thickness));
                }
            }
        }
    }
}

impl Icon for FlatWindowIcon {
    fn icon_width(&self) -> i32 {
        scale(self.size.width)
    }
    fn icon_height(&self) -> i32 {
        scale(self.size.height)
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let bg = |g: &mut Graphics2D| {
            if let Some(c) = c {
                self.paint_background(c, g);
            }
        };
        paint_flat(g, x, y, 1.0, (0.0, 0.0), None, bg, |g| {
            if let Some(c) = c {
                let fg = if fuu::is_in_active_window(c) { self.foreground } else { self.inactive_foreground };
                set_color(g, button_state(c, fg.or(c.foreground()), None, None, self.hover_foreground, self.pressed_foreground));
            }
            hidpi::paint_at_scale_1x(g, 0, 0, self.size.width, self.size.height, &mut |g, x, y, w, h, sf| self.paint_1x(g, x, y, w, h, sf));
        });
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

//---- disabled icons ----

/// Grayed icon used for disabled components (`FlatLaf.getDisabledIcon()`).
struct DisabledIcon {
    icon: Rc<dyn Icon>,
    cache: RefCell<Option<(u32, crate::graphics::Image)>>,
}
impl fmt::Debug for DisabledIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Disabled({:?})", self.icon)
    }
}
impl Icon for DisabledIcon {
    fn icon_width(&self) -> i32 {
        self.icon.icon_width()
    }
    fn icon_height(&self) -> i32 {
        self.icon.icon_height()
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let (w, h) = (self.icon_width(), self.icon_height());
        if w <= 0 || h <= 0 {
            return;
        }
        let sf = g.scale_factor().max(0.01);
        let key = sf.to_bits();
        if self.cache.borrow().as_ref().map(|c| c.0 != key).unwrap_or(true) {
            let (pw, ph) = ((w as f32 * sf).ceil() as u32, (h as f32 * sf).ceil() as u32);
            let filter = match ui_manager::get("Component.grayFilter") {
                Value::GrayFilter(f) => f,
                _ => crate::util::gray_filter::GrayFilter::create_disabled_icon_filter(crate::laf::is_laf_dark()),
            };
            let Some(img) = crate::graphics::Image::paint(pw, ph, |g| {
                g.scale(sf, sf);
                self.icon.paint_icon(c, g, 0, 0);
            }) else {
                return;
            };
            *self.cache.borrow_mut() = Some((key, img.gray_filtered(&filter)));
        }
        if let Some((_, img)) = &*self.cache.borrow() {
            g.draw_image_scaled(img, x as f32, y as f32, img.width() as f32 / sf, img.height() as f32 / sf);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The icon for the disabled state (`LookAndFeel.getDisabledIcon()`): supported for icons that
/// provide a disabled icon and for images, which are grayed. Other icons have none.
pub fn disabled_icon(_c: Component, icon: Rc<dyn Icon>) -> Option<Rc<dyn Icon>> {
    if let Some(d) = icon.disabled_icon() {
        return Some(d);
    }
    icon.as_any().is::<crate::icons::ImageIcon>().then(|| Rc::new(DisabledIcon { icon, cache: RefCell::new(None) }) as Rc<dyn Icon>)
}

//---- registry ----

/// Registers all icon classes that may be referenced in properties files.
pub(crate) fn register_classes() {
    fn reg(class: &str, f: crate::registry::Factory) {
        crate::registry::register(&format!("com.formdev.flatlaf.icons.{}", class), f);
    }
    fn i(i: impl Icon) -> Option<Value> {
        Some(Value::Icon(Rc::new(i)))
    }
    macro_rules! simple {
        ($($name:literal => $e:expr),* $(,)?) => { $(reg($name, |_| i($e));)* };
    }
    simple! {
        "FlatCheckBoxIcon" => FlatCheckBoxIcon::new(),
        "FlatRadioButtonIcon" => FlatCheckBoxIcon::radio(),
        "FlatCheckBoxMenuItemIcon" => FlatCheckBoxMenuItemIcon::new(false),
        "FlatRadioButtonMenuItemIcon" => FlatCheckBoxMenuItemIcon::new(true),
        "FlatMenuArrowIcon" => FlatMenuArrowIcon(FlatMenuArrowIconStyle::new()),
        "FlatMenuItemArrowIcon" => FlatIcon::new("FlatMenuItemArrowIcon", 6, 10, None, |_, _| {}),
        "FlatHelpButtonIcon" => FlatHelpButtonIcon(FlatHelpButtonIconStyle::new()),
        "FlatCapsLockIcon" => FlatCapsLockIcon::new(),
        "FlatRevealIcon" => reveal_icon(),
        "FlatAscendingSortIcon" => sort_icon(true),
        "FlatDescendingSortIcon" => sort_icon(false),
        "FlatOptionPaneErrorIcon" => option_pane_error(),
        "FlatOptionPaneInformationIcon" => option_pane_information(),
        "FlatOptionPaneQuestionIcon" => option_pane_question(),
        "FlatOptionPaneWarningIcon" => option_pane_warning(),
        "FlatFileChooserDetailsViewIcon" => details_view(),
        "FlatFileChooserHomeFolderIcon" => home_folder(),
        "FlatFileChooserListViewIcon" => list_view(),
        "FlatFileChooserNewFolderIcon" => new_folder(),
        "FlatFileChooserUpFolderIcon" => up_folder(),
        "FlatFileViewComputerIcon" => computer(),
        "FlatFileViewDirectoryIcon" => directory(),
        "FlatFileViewFileIcon" => file(),
        "FlatFileViewFloppyDriveIcon" => floppy_drive(),
        "FlatFileViewHardDriveIcon" => hard_drive(),
        "FlatInternalFrameCloseIcon" => internal_frame_close(),
        "FlatInternalFrameIconifyIcon" => internal_frame_iconify(),
        "FlatInternalFrameMaximizeIcon" => internal_frame_maximize(),
        "FlatInternalFrameRestoreIcon" => internal_frame_restore(),
        "FlatTabbedPaneCloseIcon" => FlatTabbedPaneCloseIcon::new(),
        "FlatTreeClosedIcon" => tree_closed(),
        "FlatTreeCollapsedIcon" => tree_expand_icon(false),
        "FlatTreeExpandedIcon" => tree_expand_icon(true),
        "FlatTreeLeafIcon" => tree_leaf(),
        "FlatTreeOpenIcon" => tree_open(),
    }
    reg("FlatWindowCloseIcon", |p| i(FlatWindowIcon::new(WindowIconKind::Close, p.string(0))));
    reg("FlatWindowIconifyIcon", |p| i(FlatWindowIcon::new(WindowIconKind::Iconify, p.string(0))));
    reg("FlatWindowMaximizeIcon", |p| i(FlatWindowIcon::new(WindowIconKind::Maximize, p.string(0))));
    reg("FlatWindowRestoreIcon", |p| i(FlatWindowIcon::new(WindowIconKind::Restore, p.string(0))));
    reg("FlatSearchIcon", |p| i(FlatSearchIcon::new(p.boolean(0).unwrap_or(false))));
    reg("FlatSearchWithHistoryIcon", |p| i(FlatSearchIcon::with_history(p.boolean(0).unwrap_or(false))));
    reg("FlatClearIcon", |p| i(FlatClearIcon::new(p.boolean(0).unwrap_or(false))));
}
