use flatlaf::laf::{self, system_properties, themes};
use flatlaf::swing::window;
use flatlaf::ui::component::{set_repaint_hook, set_revalidate_hook, Kind};
use flatlaf::Component;
use std::cell::RefCell;
use std::rc::Rc;

fn descendants(c: Component, kind: Kind, out: &mut Vec<Component>) {
    for x in c.children() {
        if x.kind() == kind {
            out.push(x);
        }
        descendants(x, kind, out);
    }
}

/// Layout must not invalidate visible components again.
fn assert_valid(c: Component) {
    for x in c.children().into_iter().filter(|x| x.is_visible()) {
        assert!(x.is_valid(), "{:?} {:?} in {:?}", x.kind(), x.bounds(), c.kind());
        assert_valid(x);
    }
}

/// Painting must not request another repaint or layout, otherwise the window is painted all the time.
fn assert_painting_is_idle(w: Component) {
    let paint = || flatlaf::graphics::Image::paint(w.width() as u32, w.height() as u32, |g| w.paint(g)).is_some();
    assert_valid(w);
    // icons and views may be created when painting for the first time
    assert!(paint());
    let requests: Rc<RefCell<Vec<String>>> = Rc::default();
    let r = requests.clone();
    set_repaint_hook(Some(Rc::new(move |c, area| r.borrow_mut().push(format!("repaint {:?} {area:?}", c.kind())))));
    let r = requests.clone();
    set_revalidate_hook(Some(Rc::new(move |c| r.borrow_mut().push(format!("revalidate {:?}", c.kind())))));
    assert!(paint());
    set_repaint_hook(None);
    set_revalidate_hook(None);
    let requests = requests.borrow();
    assert!(requests.is_empty(), "{} requests, first ones: {:#?}", requests.len(), &requests[..requests.len().min(5)]);
}

/// Creates the main window without a windowing system, uses it with several themes and closes it.
#[test]
fn main_window() {
    let prefs = std::env::temp_dir().join(format!("flatlaf-demo-test-{}", std::process::id()));
    system_properties::set("flatlaf.prefs.dir", &prefs.to_string_lossy());
    flatlaf_demo::start(&[]);
    let w = window::windows()[0];
    assert!(w.width() > 800 && w.height() > 500, "{:?}", w.bounds());

    let mut tabs = Vec::new();
    descendants(w, Kind::TabbedPane, &mut tabs);
    let main = tabs[0];
    assert_eq!(main.tab_count(), 6);
    let mut lists = Vec::new();
    descendants(w, Kind::List, &mut lists);
    let themes_list = *lists.last().unwrap();
    assert!(themes_list.list_len() > 50);

    for theme in ["Dracula", "FlatLaf Dark", "FlatLaf macOS Light"] {
        let laf = match flatlaf_intellij_themes::create_by_name(theme) {
            Some(laf) => laf,
            None if theme.contains("macOS") => themes::FlatMacLightLaf::new(),
            None => themes::FlatDarkLaf::new(),
        };
        laf::setup(Rc::new(laf));
        laf::update_ui();
        for i in 0..main.tab_count() {
            main.set_selected_tab(Some(i));
            w.validate();
            assert_painting_is_idle(w);
        }
    }

    window::request_close(w);
    assert!(!w.is_alive());
    assert!(window::windows().is_empty());
    let _ = std::fs::remove_dir_all(prefs);
}
