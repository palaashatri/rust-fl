//! Text measuring and rendering (replaces `java.awt.FontMetrics` and the
//! glyph rendering of `Graphics2D.drawString`).
//!
//! Metrics follow Java's `sun.font.FontDesignMetrics` integer rounding so
//! that layout code ported from Swing gives the same sizes.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use tiny_skia::{Mask, Pixmap, Transform};

use super::shape::Path2D;
use crate::fonts::{self, Coverage, FaceRef, TextMode};
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::RectF;

/// Font metrics (port of `java.awt.FontMetrics`).
#[derive(Clone)]
pub struct FontMetrics {
    font: Font,
    face: Option<FaceRef>,
    px: f32,
    /// device pixels per pixel in user space
    scale: f32,
    synthetic_bold: bool,
    mode: TextMode,
    ascent_f: f32,
    descent_f: f32,
    leading_f: f32,
}

const ROUNDING_UP: f32 = 0.95;

thread_local! {
    static DEVICE_SCALE: Cell<f32> = const { Cell::new(1.0) };
}

/// Scale factor of the screen for which [`FontMetrics::new`] measures text.
pub fn device_scale() -> f32 {
    DEVICE_SCALE.get()
}
/// Changes the scale factor of the screen for which text is measured (used by the windowing layer).
///
/// Glyph advances are rounded to device pixels when painting. To get the same widths when doing layout,
/// it is necessary to know the scale factor (like the transform in Java's `FontRenderContext`).
pub fn set_device_scale(scale: f32) {
    DEVICE_SCALE.set(if scale > 0.0 { scale } else { 1.0 });
}

impl FontMetrics {
    pub fn new(font: &Font) -> FontMetrics {
        FontMetrics::with_scale(font, device_scale())
    }

    /// Font metrics for painting with the given scale factor.
    pub fn with_scale(font: &Font, scale: f32) -> FontMetrics {
        FontMetrics::with_antialiasing(font, scale, default_text_hints().antialiasing)
    }

    /// Font metrics for painting with the given scale factor and antialiasing.
    /// The widths of some fonts depend on antialiasing.
    pub fn with_antialiasing(font: &Font, scale: f32, antialiasing: TextAntialiasing) -> FontMetrics {
        let (face, synthetic) = fonts::styled_face(font.family(), font.style()).map_or((None, 0), |f| (Some(f.0), f.1));
        let px = font.size2d();
        let (a, d, l) = face.as_ref().map_or((0.8, 0.2, 0.0), |f| f.line_metrics());
        FontMetrics { font: font.clone(), face, px, scale, synthetic_bold: synthetic & Font::BOLD != 0, mode: antialiasing.mode(), ascent_f: a * px, descent_f: d * px, leading_f: l * px }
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
        let size = self.text_size();
        glyph_face(self.face.as_ref(), c).map_or(0, |f| (size.advance(&f, f.glyph(c)) / self.scale).round() as i32)
    }

    /// Text layout in device pixels.
    fn layout(&self, s: &str) -> Rc<Layout> {
        layout(self.face.as_ref(), s, self.text_size(), None)
    }

    fn text_size(&self) -> TextSize {
        TextSize { px: self.px, scale: self.scale, synthetic_bold: self.synthetic_bold, mode: self.mode }
    }

    /// Width of a string in pixels.
    pub fn string_width(&self, s: &str) -> i32 {
        let w = self.string_width_f(s);
        // do not truncate text on scaled screens
        (if self.scale == 1.0 { w.round() } else { (w - 0.01).ceil() }) as i32
    }

    /// Fractional width of a string (glyph advances rounded like Java).
    pub fn string_width_f(&self, s: &str) -> f32 {
        self.layout(s).width / self.scale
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
        let l = self.layout(s);
        let x = x * self.scale;
        for (i, c) in l.chars.iter().enumerate() {
            if x >= c.x && x < c.x + c.advance {
                return if (x < c.x + c.advance / 2.0) != c.rtl { i } else { i + 1 };
            }
        }
        if x < 0.0 {
            0
        } else {
            l.chars.len()
        }
    }

    /// Bounds (x and width) of a char in a string.
    pub fn char_bounds(&self, s: &str, index: usize) -> Option<(f32, f32)> {
        self.layout(s).chars.get(index).map(|c| (c.x / self.scale, c.advance / self.scale))
    }

    /// Sum of the advances before each char boundary (len = chars + 1).
    /// This is the x position of the boundaries for left-to-right text.
    pub fn char_positions(&self, s: &str) -> Vec<f32> {
        let l = self.layout(s);
        if l.simple {
            return l.chars.iter().map(|c| c.x).chain([l.width]).map(|x| x / self.scale).collect();
        }
        let mut x = 0.0;
        let mut v = vec![0.0];
        for c in &l.chars {
            x += c.advance / self.scale;
            v.push(x);
        }
        v
    }
}

/// Font size and other properties that have an influence on the advances of glyphs.
#[derive(Clone, Copy)]
struct TextSize {
    /// font size in user space
    px: f32,
    /// device pixels per pixel in user space
    scale: f32,
    /// whether the face is not bold, but should be
    synthetic_bold: bool,
    mode: TextMode,
}

impl TextSize {
    /// Font size in device pixels.
    fn device_px(self) -> f32 {
        self.px * self.scale
    }

    /// Advance in device pixels, rounded like Java does.
    fn advance(self, face: &FaceRef, glyph: u16) -> f32 {
        if face.is_rounded_in_user_space() {
            face.advance(glyph, self.px, self.mode) * self.scale
        } else {
            let advance = face.advance(glyph, self.device_px(), self.mode);
            let is_space = glyph == face.glyph(' ') || glyph == face.glyph('\u{a0}');
            if self.synthetic_bold && advance > 0.0 && !is_space { advance + self.device_px() / 32.0 } else { advance }
        }
    }
}

struct LayoutGlyph {
    /// index in the face
    id: u16,
    x: f32,
    /// offset upwards from the baseline
    dy: f32,
    face: FaceRef,
}

/// Location of a char.
struct LayoutChar {
    x: f32,
    advance: f32,
    rtl: bool,
}

struct Layout {
    glyphs: Vec<LayoutGlyph>,
    /// chars in logical order
    chars: Vec<LayoutChar>,
    width: f32,
    simple: bool,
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
    fonts::face_with_char(c).or_else(|| face.cloned())
}

/// Whether a char needs shaping or bidirectional layout.
pub fn is_complex_char(c: char) -> bool {
    matches!(c as u32,
        0x300..=0x36f | 0x590..=0x8ff | 0x900..=0xdff | 0xe00..=0xfff | 0x1000..=0x109f | 0x1100..=0x11ff | 0x1780..=0x17ff
        | 0x200c..=0x200f | 0x202a..=0x202e | 0x2066..=0x206f | 0xfb1d..=0xfdff | 0xfe00..=0xfe0f | 0xfe20..=0xfe2f | 0xfe70..=0xfefc | 0x10800..=0x10fff | 0x11000..=0x11fff | 0x1e800..=0x1efff)
}

/// Lays out text. `rtl` is the base direction; `None` uses the direction of the first
/// char with a strong direction.
fn layout(face: Option<&FaceRef>, s: &str, size: TextSize, rtl: Option<bool>) -> Rc<Layout> {
    if rtl != Some(true) && !s.chars().any(is_complex_char) {
        return Rc::new(simple_layout(face, s, size));
    }
    type Key = (usize, [u32; 2], bool, TextMode, Option<bool>, String);
    thread_local! {
        static CACHE: RefCell<HashMap<Key, Rc<Layout>>> = RefCell::new(HashMap::new());
    }
    let key = (face.map_or(0, |f| f.key()), [size.px, size.scale].map(f32::to_bits), size.synthetic_bold, size.mode, rtl, s.to_string());
    if let Some(l) = CACHE.with_borrow(|c| c.get(&key).cloned()) {
        return l;
    }
    let l = Rc::new(complex_layout(face, s, size, rtl));
    CACHE.with_borrow_mut(|c| {
        if c.len() > 1000 {
            c.clear();
        }
        c.insert(key, l.clone());
    });
    l
}

fn simple_layout(face: Option<&FaceRef>, s: &str, size: TextSize) -> Layout {
    let mut l = Layout { glyphs: Vec::with_capacity(s.len()), chars: Vec::with_capacity(s.len()), width: 0.0, simple: true };
    let mut x = 0.0f32;
    // no kerning (like Java)
    for c in s.chars() {
        let gf = glyph_face(face, c);
        let mut advance = 0.0;
        if let Some(f) = gf.filter(|_| !c.is_control()) {
            let id = f.glyph(c);
            advance = size.advance(&f, id);
            if !c.is_whitespace() {
                l.glyphs.push(LayoutGlyph { id, x, dy: 0.0, face: f });
            }
        }
        l.chars.push(LayoutChar { x, advance, rtl: false });
        x += advance;
    }
    l.width = x;
    l
}

fn complex_layout(face: Option<&FaceRef>, s: &str, size: TextSize, rtl: Option<bool>) -> Layout {
    let chars: Vec<char> = s.chars().collect();
    let mut l = Layout { glyphs: Vec::new(), chars: chars.iter().map(|_| LayoutChar { x: 0.0, advance: 0.0, rtl: false }).collect(), width: 0.0, simple: false };
    // use the face of the base char for marks if possible
    let mut faces: Vec<Option<FaceRef>> = Vec::with_capacity(chars.len());
    for &c in &chars {
        let same = |f: &FaceRef| (c.is_whitespace() || is_mark_or_joiner(c)) && (f.has_glyph(c) || is_joiner(c));
        let f = faces.last().cloned().flatten().filter(same).or_else(|| glyph_face(face, c));
        faces.push(f);
    }
    let runs = match Bidi::new(&chars, rtl) {
        Some(b) => b.visual_runs(0..chars.len()),
        None => vec![BidiRun { start: 0, end: chars.len(), rtl: false }],
    };
    let mut x = 0.0f32;
    for run in runs {
        // split into runs with same face and script
        let mut parts: Vec<(usize, usize)> = Vec::new();
        let mut script = None;
        for i in run.start..run.end {
            let sc = Some(harfrust::unicode::script(chars[i] as u32)).filter(|s| !is_common_script(*s));
            let same_face = i > run.start && faces[i].as_ref().map(Arc::as_ptr) == faces[i - 1].as_ref().map(Arc::as_ptr);
            let same_script = sc.is_none() || script.is_none() || sc == script;
            match parts.last_mut() {
                Some(p) if same_face && same_script => p.1 = i + 1,
                _ => {
                    parts.push((i, i + 1));
                    script = None;
                }
            }
            script = sc.or(script);
        }
        if run.rtl {
            parts.reverse();
        }
        for (a, b) in parts {
            x = shape_run(&chars, a, b, run.rtl, &faces[a], size, x, &mut l);
        }
    }
    l.width = x;
    l
}

fn is_joiner(c: char) -> bool {
    matches!(c as u32, 0x200c..=0x200f | 0x202a..=0x202e | 0x2066..=0x206f | 0xfe00..=0xfe0f)
}

fn is_mark_or_joiner(c: char) -> bool {
    is_joiner(c) || unicode_bidi::bidi_class(c) == unicode_bidi::BidiClass::NSM
}

fn is_common_script(s: harfrust::Script) -> bool {
    s == harfrust::Script::COMMON || s == harfrust::Script::INHERITED || s == harfrust::Script::UNKNOWN
}

/// Shapes `chars[a..b]`, which have the same direction, script and face.
#[allow(clippy::too_many_arguments)]
fn shape_run(chars: &[char], a: usize, b: usize, rtl: bool, face: &Option<FaceRef>, size: TextSize, mut x: f32, l: &mut Layout) -> f32 {
    let mut buffer = harfrust::Buffer::new();
    for (i, c) in chars[a..b].iter().enumerate() {
        buffer.push(if c.is_control() { ' ' } else { *c } as u32, i as u32);
    }
    buffer.set_direction(if rtl { harfrust::Direction::RightToLeft } else { harfrust::Direction::LeftToRight });
    buffer.set_cluster_level(harfrust::ClusterLevel::MonotoneCharacters);
    let string = |chars: &[char]| chars.iter().collect::<String>();
    buffer.set_pre_context(&string(&chars[..a]));
    buffer.set_post_context(&string(&chars[b..]));
    buffer.guess_segment_properties();
    let font = face.as_ref().and_then(|f| f.shaper_font());
    // Java does not use kerning and ligatures by default (except required ligatures)
    let features = [b"kern", b"liga"].map(|t| harfrust::Feature::new(harfrust::Tag::new(t), 0, ..));
    let shaped = font.is_some_and(|font| harfrust::shape(&harfrust::ShaperFont::new(font), &mut buffer, harfrust::ShapeOptions::new().features(&features)).is_ok());
    if !shaped {
        // simple layout in visual order
        for i in 0..b - a {
            let i = if rtl { b - 1 - i } else { a + i };
            let mut advance = 0.0;
            if let Some(f) = face {
                let id = f.glyph(chars[i]);
                advance = size.advance(f, id);
                l.glyphs.push(LayoutGlyph { id, x, dy: 0.0, face: f.clone() });
            }
            l.chars[i] = LayoutChar { x, advance, rtl };
            x += advance;
        }
        return x;
    }
    let Some(face) = face else { return x };
    let f = size.device_px() / font.map_or(1000.0, |f| f.units_per_em().max(1) as f32);
    let (infos, positions) = (buffer.glyph_infos(), buffer.glyph_positions());
    let mut i = 0;
    while i < infos.len() {
        // glyphs and chars of a cluster
        let cluster = infos[i].cluster as usize;
        let mut e = i + 1;
        while e < infos.len() && infos[e].cluster as usize == cluster {
            e += 1;
        }
        let next = if rtl { i.checked_sub(1).map(|i| infos[i].cluster as usize) } else { infos.get(e).map(|g| g.cluster as usize) };
        let (ca, cb) = (a + cluster, a + next.unwrap_or(b - a).max(cluster + 1));
        let start = x;
        for k in i..e {
            let p = &positions[k];
            let id = infos[k].glyph_id as u16;
            l.glyphs.push(LayoutGlyph { id, x: x + p.x_offset as f32 * f, dy: p.y_offset as f32 * f, face: face.clone() });
            // advances changed by shaping (e.g. for marks) are not hinted
            let is_changed = face.design_advance(id) != Some(p.x_advance as f32);
            x += if is_changed { (p.x_advance as f32 * f).round() } else { size.advance(face, id) };
        }
        // like Java, the first char of a cluster (e.g. ligature) has the whole width
        for i in ca..cb {
            let first = i == ca;
            l.chars[i] = LayoutChar { x: if first || rtl { start } else { x }, advance: if first { x - start } else { 0.0 }, rtl };
        }
        i = e;
    }
    x
}

//---- bidirectional text ----

/// Part of a text with the same direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BidiRun {
    /// char index
    pub start: usize,
    pub end: usize,
    pub rtl: bool,
}

/// Directions of the chars of a paragraph (replaces `java.text.Bidi`).
pub struct Bidi {
    levels: Vec<unicode_bidi::Level>,
    base: unicode_bidi::Level,
}

impl Bidi {
    /// Returns `None` if all text is left-to-right. `rtl` is the base direction; `None`
    /// uses the direction of the first char with a strong direction.
    pub fn new(chars: &[char], rtl: Option<bool>) -> Option<Bidi> {
        if rtl != Some(true) && !chars.iter().any(|c| matches!(*c as u32, 0x590..=0x8ff | 0x200f | 0x202b | 0x202e | 0x2067 | 0xfb1d..=0xfdff | 0xfe70..=0xfefc | 0x10800..=0x10fff | 0x1e800..=0x1efff)) {
            return None;
        }
        // one paragraph
        let text: String = chars.iter().map(|c| if matches!(unicode_bidi::bidi_class(*c), unicode_bidi::BidiClass::B) { ' ' } else { *c }).collect();
        let base = rtl.map(|r| if r { unicode_bidi::Level::rtl() } else { unicode_bidi::Level::ltr() });
        let info = unicode_bidi::BidiInfo::new(&text, base);
        let p = info.paragraphs.first()?;
        let levels = info.reordered_levels_per_char(p, p.range.clone());
        Some(Bidi { levels, base: p.level })
    }

    /// Whether the base direction is right-to-left.
    pub fn is_base_rtl(&self) -> bool {
        self.base.is_rtl()
    }

    /// Parts of a line from left to right.
    pub fn visual_runs(&self, line: std::ops::Range<usize>) -> Vec<BidiRun> {
        let mut runs: Vec<(BidiRun, u8)> = Vec::new();
        for i in line {
            let level = self.levels.get(i).copied().unwrap_or(self.base);
            match runs.last_mut() {
                Some((r, l)) if *l == level.number() => r.end = i + 1,
                _ => runs.push((BidiRun { start: i, end: i + 1, rtl: level.is_rtl() }, level.number())),
            }
        }
        // rule L2: reverse sequences of runs, from highest level to lowest odd level
        let max = runs.iter().map(|r| r.1).max().unwrap_or(0);
        for level in (1..=max).rev() {
            let mut i = 0;
            while i < runs.len() {
                let n = runs[i..].iter().take_while(|r| r.1 >= level).count();
                runs[i..i + n].reverse();
                i += n.max(1);
            }
        }
        runs.into_iter().map(|r| r.0).collect()
    }
}

//---- antialiasing ----

/// Text antialiasing (`RenderingHints.KEY_TEXT_ANTIALIASING`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextAntialiasing {
    Off,
    /// grayscale
    #[default]
    On,
    /// Subpixels of LCD screens. The names give the order of the colors from left to right
    /// (or from top to bottom if vertical).
    LcdHrgb,
    LcdHbgr,
    LcdVrgb,
    LcdVbgr,
}

impl TextAntialiasing {
    pub const ALL: [TextAntialiasing; 6] = {
        use TextAntialiasing::*;
        [Off, On, LcdHrgb, LcdHbgr, LcdVrgb, LcdVbgr]
    };

    /// Whether this uses the subpixels of LCD screens.
    pub fn is_lcd(self) -> bool {
        !matches!(self, TextAntialiasing::Off | TextAntialiasing::On)
    }

    fn mode(self) -> TextMode {
        use TextAntialiasing::*;
        match self {
            Off => TextMode::Mono,
            On => TextMode::Gray,
            LcdHrgb | LcdHbgr => TextMode::Lcd { vertical: false },
            LcdVrgb | LcdVbgr => TextMode::Lcd { vertical: true },
        }
    }

    /// Parses a value of the Java system property `awt.useSystemAAFontSettings`.
    pub fn parse(s: &str) -> Option<TextAntialiasing> {
        use TextAntialiasing::*;
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "off" | "false" | "default" => Off,
            "on" | "gasp" => On,
            "lcd" | "lcd_hrgb" => LcdHrgb,
            "lcd_hbgr" => LcdHbgr,
            "lcd_vrgb" => LcdVrgb,
            "lcd_vbgr" => LcdVbgr,
            _ => return None,
        })
    }
}

/// Text antialiasing and contrast.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextHints {
    pub antialiasing: TextAntialiasing,
    /// contrast of LCD text in range 100 (highest) to 250 (`RenderingHints.KEY_TEXT_LCD_CONTRAST`)
    pub lcd_contrast: u32,
}

impl TextHints {
    /// Default contrast of LCD text.
    pub const DEFAULT_LCD_CONTRAST: u32 = 140;

    pub fn new(antialiasing: TextAntialiasing) -> TextHints {
        TextHints { antialiasing, lcd_contrast: TextHints::DEFAULT_LCD_CONTRAST }
    }
}

impl Default for TextHints {
    fn default() -> Self {
        TextHints::new(TextAntialiasing::On)
    }
}

thread_local! {
    static DEFAULT_HINTS: Cell<TextHints> = Cell::new(TextHints::default());
}

/// Hints used by new graphics contexts.
pub fn default_text_hints() -> TextHints {
    DEFAULT_HINTS.get()
}

/// Sets the hints used by new graphics contexts (`awt.font.desktophints`).
/// Windowing backends set this to the text settings of the desktop.
pub fn set_default_text_hints(hints: TextHints) {
    DEFAULT_HINTS.set(hints);
}

/// Tables that convert colors to linear values and back, for a contrast.
struct GammaTables {
    contrast: u32,
    linear: [u16; 256],
    /// index is linear value / 16
    display: Vec<u8>,
}

impl GammaTables {
    fn get(contrast: u32) -> Rc<GammaTables> {
        thread_local! {
            static TABLES: RefCell<Option<Rc<GammaTables>>> = const { RefCell::new(None) };
        }
        TABLES.with(|t| {
            let mut t = t.borrow_mut();
            match &*t {
                Some(t) if t.contrast == contrast => t.clone(),
                _ => {
                    let gamma = contrast as f64 / 100.0;
                    let linear = std::array::from_fn(|i| (65535.0 * (i as f64 / 255.0).powf(gamma)).round() as u16);
                    let display = (0..4096).map(|i| (255.0 * (i as f64 / 4095.0).powf(1.0 / gamma)).round() as u8).collect();
                    t.insert(Rc::new(GammaTables { contrast, linear, display })).clone()
                }
            }
        })
    }

    fn blend(&self, src: u8, dst: u8, cov: u32) -> u8 {
        match cov {
            0 => dst,
            255 => src,
            _ => {
                let (s, d) = (self.linear[src as usize] as u32, self.linear[dst as usize] as u32);
                self.display[((s * cov + d * (255 - cov)) / 255 * 4095 / 65535) as usize]
            }
        }
    }
}

//---- glyph cache ----

/// Rasterized glyph.
struct Glyph {
    /// location of the bitmap relative to the glyph origin
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    /// coverage of red, green and blue; all the same if not LCD
    data: Vec<[u8; 3]>,
}

/// face, glyph index, size, antialiasing
type GlyphKey = (usize, u16, u32, TextAntialiasing);

thread_local! {
    static GLYPH_CACHE: RefCell<HashMap<GlyphKey, Rc<Glyph>>> = RefCell::new(HashMap::new());
}

/// FIR filter that reduces color fringes (same as default filter of FreeType).
const LCD_FILTER: [u32; 5] = [0x08, 0x4d, 0x56, 0x4d, 0x08];

fn rasterize(face: &FaceRef, id: u16, px: f32, aa: TextAntialiasing) -> Rc<Glyph> {
    let key = (face.key(), id, (px * 64.0).round() as u32, aa);
    GLYPH_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(g) = cache.get(&key) {
            return g.clone();
        }
        if cache.len() > 8192 {
            cache.clear();
        }
        let c = face.rasterize(id, px, aa.mode());
        let g = Rc::new(if aa.is_lcd() { lcd_glyph(c, aa) } else { Glyph { left: c.left, top: c.top, width: c.width, height: c.height, data: c.data.into_iter().map(|b| [b; 3]).collect() } });
        cache.insert(key, g.clone());
        g
    })
}

/// Computes the coverage of subpixels from a bitmap that is three times as large in the direction of the subpixels.
fn lcd_glyph(c: Coverage, aa: TextAntialiasing) -> Glyph {
    use TextAntialiasing::*;
    let (w, h) = (c.width, c.height);
    if w == 0 || h == 0 {
        return Glyph { left: 0, top: 0, width: 0, height: 0, data: Vec::new() };
    }
    let (x0, y0) = (c.left, c.top);
    let vertical = matches!(aa, LcdVrgb | LcdVbgr);
    // the filter needs two more subpixels at both sides
    let subpixels = |start: i32, size: i32| ((start - 2).div_euclid(3), (start + size + 4).div_euclid(3));
    let (left, right) = if vertical { (x0, x0 + w) } else { subpixels(x0, w) };
    let (top, bottom) = if vertical { subpixels(y0, h) } else { (y0, y0 + h) };
    let at = |x: i32, y: i32| {
        let (x, y) = (x - x0, y - y0);
        if x < 0 || y < 0 || x >= w || y >= h { 0 } else { c.data[(y * w + x) as usize] as u32 }
    };
    let mut data = Vec::with_capacity(((right - left) * (bottom - top)) as usize);
    for y in top..bottom {
        for x in left..right {
            let mut rgb: [u8; 3] = std::array::from_fn(|i| {
                let i = i as i32;
                let sum: u32 = LCD_FILTER.iter().zip(-2..).map(|(f, d)| f * if vertical { at(x, y * 3 + i + d) } else { at(x * 3 + i + d, y) }).sum();
                (sum / 256).min(255) as u8
            });
            if matches!(aa, LcdHbgr | LcdVbgr) {
                rgb.reverse();
            }
            data.push(rgb);
        }
    }
    Glyph { left, top, width: right - left, height: bottom - top, data }
}

/// Horizontal shift per vertical pixel of synthesized italic glyphs (like FreeType).
const SLANT: f32 = 0.2126;

/// Outline of a string (like `TextLayout.getOutline()`); `(x, y)` is the baseline start.
pub fn text_outline(font: &Font, s: &str, x: f32, y: f32) -> Path2D {
    struct Builder {
        path: Path2D,
        x: f32,
        y: f32,
        slant: f32,
    }
    impl Builder {
        fn map(&self, x: f32, y: f32) -> (f32, f32) {
            (self.x + x + y * self.slant, self.y - y)
        }
    }
    impl skrifa::outline::OutlinePen for Builder {
        fn move_to(&mut self, x: f32, y: f32) {
            let (x, y) = self.map(x, y);
            self.path.move_to(x, y);
        }
        fn line_to(&mut self, x: f32, y: f32) {
            let (x, y) = self.map(x, y);
            self.path.line_to(x, y);
        }
        fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
            let ((x1, y1), (x, y)) = (self.map(x1, y1), self.map(x, y));
            self.path.quad_to(x1, y1, x, y);
        }
        fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
            let ((x1, y1), (x2, y2), (x, y)) = (self.map(x1, y1), self.map(x2, y2), self.map(x, y));
            self.path.curve_to(x1, y1, x2, y2, x, y);
        }
        fn close(&mut self) {
            self.path.close();
        }
    }
    let (face, synthetic) = fonts::styled_face(font.family(), font.style()).map_or((None, 0), |f| (Some(f.0), f.1));
    let px = font.size2d();
    let slant = if synthetic & Font::ITALIC != 0 { SLANT } else { 0.0 };
    let mut b = Builder { path: Path2D::new(), x, y, slant };
    for g in &layout(face.as_ref(), s, TextSize { px, scale: 1.0, synthetic_bold: synthetic & Font::BOLD != 0, mode: TextMode::Gray }, None).glyphs {
        (b.x, b.y) = (x + g.x, y - g.dy);
        g.face.outline(g.id, px, &mut b);
    }
    b.path
}

/// Draws a string; `(x, y)` is the baseline start in user space.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_string(pixmap: &mut Pixmap, font: &Font, s: &str, x: f32, y: f32, color: Color, t: Transform, clip: Option<super::DeviceRect>, mask: Option<&Mask>, hints: TextHints, rtl: Option<bool>) {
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
    let l = layout(face.as_ref(), s, TextSize { px: user_px, scale, synthetic_bold: synthetic & Font::BOLD != 0, mode: hints.antialiasing.mode() }, rtl);
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let clip = clip.unwrap_or(super::DeviceRect { x1: 0, y1: 0, x2: pw, y2: ph });
    let clip = clip.intersect(super::DeviceRect { x1: 0, y1: 0, x2: pw, y2: ph });
    let (cr, cg, cb, ca) = (color.r as u32, color.g as u32, color.b as u32, color.a as u32);
    // like Java, translucent text does not use LCD antialiasing
    let aa = if color.a == 255 { hints.antialiasing } else { TextAntialiasing::On };
    let gamma = aa.is_lcd().then(|| GammaTables::get(hints.lcd_contrast.clamp(100, 250)));
    let mask_data = mask.map(|m| (m.data(), m.width() as i32));
    let pixels = pixmap.pixels_mut();
    for g in &l.glyphs {
        let m = rasterize(&g.face, g.id, dev_px, aa);
        if m.width == 0 || m.height == 0 {
            continue;
        }
        let mut p = tiny_skia::Point::from_xy(x + g.x / scale, y - g.dy / scale);
        t.map_point(&mut p);
        let (ox, oy) = (p.x.round() as i32, p.y.round() as i32);
        let (bw, bh) = (m.width, m.height);
        let (left, top) = (m.left, m.top);
        // `i` is index of red, green or blue
        let pixel = |x: i32, y: i32, i: usize| if x < 0 || y < 0 || x >= bw || y >= bh { 0 } else { m.data[(y * bw + x) as usize][i] as u32 };
        let coverage = |x: i32, y: i32, i: usize| (0..=embolden).map(|d| pixel(x - d, y, i)).max().unwrap_or(0);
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
                let cov_at = |i: usize| if rotated {
                    // rotate back and interpolate
                    let (cx, cy) = (gx as f32 + 0.5, gy as f32 + 0.5);
                    let sx = cx * i00 + cy * i01 - left as f32 - 0.5;
                    let sy = cx * i10 + cy * i11 - top as f32 - 0.5;
                    let (ix, iy) = ((sx + 0.001).floor(), (sy + 0.001).floor());
                    let (fx, fy) = ((sx - ix).clamp(0.0, 1.0), (sy - iy).clamp(0.0, 1.0));
                    let (ix, iy) = (ix as i32, iy as i32);
                    let c = |x: i32, y: i32| coverage(x, y, i) as f32;
                    let row = |y: i32| c(ix, y) * (1.0 - fx) + c(ix + 1, y) * fx;
                    (row(iy) * (1.0 - fy) + row(iy + 1) * fy).round() as u32
                } else {
                    coverage(gx - left, gy - top, i)
                };
                let idx = (dy * pw + dx) as usize;
                let mut cov = if let Some(gamma) = &gamma {
                    let mut rgb = [cov_at(0), cov_at(1), cov_at(2)];
                    let dst = pixels[idx];
                    if dst.alpha() == 255 {
                        if let Some((md, mw)) = mask_data {
                            rgb = rgb.map(|c| c * md[(dy * mw + dx) as usize] as u32 / 255);
                        }
                        let (r, g, b) = (gamma.blend(color.r, dst.red(), rgb[0]), gamma.blend(color.g, dst.green(), rgb[1]), gamma.blend(color.b, dst.blue(), rgb[2]));
                        if let Some(c) = tiny_skia::PremultipliedColorU8::from_rgba(r, g, b, 255) {
                            pixels[idx] = c;
                        }
                        continue;
                    }
                    // a translucent pixel has only one alpha value
                    (rgb[0] + rgb[1] + rgb[2]) / 3
                } else {
                    cov_at(0)
                };
                if hints.antialiasing == TextAntialiasing::Off {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(s: &str, rtl: Option<bool>) -> Vec<(String, bool)> {
        let chars: Vec<char> = s.chars().collect();
        Bidi::new(&chars, rtl).map_or(Vec::new(), |b| b.visual_runs(0..chars.len()).iter().map(|r| (chars[r.start..r.end].iter().collect(), r.rtl)).collect())
    }

    #[test]
    fn bidi_runs() {
        let run = |s: &str, rtl| (s.to_string(), rtl);
        assert_eq!(runs("abc def", None), []);
        assert_eq!(runs("abc \u{5d0}\u{5d1} 12 def", None), [run("abc ", false), run("12", false), run("\u{5d0}\u{5d1} ", true), run(" def", false)]);
        // base direction of the first strong char
        assert_eq!(runs("\u{5d0} a", None), [run("a", false), run("\u{5d0} ", true)]);
        assert_eq!(runs("\u{5d0} a", Some(false)), [run("\u{5d0}", true), run(" a", false)]);
        // only the base direction is right-to-left
        assert_eq!(runs("ab!", Some(true)), [run("!", true), run("ab", false)]);
    }

    #[test]
    fn right_to_left_layout() {
        let fm = FontMetrics::new(&Font::new(Font::SANS_SERIF, 0, 14.0));
        let s = "\u{5d0}\u{5d1}";
        let (a, b) = (fm.char_bounds(s, 0).unwrap(), fm.char_bounds(s, 1).unwrap());
        assert_eq!(b.0, 0.0);
        assert_eq!(a.0, b.1);
        assert_eq!(fm.string_width_f(s), a.1 + b.1);
        assert_eq!(fm.index_at(s, 1.0), 2);
        assert_eq!(fm.index_at(s, a.0 + a.1 - 1.0), 0);
    }

    /// Pixels of a text that is painted black on white (or on a transparent background).
    fn text_pixels(aa: TextAntialiasing, contrast: u32, opaque: bool, color: Color) -> Vec<[u8; 4]> {
        let mut p = Pixmap::new(60, 20).unwrap();
        let mut g = crate::graphics::Graphics2D::new(&mut p);
        if opaque {
            g.set_color(Color::WHITE);
            g.fill_rect(0, 0, 60, 20);
        }
        g.set_text_antialiasing(aa);
        g.set_text_lcd_contrast(contrast);
        g.set_font(&Font::new(Font::SANS_SERIF, 0, 14.0));
        g.set_color(color);
        g.draw_string_i("Hill", 2, 15);
        p.pixels().iter().map(|p| [p.red(), p.green(), p.blue(), p.alpha()]).collect()
    }

    #[test]
    fn lcd_text() {
        use TextAntialiasing::*;
        let is_gray = |p: &[u8; 4]| p[0] == p[1] && p[1] == p[2];
        let text = |aa| text_pixels(aa, 100, true, Color::BLACK);
        let (gray, hrgb, hbgr, vrgb, vbgr) = (text(On), text(LcdHrgb), text(LcdHbgr), text(LcdVrgb), text(LcdVbgr));
        assert!(gray.iter().all(is_gray));
        let reversed = |v: &[[u8; 4]]| v.iter().map(|p| [p[2], p[1], p[0], p[3]]).collect::<Vec<_>>();
        for (a, b) in [(&hrgb, &hbgr), (&vrgb, &vbgr)] {
            assert!(!a.iter().all(is_gray));
            assert_eq!(*a, reversed(b));
        }
        assert_ne!(hrgb, vrgb);
        // the filter does not change the brightness, except that it rounds down (like Java)
        let sum = |v: &[[u8; 4]]| v.iter().map(|p| 765 - p[0] as i32 - p[1] as i32 - p[2] as i32).sum::<i32>();
        for v in [&hrgb, &vrgb] {
            assert!((sum(v) - sum(&gray)).abs() < sum(&gray) / 25, "{} {}", sum(v), sum(&gray));
        }
        // text gets lighter if the value is increased
        assert!(sum(&text_pixels(LcdHrgb, 250, true, Color::BLACK)) < sum(&hrgb));
        // not used for translucent text and on translucent backgrounds
        assert!(text_pixels(LcdHrgb, 140, true, Color::rgba(0, 0, 0, 100)).iter().all(is_gray));
        assert!(text_pixels(LcdHrgb, 140, false, Color::BLACK).iter().all(is_gray));
    }

    #[test]
    fn outline_covers_text() {
        let font = Font::new(Font::SANS_SERIF, 0, 40.0);
        let b = super::super::Shape::Path(text_outline(&font, "HH", 10.0, 50.0)).bounds();
        let w = FontMetrics::new(&font).string_width("HH") as f32;
        assert!(b.x > 10.0 && b.x + b.width < 10.0 + w && b.width > w * 0.7, "{b:?}");
        assert!((b.y + b.height - 50.0).abs() < 1.0 && b.height > 20.0 && b.height < 40.0, "{b:?}");
    }
}
