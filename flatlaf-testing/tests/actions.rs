//! Actions of lists, tables, trees, scroll panes and text components.
//!
//! `data/actions.txt` was recorded with a small Java program, which performed all actions of the
//! action maps of the Swing components at various positions.
use flatlaf::swing::{internal_frame, scroll, table_header};
use flatlaf::swing::table::{self, DefaultTableModel};
use flatlaf::swing::tree::{DefaultTreeModel, TreeModel};
use flatlaf::ui::event::{Event, FocusEvent};
use flatlaf::ui::{Component, Kind};
use flatlaf::util::geom::{Dimension, Rectangle};
use flatlaf::Value;
use std::collections::BTreeMap;
use std::rc::Rc;

/// Shows a component in a scroll pane without scroll bars.
fn scroll_pane(view: Component, w: i32, h: i32, rtl: bool, policies: (i32, i32)) -> Component {
    let f = Component::new_raw(Kind::Frame);
    f.set_size(500, 500);
    f.set_layout(None);
    let sp = Component::scroll_pane(view);
    sp.set_prop("verticalScrollBarPolicy", Value::Int(policies.0));
    sp.set_prop("horizontalScrollBarPolicy", Value::Int(policies.1));
    if policies.0 == scroll::NEVER {
        sp.set_border(None);
    }
    f.add(sp);
    if rtl {
        sp.set_left_to_right_tree(false);
    }
    sp.set_bounds_xywh(0, 0, w, h);
    f.validate();
    sp
}

/// Scrolls to top and then, if `position` is "1", to row 6.
fn scroll_to_start(c: Component, x: i32, position: &str) {
    scroll::scroll_rect_to_visible(c, Rectangle::new(x, 0, 1, 1));
    if position == "1" {
        scroll::scroll_rect_to_visible(c, Rectangle::new(x, 59, 1, 81));
    }
}

fn num(o: Option<usize>) -> String {
    o.map_or("-1".into(), |i| i.to_string())
}

fn list(a: &[&str]) -> String {
    let (o, rtl, i) = (a[2].parse::<i32>().unwrap(), a[3] == "1", a[4].parse::<usize>().unwrap());
    let l = Component::list((0..11).map(|i| format!("i{i}")));
    l.set_prop("layoutOrientation", Value::Int(o));
    l.set_prop("visibleRowCount", Value::Int(4));
    l.set_prop("fixedCellWidth", Value::Int(40));
    l.set_prop("fixedCellHeight", Value::Int(20));
    scroll_pane(l, 120, 80, rtl, (scroll::NEVER, scroll::NEVER));
    let s = l.list_selection();
    s.set_interval(i, i);
    scroll_to_start(l, 0, a[1]);
    l.perform_action(a[5]);
    format!("{:?} {} {}", s.indices(), num(s.anchor()), num(s.lead()))
}

fn table(a: &[&str]) -> String {
    let (rtl, r, c) = (a[2] == "1", a[3].parse::<usize>().unwrap(), a[4].parse::<usize>().unwrap());
    let t = Component::table(Rc::new(DefaultTableModel::new(&["A", "B", "C", "D", "E"], vec![vec![Value::Null; 5]; 9])));
    t.set_prop("autoResizeMode", Value::Int(0));
    for c in t.table_columns() {
        c.set_preferred_width(60);
    }
    t.set_prop("rowHeight", Value::Int(20));
    scroll_pane(t, 150, 80, rtl, (scroll::NEVER, scroll::NEVER));
    table::change_selection(t, r, c, false, false);
    scroll_to_start(t, if rtl { 299 } else { 0 }, a[1]);
    t.perform_action(a[5]);
    let (rs, cs) = (t.row_selection(), t.column_selection());
    format!("{:?} {:?} {} {} {} {}", rs.indices(), cs.indices(), num(rs.anchor()), num(rs.lead()), num(cs.anchor()), num(cs.lead()))
}

fn tree(a: &[&str]) -> String {
    let (rtl, r) = (a[2] == "1", a[3].parse::<usize>().unwrap());
    let m = DefaultTreeModel::new("root");
    for i in 0..3 {
        let n = m.add(m.root().unwrap(), format!("n{i}"));
        for k in 0..3 {
            m.add(n, format!("l{k}"));
        }
    }
    let t = Component::tree(Rc::new(m));
    t.set_prop("rowHeight", Value::Int(20));
    t.expand_row(1);
    t.expand_row(6);
    scroll_pane(t, 120, 80, rtl, (scroll::NEVER, scroll::NEVER));
    t.set_selected_rows(r, r);
    scroll_to_start(t, 0, a[1]);
    t.perform_action(a[4]);
    let sel: Vec<usize> = (0..t.tree_rows().len()).filter(|r| t.is_row_selected(*r)).collect();
    format!("{sel:?} {} {} {}", num(t.anchor_row()), num(t.lead_row()), t.tree_rows().len())
}

fn scroll_pane_actions(a: &[&str]) -> String {
    let p = Component::new(Kind::Panel);
    p.set_preferred_size(Some(Dimension::new(500, 500)));
    let sp = scroll_pane(p, 110, 110, a[1] == "1", (scroll::ALWAYS, scroll::ALWAYS));
    let (h, v) = (sp.horizontal_scroll_bar().unwrap(), sp.vertical_scroll_bar().unwrap());
    h.set_value(200);
    v.set_value(200);
    sp.perform_action(a[2]);
    let p = sp.view_position();
    format!("{} {} {} {}", h.range().value, v.range().value, p.x, p.y)
}

fn text(a: &[&str]) -> String {
    let (pos, with_selection) = (a[2].parse::<usize>().unwrap(), a[3] == "1");
    let c = match a[1] {
        "0" => Component::text_area("aaaa bb aaaa\naaaa bb\n\naaa. bb, cc", 0, 0),
        "1" => Component::text_field("aaaa bb aaaa aaaa bb  aaa. bb, cc", 0),
        "2" => Component::password_field("aaaa bb aaaa aaaa bb", 0),
        _ => Component::text_area("aa\n  bb  \n   \n\ncc dd\n", 0, 0),
    };
    let f = Component::new_raw(Kind::Frame);
    f.set_size(500, 500);
    f.set_layout(None);
    f.add(c);
    c.set_font(Some(flatlaf::util::font::Font::new("Monospaced", 0, 12.0)));
    c.set_size(400, 200);
    f.validate();
    let old = c.document().unwrap().text();
    c.set_caret_position(if with_selection { pos.saturating_sub(3) } else { pos });
    if with_selection {
        c.move_caret_position(pos);
    }
    c.perform_action(a[4]);
    let new = c.document().unwrap().text();
    let s = format!("{} {}", c.caret_mark(), c.caret_position());
    if new == old {
        s
    } else {
        format!("{s} {}", new.replace('\n', "|"))
    }
}

#[test]
fn same_as_in_java() {
    flatlaf::util::system_info::set_platform_override(Some(flatlaf::util::system_info::Platform::Linux));
    flatlaf::laf::themes::FlatLightLaf::setup();
    let mut failed = BTreeMap::<String, Vec<String>>::new();
    for line in include_str!("data/actions.txt").lines() {
        let a: Vec<&str> = line.split(' ').collect();
        // Java reveals the words of a password in some actions, which are not used in the input maps
        if a[0] == "text" && a[1] == "2" && (a[4].contains("-next-word") || a[4].contains("-previous-word")) {
            continue;
        }
        let (n, actual) = match a[0] {
            "list" => (6, list(&a)),
            "table" => (6, table(&a)),
            "tree" => (5, tree(&a)),
            "scroll" => (3, scroll_pane_actions(&a)),
            _ => (5, text(&a)),
        };
        let expected = a[n..].join(" ");
        if actual != expected {
            failed.entry(format!("{} {}", a[0], a[n - 1])).or_default().push(format!("{}: expected {expected}, was {actual}", a[..n].join(" ")));
        }
    }
    for (k, v) in &failed {
        println!("{k}: {}\n    {}", v.len(), v[..v.len().min(4)].join("\n    "));
    }
    assert!(failed.is_empty(), "{} actions are different", failed.len());
}

/// The components support all actions that they have in Java.
#[test]
fn all_actions_supported() {
    flatlaf::laf::themes::FlatLightLaf::setup();
    // actions that are not consumed in the initial state (to let other components handle the key)
    const NOT_CONSUMED: &[&str] = &[
        "notify-field-accept", "reset-field-edit", "combo box: enterPressed", "combo box: hidePopup", "table: cancel", "tree: cancel",
    ];
    let focused = |c: Component| {
        c.ui().unwrap().handle_event(c, &Event::Focus(FocusEvent { gained: true, temporary: false, opposite: None }));
        c
    };
    let desktop = || {
        let d = Component::desktop_pane();
        d.set_size(400, 400);
        let f = Component::internal_frame("a", true, true, true, true);
        f.set_size(200, 200);
        d.add(f);
        f.set_visible(true);
        internal_frame::set_selected(f, true);
        d.perform_action("resize");
        d
    };
    let list = || {
        let l = Component::list(["a", "b"]);
        l.set_prop("layoutOrientation", Value::Int(2));
        l
    };
    let table = || Component::table(Rc::new(DefaultTableModel::new(&["a", "b"], vec![vec![Value::Null; 2]; 2])));
    let create: Vec<(&str, Box<dyn Fn() -> Component>)> = vec![
        ("button", Box::new(|| Component::button("a"))),
        ("check box", Box::new(|| Component::check_box("a"))),
        ("menu bar", Box::new(|| Component::new(Kind::MenuBar))),
        ("menu", Box::new(|| Component::menu("a"))),
        ("menu item", Box::new(|| Component::menu_item("a"))),
        ("combo box", Box::new(|| Component::combo_box(["a", "b"]))),
        ("desktop", Box::new(desktop)),
        ("editor pane", Box::new(|| Component::new(Kind::EditorPane))),
        ("text pane", Box::new(|| Component::new(Kind::TextPane))),
        ("text area", Box::new(|| Component::text_area("a b", 0, 0))),
        ("text field", Box::new(|| Component::text_field("a b", 0))),
        ("password", Box::new(|| Component::password_field("a b", 0))),
        ("formatted", Box::new(|| Component::new(Kind::FormattedTextField))),
        ("list", Box::new(list)),
        ("table", Box::new(table)),
        ("table header", Box::new(move || {
            let h = table().table_header().unwrap();
            table_header::focus_header(h);
            h
        })),
        ("tree", Box::new(|| Component::new(Kind::Tree))),
        ("option pane", Box::new(|| Component::new(Kind::OptionPane))),
        ("root pane", Box::new(|| Component::new(Kind::RootPane))),
        ("scroll bar", Box::new(|| Component::new(Kind::ScrollBar))),
        ("slider", Box::new(|| Component::new(Kind::Slider))),
        ("scroll pane", Box::new(|| Component::scroll_pane(Component::new(Kind::Panel)))),
        ("spinner", Box::new(|| Component::new(Kind::Spinner))),
        ("split pane", Box::new(move || focused(Component::split_pane(1, Component::button("a"), Component::button("b"))))),
        ("tabbed pane", Box::new(|| Component::new(Kind::TabbedPane))),
        ("tool bar", Box::new(|| Component::new(Kind::ToolBar))),
        ("internal frame", Box::new(|| Component::new(Kind::InternalFrame))),
    ];
    let mut missing = Vec::new();
    for (name, f) in create {
        let names = f().action_names();
        assert!(!names.is_empty(), "{name}");
        for a in names {
            if !f().perform_action(a) && !NOT_CONSUMED.contains(&a) && !NOT_CONSUMED.contains(&format!("{name}: {a}").as_str()) {
                missing.push(format!("{name}: {a}"));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

/// Font and alignment actions of text panes.
#[test]
fn styled_text_actions() {
    use flatlaf::swing::document::{Align, CharStyle};
    flatlaf::laf::themes::FlatLightLaf::setup();
    let bold = |s: &CharStyle| s.bold == Some(true);
    // caret, mark, bold characters after toggling and after typing two characters (as in Java)
    let data = [
        (0, 1, "BB--", "BBB---"), (1, 2, "----", "------"), (0, 2, "BB--", "BB---"), (3, 1, "----", "-----"),
        (0, 0, "-B--", "BB-B---"), (1, 1, "-B--", "-BBB---"), (2, 2, "-B--", "-B-----"), (3, 3, "-B--", "-B-BB--"),
    ];
    for (mark, dot, toggled, typed) in data {
        let c = Component::new(Kind::TextPane);
        let d = c.document().unwrap();
        d.append_styled("a", CharStyle::default());
        d.append_styled("b", CharStyle { bold: Some(true), ..Default::default() });
        d.append_styled("c\nd", CharStyle::default());
        c.select(mark, dot);
        let styles = || (0..d.len()).map(|i| if bold(&d.character_style(i)) { 'B' } else { '-' }).collect::<String>();
        assert!(c.perform_action("font-bold"));
        assert_eq!(&styles()[..4], toggled, "{mark} {dot}");
        c.perform_action_with_command("default-typed", "x");
        c.perform_action_with_command("default-typed", "y");
        assert_eq!(styles(), typed, "{mark} {dot}");
        c.perform_action("font-size-24");
        c.perform_action_with_command("font-family-Serif", "Inter");
        c.perform_action("right-justify");
        assert_eq!(d.paragraph_style(d.line_at(c.selection_start()).0).align, Align::Right);
        c.perform_action_with_command("insert-content", "z");
        let st = d.character_style(c.caret_position() - 1);
        assert_eq!((st.size, st.family.as_deref()), (Some(24.0), Some("Inter")));
        assert!(d.dump().contains("size=24 ") || d.dump().contains("size=24>"));
    }
}

/// The focused tab is not selected if the selection does not follow the focus (values recorded in Java).
#[test]
fn tabbed_pane_selection_does_not_follow_focus() {
    flatlaf::ui_manager::put("TabbedPane.selectionFollowsFocus", Value::Bool(false));
    flatlaf::laf::themes::FlatLightLaf::setup();
    let c = Component::new(Kind::TabbedPane);
    for i in 0..5 {
        c.add_tab(&format!("t{i}"), Component::new(Kind::Panel));
    }
    c.set_size(400, 200);
    let data = [
        ("navigateRight", 0), ("navigateRight", 0), ("selectTabWithFocus", 2), ("navigateLeft", 2), ("navigateLeft", 2), ("navigateLeft", 2), ("navigateLeft", 2),
        ("selectTabWithFocus", 3), ("navigateRight", 3), ("#2", 2), ("navigateRight", 2), ("selectTabWithFocus", 3),
    ];
    for (action, expected) in data {
        if action == "#2" {
            c.set_selected_tab(Some(2));
        } else {
            assert!(c.perform_action(action));
        }
        assert_eq!(c.selected_tab(), Some(expected), "{action}");
    }
    flatlaf::ui_manager::put("TabbedPane.selectionFollowsFocus", Value::Null);
}

/// Replaced text gets the style of the first selected character (as in Java).
#[test]
fn replace_styled_selection() {
    use flatlaf::swing::document::CharStyle;
    flatlaf::laf::themes::FlatLightLaf::setup();
    for (mark, dot, expected) in [(0, 1, "--B---"), (2, 1, "-BB---"), (0, 2, "-----"), (1, 3, "-BB--"), (2, 3, "-B----")] {
        let c = Component::new(Kind::TextPane);
        let d = c.document().unwrap();
        d.append_styled("a", CharStyle::default());
        d.append_styled("b", CharStyle { bold: Some(true), ..Default::default() });
        d.append_styled("c\nd", CharStyle::default());
        c.select(mark, dot);
        c.replace_selection("xy");
        let styles: String = (0..d.len()).map(|i| if d.character_style(i).bold == Some(true) { 'B' } else { '-' }).collect();
        assert_eq!(styles, expected, "{mark} {dot}");
    }
}
