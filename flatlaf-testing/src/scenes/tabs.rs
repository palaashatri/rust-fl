//! Tabbed pane scenes; the table is shared with the Java reference renderer.

use super::range::sized;
use super::*;
use flatlaf::swing::tabbed_pane::SCROLL_TAB_LAYOUT;
use flatlaf::ui::border::EmptyBorder;
use flatlaf::swing::constants::*;
use flatlaf::util::geom::{Insets, Point};
use flatlaf::Color;

pub const TABLE: &str = include_str!("tabs.txt");
const TITLES: &[&str] =
    &["Tab 1", "Second Tab", "Third", "Four", "Fifth long title", "6", "Seven", "Tab number 8", "Nine", "Ten", "Eleven", "Last"];

pub fn value(v: &str) -> Value {
    if v.contains(';') {
        let i: Vec<i32> = v.split(';').map(|s| s.parse().unwrap()).collect();
        return Value::Insets(Insets::new(i[0], i[1], i[2], i[3]));
    }
    match v {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => v.parse().map(Value::Int).unwrap_or_else(|_| Value::str(v)),
    }
}

/// Creates the tabbed pane described by a line of the table.
pub fn create(line: &str) -> (String, Component) {
    let f: Vec<&str> = line.split('|').collect();
    let flags: Vec<&str> = f[8].split(',').collect();
    let has = |s: &str| flags.contains(&s);
    let c = Component::tabbed_pane();
    c.set_tab_placement(match f[2] {
        "B" => BOTTOM,
        "L" => LEFT,
        "R" => RIGHT,
        _ => TOP,
    });
    if f[3] == "scroll" {
        c.set_tab_layout_policy(SCROLL_TAB_LAYOUT);
    }
    let n: usize = f[1].parse().unwrap();
    for (i, title) in TITLES.iter().take(n).enumerate() {
        let content = new(Kind::Label, &if has("nocontent") { String::new() } else { format!("Content {}", i + 1) });
        c.add_tab(title, content);
        if has("icons") {
            c.set_tab_icon_at(i, ui_icon("FileView.directoryIcon"));
        }
        if has("mnemonic") {
            c.set_tab_mnemonic_at(i, title.chars().nth(1));
        }
        if has("tabcomp") && i % 2 == 0 {
            let l = new(Kind::Label, &format!("Component {}", i));
            c.set_tab_component_at(i, Some(l));
        }
    }
    if n > 0 {
        c.set_selected_tab(Some(f[4].parse().unwrap()));
    }
    if !f[5].is_empty() {
        let (w, h) = f[5].split_once(',').unwrap();
        sized(c, w.parse().unwrap(), h.parse().unwrap());
    }
    if !f[6].is_empty() {
        style(c, f[6]);
    }
    for p in f[7].split(',').filter(|p| !p.is_empty()) {
        let (k, v) = p.split_once('=').unwrap();
        prop(c, &format!("JTabbedPane.{}", k), value(v));
    }
    for flag in flags {
        match flag {
            "focus" => focus(c),
            "rtl" => c.set_left_to_right(false),
            "disabled" => c.set_enabled(false),
            "opaque" => {
                c.set_opaque(true);
                c.set_background(Some(Color::rgb(0xcc, 0xdd, 0xee)));
            }
            "distab" => c.set_tab_enabled_at(2, false),
            "colors" => {
                c.set_tab_foreground_at(0, Some(Color::rgb(255, 0, 0)));
                c.set_tab_background_at(0, Some(Color::rgb(255, 255, 0)));
                c.set_tab_foreground_at(1, Some(Color::rgb(0, 0, 255)));
                c.set_tab_background_at(2, Some(Color::rgb(0, 255, 255)));
            }
            "lead" => prop(c, "JTabbedPane.leadingComponent", Value::Object(Rc::new(new(Kind::Label, "Lead")))),
            "trail" => prop(c, "JTabbedPane.trailingComponent", Value::Object(Rc::new(new(Kind::Button, "Trail")))),
            "border" => c.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(5, 10, 15, 20))))),
            _ => {
                if let Some(p) = flag.strip_prefix("scroll") {
                    let p: i32 = p.parse().unwrap();
                    // layout and scroll
                    let s = c.preferred_size();
                    c.set_size(s.width, s.height);
                    c.validate();
                    let vp = c.children().into_iter().find(|c| c.kind() == Kind::Viewport).unwrap();
                    let horizontal = matches!(c.tab_placement(), TOP | BOTTOM);
                    let v = vp.view().unwrap();
                    vp.set_view_position(if horizontal { Point::new(p.min(v.width() - vp.width()), 0) } else { Point::new(0, p.min(v.height() - vp.height())) });
                    c.validate();
                }
            }
        }
    }
    (f[0].to_string(), c)
}

pub fn add(s: &mut Scenes) {
    for line in TABLE.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let (name, c) = create(line);
        s.put(&name, c);
    }
}
