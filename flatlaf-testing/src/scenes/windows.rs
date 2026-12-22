//! Windows with title pane, internal frames and option panes;
//! the table is shared with the Java reference renderer.

use super::tables::rtl;
use super::tabs::value;
use super::*;
use flatlaf::defaults::value::UIColor;
use flatlaf::swing::file_chooser::{FileDialogType, FileFilter, FileSelectionMode};
use flatlaf::swing::internal_frame;
use flatlaf::swing::layout::{BorderLayout, CENTER, LINE_END, NORTH};
use flatlaf::swing::option_pane::Message;
use flatlaf::swing::window;
use flatlaf::ui::titled_border::{TitleJustification, TitlePosition, TitledBorder};
use flatlaf::Color;

/// Client property of windows that are painted as inactive window.
pub const INACTIVE: &str = "test.inactive";

pub fn icon(size: i32) -> Image {
    Image::paint(size as u32, size as u32, |g| {
        g.set_color(Color::rgb(255, 0, 0));
        g.fill_rect(0, 0, size, size);
        g.set_color(Color::rgb(0, 0, 255));
        g.fill_rect(size / 4, size / 4, size / 2, size / 2);
    })
    .unwrap()
}

pub fn menus(glue: bool) -> Component {
    let mb = Component::new(Kind::MenuBar);
    for s in ["File", "Edit", "View"] {
        mb.add(Component::menu(s));
    }
    if glue {
        mb.add(Component::filler(Default::default(), Default::default(), flatlaf::util::geom::Dimension::new(32767, 0)));
        mb.add(Component::menu("Help"));
    }
    mb
}

fn val(v: &str) -> Value {
    match v.strip_prefix('#') {
        Some(h) => {
            let c = u32::from_str_radix(h, 16).unwrap();
            Value::Color(UIColor::plain(Color::rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)))
        }
        None => value(v),
    }
}

fn size(s: &str) -> Option<(i32, i32)> {
    s.split_once(',').map(|(w, h)| (w.parse().unwrap(), h.parse().unwrap()))
}

thread_local! {
    static OTHER_WINDOW: Component = window::frame("");
}

/// Makes the given window, or another window, the active window.
pub fn activate(w: Component, active: bool) {
    window::set_active(Some(if active { w } else { OTHER_WINDOW.with(|o| *o) }));
}

fn frame(f: &[&str], has: impl Fn(&str) -> bool) -> Component {
    let decorated = f[2] != "R";
    window::set_default_frame_decorated(decorated);
    window::set_default_dialog_decorated(decorated);
    let w = if f[2] == "D" { window::dialog(None, f[4], false) } else { window::frame(f[4]) };
    prop(w, INACTIVE, has("inactive"));
    activate(w, !has("inactive"));
    if has("menu") {
        window::set_menu_bar(w, Some(menus(has("glue"))));
    }
    if has("noresize") {
        w.set_prop("resizable", false);
    }
    if has("icon") {
        window::set_icon_images(w, vec![icon(16), icon(32)]);
    }
    let rp = window::root_pane(w).unwrap();
    for (k, v) in f[5].split(';').filter_map(|p| p.split_once('=')) {
        prop(rp, k, val(v));
    }
    let top = Component::panel(BorderLayout::new(0, 0));
    top.add_to(Component::label("Content"), CENTER);
    if has("placeholder") {
        let ph = Component::new(Kind::Panel);
        prop(ph, "FlatLaf.fullWindowContent.buttonsPlaceholder", "win");
        ph.set_background(Some(Color::rgb(0, 255, 255)));
        top.add_to(ph, LINE_END);
    }
    window::content_pane(w).add_to(top, NORTH);
    if has("rtl") {
        w.set_left_to_right_tree(false);
    }
    if has("max") {
        window::set_maximized(w, true);
    }
    let (width, height) = size(f[3]).unwrap();
    super::range::sized(w, width, height);
    w
}

fn iframe(f: &[&str], has: impl Fn(&str) -> bool) -> Component {
    let d = Component::desktop_pane();
    let all = has("all");
    let i = Component::internal_frame(f[3], all, all || has("closable"), all, all);
    if has("icon") {
        i.set_prop("frameIcon", ui_icon("FileView.directoryIcon").map(Value::Icon).unwrap());
    }
    if has("menu") {
        window::set_menu_bar(i, Some(menus(false)));
    }
    window::content_pane(i).add_to(Component::label("Content"), NORTH);
    if !f[4].is_empty() {
        style(i, f[4]);
    }
    if has("rtl") {
        i.set_left_to_right_tree(false);
    }
    let (w, h) = size(f[2]).unwrap_or_else(|| (i.preferred_size().width, i.preferred_size().height));
    i.set_bounds_xywh(10, 10, w, h);
    super::range::sized(d, w + 20, h + 20);
    d.set_size(w + 20, h + 20);
    d.add(i);
    i.set_visible(true);
    internal_frame::set_selected(i, has("selected"));
    if has("max") {
        internal_frame::set_maximum(i, true);
    }
    if has("iconified") {
        d.validate();
        internal_frame::set_icon(i, true);
        flatlaf::ui::timer::run_due(std::time::Instant::now());
    }
    d
}

/// Creates a folder with files.
pub fn test_folder(dir: &std::path::Path) {
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1709648400);
    for d in ["Documents", "Music", "some folder"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
        let _ = std::fs::File::open(dir.join(d)).and_then(|f| f.set_modified(time));
    }
    for (n, len) in [("a.txt", 6), ("data.bin", 5000), ("photo.png", 6), ("readme.md", 6), (".hidden", 0)] {
        std::fs::write(dir.join(n), vec![b'x'; len]).unwrap();
        std::fs::File::options().write(true).open(dir.join(n)).unwrap().set_modified(time).unwrap();
    }
    if cfg!(windows) {
        assert!(std::process::Command::new("attrib").arg("+h").arg(dir.join(".hidden")).status().unwrap().success());
    }
}

fn chooser(f: &[&str], has: impl Fn(&str) -> bool) -> Component {
    let c = if f[2] == "F" {
        let dir = std::path::Path::new("/tmp/fctest");
        test_folder(dir);
        let c = Component::file_chooser(Some(dir));
        if has("save") {
            c.set_file_dialog_type(FileDialogType::Save);
        }
        if has("dirs") {
            c.set_file_selection_mode(FileSelectionMode::DirectoriesOnly);
        }
        c.set_control_buttons_shown(!has("nobuttons"));
        if has("filter") {
            c.add_choosable_file_filter(FileFilter::extensions("Text files", &["txt", "md"]));
        }
        c.set_details_view(f[3] == "details");
        if let Some(s) = f.last().unwrap().split(',').find_map(|x| x.strip_prefix("select:")) {
            c.set_selected_file(Some(&dir.join(s)));
        }
        c
    } else {
        let c = Component::color_chooser(Color::from_rgb_u32(0x336699));
        c.child(0).unwrap().set_selected_tab(Some(f[3].parse().unwrap()));
        c
    };
    if has("rtl") {
        rtl(c);
    }
    c
}

fn html(f: &[&str], has: impl Fn(&str) -> bool) -> Component {
    let t = f[3];
    let c = match f[2] {
        "label" => Component::label(t),
        "button" => Component::button(t),
        "toggle" => {
            let b = Component::toggle_button(t);
            b.set_selected(true);
            b
        }
        "check" => Component::check_box(t),
        "menuitem" => Component::menu_item(t),
        "tooltip" => {
            let c = Component::new(Kind::ToolTip);
            c.set_prop("tipText", t);
            c
        }
        _ => {
            let c = Component::tabbed_pane();
            c.add_tab(t, Component::label("x"));
            c.add_tab(t, Component::label("y"));
            c.add_tab("Plain", Component::label("y"));
            c.set_tab_enabled_at(1, false);
            c
        }
    };
    if has("icon") {
        c.set_icon(uim::get_icon("FileView.directoryIcon"));
    }
    c.set_enabled(!has("disabled"));
    if has("rtl") {
        rtl(c);
    }
    if let Some((w, h)) = f[4].strip_prefix("size:").and_then(size) {
        c.set_preferred_size(Some(flatlaf::util::geom::Dimension::new(w, h)));
    }
    c
}

fn titled(f: &[&str], has: impl Fn(&str) -> bool) -> Component {
    use TitleJustification as J;
    use TitlePosition as P;
    let p = Component::panel(BorderLayout::new(0, 0));
    p.add_with(Component::label("Content in a panel"), CENTER);
    let j = [J::Leading, J::Left, J::Center, J::Right, J::Leading, J::Trailing][f[3].parse::<usize>().unwrap()];
    let pos = [P::Top, P::AboveTop, P::Top, P::BelowTop, P::AboveBottom, P::Bottom, P::BelowBottom][f[4].parse::<usize>().unwrap()];
    p.set_border(Some(std::rc::Rc::new(TitledBorder::new(f[2]).with_justification(j).with_position(pos))));
    if has("small") {
        p.set_preferred_size(Some(flatlaf::util::geom::Dimension::new(150, 60)));
    }
    if has("rtl") {
        rtl(p);
    }
    p
}

fn option(f: &[&str], has: impl Fn(&str) -> bool) -> Component {
    let msg = |s: &str| -> Message {
        match s.strip_prefix('@') {
            Some(b) => Component::button(b).into(),
            None => s.replace('/', "\n").into(),
        }
    };
    let m: Message = if f[4].contains(',') { Message::List(f[4].split(',').map(msg).collect()) } else { msg(f[4]) };
    let c = Component::option_pane(m, f[2].parse().unwrap(), f[3].parse().unwrap());
    if has("icon") {
        c.set_prop("icon", ui_icon("FileView.directoryIcon").map(Value::Icon).unwrap());
    }
    if !f[5].is_empty() {
        c.set_options(Some(f[5].split(',').map(Into::into).collect()), has("initial").then_some(1));
    }
    if has("maxchars") {
        c.set_prop("maxCharactersPerLine", 30);
    }
    if has("input") {
        c.set_wants_input(None, Value::Null);
    }
    if has("inputtext") {
        c.set_wants_input(None, Value::str("Text"));
    }
    if has("inputcombo") {
        c.set_wants_input(Some(["One", "Two", "Three"].map(Value::str).to_vec()), Value::str("Two"));
    }
    if has("inputlist") {
        c.set_wants_input(Some((1..=25).map(|i| Value::str(&format!("Item {i}"))).collect()), Value::str("Item 3"));
    }
    if has("rtl") {
        c.set_left_to_right_tree(false);
    }
    c
}

pub fn add(s: &mut Scenes) {
    for line in include_str!("windows.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('|').collect();
        let flags: Vec<&str> = f.last().unwrap().split(',').collect();
        let has = |s: &str| flags.contains(&s);
        if let Some((k, v)) = flags.iter().find_map(|f| f.strip_prefix("ui:")).and_then(|s| s.split_once('=')) {
            s.1.insert(f[1].to_string(), (k.to_string(), val(v)));
        }
        s.set_defaults(f[1], true);
        let c = match f[0] {
            "frame" => frame(&f, has),
            "iframe" => iframe(&f, has),
            "chooser" => chooser(&f, has),
            "html" => html(&f, has),
            "titled" => titled(&f, has),
            _ => option(&f, has),
        };
        s.set_defaults(f[1], false);
        s.put(f[1], c);
    }
}
