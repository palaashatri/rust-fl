//! Shapes (`org.jdesktop.swingx.geom` and `ShapeUtils`).

use std::f64::consts::PI;

use flatlaf::graphics::{text_outline, Path2D, Segment, Shape};
use flatlaf::Font;

type P = (f32, f32);

/// Regular polygon with `sides` corners. The coordinates are whole numbers.
/// If `normalize` is set, then the bounds start at (0,0), else the center is at (0,0).
pub fn polygon(sides: usize, radius: i32, normalize: bool) -> Shape {
    star_polygon(sides, radius, radius, normalize)
}
/// Star with whole numbers as coordinates; a polygon if both radii are equal.
pub fn star_polygon(sides: usize, outer: i32, inner: i32, normalize: bool) -> Shape {
    let n = if outer == inner { sides } else { sides * 2 };
    let (start, step) = (PI / sides as f64, 2.0 * PI / n as f64);
    let mut p: Vec<(i32, i32)> = (0..n)
        .map(|i| {
            let (a, r) = (start + i as f64 * step, if i % 2 == 0 { outer } else { inner } as f64);
            // rounding error of the sine must not have an effect
            let t = |v: f64| (v + v.signum() * 1e-9).trunc() as i32;
            (t(-r * a.sin()), t(r * a.cos()))
        })
        .collect();
    if normalize {
        let (x, y) = (p.iter().map(|p| p.0).min().unwrap_or(0), p.iter().map(|p| p.1).min().unwrap_or(0));
        p.iter_mut().for_each(|p| *p = (p.0 - x, p.1 - y));
    }
    closed(p.iter().map(|p| (p.0 as f32, p.1 as f32)))
}

fn closed(points: impl IntoIterator<Item = P>) -> Shape {
    let mut path = Path2D::new();
    for (i, (x, y)) in points.into_iter().enumerate() {
        if i == 0 {
            path.move_to(x, y);
        } else {
            path.line_to(x, y);
        }
    }
    path.close();
    path.into()
}

/// Star with the given center (`Star2D`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star2D {
    pub x: f64,
    pub y: f64,
    pub inner_radius: f64,
    pub outer_radius: f64,
    pub branches: usize,
}

impl Star2D {
    pub fn shape(&self) -> Shape {
        closed((0..self.branches * 2).map(|i| {
            let (a, r) = (i as f64 * PI / self.branches as f64, if i % 2 == 0 { self.outer_radius } else { self.inner_radius });
            ((self.x + r * a.sin()) as f32, (self.y - r * a.cos()) as f32)
        }))
    }
}

/// Outline of a text; the base line starts at (0,0).
pub fn text_shape(font: &Font, text: &str) -> Shape {
    text_outline(font, text, 0.0, 0.0).into()
}

//---- curves ----

pub(crate) type Cubic = [P; 4];

fn lerp(a: P, b: P, t: f32) -> P {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}
fn split(c: Cubic, t: f32) -> (Cubic, Cubic) {
    let (ab, bc, cd) = (lerp(c[0], c[1], t), lerp(c[1], c[2], t), lerp(c[2], c[3], t));
    let (abc, bcd) = (lerp(ab, bc, t), lerp(bc, cd, t));
    let m = lerp(abc, bcd, t);
    ([c[0], ab, abc, m], [m, bcd, cd, c[3]])
}
/// Point of a curve at `t` between 0 and 1.
pub fn curve_point(t: f32, start: P, control1: P, control2: P, end: P) -> P {
    split([start, control1, control2, end], t).0[3]
}
fn length(c: &Cubic) -> f32 {
    let points: Vec<P> = (0..=32).map(|i| split(*c, i as f32 / 32.0).0[3]).collect();
    points.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
}
/// All segments of a shape as cubic curves.
pub(crate) fn cubics(s: &Shape) -> Vec<Cubic> {
    let line = |a: P, b: P| [a, lerp(a, b, 1.0 / 3.0), lerp(a, b, 2.0 / 3.0), b];
    let (mut out, mut cur, mut start) = (Vec::new(), (0.0, 0.0), (0.0, 0.0));
    for seg in &s.to_path().segments {
        let end = match *seg {
            Segment::MoveTo(x, y) => {
                start = (x, y);
                start
            }
            Segment::LineTo(x, y) => {
                out.push(line(cur, (x, y)));
                (x, y)
            }
            Segment::QuadTo(x1, y1, x, y) => {
                out.push([cur, lerp(cur, (x1, y1), 2.0 / 3.0), lerp((x, y), (x1, y1), 2.0 / 3.0), (x, y)]);
                (x, y)
            }
            Segment::CubicTo(x1, y1, x2, y2, x, y) => {
                out.push([cur, (x1, y1), (x2, y2), (x, y)]);
                (x, y)
            }
            Segment::Close => {
                if cur != start {
                    out.push(line(cur, start));
                }
                start
            }
        };
        cur = end;
    }
    out
}
/// `n` points with the same distance on the outline of a shape.
pub(crate) fn points_on(s: &Shape, n: usize) -> Vec<P> {
    let curves = cubics(s);
    let lengths: Vec<f32> = curves.iter().map(length).collect();
    let total: f32 = lengths.iter().sum();
    let point = |i: usize| {
        let mut rest = total * i as f32 / n as f32;
        for (c, l) in curves.iter().zip(&lengths) {
            if rest < *l {
                return Some(split(*c, rest / l).0[3]);
            }
            rest -= l;
        }
        curves.last().map(|c| c[3])
    };
    (0..n).filter_map(point).collect()
}

/// Shape between two shapes (`Morphing2D`). Only the first outline of each shape is used.
pub struct Morphing2D {
    pairs: Vec<(Cubic, Cubic)>,
    /// 0 gives the first shape and 1 the second one.
    pub morphing: f32,
}

impl Morphing2D {
    pub fn new(start: &Shape, end: &Shape) -> Morphing2D {
        let (a, b) = (Morphing2D::curves(start), Morphing2D::curves(end));
        // cut both outlines at the same positions
        let mut cuts: Vec<f32> = a.1.iter().chain(&b.1).copied().collect();
        cuts.sort_by(f32::total_cmp);
        cuts.dedup_by(|x, y| (*x - *y).abs() < 1e-4);
        let (a, b) = (Morphing2D::cut(a, &cuts), Morphing2D::cut(b, &cuts));
        Morphing2D { pairs: a.into_iter().zip(b).collect(), morphing: 0.0 }
    }
    /// Curves starting at the top left corner and the relative positions of their ends.
    fn curves(s: &Shape) -> (Vec<Cubic>, Vec<f32>) {
        let mut c = cubics(s);
        c.retain(|c| c[0] != c[3] || c[0] != c[1]);
        let first = (0..c.len()).min_by(|i, j| {
            let key = |i: usize| (c[i][0].0 + c[i][0].1, c[i][0].1);
            key(*i).partial_cmp(&key(*j)).unwrap_or(std::cmp::Ordering::Equal)
        });
        c.rotate_left(first.unwrap_or(0));
        let lengths: Vec<f32> = c.iter().map(length).collect();
        let total: f32 = lengths.iter().sum();
        let mut sum = 0.0;
        let ends = lengths.iter().map(|l| {
            sum += l;
            sum / total
        });
        let ends = ends.collect();
        (c, ends)
    }
    fn cut((curves, ends): (Vec<Cubic>, Vec<f32>), cuts: &[f32]) -> Vec<Cubic> {
        let (mut out, mut start) = (Vec::new(), 0.0);
        for (mut c, end) in curves.into_iter().zip(ends) {
            for t in cuts.iter().filter(|t| **t > start + 1e-4 && **t < end - 1e-4).copied().collect::<Vec<_>>() {
                let (a, b) = split(c, (t - start) / (end - start));
                out.push(a);
                (c, start) = (b, t);
            }
            out.push(c);
            start = end;
        }
        out
    }
    pub fn shape(&self) -> Shape {
        let mut p = Path2D::new();
        for (i, (a, b)) in self.pairs.iter().enumerate() {
            let c: [P; 4] = std::array::from_fn(|k| lerp(a[k], b[k], self.morphing));
            if i == 0 {
                p.move_to(c[0].0, c[0].1);
            }
            p.curve_to(c[1].0, c[1].1, c[2].0, c[2].1, c[3].0, c[3].1);
        }
        p.close();
        p.into()
    }
}
