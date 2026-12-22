//! Text measuring and rendering (replaces `java.awt.FontMetrics` and the
//! glyph rendering of `Graphics2D.drawString`).
//!
//! Metrics follow Java's `sun.font.FontDesignMetrics` integer rounding so
//! that layout code ported from Swing gives the same sizes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use tiny_skia::{Mask, Pixmap, Transform};

use crate::fonts::{self, FaceRef};
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::RectF;

/// Font metrics (port of `java.awt.FontMetrics`).
#[derive(Clone)]
pub struct FontMetrics {
    font: Font,
    face: Option<FaceRef>,
    px: f32,
    ascent_f: f32,
    descent_f: f32,
    leading_f: f32,
}

const ROUNDING_UP: f32 = 0.95;

impl FontMetrics {
    pub fn new(font: &Font) -> FontMetrics {
        let face = fonts::face_for(font);
        let px = font.size2d();
        let (a, d, l) = match face.as_ref().and_then(|f| f.horizontal_line_metrics(px)) {
            Some(m) => (m.ascent, -m.descent, m.line_gap),
            None => (px * 0.8, px * 0.2, 0.0),
        };
        FontMetrics { font: font.clone(), face, px, ascent_f: a, descent_f: d, leading_f: l }
    }

    pub fn font(&self) -> &Font {
        &self.font
    }
    pub fn ascent(&self) -> i32 {
        (ROUNDING_UP + self.ascent_f) as i32
    }
    pub fn descent(&self) -> i32 {
        (ROUNDING_UP + self.descent_f) as i32
    }
    pub fn leading(&self) -> i32 {
        (ROUNDING_UP + self.descent_f + self.leading_f) as i32 - (ROUNDING_UP + self.descent_f) as i32
    }
    pub fn height(&self) -> i32 {
        self.ascent() + self.descent() + self.leading()
    }
    pub fn max_ascent(&self) -> i32 {
        self.ascent()
    }
    pub fn max_descent(&self) -> i32 {
        self.descent()
    }
    pub fn ascent_f(&self) -> f32 {
        self.ascent_f
    }
    pub fn descent_f(&self) -> f32 {
        self.descent_f
    }

    /// Advance of a char (rounded like Java without fractional metrics).
    pub fn char_width(&self, c: char) -> i32 {
        round_advance(self.char_advance(c)) as i32
    }

    fn char_advance(&self, c: char) -> f32 {
        match glyph_face(self.face.as_ref(), c) {
            Some(f) => f.metrics(c, self.px).advance_width,
            None => 0.0,
        }
    }

    /// Width of a string in pixels.
    pub fn string_width(&self, s: &str) -> i32 {
        self.string_width_f(s).round() as i32
    }

    /// Fractional width of a string (glyph advances rounded like Java).
    pub fn string_width_f(&self, s: &str) -> f32 {
        layout(self.face.as_ref(), s, self.px).last().map(|g| g.x + g.advance).unwrap_or(0.0)
    }

    pub fn chars_width(&self, chars: &[char]) -> i32 {
        let s: String = chars.iter().collect();
        self.string_width(&s)
    }

    /// Bounds of a string relative to the baseline (like `getStringBounds`).
    pub fn string_bounds(&self, s: &str) -> RectF {
        RectF::new(0.0, -self.ascent() as f32, self.string_width_f(s), self.height() as f32)
    }

    /// Returns the char index at the given x position (for caret placement).
    pub fn index_at(&self, s: &str, x: f32) -> usize {
        let glyphs = layout(self.face.as_ref(), s, self.px);
        for (i, g) in glyphs.iter().enumerate() {
            if x < g.x + g.advance / 2.0 {
                return i;
            }
        }
        glyphs.len()
    }

    /// X positions of each char boundary (len = chars + 1).
    pub fn char_positions(&self, s: &str) -> Vec<f32> {
        let glyphs = layout(self.face.as_ref(), s, self.px);
        let mut v: Vec<f32> = glyphs.iter().map(|g| g.x).collect();
        v.push(glyphs.last().map(|g| g.x + g.advance).unwrap_or(0.0));
        v
    }
}

/// Rounds a glyph advance to pixels (first to 1/64 pixel, like FreeType).
fn round_advance(a: f32) -> f32 {
    ((a * 64.0).round() / 64.0 + 0.5).floor()
}

struct LayoutGlyph {
    c: char,
    x: f32,
    advance: f32,
    face: Option<FaceRef>,
}

fn glyph_face(face: Option<&FaceRef>, c: char) -> Option<FaceRef> {
    if let Some(f) = face {
        if f.has_glyph(c) || c.is_control() {
            return Some(f.clone());
        }
    }
    for f in fonts::fallback_faces() {
        if f.has_glyph(c) {
            return Some(f);
        }
    }
    face.cloned()
}

fn layout(face: Option<&FaceRef>, s: &str, px: f32) -> Vec<LayoutGlyph> {
    let mut v = Vec::with_capacity(s.len());
    let mut x = 0.0f32;
    let mut prev: Option<(char, Option<FaceRef>)> = None;
    for c in s.chars() {
        let gf = glyph_face(face, c);
        if let (Some((pc, Some(pf))), Some(cf)) = (&prev, &gf) {
            if Arc::ptr_eq(pf, cf) {
                if let Some(k) = cf.horizontal_kern(*pc, c, px) {
                    x += k;
                }
            }
        }
        let advance = match &gf {
            Some(f) if c != '\t' && !c.is_control() => round_advance(f.metrics(c, px).advance_width),
            _ => 0.0,
        };
        v.push(LayoutGlyph { c, x, advance, face: gf.clone() });
        x += advance;
        prev = Some((c, gf));
    }
    v
}

//---- glyph cache ----

type GlyphKey = (usize, char, u32);

thread_local! {
    static GLYPH_CACHE: RefCell<HashMap<GlyphKey, Arc<(fontdue::Metrics, Vec<u8>)>>> = RefCell::new(HashMap::new());
}

fn rasterize(face: &FaceRef, c: char, px: f32) -> Arc<(fontdue::Metrics, Vec<u8>)> {
    let key = (Arc::as_ptr(face) as usize, c, (px * 64.0).round() as u32);
    GLYPH_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(g) = cache.get(&key) {
            return g.clone();
        }
        if cache.len() > 8192 {
            cache.clear();
        }
        let g = Arc::new(face.rasterize(c, px));
        cache.insert(key, g.clone());
        g
    })
}

/// Horizontal shift per vertical pixel of synthesized italic glyphs (like FreeType).
const SLANT: f32 = 0.2126;

/// Draws a string; `(x, y)` is the baseline start in user space.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_string(pixmap: &mut Pixmap, font: &Font, s: &str, x: f32, y: f32, color: Color, t: Transform, clip: Option<super::DeviceRect>, mask: Option<&Mask>, aa: bool) {
    if s.is_empty() || color.a == 0 {
        return;
    }
    let (face, synthetic) = fonts::styled_face(font.family(), font.style()).map_or((None, 0), |f| (Some(f.0), f.1));
    let user_px = font.size2d();
    let scale = (t.sx * t.sx + t.ky * t.ky).sqrt().max(0.01);
    let dev_px = user_px * scale;
    // rotation without scaling
    let slanted = synthetic & Font::ITALIC != 0;
    let rotated = t.kx != 0.0 || t.ky != 0.0 || slanted;
    let (r00, mut r01, r10, mut r11) = (t.sx / scale, t.kx / scale, t.ky / scale, t.sy / scale);
    if slanted {
        (r01, r11) = (r01 - r00 * SLANT, r11 - r10 * SLANT);
    }
    // inverse matrix
    let det = r00 * r11 - r01 * r10;
    let (i00, i01, i10, i11) = (r11 / det, -r01 / det, -r10 / det, r00 / det);
    let embolden = if synthetic & Font::BOLD != 0 { ((dev_px / 24.0).round() as i32).max(1) } else { 0 };
    // like Java, round glyph advances to device pixels
    let glyphs = layout(face.as_ref(), s, dev_px);
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let clip = clip.unwrap_or(super::DeviceRect { x1: 0, y1: 0, x2: pw, y2: ph });
    let clip = clip.intersect(super::DeviceRect { x1: 0, y1: 0, x2: pw, y2: ph });
    let (cr, cg, cb, ca) = (color.r as u32, color.g as u32, color.b as u32, color.a as u32);
    let mask_data = mask.map(|m| (m.data(), m.width() as i32));
    let pixels = pixmap.pixels_mut();
    for g in &glyphs {
        let Some(f) = &g.face else { continue };
        if g.c.is_whitespace() || g.c.is_control() {
            continue;
        }
        let r = rasterize(f, g.c, dev_px);
        let (m, bitmap) = (&r.0, &r.1);
        if m.width == 0 || m.height == 0 {
            continue;
        }
        let mut p = tiny_skia::Point::from_xy(x + g.x / scale, y);
        t.map_point(&mut p);
        let (ox, oy) = (p.x.round() as i32, p.y.round() as i32);
        let (bw, bh) = (m.width as i32, m.height as i32);
        // location of the bitmap relative to the glyph origin
        let (left, top) = (m.xmin, -(m.ymin + bh));
        let pixel = |x: i32, y: i32| if x < 0 || y < 0 || x >= bw || y >= bh { 0 } else { bitmap[(y * bw + x) as usize] as u32 };
        let coverage = |x: i32, y: i32| (0..=embolden).map(|i| pixel(x - i, y)).max().unwrap_or(0);
        // bounds of the (rotated) bitmap
        let (mut x1, mut y1, mut x2, mut y2) = (left, top, left + bw + embolden, top + bh);
        if rotated {
            let pts = [(x1, y1), (x2, y1), (x1, y2), (x2, y2)].map(|(x, y)| (x as f32 * r00 + y as f32 * r01, x as f32 * r10 + y as f32 * r11));
            let min = |f: fn(&(f32, f32)) -> f32| pts.iter().map(f).fold(f32::MAX, f32::min);
            let max = |f: fn(&(f32, f32)) -> f32| pts.iter().map(f).fold(f32::MIN, f32::max);
            (x1, y1) = ((min(|p| p.0) + 0.001).floor() as i32, (min(|p| p.1) + 0.001).floor() as i32);
            (x2, y2) = ((max(|p| p.0) - 0.001).ceil() as i32, (max(|p| p.1) - 0.001).ceil() as i32);
        }
        for gy in y1..y2 {
            let dy = oy + gy;
            if dy < clip.y1 || dy >= clip.y2 {
                continue;
            }
            for gx in x1..x2 {
                let dx = ox + gx;
                if dx < clip.x1 || dx >= clip.x2 {
                    continue;
                }
                let mut cov = if rotated {
                    // rotate back and interpolate
                    let (cx, cy) = (gx as f32 + 0.5, gy as f32 + 0.5);
                    let sx = cx * i00 + cy * i01 - left as f32 - 0.5;
                    let sy = cx * i10 + cy * i11 - top as f32 - 0.5;
                    let (ix, iy) = ((sx + 0.001).floor(), (sy + 0.001).floor());
                    let (fx, fy) = ((sx - ix).clamp(0.0, 1.0), (sy - iy).clamp(0.0, 1.0));
                    let (ix, iy) = (ix as i32, iy as i32);
                    let c = |x: i32, y: i32| coverage(x, y) as f32;
                    let row = |y: i32| c(ix, y) * (1.0 - fx) + c(ix + 1, y) * fx;
                    (row(iy) * (1.0 - fy) + row(iy + 1) * fy).round() as u32
                } else {
                    coverage(gx - left, gy - top)
                };
                if !aa {
                    cov = if cov >= 128 { 255 } else { 0 };
                }
                if let Some((md, mw)) = mask_data {
                    cov = cov * md[(dy * mw + dx) as usize] as u32 / 255;
                }
                if cov == 0 {
                    continue;
                }
                let a = ca * cov / 255;
                if a == 0 {
                    continue;
                }
                let idx = (dy * pw + dx) as usize;
                let dst = pixels[idx];
                let inv = 255 - a;
                let blend = |s: u32, d: u8| -> u8 { ((s * a + d as u32 * inv + 127) / 255).min(255) as u8 };
                let na = (a + (dst.alpha() as u32 * inv + 127) / 255).min(255) as u8;
                let nr = blend(cr, dst.red()).min(na);
                let ng = blend(cg, dst.green()).min(na);
                let nb = blend(cb, dst.blue()).min(na);
                if let Some(c) = tiny_skia::PremultipliedColorU8::from_rgba(nr, ng, nb, na) {
                    pixels[idx] = c;
                }
            }
        }
    }
}
