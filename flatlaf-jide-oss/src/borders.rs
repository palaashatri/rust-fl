//! Borders that are painted only at some sides, and borders with an icon.

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Paint, Path2D, Shape};
use flatlaf::icons::Icon;
use flatlaf::swing::constants::{BOTTOM, CENTER, LEADING, LEFT, TOP, TRAILING};
use flatlaf::ui::border::Border;
use flatlaf::ui::titled_border::TitledBorder;
use flatlaf::util::ui_scale::{scale, scale_insets};
use flatlaf::{ui_manager, Color, Component, Insets};

/// Sides of a border (`PartialSide`). Values can be combined.
pub mod side {
    pub const NORTH: i32 = 1;
    pub const SOUTH: i32 = 2;
    pub const EAST: i32 = 4;
    pub const WEST: i32 = 8;
    pub const HORIZONTAL: i32 = NORTH | SOUTH;
    pub const VERTICAL: i32 = EAST | WEST;
    pub const ALL: i32 = HORIZONTAL | VERTICAL;
}
use side::*;

fn side_insets(sides: i32, t: i32) -> Insets {
    let at = |s| if sides & s != 0 { t } else { 0 };
    Insets::new(at(NORTH), at(WEST), at(SOUTH), at(EAST))
}

macro_rules! side_methods {
    () => {
        /// Combination of the constants in [`side`].
        pub fn sides(&self) -> i32 {
            self.sides.get()
        }
        pub fn set_sides(&self, sides: i32) {
            self.sides.set(sides);
        }
    };
}

/// A line at some sides of a component (`PartialLineBorder`), optionally with rounded corners.
#[derive(Debug)]
pub struct PartialLineBorder {
    color: Color,
    thickness: i32,
    sides: Cell<i32>,
    corner_size: Cell<i32>,
}

impl PartialLineBorder {
    pub fn new(color: Color, thickness: i32, sides: i32) -> PartialLineBorder {
        PartialLineBorder { color, thickness, sides: Cell::new(sides), corner_size: Cell::new(0) }
    }
    /// Lines at all sides with rounded corners (e.g. 5).
    pub fn rounded(color: Color, thickness: i32, corner_size: i32) -> PartialLineBorder {
        PartialLineBorder { color, thickness, sides: Cell::new(ALL), corner_size: Cell::new(corner_size) }
    }
    side_methods!();
    /// Size of rounded corners; zero if not rounded. Only used if all sides are painted.
    pub fn rounded_corner_size(&self) -> i32 {
        self.corner_size.get()
    }
    pub fn set_rounded_corner_size(&self, v: i32) {
        self.corner_size.set(v);
    }
}

impl Border for PartialLineBorder {
    fn border_insets(&self, _c: Component) -> Insets {
        side_insets(self.sides.get(), scale(self.thickness))
    }
    fn paint_border(&self, _c: Component, g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32) {
        let t = scale(self.thickness);
        let (sides, arc) = (self.sides.get(), scale(self.corner_size.get()) as f32);
        g.set_color(self.color);
        if sides == ALL && arc > 0.0 {
            let (x, y, w, h, t) = (x as f32, y as f32, w as f32, h as f32, t as f32);
            let mut p = Path2D::even_odd();
            p.append(&Shape::round_rect(x, y, w, h, arc, arc));
            let inner = (arc - t).max(0.0);
            p.append(&Shape::round_rect(x + t, y + t, w - 2.0 * t, h - 2.0 * t, inner, inner));
            g.with_saved(|g| {
                g.set_antialiasing(true);
                g.fill(&Shape::Path(p));
            });
            return;
        }
        if sides & NORTH != 0 {
            g.fill_rect(x, y, w, t);
        }
        if sides & SOUTH != 0 {
            g.fill_rect(x, y + h - t, w, t);
        }
        if sides & WEST != 0 {
            g.fill_rect(x, y, t, h);
        }
        if sides & EAST != 0 {
            g.fill_rect(x + w - t, y, t, h);
        }
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// An etched line at some sides of a component (`PartialEtchedBorder`).
#[derive(Debug)]
pub struct PartialEtchedBorder {
    raised: bool,
    colors: Option<(Color, Color)>,
    sides: Cell<i32>,
    rounded: Cell<bool>,
}

impl PartialEtchedBorder {
    /// A lowered line.
    pub fn new(sides: i32) -> PartialEtchedBorder {
        PartialEtchedBorder { raised: false, colors: None, sides: Cell::new(sides), rounded: Cell::new(false) }
    }
    pub fn raised(sides: i32) -> PartialEtchedBorder {
        PartialEtchedBorder { raised: true, ..PartialEtchedBorder::new(sides) }
    }
    pub fn with_colors(highlight: Color, shadow: Color, sides: i32) -> PartialEtchedBorder {
        PartialEtchedBorder { colors: Some((highlight, shadow)), ..PartialEtchedBorder::new(sides) }
    }
    side_methods!();
    /// Whether the pixels at the corners are omitted. Only used if all sides are painted.
    pub fn is_rounded_corners(&self) -> bool {
        self.rounded.get()
    }
    pub fn set_rounded_corners(&self, v: bool) {
        self.rounded.set(v);
    }
    fn colors(&self, c: Component) -> (Color, Color) {
        self.colors.unwrap_or_else(|| {
            let bg = c.background().unwrap_or(Color::rgb(0xee, 0xee, 0xee));
            (bg.brighter(), bg.darker())
        })
    }
}

impl Border for PartialEtchedBorder {
    fn border_insets(&self, _c: Component) -> Insets {
        side_insets(self.sides.get(), 2 * scale(1))
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32) {
        let (highlight, shadow) = self.colors(c);
        let (outer, inner) = if self.raised { (highlight, shadow) } else { (shadow, highlight) };
        let t = scale(1);
        let sides = self.sides.get();
        let gap = if self.rounded.get() && sides == ALL { t } else { 0 };
        for (color, d) in [(inner, t), (outer, 0)] {
            g.set_color(color);
            // a rectangle, which is one line smaller than the border and moved by one line for the second color
            let (x, y, w, h) = (x + d, y + d, w - t, h - t);
            if sides & NORTH != 0 {
                g.fill_rect(x + gap, y, w - 2 * gap, t);
            }
            if sides & SOUTH != 0 {
                g.fill_rect(x + gap, y + h - t, w - 2 * gap, t);
            }
            if sides & WEST != 0 {
                g.fill_rect(x, y + gap, t, h - 2 * gap);
            }
            if sides & EAST != 0 {
                g.fill_rect(x + w - t, y + gap, t, h - 2 * gap);
            }
        }
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Lines at some sides of a component, which are filled with a gradient along the line
/// (`PartialGradientLineBorder`).
#[derive(Debug)]
pub struct PartialGradientLineBorder {
    colors: Vec<Color>,
    thickness: i32,
    sides: Cell<i32>,
}

impl PartialGradientLineBorder {
    pub fn new(colors: Vec<Color>, thickness: i32, sides: i32) -> PartialGradientLineBorder {
        PartialGradientLineBorder { colors, thickness, sides: Cell::new(sides) }
    }
    side_methods!();
    fn paint(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> Option<Paint> {
        let (x1, y1, x2, y2) = (x1 as f32, y1 as f32, x2 as f32, y2 as f32);
        match self.colors[..] {
            [] => None,
            [c] => Some(Paint::Color(c)),
            [c1, c2] => Some(Paint::Gradient { x1, y1, color1: c1, x2, y2, color2: c2 }),
            _ => {
                let last = (self.colors.len() - 1) as f32;
                let fractions = (0..self.colors.len()).map(|i| i as f32 / last).collect();
                Some(Paint::LinearGradient { x1, y1, x2, y2, fractions, colors: self.colors.clone() })
            }
        }
    }
}

impl Border for PartialGradientLineBorder {
    fn border_insets(&self, _c: Component) -> Insets {
        side_insets(self.sides.get(), scale(self.thickness))
    }
    fn paint_border(&self, _c: Component, g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32) {
        let t = scale(self.thickness);
        let sides = self.sides.get();
        g.save();
        if let Some(p) = self.paint(x, y, x, y + h).filter(|_| sides & VERTICAL != 0) {
            g.set_paint(p);
            if sides & WEST != 0 {
                g.fill_rect(x, y, t, h);
            }
            if sides & EAST != 0 {
                g.fill_rect(x + w - t, y, t, h);
            }
        }
        if let Some(p) = self.paint(x, y, x + w, y).filter(|_| sides & HORIZONTAL != 0) {
            g.set_paint(p);
            if sides & NORTH != 0 {
                g.fill_rect(x, y, w, t);
            }
            if sides & SOUTH != 0 {
                g.fill_rect(x, y + h - t, w, t);
            }
        }
        g.restore();
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Paints an icon in the insets of a component (`IconBorder`).
#[derive(Debug)]
pub struct IconBorder {
    icon: Rc<dyn Icon>,
    insets: Option<Insets>,
    horizontal: Cell<i32>,
    vertical: Cell<i32>,
}

impl IconBorder {
    /// The icon is at the right side. The vertical alignment is `TOP`, `CENTER` or `BOTTOM`.
    pub fn new(icon: Rc<dyn Icon>, vertical_alignment: i32) -> IconBorder {
        IconBorder { icon, insets: None, horizontal: Cell::new(TRAILING), vertical: Cell::new(vertical_alignment) }
    }
    /// The icon is painted in the left or right inset if there is one, otherwise in the top or bottom inset.
    pub fn with_insets(icon: Rc<dyn Icon>, insets: Insets) -> IconBorder {
        let horizontal = match insets {
            Insets { left: 1.., right: 0, .. } => LEADING,
            Insets { left: 0, right: 0, .. } => CENTER,
            _ => TRAILING,
        };
        let vertical = if insets.left > 0 || insets.right > 0 { CENTER } else if insets.top > 0 { TOP } else { BOTTOM };
        IconBorder { icon, insets: Some(insets), horizontal: Cell::new(horizontal), vertical: Cell::new(vertical) }
    }
    pub fn horizontal_icon_alignment(&self) -> i32 {
        self.horizontal.get()
    }
    /// `LEFT`, `CENTER`, `RIGHT`, `LEADING` or `TRAILING`
    pub fn set_horizontal_icon_alignment(&self, v: i32) {
        self.horizontal.set(v);
    }
    pub fn vertical_icon_alignment(&self) -> i32 {
        self.vertical.get()
    }
    pub fn set_vertical_icon_alignment(&self, v: i32) {
        self.vertical.set(v);
    }
    fn at_left(&self, c: Component) -> bool {
        let h = self.horizontal.get();
        h == LEFT || h == if c.is_left_to_right() { LEADING } else { TRAILING }
    }
}

impl Border for IconBorder {
    fn border_insets(&self, c: Component) -> Insets {
        if let Some(i) = self.insets {
            return scale_insets(i);
        }
        let w = self.icon.icon_width();
        if self.at_left(c) {
            Insets::new(0, w, 0, 0)
        } else {
            Insets::new(0, 0, 0, w)
        }
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32) {
        let (iw, ih) = (self.icon.icon_width(), self.icon.icon_height());
        let i = self.border_insets(c);
        // centered in the inset, but always completely visible
        let left = x + ((i.left - iw) / 2).max(0);
        let right = x + w - iw - ((i.right - iw) / 2).max(0);
        let ix = if self.at_left(c) {
            left
        } else if self.horizontal.get() == CENTER {
            x + (w - iw) / 2
        } else {
            right
        };
        let iy = match self.vertical.get() {
            TOP => y + ((i.top - ih) / 2).max(0),
            BOTTOM => y + h - ih - ((i.bottom - ih) / 2).max(0),
            _ => y + (h - ih) / 2,
        };
        self.icon.paint_icon(Some(c), g, ix, iy);
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A titled border with the title at the start of the border (`JideTitledBorder`). Looks good with a border that is
/// painted only at the top side, e.g. `titled_border("Title", Rc::new(PartialEtchedBorder::new(side::NORTH)))`.
pub fn titled_border(title: &str, border: Rc<dyn Border>) -> TitledBorder {
    TitledBorder::new(title).with_border(border).with_text_inset(0)
}

/// Color for lines, which is used by separators and gradients.
pub(crate) fn line_color() -> Color {
    ["Separator.foreground", "controlShadow"].iter().find_map(|k| ui_manager::get_color(k)).unwrap_or(Color::rgb(0xa9, 0xa9, 0xa9))
}
