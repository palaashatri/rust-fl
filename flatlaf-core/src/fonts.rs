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

pub type FaceRef = Arc<fontdue::Font>;

struct FontSystem {
    db: fontdb::Database,
    cache: HashMap<(String, i32), Option<FaceRef>>,
    fallbacks: Option<Vec<FaceRef>>,
    system_loaded: bool,
}

fn system() -> &'static Mutex<FontSystem> {
    static SYS: OnceLock<Mutex<FontSystem>> = OnceLock::new();
    SYS.get_or_init(|| Mutex::new(FontSystem { db: fontdb::Database::new(), cache: HashMap::new(), fallbacks: None, system_loaded: false }))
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

fn configure_generic_families(db: &mut fontdb::Database) {
    let has = |db: &fontdb::Database, name: &str| db.faces().any(|f| f.families.iter().any(|(n, _)| n.eq_ignore_ascii_case(name)));
    let pick = |db: &fontdb::Database, candidates: &[&str]| candidates.iter().find(|c| has(db, c)).map(|s| s.to_string());
    if let Some(f) = pick(db, &["Segoe UI", "Helvetica Neue", "Cantarell", "Noto Sans", "DejaVu Sans", "Liberation Sans", "Ubuntu", "Arial", "Inter", "FreeSans"]) {
        db.set_sans_serif_family(f);
    }
    if let Some(f) = pick(db, &["Times New Roman", "Noto Serif", "DejaVu Serif", "Liberation Serif", "FreeSerif"]) {
        db.set_serif_family(f);
    }
    if let Some(f) = pick(db, &["Consolas", "Menlo", "DejaVu Sans Mono", "Noto Sans Mono", "Liberation Mono", "JetBrains Mono", "FreeMono", "Courier New"]) {
        db.set_monospace_family(f);
    }
}

/// Registers font data (TTF/OTF/TTC), e.g. bundled fonts.
pub fn register_font_data(data: Vec<u8>) {
    with_db(|sys| {
        sys.db.load_font_data(data);
        sys.cache.clear();
        sys.fallbacks = None;
    });
}

/// Registers a font file.
pub fn register_font_file(path: &std::path::Path) -> std::io::Result<()> {
    let data = std::fs::read(path)?;
    register_font_data(data);
    Ok(())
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
    with_db(|sys| sys.db.faces().any(|f| f.families.iter().any(|(n, _)| n.eq_ignore_ascii_case(family))))
}

/// Returns all available family names (sorted, without duplicates).
pub fn available_families() -> Vec<String> {
    with_db(|sys| {
        let mut v: Vec<String> = sys.db.faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())).collect();
        v.sort();
        v.dedup();
        v
    })
}

/// Parsed font face for the given family/style (bold/italic bits as in [`Font`]).
pub fn face(family: &str, style: i32) -> Option<FaceRef> {
    with_db(|sys| {
        let key = (family.to_string(), style);
        if let Some(f) = sys.cache.get(&key) {
            return f.clone();
        }
        let r = load_face(&sys.db, family, style).or_else(|| load_face(&sys.db, "SansSerif", style)).or_else(|| first_face(&sys.db));
        sys.cache.insert(key, r.clone());
        r
    })
}

/// Face for a [`Font`].
pub fn face_for(font: &Font) -> Option<FaceRef> {
    face(font.family(), font.style())
}

/// Fallback faces used for characters missing in a face.
pub fn fallback_faces() -> Vec<FaceRef> {
    with_db(|sys| {
        if let Some(f) = &sys.fallbacks {
            return f.clone();
        }
        let mut v = Vec::new();
        for name in ["Noto Sans", "DejaVu Sans", "Segoe UI Symbol", "Arial Unicode MS", "Noto Sans Symbols", "Noto Sans Symbols2", "FreeSans", "Noto Sans CJK SC", "Noto Color Emoji"] {
            if let Some(f) = load_face(&sys.db, name, 0) {
                v.push(f);
            }
        }
        sys.fallbacks = Some(v.clone());
        v
    })
}

fn first_face(db: &fontdb::Database) -> Option<FaceRef> {
    let id = db.faces().next()?.id;
    parse_face(db, id)
}

fn load_face(db: &fontdb::Database, family: &str, style: i32) -> Option<FaceRef> {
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
    parse_face(db, id)
}

fn parse_face(db: &fontdb::Database, id: fontdb::ID) -> Option<FaceRef> {
    db.with_face_data(id, |data, index| {
        let settings = fontdue::FontSettings { collection_index: index, scale: 40.0, load_substitutions: false };
        fontdue::Font::from_bytes(data, settings).ok().map(Arc::new)
    })
    .flatten()
}
