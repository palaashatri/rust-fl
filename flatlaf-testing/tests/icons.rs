//! Animated and scaled icons.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::icons::{Animated, AnimatedIcon, Icon, ScaledImageIcon};
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::window;
use flatlaf::ui::{timer, Component};
use flatlaf::Color;

struct TestIcon(Rc<Cell<f32>>);

impl AnimatedIcon for TestIcon {
    fn icon_width(&self) -> i32 {
        16
    }
    fn icon_height(&self) -> i32 {
        16
    }
    fn value(&self, c: Component) -> f32 {
        if c.is_selected() {
            1.0
        } else {
            0.0
        }
    }
    fn animation_duration(&self) -> u64 {
        60
    }
    fn paint_icon_animated(&self, _c: Option<Component>, _g: &mut Graphics2D, _x: i32, _y: i32, value: f32) {
        self.0.set(value);
    }
}

#[test]
fn animated_icon() {
    FlatLightLaf::new().setup();
    let painted = Rc::new(Cell::new(-1.0));
    let icon = Animated::new(TestIcon(painted.clone()));
    let frame = window::frame("");
    let c = Component::check_box("");
    window::content_pane(frame).add(c);
    window::pack(frame);
    window::show(frame);
    let paint = || {
        Image::paint(16, 16, |g| icon.paint_icon(Some(c), g, 0, 0));
        painted.get()
    };
    assert_eq!(paint(), 0.0);
    c.set_selected(true);
    // first frame shows the old value
    assert_eq!(paint(), 0.0);
    let mut intermediate = false;
    let end = Instant::now() + Duration::from_secs(5);
    while paint() < 1.0 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(5));
        timer::run_due(Instant::now());
        intermediate |= painted.get() > 0.0 && painted.get() < 1.0;
    }
    assert_eq!(painted.get(), 1.0);
    assert!(intermediate);
    frame.dispose();
}

#[test]
fn scaled_image_icon() {
    let image = |s: u32, c: Color| {
        Image::paint(s, s, |g| {
            g.set_color(c);
            g.fill_rect(0, 0, s as i32, s as i32);
        })
        .unwrap()
    };
    let (red, blue) = (Color::rgb(255, 0, 0), Color::rgb(0, 0, 255));
    let icon = ScaledImageIcon::multi_resolution(vec![image(16, red), image(32, blue)], 16, 16);
    let paint = |scale: f32| {
        let s = (20.0 * scale) as u32;
        Image::paint(s, s, |g| {
            g.scale(scale, scale);
            icon.paint_icon(None, g, 2, 2);
        })
        .unwrap()
        .pixel(s / 2, s / 2)
        .unwrap()
    };
    assert_eq!(paint(1.0), red);
    assert_eq!(paint(2.0), blue);
    assert_eq!(paint(1.5), blue);
    assert_eq!(paint(4.0), blue);
}
