//! Font discovery and loading.
//!
//! Replaces the Java font system: system fonts are discovered with `fontdb`,
//! additional fonts (e.g. from the `flatlaf-fonts` crates) can be registered
//! with [`register_font_data`]. Faces are parsed with `fontdue` and cached.
//!
//! Java logical font families (`Dialog`, `SansSerif`, `Serif`, `Monospaced`,
//! `DialogInput`) are mapped to generic families.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use crate::util::font::Font;

/// Name of a face where each family has at most the styles regular, italic, bold and bold-italic.
///
/// `fontdb` groups faces by "typographic family", e.g. "Inter" with all weights.
/// Java uses "Inter SemiBold" for the semibold faces.
#[derive(Clone)]
struct LegacyFace {
    family: String,
    /// bold/italic bits as in [`Font`]
    style: i32,
}

/// Parsed font face.
pub struct Face {
    font: fontdue::Font,
    id: fontdb::ID,
    shaper_font: OnceLock<Option<harfrust::Font>>,
    /// includes glyphs that are only used for substitutions
    all_glyphs: OnceLock<Option<fontdue::Font>>,
}

pub type FaceRef = Arc<Face>;

impl std::ops::Deref for Face {
    type Target = fontdue::Font;

    fn deref(&self) -> &fontdue::Font {
        &self.font
    }
}

impl Face {
    /// Font for drawing glyphs of shaped text.
    pub(crate) fn shaped_glyphs(&self) -> &fontdue::Font {
        let load = || with_db(|sys| sys.db.with_face_data(self.id, |data, index| parse_font(data, index, true)).flatten());
        self.all_glyphs.get_or_init(load).as_ref().unwrap_or(&self.font)
    }

    /// Passes the outline of a char or a glyph to the builder, in pixels (y axis points down).
    pub(crate) fn outline(&self, glyph: Result<char, u16>, px: f32, builder: &mut dyn ttf_parser::OutlineBuilder) -> Option<()> {
        struct Scaled<'a>(&'a mut dyn ttf_parser::OutlineBuilder, f32);
        impl ttf_parser::OutlineBuilder for Scaled<'_> {
            fn move_to(&mut self, x: f32, y: f32) {
                self.0.move_to(x * self.1, -y * self.1);
            }
            fn line_to(&mut self, x: f32, y: f32) {
                self.0.line_to(x * self.1, -y * self.1);
            }
            fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
                self.0.quad_to(x1 * self.1, -y1 * self.1, x * self.1, -y * self.1);
            }
            fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
                self.0.curve_to(x1 * self.1, -y1 * self.1, x2 * self.1, -y2 * self.1, x * self.1, -y * self.1);
            }
            fn close(&mut self) {
                self.0.close();
            }
        }
        with_db(|sys| {
            sys.db.with_face_data(self.id, |data, index| {
                let face = ttf_parser::Face::parse(data, index).ok()?;
                let id = match glyph {
                    Ok(c) => face.glyph_index(c)?,
                    Err(id) => ttf_parser::GlyphId(id),
                };
                face.outline_glyph(id, &mut Scaled(builder, px / face.units_per_em() as f32))?;
                Some(())
            })
        })
        .flatten()
    }

    /// Font for shaping complex text (Arabic, Hebrew, Indic, Thai, ...).
    pub(crate) fn shaper_font(&self) -> Option<&harfrust::Font> {
        self.shaper_font.get_or_init(|| with_db(|sys| sys.db.with_face_data(self.id, |data, index| harfrust::Font::new(data.to_vec(), index)).flatten())).as_ref()
    }
}

struct FontSystem {
    db: fontdb::Database,
    /// face and style bits that need to be synthesized
    cache: HashMap<(String, i32), Option<(FaceRef, i32)>>,
    fallbacks: Option<Vec<FaceRef>>,
    char_faces: HashMap<char, Option<FaceRef>>,
    /// family names of faces as used by Java, see [`legacy_family`]
    legacy: HashMap<fontdb::ID, Option<LegacyFace>>,
    system_loaded: bool,
}

fn system() -> &'static Mutex<FontSystem> {
    static SYS: OnceLock<Mutex<FontSystem>> = OnceLock::new();
    SYS.get_or_init(|| Mutex::new(FontSystem { db: fontdb::Database::new(), cache: HashMap::new(), fallbacks: None, char_faces: HashMap::new(), legacy: HashMap::new(), system_loaded: false }))
}

fn with_db<R>(f: impl FnOnce(&mut FontSystem) -> R) -> R {
    let mut sys = system().lock().unwrap_or_else(|e| e.into_inner());
    if !sys.system_loaded {
        sys.system_loaded = true;
        if std::env::var_os("FLATLAF_NO_SYSTEM_FONTS").is_none() {
            sys.db.load_system_fonts();
        }
        configure_generic_families(&mut sys.db);
    }
    f(&mut sys)
}

/// Asks fontconfig for the font family that is used for a generic family.
#[cfg(all(unix, not(target_os = "macos")))]
fn fontconfig_family(generic: &str) -> Option<String> {
    if std::env::var_os("FLATLAF_NO_SYSTEM_FONTS").is_some() {
        return None;
    }
    let out = std::process::Command::new("fc-match").args(["-f", "%{family[0]}", generic]).output().ok()?;
    String::from_utf8(out.stdout).ok().filter(|s| out.status.success() && !s.is_empty())
}

#[cfg(not(all(unix, not(target_os = "macos"))))]
fn fontconfig_family(_generic: &str) -> Option<String> {
    None
}

fn configure_generic_families(db: &mut fontdb::Database) {
    let has = |db: &fontdb::Database, name: &str| db.faces().any(|f| f.families.iter().any(|(n, _)| n.eq_ignore_ascii_case(name)));
    let pick = |db: &fontdb::Database, generic: &str, candidates: &[&str]| {
        fontconfig_family(generic).filter(|f| has(db, f)).or_else(|| candidates.iter().find(|c| has(db, c)).map(|s| s.to_string()))
    };
    if let Some(f) = pick(db, "sans-serif", &["Segoe UI", "Helvetica Neue", "Cantarell", "Noto Sans", "DejaVu Sans", "Liberation Sans", "Ubuntu", "Arial", "Inter", "FreeSans"]) {
        db.set_sans_serif_family(f);
    }
    if let Some(f) = pick(db, "serif", &["Times New Roman", "Noto Serif", "DejaVu Serif", "Liberation Serif", "FreeSerif"]) {
        db.set_serif_family(f);
    }
    if let Some(f) = pick(db, "monospace", &["Consolas", "Menlo", "DejaVu Sans Mono", "Noto Sans Mono", "Liberation Mono", "JetBrains Mono", "FreeMono", "Courier New"]) {
        db.set_monospace_family(f);
    }
}

/// Registers font data (TTF/OTF/TTC), e.g. bundled fonts.
/// Returns `false` if the data does not contain a font.
pub fn register_font_data(data: Vec<u8>) -> bool {
    register_source(fontdb::Source::Binary(Arc::new(data)))
}

/// Same as [`register_font_data`] for fonts embedded in the program.
pub fn register_static_font_data(data: &'static [u8]) -> bool {
    register_source(fontdb::Source::Binary(Arc::new(data)))
}

fn register_source(source: fontdb::Source) -> bool {
    with_db(|sys| {
        let ids = sys.db.load_font_source(source);
        sys.cache.clear();
        sys.fallbacks = None;
        sys.char_faces.clear();
        !ids.is_empty()
    })
}

/// Registers a font file.
pub fn register_font_file(path: &std::path::Path) -> std::io::Result<()> {
    let data = std::fs::read(path)?;
    if register_font_data(data) {
        Ok(())
    } else {
        Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "not a font"))
    }
}

fn is_logical(family: &str) -> bool {
    matches!(family.to_ascii_lowercase().as_str(), "dialog" | "dialoginput" | "sansserif" | "serif" | "monospaced" | "default")
}

fn virtual_families() -> &'static Mutex<Vec<String>> {
    static V: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    V.get_or_init(Default::default)
}

/// Makes [`family_exists`] report a family that is not installed, so that UI
/// defaults of another platform can be computed (used by tests and tools).
/// Text in such a family is rendered with the sans serif fallback.
#[doc(hidden)]
pub fn add_virtual_family(family: &str) {
    virtual_families().lock().unwrap().push(family.to_string());
}

/// Returns whether a font family is available (logical families always are).
pub fn family_exists(family: &str) -> bool {
    if is_logical(family) || virtual_families().lock().unwrap().iter().any(|f| f.eq_ignore_ascii_case(family)) {
        return true;
    }
    load_font_family(family);
    with_db(|sys| has_family(&sys.db, family) || !legacy_faces(sys, family).is_empty())
}

/// Returns all available family names (sorted, without duplicates).
pub fn available_families() -> Vec<String> {
    with_db(|sys| {
        let mut v = lazy_families();
        v.extend(crate::util::font::Font::LOGICAL_FAMILIES.map(str::to_string));
        for (id, family) in face_families(&sys.db) {
            v.push(legacy_face(sys, id).map_or(family, |l| l.family));
        }
        v.sort();
        v.dedup();
        v
    })
}

/// Returns all available fonts (port of `FontUtils.getAllFonts()`), sorted by family and style.
/// Families have at most four styles (plain, bold, italic and bold italic);
/// other weights have their own family (e.g. "Inter SemiBold").
pub fn all_fonts() -> Vec<Font> {
    for family in lazy_families() {
        load_font_family(&family);
    }
    with_db(|sys| {
        let faces = face_families(&sys.db);
        let mut v: Vec<(String, i32)> = faces.into_iter().filter_map(|(id, _)| legacy_face(sys, id)).map(|l| (l.family, l.style)).collect();
        for family in Font::LOGICAL_FAMILIES {
            v.extend([0, Font::BOLD, Font::ITALIC, Font::BOLD | Font::ITALIC].map(|style| (family.to_string(), style)));
        }
        v.sort();
        v.dedup();
        v.iter().map(|(family, style)| Font::new(family, *style, 1.0)).collect()
    })
}

//---- lazy loading ----

type Loader = Box<dyn FnOnce() + Send>;

fn loaders() -> &'static Mutex<Vec<(String, Loader)>> {
    static L: OnceLock<Mutex<Vec<(String, Loader)>>> = OnceLock::new();
    L.get_or_init(Default::default)
}

fn lazy_families() -> Vec<String> {
    loaders().lock().unwrap().iter().map(|(f, _)| f.clone()).collect()
}

/// Registers a font family for lazy loading (port of `FontUtils.registerFontFamilyLoader()`).
///
/// The loader is invoked when the font family is used for the first time.
/// It should register fonts with [`register_font_data`] or [`register_static_font_data`].
pub fn register_font_family_loader(family: &str, loader: impl FnOnce() + Send + 'static) {
    let mut l = loaders().lock().unwrap();
    l.retain(|(f, _)| f != family);
    l.push((family.to_string(), Box::new(loader)));
}

/// Loads a font family registered with [`register_font_family_loader`]
/// (port of `FontUtils.loadFontFamily()`). Invoked automatically when a font is used.
pub fn load_font_family(family: &str) {
    let loader = {
        let mut l = loaders().lock().unwrap();
        l.iter().position(|(f, _)| f.eq_ignore_ascii_case(family)).map(|i| l.remove(i).1)
    };
    if let Some(loader) = loader {
        loader();
    }
}

//---- family names ----

fn has_family(db: &fontdb::Database, family: &str) -> bool {
    db.faces().any(|f| f.families.iter().any(|(n, _)| n.eq_ignore_ascii_case(family)))
}

fn face_families(db: &fontdb::Database) -> Vec<(fontdb::ID, String)> {
    db.faces().filter_map(|f| f.families.first().map(|(n, _)| (f.id, n.clone()))).collect()
}

/// Reads family and style from the "name" table of the font.
fn legacy_face(sys: &mut FontSystem, id: fontdb::ID) -> Option<LegacyFace> {
    if let Some(l) = sys.legacy.get(&id) {
        return l.clone();
    }
    let r = sys
        .db
        .with_face_data(id, |data, index| {
            use ttf_parser::{name_id, Face};
            let face = Face::parse(data, index).ok()?;
            let name = |id| {
                let names = || face.names().into_iter().filter(move |n| n.name_id == id);
                let english = names().filter(|n| n.language() == ttf_parser::Language::English_UnitedStates).find_map(|n| n.to_string());
                english.or_else(|| names().find_map(|n| n.to_string()))
            };
            let family = name(name_id::FAMILY)?;
            let sub = name(name_id::SUBFAMILY).unwrap_or_default().to_ascii_lowercase();
            let bold = if sub.contains("bold") { Font::BOLD } else { 0 };
            let italic = if sub.contains("italic") || sub.contains("oblique") { Font::ITALIC } else { 0 };
            Some(LegacyFace { family, style: bold | italic })
        })
        .flatten();
    sys.legacy.insert(id, r.clone());
    r
}

/// Faces of a family that is not a typographic family (e.g. "Segoe UI Semibold").
fn legacy_faces(sys: &mut FontSystem, family: &str) -> Vec<(fontdb::ID, i32)> {
    let lower = family.to_ascii_lowercase();
    face_families(&sys.db)
        .into_iter()
        // avoid parsing of all fonts
        .filter(|(_, f)| lower.starts_with(&f.to_ascii_lowercase()))
        .filter_map(|(id, _)| legacy_face(sys, id).filter(|l| l.family.eq_ignore_ascii_case(family)).map(|l| (id, l.style)))
        .collect()
}

//---- faces ----

/// Parsed font face for the given family/style (bold/italic bits as in [`Font`]).
pub fn face(family: &str, style: i32) -> Option<FaceRef> {
    styled_face(family, style).map(|f| f.0)
}

/// Same as [`face`], but also returns the bold/italic bits that the face does not
/// provide and that therefore need to be synthesized.
pub fn styled_face(family: &str, style: i32) -> Option<(FaceRef, i32)> {
    load_font_family(family);
    with_db(|sys| {
        let key = (family.to_string(), style);
        if let Some(f) = sys.cache.get(&key) {
            return f.clone();
        }
        let id = load_legacy_face(sys, family, style)
            .or_else(|| load_face(&sys.db, family, style))
            .or_else(|| load_face(&sys.db, "SansSerif", style))
            .or_else(|| sys.db.faces().next().map(|f| f.id));
        let r = id.and_then(|id| {
            let f = sys.db.face(id)?;
            let bold = style & Font::BOLD != 0 && f.weight.0 < 600;
            let italic = style & Font::ITALIC != 0 && f.style == fontdb::Style::Normal;
            let missing = if bold { Font::BOLD } else { 0 } | if italic { Font::ITALIC } else { 0 };
            Some((parse_face(&sys.db, id)?, missing))
        });
        sys.cache.insert(key, r.clone());
        r
    })
}

/// Face for a [`Font`].
pub fn face_for(font: &Font) -> Option<FaceRef> {
    face(font.family(), font.style())
}

/// Copy of the font database with all system and registered fonts,
/// for libraries that lay out text on their own.
pub fn font_database() -> fontdb::Database {
    with_db(|sys| sys.db.clone())
}

/// Fallback faces used for characters missing in a face.
pub fn fallback_faces() -> Vec<FaceRef> {
    with_db(|sys| {
        if let Some(f) = &sys.fallbacks {
            return f.clone();
        }
        let mut v = Vec::new();
        for name in ["Noto Sans", "DejaVu Sans", "Segoe UI Symbol", "Arial Unicode MS", "Noto Sans Symbols", "Noto Sans Symbols2", "FreeSans", "Noto Sans CJK SC", "Noto Color Emoji"] {
            if let Some(f) = load_face(&sys.db, name, 0).and_then(|id| parse_face(&sys.db, id)) {
                v.push(f);
            }
        }
        sys.fallbacks = Some(v.clone());
        v
    })
}

/// Searches all fonts for a face that contains a char, for chars that are not in the [`fallback_faces`].
pub fn face_with_char(c: char) -> Option<FaceRef> {
    with_db(|sys| {
        if let Some(f) = sys.char_faces.get(&c) {
            return f.clone();
        }
        // faces that are already used for other chars
        let mut face = sys.char_faces.values().flatten().find(|f| f.has_glyph(c)).cloned();
        if face.is_none() {
            let mut faces: Vec<&fontdb::FaceInfo> = sys.db.faces().collect();
            // prefer regular faces, use bitmap-like fonts last
            faces.sort_by_key(|f| (f.families.first().is_some_and(|n| n.0.starts_with("Unifont") || n.0.contains("LastResort")), f.style != fontdb::Style::Normal, f.weight.0.abs_diff(400), f.monospaced));
            let has_char = |id| sys.db.with_face_data(id, |data, index| ttf_parser::Face::parse(data, index).is_ok_and(|f| f.glyph_index(c).is_some())).unwrap_or(false);
            face = faces.into_iter().find(|f| has_char(f.id)).and_then(|f| parse_face(&sys.db, f.id));
        }
        sys.char_faces.insert(c, face.clone());
        face
    })
}

fn load_legacy_face(sys: &mut FontSystem, family: &str, style: i32) -> Option<fontdb::ID> {
    if is_logical(family) || has_family(&sys.db, family) {
        return None;
    }
    let faces = legacy_faces(sys, family);
    // prefer same style, then same slant
    let differs = |s: i32| ((s ^ style) & Font::ITALIC != 0) as i32 * 2 + ((s ^ style) & Font::BOLD != 0) as i32;
    faces.into_iter().min_by_key(|(_, s)| differs(*s)).map(|f| f.0)
}

fn load_face(db: &fontdb::Database, family: &str, style: i32) -> Option<fontdb::ID> {
    let fam = match family.to_ascii_lowercase().as_str() {
        "dialog" | "sansserif" | "default" => fontdb::Family::SansSerif,
        "serif" => fontdb::Family::Serif,
        "monospaced" | "dialoginput" => fontdb::Family::Monospace,
        _ => fontdb::Family::Name(family),
    };
    let query = fontdb::Query {
        families: &[fam],
        weight: if style & Font::BOLD != 0 { fontdb::Weight::BOLD } else { fontdb::Weight::NORMAL },
        stretch: fontdb::Stretch::Normal,
        style: if style & Font::ITALIC != 0 { fontdb::Style::Italic } else { fontdb::Style::Normal },
    };
    let id = db.query(&query)?;
    // fontdb matches case-sensitively for names; verify family for explicit names
    if let fontdb::Family::Name(n) = fam {
        let face = db.face(id)?;
        if !face.families.iter().any(|(f, _)| f.eq_ignore_ascii_case(n)) {
            return None;
        }
    }
    Some(id)
}

fn parse_font(data: &[u8], index: u32, load_substitutions: bool) -> Option<fontdue::Font> {
    let settings = fontdue::FontSettings { collection_index: index, scale: 40.0, load_substitutions };
    fontdue::Font::from_bytes(data, settings).ok()
}

fn parse_face(db: &fontdb::Database, id: fontdb::ID) -> Option<FaceRef> {
    db.with_face_data(id, |data, index| {
        let font = parse_font(data, index, false)?;
        Some(Arc::new(Face { font, id, shaper_font: OnceLock::new(), all_glyphs: OnceLock::new() }))
    })
    .flatten()
}
