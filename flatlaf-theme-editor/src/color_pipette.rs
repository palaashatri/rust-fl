//! Picks a color from the screen (port of `FlatColorPipette`).
//!
//! The original uses an invisible window to get mouse events for the whole screen. Here the window shows a picture of the
//! screen, which was taken before the window was opened. This does not require translucent windows.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::graphics::{FontMetrics, Graphics2D, Image};
use flatlaf::swing::window;
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::{Event, KeyEventKind, MouseButton, MouseEventKind};
use flatlaf::ui::timer;
use flatlaf::util::hsl;
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui, Color, Component, Point, Rectangle};

/// Picture of a screen.
#[derive(Clone)]
pub struct ScreenCapture {
    /// Picture in physical pixels.
    pub image: Image,
    /// Location and size of the screen.
    pub bounds: Rectangle,
}

type CaptureFn = Rc<dyn Fn(Option<Component>) -> Option<ScreenCapture>>;

thread_local! {
    static CAPTURE: RefCell<Option<CaptureFn>> = const { RefCell::new(None) };
}

/// Sets the function that captures the screen on which a window is shown.
pub fn set_screen_capture(f: impl Fn(Option<Component>) -> Option<ScreenCapture> + 'static) {
    CAPTURE.with(|c| *c.borrow_mut() = Some(Rc::new(f)));
}

/// Number of pixels shown in the magnifier.
const PIXELS: i32 = 16;

struct Picker {
    capture: ScreenCapture,
    location: Cell<Point>,
    last_hover_color: Cell<Option<Color>>,
    hover: Box<dyn Fn(Color)>,
}

impl Picker {
    /// Location in the picture.
    fn pixel_location(&self) -> (i32, i32) {
        let (l, b, i) = (self.location.get(), self.capture.bounds, &self.capture.image);
        ((l.x as f32 * i.width() as f32 / b.width as f32) as i32, (l.y as f32 * i.height() as f32 / b.height as f32) as i32)
    }
    fn color(&self) -> Option<Color> {
        let (x, y) = self.pixel_location();
        self.capture.image.pixel(x.try_into().ok()?, y.try_into().ok()?).map(|c| Color::from_rgb_u32(c.rgb_u32()))
    }
    fn move_to(&self, x: i32, y: i32) {
        let b = self.capture.bounds;
        self.location.set(Point::new(x.clamp(0, b.width - 1), y.clamp(0, b.height - 1)));
        if let Some(c) = self.color() {
            if self.last_hover_color.replace(Some(c)) != Some(c) {
                (self.hover)(c);
            }
        }
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        g.draw_image_scaled(&self.capture.image, 0.0, 0.0, c.width() as f32, c.height() as f32);
        let Some(color) = self.color() else { return };

        let zoom = scale(16);
        let size = PIXELS * zoom;
        let border = 2;
        let font = c.font_or_default();
        let fm = FontMetrics::new(&font);
        let info_height = scale(16).max(fm.height()) + scale(8);
        let (w, h) = (size + border * 2, size + info_height + border * 2);

        // place bottom-right to mouse location and make sure that it is within screen
        let l = self.location.get();
        let mut x = l.x + scale(32);
        let mut y = l.y + scale(32);
        if x + w > c.width() {
            x = l.x - w - scale(32);
        }
        if y + h > c.height() {
            y = l.y - h - scale(32);
        }

        g.with_saved(|g| {
            g.translate_i(x, y);
            g.set_color(Color::RED);
            g.fill_rect(0, 0, w, h);
            g.translate_i(border, border);
            g.set_color(c.background().unwrap_or(Color::WHITE));
            g.fill_rect(0, 0, size, size + info_height);

            // pixels at mouse location
            let (px, py) = self.pixel_location();
            for i in 0..PIXELS * PIXELS {
                let (ix, iy) = (i % PIXELS, i / PIXELS);
                let pixel = (u32::try_from(px + ix - PIXELS / 2), u32::try_from(py + iy - PIXELS / 2));
                let color = if let (Ok(x), Ok(y)) = pixel { self.capture.image.pixel(x, y) } else { None };
                g.set_color(color.unwrap_or(Color::BLACK));
                g.fill_rect(ix * zoom, iy * zoom, zoom, zoom);
            }
            let xy = PIXELS / 2 * zoom;
            g.set_color(Color::RED);
            for (x, y, w, h) in [(-2, -2, zoom + 4, 2), (-2, zoom, zoom + 4, 2), (-2, 0, 2, zoom), (zoom, 0, 2, zoom)] {
                g.fill_rect(xy + x, xy + y, w, h);
            }

            // information
            let gap = scale(4);
            g.set_color(color);
            g.fill_rect(gap, size + (info_height - scale(16)) / 2, scale(64), scale(16));
            let [h, s, l] = hsl::from_rgb(color).map(|v| v.round() as i32);
            g.set_color(c.foreground().unwrap_or(Color::BLACK));
            g.set_font(&font);
            g.draw_string_i(&format!("#{:06x}   HSL {h} {s} {l}", color.rgb_u32()), gap * 2 + scale(64), size + (info_height - fm.height()) / 2 + fm.ascent());
        });
    }
}

/// Lets the user pick a color. `on_hover` is invoked with the color at the mouse location if the mouse is moved.
/// `on_pick` is invoked with the picked color, or with `None` if canceled. Returns `false` (and does not
/// invoke the functions) if capturing the screen is not possible.
pub fn pick(owner: Option<Component>, on_hover: impl Fn(Color) + 'static, on_pick: impl FnOnce(Option<Color>) + 'static) -> bool {
    let capture = CAPTURE.with(|c| c.borrow().clone()).and_then(|f| f(owner));
    let Some(capture) = capture else {
        println!("Picking colors from the screen is not supported on this platform.");
        return false;
    };
    let bounds = capture.bounds;
    let center = Point::new(bounds.width / 2, bounds.height / 2);
    let picker = Rc::new(Picker { capture, location: Cell::new(center), last_hover_color: Cell::new(None), hover: Box::new(on_hover) });

    let d = window::dialog(owner, "", true);
    window::set_decorated(d, false);
    let view = Component::new(Kind::Panel);
    view.set_focusable(true);
    let p = picker.clone();
    view.set_painter(move |g, c| p.paint(g, c));
    window::set_content_pane(d, view);

    let on_pick = Rc::new(Cell::new(Some(on_pick)));
    let finish = move |color: Option<Color>| {
        if let Some(f) = on_pick.take() {
            window::close(d);
            timer::invoke_later(move || f(color));
        }
    };
    let finish2 = finish.clone();
    window::on_closing(d, move |_| {
        finish2(None);
        true
    });
    ui::add_event_handler(
        view,
        Rc::new(move |c, e| {
            match e {
                Event::Mouse(m) if matches!(m.kind, MouseEventKind::Moved | MouseEventKind::Dragged | MouseEventKind::Entered) => picker.move_to(m.x, m.y),
                Event::Mouse(m) if m.kind == MouseEventKind::Released => {
                    picker.move_to(m.x, m.y);
                    finish(picker.color().filter(|_| m.button == MouseButton::Left));
                    return true;
                }
                Event::Key(k) if k.kind == KeyEventKind::Pressed => {
                    let l = picker.location.get();
                    match k.key.as_str() {
                        "ESCAPE" => {
                            finish(None);
                            return true;
                        }
                        "ENTER" => {
                            finish(picker.color());
                            return true;
                        }
                        // move one pixel using arrow keys
                        "LEFT" => picker.move_to(l.x - 1, l.y),
                        "RIGHT" => picker.move_to(l.x + 1, l.y),
                        "UP" => picker.move_to(l.x, l.y - 1),
                        "DOWN" => picker.move_to(l.x, l.y + 1),
                        _ => return false,
                    }
                }
                _ => return false,
            }
            c.repaint();
            true
        }),
    );
    d.set_bounds(bounds);
    window::show(d);
    view.request_focus();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use flatlaf::swing::input;
    use flatlaf::ui::event::KeyEvent;

    #[test]
    fn pick_color() {
        assert!(!pick(None, |_| {}, |_| panic!()));

        let image = Image::paint(200, 200, |g| {
            g.set_color(Color::RED);
            g.fill_rect(0, 0, 200, 200);
            g.set_color(Color::BLUE);
            g.fill_rect(100, 100, 100, 100);
        });
        set_screen_capture(move |_| Some(ScreenCapture { image: image.clone().unwrap(), bounds: Rectangle::new(0, 0, 100, 100) }));
        let run = |f: &dyn Fn(Component)| {
            let hovered = Rc::new(RefCell::new(Vec::new()));
            let picked = Rc::new(Cell::new(None));
            let (h, p) = (hovered.clone(), picked.clone());
            assert!(pick(None, move |c| h.borrow_mut().push(c), move |c| p.set(Some(c))));
            let d = *window::windows().last().unwrap();
            d.validate();
            f(d);
            timer::run_due(std::time::Instant::now());
            assert!(!window::windows().contains(&d));
            let h = hovered.borrow().clone();
            (h, picked.get())
        };
        let r = run(&|d| {
            input::mouse_moved(d, Point::new(10, 10), 0);
            input::mouse_moved(d, Point::new(11, 10), 0);
            input::mouse_moved(d, Point::new(60, 70), 0);
            input::mouse_pressed(d, Point::new(60, 70), MouseButton::Left, 0);
            input::mouse_released(d, Point::new(60, 70), MouseButton::Left, 0);
        });
        assert_eq!(r, (vec![Color::RED, Color::BLUE], Some(Some(Color::BLUE))));
        let r = run(&|d| {
            input::mouse_moved(d, Point::new(50, 50), 0);
            for key in ["LEFT", "ESCAPE"] {
                input::key_event(d, &KeyEvent { kind: KeyEventKind::Pressed, key: key.into(), ch: None, modifiers: 0, consumed: false });
            }
        });
        assert_eq!(r, (vec![Color::BLUE, Color::RED], Some(None)));
    }
}
