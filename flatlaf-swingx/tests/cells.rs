//! Searching, sorting, filtering, renderers and columns. Expected results are from SwingX for Java.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::table::{ColumnClass, DefaultTableModel, SortOrder};
use flatlaf::swing::tree::{DefaultTreeModel, TreeModel};
use flatlaf::{Color, Component, Value};
use flatlaf_swingx::highlighter::{predicate, Highlighter};
use flatlaf_swingx::renderer::{string_values, HyperlinkProvider, LabelProvider, MappedValue};
use flatlaf_swingx::search::{CellSearchable, MatchRule, PatternModel, PatternProperty, RecentSearches, Searchable, TextSearchable};
use flatlaf_swingx::{filters, HyperlinkAction, JXFindPanel, JXList, JXSearchPanel, JXTable, JXTree, LinkModel};
use regex::Regex;

fn setup() {
    flatlaf_swingx::install();
    FlatLightLaf::setup();
    // same sizes on all platforms
    flatlaf_fonts_inter::install_lazy();
    flatlaf::ui_manager::put("defaultFont", flatlaf::Font::new(flatlaf_fonts_inter::FAMILY, 0, 13.0));
}
fn s(v: &[&str]) -> Vec<Value> {
    v.iter().map(|s| Value::str(s)).collect()
}
fn table(names: &[&str], rows: &[&[&str]]) -> JXTable {
    JXTable::new(Rc::new(DefaultTableModel::new(names, rows.iter().map(|r| s(r)).collect())))
}
fn re(s: &str) -> Regex {
    Regex::new(&format!("(?i){s}")).unwrap()
}

#[test]
fn pattern_model() {
    let mut count = 0;
    for line in include_str!("data/java_models.txt").lines().filter(|l| l.starts_with("pattern ") && l.contains("' ")) {
        let (head, result) = line.split_once(" -> ").unwrap();
        let (rule, rest) = head[8..].split_once(" '").unwrap();
        let (text, case) = rest.rsplit_once("' ").unwrap();
        let m = PatternModel::new();
        match rule {
            "contains" => m.set_match_rule(MatchRule::Contains),
            "equals" => m.set_match_rule(MatchRule::Equals),
            "startsWith" => m.set_match_rule(MatchRule::StartsWith),
            "endsWith" => m.set_match_rule(MatchRule::EndsWith),
            "regex" => m.set_regex_creator(PatternModel::regular_expression()),
            _ => panic!("{rule}"),
        }
        m.set_case_sensitive(case == "1");
        assert_eq!(m.set_raw_text(text), !result.contains("Exception"), "{line}");
        assert_eq!(m.is_empty(), result.contains("empty=true"), "{line}");
        assert_eq!(m.pattern().is_none(), result.starts_with("null"), "{line}");
        if let Some(p) = m.pattern() {
            let java = result.split(' ').next().unwrap();
            let expected = java.replace(&format!("\\Q{text}\\E"), &regex::escape(text));
            assert_eq!(p.as_str(), if case == "1" { expected } else { format!("(?i){expected}") }, "{line}");
        }
        count += 1;
    }
    assert!(count >= 50, "{count}");

    let events = Rc::new(RefCell::new(Vec::new()));
    let (m, e) = (PatternModel::new(), events.clone());
    m.add_listener(move |_, p| e.borrow_mut().push(p));
    m.set_raw_text("a");
    m.set_raw_text("ab");
    assert_eq!(events.take(), [PatternProperty::Pattern, PatternProperty::RawText, PatternProperty::Empty, PatternProperty::Pattern, PatternProperty::RawText]);
}

fn sequence(s: &dyn Searchable, backwards: bool) -> Vec<Option<usize>> {
    let mut r = vec![s.search(Some(&re("foo")), None, backwards)];
    while let Some(i) = r[r.len() - 1] {
        r.push(s.search(Some(&re("foo")), Some(i), backwards));
        assert!(r.len() < 10);
    }
    r
}

#[test]
fn search_cells() {
    setup();
    let words = ["Foo", "bar", "foobar", "Baz", "xfoo", "zzz"];
    let l = JXList::new(s(&words), true);
    let t = table(&["A"], &words.map(|w| vec![w]).iter().map(|v| &v[..]).collect::<Vec<_>>());
    let (foo, case) = (re("foo"), Regex::new("foo").unwrap());
    for c in [l.component(), t.component()] {
        let x = CellSearchable::new(c);
        assert_eq!(sequence(&x, false), [Some(0), Some(2), Some(4), None]);
        assert_eq!(sequence(&x, true), [Some(4), Some(2), Some(0), None]);
        assert_eq!(x.search(Some(&case), None, false), Some(2));
        assert_eq!(x.search(Some(&case), Some(0), false), Some(2));
        assert_eq!(x.search(Some(&case), Some(1), false), Some(2));
        assert_eq!(x.search(Some(&case), Some(99), false), None);
        assert_eq!(x.search(None, None, false), None);
        assert_eq!(x.search(Some(&re("nothing")), None, false), None);
        assert_eq!(x.search(Some(&foo), Some(0), true), Some(0));
        assert_eq!(x.search(Some(&foo), Some(3), false), Some(4));
        assert_eq!(x.search(Some(&foo), Some(3), true), Some(2));
    }
    assert_eq!(l.component().selected_index(), Some(2));

    // several matches in a row
    let t = table(&["A", "B", "C"], &[&["foo", "x", "foo2"], &["a", "foo", "b"], &["q", "r", "s"], &["1", "2", "foo"]]);
    let c = t.component();
    let x = CellSearchable::new(c);
    let mut cells = Vec::new();
    for backwards in [false, true] {
        let mut i = None;
        for _ in 0..4 {
            i = x.search(Some(&foo), i, backwards);
            cells.push((i.unwrap(), c.row_selection().lead().unwrap(), c.column_selection().lead().unwrap()));
        }
        assert_eq!(x.search(Some(&foo), i, backwards), None);
    }
    assert_eq!(cells, [(0, 0, 0), (0, 0, 2), (1, 1, 1), (3, 3, 2), (3, 3, 2), (1, 1, 1), (0, 0, 2), (0, 0, 0)]);

    // the match is highlighted instead of selected
    c.row_selection().clear();
    x.set_match_highlighter_enabled(true);
    x.search(Some(&foo), None, false);
    assert_eq!(c.row_selection().min(), None);
    let bg = |r, col| flatlaf::swing::table::prepare_renderer(c, r, col).background();
    assert_eq!(bg(0, 0), Some(Color::rgb(255, 255, 0)));
    assert_ne!(bg(0, 1), Some(Color::rgb(255, 255, 0)));
    x.search(Some(&re("nix")), None, false);
    assert_ne!(bg(0, 0), Some(Color::rgb(255, 255, 0)));
}

#[test]
fn search_text() {
    setup();
    let c = Component::text_area("äfoo bar Foo\nfoofoo", 3, 20);
    let x = TextSearchable::new(c);
    assert_eq!(sequence(&x, false), [Some(1), Some(9), Some(13), Some(16), None]);
    assert_eq!(sequence(&x, true), [Some(16), Some(13), Some(9), Some(1), None]);
    assert_eq!(x.search(Some(&re("bar")), None, false), Some(5));
    assert_eq!(c.selected_text().as_deref(), Some("bar"));
}

#[test]
fn find_bar() {
    setup();
    let l = JXList::new(s(&["foo", "bar", "Foo2", "x"]), false);
    let bar = JXFindPanel::new_bar(Some(Rc::new(CellSearchable::new(l.component()))));
    let f = bar.search_field();
    let red = Some(Color::rgb(255, 102, 102));
    let sel = || l.component().selected_index();
    for (text, selected, found) in [("f", 0, true), ("fo", 0, true), ("foo2", 2, true), ("foo2x", 2, false), ("", 2, true), ("b", 1, true), ("zz", 1, false)] {
        f.set_text(text);
        assert_eq!((sel(), f.background() != red), (Some(selected), found), "{text}");
    }
    f.set_text("foo");
    assert_eq!(sel(), Some(0));
    let mut r = Vec::new();
    for next in [true, true, true, false, false, true] {
        if next { bar.find_next() } else { bar.find_previous() }
        r.push(sel().unwrap());
    }
    assert_eq!(r, [2, 0, 2, 0, 2, 0]);

    let p = JXSearchPanel::new();
    let got = Rc::new(RefCell::new(Vec::new()));
    let g = got.clone();
    p.on_match(move |x| g.borrow_mut().push(x.map(|x| x.to_string())));
    p.pattern_model().set_raw_text("ab");
    p.pattern_model().set_match_rule(MatchRule::Equals);
    assert_eq!(got.take(), [Some("(?i)ab".to_string()), Some("(?i)^ab$".to_string())]);

    let r = RecentSearches::new(Vec::new());
    r.set_max(2);
    ["a", "b", " ", "a", "c"].iter().for_each(|s| r.put(s));
    assert_eq!(r.texts(), ["c", "a"]);
}

#[test]
fn list_sorting() {
    setup();
    let l = JXList::new(s(&["b", "a", "c"]), true);
    let texts = || (0..l.element_count()).map(|i| l.string_at(i)).collect::<String>();
    l.toggle_sort_order();
    assert_eq!((l.sort_order(), texts().as_str(), l.convert_index_to_model(0)), (Some(SortOrder::Ascending), "abc", 1));
    l.toggle_sort_order();
    assert_eq!((l.sort_order(), texts().as_str()), (Some(SortOrder::Descending), "cba"));
    l.component().set_selected_index(Some(0));
    l.reset_sort_order();
    assert_eq!((l.sort_order(), texts().as_str(), l.component().selected_index()), (None, "bac", Some(2)));
    l.set_filter(Some(|_: usize, v: &Value| v.as_str() != Some("a")));
    assert_eq!((texts().as_str(), l.convert_index_to_view(1), l.component().selected_index()), ("bc", None, Some(1)));
}

#[test]
fn table_sorting_and_columns() {
    setup();
    let t = table(&["A", "A very long title of a column"], &[&["bar", "1"], &["foo", "2"], &["xfoo", "3"]]);
    let c = t.component();
    t.set_sort_order_cycle(&[Some(SortOrder::Descending), None, Some(SortOrder::Ascending)]);
    let mut orders = Vec::new();
    for _ in 0..6 {
        t.toggle_sort_order(0);
        orders.push(t.sort_order(0));
    }
    let cycle = [Some(SortOrder::Ascending), Some(SortOrder::Descending), None];
    assert_eq!(orders, cycle.iter().chain(&cycle).copied().collect::<Vec<_>>());

    t.set_row_filter(Some(filters::regex(Regex::new("foo").unwrap(), &[0])));
    assert_eq!((c.row_count(), t.string_at(0, 0).as_str()), (2, "foo"));
    t.set_row_filter(Some(filters::not(filters::regex(Regex::new("foo").unwrap(), &[]))));
    assert_eq!((c.row_count(), t.string_at(0, 0).as_str()), (1, "bar"));
    t.set_row_filter(None);
    assert_eq!(c.row_count(), 3);

    let a = t.column_ext(0).unwrap();
    a.set_sortable(false);
    t.reset_sort_order();
    t.toggle_sort_order(0);
    assert_eq!(t.sort_order(0), None);

    // widths: 75 and 180 in Java
    let w = |i: usize| c.table_columns()[i].preferred_width.get();
    assert_eq!((w(0), w(1)), (75, 180));
    a.set_prototype_value(Some(Value::str("a long prototype value")));
    assert_eq!(w(0), 145);
    t.set_table_model(Rc::new(DefaultTableModel::new(&["A", "A very long title of a column"], vec![s(&["a", "b"])])));
    t.pack_all();
    assert_eq!((w(0), w(1)), (23, 188));

    let a = t.column_ext(0).unwrap();
    a.set_visible(false);
    assert_eq!((c.column_count(), t.columns_ext().len(), a.is_visible()), (1, 2, false));
    a.set_visible(true);
    assert_eq!((c.column_count(), t.columns_ext()[0].title()), (2, "A".to_string()));
    a.add_highlighter(Highlighter::color(predicate::always(), Some(Color::rgb(1, 2, 3)), None));
    let bg = |col| flatlaf::swing::table::prepare_renderer(c, 0, col).background();
    assert_eq!(bg(0), Some(Color::rgb(1, 2, 3)));
    assert_ne!(bg(1), Some(Color::rgb(1, 2, 3)));
    a.set_editable(false);
    assert!(!c.is_cell_editable(0, 0));
}

#[test]
fn providers() {
    setup();
    let t = table(&["A", "B"], &[&["x", "http://a.b/c"]]);
    t.set_default_provider(ColumnClass::Object, Rc::new(LabelProvider::new(Rc::new(|v| format!("<{}>", v.as_str().unwrap_or(""))))));
    assert_eq!(t.string_at(0, 0), "<x>");
    let r = flatlaf::swing::table::prepare_renderer(t.component(), 0, 0);
    assert_eq!(r.text(), "<x>");

    // links are clicked with the mouse
    let count = Rc::new(Cell::new(0));
    let c2 = count.clone();
    let a = HyperlinkAction::new(move |_| c2.set(c2.get() + 1));
    t.column_ext(1).unwrap().set_provider(Some(Rc::new(HyperlinkProvider::new(a.clone()))));
    let c = t.component();
    c.set_size(300, 100);
    c.do_layout();
    let b = flatlaf::swing::table::cell_rect(c, 0, 1, false);
    use flatlaf::ui::event::{Event, MouseButton, MouseEvent, MouseEventKind};
    for kind in [MouseEventKind::Moved, MouseEventKind::Pressed, MouseEventKind::Released] {
        flatlaf::ui::dispatch_event(c, &Event::Mouse(MouseEvent { kind, x: b.x + 5, y: b.y + 5, window_x: b.x + 5, window_y: b.y + 5, button: MouseButton::Left, modifiers: 0, click_count: 1, popup_trigger: false }));
    }
    assert_eq!((count.get(), c.cursor()), (1, flatlaf::ui::component::Cursor::Hand));
    assert!(a.is_visited(&Value::str("http://a.b/c")));

    let m = LinkModel::new("t", None, "http://x.y/z");
    assert_eq!((m.text().as_str(), m.target().as_str(), m.url().as_deref(), m.is_visited()), ("t", "_blank", Some("http://x.y/z"), false));
    m.set_url("bad");
    assert_eq!(m.url(), None);

    let m = DefaultTreeModel::new("root");
    let child = m.add(0, "child");
    let m: Rc<dyn TreeModel> = Rc::new(m);
    assert!(m.is_leaf(child));
    let t = JXTree::new(m);
    t.set_provider(Some(Rc::new(LabelProvider::with(MappedValue { string: Some(Rc::new(|v| v.as_str().unwrap_or("").to_uppercase())), ..MappedValue::default() }, 10))));
    t.expand_all();
    assert_eq!((t.string_at(0), t.string_at(1)), ("ROOT".into(), "CHILD".into()));

    let n = string_values::number_to_string();
    assert_eq!((n(&Value::Int(-1234567)), n(&Value::Float(1234.5678)), n(&Value::Null)), ("-1,234,567".into(), "1,234.568".into(), "".into()));
}

#[test]
fn row_heights_and_number_editor() {
    use flatlaf::swing::table::TableCellEditor;
    use flatlaf_swingx::table_utilities::*;
    use flatlaf_swingx::StrictNumberFormatter;
    setup();
    let t = Component::table(Rc::new(DefaultTableModel::new(&["x", "y"], vec![s(&["a", "b"]), s(&["c", "d"])])));
    t.set_prop("rowHeight", 5);
    let h = preferred_row_height(t, 0);
    assert!(h > 10, "{h}");
    let c = RowHeightController::install(t);
    assert_eq!((t.row_height(0), t.row_height(1)), (h, h));
    t.set_cell_value(Value::str("<html>a<br>b</html>"), 1, 0);
    assert_eq!(t.row_height(0), h);
    assert!(t.row_height(1) > h + 10);
    t.table_data_changed();
    assert!(t.row_height(1) > h + 10);
    c.release();
    t.set_cell_value(Value::str("a"), 1, 0);
    assert!(t.row_height(1) > h + 10);

    // same as in Java
    let e = NumberCellEditor::new(StrictNumberFormatter { complete: true, ..StrictNumberFormatter::int(None, None) });
    let f = e.component(t, &Value::Int(1234567), 0, 0);
    assert_eq!((f.text().as_str(), e.value()), ("1,234,567", Some(Value::Int(1234567))));
    for (text, value) in [("12", Some(Value::Int(12))), ("", Some(Value::Null)), ("x", None), ("99999999999", None), ("1,234", Some(Value::Int(1234))), ("1.5", Some(Value::Int(1)))] {
        f.set_text(text);
        assert_eq!(e.value(), value, "{text}");
    }
    assert_eq!(e.component(t, &Value::Null, 0, 0).text(), "");
}

#[test]
fn links_to_files() {
    setup();
    let dir = std::env::temp_dir().join(format!("flatlaf-links-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.html"), "<html><body><h1>Title</h1></body></html>").unwrap();
    std::fs::write(dir.join("b.txt"), "plain").unwrap();
    let p = flatlaf_swingx::JXEditorPane::new("text/plain", "");
    let a = HyperlinkAction::show_in(p.clone());
    let b = Value::str(dir.join("b.txt").to_str().unwrap());
    assert!(a.perform(&b) && a.is_visited(&b));
    assert_eq!(p.component().text(), "plain");
    assert!(a.perform(&Value::str(&format!("file:{}", dir.join("a.html").display()))));
    assert_eq!((p.content_type(), p.component().text().trim()), ("text/html", "Title"));
    std::fs::remove_dir_all(dir).unwrap();
}
