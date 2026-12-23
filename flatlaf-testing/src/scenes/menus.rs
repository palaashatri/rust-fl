use super::*;
use flatlaf::swing::layout::BorderLayout;

fn item(kind: Kind, text: &str, accel: Option<&str>, icon: Option<&str>) -> Component {
    let c = Component::new(kind);
    c.set_text(text);
    if let Some(a) = accel {
        c.set_accelerator(a);
    }
    if let Some(i) = icon {
        c.set_icon(ui_icon(i));
    }
    c
}

/// Shows a popup menu inside of a panel.
fn wrap(p: Component) -> Component {
    let panel = Component::panel(BorderLayout::new(0, 0));
    panel.add_to(p, "Center");
    panel
}

fn popup(icons: bool) -> Component {
    let p = Component::new(Kind::PopupMenu);
    let ic = |s| if icons { Some(s) } else { None };
    p.add(item(Kind::MenuItem, "Open", Some("ctrl O"), ic("FileView.directoryIcon")));
    p.add(item(Kind::MenuItem, "Save As...", Some("ctrl shift S"), None));
    p.add_separator();
    let s = item(Kind::CheckBoxMenuItem, "check", Some("alt F4"), None);
    s.set_selected(true);
    p.add(s);
    p.add(item(Kind::CheckBoxMenuItem, "check 2", None, None));
    let s = item(Kind::RadioButtonMenuItem, "radio", None, None);
    s.set_selected(true);
    p.add(s);
    let s = item(Kind::CheckBoxMenuItem, "check icon", Some("DELETE"), ic("FileView.fileIcon"));
    s.set_selected(true);
    p.add(s);
    let d = item(Kind::MenuItem, "disabled", Some("PAGE_UP"), ic("FileView.fileIcon"));
    d.set_enabled(false);
    p.add(d);
    let m = Component::menu("Sub menu");
    m.add(Component::menu_item("x"));
    p.add(m);
    p
}

pub fn add(s: &mut Scenes) {
    s.put("menu-popup", wrap(popup(false)));
    s.put("menu-popup-icons", wrap(popup(true)));
    let p = popup(true);
    set_rtl(p);
    s.put("menu-popup-rtl", wrap(p));
    for i in [0usize, 3, 6, 8] {
        let p = popup(true);
        let c = p.child(i).unwrap();
        if c.kind() == Kind::Menu {
            c.set_selected(true);
        } else {
            c.set_armed(true);
        }
        if i == 3 {
            style(c, "selectionBackground:#f00; selectionForeground:#0f0; selectionInsets:2,8,2,8; selectionArc:8; icon.checkmarkColor:#00f");
        }
        s.put(&format!("menu-popup-sel{i}"), wrap(p));
    }
    let p = popup(false);
    style(p, "borderInsets:10,10,10,10; borderColor:#f00; background:#ffc");
    s.put("menu-popup-styled", wrap(p));
    for x in ["", "-sel", "-hover", "-opaque", "-styled", "-rtl"] {
        let mb = Component::new(Kind::MenuBar);
        for t in ["File", "Edit", "Help"] {
            let m = Component::menu(t);
            m.set_mnemonic(t.chars().next().unwrap());
            mb.add(m);
        }
        let m = mb.child(1).unwrap();
        match x {
            "-sel" => m.set_selected(true),
            "-hover" => m.set_rollover(true),
            "-opaque" => {
                mb.set_opaque(true);
                mb.set_background(Some(flatlaf::util::color::Color::rgb(200, 255, 200)));
                m.set_selected(true);
            }
            "-styled" => {
                style(mb, "selectionBackground:#f00; selectionForeground:#0f0; selectionInsets:2,2,2,2; selectionArc:8; itemMargins:6,10,6,10; borderColor:#00f");
                m.set_selected(true);
            }
            "-rtl" => set_rtl(mb),
            _ => {}
        }
        s.put(&format!("menu-bar{x}"), mb);
    }
    s.put("menu-tooltip", Component::tooltip("Some tool tip"));
    s.put("menu-tooltip2", Component::tooltip("Some tool tip\nwith two lines"));
}

fn set_rtl(c: Component) {
    c.set_left_to_right(false);
    for ch in c.children() {
        ch.set_left_to_right(false);
    }
}
