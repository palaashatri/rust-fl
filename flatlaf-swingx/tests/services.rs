//! Tests of models and services. The expected values come from SwingX 1.6.5.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind};
use flatlaf::{Component, Value};
use flatlaf_swingx::action::{Action, ActionContainerFactory, ActionManager, Item, TargetManager, Targetable};
use flatlaf_swingx::auth::{Credentials, KeyChain, LoginEvent, LoginService, PasswordStore, UserNameStore};
use flatlaf_swingx::autocomplete::{decorate_combo_box, decorate_list, decorate_text};
use flatlaf_swingx::combobox::{ListComboBoxModel, MapComboBoxModel};
use flatlaf_swingx::error::{ErrorInfo, ErrorLevel};
use flatlaf_swingx::{load_tips, utilities};

fn setup() {
    flatlaf_swingx::install();
    FlatLightLaf::setup();
    // same sizes on all platforms
    flatlaf_fonts_inter::install_lazy();
    flatlaf::ui_manager::put("defaultFont", flatlaf::Font::new(flatlaf_fonts_inter::FAMILY, 0, 13.0));
}

fn items() -> Vec<Value> {
    ["apple", "Apricot", "banana", "app", "Ärger"].map(Value::str).to_vec()
}
fn key(f: Component, k: &str) {
    match k {
        "BS" | "DEL" => {
            let k = if k == "BS" { "BACK_SPACE" } else { "DELETE" };
            flatlaf::ui::dispatch_event(f, &Event::Key(KeyEvent { kind: KeyEventKind::Pressed, key: k.into(), ch: None, modifiers: 0, consumed: false }));
        }
        _ => f.replace_selection(k),
    }
}
fn state(f: Component) -> String {
    format!("{} {}-{}", f.text(), f.caret_mark(), f.caret_position())
}
fn type_keys(f: Component, keys: &str) -> String {
    keys.split(',')
        .map(|k| {
            key(f, k);
            state(f)
        })
        .collect::<Vec<_>>()
        .join("|")
}

#[test]
fn complete_text() {
    setup();
    for (strict, keys, expected) in [
        (true, "a,p,r,x", "apple 5-1|apple 5-2|Apricot 7-3|Apricot 7-3"),
        (true, "A,P,P,L,z", "Apricot 7-1|Apricot 7-2|app 3-3|apple 5-4|apple 5-4"),
        (true, "x,b,a,DEL", " 0-0|banana 6-1|banana 6-2|banana 6-2"),
        (true, "b,a,n,BS,BS", "banana 6-1|banana 6-2|banana 6-3|banana 6-2|banana 6-1"),
        (true, "APP", "app 3-3"),
        (true, "ä", "Ärger 5-1"),
        (false, "a,p,r,x,b", "apple 5-1|apple 5-2|Apricot 7-3|Aprx 4-4|Aprxb 5-5"),
        (false, "A,P,P,L,z", "Apricot 7-1|apple 5-2|app 3-3|apple 5-4|applz 5-5"),
        (false, "x,b,a", "x 1-1|xb 2-2|xba 3-3"),
        (false, "b,a,n,a,n,a,s", "banana 6-1|banana 6-2|banana 6-3|banana 6-4|banana 6-5|banana 6-6|bananas 7-7"),
    ] {
        let f = Component::text_field("", 20);
        decorate_text(f, items(), strict, None);
        assert_eq!(type_keys(f, keys), expected, "{strict} {keys}");
    }
}

#[test]
fn complete_list_and_combo_box() {
    setup();
    let (l, f) = (Component::list(items()), Component::text_field("", 20));
    decorate_list(l, f, None);
    assert_eq!(type_keys(f, "b,a,x"), "banana 6-1|banana 6-2|banana 6-2");
    assert_eq!(l.selected_index(), Some(2));
    l.set_selected_index(Some(1));
    assert_eq!(state(f), "Apricot 7-0");

    // only items can be entered if the combo box was not editable
    let c = Component::combo_box(items());
    decorate_combo_box(c, None);
    let e = c.combo_editor().unwrap();
    e.select_all();
    assert_eq!(type_keys(e, "b,a,x"), "banana 6-1|banana 6-2|banana 6-2");
    assert_eq!(c.selected_index(), Some(2));

    let c = Component::combo_box(items());
    c.set_prop("editable", true);
    decorate_combo_box(c, None);
    let e = c.combo_editor().unwrap();
    e.select_all();
    assert_eq!(type_keys(e, "b,a"), "banana 6-1|banana 6-2");
    assert_eq!(c.selected_index(), Some(2));
    assert_eq!(type_keys(e, "x"), "bax 3-3");
}

#[test]
fn combo_box_models() {
    setup();
    let m = ListComboBoxModel::new(vec!["a", "b", "c"]);
    assert_eq!(m.selected_item(), Some("a"));
    let c = m.combo_box();
    assert_eq!((c.combo_len(), c.selected_index()), (3, Some(0)));
    assert!(m.set_selected_name("c") && !m.set_selected_name("d"));
    assert_eq!(c.selected_index(), Some(2));
    c.set_selected_index(Some(1));
    assert_eq!(m.selected_item(), Some("b"));
    m.set_items(vec!["x", "b"]);
    assert_eq!((c.combo_len(), c.selected_index()), (2, Some(1)));

    let m = MapComboBoxModel::new([("one", 1), ("two", 2)]);
    assert_eq!((m.value(&"two"), m.value_at(0), m.value_at(5), m.selected_value()), (Some(2), Some(1), None, Some(1)));
}

#[test]
fn errors_and_tips() {
    let e = ErrorInfo::new("T", "basic");
    assert_eq!((e.level, e.level.value(), ErrorLevel::Fatal.value()), (ErrorLevel::Severe, 1000, 1100));
    assert!(ErrorLevel::Fatal > ErrorLevel::Severe && !e.state.is_empty());
    let e = e.with_error(Rc::new(std::io::Error::other("disk full")));
    assert_eq!(e.error_text(), "disk full");

    let t = load_tips("tip.1.description=D1\ntip.1.name=N1\ntip.2.description=D2\ntip.4.description=D4").unwrap();
    assert_eq!(t.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["N1", ""]);
    assert_eq!(load_tips("tip.1.name=N1").err().unwrap(), "No description for name N1");
}

fn wait(f: impl Fn() -> bool) {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !f() {
        assert!(std::time::Instant::now() < end, "timeout");
        std::thread::sleep(std::time::Duration::from_millis(5));
        flatlaf::ui::timer::run_due(std::time::Instant::now());
    }
}

#[test]
fn login() {
    let s = LoginService::simple(HashMap::from([("u".to_string(), "p".to_string())]));
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    s.add_listener(move |e| l.borrow_mut().push(e.clone()));
    let c = |u: &str, p: &str| Credentials { user_name: u.into(), password: p.into(), server: None };
    s.set_synchronous(true);
    s.start_authentication(c("u", "p"));
    s.start_authentication(c("u", "x"));
    s.start_authentication(c("v", "x"));
    assert_eq!(log.take(), [LoginEvent::Succeeded, LoginEvent::Failed(None), LoginEvent::Failed(None)]);
    s.set_synchronous(false);
    s.start_authentication(c("u", "p"));
    assert_eq!(log.take(), [LoginEvent::Started]);
    wait(|| !s.is_authenticating());
    assert_eq!(log.take(), [LoginEvent::Succeeded]);
    s.start_authentication(c("u", "p"));
    s.cancel_authentication();
    assert_eq!(log.take(), [LoginEvent::Started, LoginEvent::Canceled]);
    assert!(!format!("{:?}", c("u", "secret")).contains("secret"));

    let bad = LoginService::new(|c| Err(format!("no server {:?}", c.server)));
    bad.set_synchronous(true);
    bad.set_server(Some("s"));
    let l = log.clone();
    bad.add_listener(move |e| l.borrow_mut().push(e.clone()));
    bad.start_authentication(c("u", "p"));
    assert_eq!(log.take(), [LoginEvent::Failed(Some("no server Some(\"s\")".into()))]);
}

#[test]
fn stores() {
    let dir = std::env::temp_dir().join(format!("flatlaf-swingx-stores-{}", std::process::id()));
    let names = UserNameStore::with_file(&dir.join("names"));
    names.add("b");
    names.add("a");
    names.add("b");
    names.save().unwrap();
    assert_eq!(UserNameStore::with_file(&dir.join("names")).user_names(), ["b", "a"]);

    let f = dir.join("chain");
    let k = KeyChain::open(&f, "master").unwrap();
    assert!(k.set("u", Some("s"), "geheim") && k.set("u", None, "ä€") && k.set("v", None, ""));
    let k = KeyChain::open(&f, "master").unwrap();
    assert_eq!((k.get("u", Some("s")).as_deref(), k.get("u", None).as_deref(), k.get("v", None).as_deref(), k.get("x", None)), (Some("geheim"), Some("ä€"), Some(""), None));
    assert!(!std::fs::read(&f).unwrap().windows(6).any(|w| w == b"geheim"));
    assert!(KeyChain::open(&f, "wrong").is_err());
    k.remove("u");
    assert_eq!(KeyChain::open(&f, "master").unwrap().get("u", None), None);
    let mut d = std::fs::read(&f).unwrap();
    *d.last_mut().unwrap() ^= 1;
    std::fs::write(&f, d).unwrap();
    assert!(KeyChain::open(&f, "master").is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

struct Target(Rc<RefCell<Vec<String>>>);
impl Targetable for Target {
    fn do_command(&self, command: &str, value: &Value) -> bool {
        self.0.borrow_mut().push(format!("{command} {value:?}"));
        command == "copy"
    }
    fn has_command(&self, _: &str) -> bool {
        true
    }
}

#[test]
fn actions() {
    setup();
    let log = Rc::new(RefCell::new(Vec::new()));
    let m = ActionManager::new();
    let state_action = |id: &str, name: &str| {
        let a = Action::new(id, name);
        a.set_state_action(true);
        a.set_group(Some("grp"));
        a
    };
    let (a, t1, t2) = (Action::new("id1", "Name"), state_action("t1", "Toggle"), state_action("t2", "Toggle2"));
    a.set_mnemonic(Some('n'));
    for x in [&a, &t1, &t2] {
        let l = log.clone();
        x.on_action(move |a| l.borrow_mut().push(a.id().to_string()));
        m.add(x.clone());
    }
    assert_eq!((m.ids(), m.is_enabled("id1"), m.is_enabled("none")), (vec!["id1".to_string(), "t1".into(), "t2".into()], true, false));

    let f = ActionContainerFactory::new(m.clone());
    let bar = f.create_tool_bar(&[Item::Action("id1"), Item::Separator, Item::Action("t1"), Item::Action("t2"), Item::Action("none")]);
    let kinds: Vec<_> = bar.children().iter().map(|c| format!("{:?} {}", c.kind(), c.text())).collect();
    assert_eq!(kinds, ["Button Name", "ToolBarSeparator ", "ToggleButton Toggle", "ToggleButton Toggle2"]);
    let b = bar.children();
    assert!(!b[0].is_focusable() && b[0].tooltip_text().is_some());
    let sel = || [b[2].is_selected(), b[3].is_selected(), t1.is_selected(), t2.is_selected()];
    b[2].do_click();
    assert_eq!(sel(), [true, false, true, false]);
    b[3].do_click();
    assert_eq!(sel(), [false, true, false, true]);
    t1.set_selected(true);
    assert_eq!(sel(), [true, false, true, false]);
    assert_eq!(log.take(), ["t1", "t2"]);
    a.set_enabled(false);
    a.set_name("New");
    assert_eq!((b[0].is_enabled(), b[0].text()), (false, "New".to_string()));
    a.perform();
    assert!(log.borrow().is_empty());
    a.set_enabled(true);

    let sub = Item::Menu(vec![Item::Action("id1"), Item::Action("t2")]);
    let menu = f.create_menu(&[Item::Action("id1"), Item::Action("id1"), Item::Separator, Item::Action("t1"), sub.clone()]).unwrap();
    let kinds: Vec<_> = menu.popup_menu().children().iter().map(|c| format!("{:?} {}", c.kind(), c.text())).collect();
    assert_eq!(kinds, ["MenuItem New", "PopupMenuSeparator ", "RadioButtonMenuItem Toggle", "Menu New"]);
    assert_eq!(f.create_popup(&[Item::Action("id1"), Item::Separator, Item::Action("t1")]).children().len(), 3);
    assert_eq!(f.create_menu_bar(&[vec![Item::Action("id1"), Item::Action("t1")]]).children().len(), 1);

    Action::composite("c1", "Comp", &m, &["id1", "t1"]).perform();
    assert_eq!(log.take(), ["id1", "t1"]);

    let tm = TargetManager::new();
    let t: Rc<dyn Targetable> = Rc::new(Target(log.clone()));
    tm.add_target(t.clone());
    assert!(tm.do_command("copy", &Value::Null) && !tm.do_command("foo", &Value::Null));
    Action::targetable("copy", "Copy", tm.clone()).perform();
    assert_eq!(log.take(), ["copy null", "foo null", "copy null"]);
    tm.remove_target(&t);
    assert!(!tm.do_command("copy", &Value::Null));
}

#[test]
fn small_helpers() {
    setup();
    let s = utilities::Separator::new("", ",");
    assert_eq!([s.next_value(), s.next_value(), s.next_value()], ["", ",", ","]);
    assert_eq!(utilities::wrap_text("one two three\nfour verylongword x", 8, false), ["one two", "three", "four", "verylongword", "x"]);
    assert_eq!(utilities::wrap_text("a\nb", 8, true), ["a b"]);
    let p = Component::panel(flatlaf::swing::layout::FlowLayout::new(flatlaf::swing::layout::FlowAlign::Leading, 5, 5));
    let q = Component::panel(flatlaf::swing::layout::FlowLayout::new(flatlaf::swing::layout::FlowAlign::Leading, 5, 5));
    let l = Component::label("x");
    q.add(l);
    p.add(q);
    assert_eq!(utilities::all_components(p), [q, l]);
}

#[test]
fn user_permissions() {
    use flatlaf_swingx::auth::user_permissions as p;
    let changes = Rc::new(RefCell::new(Vec::new()));
    let c = changes.clone();
    let id = p::add_listener(move |r| c.borrow_mut().push(r.join(",")));
    assert!(p::roles().is_empty() && !p::is_user_in_role("a") && p::is_user_in_all_roles(&[]));
    let s = LoginService::new(|c| Ok(c.password == "p"));
    s.set_synchronous(true);
    s.set_user_roles(vec!["a".into(), "b".into()]);
    let login = |password: &str| s.start_authentication(Credentials { user_name: "u".into(), password: password.into(), server: None });
    login("wrong");
    assert!(p::roles().is_empty());
    login("p");
    login("p");
    assert!(p::is_user_in_role("a") && !p::is_user_in_role("A"));
    assert!(p::is_user_in_any_role(&["x", "a"]) && !p::is_user_in_any_role(&[]));
    assert!(p::is_user_in_all_roles(&["a", "b"]) && !p::is_user_in_all_roles(&["a", "c"]));
    p::set_roles(Vec::new());
    p::remove_listener(id);
    login("p");
    assert_eq!(*changes.borrow(), ["a,b", ""]);
}

#[test]
fn weak_listeners() {
    let l = utilities::WeakListeners::<dyn Fn() -> i32>::default();
    let (a, b): (Rc<dyn Fn() -> i32>, Rc<dyn Fn() -> i32>) = (Rc::new(|| 1), Rc::new(|| 2));
    l.add(&a);
    l.add(&b);
    l.add(&a);
    let values = || l.listeners().iter().map(|f| f()).collect::<Vec<_>>();
    assert_eq!(values(), [1, 2, 1]);
    l.remove(&a);
    assert_eq!(values(), [1, 2]);
    drop(a);
    assert_eq!(values(), [2]);
}

/// The expected pixels are those of `FilterComposite` in Java; semitransparent colors may differ by rounding.
#[test]
fn filtered_images() {
    use flatlaf::graphics::Image;
    use flatlaf_swingx::{blend, image_filters::ColorTintFilter};
    let image = blend::solid_image(4, 1, flatlaf::Color::rgba(0, 200, 0, 128)).unwrap();
    let filter = ColorTintFilter { color: flatlaf::Color::rgb(255, 0, 0), mix: 0.5 };
    for (alpha, expected) in [(1.0, [0xff204060u32, 0xff204060, 0xff874218, 0xff874218, 0x807f6300, 0x807f6300]), (0.5, [0xff204060, 0xff204060, 0xff8b3124, 0xff8b3124, 0x407f6300, 0x407f6300])] {
        let out = Image::paint(6, 1, |g| {
            g.set_color(flatlaf::Color::rgb(0x20, 0x40, 0x60));
            g.fill_rect(0, 0, 4, 1);
            blend::draw_filtered(g, &image, 2, 0, alpha, &filter);
            // outside
            blend::draw_filtered(g, &image, 6, 0, alpha, &filter);
            blend::draw_filtered(g, &image, 0, -1, alpha, &filter);
        })
        .unwrap();
        for (a, e) in out.to_argb().iter().zip(expected) {
            assert!(a.to_be_bytes().iter().zip(e.to_be_bytes()).all(|(a, e)| a.abs_diff(e) <= 2), "{a:x} {e:x}");
        }
    }
}
