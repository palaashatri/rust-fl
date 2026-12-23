//! Painters for backgrounds and other decorations (`org.jdesktop.swingx.painter`).
//!
//! Painters can be combined: [`CompoundPainter`] paints several painters, [`FilterPainter`]
//! applies image filters to a painter, and [`CachedPainter`] paints an image as long as the
//! size is not changed.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use flatlaf::graphics::{FontMetrics, Graphics2D, Image, Paint, Path2D, Shape, Stroke};
use flatlaf::graphics::Transform;
use flatlaf::icons::Icon;
use flatlaf::{Color, Component, Dimension, Font, Insets, Rectangle};

use crate::busy_label::Direction;
use crate::effects::AreaEffect;
use crate::geom;
use crate::image_filters::ImageFilter;
use crate::paint_utils::resize_gradient;

/// Paints an area that starts at (0,0). The component may be used for colors, fonts and texts.
///
/// Functions with the same parameters are painters too.
pub trait Painter {
    fn paint(&self, g: &mut Graphics2D, c: Option<Component>, width: i32, height: i32);
}

impl<F: Fn(&mut Graphics2D, Option<Component>, i32, i32)> Painter for F {
    fn paint(&self, g: &mut Graphics2D, c: Option<Component>, width: i32, height: i32) {
        self(g, c, width, height);
    }
}

/// Paints in antialiased mode and restores the state.
fn painting(g: &mut Graphics2D, f: impl FnOnce(&mut Graphics2D)) {
    g.save();
    g.set_antialiasing(true);
    f(g);
    g.restore();
}

//---- layout and area ----

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HorizontalAlignment {
    Left,
    #[default]
    Center,
    Right,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VerticalAlignment {
    Top,
    #[default]
    Center,
    Bottom,
}

/// Location of the painted object (`AbstractLayoutPainter`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Placement {
    pub horizontal: HorizontalAlignment,
    pub vertical: VerticalAlignment,
    pub fill_horizontal: bool,
    pub fill_vertical: bool,
    pub insets: Insets,
}

impl Placement {
    /// Bounds of an object with the given size.
    pub fn bounds(&self, w: i32, h: i32, width: i32, height: i32) -> Rectangle {
        let i = self.insets;
        let (w, h) = (if self.fill_horizontal { width - i.width() } else { w }, if self.fill_vertical { height - i.height() } else { h });
        let (free_x, free_y) = (width - w, height - h);
        let x = match self.horizontal {
            HorizontalAlignment::Left => i.left,
            HorizontalAlignment::Center if self.fill_horizontal => i.left,
            HorizontalAlignment::Center => free_x / 2 + i.left,
            HorizontalAlignment::Right => free_x - i.right,
        };
        let y = match self.vertical {
            VerticalAlignment::Top => i.top,
            VerticalAlignment::Center if self.fill_vertical => i.top,
            VerticalAlignment::Center => free_y / 2 + i.top,
            VerticalAlignment::Bottom => free_y - i.bottom,
        };
        Rectangle::new(x, y, w, h)
    }
}

/// Which parts of a shape are painted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Both,
    Filled,
    Outline,
    None,
}

/// How a shape is painted (`AbstractAreaPainter`).
#[derive(Clone, Default)]
pub struct Area {
    pub fill: Option<Paint>,
    /// The coordinates of a linear gradient are between 0 and 1, and multiplied with the painted size.
    pub stretched: bool,
    pub border: Option<Paint>,
    pub border_width: f32,
    pub style: Style,
    pub effects: Vec<Rc<dyn AreaEffect>>,
}

impl Area {
    pub fn filled(paint: impl Into<PaintOption>) -> Area {
        Area { fill: paint.into().0, ..Area::default() }
    }
    fn fill_paint(&self, width: i32, height: i32) -> Option<Paint> {
        self.fill.as_ref().map(|p| if self.stretched { resize_gradient(p, width, height) } else { p.clone() })
    }
    /// Paints the shape with its effects. `outline` is the shape of the border.
    fn paint(&self, g: &mut Graphics2D, shape: &Shape, outline: &Shape, width: i32, height: i32) {
        if let Some(p) = self.fill_paint(width, height).filter(|_| matches!(self.style, Style::Both | Style::Filled)) {
            g.set_paint(p);
            g.fill(shape);
        }
        if self.style != Style::None {
            self.effects.iter().for_each(|e| e.apply(g, shape, width, height));
        }
        if let Some(p) = self.border.clone().filter(|_| matches!(self.style, Style::Both | Style::Outline) && self.border_width > 0.0) {
            g.set_paint(p);
            g.set_stroke(Stroke::new(self.border_width));
            g.draw(outline);
        }
    }
}

/// Optional paint; can be created from colors and paints.
pub struct PaintOption(pub Option<Paint>);
impl From<Color> for PaintOption {
    fn from(c: Color) -> PaintOption {
        PaintOption(Some(Paint::Color(c)))
    }
}
impl From<Paint> for PaintOption {
    fn from(p: Paint) -> PaintOption {
        PaintOption(Some(p))
    }
}
impl From<Option<Paint>> for PaintOption {
    fn from(p: Option<Paint>) -> PaintOption {
        PaintOption(p)
    }
}

//---- painters ----

/// Fills the area (`MattePainter`). Border and style are not used.
#[derive(Clone, Default)]
pub struct MattePainter {
    pub area: Area,
    pub insets: Insets,
}

impl MattePainter {
    pub fn new(paint: impl Into<PaintOption>) -> MattePainter {
        MattePainter { area: Area::filled(paint), insets: Insets::default() }
    }
    /// The coordinates of a linear gradient are between 0 and 1.
    pub fn stretched(paint: impl Into<PaintOption>) -> MattePainter {
        MattePainter { area: Area { stretched: true, ..Area::filled(paint) }, insets: Insets::default() }
    }
}

impl Painter for MattePainter {
    fn paint(&self, g: &mut Graphics2D, _c: Option<Component>, width: i32, height: i32) {
        let Some(p) = self.area.fill_paint(width, height) else { return };
        let i = self.insets;
        painting(g, |g| {
            g.set_paint(p);
            g.fill(&Shape::rect_i(Rectangle::new(i.left, i.top, width - i.width(), height - i.height())));
        });
    }
}

/// Paints a rectangle (`RectanglePainter`). It fills the area if it does not have a size.
#[derive(Clone)]
pub struct RectanglePainter {
    pub area: Area,
    pub placement: Placement,
    pub width: Option<i32>,
    pub height: Option<i32>,
    /// width and height of the arcs
    pub round: Option<(i32, i32)>,
}

impl Default for RectanglePainter {
    fn default() -> RectanglePainter {
        RectanglePainter::new(Color::from_rgb_u32(0xff0000), Color::BLACK)
    }
}

impl RectanglePainter {
    pub fn new(fill: impl Into<PaintOption>, border: impl Into<PaintOption>) -> RectanglePainter {
        let area = Area { border: border.into().0, border_width: 1.0, ..Area::filled(fill) };
        RectanglePainter { area, placement: Placement { fill_horizontal: true, fill_vertical: true, ..Placement::default() }, width: None, height: None, round: None }
    }
    /// A rectangle in the center of the area.
    pub fn with_size(self, width: i32, height: i32) -> RectanglePainter {
        let placement = Placement { fill_horizontal: false, fill_vertical: false, ..self.placement };
        RectanglePainter { width: Some(width), height: Some(height), placement, ..self }
    }
    pub fn with_insets(self, insets: Insets) -> RectanglePainter {
        RectanglePainter { placement: Placement { insets, ..self.placement }, ..self }
    }
    pub fn rounded(self, arc: i32) -> RectanglePainter {
        RectanglePainter { round: Some((arc, arc)), ..self }
    }
    pub fn with_border_width(mut self, width: f32) -> RectanglePainter {
        self.area.border_width = width;
        self
    }
    pub fn with_style(mut self, style: Style) -> RectanglePainter {
        self.area.style = style;
        self
    }
    pub fn with_effect(mut self, e: impl AreaEffect + 'static) -> RectanglePainter {
        self.area.effects.push(Rc::new(e));
        self
    }
}

impl Painter for RectanglePainter {
    fn paint(&self, g: &mut Graphics2D, _c: Option<Component>, width: i32, height: i32) {
        let i = self.placement.insets;
        let r = self.placement.bounds(self.width.unwrap_or(width - i.width()), self.height.unwrap_or(height - i.height()), width, height);
        let shape = |r: Rectangle| match self.round {
            Some((aw, ah)) => Shape::round_rect(r.x as f32, r.y as f32, r.width as f32, r.height as f32, aw as f32, ah as f32),
            None => Shape::rect_i(r),
        };
        painting(g, |g| self.area.paint(g, &shape(r), &shape(Rectangle::new(r.x, r.y, r.width - 1, r.height - 1)), width, height));
    }
}

/// Paints a shape (`ShapePainter`).
#[derive(Clone)]
pub struct ShapePainter {
    pub shape: Shape,
    pub area: Area,
    pub placement: Placement,
}

impl ShapePainter {
    /// A shape without border.
    pub fn new(shape: Shape, fill: impl Into<PaintOption>) -> ShapePainter {
        ShapePainter { shape, area: Area::filled(fill), placement: Placement::default() }
    }
}

impl Painter for ShapePainter {
    fn paint(&self, g: &mut Graphics2D, _c: Option<Component>, width: i32, height: i32) {
        let b = self.shape.bounds();
        let r = self.placement.bounds(b.width as i32, b.height as i32, width, height);
        painting(g, |g| {
            g.translate_i(r.x, r.y);
            self.area.paint(g, &self.shape, &self.shape, width, height);
        });
    }
}

/// Paints a text (`TextPainter`). Text, font and color that are not set are taken from the component.
#[derive(Clone, Default)]
pub struct TextPainter {
    pub text: Option<String>,
    pub font: Option<Font>,
    pub area: Area,
    pub placement: Placement,
}

impl TextPainter {
    pub fn new(text: &str) -> TextPainter {
        TextPainter { text: Some(text.into()), ..TextPainter::default() }
    }
}

impl Painter for TextPainter {
    fn paint(&self, g: &mut Graphics2D, c: Option<Component>, width: i32, height: i32) {
        let Some(text) = self.text.clone().or_else(|| c.map(|c| c.text())).filter(|t| !t.is_empty()) else { return };
        let font = self.font.clone().or_else(|| c.and_then(|c| c.font())).unwrap_or_else(|| g.font().clone());
        let mut area = self.area.clone();
        area.fill = area.fill.or_else(|| c.and_then(|c| c.foreground()).map(Paint::Color)).or(Some(Paint::Color(Color::BLACK)));
        let fm = FontMetrics::new(&font);
        let r = self.placement.bounds(fm.string_width(&text), fm.height(), width, height);
        painting(g, |g| {
            g.translate_i(r.x, r.y + fm.ascent());
            let shape = geom::text_shape(&font, &text);
            area.paint(g, &shape, &shape, width, height);
        });
    }
}

/// Size of an image that is scaled to the area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScaleType {
    /// Natural size, or smaller if the image is too large.
    #[default]
    InsideFit,
    /// Natural size, or larger if the image is smaller than the area.
    OutsideFit,
    /// Size of the area.
    Distort,
}

/// Paints an image (`ImagePainter`).
#[derive(Clone)]
pub struct ImagePainter {
    pub image: Image,
    /// background, border and effects
    pub area: Area,
    pub placement: Placement,
    /// Whether the size depends on the area; see [`ImagePainter::scale_type`].
    pub scale_to_fit: bool,
    pub scale_type: ScaleType,
    pub scale: f32,
    pub horizontal_repeat: bool,
    pub vertical_repeat: bool,
}

impl ImagePainter {
    pub fn new(image: Image) -> ImagePainter {
        ImagePainter { image, area: Area::default(), placement: Placement::default(), scale_to_fit: false, scale_type: ScaleType::InsideFit, scale: 1.0, horizontal_repeat: false, vertical_repeat: false }
    }
    fn size(&self, width: i32, height: i32) -> (i32, i32) {
        let (w, h) = (self.image.width() as i32, self.image.height() as i32);
        if !self.scale_to_fit {
            return (w, h);
        }
        let ratio = (width as f32 / w as f32).min(height as f32 / h as f32);
        let ratio = match self.scale_type {
            ScaleType::Distort => return (width, height),
            ScaleType::InsideFit => ratio.min(1.0),
            ScaleType::OutsideFit => ratio.max(1.0),
        };
        ((w as f32 * ratio) as i32, (h as f32 * ratio) as i32)
    }
}

impl Painter for ImagePainter {
    fn paint(&self, g: &mut Graphics2D, _c: Option<Component>, width: i32, height: i32) {
        let (w, h) = self.size(width, height);
        let r = self.placement.bounds(w, h, width, height);
        painting(g, |g| {
            let shape = if self.horizontal_repeat || self.vertical_repeat {
                let (x, w) = if self.horizontal_repeat { (0, width) } else { (r.x, r.width) };
                let (y, h) = if self.vertical_repeat { (0, height) } else { (r.y, r.height) };
                Shape::rect_i(Rectangle::new(x, y, w, h))
            } else {
                Shape::rect(r.x as f32, r.y as f32, r.width as f32 * self.scale, r.height as f32 * self.scale)
            };
            self.area.paint(g, &shape, &shape, width, height);
            if self.horizontal_repeat || self.vertical_repeat {
                g.set_paint(Paint::Texture { image: self.image.clone(), x: r.x as f32, y: r.y as f32, width: w as f32, height: h as f32 });
                g.fill(&shape);
            } else {
                g.draw_image_scaled(&self.image, r.x as f32, r.y as f32, r.width as f32 * self.scale, r.height as f32 * self.scale);
            }
        });
    }
}

/// Paints squares (`CheckerboardPainter`).
#[derive(Clone, Debug, PartialEq)]
pub struct CheckerboardPainter {
    pub dark: Paint,
    pub light: Paint,
    pub square_size: f32,
}

impl Default for CheckerboardPainter {
    fn default() -> CheckerboardPainter {
        CheckerboardPainter { dark: Paint::Color(Color::from_rgb_u32(0xcccccc)), light: Paint::Color(Color::WHITE), square_size: 8.0 }
    }
}

impl Painter for CheckerboardPainter {
    fn paint(&self, g: &mut Graphics2D, _c: Option<Component>, width: i32, height: i32) {
        let s = self.square_size.max(1.0);
        painting(g, |g| {
            g.clip_rect_i(0, 0, width, height);
            g.set_paint(self.light.clone());
            g.fill_rect(0, 0, width, height);
            let mut p = Path2D::new();
            for y in 0..(height as f32 / s).ceil() as i32 {
                for x in (y % 2..(width as f32 / s).ceil() as i32).step_by(2) {
                    p.append_rect(x as f32 * s, y as f32 * s, s, s);
                }
            }
            g.set_paint(self.dark.clone());
            g.fill(&p.into());
        });
    }
}

/// Paints stripes (`PinstripePainter`).
#[derive(Clone, Debug, PartialEq)]
pub struct PinstripePainter {
    /// The foreground of the component is used if this is not set.
    pub paint: Option<Paint>,
    /// degrees; 0 gives vertical stripes
    pub angle: f32,
    pub stripe_width: f32,
    pub spacing: f32,
}

impl Default for PinstripePainter {
    fn default() -> PinstripePainter {
        PinstripePainter { paint: None, angle: 45.0, stripe_width: 1.0, spacing: 8.0 }
    }
}

impl PinstripePainter {
    pub fn new(paint: impl Into<PaintOption>, angle: f32) -> PinstripePainter {
        PinstripePainter { paint: paint.into().0, angle, ..PinstripePainter::default() }
    }
}

impl Painter for PinstripePainter {
    fn paint(&self, g: &mut Graphics2D, c: Option<Component>, width: i32, height: i32) {
        let Some(p) = self.paint.clone().or_else(|| c.and_then(|c| c.foreground()).map(Paint::Color)) else { return };
        let step = self.stripe_width + self.spacing;
        if step <= 0.0 {
            return;
        }
        painting(g, |g| {
            g.clip_rect_i(0, 0, width, height);
            g.set_paint(p);
            let length = (width as f32).hypot(height as f32);
            let n = (length / step).ceil() as i32;
            // stripes start at whole pixels if they are horizontal or vertical
            if self.angle % 90.0 == 0.0 {
                g.translate(0.5, 0.5);
            }
            g.rotate(self.angle.to_radians());
            for i in -n..=n {
                g.fill(&Shape::rect(i as f32 * step - self.stripe_width / 2.0, -length, self.stripe_width, length * 2.0));
            }
        });
    }
}

/// Paints a reflection in the upper or lower part (`GlossPainter`).
#[derive(Clone, Debug, PartialEq)]
pub struct GlossPainter {
    pub paint: Paint,
    pub bottom: bool,
}

impl Default for GlossPainter {
    fn default() -> GlossPainter {
        GlossPainter { paint: Paint::Color(Color { a: 0x33, ..Color::WHITE }), bottom: false }
    }
}

impl Painter for GlossPainter {
    fn paint(&self, g: &mut Graphics2D, _c: Option<Component>, width: i32, height: i32) {
        let (w, h) = (width as f32, height as f32);
        let ellipse = Shape::ellipse(-w / 2.0, h * 0.37, w * 2.0, h * 2.0);
        painting(g, |g| {
            g.clip_rect_i(0, 0, width, height);
            g.set_paint(self.paint.clone());
            if self.bottom {
                g.fill(&ellipse);
            } else {
                g.fill_subtracted(&Shape::rect(0.0, 0.0, w, h), &[ellipse]);
            }
        });
    }
}

/// Points on a line that become brighter one after the other (`BusyPainter`).
#[derive(Clone)]
pub struct BusyPainter {
    /// Shape of a point; its center is on the trajectory.
    pub point: Shape,
    pub trajectory: Shape,
    pub points: i32,
    /// Number of points with another color.
    pub trail_length: i32,
    /// Index of the highlighted point; -1 if there is none.
    pub frame: i32,
    pub base_color: Color,
    pub highlight_color: Color,
    pub direction: Direction,
    /// Whether the trajectory is in the center of the area.
    pub centered: bool,
}

impl BusyPainter {
    /// Bars in a circle.
    pub fn new(size: i32) -> BusyPainter {
        let (size, length) = (size as f32, (size as f32 * 0.3).round());
        BusyPainter {
            point: Shape::round_rect(0.0, 0.0, length, 4.0, 4.0, 4.0),
            trajectory: Shape::ellipse(length / 2.0, length / 2.0, size - length, size - length),
            points: 8,
            trail_length: 4,
            frame: -1,
            base_color: Color::from_rgb_u32(0xc0c0c0),
            highlight_color: Color::BLACK,
            direction: Direction::Right,
            centered: false,
        }
    }
    pub(crate) fn paint_points(&self, g: &mut Graphics2D) {
        let (p, t) = (self.point.bounds(), self.trajectory.bounds());
        let center = (t.x + t.width / 2.0, t.y + t.height / 2.0);
        for (i, (x, y)) in geom::points_on(&self.trajectory, self.points.max(0) as usize).into_iter().enumerate() {
            // distance to highlighted point
            let d = if self.direction == Direction::Right { self.frame - i as i32 } else { i as i32 - self.frame }.rem_euclid(self.points);
            let trail = self.frame >= 0 && d < self.trail_length;
            g.set_color(if trail { fade(self.highlight_color, self.base_color, d as f32 / self.trail_length as f32) } else { self.base_color });
            g.save();
            g.translate(x, y);
            g.rotate((y - center.1).atan2(x - center.0));
            g.translate(-p.x - p.width / 2.0, -p.y - p.height / 2.0);
            g.fill(&self.point);
            g.restore();
        }
    }
}

fn fade(a: Color, b: Color, t: f32) -> Color {
    let f = |a: i32, b: i32| (a as f32 + (b - a) as f32 * t) as i32;
    Color::from_ints(f(a.red(), b.red()), f(a.green(), b.green()), f(a.blue(), b.blue()), f(a.alpha(), b.alpha()))
}

impl Painter for BusyPainter {
    fn paint(&self, g: &mut Graphics2D, _c: Option<Component>, width: i32, height: i32) {
        painting(g, |g| {
            if self.centered {
                let t = self.trajectory.bounds();
                g.translate((width as f32 - t.width) / 2.0 - t.x, (height as f32 - t.height) / 2.0 - t.y);
            }
            self.paint_points(g);
        });
    }
}

//---- combined painters ----

/// Paints several painters (`CompoundPainter`).
#[derive(Clone, Default)]
pub struct CompoundPainter {
    pub painters: Vec<Rc<dyn Painter>>,
    pub transform: Option<Transform>,
    /// Whether the clip that is set by a painter is used for the following painters.
    pub clip_preserved: bool,
}

impl CompoundPainter {
    pub fn new(painters: Vec<Rc<dyn Painter>>) -> CompoundPainter {
        CompoundPainter { painters, ..CompoundPainter::default() }
    }
}

impl Painter for CompoundPainter {
    fn paint(&self, g: &mut Graphics2D, c: Option<Component>, width: i32, height: i32) {
        g.save();
        if let Some(t) = self.transform {
            let t = g.transform().pre_concat(t);
            g.set_transform(t);
        }
        for p in &self.painters {
            if self.clip_preserved {
                p.paint(g, c, width, height);
            } else {
                g.with_saved(|g| p.paint(g, c, width, height));
            }
        }
        g.restore();
    }
}

/// Paints several painters; each of them is translucent (`AlphaPainter`).
#[derive(Clone, Default)]
pub struct AlphaPainter {
    pub painters: Vec<Rc<dyn Painter>>,
    pub alpha: f32,
}

impl Painter for AlphaPainter {
    fn paint(&self, g: &mut Graphics2D, c: Option<Component>, width: i32, height: i32) {
        g.with_saved(|g| {
            g.set_alpha(g.alpha() * self.alpha.clamp(0.0, 1.0));
            self.painters.iter().for_each(|p| p.paint(g, c, width, height));
        });
    }
}

/// Paints into an image that has the resolution of the screen.
fn render(p: &dyn Painter, c: Option<Component>, width: i32, height: i32, scale: f32) -> Option<Image> {
    let px = |v: i32| (v as f32 * scale).ceil().max(0.0) as u32;
    Image::paint(px(width), px(height), |g| {
        g.scale(scale, scale);
        p.paint(g, c, width, height);
    })
}

/// Applies image filters to a painter (`AbstractPainter.setFilters()`).
#[derive(Clone)]
pub struct FilterPainter {
    pub painter: Rc<dyn Painter>,
    pub filters: Vec<Rc<dyn ImageFilter>>,
}

impl Painter for FilterPainter {
    fn paint(&self, g: &mut Graphics2D, c: Option<Component>, width: i32, height: i32) {
        if let Some(i) = render(&*self.painter, c, width, height, g.scale_factor()) {
            let i = self.filters.iter().fold(i, |i, f| f.filter(&i));
            g.draw_image_scaled(&i, 0.0, 0.0, width as f32, height as f32);
        }
    }
}

type CachedImage = ((i32, i32, u32), Image);

/// Remembers what a painter has painted (`AbstractPainter.setCacheable()`). Only useful for
/// painters that need much time and do not use the state of the component.
pub struct CachedPainter {
    painter: Rc<dyn Painter>,
    cache: RefCell<Option<CachedImage>>,
}

impl CachedPainter {
    pub fn new(painter: Rc<dyn Painter>) -> CachedPainter {
        CachedPainter { painter, cache: RefCell::default() }
    }
    pub fn clear_cache(&self) {
        self.cache.take();
    }
}

impl Painter for CachedPainter {
    fn paint(&self, g: &mut Graphics2D, c: Option<Component>, width: i32, height: i32) {
        let key = (width, height, g.scale_factor().to_bits());
        let cached = self.cache.borrow().as_ref().filter(|x| x.0 == key).map(|x| x.1.clone());
        let Some(i) = cached.or_else(|| render(&*self.painter, c, width, height, g.scale_factor())) else { return };
        g.draw_image_scaled(&i, 0.0, 0.0, width as f32, height as f32);
        *self.cache.borrow_mut() = Some((key, i));
    }
}

//---- adapters ----

/// Paint that fills shapes with the output of a painter (`PainterPaint`).
pub fn painter_paint(p: &dyn Painter, c: Option<Component>, width: i32, height: i32) -> Option<Paint> {
    let image = render(p, c, width, height, 1.0)?;
    Some(Paint::Texture { image, x: 0.0, y: 0.0, width: width as f32, height: height as f32 })
}

/// Icon that is painted by a painter (`PainterIcon`).
#[derive(Clone)]
pub struct PainterIcon {
    pub painter: Rc<dyn Painter>,
    pub size: Dimension,
}

impl fmt::Debug for PainterIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PainterIcon({}x{})", self.size.width, self.size.height)
    }
}

impl Icon for PainterIcon {
    fn icon_width(&self) -> i32 {
        self.size.width
    }
    fn icon_height(&self) -> i32 {
        self.size.height
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        g.with_saved(|g| {
            g.translate_i(x, y);
            self.painter.paint(g, c, self.size.width, self.size.height);
        });
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Icon that only needs space (`EmptyIcon`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EmptyIcon {
    pub width: i32,
    pub height: i32,
}

impl Icon for EmptyIcon {
    fn icon_width(&self) -> i32 {
        self.width
    }
    fn icon_height(&self) -> i32 {
        self.height
    }
    fn paint_icon(&self, _c: Option<Component>, _g: &mut Graphics2D, _x: i32, _y: i32) {}
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
