//! 2D graphics (Rust counterpart of `java.awt.Graphics2D`), rendered with tiny-skia.
//!
//! FlatLaf paints everything with `Graphics2D`: filled shapes, strokes, gradients,
//! text and images, with transforms and clipping. This module provides the same
//! model on top of a [`tiny_skia::Pixmap`].

pub mod image;
pub mod shape;
pub mod text;

pub use image::{AnimatedImage, Frame, Image};
pub use shape::{Path2D, Segment, Shape};
pub use text::{default_text_hints, device_scale, set_default_text_hints, set_device_scale, text_outline, FontMetrics, TextAntialiasing, TextHints};

use std::cell::RefCell;
use std::rc::Rc;

use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::{RectF, Rectangle};
pub use tiny_skia::{ColorU8, Transform};
use tiny_skia::{FillRule, Mask, Pixmap};

/// Paint used for filling and stroking.
#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    Color(Color),
    /// Linear gradient from `(x1,y1)` with `color1` to `(x2,y2)` with `color2`
    /// (like `java.awt.GradientPaint`, non-cyclic).
    Gradient { x1: f32, y1: f32, color1: Color, x2: f32, y2: f32, color2: Color },
    /// Multiple stop gradient (like `java.awt.LinearGradientPaint`).
    LinearGradient { x1: f32, y1: f32, x2: f32, y2: f32, fractions: Vec<f32>, colors: Vec<Color> },
    /// Circular gradient (like `java.awt.RadialGradientPaint`).
    RadialGradient { x: f32, y: f32, radius: f32, fractions: Vec<f32>, colors: Vec<Color> },
    /// Repeated image (like `java.awt.TexturePaint`). One tile starts at `(x,y)`.
    Texture { image: Image, x: f32, y: f32, width: f32, height: f32 },
    /// A gradient that is repeated or reflected outside of its bounds (`CycleMethod`).
    Cyclic { gradient: Box<Paint>, reflect: bool },
}

impl Paint {
    /// Vertical gradient (`new GradientPaint(0, y1, c1, 0, y2, c2)`).
    pub fn vertical_gradient(color1: Color, y1: f32, color2: Color, y2: f32) -> Paint {
        Paint::Gradient { x1: 0.0, y1, color1, x2: 0.0, y2, color2 }
    }
}

/// Line cap of strokes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Butt,
    Round,
    Square,
}

/// Line join of strokes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    Miter,
    Round,
    Bevel,
}

/// Stroke (like `java.awt.BasicStroke`).
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub width: f32,
    pub cap: Cap,
    pub join: Join,
    pub miter_limit: f32,
    pub dash: Option<(Vec<f32>, f32)>,
}

impl Default for Stroke {
    fn default() -> Self {
        Stroke { width: 1.0, cap: Cap::Square, join: Join::Miter, miter_limit: 10.0, dash: None }
    }
}

impl Stroke {
    pub fn new(width: f32) -> Stroke {
        Stroke { width, ..Default::default() }
    }
    pub fn with(width: f32, cap: Cap, join: Join) -> Stroke {
        Stroke { width, cap, join, ..Default::default() }
    }
    pub fn dashed(width: f32, cap: Cap, join: Join, miter_limit: f32, dash: Vec<f32>, phase: f32) -> Stroke {
        Stroke { width, cap, join, miter_limit, dash: Some((dash, phase)) }
    }
    fn to_skia(&self) -> tiny_skia::Stroke {
        let mut stroke = tiny_skia::Stroke {
            width: self.width,
            miter_limit: self.miter_limit,
            line_cap: match self.cap {
                Cap::Butt => tiny_skia::LineCap::Butt,
                Cap::Round => tiny_skia::LineCap::Round,
                Cap::Square => tiny_skia::LineCap::Square,
            },
            line_join: match self.join {
                Join::Miter => tiny_skia::LineJoin::Miter,
                Join::Round => tiny_skia::LineJoin::Round,
                Join::Bevel => tiny_skia::LineJoin::Bevel,
            },
            dash: None,
        };
        if let Some((dash, phase)) = &self.dash {
            let mut d = dash.clone();
            if d.len() % 2 == 1 {
                d.extend_from_slice(dash);
            }
            stroke.dash = tiny_skia::StrokeDash::new(d, *phase);
        }
        stroke
    }
    /// Outline of the stroked shape (`BasicStroke.createStrokedShape()`).
    pub fn stroked_shape(&self, shape: &Shape) -> Shape {
        let mut p = Path2D::new();
        if let Some(path) = shape.to_skia_path().and_then(|p| p.stroke(&self.to_skia(), 4.0)) {
            use tiny_skia::PathSegment as S;
            for s in path.segments() {
                match s {
                    S::MoveTo(a) => p.move_to(a.x, a.y),
                    S::LineTo(a) => p.line_to(a.x, a.y),
                    S::QuadTo(a, b) => p.quad_to(a.x, a.y, b.x, b.y),
                    S::CubicTo(a, b, c) => p.curve_to(a.x, a.y, b.x, b.y, c.x, c.y),
                    S::Close => p.close(),
                }
            }
        }
        Shape::Path(p)
    }
}

/// Rectangle in device pixels (x1/y1 inclusive, x2/y2 exclusive).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DeviceRect {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

impl DeviceRect {
    fn from_f(b: RectF) -> DeviceRect {
        // a pixel belongs to the area if its center is inside
        let r = |v: f32| (v - 0.5).ceil() as i32;
        DeviceRect { x1: r(b.x), y1: r(b.y), x2: r(b.x + b.width), y2: r(b.y + b.height) }
    }
    pub(crate) fn intersect(self, o: DeviceRect) -> DeviceRect {
        let x1 = self.x1.max(o.x1);
        let y1 = self.y1.max(o.y1);
        DeviceRect { x1, y1, x2: self.x2.min(o.x2).max(x1), y2: self.y2.min(o.y2).max(y1) }
    }
    fn is_empty(self) -> bool {
        self.x2 <= self.x1 || self.y2 <= self.y1
    }
}

/// How something with known bounds is affected by the clip.
enum Clipping {
    /// completely outside of the clip
    Outside,
    /// completely inside of the clip
    Inside,
    Masked(Rc<Mask>),
}

#[derive(Clone)]
struct State {
    transform: Transform,
    /// rectangular part of the clip in device pixels (like Java, rectangles are not anti-aliased)
    clip_rect: Option<DeviceRect>,
    /// non-rectangular part of the clip in device space
    clip_shape: Option<Rc<Mask>>,
    /// cached mask that combines `clip_rect` and `clip_shape`
    clip_mask: RefCell<Option<Rc<Mask>>>,
    paint: Paint,
    stroke: Stroke,
    font: Font,
    antialias: bool,
    text_hints: TextHints,
    /// `STROKE_PURE` rendering hint (otherwise strokes are normalized to pixel centers)
    stroke_pure: bool,
    alpha: f32,
    background: Color,
}

/// A graphics context that paints into a pixmap.
pub struct Graphics2D<'a> {
    pixmap: &'a mut Pixmap,
    state: State,
    stack: Vec<State>,
}

impl<'a> Graphics2D<'a> {
    /// Creates a graphics context for the given pixmap.
    pub fn new(pixmap: &'a mut Pixmap) -> Graphics2D<'a> {
        Graphics2D {
            pixmap,
            state: State {
                transform: Transform::identity(),
                clip_rect: None,
                clip_shape: None,
                clip_mask: RefCell::new(None),
                paint: Paint::Color(Color::BLACK),
                stroke: Stroke::default(),
                font: Font::new(Font::DIALOG, Font::PLAIN, 12.0),
                antialias: false,
                text_hints: text::default_text_hints(),
                stroke_pure: false,
                alpha: 1.0,
                background: Color::WHITE,
            },
            stack: Vec::new(),
        }
    }

    pub fn pixmap(&mut self) -> &mut Pixmap {
        self.pixmap
    }
    pub fn width(&self) -> u32 {
        self.pixmap.width()
    }
    pub fn height(&self) -> u32 {
        self.pixmap.height()
    }

    //---- state ----

    /// Saves the current state (like `Graphics.create()`).
    pub fn save(&mut self) {
        self.stack.push(self.state.clone());
    }

    /// Restores the last saved state (like `Graphics.dispose()` of a created graphics).
    pub fn restore(&mut self) {
        if let Some(s) = self.stack.pop() {
            self.state = s;
        }
    }

    /// Runs `f` with a copy of the state that is restored afterwards.
    pub fn with_saved<R>(&mut self, f: impl FnOnce(&mut Graphics2D<'a>) -> R) -> R {
        self.save();
        let r = f(self);
        self.restore();
        r
    }

    pub fn set_color(&mut self, c: Color) {
        self.state.paint = Paint::Color(c);
    }
    /// Returns the current color (or the first gradient color).
    pub fn color(&self) -> Color {
        match &self.state.paint {
            Paint::Color(c) => *c,
            Paint::Gradient { color1, .. } => *color1,
            Paint::LinearGradient { colors, .. } | Paint::RadialGradient { colors, .. } => colors.first().copied().unwrap_or(Color::BLACK),
            Paint::Texture { image, .. } => image.pixel(0, 0).unwrap_or(Color::BLACK),
            Paint::Cyclic { gradient, .. } => match &**gradient {
                Paint::Gradient { color1, .. } => *color1,
                Paint::LinearGradient { colors, .. } | Paint::RadialGradient { colors, .. } => colors.first().copied().unwrap_or(Color::BLACK),
                _ => Color::BLACK,
            },
        }
    }
    pub fn set_paint(&mut self, p: Paint) {
        self.state.paint = p;
    }
    pub fn paint(&self) -> &Paint {
        &self.state.paint
    }
    pub fn set_background(&mut self, c: Color) {
        self.state.background = c;
    }
    pub fn background(&self) -> Color {
        self.state.background
    }
    pub fn set_stroke(&mut self, s: Stroke) {
        self.state.stroke = s;
    }
    pub fn stroke(&self) -> &Stroke {
        &self.state.stroke
    }
    pub fn set_font(&mut self, f: &Font) {
        self.state.font = f.clone();
    }
    pub fn font(&self) -> &Font {
        &self.state.font
    }
    /// Enables or disables antialiasing of shapes (`KEY_ANTIALIASING`).
    pub fn set_antialiasing(&mut self, on: bool) {
        self.state.antialias = on;
    }
    pub fn antialiasing(&self) -> bool {
        self.state.antialias
    }
    /// Sets the antialiasing of text (`KEY_TEXT_ANTIALIASING`).
    /// LCD antialiasing is used only for opaque text that is painted on an opaque background and not rotated.
    pub fn set_text_antialiasing(&mut self, aa: TextAntialiasing) {
        self.state.text_hints.antialiasing = aa;
    }
    /// Sets the contrast of LCD text in range 100 to 250 (`KEY_TEXT_LCD_CONTRAST`).
    pub fn set_text_lcd_contrast(&mut self, contrast: u32) {
        self.state.text_hints.lcd_contrast = contrast.clamp(100, 250);
    }
    /// Returns the antialiasing and contrast of text.
    pub fn text_hints(&self) -> TextHints {
        self.state.text_hints
    }
    /// Sets alpha composite (like `AlphaComposite.SrcOver.derive(alpha)`).
    pub fn set_alpha(&mut self, alpha: f32) {
        self.state.alpha = alpha.clamp(0.0, 1.0);
    }
    pub fn alpha(&self) -> f32 {
        self.state.alpha
    }

    //---- transform ----

    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.state.transform = self.state.transform.pre_translate(dx, dy);
    }
    pub fn translate_i(&mut self, dx: i32, dy: i32) {
        self.translate(dx as f32, dy as f32);
    }
    pub fn scale(&mut self, sx: f32, sy: f32) {
        self.state.transform = self.state.transform.pre_scale(sx, sy);
    }
    /// Rotates by `theta` radians around the origin.
    pub fn rotate(&mut self, theta: f32) {
        let r = Transform::from_rotate(theta.to_degrees());
        self.state.transform = self.state.transform.pre_concat(r);
    }
    /// Rotates by `theta` radians around `(x, y)`.
    pub fn rotate_around(&mut self, theta: f32, x: f32, y: f32) {
        self.translate(x, y);
        self.rotate(theta);
        self.translate(-x, -y);
    }
    pub fn transform(&self) -> Transform {
        self.state.transform
    }
    pub fn set_transform(&mut self, t: Transform) {
        self.state.transform = t;
    }
    /// Device scale factor (x scale of current transform).
    pub fn scale_factor(&self) -> f32 {
        let t = self.state.transform;
        (t.sx * t.sx + t.ky * t.ky).sqrt()
    }

    //---- clip ----

    /// Intersects the clip with a rectangle (user space).
    pub fn clip_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.clip(&Shape::rect(x, y, w, h));
    }

    /// Intersects the clip with a rectangle (integer user space).
    pub fn clip_rect_i(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.clip_rect(x as f32, y as f32, w as f32, h as f32);
    }

    /// Intersects the clip with a shape (user space).
    pub fn clip(&mut self, shape: &Shape) {
        self.state.clip_mask = RefCell::new(None);
        let Some(path) = shape.to_skia_path() else {
            // empty shape: clip everything
            self.state.clip_rect = Some(DeviceRect { x1: 0, y1: 0, x2: 0, y2: 0 });
            return;
        };
        let t = self.state.transform;
        let axis_aligned = is_axis_aligned(t);
        if let Some(b) = path.bounds().transform(t) {
            let b = RectF::new(b.x(), b.y(), b.width(), b.height());
            let r = if shape.is_rect() && axis_aligned {
                DeviceRect::from_f(b)
            } else {
                DeviceRect { x1: b.x.floor() as i32, y1: b.y.floor() as i32, x2: (b.x + b.width).ceil() as i32, y2: (b.y + b.height).ceil() as i32 }
            };
            self.state.clip_rect = Some(match self.state.clip_rect {
                Some(o) => o.intersect(r),
                None => r,
            });
        }
        if shape.is_rect() && axis_aligned {
            return;
        }
        let mut mask = match &self.state.clip_shape {
            Some(m) => (**m).clone(),
            None => {
                let Some(m) = full_mask(self.pixmap.width(), self.pixmap.height()) else { return };
                m
            }
        };
        mask.intersect_path(&path, if shape.even_odd() { FillRule::EvenOdd } else { FillRule::Winding }, true, t);
        self.state.clip_shape = Some(Rc::new(mask));
    }

    /// Subtracts a shape (user space) from the clip.
    fn clip_out(&mut self, shape: &Shape) {
        let Some(path) = shape.to_skia_path() else { return };
        let Some(mut mask) = Mask::new(self.pixmap.width(), self.pixmap.height()) else { return };
        mask.fill_path(&path, if shape.even_odd() { FillRule::EvenOdd } else { FillRule::Winding }, true, self.state.transform);
        mask.invert();
        if let Some(clip) = &self.state.clip_shape {
            for (m, c) in mask.data_mut().iter_mut().zip(clip.data()) {
                *m = (*m as u32 * *c as u32 / 255) as u8;
            }
        }
        self.state.clip_shape = Some(Rc::new(mask));
        self.state.clip_mask = RefCell::new(None);
    }

    /// Removes the clip.
    pub fn reset_clip(&mut self) {
        self.state.clip_rect = None;
        self.state.clip_shape = None;
        self.state.clip_mask = RefCell::new(None);
    }

    /// Clip bounds in user space (like `Graphics.getClipBounds()`), `None` if not clipped.
    pub fn clip_bounds(&self) -> Option<Rectangle> {
        let b = self.state.clip_rect?;
        let inv = self.state.transform.invert()?;
        let r = tiny_skia::Rect::from_ltrb(b.x1 as f32, b.y1 as f32, b.x2 as f32, b.y2 as f32)?;
        let r = r.transform(inv).unwrap_or(r);
        let e = 0.001;
        let x = (r.x() + e).floor() as i32;
        let y = (r.y() + e).floor() as i32;
        Some(Rectangle::new(x, y, ((r.right() - e).ceil() as i32) - x, ((r.bottom() - e).ceil() as i32) - y))
    }

    /// Mask that combines the rectangular and the non-rectangular clip.
    fn combined_mask(&self) -> Option<Rc<Mask>> {
        let Some(r) = self.state.clip_rect else { return self.state.clip_shape.clone() };
        if let Some(m) = self.state.clip_mask.borrow().as_ref() {
            return Some(m.clone());
        }
        let (w, h) = (self.pixmap.width() as i32, self.pixmap.height() as i32);
        let mut m = Mask::new(w as u32, h as u32)?;
        let c = r.intersect(DeviceRect { x1: 0, y1: 0, x2: w, y2: h });
        if !c.is_empty() {
            let data = m.data_mut();
            for y in c.y1..c.y2 {
                let (a, b) = ((y * w + c.x1) as usize, (y * w + c.x2) as usize);
                match &self.state.clip_shape {
                    Some(s) => data[a..b].copy_from_slice(&s.data()[a..b]),
                    None => data[a..b].fill(255),
                }
            }
        }
        let m = Rc::new(m);
        *self.state.clip_mask.borrow_mut() = Some(m.clone());
        Some(m)
    }

    /// Checks device bounds against the clip.
    fn clipping(&self, bounds: Option<tiny_skia::Rect>, margin: f32) -> Clipping {
        let Some(r) = self.state.clip_rect else {
            return self.state.clip_shape.clone().map(Clipping::Masked).unwrap_or(Clipping::Inside);
        };
        if r.is_empty() {
            return Clipping::Outside;
        }
        if let Some(b) = bounds {
            let (x1, y1, x2, y2) = (b.left() - margin, b.top() - margin, b.right() + margin, b.bottom() + margin);
            if x2 <= r.x1 as f32 || y2 <= r.y1 as f32 || x1 >= r.x2 as f32 || y1 >= r.y2 as f32 {
                return Clipping::Outside;
            }
            if self.state.clip_shape.is_none() && x1 >= r.x1 as f32 && y1 >= r.y1 as f32 && x2 <= r.x2 as f32 && y2 <= r.y2 as f32 {
                return Clipping::Inside;
            }
        }
        self.combined_mask().map(Clipping::Masked).unwrap_or(Clipping::Inside)
    }

    /// Whether the user space rectangle is (partly) visible.
    pub fn hit_clip(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        match self.clip_bounds() {
            Some(c) => c.intersects(&Rectangle::new(x, y, w, h)),
            None => true,
        }
    }

    //---- painting ----

    /// Converts the paint, which must not be borrowed from `self` because the image is changed while painting.
    fn skia_paint<'p>(&self, paint: &'p Paint) -> tiny_skia::Paint<'p> {
        let alpha = self.state.alpha;
        let (paint, spread) = match paint {
            Paint::Cyclic { gradient, reflect: true } => (&**gradient, tiny_skia::SpreadMode::Reflect),
            Paint::Cyclic { gradient, reflect: false } => (&**gradient, tiny_skia::SpreadMode::Repeat),
            p => (p, tiny_skia::SpreadMode::Pad),
        };
        let shader = match paint {
            Paint::Cyclic { gradient, .. } => return self.skia_paint(gradient),
            Paint::Color(c) => tiny_skia::Shader::SolidColor(apply_alpha(*c, alpha).to_skia()),
            Paint::Gradient { x1, y1, color1, x2, y2, color2 } => {
                let stops = vec![
                    tiny_skia::GradientStop::new(0.0, apply_alpha(*color1, alpha).to_skia()),
                    tiny_skia::GradientStop::new(1.0, apply_alpha(*color2, alpha).to_skia()),
                ];
                tiny_skia::LinearGradient::new(
                    tiny_skia::Point::from_xy(*x1, *y1),
                    tiny_skia::Point::from_xy(*x2, *y2),
                    stops,
                    spread,
                    Transform::identity(),
                )
                .unwrap_or(tiny_skia::Shader::SolidColor(apply_alpha(*color1, alpha).to_skia()))
            }
            Paint::LinearGradient { x1, y1, x2, y2, fractions, colors } => {
                let stops = fractions
                    .iter()
                    .zip(colors.iter())
                    .map(|(f, c)| tiny_skia::GradientStop::new(*f, apply_alpha(*c, alpha).to_skia()))
                    .collect();
                tiny_skia::LinearGradient::new(
                    tiny_skia::Point::from_xy(*x1, *y1),
                    tiny_skia::Point::from_xy(*x2, *y2),
                    stops,
                    spread,
                    Transform::identity(),
                )
                .unwrap_or(tiny_skia::Shader::SolidColor(apply_alpha(colors.first().copied().unwrap_or(Color::BLACK), alpha).to_skia()))
            }
            Paint::RadialGradient { x, y, radius, fractions, colors } => {
                let stops = fractions.iter().zip(colors.iter()).map(|(f, c)| tiny_skia::GradientStop::new(*f, apply_alpha(*c, alpha).to_skia())).collect();
                let center = tiny_skia::Point::from_xy(*x, *y);
                tiny_skia::RadialGradient::new(center, 0.0, center, *radius, stops, spread, Transform::identity())
                    .unwrap_or(tiny_skia::Shader::SolidColor(apply_alpha(colors.last().copied().unwrap_or(Color::BLACK), alpha).to_skia()))
            }
            Paint::Texture { image, x, y, width, height } => {
                let t = Transform::from_translate(*x, *y).pre_scale(width / image.width() as f32, height / image.height() as f32);
                tiny_skia::Pattern::new(image.pixmap().as_ref(), tiny_skia::SpreadMode::Repeat, tiny_skia::FilterQuality::Nearest, alpha, t)
            }
        };
        tiny_skia::Paint { shader, anti_alias: self.state.antialias, ..Default::default() }
    }

    /// Fills a shape.
    pub fn fill(&mut self, shape: &Shape) {
        let Some(path) = shape.to_skia_path() else { return };
        let source = self.state.paint.clone();
        let mut paint = self.skia_paint(&source);
        // non-antialiased rectangles with integer coordinates are always crisp
        if shape.is_rect() && !self.state.antialias {
            paint.anti_alias = false;
        }
        let rule = if shape.even_odd() { FillRule::EvenOdd } else { FillRule::Winding };
        let t = self.state.transform;
        let bounds = path.bounds().transform(t);
        // solid rectangles are clipped to rectangular clips without a mask
        if shape.is_rect() && is_axis_aligned(t) && self.state.clip_shape.is_none() && matches!(self.state.paint, Paint::Color(_)) {
            if let (Some(c), Some(b)) = (self.state.clip_rect, bounds) {
                let r = tiny_skia::Rect::from_ltrb(b.left().max(c.x1 as f32), b.top().max(c.y1 as f32), b.right().min(c.x2 as f32), b.bottom().min(c.y2 as f32));
                if let Some(r) = r.filter(|r| r.width() > 0.0 && r.height() > 0.0) {
                    self.pixmap.fill_rect(r, &paint, Transform::identity(), None);
                }
                return;
            }
        }
        match self.clipping(bounds, 1.0) {
            Clipping::Outside => {}
            Clipping::Inside => self.pixmap.fill_path(&path, &paint, rule, t, None),
            Clipping::Masked(m) => self.pixmap.fill_path(&path, &paint, rule, t, Some(&m)),
        }
    }

    /// Strokes a shape with the current stroke.
    pub fn draw(&mut self, shape: &Shape) {
        let source = self.state.paint.clone();
        let paint = self.skia_paint(&source);
        let stroke = self.state.stroke.to_skia();
        let mut t = self.state.transform;
        let path = if !self.state.antialias {
            // Java draws non-antialiased 1px lines at pixel centers (offset by 0.5)
            t = t.pre_translate(0.5, 0.5);
            shape.to_skia_path()
        } else if !self.state.stroke_pure {
            // STROKE_NORMALIZE: move points to pixel centers in device space
            shape.to_path().normalized(t).to_skia()
        } else {
            shape.to_skia_path()
        };
        let Some(path) = path else { return };
        let margin = (self.state.stroke.width * 2.0 + 1.0) * self.scale_factor().max(1.0) + 1.0;
        if paint.anti_alias {
            // fill the outline of the stroke because tiny-skia draws thin strokes as hairlines,
            // which gives too light diagonal lines
            let res_scale = tiny_skia::PathStroker::compute_resolution_scale(&t);
            let dashed = match &stroke.dash {
                Some(dash) => path.dash(dash, res_scale),
                None => Some(path),
            };
            let Some(outline) = dashed.and_then(|p| p.stroke(&stroke, res_scale)) else { return };
            match self.clipping(outline.bounds().transform(t), 1.0) {
                Clipping::Outside => {}
                Clipping::Inside => self.pixmap.fill_path(&outline, &paint, tiny_skia::FillRule::Winding, t, None),
                Clipping::Masked(m) => self.pixmap.fill_path(&outline, &paint, tiny_skia::FillRule::Winding, t, Some(&m)),
            }
            return;
        }
        match self.clipping(path.bounds().transform(t), margin) {
            Clipping::Outside => {}
            Clipping::Inside => self.pixmap.stroke_path(&path, &paint, &stroke, t, None),
            Clipping::Masked(m) => self.pixmap.stroke_path(&path, &paint, &stroke, t, Some(&m)),
        }
    }

    /// Sets the stroke control rendering hint: `true` for `STROKE_PURE`,
    /// `false` for `STROKE_NORMALIZE` (default).
    pub fn set_stroke_pure(&mut self, pure: bool) {
        self.state.stroke_pure = pure;
    }
    pub fn stroke_pure(&self) -> bool {
        self.state.stroke_pure
    }

    /// Draws a region of an image scaled to the destination rectangle.
    pub fn draw_image_region(&mut self, img: &Image, dst: crate::util::geom::Rectangle, src: crate::util::geom::Rectangle) {
        if dst.width <= 0 || dst.height <= 0 || src.width <= 0 || src.height <= 0 {
            return;
        }
        let Some(r) = tiny_skia::IntRect::from_xywh(src.x, src.y, src.width as u32, src.height as u32) else { return };
        let Some(part) = img.pixmap().as_ref().clone_rect(r) else { return };
        let (sx, sy) = (dst.width as f32 / src.width as f32, dst.height as f32 / src.height as f32);
        let t = self.state.transform.pre_translate(dst.x as f32, dst.y as f32).pre_scale(sx, sy);
        // nearest neighbor (like Java default interpolation)
        let paint = tiny_skia::PixmapPaint { opacity: self.state.alpha, ..Default::default() };
        let (iw, ih) = (part.width(), part.height());
        let bounds = tiny_skia::Rect::from_xywh(0.0, 0.0, iw as f32, ih as f32).and_then(|r| r.transform(t));
        match self.clipping(bounds, 1.0) {
            Clipping::Outside => {}
            Clipping::Inside => self.pixmap.draw_pixmap(0, 0, part.as_ref(), &paint, t, None),
            Clipping::Masked(m) => self.pixmap.draw_pixmap(0, 0, part.as_ref(), &paint, t, Some(&m)),
        }
    }

    /// Fills `shape` minus `subtract` (replacement for `Area.subtract()`).
    pub fn fill_subtracted(&mut self, shape: &Shape, subtract: &[Shape]) {
        self.save();
        for s in subtract {
            self.clip_out(s);
        }
        self.fill(shape);
        self.restore();
    }

    /// Fills a rectangle (integer coordinates, like `Graphics.fillRect`).
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.fill(&Shape::rect(x as f32, y as f32, w as f32, h as f32));
    }

    pub fn fill_rect_f(&mut self, x: f32, y: f32, w: f32, h: f32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.fill(&Shape::rect(x, y, w, h));
    }

    /// Clears a rectangle with the background color.
    pub fn clear_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let paint = self.state.paint.clone();
        let bg = self.state.background;
        self.state.paint = Paint::Color(bg);
        self.fill_rect(x, y, w, h);
        self.state.paint = paint;
    }

    /// Draws the outline of a rectangle (like `Graphics.drawRect`: covers `w+1` x `h+1` pixels).
    pub fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        if w < 0 || h < 0 {
            return;
        }
        if h == 0 || w == 0 {
            self.fill_rect(x, y, w + 1, h + 1);
        } else {
            self.fill_rect(x, y, w, 1);
            self.fill_rect(x + w, y, 1, h);
            self.fill_rect(x + 1, y + h, w, 1);
            self.fill_rect(x, y + 1, 1, h);
        }
    }

    /// Draws a line (like `Graphics.drawLine`).
    pub fn draw_line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        if x1 == x2 || y1 == y2 {
            // axis-aligned lines are filled rectangles (crisp)
            let (minx, maxx) = (x1.min(x2), x1.max(x2));
            let (miny, maxy) = (y1.min(y2), y1.max(y2));
            let sw = self.state.stroke.width.max(1.0).round() as i32;
            if sw <= 1 || !self.state.antialias {
                self.fill_rect(minx, miny, maxx - minx + 1, maxy - miny + 1);
                return;
            }
        }
        let mut p = Path2D::new();
        p.move_to(x1 as f32, y1 as f32);
        p.line_to(x2 as f32, y2 as f32);
        self.draw(&Shape::Path(p));
    }

    pub fn draw_line_f(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        let mut p = Path2D::new();
        p.move_to(x1, y1);
        p.line_to(x2, y2);
        self.draw(&Shape::Path(p));
    }

    /// Fills a round rectangle (`arc_w`/`arc_h` are diameters, like Java).
    pub fn fill_round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, arc_w: f32, arc_h: f32) {
        self.fill(&Shape::round_rect(x, y, w, h, arc_w, arc_h));
    }

    pub fn draw_round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, arc_w: f32, arc_h: f32) {
        self.draw(&Shape::round_rect(x, y, w, h, arc_w, arc_h));
    }

    pub fn fill_oval(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.fill(&Shape::ellipse(x, y, w, h));
    }

    pub fn draw_oval(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.draw(&Shape::ellipse(x, y, w, h));
    }

    /// Fills a polygon.
    pub fn fill_polygon(&mut self, xs: &[f32], ys: &[f32]) {
        let mut p = Path2D::new();
        for (i, (x, y)) in xs.iter().zip(ys.iter()).enumerate() {
            if i == 0 {
                p.move_to(*x, *y);
            } else {
                p.line_to(*x, *y);
            }
        }
        p.close();
        self.fill(&Shape::Path(p));
    }

    /// Draws a polyline.
    pub fn draw_polyline(&mut self, xs: &[f32], ys: &[f32]) {
        let mut p = Path2D::new();
        for (i, (x, y)) in xs.iter().zip(ys.iter()).enumerate() {
            if i == 0 {
                p.move_to(*x, *y);
            } else {
                p.line_to(*x, *y);
            }
        }
        self.draw(&Shape::Path(p));
    }

    //---- text ----

    /// Returns font metrics for a font.
    pub fn font_metrics(&self, font: &Font) -> FontMetrics {
        FontMetrics::with_antialiasing(font, self.scale_factor().max(0.01), self.text_hints().antialiasing)
    }

    /// Returns font metrics of the current font.
    pub fn current_font_metrics(&self) -> FontMetrics {
        self.font_metrics(&self.state.font)
    }

    /// Draws a string; `y` is the baseline (like `Graphics.drawString`).
    pub fn draw_string(&mut self, s: &str, x: f32, y: f32) {
        self.draw_string_directed(s, x, y, None);
    }

    /// Draws a string with a base direction (`true` for right-to-left);
    /// `None` uses the direction of the first char with a strong direction.
    pub fn draw_string_directed(&mut self, s: &str, x: f32, y: f32, rtl: Option<bool>) {
        let color = apply_alpha(self.color(), self.state.alpha);
        let font = self.state.font.clone();
        let t = self.state.transform;
        if s.is_empty() || color.a == 0 {
            return;
        }
        if t.kx.abs() > 0.001 || t.ky.abs() > 0.001 {
            self.draw_rotated_string(&font, s, x, y, color, rtl);
            return;
        }
        let r = self.state.clip_rect;
        if r.map(|r| r.is_empty()).unwrap_or(false) {
            return;
        }
        let mask = self.state.clip_shape.clone();
        text::draw_string(self.pixmap, &font, s, x, y, color, t, r, mask.as_deref(), self.state.text_hints, rtl);
    }

    /// Draws text with a rotated transform: the text is rendered horizontally and then rotated.
    fn draw_rotated_string(&mut self, font: &Font, s: &str, x: f32, y: f32, color: Color, rtl: Option<bool>) {
        let sf = self.scale_factor().max(0.01);
        let fm = FontMetrics::with_antialiasing(font, sf, self.text_hints().antialiasing);
        let pad = 2;
        let (w, h) = (fm.string_width(s) + 2 * pad, fm.height() + 2 * pad);
        let (pw, ph) = ((w as f32 * sf).ceil() as u32, (h as f32 * sf).ceil() as u32);
        let Some(mut p) = Pixmap::new(pw.max(1), ph.max(1)) else { return };
        let base = pad as f32 + fm.ascent() as f32;
        // LCD antialiasing would make rotated text look bold (FlatUIUtils.createRotatedTextGraphics())
        let mut hints = self.state.text_hints;
        if hints.antialiasing.is_lcd() {
            hints.antialiasing = TextAntialiasing::On;
        }
        text::draw_string(&mut p, font, s, pad as f32, base, color, Transform::from_scale(sf, sf), None, None, hints, rtl);
        self.save();
        self.translate(x - pad as f32, y - base);
        self.scale(1.0 / sf, 1.0 / sf);
        let t = self.state.transform;
        let near = |v: f32| (v - v.round()).abs() < 0.001;
        // snap to device pixels if rotated by a multiple of 90 degrees
        if near(t.sx) && near(t.sy) && near(t.kx) && near(t.ky) {
            self.state.transform = Transform::from_row(t.sx.round(), t.ky.round(), t.kx.round(), t.sy.round(), t.tx.round(), t.ty.round());
        }
        self.state.alpha = 1.0;
        self.draw_image(&Image::from_pixmap(p), 0.0, 0.0);
        self.restore();
    }

    pub fn draw_string_i(&mut self, s: &str, x: i32, y: i32) {
        self.draw_string(s, x as f32, y as f32);
    }

    //---- images ----

    /// Draws an image at its natural size.
    pub fn draw_image(&mut self, img: &Image, x: f32, y: f32) {
        self.draw_image_scaled(img, x, y, img.width() as f32, img.height() as f32);
    }

    /// Draws an image scaled to `w` x `h`.
    pub fn draw_image_scaled(&mut self, img: &Image, x: f32, y: f32, w: f32, h: f32) {
        if img.width() == 0 || img.height() == 0 || w <= 0.0 || h <= 0.0 {
            return;
        }
        let sx = w / img.width() as f32;
        let sy = h / img.height() as f32;
        let t = self.state.transform.pre_translate(x, y).pre_scale(sx, sy);
        let paint = tiny_skia::PixmapPaint {
            opacity: self.state.alpha,
            quality: if (sx - 1.0).abs() < 0.001 && (sy - 1.0).abs() < 0.001 && is_integer_translate(t) {
                tiny_skia::FilterQuality::Nearest
            } else {
                tiny_skia::FilterQuality::Bilinear
            },
            ..Default::default()
        };
        let (iw, ih) = (img.width(), img.height());
        let bounds = tiny_skia::Rect::from_xywh(0.0, 0.0, iw as f32, ih as f32).and_then(|r| r.transform(t));
        match self.clipping(bounds, 1.0) {
            Clipping::Outside => {}
            Clipping::Inside => self.pixmap.draw_pixmap(0, 0, img.pixmap().as_ref(), &paint, t, None),
            Clipping::Masked(m) => self.pixmap.draw_pixmap(0, 0, img.pixmap().as_ref(), &paint, t, Some(&m)),
        }
    }

    /// Fills the whole pixmap with a color (ignores clip and transform).
    pub fn clear(&mut self, color: Color) {
        self.pixmap.fill(color.to_skia());
    }
}

fn apply_alpha(c: Color, alpha: f32) -> Color {
    if alpha >= 1.0 {
        c
    } else {
        c.with_alpha(((c.a as f32) * alpha).round() as u8)
    }
}

/// Whether rectangles stay axis-aligned (only scaled and translated).
fn is_axis_aligned(t: Transform) -> bool {
    t.kx.abs() < 1e-5 && t.ky.abs() < 1e-5
}

fn is_integer_translate(t: Transform) -> bool {
    t.sx == 1.0 && t.sy == 1.0 && t.kx == 0.0 && t.ky == 0.0 && t.tx.fract() == 0.0 && t.ty.fract() == 0.0
}

fn full_mask(w: u32, h: u32) -> Option<Mask> {
    let mut m = Mask::new(w, h)?;
    m.data_mut().fill(255);
    Some(m)
}
