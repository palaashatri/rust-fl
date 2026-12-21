//! Basic geometry types (ports of `java.awt.Insets`, `Dimension`, `Point`, `Rectangle`).

/// Insets of a border or component (top, left, bottom, right).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Insets {
    pub top: i32,
    pub left: i32,
    pub bottom: i32,
    pub right: i32,
}

impl Insets {
    pub const ZERO: Insets = Insets { top: 0, left: 0, bottom: 0, right: 0 };

    pub const fn new(top: i32, left: i32, bottom: i32, right: i32) -> Insets {
        Insets { top, left, bottom, right }
    }
    pub const fn uniform(v: i32) -> Insets {
        Insets { top: v, left: v, bottom: v, right: v }
    }
    pub fn width(&self) -> i32 {
        self.left + self.right
    }
    pub fn height(&self) -> i32 {
        self.top + self.bottom
    }
    pub fn add(&self, o: Insets) -> Insets {
        Insets::new(self.top + o.top, self.left + o.left, self.bottom + o.bottom, self.right + o.right)
    }
    pub fn is_empty(&self) -> bool {
        *self == Insets::ZERO
    }
}

impl std::fmt::Display for Insets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{},{},{}", self.top, self.left, self.bottom, self.right)
    }
}

/// Width and height.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Dimension {
    pub width: i32,
    pub height: i32,
}

impl Dimension {
    pub const ZERO: Dimension = Dimension { width: 0, height: 0 };
    pub const fn new(width: i32, height: i32) -> Dimension {
        Dimension { width, height }
    }
    /// Maximum of width and height.
    pub fn union(self, d: Dimension) -> Dimension {
        Dimension::new(self.width.max(d.width), self.height.max(d.height))
    }
}

impl std::fmt::Display for Dimension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.width, self.height)
    }
}

/// Integer point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }
}

/// Integer rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Rectangle {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rectangle {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Rectangle {
        Rectangle { x, y, width, height }
    }
    pub fn from_size(d: Dimension) -> Rectangle {
        Rectangle::new(0, 0, d.width, d.height)
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }
    pub fn contains_point(&self, p: Point) -> bool {
        self.contains(p.x, p.y)
    }
    pub fn is_empty(&self) -> bool {
        self.width <= 0 || self.height <= 0
    }
    pub fn right(&self) -> i32 {
        self.x + self.width
    }
    pub fn bottom(&self) -> i32 {
        self.y + self.height
    }
    pub fn center_x(&self) -> f32 {
        self.x as f32 + self.width as f32 / 2.0
    }
    pub fn center_y(&self) -> f32 {
        self.y as f32 + self.height as f32 / 2.0
    }
    pub fn size(&self) -> Dimension {
        Dimension::new(self.width, self.height)
    }
    pub fn location(&self) -> Point {
        Point::new(self.x, self.y)
    }
    pub fn translated(&self, dx: i32, dy: i32) -> Rectangle {
        Rectangle::new(self.x + dx, self.y + dy, self.width, self.height)
    }
    /// Shrinks the rectangle by the given insets.
    pub fn inset(&self, i: Insets) -> Rectangle {
        Rectangle::new(self.x + i.left, self.y + i.top, self.width - i.left - i.right, self.height - i.top - i.bottom)
    }
    pub fn grow(&self, h: i32, v: i32) -> Rectangle {
        Rectangle::new(self.x - h, self.y - v, self.width + 2 * h, self.height + 2 * v)
    }
    pub fn intersection(&self, o: &Rectangle) -> Rectangle {
        let x1 = self.x.max(o.x);
        let y1 = self.y.max(o.y);
        let x2 = self.right().min(o.right());
        let y2 = self.bottom().min(o.bottom());
        Rectangle::new(x1, y1, (x2 - x1).max(0), (y2 - y1).max(0))
    }
    pub fn intersects(&self, o: &Rectangle) -> bool {
        !self.intersection(o).is_empty()
    }
    pub fn union(&self, o: &Rectangle) -> Rectangle {
        if self.is_empty() {
            return *o;
        }
        if o.is_empty() {
            return *self;
        }
        let x1 = self.x.min(o.x);
        let y1 = self.y.min(o.y);
        let x2 = self.right().max(o.right());
        let y2 = self.bottom().max(o.bottom());
        Rectangle::new(x1, y1, x2 - x1, y2 - y1)
    }
}

/// Float rectangle (like `Rectangle2D.Float`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> RectF {
        RectF { x, y, width, height }
    }
    pub fn from_rect(r: Rectangle) -> RectF {
        RectF::new(r.x as f32, r.y as f32, r.width as f32, r.height as f32)
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }
}
