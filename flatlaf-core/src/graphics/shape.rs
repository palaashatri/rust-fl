//! Shapes (ports of `java.awt.geom.Rectangle2D`, `RoundRectangle2D`, `Ellipse2D`, `Arc2D`, `Path2D`).

use tiny_skia::PathBuilder;

/// Bezier constant for approximating quarter circles.
const KAPPA: f32 = 0.552_284_8;

/// Path segment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    QuadTo(f32, f32, f32, f32),
    CubicTo(f32, f32, f32, f32, f32, f32),
    Close,
}

/// A general path (like `java.awt.geom.Path2D.Float`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path2D {
    pub segments: Vec<Segment>,
    /// `true` for `WIND_EVEN_ODD`, `false` for `WIND_NON_ZERO`.
    pub even_odd: bool,
}

impl Path2D {
    /// Creates a path with non-zero winding rule (the Java default for `Path2D`).
    pub fn new() -> Path2D {
        Path2D { segments: Vec::new(), even_odd: false }
    }
    /// Creates a path with even-odd winding rule.
    pub fn even_odd() -> Path2D {
        Path2D { segments: Vec::new(), even_odd: true }
    }
    pub fn move_to(&mut self, x: f32, y: f32) {
        self.segments.push(Segment::MoveTo(x, y));
    }
    pub fn line_to(&mut self, x: f32, y: f32) {
        self.segments.push(Segment::LineTo(x, y));
    }
    pub fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.segments.push(Segment::QuadTo(x1, y1, x, y));
    }
    pub fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.segments.push(Segment::CubicTo(x1, y1, x2, y2, x, y));
    }
    pub fn close(&mut self) {
        self.segments.push(Segment::Close);
    }
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }
    /// Appends the outline of another shape (like `Path2D.append(shape, false)`).
    pub fn append(&mut self, shape: &Shape) {
        let p = shape.to_path();
        self.segments.extend_from_slice(&p.segments);
    }

    /// Appends the outline of another shape with reversed direction
    /// (creates a hole when using the non-zero winding rule).
    pub fn append_reversed(&mut self, shape: &Shape) {
        for sub in split_subpaths(&shape.to_path().segments) {
            let mut pts: Vec<(Segment, f32, f32)> = Vec::new();
            let (mut cx, mut cy) = (0.0, 0.0);
            let mut closed = false;
            for s in sub {
                match s {
                    Segment::MoveTo(x, y) => (cx, cy) = (x, y),
                    Segment::Close => closed = true,
                    s => {
                        pts.push((s, cx, cy));
                        (cx, cy) = s.end();
                    }
                }
            }
            self.move_to(cx, cy);
            for (s, sx, sy) in pts.into_iter().rev() {
                match s {
                    Segment::LineTo(..) => self.line_to(sx, sy),
                    Segment::QuadTo(x1, y1, ..) => self.quad_to(x1, y1, sx, sy),
                    Segment::CubicTo(x1, y1, x2, y2, ..) => self.curve_to(x2, y2, x1, y1, sx, sy),
                    _ => {}
                }
            }
            if closed {
                self.close();
            }
        }
    }

    /// Moves points to pixel centers in device space
    /// (port of `NormalizingPathIterator` used for `STROKE_NORMALIZE`).
    pub(crate) fn normalized(&self, t: tiny_skia::Transform) -> Path2D {
        let Some(inv) = t.invert() else { return self.clone() };
        let map = |t: &tiny_skia::Transform, x: f32, y: f32| {
            let mut p = tiny_skia::Point::from_xy(x, y);
            t.map_point(&mut p);
            (p.x, p.y)
        };
        // adjust end point; returns new point and adjustment
        let norm = |x: f32, y: f32| {
            let (dx, dy) = map(&t, x, y);
            // avoid jumps caused by float rounding errors
            let f = |v: f32| (v + 1e-4).floor() + 0.5;
            let (nx, ny) = (f(dx), f(dy));
            (nx, ny, nx - dx, ny - dy)
        };
        let back = |x: f32, y: f32| map(&inv, x, y);
        let (mut cx, mut cy, mut mx, mut my) = (0.0, 0.0, 0.0, 0.0);
        let mut r = Path2D { segments: Vec::with_capacity(self.segments.len()), even_odd: self.even_odd };
        for s in &self.segments {
            match *s {
                Segment::MoveTo(x, y) => {
                    let (nx, ny, ax, ay) = norm(x, y);
                    (cx, cy, mx, my) = (ax, ay, ax, ay);
                    let (x, y) = back(nx, ny);
                    r.move_to(x, y);
                }
                Segment::LineTo(x, y) => {
                    let (nx, ny, ax, ay) = norm(x, y);
                    (cx, cy) = (ax, ay);
                    let (x, y) = back(nx, ny);
                    r.line_to(x, y);
                }
                Segment::QuadTo(x1, y1, x, y) => {
                    let (nx, ny, ax, ay) = norm(x, y);
                    let (dx, dy) = map(&t, x1, y1);
                    let (x1, y1) = back(dx + (cx + ax) / 2.0, dy + (cy + ay) / 2.0);
                    let (x, y) = back(nx, ny);
                    r.quad_to(x1, y1, x, y);
                    (cx, cy) = (ax, ay);
                }
                Segment::CubicTo(x1, y1, x2, y2, x, y) => {
                    let (nx, ny, ax, ay) = norm(x, y);
                    let (d1x, d1y) = map(&t, x1, y1);
                    let (d2x, d2y) = map(&t, x2, y2);
                    let (x1, y1) = back(d1x + cx, d1y + cy);
                    let (x2, y2) = back(d2x + ax, d2y + ay);
                    let (x, y) = back(nx, ny);
                    r.curve_to(x1, y1, x2, y2, x, y);
                    (cx, cy) = (ax, ay);
                }
                Segment::Close => {
                    (cx, cy) = (mx, my);
                    r.close();
                }
            }
        }
        r
    }

    /// Appends a rectangle.
    pub fn append_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.move_to(x, y);
        self.line_to(x + w, y);
        self.line_to(x + w, y + h);
        self.line_to(x, y + h);
        self.close();
    }

    /// Appends a round rectangle with diameters `arc_w`, `arc_h`.
    pub fn append_round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, arc_w: f32, arc_h: f32) {
        let rx = (arc_w / 2.0).min(w / 2.0).max(0.0);
        let ry = (arc_h / 2.0).min(h / 2.0).max(0.0);
        if rx <= 0.0 || ry <= 0.0 {
            self.append_rect(x, y, w, h);
            return;
        }
        let kx = rx * KAPPA;
        let ky = ry * KAPPA;
        let r = x + w;
        let b = y + h;
        self.move_to(x, y + ry);
        self.curve_to(x, y + ry - ky, x + rx - kx, y, x + rx, y);
        self.line_to(r - rx, y);
        self.curve_to(r - rx + kx, y, r, y + ry - ky, r, y + ry);
        self.line_to(r, b - ry);
        self.curve_to(r, b - ry + ky, r - rx + kx, b, r - rx, b);
        self.line_to(x + rx, b);
        self.curve_to(x + rx - kx, b, x, b - ry + ky, x, b - ry);
        self.close();
    }

    /// Appends a round rectangle with individual corner radii
    /// (top-left, top-right, bottom-right, bottom-left), as used by FlatLaf.
    #[allow(clippy::too_many_arguments)]
    pub fn append_round_rect_corners(&mut self, x: f32, y: f32, w: f32, h: f32, tl: f32, tr: f32, br: f32, bl: f32) {
        let max = (w / 2.0).min(h / 2.0);
        let tl = tl.min(max).max(0.0);
        let tr = tr.min(max).max(0.0);
        let br = br.min(max).max(0.0);
        let bl = bl.min(max).max(0.0);
        let r = x + w;
        let b = y + h;
        self.move_to(x + tl, y);
        self.line_to(r - tr, y);
        if tr > 0.0 {
            self.curve_to(r - tr + tr * KAPPA, y, r, y + tr - tr * KAPPA, r, y + tr);
        }
        self.line_to(r, b - br);
        if br > 0.0 {
            self.curve_to(r, b - br + br * KAPPA, r - br + br * KAPPA, b, r - br, b);
        }
        self.line_to(x + bl, b);
        if bl > 0.0 {
            self.curve_to(x + bl - bl * KAPPA, b, x, b - bl + bl * KAPPA, x, b - bl);
        }
        self.line_to(x, y + tl);
        if tl > 0.0 {
            self.curve_to(x, y + tl - tl * KAPPA, x + tl - tl * KAPPA, y, x + tl, y);
        }
        self.close();
    }

    /// Appends an ellipse.
    pub fn append_ellipse(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let rx = w / 2.0;
        let ry = h / 2.0;
        let cx = x + rx;
        let cy = y + ry;
        let kx = rx * KAPPA;
        let ky = ry * KAPPA;
        self.move_to(cx + rx, cy);
        self.curve_to(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry);
        self.curve_to(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy);
        self.curve_to(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry);
        self.curve_to(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy);
        self.close();
    }

    /// Appends an elliptical arc (angles in degrees, counter-clockwise like Java `Arc2D`).
    /// `arc_type`: 0 = open, 1 = chord, 2 = pie.
    #[allow(clippy::too_many_arguments)]
    pub fn append_arc(&mut self, x: f32, y: f32, w: f32, h: f32, start: f32, extent: f32, arc_type: i32, connect: bool) {
        let rx = w / 2.0;
        let ry = h / 2.0;
        let cx = x + rx;
        let cy = y + ry;
        // Java angles: 0 = 3 o'clock, positive = counter-clockwise (y axis down => negate)
        let segments = ((extent.abs() / 90.0).ceil() as i32).max(1);
        let step = extent / segments as f32;
        let pt = |deg: f32| {
            let r = deg.to_radians();
            (cx + rx * r.cos(), cy - ry * r.sin())
        };
        let (sx, sy) = pt(start);
        if arc_type == 2 {
            self.move_to(cx, cy);
            self.line_to(sx, sy);
        } else if connect && !self.segments.is_empty() {
            self.line_to(sx, sy);
        } else {
            self.move_to(sx, sy);
        }
        let mut a = start;
        for _ in 0..segments {
            let a1 = a.to_radians();
            let a2 = (a + step).to_radians();
            let k = 4.0 / 3.0 * ((a2 - a1) / 4.0).tan();
            let (x1, y1) = (cx + rx * a1.cos(), cy - ry * a1.sin());
            let (x2, y2) = (cx + rx * a2.cos(), cy - ry * a2.sin());
            let c1x = x1 - k * rx * a1.sin();
            let c1y = y1 - k * ry * a1.cos();
            let c2x = x2 + k * rx * a2.sin();
            let c2y = y2 + k * ry * a2.cos();
            self.curve_to(c1x, c1y, c2x, c2y, x2, y2);
            a += step;
        }
        if arc_type != 0 {
            self.close();
        }
    }

    /// Bounding box of all points (including control points).
    pub fn bounds(&self) -> crate::util::geom::RectF {
        let mut minx = f32::MAX;
        let mut miny = f32::MAX;
        let mut maxx = f32::MIN;
        let mut maxy = f32::MIN;
        let mut add = |x: f32, y: f32| {
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        };
        for s in &self.segments {
            match *s {
                Segment::MoveTo(x, y) | Segment::LineTo(x, y) => add(x, y),
                Segment::QuadTo(a, b, x, y) => {
                    add(a, b);
                    add(x, y)
                }
                Segment::CubicTo(a, b, c, d, x, y) => {
                    add(a, b);
                    add(c, d);
                    add(x, y)
                }
                Segment::Close => {}
            }
        }
        if minx > maxx {
            return crate::util::geom::RectF::default();
        }
        crate::util::geom::RectF::new(minx, miny, maxx - minx, maxy - miny)
    }

    pub(crate) fn to_skia(&self) -> Option<tiny_skia::Path> {
        let mut pb = PathBuilder::new();
        let mut open = false;
        for s in &self.segments {
            match *s {
                Segment::MoveTo(x, y) => {
                    pb.move_to(x, y);
                    open = true;
                }
                Segment::LineTo(x, y) => {
                    if !open {
                        pb.move_to(x, y);
                        open = true;
                    } else {
                        pb.line_to(x, y)
                    }
                }
                Segment::QuadTo(a, b, x, y) => pb.quad_to(a, b, x, y),
                Segment::CubicTo(a, b, c, d, x, y) => pb.cubic_to(a, b, c, d, x, y),
                Segment::Close => pb.close(),
            }
        }
        pb.finish()
    }
}

fn split_subpaths(segs: &[Segment]) -> Vec<Vec<Segment>> {
    let mut r: Vec<Vec<Segment>> = Vec::new();
    for s in segs {
        if matches!(s, Segment::MoveTo(..)) || r.is_empty() {
            r.push(Vec::new());
        }
        r.last_mut().unwrap().push(*s);
    }
    r
}

impl Segment {
    fn end(&self) -> (f32, f32) {
        match *self {
            Segment::MoveTo(x, y) | Segment::LineTo(x, y) | Segment::QuadTo(_, _, x, y) | Segment::CubicTo(_, _, _, _, x, y) => (x, y),
            Segment::Close => (0.0, 0.0),
        }
    }
}

/// A shape.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Rect { x: f32, y: f32, w: f32, h: f32 },
    /// `arc_w`/`arc_h` are corner diameters (like Java).
    RoundRect { x: f32, y: f32, w: f32, h: f32, arc_w: f32, arc_h: f32 },
    Ellipse { x: f32, y: f32, w: f32, h: f32 },
    Path(Path2D),
}

impl Shape {
    pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Shape {
        Shape::Rect { x, y, w, h }
    }
    pub fn rect_i(r: crate::util::geom::Rectangle) -> Shape {
        Shape::rect(r.x as f32, r.y as f32, r.width as f32, r.height as f32)
    }
    pub fn round_rect(x: f32, y: f32, w: f32, h: f32, arc_w: f32, arc_h: f32) -> Shape {
        if arc_w <= 0.0 || arc_h <= 0.0 {
            Shape::Rect { x, y, w, h }
        } else {
            Shape::RoundRect { x, y, w, h, arc_w, arc_h }
        }
    }
    pub fn ellipse(x: f32, y: f32, w: f32, h: f32) -> Shape {
        Shape::Ellipse { x, y, w, h }
    }
    pub fn is_rect(&self) -> bool {
        matches!(self, Shape::Rect { .. })
    }
    pub fn even_odd(&self) -> bool {
        match self {
            Shape::Path(p) => p.even_odd,
            _ => false,
        }
    }
    /// Converts to a path.
    pub fn to_path(&self) -> Path2D {
        match self {
            Shape::Path(p) => p.clone(),
            Shape::Rect { x, y, w, h } => {
                let mut p = Path2D::new();
                p.append_rect(*x, *y, *w, *h);
                p
            }
            Shape::RoundRect { x, y, w, h, arc_w, arc_h } => {
                let mut p = Path2D::new();
                p.append_round_rect(*x, *y, *w, *h, *arc_w, *arc_h);
                p
            }
            Shape::Ellipse { x, y, w, h } => {
                let mut p = Path2D::new();
                p.append_ellipse(*x, *y, *w, *h);
                p
            }
        }
    }
    /// Bounds of the shape.
    pub fn bounds(&self) -> crate::util::geom::RectF {
        match self {
            Shape::Rect { x, y, w, h } | Shape::RoundRect { x, y, w, h, .. } | Shape::Ellipse { x, y, w, h } => {
                crate::util::geom::RectF::new(*x, *y, *w, *h)
            }
            Shape::Path(p) => p.bounds(),
        }
    }
    /// Whether a point is inside the shape (exact for rect/ellipse, bounds-based for paths).
    pub fn contains(&self, px: f32, py: f32) -> bool {
        match self {
            Shape::Rect { x, y, w, h } => px >= *x && py >= *y && px < x + w && py < y + h,
            Shape::Ellipse { x, y, w, h } => {
                let rx = w / 2.0;
                let ry = h / 2.0;
                if rx <= 0.0 || ry <= 0.0 {
                    return false;
                }
                let dx = (px - (x + rx)) / rx;
                let dy = (py - (y + ry)) / ry;
                dx * dx + dy * dy <= 1.0
            }
            _ => self.bounds().contains(px, py),
        }
    }
    pub(crate) fn to_skia_path(&self) -> Option<tiny_skia::Path> {
        match self {
            Shape::Rect { x, y, w, h } => {
                if *w <= 0.0 || *h <= 0.0 {
                    return None;
                }
                tiny_skia::Rect::from_xywh(*x, *y, *w, *h).map(PathBuilder::from_rect)
            }
            _ => self.to_path().to_skia(),
        }
    }
}

impl From<Path2D> for Shape {
    fn from(p: Path2D) -> Shape {
        Shape::Path(p)
    }
}
