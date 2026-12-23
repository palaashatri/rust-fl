use super::range::sized;
use super::*;

/// Tree with sample data and first child of root expanded.
pub fn tree() -> Component {
    let t = Component::new(Kind::Tree);
    t.expand_row(1);
    t
}
fn icons(t: Component) {
    for (p, k) in [("leafIcon", "Tree.leafIcon"), ("openIcon", "Tree.openIcon"), ("closedIcon", "Tree.closedIcon")] {
        t.set_prop(p, ui_icon(k));
    }
}

pub fn add(s: &mut Scenes) {
    type F = Box<dyn Fn(Component)>;
    let sel = |a: usize, b: usize| -> F { Box::new(move |t| t.set_selected_rows(a, b)) };
    let size = |h: i32| -> F {
        Box::new(move |t| {
            sized(t, 200, h);
        })
    };
    let st = |x: &'static str| -> F { Box::new(move |t| style(t, x)) };
    let foc = || -> F { Box::new(focus) };
    let rtl = || -> F { Box::new(|t| t.set_left_to_right(false)) };
    let nowide = || -> F { Box::new(|t| prop(t, "JTree.wideSelection", false)) };
    let handles = || -> F { Box::new(|t| t.set_prop("showsRootHandles", true)) };
    let noroot = || -> F { Box::new(|t| t.set_prop("rootVisible", false)) };
    let ico = || -> F { Box::new(icons) };
    let add = || -> F { Box::new(|t| t.add_selected_node(t.node_of_row(3).unwrap())) };
    let list: Vec<(&str, Vec<F>)> = vec![
        ("tree", vec![]),
        ("tree-sel", vec![sel(2, 3)]),
        ("tree-sel-focused", vec![sel(2, 3), foc()]),
        ("tree-handles", vec![sel(1, 1), foc(), handles(), size(200)]),
        ("tree-noroot", vec![noroot(), handles()]),
        ("tree-noroot-nohandles", vec![noroot()]),
        ("tree-rtl", vec![rtl(), sel(1, 1), size(200)]),
        ("tree-disabled", vec![Box::new(|t| t.set_enabled(false)), sel(1, 1)]),
        ("tree-nowide", vec![nowide(), sel(1, 3), size(200)]),
        ("tree-nowide-focused", vec![nowide(), sel(1, 3), foc(), size(200)]),
        ("tree-icons", vec![ico(), sel(1, 3), foc(), size(220)]),
        ("tree-icons-nowide-arc", vec![ico(), sel(1, 3), nowide(), st("selectionArc:12"), size(220)]),
        ("tree-icons-nowide-rtl", vec![ico(), rtl(), sel(1, 3), nowide(), size(220)]),
        ("tree-styled", vec![ico(), st("icon.arrowType:triangle; icon.expandedColor:#f00; icon.collapsedColor:#0f0; icon.leafColor:#00f; icon.closedColor:#0ff; icon.openColor:#f0f; rowHeight:26; selectionBackground:#ff0; selectionForeground:#f00; font:+3; background:#eff; alternateRowColor:#fdd"), sel(4, 5), foc(), size(280)]),
        ("tree-insets", vec![st("selectionArc:10; selectionInsets:1,2,1,2"), sel(1, 3), foc(), size(200)]),
        ("tree-arc", vec![st("selectionArc:10"), sel(1, 3), foc(), size(200)]),
        ("tree-widecell", vec![st("wideCellRenderer:true; showCellFocusIndicator:true"), sel(1, 1), add(), foc(), size(200)]),
        ("tree-widecell-rtl", vec![st("wideCellRenderer:true; showCellFocusIndicator:true"), rtl(), sel(1, 1), add(), foc(), size(200)]),
        ("tree-lead", vec![sel(1, 1), Box::new(|t| flatlaf::swing::tree::set_lead_row(t, 4)), foc()]),
        ("tree-nopaint", vec![Box::new(|t| prop(t, "JTree.paintSelection", false)), sel(1, 2)]),
        ("tree-lines", vec![]),
        ("tree-lines-noroot", vec![noroot(), handles()]),
        ("tree-lines-rtl", vec![rtl(), handles()]),
    ];
    for (name, fs) in list {
        let t = tree();
        for f in fs {
            f(t);
        }
        s.put(name, t);
    }
    s.put("tree-sp", Component::scroll_pane(tree()));
    let t = tree();
    t.expand_row(6);
    t.set_prop("visibleRowCount", 5);
    s.put("tree-sp5", Component::scroll_pane(t));
    let t = tree();
    t.set_selected_rows(1, 1);
    focus(t);
    s.put("tree-sp-large", sized(Component::scroll_pane(t), 200, 150));
}
