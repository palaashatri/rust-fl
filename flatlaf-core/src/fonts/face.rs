//! Font face: metrics, hinting and rasterizing of glyphs.
//!
//! Java adjusts glyphs to the pixel grid with the instructions of the font (or automatically, if the font
//! has none). This also changes the advances of glyphs. To get the same text widths and glyph shapes,
//! the same is done here. Only fonts that are installed on macOS are not hinted.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use ab_glyph_rasterizer::{point, Point, Rasterizer};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, Engine, HintingInstance, HintingOptions, OutlinePen, SmoothMode, Target};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, GlyphId, MetadataProvider, Tag};

pub type FaceRef = Arc<Face>;

/// Parsed font face.
pub struct Face {
    key: usize,
    data: Arc<dyn AsRef<[u8]> + Send + Sync>,
    index: u32,
    /// glyphs of the first 256 chars
    latin: [u16; 256],
    /// whether the font contains instructions for hinting
    has_instructions: bool,
    /// not hinted and advances rounded to pixels in user space
    native: bool,
    location: skrifa::instance::Location,
    /// additional space between glyphs in em
    tracking: f32,
    /// font units per em
    em: f32,
    ascent: f32,
    descent: f32,
    leading: f32,
    shaper_font: OnceLock<Option<harfrust::Font>>,
}

/// How text is painted. Has an influence on hinting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum TextMode {
    Gray,
    /// subpixels are ordered horizontally or vertically
    Lcd { vertical: bool },
    Mono,
}

/// Rasterized glyph. The size of LCD glyphs is three times as large in one direction.
#[derive(Default)]
pub(crate) struct Coverage {
    /// location relative to the origin of the glyph (y axis points down)
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub data: Vec<u8>,
}

type Hinter = Option<Rc<HintingInstance>>;

thread_local! {
    /// face, glyph, size, mode
    static ADVANCES: RefCell<HashMap<(usize, u16, u32, TextMode), f32>> = RefCell::new(HashMap::new());
    static HINTERS: RefCell<HashMap<(usize, u32, TextMode), Hinter>> = RefCell::new(HashMap::new());
}

/// Font size in 1/64 pixels.
fn fixed_size(px: f32) -> u32 {
    (px * 64.0).round() as u32
}

impl Face {
    /// `system_weight` is the weight of the variable system font of macOS.
    pub(super) fn new(data: Arc<dyn AsRef<[u8]> + Send + Sync>, index: u32, native: bool, system_weight: Option<f32>) -> Option<Face> {
        static KEY: AtomicUsize = AtomicUsize::new(1);
        let bytes: &[u8] = (*data).as_ref();
        let font = FontRef::from_index(bytes, index).ok()?;
        let face = ttf_parser::Face::parse(bytes, index).ok()?;
        let em = f32::from(face.units_per_em());
        let charmap = font.charmap();
        let latin = std::array::from_fn(|c| charmap.map(c as u32).map_or(0, |g| g.to_u32() as u16));
        let length = |tag: &[u8; 4]| font.table_data(Tag::new(tag)).map_or(0, |d| d.len());
        // like FreeType, ignore the short program that is added to fonts without instructions; PostScript fonts are always hinted
        let has_instructions = length(b"glyf") == 0 || length(b"fpgm") > 0 || length(b"prep") > 7;
        let (location, tracking) = match system_weight {
            // Java creates this font with size 1 and scales it, which gives the smallest optical size and the widest tracking
            Some(weight) => (font.axes().location([("opsz", 1.0), ("wght", weight)]), widest_tracking(&font) / em),
            None => (Default::default(), 0.0),
        };
        Some(Face {
            key: KEY.fetch_add(1, Ordering::Relaxed),
            latin,
            has_instructions,
            native,
            location,
            tracking,
            em,
            ascent: f32::from(face.ascender()) / em,
            descent: -f32::from(face.descender()) / em,
            leading: f32::from(face.line_gap()) / em,
            shaper_font: OnceLock::new(),
            index,
            data: data.clone(),
        })
    }

    fn font(&self) -> Option<FontRef<'_>> {
        FontRef::from_index((*self.data).as_ref(), self.index).ok()
    }

    /// Identifies this face in caches.
    pub(crate) fn key(&self) -> usize {
        self.key
    }

    /// Full name of the font.
    pub fn name(&self) -> Option<String> {
        let names = ttf_parser::Face::parse((*self.data).as_ref(), self.index).ok()?.names();
        names.into_iter().filter(|n| n.name_id == ttf_parser::name_id::FULL_NAME).find_map(|n| n.to_string())
    }

    /// Whether advances are rounded to pixels before scaling to device pixels.
    pub(crate) fn is_rounded_in_user_space(&self) -> bool {
        self.native
    }

    /// Ascent, descent and leading in em.
    pub(crate) fn line_metrics(&self) -> (f32, f32, f32) {
        (self.ascent, self.descent, self.leading)
    }

    /// Index of the glyph for a char; 0 if the face does not have the char.
    pub(crate) fn glyph(&self, c: char) -> u16 {
        match self.latin.get(c as usize) {
            Some(g) => *g,
            None => self.font().and_then(|f| f.charmap().map(c)).map_or(0, |g| g.to_u32() as u16),
        }
    }

    pub fn has_glyph(&self, c: char) -> bool {
        self.glyph(c) != 0
    }

    /// Advance of a glyph as specified in the font, in font units.
    pub(crate) fn design_advance(&self, glyph: u16) -> Option<f32> {
        self.font()?.glyph_metrics(Size::unscaled(), LocationRef::default()).advance_width(glyph.into())
    }

    /// Advance of a glyph, rounded to pixels like Java does.
    pub(crate) fn advance(&self, glyph: u16, px: f32, mode: TextMode) -> f32 {
        let key = (self.key, glyph, fixed_size(px), mode);
        if let Some(a) = ADVANCES.with_borrow(|c| c.get(&key).copied()) {
            return a;
        }
        let a = self.compute_advance(glyph, px, mode).unwrap_or(0.0);
        ADVANCES.with_borrow_mut(|c| {
            if c.len() > 50_000 {
                c.clear();
            }
            c.insert(key, a);
        });
        a
    }

    fn compute_advance(&self, glyph: u16, px: f32, mode: TextMode) -> Option<f32> {
        let font = self.font()?;
        let hinted = || {
            struct NoPen;
            impl OutlinePen for NoPen {
                fn move_to(&mut self, _: f32, _: f32) {}
                fn line_to(&mut self, _: f32, _: f32) {}
                fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) {}
                fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {}
                fn close(&mut self) {}
            }
            let hinter = self.hinter(&font, px, mode)?;
            font.outline_glyphs().get(glyph.into())?.draw(DrawSettings::hinted(&hinter, false), &mut NoPen).ok()?.advance_width
        };
        let advance = match hinted() {
            Some(a) => a,
            None => (font.glyph_metrics(Size::unscaled(), &self.location).advance_width(glyph.into())? / self.em + self.tracking) * px,
        };
        // first to 1/64 pixel, like FreeType
        let advance = if self.native { advance } else { (advance * 64.0).round() / 64.0 };
        Some((advance + 0.5).floor())
    }

    fn hinter(&self, font: &FontRef, px: f32, mode: TextMode) -> Hinter {
        if self.native {
            return None;
        }
        // instructions of the font give the same result for all modes
        let mode = if self.has_instructions { TextMode::Mono } else { mode };
        let key = (self.key, fixed_size(px), mode);
        if let Some(h) = HINTERS.with_borrow(|c| c.get(&key).cloned()) {
            return h;
        }
        let (engine, target) = if self.has_instructions {
            // Java uses version 35 of the TrueType interpreter, which also hints horizontally
            (Engine::Interpreter, Target::Mono)
        } else {
            let target = match mode {
                TextMode::Gray => SmoothMode::Normal.into(),
                TextMode::Lcd { vertical: false } => SmoothMode::Lcd.into(),
                TextMode::Lcd { vertical: true } => SmoothMode::VerticalLcd.into(),
                TextMode::Mono => Target::Mono,
            };
            (Engine::Auto(None), target)
        };
        let size = Size::new(key.1 as f32 / 64.0);
        let hinter = HintingInstance::new(&font.outline_glyphs(), size, &self.location, HintingOptions { engine, target }).ok().map(Rc::new);
        HINTERS.with_borrow_mut(|c| {
            if c.len() > 200 {
                c.clear();
            }
            c.insert(key, hinter.clone());
        });
        hinter
    }

    /// Rasterizes a hinted glyph.
    pub(crate) fn rasterize(&self, glyph: u16, px: f32, mode: TextMode) -> Coverage {
        let (sx, sy) = match mode {
            TextMode::Lcd { vertical: false } => (3.0, 1.0),
            TextMode::Lcd { vertical: true } => (1.0, 3.0),
            _ => (1.0, 1.0),
        };
        let mut pen = Segments { sx, sy: -sy, ..Default::default() };
        let draw = |pen: &mut Segments| {
            let font = self.font()?;
            let outline = font.outline_glyphs().get(glyph.into())?;
            match self.hinter(&font, px, mode) {
                Some(h) => outline.draw(DrawSettings::hinted(&h, false), pen).ok(),
                None => outline.draw(DrawSettings::unhinted(Size::new(px), &self.location), pen).ok(),
            }
        };
        if draw(&mut pen).is_none() {
            return Coverage::default();
        }
        pen.rasterize(mode == TextMode::Mono)
    }

    /// Passes the outline of a glyph to the pen, in pixels (y axis points up).
    pub(crate) fn outline(&self, glyph: u16, px: f32, pen: &mut impl OutlinePen) {
        if let Some(outline) = self.font().and_then(|f| f.outline_glyphs().get(GlyphId::from(glyph))) {
            // an outline that can not be drawn stays empty
            let _ = outline.draw(DrawSettings::unhinted(Size::new(px), &self.location), pen);
        }
    }

    /// Font for shaping complex text (Arabic, Hebrew, Indic, Thai, ...).
    pub(crate) fn shaper_font(&self) -> Option<&harfrust::Font> {
        self.shaper_font.get_or_init(|| harfrust::Font::new((*self.data).as_ref().to_vec(), self.index)).as_ref()
    }
}

/// Tracking for the smallest font size, in font units.
fn widest_tracking(font: &FontRef) -> f32 {
    let value = || {
        let trak = font.trak().ok()?;
        let horizontal = trak.horiz()?.ok()?;
        let normal = horizontal.track_table().iter().find(|t| t.track().to_f32() == 0.0)?;
        let values = normal.per_size_values(trak.offset_data(), horizontal.n_sizes())?;
        values.first().map(|v| f32::from(v.get()))
    };
    value().unwrap_or(0.0)
}

/// Collects the lines of an outline, in pixels (y axis points down).
#[derive(Default)]
struct Segments {
    sx: f32,
    sy: f32,
    lines: Vec<[Point; 2]>,
    start: Point,
    last: Point,
}

impl Segments {
    fn map(&self, x: f32, y: f32) -> Point {
        point(x * self.sx, y * self.sy)
    }

    fn add_line(&mut self, p: Point) {
        self.lines.push([self.last, p]);
        self.last = p;
    }

    fn rasterize(self, mono: bool) -> Coverage {
        if self.lines.is_empty() {
            return Coverage::default();
        }
        let min = |f: fn(&Point) -> f32| self.lines.iter().flatten().map(f).fold(f32::MAX, f32::min).floor();
        let max = |f: fn(&Point) -> f32| self.lines.iter().flatten().map(f).fold(f32::MIN, f32::max).ceil();
        let (left, top) = (min(|p| p.x), min(|p| p.y));
        let (width, height) = ((max(|p| p.x) - left) as usize, (max(|p| p.y) - top) as usize);
        let lines = self.lines.iter().map(|l| l.map(|p| p - point(left, top)));
        let mut data = vec![0; width * height];
        if mono {
            fill_pixel_centers(&lines.collect::<Vec<_>>(), width, height, &mut data);
        } else {
            let mut r = Rasterizer::new(width, height);
            lines.for_each(|l| r.draw_line(l[0], l[1]));
            r.for_each_pixel(|i, a| data[i] = (a * 256.0).min(255.0) as u8);
        }
        Coverage { left: left as i32, top: top as i32, width: width as i32, height: height as i32, data }
    }
}

/// Fills the pixels whose centers are inside of the outline.
/// Where a part of the outline is too thin to contain a center, the nearest pixel is filled.
fn fill_pixel_centers(lines: &[[Point; 2]], width: usize, height: usize, data: &mut [u8]) {
    // spans along the x axis, then spans along the y axis for thin horizontal parts
    for vertical in [false, true] {
        let (rows, columns) = if vertical { (width, height) } else { (height, width) };
        for row in 0..rows {
            let center = row as f32 + 0.5;
            let mut crossings: Vec<(f32, i32)> = Vec::new();
            for [a, b] in lines {
                let ((ax, ay), (bx, by)) = if vertical { ((a.y, a.x), (b.y, b.x)) } else { ((a.x, a.y), (b.x, b.y)) };
                if (ay <= center) != (by <= center) {
                    crossings.push((ax + (bx - ax) * (center - ay) / (by - ay), if ay < by { 1 } else { -1 }));
                }
            }
            crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut winding, mut start) = (0, 0.0);
            for (x, direction) in crossings {
                if winding == 0 {
                    start = x;
                }
                winding += direction;
                if winding != 0 {
                    continue;
                }
                let index = |column: usize| if vertical { column * width + row } else { row * width + column };
                let (first, end) = ((start - 0.5).ceil().max(0.0) as usize, ((x - 0.5).floor() + 1.0).max(0.0) as usize);
                if first >= end {
                    let near = |column: usize| column < columns && data[index(column)] != 0;
                    if !near(first) && !(first > 0 && near(first - 1)) {
                        data[index((((start + x) / 2.0) as usize).min(columns - 1))] = 255;
                    }
                } else if !vertical {
                    (first..end.min(columns)).for_each(|column| data[index(column)] = 255);
                }
            }
        }
    }
}

impl OutlinePen for Segments {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start = self.map(x, y);
        self.last = self.start;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.add_line(self.map(x, y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (p0, p1, p2) = (self.last, self.map(x1, y1), self.map(x, y));
        // each bisection reduces the deviation from the curve to a quarter
        let mut deviation = (p0.x - 2.0 * p1.x + p2.x).abs().max((p0.y - 2.0 * p1.y + p2.y).abs());
        let mut count = 1;
        while deviation > 0.25 {
            deviation /= 4.0;
            count *= 2;
        }
        for i in 1..=count {
            let t = i as f32 / count as f32;
            let u = 1.0 - t;
            let at = |a: f32, b: f32, c: f32| u * u * a + 2.0 * u * t * b + t * t * c;
            self.add_line(if i == count { p2 } else { point(at(p0.x, p1.x, p2.x), at(p0.y, p1.y, p2.y)) });
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let mut curves = vec![[self.last, self.map(x1, y1), self.map(x2, y2), self.map(x, y)]];
        while let Some([a, b, c, d]) = curves.pop() {
            // distance of the control points from the points that divide the line into three parts
            let far = |a: f32, b: f32, c: f32, d: f32| (2.0 * a - 3.0 * b + d).abs() > 0.5 || (a - 3.0 * c + 2.0 * d).abs() > 0.5;
            if curves.len() < 16 && (far(a.x, b.x, c.x, d.x) || far(a.y, b.y, c.y, d.y)) {
                let mid = |a: Point, b: Point| point((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                let (ab, bc, cd) = (mid(a, b), mid(b, c), mid(c, d));
                let (abc, bcd) = (mid(ab, bc), mid(bc, cd));
                let m = mid(abc, bcd);
                curves.extend([[m, bcd, cd, d], [a, ab, abc, m]]);
            } else {
                self.add_line(d);
            }
        }
    }
    fn close(&mut self) {
        if self.last != self.start {
            self.add_line(self.start);
        }
    }
}
