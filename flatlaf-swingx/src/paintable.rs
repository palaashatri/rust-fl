//! Components with painters for background and foreground, translucent panels, and labels with
//! rotated or wrapped text (`JXPanel`, `JXButton`, `JXLabel`).

use std::cell::{Cell, RefCell};
use std::f64::consts::PI;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::icons::Icon;
use flatlaf::swing::constants::{BOTTOM, CENTER, LEADING, RIGHT, TOP, TRAILING};
use flatlaf::swing::scroll::{set_scrollable, Scrollable};
use flatlaf::ui::component::SizeKind;
use flatlaf::ui::flat::label::{state_icon, FlatLabelUI};
use flatlaf::ui::flat_ui_utils::subtract_insets;
use flatlaf::ui::LayoutManager;
use flatlaf::util::ui_scale::scale;
use flatlaf::{Component, Dimension, Rectangle, Value};

use crate::painter::Painter;

type OptPainter = Option<Rc<dyn Painter>>;

/// Painters of a component (interface `BackgroundPaintable`).
struct Painters {
    background: RefCell<OptPainter>,
    foreground: RefCell<OptPainter>,
    paint_border_insets: Cell<bool>,
    /// whether the background is already painted
    content_only: Cell<bool>,
    /// painter of the component that was replaced
    replaced: RefCell<Option<flatlaf::ui::component::Painter>>,
}

const KEY: &str = "__flatlaf.swingx.painters";

fn find(c: Component) -> Option<Rc<Painters>> {
    match c.client_property(KEY) {
        Value::Object(o) => o.downcast::<Painters>().ok(),
        _ => None,
    }
}
fn painters(c: Component) -> Rc<Painters> {
    find(c).unwrap_or_else(|| {
        let p = Rc::new(Painters { background: RefCell::default(), foreground: RefCell::default(), paint_border_insets: Cell::new(true), content_only: Cell::default(), replaced: RefCell::default() });
        c.put_client_property(KEY, Value::Object(p.clone()));
        p
    })
}

/// The painter set with [`set_background_painter`].
pub fn background_painter(c: Component) -> OptPainter {
    find(c)?.background.borrow().clone()
}
/// Sets a painter that is painted over the background color (if the component is opaque) and
/// below the content. Buttons do not paint their usual background then.
pub fn set_background_painter(c: Component, p: OptPainter) {
    change(c, |x| *x.background.borrow_mut() = p);
}
/// The painter set with [`set_foreground_painter`].
pub fn foreground_painter(c: Component) -> OptPainter {
    find(c)?.foreground.borrow().clone()
}
/// Sets a painter for the content. Text and icon of the component are used as mask, so that
/// for example texts can be filled with gradients.
pub fn set_foreground_painter(c: Component, p: OptPainter) {
    change(c, |x| *x.foreground.borrow_mut() = p);
}
/// Whether the area of the border is painted by the background painter too (default).
pub fn is_paint_border_insets(c: Component) -> bool {
    find(c).is_none_or(|p| p.paint_border_insets.get())
}
pub fn set_paint_border_insets(c: Component, v: bool) {
    painters(c).paint_border_insets.set(v);
    c.repaint();
}

fn change(c: Component, f: impl FnOnce(&Painters)) {
    let p = painters(c);
    let used = |p: &Painters| p.background.borrow().is_some() || p.foreground.borrow().is_some();
    let before = used(&p);
    f(&p);
    match (before, used(&p)) {
        (false, true) => {
            *p.replaced.borrow_mut() = c.painter();
            c.set_painter(paint);
        }
        (true, false) => c.replace_painter(p.replaced.take()),
        _ => c.repaint(),
    }
}

/// Whether a component must not paint its background at the moment.
pub(crate) fn is_content_only(c: Component) -> bool {
    find(c).is_some_and(|p| p.content_only.get())
}

/// Paints into an image with the resolution of the screen.
pub(crate) fn layer(g: &Graphics2D, w: i32, h: i32, f: impl FnOnce(&mut Graphics2D)) -> Option<Image> {
    let s = g.scale_factor();
    let px = |v: i32| (v as f32 * s).ceil().max(0.0) as u32;
    Image::paint(px(w), px(h), |g| {
        g.scale(s, s);
        f(g);
    })
}

fn paint(g: &mut Graphics2D, c: Component) {
    let p = painters(c);
    let (w, h) = (c.width(), c.height());
    let content = |g: &mut Graphics2D, all: bool| {
        p.content_only.set(!all);
        match (&*p.replaced.borrow(), c.ui()) {
            (Some(p), _) => p(g, c),
            (None, Some(ui)) if all => ui.update(g, c),
            (None, Some(ui)) => ui.paint(g, c),
            _ => {}
        }
        p.content_only.set(false);
    };
    let background = p.background.borrow().clone();
    if let Some(b) = &background {
        if let Some(bg) = c.background().filter(|_| c.is_opaque()) {
            g.set_color(bg);
            g.fill_rect(0, 0, w, h);
        }
        let r = if p.paint_border_insets.get() { c.local_bounds() } else { subtract_insets(c.local_bounds(), c.insets()) };
        if r.width > 0 && r.height > 0 {
            g.with_saved(|g| {
                g.translate_i(r.x, r.y);
                g.clip_rect_i(0, 0, r.width, r.height);
                b.paint(g, Some(c), r.width, r.height);
            });
        }
        if let Some(fg) = c.foreground() {
            g.set_color(fg);
        }
    }
    content(g, background.is_none());

    let Some(f) = p.foreground.borrow().clone() else { return };
    let mask = layer(g, w, h, |g| {
        g.set_font(&c.font_or_default());
        content(g, false);
    });
    let fill = layer(g, w, h, |g| f.paint(g, Some(c), w, h));
    if let Some(i) = mask.zip(fill).and_then(|(mask, fill)| masked(&fill, &mask)) {
        let s = g.scale_factor();
        g.draw_image_scaled(&i, 0.0, 0.0, i.width() as f32 / s, i.height() as f32 / s);
    }
}

/// Multiplies the alpha of an image with the alpha of another image of same size.
fn masked(image: &Image, mask: &Image) -> Option<Image> {
    let alpha = |p: u32| p >> 24;
    let argb: Vec<u32> = image.to_argb().iter().zip(mask.to_argb()).map(|(p, m)| (alpha(*p) * alpha(m) / 255) << 24 | p & 0xffffff).collect();
    Image::from_argb(image.width(), image.height(), &argb)
}

//---- JXPanel ----

/// How the size of a panel in a scroll pane depends on the viewport (`ScrollableSizeHint`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollableSizeHint {
    /// Preferred size.
    None,
    /// Size of the viewport.
    #[default]
    Fit,
    /// Size of the viewport, but not smaller than the minimum size.
    MinimumStretch,
    /// Size of the viewport, but not smaller than the preferred size.
    PreferredStretch,
}

impl ScrollableSizeHint {
    fn tracks(self, viewport: i32, minimum: impl Fn() -> i32, preferred: impl Fn() -> i32) -> bool {
        match self {
            ScrollableSizeHint::None => false,
            ScrollableSizeHint::Fit => true,
            ScrollableSizeHint::MinimumStretch => viewport > minimum(),
            ScrollableSizeHint::PreferredStretch => viewport > preferred(),
        }
    }
}

struct PanelData {
    alpha: Cell<f32>,
    inherit_alpha: Cell<bool>,
    width_hint: Cell<ScrollableSizeHint>,
    height_hint: Cell<ScrollableSizeHint>,
}

component_type! {
    /// A panel with background painter, which can be translucent with all its children, and
    /// which adapts to the size of scroll panes (`JXPanel`).
    JXPanel, PanelData
}

struct PanelScrollable(Rc<PanelData>);

impl Scrollable for PanelScrollable {
    fn preferred_viewport_size(&self, c: Component) -> Dimension {
        c.preferred_size()
    }
    fn unit_increment(&self, _c: Component, visible: Rectangle, orientation: i32, _direction: i32) -> i32 {
        (if orientation == flatlaf::swing::constants::VERTICAL { visible.height } else { visible.width }) / 10
    }
    fn tracks_width(&self, c: Component, viewport: Dimension) -> bool {
        self.0.width_hint.get().tracks(viewport.width, || c.minimum_size().width, || c.preferred_size().width)
    }
    fn tracks_height(&self, c: Component, viewport: Dimension) -> bool {
        self.0.height_hint.get().tracks(viewport.height, || c.minimum_size().height, || c.preferred_size().height)
    }
}

impl JXPanel {
    pub fn new(layout: Rc<dyn LayoutManager>) -> JXPanel {
        JXPanel::wrap(Component::panel(layout))
    }
    /// Adds the features of this type to a panel.
    pub fn wrap(c: Component) -> JXPanel {
        let data = PanelData { alpha: Cell::new(1.0), inherit_alpha: Cell::new(true), width_hint: Cell::default(), height_hint: Cell::default() };
        let p = JXPanel::attach(c, data);
        set_scrollable(c, Some(Rc::new(PanelScrollable(p.data.clone()))));
        p
    }
    pub fn background_painter(&self) -> Option<Rc<dyn Painter>> {
        background_painter(self.component)
    }
    pub fn set_background_painter(&self, p: Option<Rc<dyn Painter>>) {
        set_background_painter(self.component, p);
    }
    pub fn is_paint_border_insets(&self) -> bool {
        is_paint_border_insets(self.component)
    }
    pub fn set_paint_border_insets(&self, v: bool) {
        set_paint_border_insets(self.component, v);
    }

    pub fn alpha(&self) -> f32 {
        self.data.alpha.get()
    }
    /// Opacity of the panel with all its children (0-1).
    pub fn set_alpha(&self, alpha: f32) {
        self.data.alpha.set(alpha.clamp(0.0, 1.0));
        self.component.set_paint_filter((alpha < 1.0).then(|| {
            let data = self.data.clone();
            let f: flatlaf::ui::component::PaintFilter = Rc::new(move |g, c, paint| {
                let p = JXPanel { component: c, data: data.clone() };
                // the parents are painted translucent too
                let parents = p.inherited_alpha();
                let alpha = if data.inherit_alpha.get() && parents > 0.0 { (data.alpha.get() / parents).min(1.0) } else { data.alpha.get() };
                paint_translucent(g, c, alpha, paint);
            });
            f
        }));
    }
    /// Whether the panel is at least as translucent as the panels that contain it.
    pub fn is_inherit_alpha(&self) -> bool {
        self.data.inherit_alpha.get()
    }
    pub fn set_inherit_alpha(&self, v: bool) {
        self.data.inherit_alpha.set(v);
        self.component.repaint();
    }
    fn inherited_alpha(&self) -> f32 {
        self.component.ancestor_matching(|a| JXPanel::of(a).is_some()).and_then(JXPanel::of).map_or(1.0, |p| p.effective_alpha())
    }
    /// Opacity that takes the parent panels into account.
    pub fn effective_alpha(&self) -> f32 {
        let own = self.alpha();
        if self.is_inherit_alpha() {
            own.min(self.inherited_alpha())
        } else {
            own
        }
    }

    pub fn scrollable_width_hint(&self) -> ScrollableSizeHint {
        self.data.width_hint.get()
    }
    pub fn set_scrollable_width_hint(&self, h: ScrollableSizeHint) {
        self.data.width_hint.set(h);
        self.component.revalidate();
    }
    pub fn scrollable_height_hint(&self) -> ScrollableSizeHint {
        self.data.height_hint.get()
    }
    pub fn set_scrollable_height_hint(&self, h: ScrollableSizeHint) {
        self.data.height_hint.set(h);
        self.component.revalidate();
    }
}

/// Paints the component into an image, which is drawn translucent.
pub(crate) fn paint_translucent(g: &mut Graphics2D, c: Component, alpha: f32, paint: &dyn Fn(&mut Graphics2D)) {
    if alpha >= 1.0 {
        return paint(g);
    }
    if let Some(i) = layer(g, c.width(), c.height(), paint).filter(|_| alpha > 0.0) {
        g.with_saved(|g| {
            let s = g.scale_factor();
            g.set_alpha(g.alpha() * alpha);
            g.draw_image_scaled(&i, 0.0, 0.0, i.width() as f32 / s, i.height() as f32 / s);
        });
    }
}

//---- JXButton ----

struct NoData;

component_type! {
    /// A button with painters for background and content (`JXButton`).
    JXButton, NoData
}

impl JXButton {
    pub fn new(text: &str) -> JXButton {
        JXButton::attach(Component::button(text), NoData)
    }
    pub fn with_icon(text: &str, icon: Rc<dyn Icon>) -> JXButton {
        let b = JXButton::new(text);
        b.set_icon(Some(icon));
        b
    }
    pub fn background_painter(&self) -> Option<Rc<dyn Painter>> {
        background_painter(self.component)
    }
    pub fn set_background_painter(&self, p: Option<Rc<dyn Painter>>) {
        set_background_painter(self.component, p);
    }
    pub fn foreground_painter(&self) -> Option<Rc<dyn Painter>> {
        foreground_painter(self.component)
    }
    pub fn set_foreground_painter(&self, p: Option<Rc<dyn Painter>>) {
        set_foreground_painter(self.component, p);
    }
    pub fn is_paint_border_insets(&self) -> bool {
        is_paint_border_insets(self.component)
    }
    pub fn set_paint_border_insets(&self, v: bool) {
        set_paint_border_insets(self.component, v);
    }
}

//---- JXLabel ----

/// Alignment of the lines of a wrapped text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlignment {
    #[default]
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Default)]
struct LabelData {
    rotation: Cell<f64>,
    line_wrap: Cell<bool>,
    max_line_span: Cell<Option<i32>>,
    alignment: Cell<TextAlignment>,
}

component_type! {
    /// A label with rotated or wrapped text and with painters (`JXLabel`).
    JXLabel, LabelData
}

impl JXLabel {
    /// Rotation of a text that is upside down.
    pub const INVERTED: f64 = PI;
    /// Rotation of a vertical text that starts at the bottom.
    pub const VERTICAL_LEFT: f64 = 3.0 * PI / 2.0;
    /// Rotation of a vertical text that starts at the top.
    pub const VERTICAL_RIGHT: f64 = PI / 2.0;

    pub fn new(text: &str) -> JXLabel {
        let c = Component::label(text);
        let l = JXLabel::attach(c, LabelData::default());
        c.set_painter(|g, c| match JXLabel::of(c) {
            Some(l) if l.is_special() => l.paint(g),
            _ => match c.ui() {
                Some(ui) if is_content_only(c) => ui.paint(g, c),
                _ => c.paint_ui(g),
            },
        });
        c.set_size_filter(|c, kind, d| match JXLabel::of(c) {
            Some(l) if l.is_special() && kind != SizeKind::Maximum => l.size(),
            _ => d,
        });
        l
    }
    fn is_special(&self) -> bool {
        self.data.line_wrap.get() || self.data.rotation.get() != 0.0
    }
    fn update(&self) {
        self.component.revalidate();
        self.component.repaint();
    }

    pub fn background_painter(&self) -> Option<Rc<dyn Painter>> {
        background_painter(self.component)
    }
    pub fn set_background_painter(&self, p: Option<Rc<dyn Painter>>) {
        set_background_painter(self.component, p);
    }
    pub fn foreground_painter(&self) -> Option<Rc<dyn Painter>> {
        foreground_painter(self.component)
    }
    pub fn set_foreground_painter(&self, p: Option<Rc<dyn Painter>>) {
        set_foreground_painter(self.component, p);
    }
    pub fn is_paint_border_insets(&self) -> bool {
        is_paint_border_insets(self.component)
    }
    pub fn set_paint_border_insets(&self, v: bool) {
        set_paint_border_insets(self.component, v);
    }

    pub fn text_rotation(&self) -> f64 {
        self.data.rotation.get()
    }
    /// Clockwise rotation in radians.
    pub fn set_text_rotation(&self, radians: f64) {
        self.data.rotation.set(radians);
        self.update();
    }
    pub fn is_line_wrap(&self) -> bool {
        self.data.line_wrap.get()
    }
    /// Whether long lines are wrapped at the width of the label.
    pub fn set_line_wrap(&self, v: bool) {
        self.data.line_wrap.set(v);
        self.update();
    }
    pub fn max_line_span(&self) -> Option<i32> {
        self.data.max_line_span.get()
    }
    /// Maximum length of lines when computing the preferred size (in user space units).
    pub fn set_max_line_span(&self, v: Option<i32>) {
        self.data.max_line_span.set(v);
        self.update();
    }
    pub fn text_alignment(&self) -> TextAlignment {
        self.data.alignment.get()
    }
    pub fn set_text_alignment(&self, a: TextAlignment) {
        self.data.alignment.set(a);
        self.component.repaint();
    }

    /// Whether lines run from top to bottom or vice versa.
    fn is_vertical(&self) -> bool {
        let r = self.data.rotation.get();
        r.sin().abs() > r.cos().abs()
    }
    /// Size of the area after rotating it.
    fn rotated(&self, d: Dimension) -> Dimension {
        let (sin, cos) = self.data.rotation.get().sin_cos();
        let (w, h) = (d.width as f64, d.height as f64);
        let round = |v: f64| (v + 1e-6).floor() as i32;
        Dimension::new(round((w * cos).abs() + (h * sin).abs()), round((w * sin).abs() + (h * cos).abs()))
    }
    fn icon_width(&self) -> i32 {
        let icon = state_icon(self.component).map_or(0, |i| i.icon_width());
        if icon > 0 && !self.component.text().is_empty() {
            icon + scale(self.component.prop_int("iconTextGap"))
        } else {
            icon
        }
    }
    /// The second value is false for the last line of a paragraph.
    fn lines(&self, width: Option<i32>) -> Vec<(String, bool)> {
        let fm = self.component.font_metrics();
        let mut lines = Vec::new();
        for l in self.component.text().split('\n') {
            let mut line = String::new();
            for w in l.split_whitespace() {
                let longer = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
                if !line.is_empty() && width.is_some_and(|width| fm.string_width(&longer) > width) {
                    lines.push((std::mem::replace(&mut line, w.to_string()), true));
                } else {
                    line = longer;
                }
            }
            lines.push((line, false));
        }
        lines
    }
    /// Size of the content (without insets) before rotating it.
    fn content_size(&self, wrap_width: Option<i32>) -> Dimension {
        let c = self.component;
        let fm = c.font_metrics();
        let icon = state_icon(c).map_or(0, |i| i.icon_height());
        if self.is_line_wrap() {
            let lines = self.lines(wrap_width.map(|w| (w - self.icon_width()).max(1)));
            let w = lines.iter().map(|l| fm.string_width(&l.0)).max().unwrap_or(0);
            return Dimension::new(w + self.icon_width(), (fm.height() * lines.len() as i32).max(icon));
        }
        let i = c.insets();
        let d = c.ui().and_then(|ui| ui.preferred_size(c)).unwrap_or_default();
        Dimension::new(d.width - i.width(), d.height - i.height())
    }
    fn size(&self) -> Dimension {
        let c = self.component;
        let i = c.insets();
        let width = match self.data.max_line_span.get() {
            Some(w) => scale(w),
            None if self.is_vertical() => c.height() - i.height(),
            None => c.width() - i.width(),
        };
        let mut content = self.content_size((width > 0).then_some(width));
        if let (Some(_), true) = (self.data.max_line_span.get(), self.is_line_wrap()) {
            // keep space for aligned texts
            if self.lines(Some(width - self.icon_width())).iter().any(|l| l.1) {
                content.width = width;
            }
        }
        let d = self.rotated(content);
        Dimension::new(d.width + i.width(), d.height + i.height())
    }

    fn paint(&self, g: &mut Graphics2D) {
        let c = self.component;
        if let Some(bg) = c.background().filter(|_| c.is_opaque() && !is_content_only(c)) {
            g.set_color(bg);
            g.fill_rect(0, 0, c.width(), c.height());
        }
        if let Some(fg) = c.foreground() {
            g.set_color(fg);
        }
        let r = subtract_insets(c.local_bounds(), c.insets());
        let quarters = self.data.rotation.get() / (PI / 2.0);
        // rotate the whole area for multiples of 90 degrees, otherwise align the rotated text
        let (area, center) = if (quarters - quarters.round()).abs() < 1e-6 {
            let d = if self.is_vertical() { Dimension::new(r.height, r.width) } else { r.size() };
            (d, (r.x as f32 + r.width as f32 / 2.0, r.y as f32 + r.height as f32 / 2.0))
        } else {
            let d = self.content_size(Some(if self.is_vertical() { r.height } else { r.width }));
            let b = self.rotated(d);
            let ltr = c.is_left_to_right();
            let x = match c.prop_int("horizontalAlignment") {
                CENTER => (r.width - b.width) / 2,
                RIGHT => r.width - b.width,
                TRAILING if ltr => r.width - b.width,
                LEADING if !ltr => r.width - b.width,
                _ => 0,
            };
            let y = match c.prop_int("verticalAlignment") {
                TOP => 0,
                BOTTOM => r.height - b.height,
                _ => (r.height - b.height) / 2,
            };
            (d, ((r.x + x) as f32 + b.width as f32 / 2.0, (r.y + y) as f32 + b.height as f32 / 2.0))
        };
        g.with_saved(|g| {
            g.translate(center.0, center.1);
            if quarters != 0.0 {
                g.rotate(self.data.rotation.get() as f32);
            }
            g.translate(-area.width as f32 / 2.0, -area.height as f32 / 2.0);
            if self.is_line_wrap() {
                self.paint_lines(g, area);
            } else {
                self.paint_content(g, area);
            }
        });
    }
    /// Paints with the UI delegate as if the label had another size.
    fn paint_content(&self, g: &mut Graphics2D, area: Dimension) {
        let c = self.component;
        let i = c.insets();
        g.translate_i(-i.left, -i.top);
        let bounds = c.with_mut(|d| std::mem::replace(&mut d.bounds, Rectangle::new(0, 0, area.width + i.width(), area.height + i.height())));
        if let Some(ui) = c.ui() {
            ui.paint(g, c);
        }
        c.with_mut(|d| d.bounds = bounds);
    }
    fn paint_lines(&self, g: &mut Graphics2D, area: Dimension) {
        let c = self.component;
        let fm = c.font_metrics();
        let (ltr, icon_width) = (c.is_left_to_right(), self.icon_width());
        if let Some(i) = state_icon(c) {
            i.paint_icon(Some(c), g, if ltr { 0 } else { area.width - i.icon_width() }, (area.height - i.icon_height()) / 2);
        }
        let width = area.width - icon_width;
        let left = if ltr { icon_width } else { 0 };
        let lines = self.lines(Some(width.max(1)));
        let height = fm.height() * lines.len() as i32;
        let mut y = match c.prop_int("verticalAlignment") {
            TOP => 0,
            BOTTOM => area.height - height,
            _ => (area.height - height) / 2,
        } + fm.ascent();
        let ui = c.ui();
        if let Some(col) = ui.as_ref().and_then(|ui| ui.as_any().downcast_ref::<FlatLabelUI>()).and_then(|ui| ui.s.disabled_foreground.color()).filter(|_| !c.is_enabled()) {
            g.set_color(col);
        }
        for (line, wrapped) in lines {
            let free = width - fm.string_width(&line);
            let words: Vec<&str> = line.split(' ').collect();
            match self.text_alignment() {
                TextAlignment::Justify if wrapped && words.len() > 1 => {
                    let gaps = words.len() as i32 - 1;
                    let mut x = left;
                    for (n, w) in words.iter().enumerate() {
                        g.draw_string(w, x as f32, y as f32);
                        x += fm.string_width(w) + fm.string_width(" ") + free * (n as i32 + 1) / gaps - free * n as i32 / gaps;
                    }
                }
                a => {
                    let x = match a {
                        TextAlignment::Center => free / 2,
                        TextAlignment::Right => free,
                        _ => 0,
                    };
                    g.draw_string(&line, (left + x) as f32, y as f32);
                }
            }
            y += fm.height();
        }
    }
}
