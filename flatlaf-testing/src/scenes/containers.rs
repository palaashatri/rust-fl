//! Split pane and tool bar scenes; the table is shared with the Java reference renderer.

use super::range::sized;
use super::tabs::value;
use super::*;
use flatlaf::swing::button::ButtonGroup;
use flatlaf::swing::constants::{HORIZONTAL, VERTICAL};
use flatlaf::swing::split_pane::{HORIZONTAL_SPLIT, VERTICAL_SPLIT};
use flatlaf::ui::border::EmptyBorder;
use flatlaf::util::geom::{Dimension, Insets};

fn split_pane(f: &[&str], has: impl Fn(&str) -> bool) -> Component {
    let (l, r) = (Component::button("Left"), Component::button("Right side"));
    l.set_visible(!has("hideleft"));
    r.set_visible(!has("hideright"));
    let c = Component::split_pane(if f[2] == "H" { HORIZONTAL_SPLIT } else { VERTICAL_SPLIT }, l, r);
    c.set_divider_location(f[4].parse().unwrap());
    c.set_resize_weight(f[5].parse().unwrap());
    if has("one") {
        c.set_prop("oneTouchExpandable", true);
    }
    if has("wide") {
        c.set_prop("dividerSize", 12);
    }
    c
}

fn tool_bar(f: &[&str], has: impl Fn(&str) -> bool) -> Component {
    let c = Component::tool_bar(if f[2] == "H" { HORIZONTAL } else { VERTICAL });
    let group = ButtonGroup::new();
    for item in f[3].split(',') {
        let text = item.get(2..).unwrap_or_default();
        c.add(match &item[..1] {
            "b" => Component::button(text),
            "i" => {
                let b = Component::button("");
                b.set_icon(ui_icon("FileView.directoryIcon"));
                b
            }
            "t" => {
                let b = Component::toggle_button(text);
                b.set_selected(true);
                b
            }
            k @ ("g" | "G") => {
                let b = Component::toggle_button(text);
                group.add(b);
                b.set_rollover(k == "G");
                b
            }
            "s" => Component::new(Kind::ToolBarSeparator),
            "S" => {
                let s = Component::new(Kind::ToolBarSeparator);
                let (w, h) = text.split_once(';').unwrap();
                s.set_prop("separatorSize", Value::Dimension(Dimension::new(w.parse().unwrap(), h.parse().unwrap())));
                s
            }
            "c" => Component::combo_box(["Combo"]),
            "x" => Component::text_field("Text", 0),
            _ => Component::glue(),
        });
    }
    if has("float") {
        c.set_floatable(true);
    }
    if has("noborder") {
        c.set_prop("borderPainted", false);
    }
    if has("margin") {
        c.set_prop("margin", Value::Insets(Insets::new(1, 5, 3, 9)));
    }
    c
}

pub fn add(s: &mut Scenes) {
    for line in include_str!("containers.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('|').collect();
        let is_split = f[0] == "split";
        let flags: Vec<&str> = f[if is_split { 8 } else { 7 }].split(',').collect();
        let has = |s: &str| flags.contains(&s);
        let (c, i) = if is_split { (split_pane(&f, has), [3, 6, 7]) } else { (tool_bar(&f, has), [4, 5, 6]) };
        let [size, css, props] = i.map(|i| f[i]);
        if let Some((w, h)) = size.split_once(',') {
            sized(c, w.parse().unwrap(), h.parse().unwrap());
        }
        if !css.is_empty() {
            style(c, css);
        }
        if let Some((k, v)) = props.split_once('=') {
            prop(c, k, value(v));
        }
        if has("rtl") {
            c.set_left_to_right(false);
        }
        if has("border") {
            c.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(5, 10, 15, 20)))));
        }
        s.put(f[1], c);
    }
}
