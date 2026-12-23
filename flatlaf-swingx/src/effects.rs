//! Effects for the shapes of painters (`org.jdesktop.swingx.painter.effects`).

use flatlaf::graphics::{Graphics2D, Path2D, Shape, Stroke};
use flatlaf::Color;

use crate::paint_utils::interpolate;

/// Paints a decoration of a shape, such as a shadow (`AreaEffect`).
pub trait AreaEffect {
    fn apply(&self, g: &mut Graphics2D, shape: &Shape, width: i32, height: i32);
}

/// Which side of the outline is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Outside,
    Inside,
    Both,
}

fn with_side(g: &mut Graphics2D, shape: &Shape, side: Side, margin: f32, f: impl FnOnce(&mut Graphics2D)) {
    g.save();
    match side {
        Side::Inside => g.clip(shape),
        Side::Outside => {
            let b = shape.bounds();
            let mut p = Path2D::even_odd();
            p.append_rect(b.x - margin, b.y - margin, b.width + 2.0 * margin, b.height + 2.0 * margin);
            p.append(shape);
            g.clip(&p.into());
        }
        Side::Both => {}
    }
    f(g);
    g.restore();
}

/// Strokes the outline several times with increasing width, which gives a soft line
/// (`AbstractAreaEffect` with its subclasses for shadows and glow).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathEffect {
    pub color: Color,
    pub steps: i32,
    pub width: i32,
    pub side: Side,
    pub offset: (f32, f32),
    /// Fills the shape too, if [`PathEffect::side`] is not [`Side::Inside`].
    pub fill: bool,
}

impl PathEffect {
    /// Shadow below the shape (`ShadowPathEffect`).
    pub fn shadow() -> PathEffect {
        PathEffect { color: Color::BLACK, steps: 10, width: 8, side: Side::Outside, offset: (3.0, 3.0), fill: true }
    }
    /// Shadow in the shape, as if it was a hole (`InnerShadowPathEffect`).
    pub fn inner_shadow() -> PathEffect {
        PathEffect { side: Side::Inside, offset: (2.0, 2.0), ..PathEffect::shadow() }
    }
    /// Light around the shape (`GlowPathEffect`).
    pub fn glow() -> PathEffect {
        PathEffect { color: Color::WHITE, steps: 10, width: 10, side: Side::Outside, offset: (0.0, 0.0), fill: false }
    }
    /// Light at the inner side of the outline (`InnerGlowPathEffect`).
    pub fn inner_glow() -> PathEffect {
        PathEffect { side: Side::Inside, ..PathEffect::glow() }
    }
}

impl AreaEffect for PathEffect {
    fn apply(&self, g: &mut Graphics2D, shape: &Shape, _w: i32, _h: i32) {
        let margin = self.width as f32 + self.offset.0.abs().max(self.offset.1.abs()) + 2.0;
        with_side(g, shape, self.side, margin, |g| {
            g.translate(self.offset.0, self.offset.1);
            g.set_color(self.color);
            if self.fill && self.side != Side::Inside {
                g.fill(shape);
            }
            g.set_alpha(g.alpha() / self.steps.max(1) as f32);
            for i in 1..self.steps {
                g.set_stroke(Stroke::new(i as f32 * self.width as f32 / self.steps as f32));
                g.draw(shape);
            }
        });
    }
}

/// Paints a line with a gradient around the shape (`NeonBorderEffect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NeonBorderEffect {
    pub edge_color: Color,
    pub center_color: Color,
    pub width: i32,
    pub side: Side,
}

impl Default for NeonBorderEffect {
    fn default() -> NeonBorderEffect {
        NeonBorderEffect { edge_color: Color::from_rgb_u32(0x00ff00), center_color: Color::WHITE, width: 10, side: Side::Outside }
    }
}

impl AreaEffect for NeonBorderEffect {
    fn apply(&self, g: &mut Graphics2D, shape: &Shape, _w: i32, _h: i32) {
        with_side(g, shape, self.side, self.width as f32 + 2.0, |g| {
            let half = self.width as f32 / 2.0;
            for i in 0..self.width {
                let t = if i as f32 <= half { i as f32 } else { (self.width - i) as f32 } / half;
                g.set_color(interpolate(self.edge_color, self.center_color, t));
                g.set_stroke(Stroke::new((self.width + 1 - i) as f32));
                g.draw(shape);
            }
        });
    }
}
