//! Border with a title (`javax.swing.border.TitledBorder`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::border::Border;
use crate::defaults::ui_manager;
use crate::graphics::{FontMetrics, Graphics2D, Path2D, Shape};
use crate::swing::html::HtmlView;
use crate::ui::component::Component;
use crate::ui::flat_ui_utils;
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::{Color, Font};

/// Space between the border and the bounds of the component.
const EDGE_SPACING: i32 = 2;
/// Space between the border and the title, and between the border and the contents.
const TEXT_SPACING: i32 = 2;
/// Default horizontal inset of titles at the left or right side.
const TEXT_INSET_H: i32 = 5;

/// Horizontal position of the title.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleJustification {
    Left,
    Center,
    Right,
    #[default]
    Leading,
    Trailing,
}

/// Vertical position of the title.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitlePosition {
    AboveTop,
    #[default]
    Top,
    BelowTop,
    AboveBottom,
    Bottom,
    BelowBottom,
}

/// Paints a border and a title, which may be HTML. Border, font and color of the title are taken from the UI defaults
/// `TitledBorder.border`, `TitledBorder.font` and `TitledBorder.titleColor` if not set.
#[derive(Debug)]
pub struct TitledBorder {
    title: RefCell<String>,
    border: RefCell<Option<Rc<dyn Border>>>,
    justification: Cell<TitleJustification>,
    position: Cell<TitlePosition>,
    font: RefCell<Option<Font>>,
    color: Cell<Option<Color>>,
    text_inset: Cell<i32>,
}

impl Default for TitledBorder {
    fn default() -> TitledBorder {
        TitledBorder {
            title: RefCell::default(),
            border: RefCell::default(),
            justification: Cell::default(),
            position: Cell::default(),
            font: RefCell::default(),
            color: Cell::default(),
            text_inset: Cell::new(TEXT_INSET_H),
        }
    }
}

impl TitledBorder {
    pub fn new(title: &str) -> TitledBorder {
        let b = TitledBorder::default();
        b.set_title(title);
        b
    }
    pub fn with_border(self, b: Rc<dyn Border>) -> TitledBorder {
        *self.border.borrow_mut() = Some(b);
        self
    }
    pub fn with_justification(self, j: TitleJustification) -> TitledBorder {
        self.justification.set(j);
        self
    }
    pub fn with_position(self, p: TitlePosition) -> TitledBorder {
        self.position.set(p);
        self
    }
    pub fn with_font(self, f: Font) -> TitledBorder {
        *self.font.borrow_mut() = Some(f);
        self
    }
    pub fn with_color(self, c: Color) -> TitledBorder {
        self.color.set(Some(c));
        self
    }
    /// Space between the title and the left or right end of the border (default is 5).
    pub fn with_text_inset(self, inset: i32) -> TitledBorder {
        self.text_inset.set(inset);
        self
    }
    pub fn title(&self) -> String {
        self.title.borrow().clone()
    }
    pub fn set_title(&self, t: &str) {
        *self.title.borrow_mut() = t.to_string();
    }

    fn border(&self) -> Option<Rc<dyn Border>> {
        self.border.borrow().clone().or_else(|| ui_manager::get_border("TitledBorder.border"))
    }
    fn font(&self, c: Component) -> Option<Font> {
        self.font.borrow().clone().or_else(|| ui_manager::get_font("TitledBorder.font")).or_else(|| c.font())
    }
    fn title_size(&self, c: Component) -> Dimension {
        let Some(f) = self.font(c) else { return Dimension::default() };
        if let Some(v) = HtmlView::get(&self.title.borrow(), &f) {
            return Dimension::new(v.width, v.height);
        }
        let fm = FontMetrics::new(&f);
        Dimension::new(fm.string_width(&self.title.borrow()), fm.height())
    }
    /// Nested titled borders do not have additional space.
    fn edge(b: &Option<Rc<dyn Border>>) -> i32 {
        if b.as_ref().is_some_and(|b| b.as_any().is::<TitledBorder>()) {
            0
        } else {
            EDGE_SPACING
        }
    }
    fn inner_insets(b: &Option<Rc<dyn Border>>, c: Component) -> Insets {
        b.as_ref().map(|b| b.border_insets(c)).unwrap_or_default()
    }

    /// Bounds of the border and vertical location of the title.
    #[allow(clippy::too_many_arguments)]
    fn vertical_layout(&self, edge: i32, i: Insets, size: Dimension, x: i32, y: i32, w: i32, h: i32) -> (Rectangle, i32) {
        let mut br = Rectangle::new(x + edge, y + edge, w - 2 * edge, h - 2 * edge);
        let label_y = match self.position.get() {
            TitlePosition::AboveTop => {
                let d = size.height - edge;
                br.y += d;
                br.height -= d;
                y
            }
            TitlePosition::Top => {
                let d = edge + i.top / 2 - size.height / 2;
                if d < edge {
                    br.y -= d;
                    br.height += d;
                    y
                } else {
                    y + d
                }
            }
            TitlePosition::BelowTop => y + i.top + edge,
            TitlePosition::AboveBottom => y + h - size.height - i.bottom - edge,
            TitlePosition::Bottom => {
                let d = edge + (i.bottom - size.height) / 2;
                if d < edge {
                    br.height += d;
                    y + h - size.height
                } else {
                    y + h - size.height - d
                }
            }
            TitlePosition::BelowBottom => {
                br.height -= size.height - edge;
                y + h - size.height
            }
        };
        (br, label_y)
    }
}

impl Border for TitledBorder {
    fn border_insets(&self, c: Component) -> Insets {
        let b = self.border();
        let mut i = Self::inner_insets(&b, c);
        if self.title.borrow().is_empty() {
            return i;
        }
        let edge = Self::edge(&b);
        let h = self.title_size(c).height;
        match self.position.get() {
            TitlePosition::AboveTop => i.top += h - edge,
            TitlePosition::Top => i.top = i.top.max(h - edge),
            TitlePosition::BelowTop => i.top += h,
            TitlePosition::AboveBottom => i.bottom += h,
            TitlePosition::Bottom => i.bottom = i.bottom.max(h - edge),
            TitlePosition::BelowBottom => i.bottom += h - edge,
        }
        let s = edge + TEXT_SPACING;
        Insets::new(i.top + s, i.left + s, i.bottom + s, i.right + s)
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, w: i32, h: i32) {
        let border = self.border();
        let title = self.title();
        if title.is_empty() {
            if let Some(b) = border {
                b.paint_border(c, g, x, y, w, h);
            }
            return;
        }
        let edge = Self::edge(&border);
        let i = Self::inner_insets(&border, c);
        let size = self.title_size(c);

        let position = self.position.get();
        let (br, label_y) = self.vertical_layout(edge, i, size, x, y, w, h);

        // horizontal position of title
        let on_line = matches!(position, TitlePosition::Top | TitlePosition::Bottom | TitlePosition::AboveTop | TitlePosition::BelowBottom);
        let (il, ir) = if on_line { (0, 0) } else { (i.left, i.right) };
        let (il, ir) = (il + edge + self.text_inset.get(), ir + edge + self.text_inset.get());
        let label_w = size.width.min(w - il - ir);
        let ltr = c.is_left_to_right();
        let label_x = match (self.justification.get(), ltr) {
            (TitleJustification::Left, _) | (TitleJustification::Leading, true) | (TitleJustification::Trailing, false) => x + il,
            (TitleJustification::Center, _) => x + (w - label_w) / 2,
            _ => x + w - ir - label_w,
        };

        if let Some(b) = border {
            if matches!(position, TitlePosition::Top | TitlePosition::Bottom) {
                // do not paint the border behind the title
                let mut p = Path2D::even_odd();
                p.append(&Shape::rect(x as f32, y as f32, w as f32, h as f32));
                p.append(&Shape::rect((label_x - TEXT_SPACING) as f32, label_y as f32, (label_w + 2 * TEXT_SPACING) as f32, size.height as f32));
                g.save();
                g.clip(&Shape::Path(p));
                b.paint_border(c, g, br.x, br.y, br.width, br.height);
                g.restore();
            } else {
                b.paint_border(c, g, br.x, br.y, br.width, br.height);
            }
        }
        let Some(f) = self.font(c) else { return };
        g.set_color(self.color.get().or_else(|| ui_manager::get_color("TitledBorder.titleColor")).or_else(|| c.foreground()).unwrap_or(Color::BLACK));
        if let Some(v) = HtmlView::get(&title, &f) {
            v.paint(g, Rectangle::new(label_x, label_y, label_w, size.height), g.color(), true);
            return;
        }
        let fm = FontMetrics::new(&f);
        let t = flat_ui_utils::clip_string_if_necessary(&fm, &title, label_w);
        g.set_font(&f);
        flat_ui_utils::draw_string(Some(c), g, &t, label_x, label_y + fm.ascent());
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        let Some(f) = self.font(c).filter(|_| !self.title.borrow().is_empty()) else { return -1 };
        let border = self.border();
        let (_, y) = self.vertical_layout(Self::edge(&border), Self::inner_insets(&border, c), self.title_size(c), 0, 0, w, h);
        y + HtmlView::get(&self.title.borrow(), &f).map_or_else(|| FontMetrics::new(&f).ascent(), |v| v.baseline())
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
