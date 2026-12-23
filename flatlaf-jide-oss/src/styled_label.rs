//! Labels with parts of the text painted in other fonts and colors.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{FontMetrics, Graphics2D};
use flatlaf::swing::constants::{BOTTOM, CENTER, LEADING, LEFT, RIGHT, TOP, TRAILING};
use flatlaf::ui::{install_border, install_colors_and_font, install_opaque, ComponentUI};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension};

/// Style of a part of the text of a [`StyledLabel`]. Indices are in characters.
#[derive(Clone, Debug, Default)]
pub struct StyleRange {
    pub start: usize,
    /// `None` for all remaining characters
    pub length: Option<usize>,
    /// `Font::PLAIN`, `Font::BOLD` and `Font::ITALIC`
    pub font_style: i32,
    pub font_color: Option<Color>,
    pub background_color: Option<Color>,
    /// combination of the constants below
    pub additional_style: u32,
    /// color of lines
    pub line_color: Option<Color>,
    /// divisor for the font size of superscript and subscript text (default is 1.5)
    pub font_shrink_ratio: Option<f32>,
}

impl StyleRange {
    pub const STRIKE_THROUGH: u32 = 0x1;
    pub const DOUBLE_STRIKE_THROUGH: u32 = 0x2;
    pub const WAVED: u32 = 0x4;
    pub const UNDERLINED: u32 = 0x8;
    pub const DOTTED: u32 = 0x10;
    pub const SUPERSCRIPT: u32 = 0x20;
    pub const SUBSCRIPT: u32 = 0x40;

    pub fn new(start: usize, length: usize) -> StyleRange {
        StyleRange { start, length: Some(length), ..StyleRange::default() }
    }
    pub fn font_style(mut self, style: i32) -> StyleRange {
        self.font_style = style;
        self
    }
    pub fn color(mut self, color: Color) -> StyleRange {
        self.font_color = Some(color);
        self
    }
    pub fn background(mut self, color: Color) -> StyleRange {
        self.background_color = Some(color);
        self
    }
    pub fn style(mut self, additional_style: u32) -> StyleRange {
        self.additional_style = additional_style;
        self
    }
    pub fn line_color(mut self, color: Color) -> StyleRange {
        self.line_color = Some(color);
        self
    }
    fn has(&self, style: u32) -> bool {
        self.additional_style & style != 0
    }
}

pub(crate) struct Data {
    ranges: RefCell<Vec<StyleRange>>,
    ignore_colors: Cell<bool>,
}

component_type! {
    /// A label with parts of the text painted in other fonts and colors (`StyledLabel`).
    StyledLabel, Data
}

impl StyledLabel {
    pub fn new(text: &str) -> StyledLabel {
        let c = Component::label(text);
        let l = StyledLabel::attach(c, Data { ranges: RefCell::default(), ignore_colors: Cell::default() });
        c.set_ui_factory(|_| Rc::new(StyledLabelUI));
        l
    }
    pub fn style_ranges(&self) -> Vec<StyleRange> {
        self.data.ranges.borrow().clone()
    }
    pub fn set_style_ranges(&self, mut ranges: Vec<StyleRange>) {
        ranges.sort_by_key(|r| r.start);
        *self.data.ranges.borrow_mut() = ranges;
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn add_style_range(&self, range: StyleRange) {
        let mut r = self.style_ranges();
        r.push(range);
        self.set_style_ranges(r);
    }
    pub fn clear_style_ranges(&self) {
        self.set_style_ranges(Vec::new());
    }

    /// Whether the text and line colors of the style ranges are ignored, e.g. for selected items in lists.
    pub fn is_ignore_color_settings(&self) -> bool {
        self.data.ignore_colors.get()
    }
    pub fn set_ignore_color_settings(&self, v: bool) {
        self.data.ignore_colors.set(v);
        self.component.repaint();
    }

    /// Splits the text into parts with the same style.
    fn runs(&self) -> Vec<Run> {
        let font = self.component.font_or_default();
        let text: Vec<char> = self.component.text().chars().collect();
        let mut v = Vec::new();
        let mut add = |from: usize, to: usize, style: StyleRange| {
            if from < to {
                let mut f = font.derive_style(font.style() | style.font_style);
                if style.has(StyleRange::SUPERSCRIPT | StyleRange::SUBSCRIPT) {
                    f = f.derive_size((f.size2d() / style.font_shrink_ratio.unwrap_or(1.5)).round());
                }
                let fm = FontMetrics::new(&f);
                let text: String = text[from..to].iter().collect();
                v.push(Run { width: fm.string_width(&text), text, fm, style });
            }
        };
        let mut pos = 0;
        for r in self.data.ranges.borrow().iter() {
            let start = r.start.max(pos).min(text.len());
            let end = r.length.map_or(text.len(), |l| r.start + l).min(text.len());
            add(pos, start, StyleRange::default());
            add(start, end, r.clone());
            pos = pos.max(start).max(end);
        }
        add(pos, text.len(), StyleRange::default());
        v
    }
}

struct Run {
    text: String,
    width: i32,
    fm: FontMetrics,
    style: StyleRange,
}

/// Delegate for [`StyledLabel`]s.
pub struct StyledLabelUI;

impl StyledLabelUI {
    fn text_size(c: Component) -> Dimension {
        let fm = c.font_metrics();
        let w = StyledLabel::of(c).map_or(0, |l| l.runs().iter().map(|r| r.width).sum());
        Dimension::new(w, fm.height() + scale(1))
    }
    /// Paints a run and returns the x coordinate of the next run.
    fn paint_run(g: &mut Graphics2D, c: Component, run: &Run, x: i32, baseline: i32, fm: &FontMetrics, disabled: Option<Color>) {
        let s = &run.style;
        let one = scale(1);
        let w = run.width;
        let colors = !StyledLabel::of(c).is_some_and(|l| l.is_ignore_color_settings());
        if let Some(bg) = s.background_color {
            g.set_color(bg);
            g.fill_rect(x, baseline - fm.ascent(), w, fm.height());
        }
        let Some(fg) = (if c.is_enabled() { s.font_color.filter(|_| colors).or_else(|| c.foreground()) } else { disabled }) else { return };
        g.set_color(fg);
        g.set_font(run.fm.font());
        let y = if s.has(StyleRange::SUPERSCRIPT) { baseline - (fm.ascent() - run.fm.ascent()) } else { baseline };
        g.draw_string_i(&run.text, x, y);
        // lines
        g.set_color(s.line_color.filter(|_| colors && c.is_enabled()).unwrap_or(fg));
        let strike = y - run.fm.ascent() / 3;
        if s.has(StyleRange::STRIKE_THROUGH) {
            g.fill_rect(x, strike, w, one);
        }
        if s.has(StyleRange::DOUBLE_STRIKE_THROUGH) {
            g.fill_rect(x, strike - one, w, one);
            g.fill_rect(x, strike + one, w, one);
        }
        if s.has(StyleRange::UNDERLINED) {
            g.fill_rect(x, y + one, w, one);
        }
        if s.has(StyleRange::DOTTED) {
            for dx in (0..w).step_by(4 * one as usize) {
                g.fill_rect(x + dx, y + one, (2 * one).min(w - dx), 2 * one);
            }
        }
        if s.has(StyleRange::WAVED) {
            for dx in (0..w).step_by(one as usize) {
                let dy = [2, 1, 0, 1][(dx / one % 4) as usize];
                g.fill_rect(x + dx, y + one + dy * one, one, one);
            }
        }
    }
}

impl ComponentUI for StyledLabelUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "Label.");
        install_border(c, "Label.");
        install_opaque(c, false);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(l) = StyledLabel::of(c) else { return };
        let i = c.insets();
        let (vw, vh) = (c.width() - i.width(), c.height() - i.height());
        let gap = c.prop_int("iconTextGap");
        let size = Self::text_size(c);
        let icon = c.icon();
        let icon_w = icon.as_ref().map_or(0, |i| i.icon_width() + gap);
        let ltr = c.is_left_to_right();
        let free_w = vw - size.width - icon_w;
        let mut x = i.left
            + match c.prop_int("horizontalAlignment") {
                LEFT => 0,
                RIGHT => free_w,
                CENTER => free_w / 2,
                LEADING if ltr => 0,
                TRAILING if !ltr => 0,
                _ => free_w,
            };
        let align_y = |h: i32| match c.prop_int("verticalAlignment") {
            TOP => i.top,
            BOTTOM => i.top + vh - h,
            _ => i.top + (vh - h) / 2,
        };
        if let Some(icon) = icon {
            icon.paint_icon(Some(c), g, x, align_y(icon.icon_height()));
            x += icon_w;
        }
        let fm = c.font_metrics();
        let baseline = align_y(size.height) + fm.ascent();
        let disabled = ui_manager::get_color("Label.disabledForeground");
        for r in l.runs() {
            Self::paint_run(g, c, &r, x, baseline, &fm, disabled);
            x += r.width;
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let (i, d) = (c.insets(), Self::text_size(c));
        let (iw, ih) = c.icon().map_or((0, 0), |i| (i.icon_width() + c.prop_int("iconTextGap"), i.icon_height()));
        Some(Dimension::new(d.width + iw + i.width(), d.height.max(ih) + i.height()))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn baseline(&self, c: Component, _w: i32, h: i32) -> i32 {
        let i = c.insets();
        i.top + (h - i.height() - Self::text_size(c).height) / 2 + c.font_metrics().ascent()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
