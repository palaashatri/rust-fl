//! Helpers shared by the tests.
#![allow(dead_code)]

use std::time::{Duration, Instant};

use flatlaf::graphics::Image;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::{input, window};
use flatlaf::ui::event::{KeyEvent, KeyEventKind, MouseButton};
use flatlaf::{Color, Component, Point};

pub fn setup() {
    flatlaf_jide_oss::install();
    FlatLightLaf::setup();
    // same sizes on all platforms
    flatlaf_fonts_inter::install_lazy();
    flatlaf::ui_manager::put("defaultFont", flatlaf::Font::new(flatlaf_fonts_inter::FAMILY, 0, 13.0));
}
/// Shows a component in a window and requests the focus.
pub fn show(c: Component, w: i32, h: i32) -> Component {
    let f = window::frame("Test");
    let p = window::content_pane(f);
    p.set_layout(Some(BorderLayout::new(0, 0)));
    p.add_to(c, "Center");
    f.set_size(w, h);
    window::show(f);
    window::set_active(Some(f));
    c.request_focus();
    f
}
/// Presses and releases a key.
pub fn key(w: Component, k: &str) {
    let ks = KeyStroke::parse(k).unwrap();
    for kind in [KeyEventKind::Pressed, KeyEventKind::Released] {
        input::key_event(w, &KeyEvent { kind, key: ks.key.clone(), ch: None, modifiers: ks.modifiers, consumed: false });
    }
}
/// Types characters.
pub fn type_text(w: Component, s: &str) {
    for c in s.chars() {
        let key = if c == ' ' { "SPACE".into() } else { c.to_uppercase().to_string() };
        for (kind, ch) in [(KeyEventKind::Pressed, None), (KeyEventKind::Typed, Some(c)), (KeyEventKind::Released, None)] {
            input::key_event(w, &KeyEvent { kind, key: key.clone(), ch, modifiers: 0, consumed: false });
        }
    }
}
/// Location of a component in the window.
pub fn center(c: Component) -> Point {
    let p = c.location_in_root();
    Point::new(p.x + c.width() / 2, p.y + c.height() / 2)
}
pub fn click_at(w: Component, p: Point) {
    input::mouse_moved(w, p, 0);
    input::mouse_pressed(w, p, MouseButton::Left, 0);
    input::mouse_released(w, p, MouseButton::Left, 0);
}
pub fn click(c: Component) {
    click_at(c.window().unwrap(), center(c));
}
pub fn drag(w: Component, from: Point, to: Point) {
    input::mouse_moved(w, from, 0);
    input::mouse_pressed(w, from, MouseButton::Left, 0);
    let m = flatlaf::ui::event::modifiers::BUTTON1;
    input::mouse_moved(w, Point::new((from.x + to.x) / 2, (from.y + to.y) / 2), m);
    input::mouse_moved(w, to, m);
    input::mouse_released(w, to, MouseButton::Left, 0);
}
/// Runs timers for some time.
pub fn wait(ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < end {
        flatlaf::ui::timer::run_due(Instant::now());
        std::thread::sleep(Duration::from_millis(1));
    }
    flatlaf::ui::timer::run_due(Instant::now());
}
/// Paints a window or other component; writes the image to the directory `SHOTS`, for looking at it.
pub fn shot(c: Component, name: &str) -> Image {
    c.validate();
    let i = Image::paint(c.width() as u32, c.height() as u32, |g| {
        c.paint(g);
        flatlaf::ui::popup::paint_popups(c, g);
    })
    .unwrap();
    if let Ok(d) = std::env::var("SHOTS") {
        std::fs::write(format!("{d}/{name}.png"), i.encode_png().unwrap()).unwrap();
    }
    i
}
/// Paints a component of the given size on a green background.
pub fn image(c: Component, w: i32, h: i32, name: &str) -> Image {
    let p = Component::panel(BorderLayout::new(0, 0));
    p.set_background(Some(Color::rgb(0, 255, 0)));
    p.add(c);
    p.set_size(w, h);
    let i = shot(p, name);
    p.remove(c);
    i
}
pub fn assert_pixel(i: &Image, x: u32, y: u32, expected: u32) {
    let c = i.pixel(x, y).unwrap();
    let e = Color::from_rgb_u32(expected);
    let diff = |a: u8, b: u8| a.abs_diff(b) <= 2;
    assert!(diff(c.r, e.r) && diff(c.g, e.g) && diff(c.b, e.b), "{c:?} at {x},{y}, expected {expected:06x}");
}
