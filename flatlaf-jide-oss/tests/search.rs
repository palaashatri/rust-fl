//! Searching, completion and hints. The expected results are from JIDE Common Layer 3.7.15.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::*;
use flatlaf::swing::constants::BOTTOM;
use flatlaf::swing::selection::SelectionMode;
use flatlaf::swing::table::DefaultTableModel;
use flatlaf::swing::tree::DefaultTreeModel;
use flatlaf::{Component, Point, Value};
use flatlaf_jide_oss::hints::*;
use flatlaf_jide_oss::*;

fn list() -> Component {
    Component::list(["apple", "Banana", "apricot", "cherry", "grape", "apple pie", "date"])
}
fn index(m: Option<Match>) -> i32 {
    m.map_or(-1, |m| m.index as i32)
}
fn indices(m: Vec<Match>) -> Vec<usize> {
    m.into_iter().map(|m| m.index).collect()
}

#[test]
fn find_in_list() {
    setup();
    let l = list();
    let s = install_searchable(l).unwrap();
    // text, first, last, next, previous, from cursor, all
    for (t, first, last, next, prev, cur, all) in [
        ("ap", 0, 5, 0, -1, 0, vec![0, 2, 5]),
        ("AP", 0, 5, 0, -1, 0, vec![0, 2, 5]),
        ("x", -1, -1, -1, -1, -1, vec![]),
        ("p*e", -1, -1, -1, -1, -1, vec![]),
        ("a?p", 0, 5, 0, -1, 0, vec![0, 5]),
        ("ch+y", 3, 3, 3, -1, 3, vec![3]),
        ("le", -1, -1, -1, -1, -1, vec![]),
    ] {
        let r = (index(s.find_first(t)), index(s.find_last(t)), index(s.find_next(t)), index(s.find_previous(t)), index(s.find_from_cursor(t)), indices(s.find_all(t)));
        assert_eq!(r, (first, last, next, prev, cur, all), "{t}");
    }
    l.set_selected_index(Some(2));
    assert_eq!((index(s.find_next("ap")), index(s.find_previous("ap")), index(s.find_from_cursor("ap")), index(s.find_next("banana"))), (5, 0, 2, -1));
    s.set_options(|o| o.repeats = true);
    assert_eq!((index(s.find_next("banana")), index(s.find_previous("banana"))), (1, 1));
    s.set_options(|o| {
        o.from_start = false;
        o.case_sensitive = true;
    });
    assert_eq!((indices(s.find_all("ap")), index(s.find_first("b")), index(s.find_first("B")), s.find_first_exactly("ap"), s.find_first_exactly("apple")), (vec![0, 2, 4, 5], -1, 1, None, Some(0)));
    s.set_options(|o| o.reverse_order = true);
    assert_eq!((index(s.find_first("app")), index(s.find_from_cursor("app"))), (5, 0));
}

#[test]
fn type_in_list() {
    setup();
    let l = list();
    l.set_selection_mode(SelectionMode::MultipleInterval);
    let w = show(Component::scroll_pane(l), 300, 300);
    l.request_focus();
    let s = install_searchable(l).unwrap();
    l.set_selected_index(Some(3));
    let log = Rc::new(RefCell::new(Vec::new()));
    let log2 = log.clone();
    s.add_listener(move |_, e| {
        log2.borrow_mut().push(match e {
            SearchableEvent::Change { text, old_text } => format!("{old_text}>{text}"),
            SearchableEvent::Match { value, .. } => format!("={}", value.as_str().unwrap()),
            e => format!("{e:?}"),
        })
    });
    let state = || (s.searching_text(), s.is_popup_visible(), l.list_selection().indices().last().copied().unwrap());
    let is = |t: &str, v, i| assert_eq!(state(), (t.to_string(), v, i));
    type_text(w, "a");
    is("a", true, 5);
    type_text(w, "p");
    is("ap", true, 5);
    key(w, "DOWN");
    is("ap", true, 5);
    key(w, "UP");
    is("ap", true, 2);
    key(w, "HOME");
    is("ap", true, 0);
    key(w, "END");
    is("ap", true, 5);
    type_text(w, "z");
    is("apz", true, 5);
    shot(w, "searchable_no_match");
    key(w, "BACK_SPACE");
    is("ap", true, 5);
    key(w, "LEFT");
    is("", false, 5);
    type_text(w, " ");
    is("", false, 5);
    type_text(w, "d");
    is("d", true, 6);
    key(w, "ESCAPE");
    is("", false, 6);
    let e = log.borrow().join(" ");
    assert!(e.starts_with("Start >a =apple pie a>ap =apple pie =apple pie =apricot =apple =apple pie ap>apz NoMatch"), "{e}");
    assert!(e.ends_with("End Start >d =date End"), "{e}");

    // add matches to the selection
    l.set_selected_index(Some(0));
    type_text(w, "ap");
    key(w, "ctrl DOWN");
    assert_eq!(l.list_selection().indices(), [0, 2]);
    key(w, "ctrl DOWN");
    assert_eq!(l.list_selection().indices(), [0, 2, 5]);
    key(w, "DOWN");
    assert_eq!(l.list_selection().indices(), [5]);
    key(w, "ctrl A");
    assert_eq!(l.list_selection().indices(), [0, 2, 5]);
    // changing the items hides the popup
    l.set_list_items(vec!["a".into(), "b".into()]);
    assert!(!s.is_popup_visible());
    s.set_options(|o| {
        o.count_match = true;
        o.popup_location = BOTTOM;
        o.popup_timeout = 20;
    });
    type_text(w, "b");
    shot(w, "searchable_count");
    wait(40);
    assert!(!s.is_popup_visible());
    uninstall_searchable(l);
    type_text(w, "a");
    assert!(!s.is_popup_visible() && Searchable::of(l).is_none());
}

#[test]
fn find_in_other_components() {
    setup();
    let t = Component::text_area("The cat sat on the mat.\nThe category cat", 3, 20);
    let s = install_searchable(t).unwrap();
    t.set_caret_position(5);
    assert_eq!((index(s.find_next("cat")), index(s.find_previous("cat")), index(s.find_from_cursor("cat")), indices(s.find_all("CAT"))), (28, 4, 28, vec![4, 28, 37]));
    s.set_options(|o| o.whole_words = true);
    assert_eq!(indices(s.find_all("cat")), [4, 37]);

    let t = Component::table(Rc::new(DefaultTableModel::new(&["A", "B"], vec![vec!["a1".into(), "b1".into()], vec!["a2".into(), "b2".into()], vec!["x".into(), "a3".into()]])));
    let s = TableSearchable::new(t);
    assert_eq!(indices(s.find_all("a")), [0, 1]);
    s.set_search_columns(&[]);
    assert_eq!((indices(s.find_all("a")), indices(s.find_all("b")), s.element_text(3)), (vec![0, 2, 5], vec![1, 3], "b2".into()));
    s.select(s.find_last("a").unwrap(), false);
    assert_eq!((t.row_selection().indices(), s.current_index()), (vec![2], Some(5)));

    let t = Component::tree(Rc::new(DefaultTreeModel::sample()));
    let s = TreeSearchable::new(t);
    assert_eq!((indices(s.find_all("foot")), s.element_text(1)), (vec![], "colors".into()));
    s.set_recursive(true);
    assert_eq!((indices(s.find_all("foot")), indices(s.find_all("b")), s.element_text(2)), (vec![9], vec![2, 7, 15], "blue".into()));
    s.select(s.find_first("foot").unwrap(), false);
    assert_eq!(t.selected_node().map(|n| t.tree_model().value(n)), Some(Value::str("football")));

    let c = Component::combo_box(["a", "b", "ba"]);
    assert_eq!(indices(install_searchable(c).unwrap().find_all("b")), [1, 2]);
    assert!(install_searchable(Component::label("")).is_none());
}

#[test]
fn searchable_bar() {
    setup();
    let t = Component::text_area("The cat sat on the mat.\nThe category cat", 3, 20);
    let w = show(Component::scroll_pane(t), 800, 200);
    let s = install_searchable(t).unwrap();
    let bar = SearchableBar::install(&s, "ctrl F", move |b, v| {
        let p = flatlaf::swing::window::content_pane(w);
        if v { p.add_to(b.component(), "South") } else { p.remove(b.component()) }
        w.validate();
    });
    t.request_focus();
    key(w, "ctrl F");
    let field = bar.search_field();
    assert!(field.has_focus() && !s.is_popup_visible());
    type_text(w, "cat");
    let state = || (t.selection_start(), t.selection_end(), bar.status_text());
    assert_eq!(state(), (4, 7, "".into()));
    key(w, "ENTER");
    assert_eq!(state(), (28, 31, "".into()));
    key(w, "DOWN");
    key(w, "DOWN");
    assert_eq!(state(), (37, 40, "Reached bottom of the page".into()));
    s.set_options(|o| o.repeats = true);
    key(w, "DOWN");
    assert_eq!(state(), (4, 7, "Reached bottom of the page, continued from top".into()));
    key(w, "UP");
    assert_eq!(state(), (37, 40, "Reached top of the page, continued from bottom".into()));
    assert_eq!(t.text_highlights("Searchable").len(), 1);
    bar.set_highlight_all(true);
    bar.set_show_match_count(true);
    assert_eq!((t.text_highlights("Searchable").len(), bar.status_text()), (3, "3 Match(es)".into()));
    shot(w, "searchable_bar");
    type_text(w, "x");
    assert_eq!((bar.status_text().as_str(), field.background(), t.text_highlights("Searchable").len()), ("Phrase not found", Some(bar.mismatch_background()), 0));
    shot(w, "searchable_bar_no_match");
    bar.set_searching_text("the");
    bar.set_max_history_length(2);
    for x in ["cat", "mat", "sat", "mat"] {
        bar.set_searching_text(x);
        bar.find_next();
    }
    assert_eq!((bar.search_history(), bar.searching_text()), (vec!["mat".to_string(), "sat".into()], "mat".into()));
    bar.set_compact(true);
    shot(w, "searchable_bar_compact");
    bar.search_field().combo_editor().unwrap().request_focus();
    key(w, "ESCAPE");
    assert!(bar.parent().is_none() && t.has_focus() && t.text_highlights("Searchable").is_empty());
}

#[test]
fn auto_completion() {
    setup();
    let state = |t: Component| format!("{} {}-{}", t.text(), t.selection_start(), t.selection_end());
    for (strict, completion, expected) in [
        (true, true, "apple 1-5,apple 2-5,apricot 3-7,apr 3-3,ap 2-2,apricot 2-7,blue 1-4,blue 2-4,blue 2-4"),
        (true, false, "apple 1-5,apple 2-5,apricot 3-7,apr 3-3,ap 2-2,apricot 2-7,Blue 1-4,BLue 2-4,blue 2-4"),
        // measured in Java without real key events, there nothing is completed
        (false, true, "apple 1-5,apple 2-5,apricot 3-7,apr 3-3,ap 2-2,apx 3-3,blue 1-4,blue 2-4,blq 3-3"),
    ] {
        let t = Component::text_field("", 10);
        let a = AutoCompletion::for_items(t, ["apple", "Banana", "apricot", "blue"]);
        a.set_strict(strict);
        a.set_strict_completion(completion);
        let mut log = Vec::new();
        for k in ["a", "p", "r", "<", "<", "x", "", "B", "L", "q"] {
            match k {
                "<" => _ = t.perform_action("delete-previous"),
                "" => {
                    t.set_text("");
                    continue;
                }
                k => t.replace_selection(k),
            }
            log.push(state(t));
        }
        assert_eq!(log.join(","), expected);
        assert!(AutoCompletion::of(t).is_some());
        a.uninstall();
        t.set_text("zz");
        assert_eq!(t.text(), "zz");
    }
    let c = AutoCompletionComboBox::new(["apple", "Banana", "apricot", "blue"]);
    let t = c.auto_completion().editor();
    assert_eq!(t.text(), "apple");
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    c.on_action(move |c| l.borrow_mut().push(c.selected_index()));
    t.select_all();
    t.replace_selection("b");
    assert_eq!((state(t), c.selected_item()), ("Banana 1-6".into(), "Banana".into()));
    t.replace_selection("l");
    assert_eq!((state(t), c.selected_item(), log.borrow().clone()), ("blue 2-4".into(), "blue".into(), vec![Some(1), Some(3)]));

    let l = list();
    let t = Component::text_field("", 10);
    AutoCompletion::for_searchable(t, &install_searchable(l).unwrap());
    t.replace_selection("g");
    assert_eq!((state(t), l.selected_index()), ("grape 1-5".into(), Some(4)));
}

#[test]
fn hints() {
    setup();
    let t = Component::text_field("", 10);
    let w = show(t, 300, 300);
    let h = IntelliHints::new(t, ListDataHints::new(["apple", "apricot", "Banana"]));
    h.set_show_hints_delay(5);
    type_text(w, "a");
    assert!(!h.is_hints_popup_visible());
    wait(20);
    assert!(h.is_hints_popup_visible());
    assert_eq!((h.list().list_items().len(), h.selected_hint()), (2, None));
    key(w, "DOWN");
    key(w, "DOWN");
    assert_eq!(h.selected_hint(), Some("apricot".into()));
    key(w, "ENTER");
    assert_eq!((t.text(), t.caret_position(), h.is_hints_popup_visible()), ("apricot".into(), 7, false));
    // the only hint is already entered
    key(w, "DOWN");
    assert!(!h.is_hints_popup_visible());
    t.set_text("");
    key(w, "DOWN");
    assert_eq!((h.is_hints_popup_visible(), h.list().list_len()), (true, 3));
    // click on a hint, and outside of the popup
    let l = h.list();
    let p = |y| flatlaf::ui::popup::to_window(l, Point::new(5, y));
    click_at(w, p(l.height() - 5));
    assert_eq!((t.text().as_str(), h.is_hints_popup_visible()), ("Banana", false));
    t.set_text("");
    key(w, "DOWN");
    click_at(w, p(l.height() + 40));
    assert_eq!((t.text().as_str(), h.is_hints_popup_visible()), ("", false));
    key(w, "DOWN");
    assert!(h.is_hints_popup_visible());
    key(w, "ESCAPE");
    assert!(!h.is_hints_popup_visible() && h.show_hints_keys().len() == 1);
    h.set_auto_popup(false);
    type_text(w, "b");
    wait(20);
    assert!(!h.is_hints_popup_visible() && IntelliHints::of(t).is_some());

    let a = Component::text_area("first\nab cd", 5, 20);
    let w = show(a, 300, 200);
    a.set_caret_position(8);
    let h = IntelliHints::new(a, ListDataHints::new(["abc", "abd"]));
    assert_eq!(h.context(), "ab");
    key(w, "ctrl SPACE");
    assert_eq!(h.selected_hint(), Some("abc".into()));
    shot(w, "hints");
    key(w, "DOWN");
    key(w, "ENTER");
    assert_eq!(a.text(), "first\nabd cd");
}

#[test]
fn file_hints() {
    let dir = std::env::temp_dir().join(format!("flatlaf-hints-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("Sub")).unwrap();
    std::fs::write(dir.join("some.txt"), "").unwrap();
    let f = FileHints::default();
    let prefix = format!("{}{}", dir.display(), std::path::MAIN_SEPARATOR);
    let context = format!("{prefix}s");
    let hints = |f: &FileHints| f.hints(&context).iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let mut found = hints(&f);
    found.sort();
    assert_eq!(found, ["Sub", "some.txt"]);
    assert_eq!(f.accept(&context, &"Sub".into()), format!("{prefix}Sub"));
    f.folder_only.set(true);
    f.show_full_path.set(true);
    assert_eq!((hints(&f), f.accept(&context, &"/x".into()), f.hints("s").len()), (vec![format!("{prefix}Sub")], "/x".into(), 0));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn searchable_options() {
    setup();
    let rows = [["one", "apple"], ["two", "banana"], ["apple", "three"]].iter().map(|r| r.map(Value::str).to_vec()).collect();
    let t = Component::table(Rc::new(DefaultTableModel::new(&["A", "B"], rows)));
    // same as in Java
    let s = TableSearchable::new(t);
    assert_eq!(s.main_column(), Some(0));
    s.set_main_column(Some(1));
    assert_eq!((s.search_columns(), index(s.find_first("ap"))), (vec![1], 0));
    s.set_main_column(None);
    assert_eq!((s.main_column(), index(s.find_first("ap"))), (None, 1));

    let c = Component::combo_box(["aa", "bb", "cc"]);
    show(c, 200, 60);
    let s = install_searchable(c).unwrap();
    for show in [true, false] {
        s.set_options(|o| o.show_combo_box_popup = show);
        s.show_popup("b");
        assert_eq!((c.is_combo_popup_visible(), c.selected_index()), (show, Some(1)));
        s.hide_popup();
        c.set_combo_popup_visible(false);
    }

    let l = list();
    let s = install_searchable(l).unwrap();
    for process in [true, false] {
        s.set_options(|o| o.process_model_changes = process);
        s.show_popup("a");
        l.set_list_items(vec![Value::str("a")]);
        assert_eq!(s.is_popup_visible(), !process);
    }
}
