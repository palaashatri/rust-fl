//! Behavior of tables, trees and the status bar.

use std::rc::Rc;

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::swing::layout::{BorderLayout, CENTER};
use flatlaf::swing::table::{self, ColumnClass, DefaultTableModel, SortOrder};
use flatlaf::swing::tree::{DefaultTreeModel, TreeModel};
use flatlaf::swing::{input, window};
use flatlaf::ui::event::{KeyEvent, KeyEventKind, MouseButton::Left};
use flatlaf::ui::Kind;
use flatlaf::{ui_manager, Color, Component, Insets, Point, Value};
use flatlaf_swingx::highlighter::{self, predicate, Highlighter};
use flatlaf_swingx::*;

fn setup() {
    flatlaf_swingx::install();
    FlatLightLaf::setup();
}
fn show(c: Component, width: i32, height: i32) -> Component {
    let f = window::frame("Test");
    let p = window::content_pane(f);
    p.set_layout(Some(BorderLayout::new(0, 0)));
    p.add_to(c, CENTER);
    f.set_size(width, height);
    window::show(f);
    window::set_active(Some(f));
    f.validate();
    f
}
fn viewport_size(t: Component) -> flatlaf::Dimension {
    flatlaf::swing::scroll::scrollable(t).unwrap().preferred_viewport_size(t)
}
fn click(w: Component, c: Component, x: i32, y: i32, count: usize) {
    let p = c.location_in_root();
    let p = Point::new(p.x + x, p.y + y);
    input::mouse_moved(w, p, 0);
    for _ in 0..count {
        input::mouse_pressed(w, p, Left, 0);
        input::mouse_released(w, p, Left, 0);
    }
}
fn key(w: Component, k: &str) {
    let ks = KeyStroke::parse(k).unwrap();
    input::key_event(w, &KeyEvent { kind: KeyEventKind::Pressed, key: ks.key.clone(), ch: None, modifiers: ks.modifiers, consumed: false });
}
fn model() -> Rc<DefaultTableModel> {
    let row = |s: &str, n: i32| vec![Value::str(s), Value::Int(n), Value::Bool(n % 2 == 0)];
    Rc::new(
        DefaultTableModel::new(&["Name", "A number with a long name", "Even"], vec![row("one", 1234567), row("two", 22), row("three", 3), row("four", 44)])
            .with_classes(&[ColumnClass::Object, ColumnClass::Number, ColumnClass::Boolean]),
    )
}

#[test]
fn table_defaults() {
    setup();
    let t = JXTable::new(model());
    let widths: Vec<i32> = t.table_columns().iter().map(|c| c.preferred_width.get()).collect();
    assert_eq!((widths[0], widths[2]), (75, 75));
    assert!(widths[1] > 120, "{widths:?}");
    let s = viewport_size(t.component());
    assert_eq!(s.width, widths.iter().sum::<i32>());
    assert_eq!(s.height, 20 * t.prop_int("rowHeight"));
    t.set_visible_row_count(3);
    t.set_visible_column_count(Some(1));
    let s = viewport_size(t.component());
    assert_eq!((s.width, s.height), (75, 3 * t.prop_int("rowHeight")));
    assert_eq!(t.string_at(0, 1), "1,234,567");
    t.pack_column(1);
    let packed = t.table_columns()[1].preferred_width.get();
    assert_eq!(packed, widths[1] + 8);
}

#[test]
fn table_sorting() {
    setup();
    let t = JXTable::new(model());
    assert!(t.is_sortable());
    t.toggle_sort_order(0);
    assert_eq!(t.sort_order(0), Some(SortOrder::Ascending));
    assert_eq!(t.string_at(0, 0), "four");
    t.toggle_sort_order(0);
    assert_eq!(t.string_at(0, 0), "two");
    t.toggle_sort_order(0);
    assert_eq!(t.sort_order(0), Some(SortOrder::Ascending));
    t.reset_sort_order();
    assert_eq!((t.sort_order(0), t.string_at(0, 0)), (None, "one".to_string()));
    t.set_sort_order(1, SortOrder::Descending);
    assert_eq!(t.string_at(3, 0), "three");
    t.set_sortable(false);
    assert_eq!(t.string_at(0, 0), "one");
}

#[test]
fn horizontal_scrolling_fills_viewport() {
    setup();
    let sp = Component::new(Kind::ScrollPane);
    let t = JXTable::new(model());
    sp.set_viewport_view(Some(t.component()));
    t.set_horizontal_scroll_enabled(true);
    assert!(t.is_horizontal_scroll_enabled());
    let f = show(sp, 700, 200);
    let sum = || t.table_columns().iter().map(|c| c.width.get()).sum::<i32>();
    assert!(sum() > 600, "{}", sum());
    f.set_size(200, 200);
    f.validate();
    assert_eq!(t.width(), t.table_columns().iter().map(|c| c.preferred_width.get()).sum::<i32>());
    t.set_horizontal_scroll_enabled(false);
    f.validate();
    assert!(t.width() < 200);
}

#[test]
fn highlighters() {
    setup();
    let t = JXTable::new(model());
    let striping = ui_manager::get_color("UIColorHighlighter.stripingBackground");
    let base = t.background();
    let red = Color::rgb(255, 0, 0);
    t.set_highlighters(vec![
        highlighter::simple_striping(),
        Highlighter::colors(predicate::pattern(regex::Regex::new("^t").unwrap(), Some(0), None), None, Some(red), None, Some(Color::rgb(0, 0, 255))),
        Highlighter::shading(predicate::column(&[1])),
    ]);
    t.row_selection().set_interval(1, 1);
    let look = |row, column| {
        let r = table::prepare_renderer(t.component(), row, column);
        (r.background(), r.foreground())
    };
    assert_eq!(look(0, 0), (base, t.foreground()));
    assert_eq!(look(2, 0), (base, Some(red)));
    assert_eq!(look(3, 0), (striping, t.foreground()));
    // stripes are not shown in selected rows
    assert_eq!(look(1, 0).1, Some(Color::rgb(0, 0, 255)));
    assert_ne!(look(1, 0).0, striping);
    // white becomes 5% darker
    assert_eq!(look(0, 1).0, Some(Color::rgb(242, 242, 242)));
    // changes do not add up or leak into other cells
    for _ in 0..3 {
        assert_eq!(look(0, 1).0, Some(Color::rgb(242, 242, 242)));
        assert_eq!(look(0, 0), (base, t.foreground()));
        assert_eq!(look(0, 2).0, base);
    }
    t.set_highlighters(vec![]);
    assert_eq!(look(3, 0), (base, t.foreground()));

    // translucent colors are blended
    t.add_highlighter(Highlighter::color(predicate::always(), Some(Color { r: 255, g: 0, b: 0, a: 51 }), None));
    assert_eq!(look(0, 0).0, Some(Color::rgb(255, 203, 203)));
    // alignment is reverted
    t.set_highlighters(vec![Highlighter::alignment(predicate::even(), flatlaf::swing::constants::RIGHT)]);
    let align = |row| table::prepare_renderer(t.component(), row, 0).prop_int("horizontalAlignment");
    assert_ne!(align(0), align(1));
}

#[test]
fn rollover() {
    setup();
    let t = JXTable::new(model());
    let sp = Component::new(Kind::ScrollPane);
    sp.set_viewport_view(Some(t.component()));
    let f = show(sp, 400, 300);
    t.add_highlighter(Highlighter::color(predicate::rollover_row(), Some(Color::CYAN), None));
    let p = t.location_in_root();
    input::mouse_moved(f, Point::new(p.x + 5, p.y + 25), 0);
    assert_eq!(t.rollover(), Some((1, 0)));
    let bg = |row| table::prepare_renderer(t.component(), row, 0).background();
    assert_eq!((bg(0) == Some(Color::CYAN), bg(1)), (false, Some(Color::CYAN)));
    t.set_rollover_enabled(false);
    input::mouse_moved(f, Point::new(p.x + 5, p.y + 5), 0);
    assert_eq!(t.rollover(), None);
}

fn tree_table_model() -> Rc<DefaultTreeTableModel> {
    let m = DefaultTreeTableModel::new(&["Name", "Size"], vec![Value::str("root")]);
    let v = |s: &str, n: i32| vec![Value::str(s), Value::Int(n)];
    let a = m.add(0, v("a", 1)); // 1
    m.add(a, v("a1", 2)); // 2
    let b = m.add(a, v("a2", 3)); // 3
    m.add(b, v("a21", 4)); // 4
    m.add(0, v("b", 5)); // 5
    Rc::new(m)
}

#[test]
fn tree_table() {
    setup();
    let m = tree_table_model();
    let t = JXTreeTable::new(m.clone());
    let sp = Component::new(Kind::ScrollPane);
    sp.set_viewport_view(Some(t.component()));
    let f = show(sp, 400, 300);
    let names = || (0..t.row_count()).map(|r| t.table().string_at(r, 0)).collect::<Vec<_>>().join(" ");
    assert_eq!(names(), "a b");

    // arrow expands without selecting
    click(f, t.component(), 7, 10, 1);
    assert_eq!(names(), "a a1 a2 b");
    assert!(t.selected_nodes().is_empty());
    // click on text selects; double-click does not expand
    click(f, t.component(), 60, 50, 1);
    assert_eq!(t.selected_nodes(), [3]);
    assert_eq!(names(), "a a1 a2 b");
    // expanding keeps selection
    t.component().row_selection().set_interval(3, 3);
    t.expand_node(3);
    assert_eq!(names(), "a a1 a2 a21 b");
    assert_eq!(t.selected_nodes(), [5]);
    assert_eq!(t.component().row_selection().indices(), [4]);
    // collapsing selects the collapsed node instead of its descendants
    t.component().row_selection().set_interval(3, 3);
    click(f, t.component(), 7, 10, 1);
    assert_eq!((names().as_str(), t.selected_nodes()), ("a b", vec![1]));

    t.expand_all();
    assert_eq!(names(), "a a1 a2 a21 b");
    t.collapse_all();
    assert_eq!(names(), "a b");
    t.set_root_visible(true);
    assert_eq!(names(), "root a b");
    t.set_root_visible(false);

    // changed model
    m.add(0, vec![Value::str("c"), Value::Int(6)]);
    m.remove(1);
    t.tree_table_changed();
    assert_eq!(names(), "b c");

    // painting with another look and feel
    FlatDarkLaf::setup();
    f.update_component_tree_ui();
    f.validate();
    let image = flatlaf::graphics::Image::paint(400, 300, |g| f.paint(g)).unwrap();
    assert!(image.width() == 400);
}

#[test]
fn tree_table_expansion() {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    setup();
    let m = tree_table_model();
    let t = JXTreeTable::new(m.clone());
    t.component().set_size(200, 100);
    t.component().validate();
    let log: Rc<RefCell<Vec<(usize, bool)>>> = Rc::default();
    let l = log.clone();
    t.on_expansion(move |_, n, expanded| l.borrow_mut().push((n, expanded)));
    let allow = Rc::new(Cell::new(false));
    let a = allow.clone();
    t.on_will_expand(move |_, _, _| a.get());
    t.expand_row(0);
    assert_eq!((t.row_count(), t.is_row_expanded(0)), (2, false));
    allow.set(true);
    // ancestors are expanded first
    assert!(!t.is_node_visible(4));
    t.scroll_node_to_visible(4);
    assert!(t.is_node_visible(4) && t.is_row_expanded(0));
    assert_eq!(*log.borrow(), [(1, true), (3, true)]);
    assert_eq!((t.node_at(5, 5), t.node_at(5, 5000)), (Some(1), None));
    allow.set(false);
    t.collapse_row(0);
    assert!(t.is_row_expanded(0));
    allow.set(true);
    t.collapse_row(0);
    assert_eq!((t.row_count(), log.borrow().last().copied()), (2, Some((1, false))));

    let n = m.insert(1, 0, vec![Value::str("n")]);
    assert_eq!((m.path_to_root(n), m.child(1, 0), m.is_leaf(n)), (vec![0, 1, n], Some(n), true));
    m.set_allows_children(n, true);
    assert!(!m.is_leaf(n));

    let icon = flatlaf::icons::FlatIcon::new("x", 30, 10, Some(flatlaf::Color::rgb(255, 0, 0)), |_, g| g.fill_rect(0, 0, 30, 10));
    let red = |t: &JXTreeTable| {
        let c = t.component();
        let i = flatlaf::graphics::Image::paint(200, 40, |g| c.paint(g)).unwrap();
        (0..200).filter(|x| i.pixel(*x, 10) == Some(flatlaf::Color::rgb(255, 0, 0))).count()
    };
    assert_eq!(red(&t), 0);
    t.set_closed_icon(Some(Rc::new(icon)));
    assert!(red(&t) > 20);
    t.set_closed_icon(None);
    assert_eq!(red(&t), 0);
}

#[test]
fn tree_table_editing() {
    setup();
    let m = tree_table_model();
    let t = JXTreeTable::new(m.clone());
    let sp = Component::new(Kind::ScrollPane);
    sp.set_viewport_view(Some(t.component()));
    let f = show(sp, 400, 300);
    click(f, t.component(), 60, 10, 2);
    assert!(t.is_table_editing());
    let field = flatlaf::ui::focus::focus_owner().unwrap();
    assert_eq!((field.kind(), field.text().as_str()), (Kind::TextField, "a"));
    field.set_text("changed");
    key(f, "ENTER");
    assert!(!t.is_table_editing());
    assert_eq!(m.value(1).as_str(), Some("changed"));
}

#[test]
fn file_system_model() {
    let dir = std::env::temp_dir().join(format!("flatlaf-swingx-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("folder")).unwrap();
    std::fs::write(dir.join("folder/file.txt"), "12345").unwrap();
    let m = FileSystemModel::new(&dir);
    assert_eq!((m.child_count(0), m.is_leaf(0)), (1, false));
    let folder = m.child(0, 0).unwrap();
    assert_eq!(m.value(folder).as_str(), Some("folder"));
    assert_eq!((m.value_at(folder, 1), m.value_at(folder, 2)), (Value::Int(0), Value::Bool(true)));
    let file = m.child(folder, 0).unwrap();
    assert!(m.is_leaf(file) && m.child_count(file) == 0);
    assert_eq!((m.value_at(file, 1), m.value_at(file, 2)), (Value::Int(5), Value::Bool(false)));
    assert_eq!(m.path(file), Some(dir.join("folder/file.txt")));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn tree() {
    setup();
    let t = JXTree::new(Rc::new(DefaultTreeModel::sample()));
    show(t.component(), 200, 400);
    assert_eq!(t.tree_rows().len(), 4);
    t.expand_all();
    assert_eq!(t.tree_rows().len(), 16);
    t.collapse_all();
    assert_eq!(t.tree_rows().len(), 1);
    t.expand_all();

    let renderer = |row: usize| {
        let node = t.tree_rows()[row].node;
        let st = flatlaf::swing::tree::TreeCellState { node, row, selected: false, expanded: row < 2, leaf: row >= 2, focused: false };
        flatlaf::swing::tree::render(t.component(), &t.tree_model().value(node), st)
    };
    assert!(renderer(0).icon().is_some() && renderer(3).icon().is_some());
    let normal = renderer(2).foreground();
    t.add_highlighter(Highlighter::color(predicate::and(vec![predicate::depth(&[2]), predicate::odd()]), None, Some(Color::CYAN)));
    assert_eq!(renderer(3).foreground(), Some(Color::CYAN));
    assert_eq!((renderer(0).foreground(), renderer(2).foreground()), (normal, normal));
}

#[test]
fn status_bar() {
    setup();
    let b = JXStatusBar::new();
    let (l1, l2, l3) = (Component::label("a"), Component::label("b"), Component::label("c"));
    b.add_constrained(l1, Constraint::fixed_width(100));
    b.add_constrained(l2, Constraint::fill().with_insets(Insets::new(1, 3, 1, 3)));
    b.add_constrained(l3, Constraint::fill());
    let p = b.component().preferred_size();
    let w2 = l2.preferred_size().width;
    let w3 = l3.preferred_size().width;
    assert_eq!(p.width, 27 + 100 + w2 + 6 + w3);
    assert_eq!(p.height, 8 + l2.preferred_size().height + 2);
    b.component().set_size(400, p.height);
    b.component().do_layout();
    let h = l2.preferred_size().height;
    assert_eq!((l1.x(), l1.y(), l1.width(), l1.height()), (5, 4, 100, h + 2));
    let free = 400 - 27 - 20 - 100 - 6 - w2 - w3;
    assert_eq!((l2.x(), l2.y(), l2.width(), l2.height()), (118, 5, w2 + free / 2, h));
    assert_eq!(l3.x() + l3.width(), 400 - 22);
    // without separators
    b.component().put_client_property("auto-add-separator", false);
    b.component().do_layout();
    assert_eq!(l2.x(), 108);

    // resize window with handle in the lower right corner
    b.set_resize_handle_enabled(true);
    let f = show(b.component(), 300, 100);
    let p = Point::new(f.width() - 12, f.height() - 12);
    input::mouse_moved(f, p, 0);
    input::mouse_pressed(f, p, Left, 0);
    let (w, h) = (f.width(), f.height());
    input::mouse_moved(f, Point::new(p.x + 30, p.y + 20), 0);
    input::mouse_released(f, Point::new(p.x + 30, p.y + 20), Left, 0);
    assert_eq!((f.width(), f.height()), (w + 30, h + 20));
}
