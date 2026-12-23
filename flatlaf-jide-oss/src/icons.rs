//! Functions for icons and images (package `com.jidesoft.icons`).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::icons::{FlatIcon, Icon};
use flatlaf::ui::component::Kind;
use flatlaf::{ui_manager, Color, Component, Insets};

/// Applies a function to all pixels.
pub fn filter_image(i: &Image, mut f: impl FnMut(u32, u32, Color) -> Color) -> Image {
    let w = i.width().max(1);
    let pixels: Vec<u32> = i
        .to_argb()
        .into_iter()
        .enumerate()
        .map(|(n, p)| {
            let c = Color::rgba((p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8);
            let c = f(n as u32 % w, n as u32 / w, c);
            (c.a as u32) << 24 | (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32
        })
        .collect();
    Image::from_argb(i.width(), i.height(), &pixels).expect("number of pixels is unchanged")
}
fn map_rgb(c: Color, f: impl Fn(u8) -> f32) -> Color {
    let f = |v: u8| f(v).clamp(0.0, 255.0) as u8;
    Color::rgba(f(c.r), f(c.g), f(c.b), c.a)
}

/// Moves the colors towards white. JIDE uses 30 percent by default.
pub fn brighter_image(i: &Image, percent: u32) -> Image {
    filter_image(i, |_, _, c| map_rgb(c, |v| v as f32 + (255 - v) as f32 * percent as f32 / 100.0))
}
/// Moves the colors towards black.
pub fn darker_image(i: &Image, percent: u32) -> Image {
    filter_image(i, |_, _, c| map_rgb(c, |v| v as f32 * (1.0 - percent as f32 / 100.0)))
}
/// Replaces a color (`MaskFilter`).
pub fn mask_image(i: &Image, old: Color, new: Color) -> Image {
    filter_image(i, |_, _, c| if (c.r, c.g, c.b) == (old.r, old.g, old.b) { Color::rgba(new.r, new.g, new.b, c.a) } else { c })
}
/// Replaces black by white, for icons on a dark background.
pub fn negative_image(i: &Image) -> Image {
    mask_image(i, Color::BLACK, Color::WHITE)
}
/// Intensifies the parts of the colors that are contained in the tint. The area in the insets is not changed.
pub fn tinted_image(i: &Image, tint: Color, insets: Insets) -> Image {
    let (w, h) = (i.width() as i32, i.height() as i32);
    filter_image(i, |x, y, c| {
        let (x, y) = (x as i32, y as i32);
        if x < insets.left || y < insets.top || x >= w - insets.right || y >= h - insets.bottom {
            return c;
        }
        let f = |v: u8, t: u8| (v as f32 * (1.0 + t as f32 / 100.0)).min(255.0) as u8;
        Color::rgba(f(c.r, tint.r), f(c.g, tint.g), f(c.b, tint.b), c.a)
    })
}
/// Gray image with low contrast, for disabled icons.
pub fn gray_image(i: &Image) -> Image {
    filter_image(i, |_, _, c| {
        let gray = 0.30 * c.r as f32 + 0.59 * c.g as f32 + 0.11 * c.b as f32;
        map_rgb(c, |_| 128.0 + gray / 6.0)
    })
}

/// Paints an icon to an image.
pub fn icon_to_image(c: Option<Component>, icon: &dyn Icon) -> Option<Image> {
    Image::paint(icon.icon_width() as u32, icon.icon_height() as u32, |g| icon.paint_icon(c, g, 0, 0))
}
/// Creates an icon that paints an image, scaled to the given size.
pub fn image_icon(i: Image, width: i32, height: i32) -> FlatIcon {
    FlatIcon::new("jide.imageIcon", width, height, None, move |_, g| g.draw_image_scaled(&i, 0.0, 0.0, width as f32, height as f32))
}

/// An icon that is painted by a function.
struct PaintedIcon {
    width: i32,
    height: i32,
    #[allow(clippy::type_complexity)]
    paint: Box<dyn Fn(Option<Component>, &mut Graphics2D)>,
}

impl std::fmt::Debug for PaintedIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "PaintedIcon({}x{})", self.width, self.height)
    }
}

impl Icon for PaintedIcon {
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        g.save();
        g.translate_i(x, y);
        (self.paint)(c, g);
        g.restore();
    }
    fn icon_width(&self) -> i32 {
        self.width
    }
    fn icon_height(&self) -> i32 {
        self.height
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
fn painted(width: i32, height: i32, paint: impl Fn(Option<Component>, &mut Graphics2D) + 'static) -> Rc<dyn Icon> {
    Rc::new(PaintedIcon { width, height, paint: Box::new(paint) })
}

/// Rotates an icon clockwise. The size is only correct for multiples of 90 degrees.
pub fn rotated_icon(icon: Rc<dyn Icon>, degrees: f32) -> Rc<dyn Icon> {
    let (w, h) = (icon.icon_width(), icon.icon_height());
    let swap = (degrees / 90.0).round() as i32 % 2 != 0;
    let (rw, rh) = if swap { (h, w) } else { (w, h) };
    painted(rw, rh, move |c, g| {
        g.translate(rw as f32 / 2.0, rh as f32 / 2.0);
        g.rotate(degrees.to_radians());
        g.translate(-w as f32 / 2.0, -h as f32 / 2.0);
        icon.paint_icon(c, g, 0, 0);
    })
}
/// Scales an icon.
pub fn scaled_icon(icon: Rc<dyn Icon>, width: i32, height: i32) -> Rc<dyn Icon> {
    painted(width, height, move |c, g| {
        g.scale(width as f32 / icon.icon_width().max(1) as f32, height as f32 / icon.icon_height().max(1) as f32);
        icon.paint_icon(c, g, 0, 0);
    })
}
/// Part of an icon, e.g. of an image that contains several icons.
pub fn icon_part(icon: Rc<dyn Icon>, x: i32, y: i32, width: i32, height: i32) -> Rc<dyn Icon> {
    painted(width, height, move |c, g| {
        g.clip_rect_i(0, 0, width, height);
        icon.paint_icon(c, g, -x, -y);
    })
}
/// Paints an icon over another icon. `location` is `CENTER`, `NORTH`, `NORTH_EAST` etc. as in `SwingConstants`
/// (0 to 8, clockwise from north).
pub fn overlay_icons(icon: Rc<dyn Icon>, overlay: Rc<dyn Icon>, location: i32, insets: Insets) -> Rc<dyn Icon> {
    let (w, h) = (icon.icon_width(), icon.icon_height());
    let (ow, oh) = (overlay.icon_width(), overlay.icon_height());
    let x = match location {
        6..=8 => insets.left,
        2..=4 => w - insets.right - ow,
        _ => (w - ow) / 2,
    };
    let y = match location {
        1 | 2 | 8 => insets.top,
        4..=6 => h - insets.bottom - oh,
        _ => (h - oh) / 2,
    };
    painted(w, h, move |c, g| {
        icon.paint_icon(c, g, 0, 0);
        overlay.paint_icon(c, g, x, y);
    })
}
/// Places two icons side by side, or below each other. They are centered in the other direction.
pub fn combined_icon(a: Rc<dyn Icon>, b: Rc<dyn Icon>, horizontal: bool, gap: i32) -> Rc<dyn Icon> {
    let (aw, ah, bw, bh) = (a.icon_width(), a.icon_height(), b.icon_width(), b.icon_height());
    let (w, h) = if horizontal { (aw + gap + bw, ah.max(bh)) } else { (aw.max(bw), ah + gap + bh) };
    painted(w, h, move |c, g| {
        if horizontal {
            a.paint_icon(c, g, 0, (h - ah) / 2);
            b.paint_icon(c, g, aw + gap, (h - bh) / 2);
        } else {
            a.paint_icon(c, g, (w - aw) / 2, 0);
            b.paint_icon(c, g, (w - bw) / 2, ah + gap);
        }
    })
}
/// Applies a filter like [`gray_image`] to an icon.
pub fn filtered_icon(icon: Rc<dyn Icon>, filter: impl Fn(&Image) -> Image + 'static) -> Rc<dyn Icon> {
    let cache: RefCell<Option<Image>> = RefCell::default();
    let (w, h) = (icon.icon_width(), icon.icon_height());
    // twice the size for HiDPI screens
    painted(w, h, move |c, g| {
        let mut cache = cache.borrow_mut();
        if cache.is_none() {
            let i = Image::paint(w as u32 * 2, h as u32 * 2, |g| {
                g.scale(2.0, 2.0);
                icon.paint_icon(c, g, 0, 0);
            });
            *cache = i.map(|i| filter(&i));
        }
        if let Some(i) = &*cache {
            g.draw_image_scaled(i, 0.0, 0.0, w as f32, h as f32);
        }
    })
}

/// Image of a component. Use `scale` 2 for a high resolution.
pub fn component_image(c: Component, scale: f32) -> Option<Image> {
    Image::paint((c.width() as f32 * scale).ceil() as u32, (c.height() as f32 * scale).ceil() as u32, |g| {
        g.scale(scale, scale);
        c.paint(g);
    })
}
/// Image of a component that is not larger than the given size.
pub fn thumbnail(c: Component, width: u32, height: u32) -> Option<Image> {
    let i = component_image(c, 1.0)?;
    let f = (width as f64 / i.width() as f64).min(height as f64 / i.height() as f64).min(1.0);
    i.scaled_smooth(((i.width() as f64 * f) as u32).max(1), ((i.height() as f64 * f) as u32).max(1))
}

//---- IconSet ----

type IconLoader = Box<dyn Fn(&str, i32) -> Option<Rc<dyn Icon>>>;

struct IconSet {
    sizes: Vec<i32>,
    loader: IconLoader,
}

/// Icons with the same names in several styles and sizes (`IconSetManager`).
#[derive(Default)]
pub struct IconSetManager {
    sets: BTreeMap<String, IconSet>,
    active: Option<String>,
}

impl IconSetManager {
    pub fn new() -> IconSetManager {
        IconSetManager::default()
    }
    /// Adds a set. The function loads an icon with a name and one of the sizes. The first set is activated.
    pub fn add(&mut self, name: &str, sizes: &[i32], loader: impl Fn(&str, i32) -> Option<Rc<dyn Icon>> + 'static) {
        let mut sizes = sizes.to_vec();
        sizes.sort_unstable();
        self.sets.insert(name.to_string(), IconSet { sizes, loader: Box::new(loader) });
        self.active.get_or_insert_with(|| name.to_string());
    }
    pub fn remove(&mut self, name: &str) {
        self.sets.remove(name);
        if self.active.as_deref() == Some(name) {
            self.active = None;
        }
    }
    pub fn active_set(&self) -> Option<&str> {
        self.active.as_deref()
    }
    /// Does nothing if there is no such set.
    pub fn set_active_set(&mut self, name: &str) {
        if self.sets.contains_key(name) {
            self.active = Some(name.to_string());
        }
    }
    /// Icon of the active set. If the size is not available, then the next larger icon is scaled.
    pub fn icon(&self, name: &str, size: i32) -> Option<Rc<dyn Icon>> {
        let set = self.sets.get(self.active.as_ref()?)?;
        let available = set.sizes.iter().find(|s| **s >= size).or(set.sizes.last()).copied()?;
        let icon = (set.loader)(name, available)?;
        Some(if available == size { icon } else { scaled_icon(icon, size, size) })
    }
    /// Icon with another, smaller icon in a corner or at a side; see [`overlay_icons`].
    pub fn overlay_icon(&self, name: &str, size: i32, overlay_name: &str, overlay_size: i32, location: i32) -> Option<Rc<dyn Icon>> {
        Some(overlay_icons(self.icon(name, size)?, self.icon(overlay_name, overlay_size)?, location, Insets::default()))
    }
}

/// Icon for expanding and collapsing that is filled if the mouse is over the component (`RolloverIcon`).
pub fn expand_icon(expanded: bool) -> Rc<dyn Icon> {
    painted(9, 9, move |c, g| {
        let rollover = c.is_some_and(|c| c.kind().is_button() && c.is_rollover() || c.kind() == Kind::Button && c.is_armed());
        let color = if rollover { ui_manager::get_color("Tree.selectionBackground") } else { ui_manager::get_color("Tree.icon.expandedColor") };
        g.set_color(color.unwrap_or(Color::GRAY));
        g.set_antialiasing(true);
        let (xs, ys): ([f32; 3], [f32; 3]) = if expanded { ([7.5, 7.5, 1.5], [1.5, 7.5, 7.5]) } else { ([2.5, 7.0, 2.5], [0.5, 4.5, 8.5]) };
        if rollover || expanded {
            g.fill_polygon(&xs, &ys);
        } else {
            g.draw_polyline(&[xs[0], xs[1], xs[2], xs[0]], &[ys[0], ys[1], ys[2], ys[0]]);
        }
    })
}
