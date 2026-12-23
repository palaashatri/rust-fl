//! Component scenes that are also rendered with the Java version for comparison.

mod buttons;
mod lists;
mod combos;
mod containers;
pub mod tables;
pub mod tabs;
pub mod trees;
mod menus;
mod range;
mod spinners;
mod jide;
mod swingx;
mod text;
pub mod windows;

use flatlaf::defaults::value::Value;
use flatlaf::graphics::Image;
use flatlaf::icons::Icon;
use flatlaf::laf::client_properties::{STYLE, STYLE_CLASS};
use flatlaf::laf::themes::*;
use flatlaf::ui::{Component, Kind};
use flatlaf::ui_manager as uim;
use flatlaf::util::font::Font;
use flatlaf::FlatLaf;
use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;
use std::rc::Rc;

/// Collected scenes (name, component) and UI defaults that are necessary for a scene.
#[derive(Default)]
pub struct Scenes(pub Vec<(String, Component)>, pub HashMap<String, (String, Value)>);

impl Scenes {
    pub fn put(&mut self, name: &str, c: Component) {
        assert!(!self.0.iter().any(|(n, _)| n == name), "duplicate scene {name}");
        self.0.push((name.to_string(), c));
    }
    /// Sets or removes the UI default of a scene.
    pub fn set_defaults(&self, name: &str, on: bool) {
        if let Some((k, v)) = self.1.get(name) {
            uim::put(k, if on { v.clone() } else { Value::Null });
        }
    }
}

pub fn theme(name: &str) -> FlatLaf {
    match name {
        "dark" => FlatDarkLaf::new(),
        "maclight" => FlatMacLightLaf::new(),
        "macdark" => FlatMacDarkLaf::new(),
        "intellij" => FlatIntelliJLaf::new(),
        "darcula" => FlatDarculaLaf::new(),
        _ => FlatLightLaf::new(),
    }
}

pub fn setup(theme_name: &str) {
    // use fonts from directory FLATLAF_TEST_FONTS (fonts without hinting instructions
    // are necessary to get the same text widths as in Java)
    let mut family = "DejaVu Sans";
    if let Some(dir) = std::env::var_os("FLATLAF_TEST_FONTS") {
        for f in ["TestSans-Regular.ttf", "TestSans-Bold.ttf"] {
            flatlaf::fonts::register_font_file(&Path::new(&dir).join(f)).unwrap();
        }
        family = "TestSans";
    }
    uim::put("defaultFont", Font::new(family, 0, 13.0));
    theme(theme_name).setup();
}

pub fn style(c: Component, s: &str) {
    c.put_client_property(STYLE, Value::str(s));
}
pub fn style_class(c: Component, s: &str) {
    c.put_client_property(STYLE_CLASS, Value::str(s));
}
pub fn prop(c: Component, k: &str, v: impl Into<Value>) {
    c.put_client_property(k, v);
}
/// Lets the component paint as if it is focused.
pub fn focus(c: Component) {
    let always: Rc<dyn Fn(Component) -> bool> = Rc::new(|_| true);
    prop(c, "JComponent.focusOwner", Value::Object(Rc::new(always)));
}
pub fn new(kind: Kind, text: &str) -> Component {
    let c = Component::new(kind);
    c.set_text(text);
    c
}
pub fn ui_icon(key: &str) -> Option<Rc<dyn Icon>> {
    uim::get_icon(key)
}

/// Creates all scenes for the current look and feel.
pub fn all() -> Scenes {
    let mut s = Scenes::default();
    buttons::add(&mut s);
    range::add(&mut s);
    text::add(&mut s);
    lists::add(&mut s);
    spinners::add(&mut s);
    combos::add(&mut s);
    tables::add(&mut s);
    trees::add(&mut s);
    tabs::add(&mut s);
    containers::add(&mut s);
    menus::add(&mut s);
    windows::add(&mut s);
    s
}

fn dump(c: Component, indent: &str, depth: i32, out: &mut String) {
    for ch in c.children() {
        if ch.kind() == Kind::Custom("CellRendererPane") {
            continue;
        }
        let b = ch.bounds();
        let _ = writeln!(out, "{}{} {},{} {}x{}{}", indent, java_name(ch), b.x, b.y, b.width, b.height, if ch.is_visible() { "" } else { " hidden" });
        if depth < 4 {
            dump(ch, &format!("{}  ", indent), depth + 1, out);
        }
    }
}
fn java_name(c: Component) -> String {
    match c.kind() {
        Kind::ArrowButton => "JButton".into(),
        Kind::ToolBarSeparator => "JToolBar.Separator".into(),
        Kind::Custom(_) | Kind::SplitPaneDivider => "JComponent".into(),
        k => format!("J{:?}", k),
    }
}

/// Renders a component at its preferred size with 4 pixels space around.
pub fn render(c: Component, scale: i32) -> Option<Image> {
    let d = c.preferred_size();
    if matches!(c.kind(), Kind::Frame | Kind::Dialog) {
        let active = !c.client_property_bool(windows::INACTIVE, false);
        windows::activate(c, active);
        c.set_size(d.width, d.height);
        c.validate();
        return Image::paint(((d.width + 8) * scale) as u32, ((d.height + 8) * scale) as u32, |g| {
            g.set_color(uim::get_color("Panel.background").unwrap());
            g.fill_rect(0, 0, 9999, 9999);
            g.scale(scale as f32, scale as f32);
            g.translate(4.0, 4.0);
            flatlaf::swing::window::root_pane(c).unwrap().paint(g);
        });
    }
    flatlaf::swing::window::set_active(None);
    let p = Component::new(Kind::Panel);
    p.set_layout(None);
    p.set_size(d.width + 8, d.height + 8);
    c.set_bounds_xywh(4, 4, d.width, d.height);
    p.add(c);
    p.validate();
    Image::paint(((d.width + 8) * scale) as u32, ((d.height + 8) * scale) as u32, |g| {
        g.scale(scale as f32, scale as f32);
        p.paint(g);
    })
}

/// Renders the scenes. If the theme name starts with `x-`, then the SwingX components are rendered.
/// If it starts with `j-`, then the JIDE components are rendered.
pub fn render_all(theme_name: &str, dir: &Path, scale: i32) {
    let (swingx, theme_name) = theme_name.strip_prefix("x-").map_or((false, theme_name), |t| (true, t));
    if swingx {
        flatlaf_swingx::install();
    }
    let (jide, theme_name) = theme_name.strip_prefix("j-").map_or((false, theme_name), |t| (true, t));
    if jide {
        flatlaf_jide_oss::install();
    }
    setup(theme_name);
    std::fs::create_dir_all(dir).unwrap();
    let mut sizes = String::new();
    let mut scenes = Scenes::default();
    if swingx {
        swingx::add(&mut scenes);
    } else if jide {
        jide::add(&mut scenes);
    } else {
        scenes = all();
    }
    for (name, c) in scenes.0.clone() {
        scenes.set_defaults(&name, true);
        // alternating rows are configured with UI defaults
        let alt = name.starts_with("table-alt");
        uim::put("Table.alternateRowColor", if alt { Value::Color(flatlaf::defaults::value::UIColor::plain(flatlaf::Color::rgb(255, 238, 153))) } else { Value::Null });
        uim::put("Table.paintOutsideAlternateRows", if alt { Value::Bool(true) } else { Value::Null });
        uim::put("Tree.paintLines", if name.starts_with("tree-lines") { Value::Bool(true) } else { Value::Null });
        let d = c.preferred_size();
        let m = c.minimum_size();
        let _ = writeln!(sizes, "{name} pref={}x{} min={}x{} base={}", d.width, d.height, m.width, m.height, c.baseline(d.width, d.height));
        if let Some(png) = render(c, scale).and_then(|i| i.encode_png()) {
            std::fs::write(dir.join(format!("{name}.png")), png).unwrap();
        }
        dump(c, "  ", 0, &mut sizes);
        scenes.set_defaults(&name, false);
    }
    std::fs::write(dir.join("sizes.txt"), sizes).unwrap();
}
