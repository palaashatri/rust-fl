//! Behavior of file choosers and color choosers.

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::file_chooser::*;
use flatlaf::swing::{color_chooser, input, list, table, window};
use flatlaf::ui::event::{KeyEvent, KeyEventKind, MouseButton::Left};
use flatlaf::ui::{focus, timer, Component, Kind};
use flatlaf::util::geom::Point;
use flatlaf::util::system_info::{set_platform_override, Platform};
use flatlaf::Color;
use flatlaf_testing::events::descendants;
use flatlaf_testing::scenes::windows::test_folder;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

fn setup() {
    set_platform_override(Some(Platform::Linux));
    FlatLightLaf::new().setup();
}

/// Temporary folder that is deleted at the end of the test.
struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Folder {
        let d = std::env::temp_dir().join(format!("flatlaf-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        test_folder(&d);
        Folder(d)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn click_n(w: Component, c: Component, p: Point, n: i32) {
    let l = c.location_in_root();
    let p = Point::new(l.x + p.x, l.y + p.y);
    input::mouse_moved(w, p, 0);
    for _ in 0..n {
        input::mouse_pressed(w, p, Left, 0);
        input::mouse_released(w, p, Left, 0);
    }
}
fn click(w: Component, c: Component) {
    click_n(w, c, Point::new(c.width() / 2, c.height() / 2), 1);
}
fn key(w: Component, k: &str) {
    let ks = KeyStroke::parse(k).unwrap();
    for kind in [KeyEventKind::Pressed, KeyEventKind::Released] {
        input::key_event(w, &KeyEvent { kind, key: ks.key.clone(), ch: None, modifiers: ks.modifiers, consumed: false });
    }
}
fn button(c: Component, text: &str) -> Component {
    let t = |b: &Component| b.kind().is_button() && (b.text() == text || b.tooltip_text().as_deref() == Some(text));
    descendants(c).into_iter().find(t).unwrap_or_else(|| panic!("button {text}"))
}
fn find(c: Component, k: Kind) -> Component {
    descendants(c).into_iter().find(|c| c.kind() == k).unwrap()
}
fn list_names(c: Component) -> Vec<String> {
    find(c, Kind::List).list_items().iter().map(|v| v.as_str().unwrap().to_string()).collect()
}

type Results = Rc<RefCell<Vec<(bool, Vec<PathBuf>)>>>;

fn open(name: &str, init: impl FnOnce(Component)) -> (Folder, Component, Component, Results) {
    setup();
    let f = Folder::new(name);
    let c = Component::file_chooser(Some(&f.0));
    init(c);
    let r: Results = Rc::default();
    let r2 = r.clone();
    let d = c.show_file_dialog(None, move |c, approved| r2.borrow_mut().push((approved, c.selected_files())));
    window::set_active(Some(d));
    (f, c, d, r)
}

#[test]
fn file_names() {
    let (_f, c, _d, _r) = open("names", |_| {});
    let all = ["Documents", "Music", "some folder", "a.txt", "data.bin", "photo.png", "readme.md"];
    assert_eq!(list_names(c), all);
    c.set_show_hidden_files(true);
    assert_eq!(list_names(c).len(), 8);
    c.set_show_hidden_files(false);
    c.add_choosable_file_filter(FileFilter::extensions("Text", &["txt", "MD"]));
    assert_eq!(list_names(c), ["Documents", "Music", "some folder", "a.txt", "readme.md"]);
    c.set_file_filter(None);
    assert_eq!(list_names(c), all);
    c.set_file_selection_mode(FileSelectionMode::DirectoriesOnly);
    assert_eq!(list_names(c), all[..3]);
}

#[test]
fn choose_with_mouse() {
    let (f, c, d, r) = open("mouse", |_| {});
    let l = find(c, Kind::List);
    let at = |i: usize| {
        let b = list::cell_bounds(l, i).unwrap();
        Point::new(b.x + 10, b.y + b.height / 2)
    };
    let name = find(c, Kind::TextField);
    // directories are opened, but not chosen
    click_n(d, l, at(0), 1);
    assert_eq!(name.text(), "");
    click_n(d, l, at(0), 2);
    assert_eq!(c.current_directory(), f.0.join("Documents"));
    assert!(list_names(c).is_empty());
    click(d, button(c, "Up One Level"));
    assert_eq!(c.current_directory(), f.0);
    click_n(d, l, at(3), 1);
    assert_eq!(name.text(), "a.txt");
    assert!(r.borrow().is_empty());
    click(d, button(c, "Open"));
    assert_eq!(*r.borrow(), [(true, vec![f.0.join("a.txt")])]);
    assert!(!d.is_alive() && c.is_alive());

    // the file chooser can be used again
    let r2 = r.clone();
    let d = c.show_save_dialog(None, move |c, a| r2.borrow_mut().push((a, c.selected_files())));
    window::set_active(Some(d));
    button(c, "Save");
    click(d, button(c, "Cancel"));
    assert_eq!(r.borrow().len(), 2);
    assert!(!r.borrow()[1].0);
}

#[test]
fn choose_with_keyboard() {
    let (f, c, d, r) = open("keys", |_| {});
    let name = find(c, Kind::TextField);
    assert_eq!(focus::focus_owner(), Some(name));
    name.set_text("Music");
    key(d, "ENTER");
    assert_eq!((c.current_directory(), name.text()), (f.0.join("Music"), String::new()));
    name.set_text("..");
    key(d, "ENTER");
    assert_eq!(c.current_directory(), f.0);
    name.set_text("*.p?g");
    key(d, "ENTER");
    assert_eq!(list_names(c), ["Documents", "Music", "some folder", "photo.png"]);
    assert!(r.borrow().is_empty());
    name.set_text("new.txt");
    key(d, "ENTER");
    assert_eq!(*r.borrow(), [(true, vec![f.0.join("new.txt")])]);
}

#[test]
fn cancel_with_escape() {
    let (_f, _c, d, r) = open("escape", |_| {});
    key(d, "ESCAPE");
    assert!(!r.borrow()[0].0 && !d.is_alive());
}

#[test]
fn multi_selection() {
    let (f, c, d, r) = open("multi", |c| c.set_multi_file_selection(true));
    c.set_selected_files(vec![f.0.join("a.txt"), f.0.join("some folder/x y.txt")]);
    assert_eq!(c.current_directory(), f.0);
    c.set_selected_files(vec![f.0.join("a.txt"), f.0.join("data.bin")]);
    let name = find(c, Kind::TextField);
    assert_eq!(name.text(), "\"a.txt\" \"data.bin\"");
    assert_eq!(find(c, Kind::List).list_selection().indices(), [3, 4]);
    name.set_text("\"data.bin\" \"photo.png\"");
    click(d, button(c, "Open"));
    assert_eq!(r.borrow()[0].1, [f.0.join("data.bin"), f.0.join("photo.png")]);
}

#[test]
fn details_view() {
    let (f, c, d, r) = open("details", |_| {});
    click(d, button(c, "Details"));
    assert!(c.is_details_view());
    d.validate();
    let t = find(c, Kind::Table);
    let names = || (0..t.row_count()).map(|r| t.cell_value(r, 0).as_str().unwrap().to_string()).collect::<Vec<_>>();
    // name column takes the remaining space
    assert_eq!(table::total_width(t), t.parent().unwrap().width());
    table::toggle_sort_order(t, 1);
    assert_eq!(names(), ["Documents", "Music", "some folder", "a.txt", "photo.png", "readme.md", "data.bin"]);
    table::toggle_sort_order(t, 0);
    table::toggle_sort_order(t, 0);
    assert_eq!(names()[..4], ["some folder", "Music", "Documents", "readme.md"]);
    let row = names().iter().position(|n| n == "data.bin").unwrap();
    let b = table::cell_rect(t, row, 0, false);
    click_n(d, t, Point::new(b.x + 10, b.y + 5), 2);
    assert_eq!(*r.borrow(), [(true, vec![f.0.join("data.bin")])]);
}

#[test]
fn new_folder_and_rename() {
    let (f, c, d, r) = open("folder", |_| {});
    click(d, button(c, "Create New Folder"));
    let new_folder = if cfg!(windows) { "New Folder" } else { "NewFolder" };
    assert!(f.0.join(new_folder).is_dir());
    let l = find(c, Kind::List);
    let e = l.children().into_iter().find(|c| c.kind() == Kind::TextField).unwrap();
    assert_eq!((e.text(), e.has_focus()), (new_folder.to_string(), true));
    e.set_text("abc");
    key(d, "ENTER");
    timer::run_due(Instant::now());
    assert!(f.0.join("abc").is_dir() && !f.0.join(new_folder).exists());
    assert_eq!(list_names(c)[0], "abc");

    // Escape cancels renaming, but does not close the dialog
    click_n(d, l, Point::new(10, list::cell_bounds(l, 4).unwrap().y + 5), 1);
    assert_eq!(find(c, Kind::TextField).kind(), Kind::TextField);
    key(d, "F2");
    let e = l.children().into_iter().find(|c| c.kind() == Kind::TextField).unwrap();
    assert_eq!((e.text().as_str(), e.selected_text().as_deref()), ("a.txt", Some("a")));
    key(d, "ESCAPE");
    assert!(r.borrow().is_empty() && l.child_count() == 0);
    assert!(f.0.join("a.txt").exists());
}

#[test]
fn shortcuts() {
    setup();
    let f = Folder::new("shortcuts");
    let dirs = vec![f.0.clone(), f.0.join("Music")];
    let d2 = dirs.clone();
    set_shortcuts(Shortcuts { files: Some(Rc::new(move |_| d2.clone())), ..Default::default() });
    let c = Component::file_chooser(Some(&f.0));
    set_shortcuts(Shortcuts::default());
    let tb = find(c, Kind::ToolBar);
    let sel = || tb.children().iter().map(|b| b.is_selected()).collect::<Vec<_>>();
    assert_eq!(sel(), [true, false]);
    tb.child(1).unwrap().do_click();
    assert_eq!(c.current_directory(), dirs[1]);
    assert_eq!(sel(), [false, true]);
    c.set_current_directory(&f.0.join("Documents"));
    assert_eq!(sel(), [false, false]);
}

#[test]
fn switch_look_and_feel() {
    let (f, c, d, _r) = open("laf", |_| {});
    c.set_selected_file(Some(&f.0.join("data.bin")));
    flatlaf::laf::themes::FlatDarkLaf::new().setup();
    flatlaf::laf::update_ui();
    assert_eq!(find(c, Kind::TextField).text(), "data.bin");
    assert_eq!(find(c, Kind::List).selected_index(), Some(4));
    key(d, "ESCAPE");
}

fn sliders(c: Component) -> Vec<Component> {
    descendants(c).into_iter().filter(|c| c.kind() == Kind::Slider).collect()
}

#[test]
fn color_components() {
    setup();
    let c = Component::color_chooser(Color::from_rgb_u32(0x336699));
    let n = Rc::new(Cell::new(0));
    let n2 = n.clone();
    c.on_change(move |_| n2.set(n2.get() + 1));
    let tabs = c.child(0).unwrap();
    let values = |tab: usize| sliders(tabs.tab(tab).unwrap().component.unwrap()).iter().map(|s| s.range().value).collect::<Vec<_>>();
    assert_eq!(values(1), [210, 66, 60, 0]);
    assert_eq!(values(4), [170, 85, 0, 101, 255]);
    // change red
    sliders(tabs.tab(3).unwrap().component.unwrap())[0].set_value(255);
    assert_eq!(c.chooser_color(), Color::from_rgb_u32(0xff6699));
    assert_eq!(n.get(), 1);
    assert_eq!(values(1)[1..], [60, 100, 0]);
    let code = descendants(c).into_iter().rfind(|x| x.kind() == Kind::FormattedTextField && x.prop_int("columns") == 6).unwrap();
    assert_eq!(code.text(), "ff6699");
    code.set_text("00ff00");
    assert_eq!(c.chooser_color(), Color::from_rgb_u32(0x00ff00));
    assert_eq!(values(3), [0, 255, 0, 255]);
    // hue is kept for gray colors
    let hsv = sliders(tabs.tab(1).unwrap().component.unwrap());
    hsv[1].set_value(0);
    assert_eq!(c.chooser_color(), Color::WHITE);
    assert_eq!(values(1), [120, 0, 100, 0]);
    // transparency
    hsv[3].set_value(100);
    assert_eq!(c.chooser_color().alpha(), 0);
    assert_eq!(values(3), [255, 255, 255, 0]);
}

#[test]
fn color_dialog() {
    setup();
    let r: Rc<RefCell<Vec<Option<Color>>>> = Rc::default();
    let show = || {
        let r = r.clone();
        let d = color_chooser::show_dialog(None, "Color", Color::BLACK, move |c| r.borrow_mut().push(c));
        window::set_active(Some(d));
        d
    };
    let d = show();
    let panel = descendants(d).into_iter().find(|c| c.kind() == Kind::Custom("") && c.is_focusable()).unwrap();
    // second swatch in fifth row
    click_n(d, panel, Point::new(17 + 5, 4 * 17 + 5), 1);
    let c = find(d, Kind::ColorChooser);
    assert_eq!(c.chooser_color(), Color::from_rgb_u32(0x00ffff));
    click(d, button(d, "Reset"));
    assert_eq!(c.chooser_color(), Color::BLACK);
    click_n(d, panel, Point::new(5, 5), 1);
    key(d, "RIGHT");
    key(d, "SPACE");
    assert_eq!(c.chooser_color(), Color::from_rgb_u32(0xccffff));
    click(d, button(d, "OK"));
    assert_eq!(*r.borrow(), [Some(Color::from_rgb_u32(0xccffff))]);
    assert!(!c.is_alive());
    let d = show();
    key(d, "ESCAPE");
    assert_eq!(r.borrow().last(), Some(&None));
}
