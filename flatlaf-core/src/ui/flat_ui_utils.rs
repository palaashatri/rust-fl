//! Port of `FlatUIUtils`: utility methods for UI delegates.

use std::rc::Rc;

use crate::defaults::ui_manager as uim;
use crate::defaults::value::Value;
use crate::graphics::shape::{Path2D, Shape};
use crate::graphics::{Graphics2D, Paint, Stroke};
use crate::icons::Icon;
use crate::laf::client_properties as cp;
use crate::ui::border::Border;
use crate::ui::component::{Component, Kind};
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::hidpi;
use crate::util::ui_scale;

//---- insets ----

pub fn add_insets_rect(r: Rectangle, i: Insets) -> Rectangle {
    Rectangle::new(r.x - i.left, r.y - i.top, r.width + i.left + i.right, r.height + i.top + i.bottom)
}
pub fn subtract_insets(r: Rectangle, i: Insets) -> Rectangle {
    Rectangle::new(r.x + i.left, r.y + i.top, r.width - i.left - i.right, r.height - i.top - i.bottom)
}
pub fn add_insets_dim(d: Dimension, i: Insets) -> Dimension {
    Dimension::new(d.width + i.left + i.right, d.height + i.top + i.bottom)
}
pub fn add_insets(a: Insets, b: Insets) -> Insets {
    Insets::new(a.top + b.top, a.left + b.left, a.bottom + b.bottom, a.right + b.right)
}
pub fn is_insets_empty(i: Insets) -> bool {
    i.top == 0 && i.left == 0 && i.bottom == 0 && i.right == 0
}

//---- colors ----

pub fn state_color(state: bool, state_color: Option<Color>, default: Option<Color>) -> Option<Color> {
    if state && state_color.is_some() {
        state_color
    } else {
        default
    }
}

pub fn state_color2(s1: bool, c1: Option<Color>, s2: bool, c2: Option<Color>, default: Option<Color>) -> Option<Color> {
    if s1 && c1.is_some() {
        c1
    } else if s2 && c2.is_some() {
        c2
    } else {
        default
    }
}

/// `deriveColor`: applies derived color functions to the base color.
pub fn derive_color(color: Option<&crate::defaults::value::UIColor>, base: Option<Color>) -> Option<Color> {
    let c = color?;
    match base {
        Some(b) if c.is_derived() => Some(c.derive(b)),
        _ => Some(c.color),
    }
}

//---- UI defaults ----

pub fn ui_color(key: &str, default: Color) -> Color {
    uim::get_color(key).unwrap_or(default)
}
pub fn ui_color_or_key(key: &str, default_key: &str) -> Option<Color> {
    uim::get_color(key).or_else(|| uim::get_color(default_key))
}
pub fn ui_bool(key: &str, default: bool) -> bool {
    uim::get(key).as_bool().unwrap_or(default)
}
pub fn ui_int(key: &str, default: i32) -> i32 {
    match uim::get(key) {
        Value::Int(i) => i,
        _ => default,
    }
}
pub fn ui_float(key: &str, default: f32) -> f32 {
    uim::get(key).as_float().unwrap_or(default)
}
pub fn ui_string(key: &str) -> Option<String> {
    uim::get_string(key)
}

fn build_sub_key(key: &str, sub_key: &str) -> String {
    match key.rfind('.') {
        Some(dot) => format!("{}.{}.{}", &key[..dot], sub_key, &key[dot + 1..]),
        None => key.to_string(),
    }
}

pub fn sub_ui_color(key: &str, sub_key: Option<&str>) -> Option<Color> {
    if let Some(s) = sub_key {
        if let Some(c) = uim::get_color(&build_sub_key(key, s)) {
            return Some(c);
        }
    }
    uim::get_color(key)
}
pub fn sub_ui_bool(key: &str, sub_key: Option<&str>, default: bool) -> bool {
    if let Some(s) = sub_key {
        if let Some(b) = uim::get(&build_sub_key(key, s)).as_bool() {
            return b;
        }
    }
    ui_bool(key, default)
}
pub fn sub_ui_int(key: &str, sub_key: Option<&str>, default: i32) -> i32 {
    if let Some(s) = sub_key {
        if let Value::Int(i) = uim::get(&build_sub_key(key, s)) {
            return i;
        }
    }
    ui_int(key, default)
}
pub fn sub_ui_insets(key: &str, sub_key: Option<&str>) -> Option<Insets> {
    if let Some(s) = sub_key {
        if let Some(i) = uim::get_insets(&build_sub_key(key, s)) {
            return Some(i);
        }
    }
    uim::get_insets(key)
}
pub fn sub_ui_dimension(key: &str, sub_key: Option<&str>) -> Option<Dimension> {
    if let Some(s) = sub_key {
        if let Some(d) = uim::get_dimension(&build_sub_key(key, s)) {
            return Some(d);
        }
    }
    uim::get_dimension(key)
}
pub fn sub_ui_icon(key: &str, sub_key: Option<&str>) -> Option<Rc<dyn Icon>> {
    if let Some(s) = sub_key {
        if let Some(i) = uim::get_icon(&build_sub_key(key, s)) {
            return Some(i);
        }
    }
    uim::get_icon(key)
}
pub fn sub_ui_font(key: &str, sub_key: Option<&str>) -> Option<Font> {
    if let Some(s) = sub_key {
        if let Some(f) = uim::get_font(&build_sub_key(key, s)) {
            return Some(f);
        }
    }
    uim::get_font(key)
}

/// System property, then client property, then UI default.
pub fn get_boolean(c: Component, system_property_key: &str, client_property_key: &str, ui_key: &str, default: bool) -> bool {
    if let Some(v) = crate::laf::system_properties::get_boolean_strict(system_property_key, None) {
        return v;
    }
    if let Some(v) = client_property_boolean_strict(c, client_property_key) {
        return v;
    }
    ui_bool(ui_key, default)
}

/// `FlatClientProperties.clientPropertyBooleanStrict`.
pub fn client_property_boolean_strict(c: Component, key: &str) -> Option<bool> {
    c.client_property(key).as_bool()
}

pub fn is_chevron(arrow_type: Option<&str>) -> bool {
    arrow_type != Some("triangle")
}

pub fn minimum_width(c: Component, min: i32) -> i32 {
    c.client_property_int(cp::MINIMUM_WIDTH, min)
}
pub fn minimum_height(c: Component, min: i32) -> i32 {
    c.client_property_int(cp::MINIMUM_HEIGHT, min)
}

/// Whether the component is used as cell editor in a table or tree.
pub fn is_cell_editor(c: Option<Component>) -> bool {
    let Some(c) = c else { return false };
    let parent = c.parent();
    if c.kind() == Kind::ComboBox {
        if let Some(p) = parent {
            if p.kind() == Kind::Panel {
                if let Some(pp) = p.parent() {
                    if pp.kind() == Kind::Panel && pp.parent().map(|x| x.kind()) == Some(Kind::FileChooser) {
                        return false;
                    }
                }
            }
        }
    }
    if let Some(p) = parent {
        if p.kind() == Kind::Table && p.client_property("__flatlaf.editorComponent").as_object::<Component>() == Some(&c) {
            return true;
        }
        if p.client_property_bool("__flatlaf.treeEditorContainer", false) {
            return true;
        }
    }
    if let Some(name) = c.name() {
        if name == "Table.editor" || name == "Tree.cellEditor" {
            return true;
        }
    }
    c.client_property_bool("JComboBox.isTableCellEditor", false)
}

/// Whether the component is the permanent focus owner (in the active window).
pub fn is_permanent_focus_owner(c: Component) -> bool {
    if let Value::Object(o) = c.client_property(cp::COMPONENT_FOCUS_OWNER) {
        if let Some(pred) = o.downcast_ref::<Rc<dyn Fn(Component) -> bool>>() {
            return pred(c) && is_in_active_window(c);
        }
    }
    if c.has_focus() {
        return true;
    }
    crate::ui::focus::permanent_focus_owner() == Some(c) && is_in_active_window(c)
}

thread_local! {
    static ACTIVE_WINDOW: std::cell::Cell<Option<Component>> = const { std::cell::Cell::new(None) };
}

/// Sets the active window (done by the windowing layer).
pub fn set_active_window(w: Option<Component>) {
    ACTIVE_WINDOW.with(|a| a.set(w));
}
pub fn active_window() -> Option<Component> {
    ACTIVE_WINDOW.with(|a| a.get())
}

pub fn is_in_active_window(c: Component) -> bool {
    let active = active_window();
    if active.is_none() {
        // without windowing layer (e.g. offscreen rendering) treat as active
        return crate::swing::window::host().is_none();
    }
    let w = c.window();
    w == active || (w.is_some() && w.and_then(|w| w.client_property("__flatlaf.windowOwner").as_object::<Component>().copied()) == active)
}

pub fn is_round_rect(c: Component) -> Option<bool> {
    client_property_boolean_strict(c, cp::COMPONENT_ROUND_RECT)
}

//---- borders ----

/// Outermost border (unwraps compound borders).
pub fn outside_border(c: Component) -> Option<Rc<dyn Border>> {
    let mut b = c.border()?;
    loop {
        match b.as_any().downcast_ref::<crate::ui::border::CompoundBorder>() {
            Some(cb) => match cb.outside_border() {
                Some(o) => b = o,
                None => return Some(b),
            },
            None => return Some(b),
        }
    }
}

/// Scaled thickness of the outer focus border.
pub fn border_focus_width(c: Component) -> f32 {
    match outside_border(c) {
        Some(b) => b.flat_focus_width(c).map(ui_scale::scale_f).unwrap_or(0.0),
        None => 0.0,
    }
}

/// Scaled line thickness used to compute the border insets.
pub fn border_line_width(c: Component) -> f32 {
    match outside_border(c) {
        Some(b) => b.flat_line_width(c).map(ui_scale::scale_f).unwrap_or(0.0),
        None => 0.0,
    }
}

/// Scaled thickness of focus border plus component border.
pub fn border_focus_and_line_width(c: Component) -> i32 {
    match outside_border(c) {
        Some(b) => match (b.flat_focus_width(c), b.flat_line_width(c)) {
            (Some(f), Some(l)) => (ui_scale::scale_f(f) + ui_scale::scale_f(l)).round() as i32,
            _ => 0,
        },
        None => 0,
    }
}

/// Scaled arc diameter of the border.
pub fn border_arc(c: Component) -> f32 {
    match outside_border(c) {
        Some(b) => b.flat_arc(c).map(ui_scale::scale_f).unwrap_or(0.0),
        None => 0.0,
    }
}

pub fn has_round_border(c: Component) -> bool {
    border_arc(c) >= c.height() as f32
}

//---- rendering hints ----

/// Saved rendering hints (antialiasing).
pub type RenderingHints = bool;

/// Enables antialiasing (`setRenderingHints`), returns the old state.
pub fn set_rendering_hints(g: &mut Graphics2D) -> RenderingHints {
    let old = g.antialiasing();
    g.set_antialiasing(true);
    old
}

pub fn reset_rendering_hints(g: &mut Graphics2D, old: RenderingHints) {
    g.set_antialiasing(old);
}

/// Runs `f` with the rendering hints restored to the given state (for text painting).
pub fn run_without_rendering_hints<'a>(g: &mut Graphics2D<'a>, old: Option<RenderingHints>, f: impl FnOnce(&mut Graphics2D<'a>)) {
    match old {
        None => f(g),
        Some(o) => {
            let cur = g.antialiasing();
            g.set_antialiasing(o);
            f(g);
            g.set_antialiasing(cur);
        }
    }
}

//---- painting ----

/// Fills the background of a component with a rounded rectangle.
pub fn paint_component_background(g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32, focus_width: f32, arc: f32) {
    let p = g.paint().clone();
    paint_outlined_component(g, x, y, w, h, focus_width, 0.0, 0.0, 0.0, arc, None, None, Some(p));
}

/// Paints an outlined component (background, focus border, border).
/// See `FlatUIUtils.paintOutlinedComponent` for parameter descriptions.
#[allow(clippy::too_many_arguments)]
pub fn paint_outlined_component(
    g: &mut Graphics2D,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    focus_width: f32,
    focus_width_fraction: f32,
    focus_inner_width: f32,
    border_width: f32,
    arc: f32,
    focus_color: Option<Paint>,
    border_color: Option<Paint>,
    background: Option<Paint>,
) {
    paint_outlined_component_ex(g, x, y, width, height, focus_width, focus_width_fraction, focus_inner_width, border_width, arc, focus_color, border_color, background, false);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_outlined_component_ex(
    g: &mut Graphics2D,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    focus_width: f32,
    focus_width_fraction: f32,
    focus_inner_width: f32,
    border_width: f32,
    arc: f32,
    focus_color: Option<Paint>,
    border_color: Option<Paint>,
    background: Option<Paint>,
    scroll_pane: bool,
) {
    let ssf = hidpi::system_scale_factor(g);
    if (ssf as i32) as f64 != ssf {
        let (fc, bc, bg) = (focus_color.clone(), border_color.clone(), background.clone());
        hidpi::paint_at_scale_1x(g, x, y, width, height, &mut |g2, x2, y2, w2, h2, sf| {
            let sf32 = sf as f32;
            paint_outlined_component_impl(
                g2,
                x2,
                y2,
                w2,
                h2,
                focus_width * sf32,
                focus_width_fraction,
                focus_inner_width * sf32,
                border_width * sf32,
                arc * sf32,
                fc.clone(),
                bc.clone(),
                bg.clone(),
                scroll_pane,
                sf,
            );
        });
        return;
    }
    paint_outlined_component_impl(g, x, y, width, height, focus_width, focus_width_fraction, focus_inner_width, border_width, arc, focus_color, border_color, background, scroll_pane, ssf);
}

#[allow(clippy::too_many_arguments)]
fn paint_outlined_component_impl(
    g: &mut Graphics2D,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    mut focus_width: f32,
    focus_width_fraction: f32,
    mut focus_inner_width: f32,
    mut border_width: f32,
    arc: f32,
    focus_color: Option<Paint>,
    mut border_color: Option<Paint>,
    background: Option<Paint>,
    scroll_pane: bool,
    scale_factor: f64,
) {
    if scroll_pane && scale_factor != (scale_factor as i32) as f64 {
        if focus_width > 0.0 {
            let total = (focus_width + border_width) as i32;
            focus_width = total as f32 - border_width;
        } else {
            border_width = (border_width as i32) as f32;
        }
    }

    let x1 = x as f32 + focus_width;
    let y1 = y as f32 + focus_width;
    let w1 = width as f32 - focus_width * 2.0;
    let h1 = height as f32 - focus_width * 2.0;

    if let Some(bg) = background {
        g.set_paint(bg);
        g.fill(&create_component_rectangle(x1, y1, w1, h1, arc));
    }

    if border_color.is_some() && border_color == focus_color {
        border_color = None;
        focus_inner_width = focus_inner_width.max(border_width);
    }

    let painted_focus_width = (focus_width * focus_width_fraction) + focus_inner_width;
    if let Some(fc) = focus_color {
        if painted_focus_width != 0.0 {
            let inset = focus_width - (focus_width * focus_width_fraction);
            let x2 = x as f32 + inset;
            let y2 = y as f32 + inset;
            let w2 = width as f32 - inset * 2.0;
            let h2 = height as f32 - inset * 2.0;
            let mut outer_arc = arc + focus_width * 2.0;
            let inner_arc = arc - focus_inner_width * 2.0;
            if focus_width > 0.0 && arc > 0.0 && arc < ui_scale::scale(10) as f32 {
                outer_arc -= ui_scale::scale_f(2.0);
            }
            if focus_width_fraction != 1.0 {
                outer_arc = arc + (outer_arc - arc) * focus_width_fraction;
            }
            g.set_paint(fc);
            paint_outline_ex(g, x2, y2, w2, h2, painted_focus_width, outer_arc, inner_arc);
        }
    }

    if let Some(bc) = border_color {
        if border_width != 0.0 {
            g.set_paint(bc);
            paint_outline(g, x1, y1, w1, h1, border_width, arc);
        }
    }
}

/// Paints an outline (rectangle, rounded rectangle or circle).
pub fn paint_outline(g: &mut Graphics2D, x: f32, y: f32, w: f32, h: f32, line_width: f32, arc: f32) {
    paint_outline_ex(g, x, y, w, h, line_width, arc, arc - line_width * 2.0);
}

/// Paints an outline with separate outer and inner arc.
#[allow(clippy::too_many_arguments)]
pub fn paint_outline_ex(g: &mut Graphics2D, x: f32, y: f32, w: f32, h: f32, line_width: f32, arc: f32, inner_arc: f32) {
    if line_width == 0.0 || w <= 0.0 || h <= 0.0 {
        return;
    }
    let t = line_width;
    let t2 = t * 2.0;
    let mut border = Path2D::even_odd();
    border.append(&create_component_rectangle(x, y, w, h, arc));
    border.append(&create_component_rectangle(x + t, y + t, w - t2, h - t2, inner_arc));
    g.fill(&Shape::Path(border));
}

/// (Rounded) rectangle used to paint components; arc is limited to min(w,h).
pub fn create_component_rectangle(x: f32, y: f32, w: f32, h: f32, arc: f32) -> Shape {
    if arc <= 0.0 {
        return Shape::rect(x, y, w, h);
    }
    if w == h && arc >= w {
        return Shape::ellipse(x, y, w, h);
    }
    let arc = arc.min(w.min(h));
    Shape::round_rect(x, y, w, h, arc, arc)
}

pub(crate) fn paint_filled_rectangle(g: &mut Graphics2D, color: Color, x: f32, y: f32, w: f32, h: f32) {
    g.save();
    set_rendering_hints(g);
    g.set_color(color);
    g.fill(&Shape::rect(x, y, w, h));
    g.restore();
}

pub const FLAG_EXTRA_HPIXEL: i32 = 1 << 24;
pub const FLAG_EXTRA_VPIXEL: i32 = 1 << 25;

/// Paints a selection (optionally with rounded corners).
#[allow(clippy::too_many_arguments)]
pub fn paint_selection(g: &mut Graphics2D, mut x: i32, mut y: i32, mut width: i32, mut height: i32, insets: Option<Insets>, tl: f32, tr: f32, bl: f32, br: f32, flags: i32) {
    if let Some(i) = insets {
        x += i.left;
        y += i.top;
        width -= i.left + i.right;
        height -= i.top + i.bottom;
    }
    if tl > 0.0 || tr > 0.0 || bl > 0.0 || br > 0.0 {
        let ssf = hidpi::system_scale_factor(g);
        if ssf != (ssf as i32) as f64 {
            hidpi::paint_at_scale_1x(g, x, y, width, height, &mut |g2, x2, y2, mut w2, mut h2, sf| {
                if flags & FLAG_EXTRA_HPIXEL != 0 && insets.map(|i| i.right == 0).unwrap_or(true) {
                    w2 += 1;
                }
                if flags & FLAG_EXTRA_VPIXEL != 0 && insets.map(|i| i.bottom == 0).unwrap_or(true) {
                    h2 += 1;
                }
                let s = sf as f32;
                paint_rounded_selection_impl(g2, x2, y2, w2, h2, tl * s, tr * s, bl * s, br * s);
            });
        } else {
            paint_rounded_selection_impl(g, x, y, width, height, tl, tr, bl, br);
        }
    } else {
        g.fill_rect(x, y, width, height);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_rounded_selection_impl(g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32, tl: f32, tr: f32, bl: f32, br: f32) {
    let old = set_rendering_hints(g);
    g.fill(&create_round_rectangle_path(x as f32, y as f32, w as f32, h as f32, tl, tr, bl, br));
    reset_rendering_hints(g, old);
}

/// Paints grip dots (e.g. for split pane dividers and tool bar grips).
#[allow(clippy::too_many_arguments)]
pub fn paint_grip(g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32, horizontal: bool, dot_count: i32, dot_size: i32, gap: i32, center_precise: bool) {
    let dot_size = ui_scale::scale(dot_size);
    let gap = ui_scale::scale(gap);
    let grip_size = dot_size * dot_count + gap * (dot_count - 1);
    let (mut gx, mut gy);
    if horizontal {
        gx = x as f32 + ((width - grip_size) as f32 / 2.0).round();
        gy = y as f32 + (height - dot_size) as f32 / 2.0;
        if !center_precise {
            gy = gy.round();
        }
    } else {
        gx = x as f32 + (width - dot_size) as f32 / 2.0;
        gy = y as f32 + ((height - grip_size) as f32 / 2.0).round();
        if !center_precise {
            gx = gx.round();
        }
    }
    for _ in 0..dot_count {
        g.fill(&Shape::ellipse(gx, gy, dot_size as f32, dot_size as f32));
        if horizontal {
            gx += (dot_size + gap) as f32;
        } else {
            gy += (dot_size + gap) as f32;
        }
    }
}

/// Fills the component with the background of the first opaque parent.
pub fn paint_parent_background(g: &mut Graphics2D, c: Component) {
    if let Some(bg) = parent_background(c) {
        g.set_color(bg);
        g.fill_rect(0, 0, c.width(), c.height());
    }
}

/// Background color of the first opaque parent.
pub fn parent_background(c: Component) -> Option<Color> {
    let mut p = c.parent();
    while let Some(x) = p {
        if x.is_opaque() {
            if let Some(bg) = x.background() {
                return Some(bg);
            }
            break;
        }
        p = x.parent();
    }
    uim::get_color("Panel.background")
}

/// Rectangle outline shape with the given line width.
pub fn create_rectangle(x: f32, y: f32, w: f32, h: f32, lw: f32) -> Shape {
    let mut p = Path2D::even_odd();
    p.append_rect(x, y, w, h);
    p.append_rect(x + lw, y + lw, w - lw * 2.0, h - lw * 2.0);
    Shape::Path(p)
}

/// Rounded rectangle outline with per-corner radius.
#[allow(clippy::too_many_arguments)]
pub fn create_round_rectangle(x: f32, y: f32, w: f32, h: f32, lw: f32, tl: f32, tr: f32, bl: f32, br: f32) -> Shape {
    let mut p = Path2D::even_odd();
    p.append(&create_round_rectangle_path(x, y, w, h, tl, tr, bl, br));
    p.append(&create_round_rectangle_path(x + lw, y + lw, w - lw * 2.0, h - lw * 2.0, tl - lw, tr - lw, bl - lw, br - lw));
    Shape::Path(p)
}

/// Filled rounded rectangle with per-corner radius.
#[allow(clippy::too_many_arguments)]
pub fn create_round_rectangle_path(x: f32, y: f32, w: f32, h: f32, tl: f32, tr: f32, bl: f32, br: f32) -> Shape {
    if tl <= 0.0 && tr <= 0.0 && bl <= 0.0 && br <= 0.0 {
        return Shape::rect(x, y, w, h);
    }
    let max_arc = w.min(h) / 2.0;
    let tl = if tl > 0.0 { tl.min(max_arc) } else { 0.0 };
    let tr = if tr > 0.0 { tr.min(max_arc) } else { 0.0 };
    let bl = if bl > 0.0 { bl.min(max_arc) } else { 0.0 };
    let br = if br > 0.0 { br.min(max_arc) } else { 0.0 };
    let x2 = x + w;
    let y2 = y + h;
    let c = 0.552_284_8_f32;
    let ci = 1.0 - c;
    let (ctl, ctr, cbl, cbr) = (tl * ci, tr * ci, bl * ci, br * ci);
    let mut p = Path2D::new();
    p.move_to(x2 - tr, y);
    p.curve_to(x2 - ctr, y, x2, y + ctr, x2, y + tr);
    p.line_to(x2, y2 - br);
    p.curve_to(x2, y2 - cbr, x2 - cbr, y2, x2 - br, y2);
    p.line_to(x + bl, y2);
    p.curve_to(x + cbl, y2, x, y2 - cbl, x, y2 - bl);
    p.line_to(x, y + tl);
    p.curve_to(x, y + ctl, x + ctl, y, x + tl, y);
    p.close();
    Shape::Path(p)
}

fn lerp(v1: f64, v2: f64, t: f64) -> f64 {
    v1 * (1.0 - t) + v2 * t
}
fn distance(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt()
}

/// Rounded triangle.
pub fn create_round_triangle_path(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, arc: f32) -> Shape {
    let (x1, y1, x2, y2, x3, y3, arc) = (x1 as f64, y1 as f64, x2 as f64, y2 as f64, x3 as f64, y3 as f64, arc as f64);
    let avg = (distance(x1, y1, x2, y2) + distance(x2, y2, x3, y3) + distance(x3, y3, x1, y1)) / 3.0;
    let t1 = (1.0 / avg) * arc;
    let t2 = 1.0 - t1;
    create_path(&[
        lerp(x3, x1, t2),
        lerp(y3, y1, t2),
        QUAD_TO,
        x1,
        y1,
        lerp(x1, x2, t1),
        lerp(y1, y2, t1),
        lerp(x1, x2, t2),
        lerp(y1, y2, t2),
        QUAD_TO,
        x2,
        y2,
        lerp(x2, x3, t1),
        lerp(y2, y3, t1),
        lerp(x2, x3, t2),
        lerp(y2, y3, t2),
        QUAD_TO,
        x3,
        y3,
        lerp(x3, x1, t1),
        lerp(y3, y1, t1),
    ])
}

/// Swing direction constants.
pub const NORTH: i32 = 1;
pub const EAST: i32 = 3;
pub const SOUTH: i32 = 5;
pub const WEST: i32 = 7;

/// Paints a chevron or triangle arrow centered in the given rectangle.
#[allow(clippy::too_many_arguments)]
pub fn paint_arrow(g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32, direction: i32, chevron: bool, arrow_size: i32, arrow_thickness: f32, x_offset: f32, y_offset: f32) {
    let mut aw = ui_scale::scale_f((arrow_size + if chevron { -1 } else { 0 }) as f32);
    let mut ah = if chevron { aw / 2.0 } else { ui_scale::scale_f(((arrow_size / 2) + 1) as f32) };
    let vert = direction == NORTH || direction == SOUTH;
    if !vert {
        std::mem::swap(&mut aw, &mut ah);
    }
    let extra = if chevron { 1.0 } else { 0.0 };
    let ox = (width as f32 - (aw + extra)) / 2.0 + ui_scale::scale_f(x_offset);
    let oy = (height as f32 - (ah + extra)) / 2.0 + ui_scale::scale_f(y_offset);
    let jr = |v: f32| crate::util::color_functions::java_round(v) as f32;
    let ax = x as f32 + if direction == WEST { -jr(-(ox + aw)) - aw } else { jr(ox) };
    let ay = y as f32 + if direction == NORTH { -jr(-(oy + ah)) - ah } else { jr(oy) };
    g.translate(ax, ay);
    let shape = create_arrow_shape(direction, chevron, aw, ah);
    if chevron {
        let old = g.stroke().clone();
        g.set_stroke(Stroke::new(ui_scale::scale_f(arrow_thickness)));
        draw_shape_pure(g, &shape);
        g.set_stroke(old);
    } else {
        g.fill(&shape);
    }
    g.translate(-ax, -ay);
}

/// Chevron (open) or triangle (closed) arrow shape.
pub fn create_arrow_shape(direction: i32, chevron: bool, w: f32, h: f32) -> Shape {
    let (w, h) = (w as f64, h as f64);
    match direction {
        NORTH => create_path_ex(!chevron, &[0.0, h, w / 2.0, 0.0, w, h]),
        SOUTH => create_path_ex(!chevron, &[0.0, 0.0, w / 2.0, h, w, 0.0]),
        WEST => create_path_ex(!chevron, &[w, 0.0, 0.0, h / 2.0, w, h]),
        EAST => create_path_ex(!chevron, &[0.0, 0.0, w, h / 2.0, 0.0, h]),
        _ => Shape::Path(Path2D::new()),
    }
}

pub const MOVE_TO: f64 = -1_000_000_000_001.;
pub const QUAD_TO: f64 = -1_000_000_000_002.;
pub const CURVE_TO: f64 = -1_000_000_000_003.;
pub const ROUNDED: f64 = -1_000_000_000_004.;
pub const CLOSE_PATH: f64 = -1_000_000_000_005.;

/// Creates a closed path for the given points (see `FlatUIUtils.createPath`).
pub fn create_path(points: &[f64]) -> Shape {
    create_path_ex(true, points)
}

/// Creates an open or closed path for the given points.
pub fn create_path_ex(close: bool, points: &[f64]) -> Shape {
    let mut path = Path2D::new();
    let f = |v: f64| v as f32;
    path.move_to(f(points[0]), f(points[1]));
    let (mut cx, mut cy) = (points[0], points[1]);
    let mut i = 2;
    while i < points.len() {
        let p = points[i];
        if p == MOVE_TO {
            path.move_to(f(points[i + 1]), f(points[i + 2]));
            cx = points[i + 1];
            cy = points[i + 2];
            i += 3;
        } else if p == QUAD_TO {
            path.quad_to(f(points[i + 1]), f(points[i + 2]), f(points[i + 3]), f(points[i + 4]));
            cx = points[i + 3];
            cy = points[i + 4];
            i += 5;
        } else if p == CURVE_TO {
            path.curve_to(f(points[i + 1]), f(points[i + 2]), f(points[i + 3]), f(points[i + 4]), f(points[i + 5]), f(points[i + 6]));
            cx = points[i + 5];
            cy = points[i + 6];
            i += 7;
        } else if p == ROUNDED {
            let (x, y, arc) = (points[i + 1], points[i + 2], points[i + 3]);
            let mut ip2 = i + 4;
            if points[ip2] == QUAD_TO || points[ip2] == ROUNDED {
                ip2 += 1;
            }
            let (x1, y1) = (cx, cy);
            let (x2, y2) = (points[ip2], points[ip2 + 1]);
            let d1 = distance(x, y, x1, y1);
            let d2 = distance(x, y, x2, y2);
            let t1 = 1.0 - (1.0 / d1) * arc;
            let t2 = (1.0 / d2) * arc;
            path.line_to(f(lerp(x1, x, t1)), f(lerp(y1, y, t1)));
            let (ex, ey) = (lerp(x, x2, t2), lerp(y, y2, t2));
            path.quad_to(f(x), f(y), f(ex), f(ey));
            cx = ex;
            cy = ey;
            i += 4;
        } else if p == CLOSE_PATH {
            path.close();
            i += 1;
        } else {
            path.line_to(f(p), f(points[i + 1]));
            cx = p;
            cy = points[i + 1];
            i += 2;
        }
    }
    if close {
        path.close();
    }
    Shape::Path(path)
}

/// Draws a shape translated by a half pixel (stroke control "pure").
pub fn draw_shape_pure(g: &mut Graphics2D, shape: &Shape) {
    let old = g.stroke_pure();
    g.set_stroke_pure(true);
    g.translate(0.5, 0.5);
    g.draw(shape);
    g.translate(-0.5, -0.5);
    g.set_stroke_pure(old);
}

//---- text ----

/// Draws a string (`FlatUIUtils.drawString`); `y` is the baseline.
pub fn draw_string(_c: Option<Component>, g: &mut Graphics2D, text: &str, x: i32, y: i32) {
    g.draw_string(text, x as f32, y as f32);
}

/// Draws a string and underlines the char at `underlined_index` (mnemonic).
pub fn draw_string_underline_char_at(_c: Option<Component>, g: &mut Graphics2D, text: &str, underlined_index: i32, x: i32, y: i32) {
    g.draw_string(text, x as f32, y as f32);
    if underlined_index >= 0 {
        let chars: Vec<char> = text.chars().collect();
        let idx = underlined_index as usize;
        if idx < chars.len() {
            let fm = g.current_font_metrics();
            let prefix: String = chars[..idx].iter().collect();
            let ux = x + fm.string_width(&prefix);
            let uw = fm.char_width(chars[idx]);
            let mut uh = 1;
            let mut uy = y + 1;
            if ui_scale::user_scale_factor() > 1.0 {
                uh = ui_scale::scale_f(0.9).round() as i32;
                uy += uh - 1;
            }
            g.fill_rect(ux, uy, uw, uh);
        }
    }
}

/// Clips a string to the available width, appending "..." (`SwingUtilities2.clipStringIfNecessary`).
pub fn clip_string_if_necessary(fm: &crate::graphics::FontMetrics, text: &str, avail_width: i32) -> String {
    if text.is_empty() || fm.string_width(text) <= avail_width {
        return text.to_string();
    }
    let clip = "...";
    let avail = avail_width - fm.string_width(clip);
    if avail <= 0 {
        return clip.to_string();
    }
    let mut w = 0;
    let mut out = String::new();
    for ch in text.chars() {
        w += fm.char_width(ch);
        if w > avail {
            break;
        }
        out.push(ch);
    }
    out.push_str(clip);
    out
}
