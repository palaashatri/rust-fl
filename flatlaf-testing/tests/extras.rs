//! Tests of the extras module.

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::graphics::Image;
use flatlaf::icons::Icon;
use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::swing::window;
use flatlaf::{ui_manager, Color, Component, Value};
use flatlaf_extras::components::*;
use flatlaf_extras::{animated_laf_change, resources, svg_utils, ColorFilter, FlatSVGIcon};

fn svg(body: &str) -> Vec<u8> {
    format!("<svg xmlns='http://www.w3.org/2000/svg' width='16' height='16' viewBox='0 0 16 16'>{body}</svg>").into_bytes()
}
fn paint(icon: &dyn Icon, c: Option<Component>, scale: u32) -> Image {
    let (w, h) = (icon.icon_width() as u32, icon.icon_height() as u32);
    Image::paint(w * scale, h * scale, |g| {
        g.scale(scale as f32, scale as f32);
        icon.paint_icon(c, g, 0, 0);
    })
    .unwrap()
}
fn color_at(icon: &dyn Icon, x: u32, y: u32) -> Color {
    paint(icon, None, 1).pixel(x, y).unwrap()
}

#[test]
fn svg_icon_colors() {
    FlatLightLaf::setup();
    // 0x6E6E6E is a color of the default palette, 0x123456 is not
    resources::register("t/icon.svg", svg("<style>.a{fill:#6E6E6E}</style><rect class='a' width='8' height='16'/><path fill='#123456' d='M8 0h8v16h-8z'/>"));
    let icon = FlatSVGIcon::new("t/icon.svg");
    assert!(icon.has_found());
    assert_eq!((icon.icon_width(), icon.icon_height()), (16, 16));
    assert_eq!(color_at(&icon, 3, 3), Color::rgb(0x6e, 0x6e, 0x6e));
    assert_eq!(color_at(&icon, 12, 3), Color::rgb(0x12, 0x34, 0x56));

    // theme color
    ui_manager::put("Actions.Grey", Color::rgb(1, 2, 3));
    assert_eq!(color_at(&icon, 3, 3), Color::rgb(1, 2, 3));

    // custom filter, which has higher priority
    let filter = Rc::new(ColorFilter::new());
    filter.add(Color::rgb(0x6e, 0x6e, 0x6e), Color::rgb(0, 200, 0)).add_light_dark(Color::rgb(0x12, 0x34, 0x56), Some(Color::rgb(200, 0, 0)), Some(Color::rgb(0, 0, 200)));
    icon.set_color_filter(Some(filter));
    assert_eq!(color_at(&icon, 3, 3), Color::rgb(0, 200, 0));
    assert_eq!(color_at(&icon, 12, 3), Color::rgb(200, 0, 0));
    FlatDarkLaf::setup();
    assert_eq!(color_at(&icon, 12, 3), Color::rgb(0, 0, 200));

    // disabled icons are gray
    let gray = color_at(&*icon.disabled_icon().unwrap(), 12, 3);
    assert!(gray.red() == gray.green() && gray.green() == gray.blue(), "{gray:?}");
    ui_manager::put("Actions.Grey", Value::Null);
}

#[test]
fn svg_icon_dark_variant_and_errors() {
    resources::register("t/variant.svg", svg("<rect width='16' height='16' fill='#ff0000'/>"));
    resources::register("t/variant_dark.svg", svg("<rect width='16' height='16' fill='#0000ff'/>"));
    resources::register("t/bad.svg", b"no svg".as_slice());
    let icon = FlatSVGIcon::with_size("t/variant.svg", 24, 32);
    FlatLightLaf::setup();
    assert_eq!((icon.icon_width(), icon.icon_height()), (24, 32));
    assert_eq!(color_at(&icon, 20, 30), Color::rgb(255, 0, 0));
    FlatDarkLaf::setup();
    assert_eq!(color_at(&icon, 20, 30), Color::rgb(0, 0, 255));
    assert_eq!(icon.derive_scale(0.5).icon_width(), 12);

    FlatSVGIcon::set_logging_enabled(false);
    for name in ["t/missing.svg", "t/bad.svg"] {
        let icon = FlatSVGIcon::new(name);
        assert!(!icon.has_found());
        assert_eq!(icon.icon_width(), 16);
        assert_eq!(color_at(&icon, 0, 0), Color::rgb(255, 0, 0));
    }
}

#[test]
fn svg_icon_current_color_gradient_and_text() {
    FlatLightLaf::setup();
    let icon = FlatSVGIcon::from_data(&svg("<rect width='16' height='16' fill='currentColor' opacity='1'/>")).unwrap();
    let label = Component::label("x");
    label.set_foreground(Some(Color::rgb(10, 20, 30)));
    assert_eq!(paint(&icon, Some(label), 2).pixel(20, 20).unwrap(), Color::rgb(10, 20, 30));

    let gradient = "<defs><linearGradient id='g'><stop offset='0' stop-color='#ff0000'/><stop offset='1' stop-color='#ff0000'/></linearGradient></defs><rect width='16' height='16' fill='url(#g)'/>";
    let icon = FlatSVGIcon::from_data(&svg(gradient)).unwrap();
    icon.set_color_filter(Some(Rc::new(ColorFilter::with_mapper(|c| if c == Color::rgb(255, 0, 0) { Color::rgb(0, 128, 0) } else { c }))));
    assert_eq!(color_at(&icon, 8, 8), Color::rgb(0, 128, 0));

    let icon = FlatSVGIcon::from_data(&svg("<text x='2' y='14' font-size='16' font-family='SansSerif'>M</text>")).unwrap();
    let image = paint(&icon, None, 1);
    assert!((0..256).any(|i| image.pixel(i % 16, i / 16).unwrap().alpha() > 100), "text is painted");
}

#[test]
fn window_icons() {
    resources::register("t/window.svg", svg("<circle cx='8' cy='8' r='8' fill='#ff0000'/>"));
    let images = svg_utils::create_window_icon_images("t/window.svg");
    assert_eq!(images.iter().map(|i| i.width()).collect::<Vec<_>>(), [16, 20, 24, 28, 32, 48, 64]);
    assert_eq!(images[6].pixel(32, 32).unwrap(), Color::rgb(255, 0, 0));
    assert_eq!(images[6].pixel(0, 0).unwrap().alpha(), 0);
    assert_eq!(svg_utils::svg_to_image_scaled("t/window.svg", 1.5).unwrap().width(), 24);
}

#[test]
fn animated_change() {
    FlatLightLaf::setup();
    let w = window::frame("test");
    let label = Component::label("text");
    window::content_pane(w).add(label);
    window::pack(w);
    window::show(w);
    let layers = window::layered_pane(w).child_count();

    // long enough for busy computers
    animated_laf_change::set_duration(5000);
    animated_laf_change::show_snapshot();
    FlatDarkLaf::setup();
    flatlaf::laf::update_ui();
    animated_laf_change::hide_snapshot_with_animation();
    assert_eq!(window::layered_pane(w).child_count(), layers + 1);
    let paint = || {
        let p = window::layered_pane(w);
        Image::paint(p.width() as u32, p.height() as u32, |g| p.paint(g)).unwrap().pixel(1, 1).unwrap()
    };
    let light = Color::rgb(0xf2, 0xf2, 0xf2);
    let start = paint();
    assert_eq!(start, light, "starts with old UI");
    std::thread::sleep(std::time::Duration::from_millis(500));
    flatlaf::ui::timer::run_due(std::time::Instant::now());
    let middle = paint();
    assert!(middle.red() < light.red() && middle.red() > 0x3c, "{middle:?}");
    animated_laf_change::stop();
    assert_eq!(window::layered_pane(w).child_count(), layers);
    assert_eq!(paint(), ui_manager::get_color("Panel.background").unwrap());
}

#[test]
fn typed_components() {
    FlatLightLaf::setup();
    let b = FlatButton::new("test");
    assert_eq!(b.button_type(), ButtonType::None);
    b.set_button_type(ButtonType::RoundRect);
    assert_eq!(b.client_property_str("JButton.buttonType").as_deref(), Some("roundRect"));
    b.set_button_type(ButtonType::None);
    assert!(b.client_property("JButton.buttonType").is_null());
    assert_eq!(b.minimum_width(), 72);
    b.set_minimum_width(100);
    assert_eq!(b.preferred_size().width, 100);
    b.set_style(Some("borderWidth: 3"));
    assert_eq!(b.style().as_deref(), Some("borderWidth: 3"));

    let l = FlatLabel::new("title");
    let height = l.preferred_size().height;
    l.set_label_type(LabelType::H1);
    assert!(l.preferred_size().height > height);

    let t = FlatTabbedPane::new();
    t.add_tab("a", Component::label("a"));
    assert_eq!(t.tab_type(), TabType::Underlined);
    assert!(!t.is_tab_closable_at(0));
    t.set_tabs_closable(true);
    assert!(t.is_tab_closable_at(0));
    t.set_tab_closable_at(0, false);
    assert!(!t.is_tab_closable_at(0));
    t.set_trailing_component(Some(Component::button("x")));
    assert!(t.trailing_component().is_some());

    let f = FlatTextField::new("", 10);
    assert_eq!(f.select_all_on_focus_policy(), SelectAllOnFocusPolicy::Once);
    f.set_placeholder_text(Some("Search"));
    f.set_leading_component(Some(Component::button("y")));
    assert_eq!(f.placeholder_text().as_deref(), Some("Search"));
}

#[test]
fn tri_state_check_box() {
    FlatLightLaf::setup();
    let c = FlatTriStateCheckBox::new("test");
    let changes = Rc::new(Cell::new(0));
    let counter = changes.clone();
    c.on_change(move |_| counter.set(counter.get() + 1));
    assert_eq!(c.checked(), None);
    c.do_click();
    assert_eq!(c.state(), State::Selected);
    assert!(c.is_selected());
    c.do_click();
    assert_eq!((c.state(), c.is_selected()), (State::Unselected, false));
    c.do_click();
    assert_eq!((c.state(), c.is_selected()), (State::Indeterminate, true));
    assert_eq!(changes.get(), 3);

    c.set_alt_state_cycle_order(true);
    c.do_click();
    assert_eq!(c.state(), State::Unselected);
    c.do_click();
    assert_eq!(c.state(), State::Selected);
    c.set_allow_indeterminate(false);
    c.do_click();
    assert_eq!(c.state(), State::Unselected);
}

#[test]
fn inspector() {
    use flatlaf::swing::input;
    use flatlaf::ui::event::{modifiers, KeyEvent, KeyEventKind};
    use flatlaf::ui::popup;
    use flatlaf_extras::inspector::{self, FlatInspector};

    FlatLightLaf::setup();
    let w = window::frame("test");
    let panel = Component::panel(flatlaf::swing::layout::FlowLayout::new(flatlaf::swing::layout::FlowAlign::Center, 5, 5));
    let button = Component::button("Button");
    panel.add(button);
    panel.add(Component::text_field("text", 20));
    window::content_pane(w).add(panel);
    window::pack(w);
    window::show(w);
    window::set_active(Some(w));
    inspector::install("ctrl shift alt X");
    inspector::add_info_provider(|c, rows| {
        if c.kind() == flatlaf::ui::Kind::Button {
            let i = rows.index_of("Size").unwrap();
            rows.insert(i, "Text", c.text());
        }
    });
    let key = |kind, key: &str, modifiers| {
        input::key_event(w, &KeyEvent { kind, key: key.into(), modifiers, ch: None, consumed: false });
    };
    let all = modifiers::CTRL | modifiers::SHIFT | modifiers::ALT;
    let o = button.location_in_root();
    input::mouse_moved(w, flatlaf::Point::new(o.x + 10, o.y + 10), 0);
    assert!(button.is_rollover());
    key(KeyEventKind::Released, "X", all);
    let i = FlatInspector::installed(window::root_pane(w).unwrap()).unwrap();
    assert!(i.is_enabled());
    let tip = || popup::popups(w).last().map(|p| p.contents().prop_str("tipText").unwrap()).unwrap();
    assert!(tip().contains("JButton") && tip().contains("<td>Button</td>"), "{}", tip());
    input::mouse_moved(w, flatlaf::Point::new(o.x + 11, o.y + 10), 0);
    assert!(!button.is_rollover(), "component does not receive mouse events");

    key(KeyEventKind::Pressed, "CONTROL", modifiers::CTRL);
    key(KeyEventKind::Released, "CONTROL", 0);
    assert!(tip().contains("JPanel") && tip().contains("Parent level: 1"));
    key(KeyEventKind::Pressed, "SHIFT", modifiers::SHIFT);
    key(KeyEventKind::Released, "SHIFT", 0);
    assert!(tip().contains("FlatButtonUI"));
    key(KeyEventKind::Released, "ALT", 0);
    assert!(tip().contains("AbstractButton"));
    if let Ok(file) = std::env::var("FLATLAF_TEST_IMAGE") {
        let image = Image::paint(1000, 700, |g| {
            w.paint(g);
            popup::paint_popups(w, g);
        });
        std::fs::write(file, image.unwrap().encode_png().unwrap()).unwrap();
    }
    key(KeyEventKind::Pressed, "ESCAPE", 0);
    assert!(!i.is_enabled() && popup::popups(w).is_empty());
}

#[test]
fn ui_defaults_inspector() {
    flatlaf::laf::system_properties::set("flatlaf.prefs.dir", std::env::temp_dir().join("flatlaf-test-prefs").to_str().unwrap());
    FlatLightLaf::setup();
    flatlaf::defaults::ui_manager::put("Button.arc", 20);
    flatlaf_extras::ui_defaults_inspector::show();
    let w = window::windows()[0];
    let find = |kind| find(w, kind).unwrap();
    let table = find(flatlaf::ui::Kind::Table);
    let field = find(flatlaf::ui::Kind::TextField);
    field.set_text("");
    assert!(table.row_count() > 500, "{}", table.row_count());
    field.set_text("^button.a* ^checkbox.icon.c ^button.h ^*border$");
    let keys: Vec<String> = (0..table.row_count()).map(|r| table.cell_value(r, 0).as_str().unwrap().to_string()).collect();
    assert_eq!(keys[..3], ["activeCaptionBorder", "Button.arc", "Button.border"]);
    flatlaf::defaults::ui_manager::put("Button.arc", Value::Null);
    if let Ok(file) = std::env::var("FLATLAF_TEST_IMAGE") {
        w.validate();
        let image = Image::paint(w.width() as u32, w.height() as u32, |g| w.paint(g));
        std::fs::write(file, image.unwrap().encode_png().unwrap()).unwrap();
    }
    flatlaf_extras::ui_defaults_inspector::hide();
    assert!(window::windows().is_empty());
}

fn find(c: Component, kind: flatlaf::ui::Kind) -> Option<Component> {
    if c.kind() == kind {
        return Some(c);
    }
    c.children().into_iter().find_map(|c| find(c, kind))
}
