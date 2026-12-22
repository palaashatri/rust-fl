//! Panels with title (port of `FlatTitledPanelUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::ui::set_ui_class;
use flatlaf::defaults::value::UIColor;
use flatlaf::graphics::Graphics2D;
use flatlaf::style_fields;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::ui::border::FlatLineBorder;
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::ui::styling::{self, StyleFields, StyleResult};
use flatlaf::ui::{install_opaque, ComponentUI, Kind, LayoutManager};
use flatlaf::util::font::Font;
use flatlaf::util::ui_scale::{scale, scale_f, scale_insets};
use flatlaf::{ui_manager, Color, Component, Dimension, Insets, Value};

use crate::util::UiProps;

style_fields! {
    struct Props {
        "titleForeground" title_foreground: Option<UIColor> = None,
        "titleFont" title_font: Option<Font> = None,
    }
}

struct Data {
    props: UiProps<Props>,
    title_panel: Component,
    caption: Component,
    content: Cell<Component>,
    left: Cell<Option<Component>>,
    right: Cell<Option<Component>>,
    /// insets of the caption, title background and border color; set by the UI delegate
    look: RefCell<(Insets, Option<Color>, Option<Color>)>,
}

component_type! {
    /// A panel with a title bar that may contain additional components (`JXTitledPanel`).
    JXTitledPanel, Data
}

impl JXTitledPanel {
    pub fn new(title: &str) -> JXTitledPanel {
        JXTitledPanel::with_content(title, Component::panel(BorderLayout::new(0, 0)))
    }
    pub fn with_content(title: &str, content: Component) -> JXTitledPanel {
        let c = Component::new_raw(Kind::Custom("TitledPanelUI"));
        let title_panel = Component::panel(Rc::new(TitleLayout));
        title_panel.set_ui_factory(|_| Rc::new(TitlePanelUI));
        let caption = Component::label(title);
        title_panel.add(caption);
        let p = JXTitledPanel::attach(
            c,
            Data {
                props: UiProps::new(Props::new(), &[("titleForeground", "JXTitledPanel.titleForeground"), ("titleFont", "JXTitledPanel.titleFont")]),
                title_panel,
                caption,
                content: Cell::new(content),
                left: Cell::default(),
                right: Cell::default(),
                look: RefCell::default(),
            },
        );
        c.add(title_panel);
        c.add(content);
        set_ui_class(c, "TitledPanelUI", |_| Rc::new(FlatTitledPanelUI::new()));
        p
    }

    pub fn title(&self) -> String {
        self.data.caption.text()
    }
    pub fn set_title(&self, s: &str) {
        self.data.caption.set_text(s);
    }
    pub fn set_title_font(&self, f: Font) {
        self.data.props.set("titleFont", Value::Font(f));
        self.update_caption();
    }
    pub fn set_title_foreground(&self, c: Color) {
        self.data.props.set("titleForeground", Value::color(c));
        self.update_caption();
    }
    fn update_caption(&self) {
        let p = &self.data.props.fields;
        self.data.caption.set_font_ex(p.title_font.get(), false);
        self.data.caption.set_foreground_ex(p.title_foreground.color(), false);
        self.component.revalidate();
        self.component.repaint();
    }
    /// The panel below the title.
    pub fn content_container(&self) -> Component {
        self.data.content.get()
    }
    pub fn set_content_container(&self, content: Component) {
        let old = self.data.content.replace(content);
        self.component.remove(old);
        self.component.add(content);
        self.component.revalidate();
    }
    /// Component at the leading side of the title.
    pub fn set_left_decoration(&self, d: Option<Component>) {
        self.set_decoration(&self.data.left, d);
    }
    /// Component at the trailing side of the title.
    pub fn set_right_decoration(&self, d: Option<Component>) {
        self.set_decoration(&self.data.right, d);
    }
    fn set_decoration(&self, field: &Cell<Option<Component>>, d: Option<Component>) {
        if let Some(old) = field.replace(d) {
            self.data.title_panel.remove(old);
        }
        if let Some(d) = d {
            self.data.title_panel.add(d);
        }
        self.component.revalidate();
        self.component.repaint();
    }
}

struct TitleLayout;

impl LayoutManager for TitleLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        let Some(p) = parent.parent().and_then(JXTitledPanel::of) else { return Dimension::default() };
        let mut d = fuu::add_insets_dim(p.data.caption.preferred_size(), scale_insets(p.data.look.borrow().0));
        for deco in [p.data.left.get(), p.data.right.get()].into_iter().flatten() {
            let s = deco.preferred_size();
            d.width += s.width + 2 * scale(1);
            d.height = d.height.max(s.height + 2 * scale(1));
        }
        d
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        self.preferred_layout_size(parent)
    }
    fn layout_container(&self, parent: Component) {
        let Some(p) = parent.parent().and_then(JXTitledPanel::of) else { return };
        let gap = scale(1);
        let (w, h) = (parent.width(), parent.height());
        let i = scale_insets(p.data.look.borrow().0);
        let (mut left, mut right) = (p.data.left.get(), p.data.right.get());
        if !parent.is_left_to_right() {
            std::mem::swap(&mut left, &mut right);
        }
        let (mut x1, mut x2) = (0, w);
        if let Some(d) = left {
            let s = d.preferred_size();
            d.set_bounds_xywh(gap, (h - s.height) / 2, s.width, s.height);
            x1 = s.width + 2 * gap;
        }
        if let Some(d) = right {
            let s = d.preferred_size();
            d.set_bounds_xywh(w - gap - s.width, (h - s.height) / 2, s.width, s.height);
            x2 = w - s.width - 2 * gap;
        }
        let ch = p.data.caption.preferred_size().height;
        p.data.caption.set_bounds_xywh(x1 + i.left, i.top + (h - i.height() - ch) / 2, x2 - x1 - i.width(), ch);
    }
}

struct TitlePanelUI;

impl ComponentUI for TitlePanelUI {
    fn install_ui(&self, c: Component) {
        c.set_opaque(true);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        let Some(p) = c.parent().and_then(JXTitledPanel::of) else { return };
        let (_, background, border_color) = *p.data.look.borrow();
        if let Some(bg) = background {
            g.set_color(bg);
            g.fill_rect(0, 0, c.width(), c.height());
        }
        if let Some(col) = border_color {
            let old = fuu::set_rendering_hints(g);
            let lw = scale_f(1.0);
            g.set_color(col);
            g.fill_rect_f(0.0, c.height() as f32 - lw, c.width() as f32, lw);
            fuu::reset_rendering_hints(g, old);
        }
    }
    fn paint(&self, _g: &mut Graphics2D, _c: Component) {}
    fn as_any(&self) -> &dyn Any {
        self
    }
}

style_fields! {
    pub struct FlatTitledPanelUIStyle {
        "titleBackground" title_background: Option<UIColor> = ui_manager::get_ui_color("JXTitledPanel.titleBackground"),
        "borderColor" border_color: Option<UIColor> = ui_manager::get_ui_color("JXTitledPanel.borderColor"),
        "captionInsets" caption_insets: Insets = ui_manager::get_insets("JXTitledPanel.captionInsets").unwrap_or_default(),
    }
}

/// Delegate for titled panels.
pub struct FlatTitledPanelUI {
    pub s: FlatTitledPanelUIStyle,
}

impl FlatTitledPanelUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatTitledPanelUI {
        FlatTitledPanelUI { s: FlatTitledPanelUIStyle::new() }
    }
    fn size(&self, c: Component, f: impl Fn(Component) -> Dimension) -> Option<Dimension> {
        let p = JXTitledPanel::of(c)?;
        let (t, d) = (p.data.title_panel.preferred_size(), f(p.content_container()));
        Some(fuu::add_insets_dim(Dimension::new(t.width.max(d.width), t.height + d.height), c.insets()))
    }
}

impl ComponentUI for FlatTitledPanelUI {
    fn install_ui(&self, c: Component) {
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("Panel.background"), true);
        }
        install_opaque(c, true);
        if let Some(p) = JXTitledPanel::of(c) {
            p.data.props.install();
            p.update_caption();
        }
        self.style_applied(c);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if let Some(bg) = c.background().filter(|_| c.is_opaque()) {
            g.set_color(bg);
            g.fill_rect(0, 0, c.width(), c.height());
        }
    }
    fn paint(&self, _g: &mut Graphics2D, _c: Component) {}
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        self.size(c, |c| c.preferred_size())
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.size(c, |c| c.minimum_size())
    }
    fn layout(&self, c: Component) -> bool {
        let Some(p) = JXTitledPanel::of(c) else { return false };
        let r = c.local_bounds().inset(c.insets());
        let h = p.data.title_panel.preferred_size().height;
        p.data.title_panel.set_bounds_xywh(r.x, r.y, r.width, h);
        p.content_container().set_bounds_xywh(r.x, r.y + h, r.width, r.height - h);
        true
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("JXTitledPanel".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        match JXTitledPanel::of(c) {
            Some(p) => {
                let r = styling::apply_to_fields_or_component(&[&self.s, &p.data.props.fields], c, key, value);
                p.update_caption();
                r
            }
            None => styling::unknown(key),
        }
    }
    fn style_applied(&self, c: Component) {
        let s = &self.s;
        if let Some(p) = JXTitledPanel::of(c) {
            *p.data.look.borrow_mut() = (s.caption_insets.get(), s.title_background.color(), s.border_color.color());
        }
        if c.border_prop().is_replaceable() {
            c.set_border_ex(Some(Rc::new(FlatLineBorder::new(Insets::new(1, 1, 1, 1), s.border_color.color(), 1.0, 0))), true);
        }
        c.revalidate();
        c.repaint();
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
