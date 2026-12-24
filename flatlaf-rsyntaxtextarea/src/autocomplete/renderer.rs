//! Shows completions in lists (`CompletionCellRenderer`).

use std::rc::Rc;

use flatlaf::graphics::Graphics2D;
use flatlaf::icons::{Icon, ImageIcon};
use flatlaf::swing::html::HtmlView;
use flatlaf::swing::list::{configure_default_renderer, ListCellRenderer};
use flatlaf::swing::renderer::new_renderer;
use flatlaf::ui::component::Kind;
use flatlaf::{Color, Component, Dimension, Font, Rectangle, Value};

use super::completion::{Completion, CompletionKind, Parameter};
use super::provider::ParameterSyntax;
use crate::html_util::hex_string;

/// Space between icon and text.
const MARGIN: i32 = 3;

/// Appearance of completions in a list.
#[derive(Clone)]
pub struct CompletionCellRenderer {
    /// whether types of variables and functions are shown behind their names
    pub show_types: bool,
    pub type_color: Color,
    /// color of the types of parameters; `None` for a color that fits to the text color
    pub param_color: Option<Color>,
    /// background of every second row
    pub alternate_background: Option<Color>,
    pub font: Option<Font>,
    /// icon for completions without icon
    pub default_icon: Option<Rc<dyn Icon>>,
}

impl Default for CompletionCellRenderer {
    fn default() -> Self {
        CompletionCellRenderer { show_types: true, type_color: Color::GRAY, param_color: None, alternate_background: None, font: None, default_icon: None }
    }
}

/// Whether text with this color is probably shown on a dark background.
fn is_light(c: Color) -> bool {
    c.red() > 0xa0 && c.green() > 0xa0 && c.blue() > 0xa0
}

impl CompletionCellRenderer {
    /// HTML text of a completion. No colors are used if it is selected.
    pub fn text(&self, c: &Completion, syntax: Option<&ParameterSyntax>, selected: bool, foreground: Color) -> String {
        let colored = |color: Color, s: &str| if selected { s.into() } else { format!("<font color='{}'>{s}</font>", hex_string(color)) };
        let mut sb = format!("<html><nobr>{}", c.input_text());
        if let CompletionKind::Function { params, .. } = c.kind() {
            let color = self.param_color.unwrap_or(if is_light(foreground) { Color::rgb(0xd8, 0xff, 0xff) } else { Color::rgb(0xaa, 0, 0x77) });
            let param = |p: &Parameter| {
                let parts: Vec<String> = p.param_type.iter().map(|t| colored(color, t)).chain(p.name.clone()).collect();
                parts.join(" ")
            };
            sb.extend(syntax.map(|s| s.start));
            sb.push_str(&params.iter().map(param).collect::<Vec<_>>().join(syntax.map_or(", ", |s| &s.separator)));
            sb.extend(syntax.and_then(|s| s.end));
        }
        match c.kind() {
            CompletionKind::Variable { .. } | CompletionKind::Function { .. } => {
                if let Some(t) = c.type_name().filter(|_| self.show_types) {
                    sb.push_str(" : ");
                    sb.push_str(&colored(self.type_color, t));
                }
            }
            CompletionKind::MarkupTag { .. } => {}
            _ => {
                if let Some(d) = c.short_description() {
                    sb.push_str(" - ");
                    sb.push_str(&colored(self.type_color, d));
                }
            }
        }
        sb
    }

    /// Creates a function that configures a component for a cell. The values of the list must be created with [`value`].
    pub fn into_list_renderer(self) -> ListCellRenderer {
        let r = new_renderer(Kind::Label);
        r.set_size_filter(|c, _, _| {
            let (icon, text) = (c.icon(), view(c));
            let icon_size = icon.map_or(Dimension::default(), |i| Dimension::new(i.icon_width(), i.icon_height()));
            Dimension::new(icon_size.width + MARGIN + text.width + 2, icon_size.height.max(text.height) + 2)
        });
        r.set_painter(paint);
        Rc::new(move |list, value, st| {
            configure_default_renderer(r, list, &Value::from(""), st);
            let Some(c) = completion(value) else { return r };
            if let Some(f) = &self.font {
                r.set_font(Some(f.clone()));
            }
            let bg = self.alternate_background.filter(|_| st.index % 2 == 1).or(list.background());
            if !st.selected {
                r.set_background(bg);
            }
            // the background of the icon
            r.put_client_property("background", bg);
            let syntax = c.provider().and_then(|p| p.parameter_syntax());
            r.set_text(&self.text(&c, syntax.as_ref(), st.selected, r.foreground().unwrap_or(Color::BLACK)));
            r.set_icon(c.icon().or_else(|| self.default_icon.clone()));
            r
        })
    }
}

/// A list item for a completion.
pub fn value(c: &Rc<Completion>) -> Value {
    Value::Object(c.clone())
}
/// The completion of a list item.
pub fn completion(v: &Value) -> Option<Rc<Completion>> {
    match v {
        Value::Object(o) => o.clone().downcast().ok(),
        _ => None,
    }
}

fn view(c: Component) -> Rc<HtmlView> {
    HtmlView::of(&c.text(), &c.font_or_default())
}

fn paint(g: &mut Graphics2D, c: Component) {
    let (w, h) = (c.width(), c.height());
    let icon = c.icon();
    let icon_width = icon.as_ref().map_or(0, |i| i.icon_width());
    // the icon is never in the selection
    if let Some(bg) = c.client_property("background").as_color() {
        g.set_color(bg);
        g.fill_rect(0, 0, icon_width, h);
    }
    if let Some(bg) = c.background() {
        g.set_color(bg);
        g.fill_rect(icon_width, 0, w - icon_width, h);
    }
    if let Some(i) = icon {
        i.paint_icon(Some(c), g, 0, (h - i.icon_height()) / 2);
    }
    let v = view(c);
    let r = Rectangle::new(icon_width + MARGIN, (h - v.height) / 2, w - icon_width - MARGIN, v.height);
    v.paint(g, r, c.foreground().unwrap_or(Color::BLACK), c.is_enabled());
}

/// An arrow for the description window.
pub(super) fn arrow_icon(right: bool) -> Option<Rc<dyn Icon>> {
    let data: &[u8] = if right { include_bytes!("../../resources/autocomplete/arrow_right.png") } else { include_bytes!("../../resources/autocomplete/arrow_left.png") };
    flatlaf::graphics::Image::decode_png(data).map(|i| Rc::new(ImageIcon::new(i)) as _)
}
