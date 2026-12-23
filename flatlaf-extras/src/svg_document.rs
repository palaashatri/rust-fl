//! Loading and rendering of SVG documents, where colors can be changed while rendering.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::Color;
use resvg::usvg;
use tiny_skia::{Pixmap, Transform};

/// Color that replaces `currentColor` while parsing; unlikely to be used in icons.
const CURRENT_COLOR_MARKER: Color = Color::rgb(0x01, 0xfe, 0x7b);

/// Maximum number of color variants that are cached per document.
const MAX_VARIANTS: usize = 16;

/// Part of a normalized SVG document.
#[derive(Debug)]
enum Part {
    Text(String),
    /// Index into [`SvgDocument::colors`].
    Color(usize),
}

/// A parsed SVG document.
///
/// The document is normalized when loading: styles are resolved and all colors are known,
/// which allows replacing them (see [`SvgDocument::render`]).
pub struct SvgDocument {
    width: f32,
    height: f32,
    parts: Vec<Part>,
    /// colors used in the document
    colors: Vec<Color>,
    variants: RefCell<Vec<(Vec<Color>, Rc<usvg::Tree>)>>,
    rendered: RefCell<Vec<Rendered>>,
}

/// Cached image.
struct Rendered {
    colors: Vec<Color>,
    transform: [f32; 6],
    size: (u32, u32),
    image: Image,
}

impl std::fmt::Debug for SvgDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SvgDocument({}x{})", self.width, self.height)
    }
}

fn parse(data: &[u8], options: &usvg::Options) -> Result<usvg::Tree, String> {
    let fonts = usvg::FontdbResolver::new(flatlaf::fonts::font_database);
    let resolvers = usvg::Resolvers { font: &fonts, ..Default::default() };
    usvg::Tree::from_data(data, options, &resolvers).map_err(|e| e.to_string())
}

impl SvgDocument {
    /// Loads a document from SVG data (optionally compressed with gzip).
    pub fn load(data: &[u8]) -> Result<SvgDocument, String> {
        let options = usvg::Options {
            style_sheet: Some(format!("svg {{ color: {} }}", hex(CURRENT_COLOR_MARKER))),
            font_family: "SansSerif".to_string(),
            ..Default::default()
        };
        let tree = parse(data, &options)?;
        let (width, height) = (tree.size().width(), tree.size().height());
        let normalized = tree.to_string(&usvg::WriteOptions::default());
        let (parts, colors) = split_colors(&normalized);
        Ok(SvgDocument { width, height, parts, colors, variants: RefCell::default(), rendered: RefCell::default() })
    }
    pub fn width(&self) -> f32 {
        self.width
    }
    pub fn height(&self) -> f32 {
        self.height
    }

    /// Tree with replaced colors.
    fn variant(&self, colors: &[Color]) -> Option<Rc<usvg::Tree>> {
        if let Some((_, t)) = self.variants.borrow().iter().find(|(c, _)| c == colors) {
            return Some(t.clone());
        }
        let mut s = String::new();
        for p in &self.parts {
            match p {
                Part::Text(t) => s.push_str(t),
                Part::Color(i) => {
                    let c = colors[*i];
                    if c.is_opaque() {
                        s.push_str(&hex(c));
                    } else {
                        s.push_str(&format!("rgba({},{},{},{})", c.red(), c.green(), c.blue(), c.alpha() as f32 / 255.0));
                    }
                }
            }
        }
        let tree = Rc::new(parse(s.as_bytes(), &usvg::Options::default()).ok()?);
        let mut variants = self.variants.borrow_mut();
        if variants.len() >= MAX_VARIANTS {
            variants.remove(0);
        }
        variants.push((colors.to_vec(), tree.clone()));
        Some(tree)
    }

    /// Paints the document at `(0, 0)` of the user space.
    ///
    /// `current` is used for `currentColor`; `filter` is invoked for each color
    /// of the document and returns the color that is used for painting.
    pub fn render(&self, g: &mut Graphics2D, current: Color, filter: &dyn Fn(Color) -> Color) {
        let mut mapped: HashMap<Color, Color> = HashMap::new();
        let colors: Vec<Color> = self
            .colors
            .iter()
            .map(|c| *mapped.entry(*c).or_insert_with(|| filter(if *c == CURRENT_COLOR_MARKER { current } else { *c })))
            .collect();

        // bounds in device space
        let t = g.transform();
        let mut bounds: Option<(f32, f32, f32, f32)> = None;
        for (x, y) in [(0.0, 0.0), (self.width, 0.0), (0.0, self.height), (self.width, self.height)] {
            let mut p = tiny_skia::Point::from_xy(x, y);
            t.map_point(&mut p);
            let b = bounds.get_or_insert((p.x, p.y, p.x, p.y));
            *b = (b.0.min(p.x), b.1.min(p.y), b.2.max(p.x), b.3.max(p.y));
        }
        let Some((x1, y1, x2, y2)) = bounds else { return };
        let (x, y) = ((x1 + 0.001).floor(), (y1 + 0.001).floor());
        let size = (((x2 - 0.001).ceil() - x).max(1.0) as u32, ((y2 - 0.001).ceil() - y).max(1.0) as u32);
        let local = t.post_translate(-x, -y);
        let transform = [local.sx, local.kx, local.ky, local.sy, local.tx, local.ty];

        let cached = self.rendered.borrow().iter().find(|r| r.colors == colors && r.transform == transform && r.size == size).map(|r| r.image.clone());
        let image = match cached {
            Some(i) => i,
            None => {
                let Some(tree) = self.variant(&colors) else { return };
                let Some(mut pixmap) = Pixmap::new(size.0, size.1) else { return };
                resvg::render(&tree, local, &mut pixmap.as_mut());
                let image = Image::from_pixmap(pixmap);
                // do not cache large images
                if size.0 <= 256 && size.1 <= 256 {
                    let mut rendered = self.rendered.borrow_mut();
                    if rendered.len() >= MAX_VARIANTS {
                        rendered.remove(0);
                    }
                    rendered.push(Rendered { colors, transform, size, image: image.clone() });
                }
                image
            }
        };
        g.with_saved(|g| {
            g.set_transform(Transform::identity());
            g.draw_image(&image, x, y);
        });
    }
}

fn hex(c: Color) -> String {
    format!("#{:06x}", c.rgb_u32() & 0xffffff)
}

/// Splits a normalized SVG document at its colors.
fn split_colors(svg: &str) -> (Vec<Part>, Vec<Color>) {
    let mut parts = Vec::new();
    let mut colors: Vec<Color> = Vec::new();
    let mut rest = svg;
    let mut text = String::new();
    // normalized documents contain colors only in this format
    while let Some(i) = rest.find("=\"#") {
        let start = i + 2;
        let attribute = rest[..i].rsplit([' ', '\n']).next().unwrap_or_default();
        let value = &rest[start..start + rest[start..].find('"').unwrap_or(0)];
        let is_color = matches!(attribute, "fill" | "stroke" | "stop-color" | "flood-color" | "lighting-color");
        let color = if is_color && value.len() == 7 { u32::from_str_radix(&value[1..], 16).ok() } else { None };
        text.push_str(&rest[..start]);
        if let Some(rgb) = color {
            let c = Color::from_rgb_u32(rgb);
            let index = colors.iter().position(|x| *x == c).unwrap_or_else(|| {
                colors.push(c);
                colors.len() - 1
            });
            parts.push(Part::Text(std::mem::take(&mut text)));
            parts.push(Part::Color(index));
        } else {
            text.push_str(value);
        }
        rest = &rest[start + value.len()..];
    }
    text.push_str(rest);
    parts.push(Part::Text(text));
    (parts, colors)
}
