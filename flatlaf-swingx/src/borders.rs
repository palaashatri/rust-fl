//! Borders (`org.jdesktop.swingx.border`).

use std::cell::RefCell;
use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::icons::Icon;
use flatlaf::ui::border::Border;
use flatlaf::{Color, Component, Insets, Rectangle};

/// Shadow at some sides of a component (`DropShadowBorder`).
#[derive(Clone, Debug)]
pub struct DropShadowBorder {
    pub color: Color,
    pub size: i32,
    pub opacity: f32,
    /// Size of the round corners
    pub corner_size: i32,
    pub top: bool,
    pub left: bool,
    pub bottom: bool,
    pub right: bool,
    cache: RefCell<Option<Cached>>,
}

#[derive(Clone, Debug)]
struct Cached {
    key: (Color, i32, u32, i32),
    pieces: Rc<Pieces>,
}

#[derive(Debug)]
struct Pieces {
    top_left: Image,
    top_right: Image,
    bottom_left: Image,
    bottom_right: Image,
}

impl Default for DropShadowBorder {
    fn default() -> DropShadowBorder {
        DropShadowBorder::new(Color::BLACK, 5)
    }
}

impl DropShadowBorder {
    /// Shadow at the bottom and at the right side.
    pub fn new(color: Color, size: i32) -> DropShadowBorder {
        DropShadowBorder { color, size, opacity: 0.5, corner_size: 12, top: false, left: false, bottom: true, right: true, cache: RefCell::default() }
    }
    pub fn with_opacity(self, opacity: f32) -> DropShadowBorder {
        DropShadowBorder { opacity, ..self }
    }
    pub fn with_corner_size(self, corner_size: i32) -> DropShadowBorder {
        DropShadowBorder { corner_size, ..self }
    }
    pub fn with_sides(self, top: bool, left: bool, bottom: bool, right: bool) -> DropShadowBorder {
        DropShadowBorder { top, left, bottom, right, ..self }
    }

    /// Creates the corners from a blurred circle.
    fn create(&self) -> Option<Pieces> {
        const SAMPLES: usize = 8;
        let (n, s) = (self.size.max(1) as usize, self.corner_size.max(1) as usize + 2);
        // coverage of the pixels by the circle
        let r = (self.corner_size.max(1) as f32 + 1.0) / 2.0;
        let mut mask = vec![0f32; s * s];
        for y in 0..s * SAMPLES {
            for x in 0..s * SAMPLES {
                let d = |v: usize| (v as f32 + 0.5) / SAMPLES as f32 - r - 0.25;
                if d(x).hypot(d(y)) <= r {
                    mask[y / SAMPLES * s + x / SAMPLES] += 1.0 / (SAMPLES * SAMPLES) as f32;
                }
            }
        }
        // average of a square with `n` pixels that is partly outside of the circle
        let corner = |right: bool, bottom: bool| {
            let cells = |flip: bool, k: usize| (0..=k.min(s - 1)).map(move |i| if flip { s - 1 - i } else { i });
            // the circle does not reach the last column
            let skip = |flip: bool| usize::from(flip);
            let mut argb = Vec::with_capacity(n * n);
            for y in 0..n {
                for x in 0..n {
                    let (kx, ky) = (if right { n - 1 - x } else { x }, if bottom { n - 1 - y } else { y });
                    let sum: f32 = cells(bottom, ky + skip(bottom)).map(|v| cells(right, kx + skip(right)).map(|u| mask[v * s + u]).sum::<f32>()).sum();
                    let a = sum / (n * n) as f32 * self.opacity.clamp(0.0, 1.0) * 255.0;
                    argb.push(u32::from_be_bytes([a as u8, self.color.r, self.color.g, self.color.b]));
                }
            }
            Image::from_argb(n as u32, n as u32, &argb)
        };
        Some(Pieces { top_left: corner(false, false)?, top_right: corner(true, false)?, bottom_left: corner(false, true)?, bottom_right: corner(true, true)? })
    }
    fn pieces(&self) -> Option<Rc<Pieces>> {
        let key = (self.color, self.size, self.opacity.to_bits(), self.corner_size);
        if let Some(c) = self.cache.borrow().as_ref().filter(|c| c.key == key) {
            return Some(c.pieces.clone());
        }
        let pieces = Rc::new(self.create()?);
        *self.cache.borrow_mut() = Some(Cached { key, pieces: pieces.clone() });
        Some(pieces)
    }
}

impl Border for DropShadowBorder {
    fn border_insets(&self, _c: Component) -> Insets {
        let f = |v: bool| if v { self.size } else { 0 };
        Insets::new(f(self.top), f(self.left), f(self.bottom), f(self.right))
    }
    fn paint_border(&self, _c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        let n = self.size;
        let Some(p) = self.pieces().filter(|_| n > 0) else { return };
        let whole = Rectangle::new(0, 0, n, n);
        // the shadow starts later at sides without shadow
        let (x1, x2) = (if self.left { x } else { x + n }, if self.right { x + width } else { x + width - n });
        let (y1, y2) = (if self.top { y } else { y + 2 }, if self.bottom { y + height } else { y + height - n });
        let mut draw = |i: &Image, dx: i32, dy: i32| g.draw_image_region(i, Rectangle::new(dx, dy, n, n), whole);
        if self.top || self.left {
            draw(&p.top_left, x1.min(if self.left { x } else { x1 }), y1);
        }
        if self.top || self.right {
            draw(&p.top_right, x2 - n, y1);
        }
        if self.bottom || self.left {
            draw(&p.bottom_left, x1, y2 - n);
        }
        if self.bottom || self.right {
            draw(&p.bottom_right, x2 - n, y2 - n);
        }
        // sides
        let mut side = |i: &Image, dst: Rectangle, src: Rectangle| g.draw_image_region(i, dst, src);
        if self.top {
            side(&p.top_left, Rectangle::new(x1 + n, y1, x2 - x1 - 2 * n, n), Rectangle::new(n - 1, 0, 1, n));
        }
        if self.bottom {
            side(&p.bottom_right, Rectangle::new(x1 + n, y2 - n, x2 - x1 - 2 * n, n), Rectangle::new(0, 0, 1, n));
        }
        if self.left {
            side(&p.top_left, Rectangle::new(x1, y1 + n, n, y2 - y1 - 2 * n), Rectangle::new(0, n - 1, n, 1));
        }
        if self.right {
            side(&p.bottom_right, Rectangle::new(x2 - n, y1 + n, n, y2 - y1 - 2 * n), Rectangle::new(0, 0, n, 1));
        }
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Icon at the left or right side of a component (`IconBorder`).
#[derive(Clone, Debug)]
pub struct IconBorder {
    pub icon: Rc<dyn Icon>,
    /// Whether the icon is at the end of the line.
    pub trailing: bool,
    pub padding: i32,
}

impl IconBorder {
    pub fn new(icon: Rc<dyn Icon>) -> IconBorder {
        IconBorder { icon, trailing: true, padding: 4 }
    }
    fn is_right(&self, c: Component) -> bool {
        self.trailing == c.is_left_to_right()
    }
}

impl Border for IconBorder {
    fn border_insets(&self, c: Component) -> Insets {
        let w = self.icon.icon_width() + 2 * self.padding;
        if self.is_right(c) { Insets::new(0, 0, 0, w) } else { Insets::new(0, w, 0, 0) }
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        let ix = if self.is_right(c) { x + width - self.icon.icon_width() - self.padding } else { x + self.padding };
        self.icon.paint_icon(Some(c), g, ix, y + (height - self.icon.icon_height()) / 2);
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Border with repeated icons (`MatteBorderExt`).
///
/// The icons are for: top left, top, top right, right, bottom right, bottom, bottom left, left.
/// A single icon is used for the whole border.
#[derive(Clone, Debug)]
pub struct MatteBorderExt {
    pub insets: Insets,
    pub icons: Vec<Rc<dyn Icon>>,
}

impl MatteBorderExt {
    pub fn new(insets: Insets, icons: Vec<Rc<dyn Icon>>) -> MatteBorderExt {
        MatteBorderExt { insets, icons }
    }
}

impl Border for MatteBorderExt {
    fn border_insets(&self, _c: Component) -> Insets {
        self.insets
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        let i = self.insets;
        let tile = |g: &mut Graphics2D, icon: &Rc<dyn Icon>, r: Rectangle, origin: (i32, i32)| {
            let (iw, ih) = (icon.icon_width(), icon.icon_height());
            if iw <= 0 || ih <= 0 || r.width <= 0 || r.height <= 0 {
                return;
            }
            g.with_saved(|g| {
                g.clip_rect_i(r.x, r.y, r.width, r.height);
                for ty in (r.y - (r.y - origin.1).rem_euclid(ih)..r.y + r.height).step_by(ih as usize) {
                    for tx in (r.x - (r.x - origin.0).rem_euclid(iw)..r.x + r.width).step_by(iw as usize) {
                        icon.paint_icon(Some(c), g, tx, ty);
                    }
                }
            });
        };
        let (right, bottom) = (x + width - i.right, y + height - i.bottom);
        let (w, h) = (width - i.width(), height - i.height());
        if let [icon] = &self.icons[..] {
            for r in [Rectangle::new(x, y, width, i.top), Rectangle::new(x, y, i.left, height), Rectangle::new(x, bottom, width, i.bottom), Rectangle::new(right, y, i.right, height)] {
                tile(g, icon, r, (x, y));
            }
            return;
        }
        let areas = [
            Rectangle::new(x, y, i.left, i.top),
            Rectangle::new(x + i.left, y, w, i.top),
            Rectangle::new(right, y, i.right, i.top),
            Rectangle::new(right, y + i.top, i.right, h),
            Rectangle::new(right, bottom, i.right, i.bottom),
            Rectangle::new(x + i.left, bottom, w, i.bottom),
            Rectangle::new(x, bottom, i.left, i.bottom),
            Rectangle::new(x, y + i.top, i.left, h),
        ];
        for (k, (icon, r)) in self.icons.iter().zip(areas).enumerate() {
            if k > 0 {
                tile(g, icon, r, (r.x, r.y));
            } else {
                // the icon in the top left corner is not repeated
                g.with_saved(|g| {
                    g.clip_rect_i(r.x, r.y, r.width, r.height);
                    icon.paint_icon(Some(c), g, r.x, r.y);
                });
            }
        }
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
