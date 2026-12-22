//! Borders (port of `javax.swing.border.Border` and the basic FlatLaf borders).

use std::any::Any;
use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use crate::defaults::value::{InstanceParams, Value};
use crate::graphics::shape::{Path2D, Shape};
use crate::graphics::{Graphics2D, Paint};
use crate::ui::component::Component;
use crate::ui::styling::{self, StyleResult};
use crate::ui::flat_ui_utils;
use crate::util::color::Color;
use crate::util::geom::Insets;
use crate::util::hidpi;
use crate::util::ui_scale;

/// A border (port of `javax.swing.border.Border`).
pub trait Border: Any + fmt::Debug {
    /// Path of the type, for tools that show information about components.
    fn type_name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
    /// Scaled border insets for the component.
    fn border_insets(&self, c: Component) -> Insets;
    fn paint_border(&self, _c: Component, _g: &mut Graphics2D, _x: i32, _y: i32, _width: i32, _height: i32) {}
    fn is_border_opaque(&self) -> bool {
        false
    }
    /// Baseline of a title in the border; -1 if the border has no text.
    fn baseline(&self, _c: Component, _width: i32, _height: i32) -> i32 {
        -1
    }
    /// Whether this border was installed by the look and feel (`UIResource`).
    fn is_ui_resource(&self) -> bool {
        true
    }
    /// `FlatBorder.getFocusWidth(c)` (unscaled), `None` if not a `FlatBorder`.
    fn flat_focus_width(&self, _c: Component) -> Option<f32> {
        None
    }
    /// `FlatBorder.getLineWidth(c)` (unscaled), `None` if not a `FlatBorder`.
    fn flat_line_width(&self, _c: Component) -> Option<f32> {
        None
    }
    /// Unscaled arc (`FlatBorder.getArc(c)` or `FlatLineBorder.getArc()`).
    fn flat_arc(&self, _c: Component) -> Option<f32> {
        None
    }
    /// Creates a copy (used by styling to modify a border per component).
    fn clone_border(&self) -> Option<Rc<dyn Border>> {
        None
    }
    /// Whether this object supports styling (`StyleableObject`).
    fn is_styleable(&self) -> bool {
        false
    }
    /// Applies a style property; returns the old value.
    fn apply_style_property(&self, key: &str, _value: &Value) -> StyleResult {
        styling::unknown(key)
    }
    fn styleable_infos(&self) -> Vec<(String, &'static str)> {
        Vec::new()
    }
    fn styleable_value(&self, _key: &str) -> Option<Value> {
        None
    }
    fn as_any(&self) -> &dyn Any;
}

//---- EmptyBorder ----

/// Scales insets and swaps left/right for right-to-left components.
pub fn scale_insets(c: Option<Component>, i: Insets) -> Insets {
    let ltr = i.left == i.right || c.map(|c| c.is_left_to_right()).unwrap_or(true);
    Insets::new(
        ui_scale::scale(i.top),
        ui_scale::scale(if ltr { i.left } else { i.right }),
        ui_scale::scale(i.bottom),
        ui_scale::scale(if ltr { i.right } else { i.left }),
    )
}

/// Empty border with scaled insets (port of `FlatEmptyBorder`).
#[derive(Debug)]
pub struct FlatEmptyBorder {
    insets: Cell<Insets>,
}

impl FlatEmptyBorder {
    pub fn new(insets: Insets) -> FlatEmptyBorder {
        FlatEmptyBorder { insets: Cell::new(insets) }
    }
    pub fn new_tlbr(top: i32, left: i32, bottom: i32, right: i32) -> FlatEmptyBorder {
        Self::new(Insets::new(top, left, bottom, right))
    }
    pub fn unscaled_border_insets(&self) -> Insets {
        self.insets.get()
    }
    pub fn set_unscaled_insets(&self, i: Insets) -> Insets {
        self.insets.replace(i)
    }
}

impl Border for FlatEmptyBorder {
    fn border_insets(&self, c: Component) -> Insets {
        scale_insets(Some(c), self.insets.get())
    }
    fn clone_border(&self) -> Option<Rc<dyn Border>> {
        Some(Rc::new(FlatEmptyBorder::new(self.insets.get())))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Empty border that scales its insets, but does not swap them for right-to-left
/// components (port of `ScaledEmptyBorder`).
#[derive(Debug, Clone, Copy)]
pub struct ScaledEmptyBorder(pub Insets);

impl Border for ScaledEmptyBorder {
    fn border_insets(&self, _c: Component) -> Insets {
        scale_insets(None, self.0)
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Unscaled empty border (`javax.swing.border.EmptyBorder`).
#[derive(Debug)]
pub struct EmptyBorder {
    pub insets: Insets,
    pub ui_resource: bool,
}

impl EmptyBorder {
    pub fn new(insets: Insets) -> EmptyBorder {
        EmptyBorder { insets, ui_resource: false }
    }
}

impl Border for EmptyBorder {
    fn border_insets(&self, _c: Component) -> Insets {
        self.insets
    }
    fn is_ui_resource(&self) -> bool {
        self.ui_resource
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

//---- FlatLineBorder ----

/// Line border with optional rounded corners (port of `FlatLineBorder`).
#[derive(Debug)]
pub struct FlatLineBorder {
    base: FlatEmptyBorder,
    line_color: Option<Color>,
    line_thickness: f32,
    arc: i32,
}

impl FlatLineBorder {
    pub fn new(insets: Insets, line_color: Option<Color>, line_thickness: f32, arc: i32) -> FlatLineBorder {
        FlatLineBorder { base: FlatEmptyBorder::new(insets), line_color, line_thickness, arc }
    }
    pub fn simple(insets: Insets, line_color: Color) -> FlatLineBorder {
        Self::new(insets, Some(line_color), 1.0, -1)
    }
    pub fn with_arc(insets: Insets, arc: i32) -> FlatLineBorder {
        Self::new(insets, None, 0.0, arc)
    }
    pub fn line_color(&self) -> Option<Color> {
        self.line_color
    }
    pub fn line_thickness(&self) -> f32 {
        self.line_thickness
    }
    pub fn arc(&self) -> i32 {
        self.arc
    }
    pub fn unscaled_border_insets(&self) -> Insets {
        self.base.unscaled_border_insets()
    }
}

impl Border for FlatLineBorder {
    fn border_insets(&self, c: Component) -> Insets {
        self.base.border_insets(c)
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        if !c.client_property(crate::ui::popup::KEY_POPUP_USES_NATIVE_BORDER).is_null() {
            return;
        }
        let Some(color) = self.line_color else { return };
        if self.line_thickness <= 0.0 {
            return;
        }
        let mut arc = self.arc;
        if arc < 0 {
            arc = c.ui().map(|ui| ui.border_arc()).unwrap_or(-1).max(0);
        }
        g.save();
        flat_ui_utils::set_rendering_hints(g);
        flat_ui_utils::paint_outlined_component(
            g,
            x,
            y,
            width,
            height,
            0.0,
            0.0,
            0.0,
            ui_scale::scale_f(self.line_thickness),
            ui_scale::scale(arc) as f32,
            None,
            Some(Paint::Color(color)),
            None,
        );
        g.restore();
    }
    fn flat_arc(&self, _c: Component) -> Option<f32> {
        Some(self.arc as f32)
    }
    fn clone_border(&self) -> Option<Rc<dyn Border>> {
        Some(Rc::new(FlatLineBorder::new(self.base.unscaled_border_insets(), self.line_color, self.line_thickness, self.arc)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

//---- FlatMatteBorder ----

/// Matte border (port of `FlatMatteBorder`).
#[derive(Debug)]
pub struct FlatMatteBorder {
    base: FlatEmptyBorder,
    matte_color: Color,
}

impl FlatMatteBorder {
    pub fn unscaled_border_insets(&self) -> Insets {
        self.base.unscaled_border_insets()
    }
    pub fn new(insets: Insets, matte_color: Color) -> FlatMatteBorder {
        FlatMatteBorder { base: FlatEmptyBorder::new(insets), matte_color }
    }
    pub fn matte_color(&self) -> Color {
        self.matte_color
    }
}

impl Border for FlatMatteBorder {
    fn border_insets(&self, c: Component) -> Insets {
        self.base.border_insets(c)
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        let insets = self.border_insets(c);
        if insets.top <= 0 && insets.left <= 0 && insets.bottom <= 0 && insets.right <= 0 {
            return;
        }
        let old = flat_ui_utils::set_rendering_hints(g);
        let old_color = g.color();
        g.set_color(self.matte_color);
        hidpi::paint_at_scale_1x(g, x, y, width, height, &mut |g2, x2, y2, w2, h2, sf| {
            let sf = sf as f32;
            let mut p = Path2D::even_odd();
            p.append_rect(x2 as f32, y2 as f32, w2 as f32, h2 as f32);
            p.append_rect(
                x2 as f32 + insets.left as f32 * sf,
                y2 as f32 + insets.top as f32 * sf,
                w2 as f32 - (insets.left + insets.right) as f32 * sf,
                h2 as f32 - (insets.top + insets.bottom) as f32 * sf,
            );
            g2.fill(&Shape::Path(p));
        });
        g.set_color(old_color);
        flat_ui_utils::reset_rendering_hints(g, old);
    }
    fn clone_border(&self) -> Option<Rc<dyn Border>> {
        Some(Rc::new(FlatMatteBorder::new(self.base.unscaled_border_insets(), self.matte_color)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

//---- CompoundBorder ----

/// Compound border (`javax.swing.border.CompoundBorder`).
#[derive(Debug)]
pub struct CompoundBorder {
    outside: Option<Rc<dyn Border>>,
    inside: Option<Rc<dyn Border>>,
    pub ui_resource: bool,
}

impl CompoundBorder {
    pub fn new(outside: Option<Rc<dyn Border>>, inside: Option<Rc<dyn Border>>) -> CompoundBorder {
        CompoundBorder { outside, inside, ui_resource: true }
    }
    pub fn outside_border(&self) -> Option<Rc<dyn Border>> {
        self.outside.clone()
    }
    pub fn inside_border(&self) -> Option<Rc<dyn Border>> {
        self.inside.clone()
    }
}

impl Border for CompoundBorder {
    fn border_insets(&self, c: Component) -> Insets {
        let mut i = Insets::default();
        if let Some(o) = &self.outside {
            i = i.add(o.border_insets(c));
        }
        if let Some(n) = &self.inside {
            i = i.add(n.border_insets(c));
        }
        i
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, mut x: i32, mut y: i32, mut width: i32, mut height: i32) {
        if let Some(o) = &self.outside {
            o.paint_border(c, g, x, y, width, height);
            let i = o.border_insets(c);
            x += i.left;
            y += i.top;
            width -= i.left + i.right;
            height -= i.top + i.bottom;
        }
        if let Some(n) = &self.inside {
            n.paint_border(c, g, x, y, width, height);
        }
    }
    fn is_border_opaque(&self) -> bool {
        self.outside.as_ref().map(|b| b.is_border_opaque()).unwrap_or(true) && self.inside.as_ref().map(|b| b.is_border_opaque()).unwrap_or(true)
    }
    fn is_ui_resource(&self) -> bool {
        self.ui_resource
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Wrapper that marks a border as not installed by the look and feel
/// (`FlatUIUtils.nonUIResource(Border)`).
#[derive(Debug)]
pub struct NonUIResourceBorder(pub Rc<dyn Border>);

impl Border for NonUIResourceBorder {
    fn border_insets(&self, c: Component) -> Insets {
        self.0.border_insets(c)
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32) {
        self.0.paint_border(c, g, x, y, w, h)
    }
    fn is_border_opaque(&self) -> bool {
        self.0.is_border_opaque()
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn flat_focus_width(&self, c: Component) -> Option<f32> {
        self.0.flat_focus_width(c)
    }
    fn flat_line_width(&self, c: Component) -> Option<f32> {
        self.0.flat_line_width(c)
    }
    fn flat_arc(&self, c: Component) -> Option<f32> {
        self.0.flat_arc(c)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

//---- registry ----

/// Simple line border (`javax.swing.border.LineBorder`).
#[derive(Debug)]
pub struct LineBorder {
    color: Color,
    thickness: i32,
}

impl LineBorder {
    pub fn new(color: Color, thickness: i32) -> LineBorder {
        LineBorder { color, thickness }
    }
}

impl Border for LineBorder {
    fn border_insets(&self, _c: Component) -> Insets {
        let t = self.thickness;
        Insets::new(t, t, t, t)
    }
    fn paint_border(&self, _c: Component, g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32) {
        let t = self.thickness;
        g.set_color(self.color);
        g.fill_rect(x, y, w, t);
        g.fill_rect(x, y + h - t, w, t);
        g.fill_rect(x, y + t, t, h - 2 * t);
        g.fill_rect(x + w - t, y + t, t, h - 2 * t);
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn insets_param(p: &InstanceParams) -> Option<Insets> {
    if p.len() >= 4 {
        Some(Insets::new(p.int(0)?, p.int(1)?, p.int(2)?, p.int(3)?))
    } else if p.is_empty() {
        Some(Insets::default())
    } else {
        None
    }
}

pub(crate) fn register_classes() {
    use crate::registry::register;
    register("com.formdev.flatlaf.ui.FlatEmptyBorder", |p| Some(Value::Border(Rc::new(FlatEmptyBorder::new(insets_param(p)?)))));
    register("com.formdev.flatlaf.ui.FlatLineBorder", |p| {
        let i = Insets::new(p.int(0)?, p.int(1)?, p.int(2)?, p.int(3)?);
        let b = match p.len() {
            5 => FlatLineBorder::with_arc(i, p.int(4)?),
            6 => FlatLineBorder::new(i, p.color(4), p.float(5)?, -1),
            7 => FlatLineBorder::new(i, p.color(4), p.float(5)?, p.int(6)?),
            _ => FlatLineBorder::new(i, p.color(4), 1.0, -1),
        };
        Some(Value::Border(Rc::new(b)))
    });
    register("com.formdev.flatlaf.ui.FlatMatteBorder", |p| {
        let i = Insets::new(p.int(0)?, p.int(1)?, p.int(2)?, p.int(3)?);
        Some(Value::Border(Rc::new(FlatMatteBorder::new(i, p.color(4)?))))
    });
    register("javax.swing.plaf.BorderUIResource$EmptyBorderUIResource", |p| {
        Some(Value::Border(Rc::new(EmptyBorder { insets: insets_param(p)?, ui_resource: true })))
    });
}
