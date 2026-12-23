//! Header for dialogs (port of `FlatHeaderUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::ui::set_ui_class;
use flatlaf::graphics::{FontMetrics, Graphics2D, Paint};
use flatlaf::icons::Icon;
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::{install_opaque, ComponentUI, Kind};
use flatlaf::util::font::Font;
use flatlaf::util::ui_scale::{scale, scale_insets};
use flatlaf::{ui_manager, Color, Component, Dimension, Insets};


/// Side at which the icon of a [`JXHeader`] is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconPosition {
    Left,
    #[default]
    Right,
}

const TITLE_INSETS: Insets = Insets { top: 12, left: 12, bottom: 0, right: 11 };
const DESCRIPTION_INSETS: Insets = Insets { top: 0, left: 24, bottom: 12, right: 11 };
const ICON_INSETS: Insets = Insets { top: 12, left: 0, bottom: 11, right: 11 };

struct Data {
    title: Component,
    description: Component,
    icon: Component,
    description_text: RefCell<String>,
    icon_position: Cell<IconPosition>,
    title_font: RefCell<Option<Font>>,
    description_font: RefCell<Option<Font>>,
    title_foreground: Cell<Option<Color>>,
    description_foreground: Cell<Option<Color>>,
}

component_type! {
    /// Shows a title, a description and an icon; usually at the top of a dialog (`JXHeader`).
    JXHeader, Data
}

impl JXHeader {
    pub fn new(title: &str, description: &str) -> JXHeader {
        let c = Component::new_raw(Kind::Custom("HeaderUI"));
        let h = JXHeader::attach(
            c,
            Data {
                title: Component::label(title),
                description: Component::panel(crate::VerticalLayout::new(0)),
                icon: Component::label(""),
                description_text: RefCell::new(description.to_string()),
                icon_position: Cell::default(),
                title_font: RefCell::default(),
                description_font: RefCell::default(),
                title_foreground: Cell::default(),
                description_foreground: Cell::default(),
            },
        );
        let d = h.data.description;
        d.set_ui_factory(|_| Rc::new(DescriptionUI));
        c.add(h.data.title);
        c.add(d);
        c.add(h.data.icon);
        set_ui_class(c, "HeaderUI", |_| Rc::new(FlatHeaderUI));
        h
    }
    pub fn with_icon(title: &str, description: &str, icon: Option<Rc<dyn Icon>>) -> JXHeader {
        let h = JXHeader::new(title, description);
        h.set_icon(icon);
        h
    }

    pub fn title(&self) -> String {
        self.data.title.text()
    }
    pub fn set_title(&self, s: &str) {
        self.data.title.set_text(s);
    }
    pub fn description(&self) -> String {
        self.data.description_text.borrow().clone()
    }
    pub fn set_description(&self, s: &str) {
        *self.data.description_text.borrow_mut() = s.to_string();
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn icon(&self) -> Option<Rc<dyn Icon>> {
        self.data.icon.icon()
    }
    pub fn set_icon(&self, icon: Option<Rc<dyn Icon>>) {
        self.data.icon.set_icon(icon);
        self.component.revalidate();
    }
    pub fn icon_position(&self) -> IconPosition {
        self.data.icon_position.get()
    }
    pub fn set_icon_position(&self, p: IconPosition) {
        self.data.icon_position.set(p);
        self.component.revalidate();
    }
    pub fn set_title_font(&self, f: Option<Font>) {
        *self.data.title_font.borrow_mut() = f;
        self.update_labels();
    }
    pub fn set_description_font(&self, f: Option<Font>) {
        *self.data.description_font.borrow_mut() = f;
        self.update_labels();
    }
    pub fn set_title_foreground(&self, c: Option<Color>) {
        self.data.title_foreground.set(c);
        self.update_labels();
    }
    pub fn set_description_foreground(&self, c: Option<Color>) {
        self.data.description_foreground.set(c);
        self.update_labels();
    }
    fn update_labels(&self) {
        let d = &self.data;
        let foreground = ui_manager::get_color("Label.foreground");
        d.title.set_font_ex(d.title_font.borrow().clone().or_else(|| ui_manager::get_font("JXHeader.titleFont")), false);
        d.title.set_foreground_ex(d.title_foreground.get().or(foreground), false);
        d.description.set_font_ex(d.description_font.borrow().clone().or_else(|| ui_manager::get_font("JXHeader.descriptionFont")), false);
        d.description.set_foreground_ex(d.description_foreground.get().or(foreground), false);
        self.component.revalidate();
        self.component.repaint();
    }

    /// Horizontal space used for the icon at the left and the right side.
    fn icon_space(&self) -> (i32, i32) {
        let i = scale_insets(ICON_INSETS);
        let right_gap = scale(TITLE_INSETS.right);
        let w = self.icon().map_or(0, |icon| icon.icon_width());
        let left = (self.icon_position() == IconPosition::Left) == self.component.is_left_to_right();
        match (w, left) {
            (0, _) => (0, 0),
            (w, true) => (w + i.width() + right_gap, 0),
            (w, false) => (0, w + i.width()),
        }
    }
}

/// Breaks a text into lines that are not wider than the given width.
fn wrap_lines(fm: &FontMetrics, text: &str, width: i32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split(' ') {
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && fm.string_width(&longer) > width {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = longer;
            }
        }
        lines.push(line);
    }
    lines
}

/// Paints the word wrapped description.
struct DescriptionUI;

impl ComponentUI for DescriptionUI {
    fn install_ui(&self, c: Component) {
        c.set_opaque(false);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(h) = c.parent().and_then(JXHeader::of) else { return };
        let fm = c.font_metrics();
        let lines = wrap_lines(&fm, &h.description(), c.width());
        let mut y = ((c.height() - lines.len() as i32 * fm.height()) / 2).max(0) + fm.ascent();
        if let Some(fg) = c.foreground() {
            g.set_color(fg);
        }
        g.set_font(&c.font_or_default());
        for l in lines {
            let x = if c.is_left_to_right() { 0 } else { c.width() - fm.string_width(&l) };
            fuu::draw_string(Some(c), g, &l, x, y);
            y += fm.height();
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let h = c.parent().and_then(JXHeader::of)?;
        let fm = c.font_metrics();
        let lines = wrap_lines(&fm, &h.description(), i32::MAX);
        Some(Dimension::new(lines.iter().map(|l| fm.string_width(l)).max().unwrap_or(0), lines.len() as i32 * fm.height()))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Delegate for headers.
pub struct FlatHeaderUI;

impl FlatHeaderUI {
    fn size(&self, h: &JXHeader, description: Dimension) -> Dimension {
        let title = h.data.title.preferred_size();
        let (ti, di, ii) = (scale_insets(TITLE_INSETS), scale_insets(DESCRIPTION_INSETS), scale_insets(ICON_INSETS));
        let (left, right) = h.icon_space();
        let icon_height = h.icon().map_or(0, |i| i.icon_height() + ii.height());
        let width = (title.width + ti.width()).max(description.width + di.width()) + left + right;
        let height = (ti.height() + title.height + di.height() + description.height).max(icon_height);
        fuu::add_insets_dim(Dimension::new(width, height), h.component.insets())
    }
}

impl ComponentUI for FlatHeaderUI {
    fn install_ui(&self, c: Component) {
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("JXHeader.background").or_else(|| ui_manager::get_color("Panel.background")), true);
        }
        install_opaque(c, true);
        if let Some(h) = JXHeader::of(c) {
            h.update_labels();
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            let bg = c.background().unwrap_or(Color::rgb(255, 255, 255));
            let start = ui_manager::get_color("JXHeader.startBackground").unwrap_or(bg);
            let old = g.paint().clone();
            g.set_paint(Paint::Gradient { x1: 0.0, y1: 0.0, color1: start, x2: c.width() as f32, y2: 0.0, color2: bg });
            g.fill_rect(0, 0, c.width(), c.height());
            g.set_paint(old);
        }
    }
    fn paint(&self, _g: &mut Graphics2D, _c: Component) {}
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let h = JXHeader::of(c)?;
        // use the current width to compute the height of a wrapped description
        let mut d = h.data.description.preferred_size();
        let (left, right) = h.icon_space();
        let avail = c.width() - c.insets().width() - left - right - scale_insets(DESCRIPTION_INSETS).width();
        if avail > 0 && d.width > avail {
            let fm = h.data.description.font_metrics();
            d.height = wrap_lines(&fm, &h.description(), avail).len() as i32 * fm.height();
        }
        Some(self.size(&h, d))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        let h = JXHeader::of(c)?;
        let fm = h.data.description.font_metrics();
        Some(self.size(&h, Dimension::new(0, fm.height())))
    }
    fn layout(&self, c: Component) -> bool {
        let Some(h) = JXHeader::of(c) else { return false };
        let r = c.local_bounds().inset(c.insets());
        let (left, right) = h.icon_space();
        let (ti, di, ii) = (scale_insets(TITLE_INSETS), scale_insets(DESCRIPTION_INSETS), scale_insets(ICON_INSETS));
        let ltr = c.is_left_to_right();
        // insets are swapped for right-to-left
        let x = |i: Insets| if ltr { i.left } else { i.right };
        let title_height = h.data.title.preferred_size().height;
        h.data.title.set_bounds_xywh(r.x + left + x(ti), r.y + ti.top, r.width - left - right - ti.width(), title_height);
        let y = r.y + ti.height() + title_height + di.top;
        h.data.description.set_bounds_xywh(r.x + left + x(di), y, r.width - left - right - di.width(), (r.y + r.height - di.bottom - y).max(0));
        let icon = h.data.icon;
        icon.set_visible(h.icon().is_some());
        let (w, height) = h.icon().map_or((0, 0), |i| (i.icon_width(), i.icon_height()));
        let icon_x = if left > 0 { r.x + ii.right } else { r.x + r.width - ii.right - w };
        icon.set_bounds_xywh(icon_x, r.y + ii.top, w, height);
        true
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
