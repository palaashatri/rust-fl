//! Port of `HiDPIUtils` (painting at device scale 1x for fractional scale factors).

use tiny_skia::Transform;

use crate::graphics::Graphics2D;
use crate::util::geom::Rectangle;

/// Painter callback: `(g, x, y, width, height, scale_factor)`.
pub type Painter<'p, 'a> = dyn FnMut(&mut Graphics2D<'a>, i32, i32, i32, i32, f64) + 'p;

struct ScaleTo1x {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    rotated: bool,
    real_sx: f64,
    real_sy: f64,
}

fn normalize(v: f64) -> f64 {
    (v + 0.25).floor() + 0.25
}

fn scale_to_1x_impl(t: Transform, x: i32, y: i32, width: i32, height: i32) -> Option<ScaleTo1x> {
    let (sx, sy, shx, shy) = (t.sx as f64, t.sy as f64, t.kx as f64, t.ky as f64);
    let rotated = shx != 0.0 || shy != 0.0 || sx <= 0.0 || sy <= 0.0;
    let (real_sx, real_sy) = if rotated { (sx.hypot(shx), sy.hypot(shy)) } else { (sx.abs(), sy.abs()) };
    if real_sx == 1.0 && real_sy == 1.0 {
        return None;
    }
    let px = (x as f64 * sx) + (y as f64 * shx) + t.tx as f64;
    let py = (y as f64 * sy) + (x as f64 * shy) + t.ty as f64;
    let nx = normalize(px);
    let ny = normalize(py);
    let nw = normalize(px + width as f64 * real_sx) - nx;
    let nh = normalize(py + height as f64 * real_sy) - ny;
    Some(ScaleTo1x { x: nx.floor() as i32, y: ny.floor() as i32, width: nw as i32, height: nh as i32, rotated, real_sx, real_sy })
}

/// Paints at scale factor 1x to avoid blurry/clipped edges at fractional scale factors.
pub fn paint_at_scale_1x<'a>(g: &mut Graphics2D<'a>, x: i32, y: i32, width: i32, height: i32, painter: &mut Painter<'_, 'a>) {
    let t = g.transform();
    let Some(r) = scale_to_1x_impl(t, x, y, width, height) else {
        painter(g, x, y, width, height, 1.0);
        return;
    };
    let t1x = if r.rotated {
        Transform::from_row(t.sx, t.ky, t.kx, t.sy, r.x as f32, r.y as f32).pre_scale((1.0 / r.real_sx) as f32, (1.0 / r.real_sy) as f32)
    } else {
        Transform::from_translate(r.x as f32, r.y as f32)
    };
    g.set_transform(t1x);
    painter(g, 0, 0, r.width, r.height, r.real_sx);
    g.set_transform(t);
}

/// Rectangle scaled to device pixels (like `HiDPIUtils.scaleTo1x`).
pub fn scale_to_1x(t: Transform, x: i32, y: i32, width: i32, height: i32) -> Rectangle {
    match scale_to_1x_impl(t, x, y, width, height) {
        Some(r) => Rectangle::new(r.x, r.y, r.width, r.height),
        None => Rectangle::new(x, y, width, height),
    }
}

/// System scale factor of a graphics context (`UIScale.getSystemScaleFactor(g)`).
pub fn system_scale_factor(g: &Graphics2D) -> f64 {
    let t = g.transform();
    if t.kx != 0.0 || t.ky != 0.0 {
        (t.sx as f64).hypot(t.kx as f64)
    } else {
        (t.sx as f64).abs()
    }
}
