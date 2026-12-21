use super::lists::ITEMS;
use super::range::sized;
use super::*;
use flatlaf::swing::combo;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::util::geom::Dimension;

fn cb(n: usize) -> Component {
    Component::combo_box(ITEMS[..n].iter().copied())
}

/// Popup of a combo box inside of a panel.
fn popup(c: Component, w: i32) -> Component {
    let p = c.combo_popup().unwrap();
    let h = combo::popup_height_for_row_count(c, p, c.prop_int("maximumRowCount"));
    p.scroll_pane.set_preferred_size(Some(Dimension::new(w, h)));
    p.scroll_pane.set_minimum_size(Some(Dimension::new(w, h)));
    let panel = Component::panel(BorderLayout::new(0, 0));
    panel.add_to(p.menu, "Center");
    panel
}

pub fn add(s: &mut Scenes) {
    for ed in [false, true] {
        for x in ["", "disabled", "focused", "rtl", "error", "round", "styled", "none", "button", "mac", "mac-rtl", "mac-disabled", "wide", "bg", "minwidth", "empty", "proto", "opaque"] {
            let c = cb(if x == "empty" { 0 } else { 4 });
            c.set_prop("editable", ed);
            match x {
                "disabled" => c.set_enabled(false),
                "focused" => focus(c),
                "rtl" => c.set_left_to_right(false),
                "error" => prop(c, "JComponent.outline", "error"),
                "round" => prop(c, "JComponent.roundRect", true),
                "styled" => style(c, "padding:4,10,4,10; arc:10; borderColor:#f00; buttonBackground:#ff0; buttonEditableBackground:#0ff; buttonArrowColor:#00f; background:#efe; editableBackground:#fee; foreground:#090; arrowType:triangle; buttonSeparatorColor:#0f0; buttonSeparatorWidth:3; editorColumns:12"),
                "none" | "button" | "mac" => style(c, &format!("buttonStyle:{x}")),
                "mac-rtl" => {
                    style(c, "buttonStyle:mac");
                    c.set_left_to_right(false);
                }
                "mac-disabled" => {
                    style(c, "buttonStyle:mac");
                    c.set_enabled(false);
                }
                "wide" => {
                    sized(c, 150, 40);
                }
                "bg" => c.set_background(flatlaf::util::color::Color::rgb(255, 255, 0).into()),
                "minwidth" => prop(c, "JComponent.minimumWidth", 150),
                "proto" => c.set_prototype_display_value(Some("Prototype value".into())),
                "opaque" => c.set_opaque(true),
                _ => {}
            }
            s.put(&format!("combo{}{}{x}", if ed { "-ed" } else { "" }, if x.is_empty() { "" } else { "-" }), c);
        }
    }
    let mut pop = |name: &str, n: usize, sel: usize, w: i32, st: &str, rtl: bool, rows: i32| {
        let c = cb(n);
        if !st.is_empty() {
            style(c, st);
        }
        if rtl {
            c.set_left_to_right(false);
        }
        if rows > 0 {
            c.set_prop("maximumRowCount", rows);
        }
        c.set_selected_index(Some(sel));
        s.put(name, popup(c, w));
    };
    pop("combo-pop", 5, 4, 130, "", false, 0);
    pop("combo-pop-scroll", 11, 2, 130, "", false, 6);
    pop("combo-pop-rtl", 5, 1, 130, "", true, 0);
    pop("combo-pop-mac", 5, 1, 150, "buttonStyle:mac", false, 0);
    pop("combo-pop-mac-rtl", 5, 1, 150, "buttonStyle:mac", true, 0);
    pop("combo-pop-styled", 5, 1, 150, "popupBackground:#ffc; popupInsets:5,10,5,10; selectionInsets:1,3,1,3; selectionArc:8; padding:4,12,4,12", false, 0);
}
