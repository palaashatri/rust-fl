use super::range::sized;
use super::*;
use flatlaf::swing::list::*;
use flatlaf::swing::scroll::*;
use flatlaf::swing::selection::SelectionMode;

pub const ITEMS: [&str; 11] = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon is longer", "Zeta", "Eta", "Theta", "Iota", "Kappa", "Lambda"];

fn list(n: usize) -> Component {
    Component::list(ITEMS[..n].iter().copied())
}
fn select(c: Component, a: usize, b: usize) {
    c.list_selection().set_interval(a, b);
}
fn wrap(c: Component, o: i32, rows: i32) -> Component {
    c.set_prop("layoutOrientation", o);
    c.set_prop("visibleRowCount", rows);
    c
}

pub fn add(s: &mut Scenes) {
    s.put("list-empty", Component::list(Vec::<&str>::new()));
    s.put("list", list(4));
    let c = list(4);
    select(c, 1, 2);
    s.put("list-sel", c);
    let c = list(4);
    select(c, 1, 2);
    focus(c);
    s.put("list-sel-focused", c);
    let c = list(4);
    select(c, 1, 1);
    focus(c);
    style(c, "showCellFocusIndicator:true");
    c.list_selection().add_interval(3, 3);
    s.put("list-focus-ind", c);
    let c = list(5);
    select(c, 1, 3);
    focus(c);
    style(c, "selectionArc:10");
    s.put("list-arc", c);
    let c = list(5);
    select(c, 1, 3);
    focus(c);
    style(c, "selectionArc:10; selectionInsets:1,2,1,2; cellMargins:4,10,4,10; alternateRowColor:#ffe; selectionBackground:#f00; selectionForeground:#ff0");
    s.put("list-insets", c);
    let c = list(4);
    select(c, 1, 2);
    c.set_enabled(false);
    s.put("list-disabled", c);
    let c = list(4);
    c.set_left_to_right(false);
    c.set_selection_mode(SelectionMode::Single);
    select(c, 1, 2);
    s.put("list-rtl", c);
    for (o, n) in [(LAYOUT_VERTICAL_WRAP, "vwrap"), (LAYOUT_HORIZONTAL_WRAP, "hwrap")] {
        let c = wrap(list(11), o, 4);
        select(c, 1, 5);
        focus(c);
        style(c, "selectionArc:10");
        s.put(&format!("list-{n}"), c);
        let c = wrap(list(11), o, 4);
        select(c, 1, 5);
        c.set_left_to_right(false);
        style(c, "selectionArc:10; selectionInsets:0,2,0,2");
        s.put(&format!("list-{n}-rtl"), c);
        s.put(&format!("list-{n}-sp"), sized(Component::scroll_pane(wrap(list(11), o, 0)), 200, 100));
    }
    let c = list(4);
    c.set_prop("fixedCellHeight", 30);
    c.set_prop("fixedCellWidth", 100);
    s.put("list-fixed", c);
    let c = list(4);
    c.set_list_drop_location(Some(DropLocation { index: 1, insert: true }));
    s.put("list-dropline", c);

    // scroll panes
    let sp = Component::scroll_pane;
    s.put("sp-empty", Component::new(Kind::ScrollPane));
    s.put("sp-list", sp(list(4)));
    s.put("sp-list-long", sp(list(11)));
    let c = sp(list(11));
    focus(c.view().unwrap());
    s.put("sp-list-focused", c);
    s.put("sp-list-small", sized(sp(list(11)), 80, 80));
    s.put("sp-list-small-rtl", {
        let c = sized(sp(list(11)), 80, 80);
        c.set_left_to_right(false);
        c.view().unwrap().set_left_to_right(false);
        c
    });
    let c = sp(list(4));
    c.set_prop("verticalScrollBarPolicy", ALWAYS);
    c.set_prop("horizontalScrollBarPolicy", ALWAYS);
    s.put("sp-always", c);
    let c = sp(list(11));
    c.set_prop("verticalScrollBarPolicy", NEVER);
    s.put("sp-never", c);
    for arc in [10, 30] {
        let c = sized(sp(list(11)), 150, 120);
        style(c, &format!("arc:{arc}"));
        s.put(&format!("sp-arc{arc}"), c);
        let c = sized(sp(list(11)), 100, 90);
        style(c, &format!("arc:{arc}"));
        focus(c.view().unwrap());
        s.put(&format!("sp-arc{arc}-focused"), c);
    }
    let c = sized(sp(list(11)), 150, 120);
    style(c, "arc:20");
    c.set_left_to_right(false);
    s.put("sp-arc-rtl", c);
    let c = sized(sp(list(11)), 150, 120);
    prop(c, "JComponent.outline", "error");
    s.put("sp-error", c);
    let c = sized(sp(list(11)), 150, 120);
    style(c, "showButtons:true");
    s.put("sp-buttons", c);
    let c = sized(sp(list(11)), 150, 120);
    c.set_header_view(COLUMN_HEADER, Some(new(Kind::Label, "Column header")));
    c.set_header_view(ROW_HEADER, Some(new(Kind::Label, "Row")));
    for (k, t) in [(UPPER_LEFT_CORNER, "A"), (LOWER_RIGHT_CORNER, "B")] {
        c.set_corner(k, Some(new(Kind::Button, t)));
    }
    s.put("sp-headers", c);
    s.put("sp-area", sp(Component::text_area("Some text\nin a text area\nin scroll pane", 5, 15)));
    let t = Component::text_area("This is a longer text which needs to be wrapped at some point and even more text\nAnd another line", 0, 0);
    t.set_prop("lineWrap", true);
    t.set_prop("wrapStyleWord", true);
    s.put("sp-area-wrap", sized(sp(t), 120, 80));
    let b = new(Kind::Button, "Button");
    b.set_preferred_size(Some(flatlaf::util::geom::Dimension::new(200, 200)));
    s.put("sp-button", sized(sp(b), 100, 100));
    s.put("sp-button-large", sized(sp(new(Kind::Button, "Button")), 100, 100));
}
