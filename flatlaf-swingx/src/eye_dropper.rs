//! Takes colors from the screen (`EyeDropperColorChooserPanel`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::graphics::{Image, Path2D, Shape, Stroke};
use flatlaf::icons::FlatIcon;
use flatlaf::swing::color_chooser::ColorChooserPanel;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::swing::window;
use flatlaf::ui::component::Cursor;
use flatlaf::ui::event::{Event, MouseButton, MouseEventKind};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension, Point, Rectangle};

use crate::strings::text;

/// Pipette with its tip at the left bottom.
fn dropper_icon() -> FlatIcon {
    FlatIcon::new("EyeDropperIcon", 16, 16, ui_manager::get_color("Actions.Grey"), |_, g| {
        g.rotate_around(std::f32::consts::FRAC_PI_4, 8.0, 8.0);
        g.fill(&Shape::round_rect(5.5, -1.5, 5.0, 6.5, 4.0, 4.0));
        g.fill(&Shape::rect(4.0, 5.0, 8.0, 1.8));
        let mut tube = Path2D::new();
        tube.move_to(6.0, 7.0);
        tube.line_to(6.0, 14.0);
        tube.line_to(8.0, 17.0);
        tube.line_to(10.0, 14.0);
        tube.line_to(10.0, 7.0);
        g.set_stroke(Stroke::new(1.0));
        g.draw(&Shape::Path(tube));
    })
}

/// Picture of the screen while the mouse is pressed.
#[derive(Default)]
struct State {
    screen: RefCell<Option<(Image, Rectangle)>>,
    /// location of the mouse in the picture
    pixel: Cell<(i32, i32)>,
}

impl State {
    /// Color at the location `p` of the screen.
    fn pick(&self, p: Point) -> Option<Color> {
        let s = self.screen.borrow();
        let (image, bounds) = s.as_ref()?;
        let x = (p.x - bounds.x) as f32 * image.width() as f32 / bounds.width.max(1) as f32;
        let y = (p.y - bounds.y) as f32 * image.height() as f32 / bounds.height.max(1) as f32;
        self.pixel.set((x as i32, y as i32));
        let inside = x >= 0.0 && y >= 0.0 && x < image.width() as f32 && y < image.height() as f32;
        if inside { image.pixel(x as u32, y as u32) } else { None }
    }
}

/// Creates a panel for a color chooser. The user drags a pipette to a location of the screen,
/// which is magnified, for choosing the color of the pixel. Color codes can be entered as well.
///
/// Add it with [`Component::add_color_chooser_panel`]. This does nothing if the system does not
/// allow taking pictures of the screen, e.g. on Wayland.
pub fn eye_dropper_panel(chooser: Component) -> ColorChooserPanel {
    let state = Rc::new(State::default());
    let c = Component::panel(MigLayout::new("insets 0,gap 10 4", "[100][grow,fill]", "[96,fill][][]"));

    let dropper = Component::button("");
    dropper.set_icon(Some(Rc::new(dropper_icon())));
    dropper.set_name(Some("EyeDropper.button"));
    let help = Component::text_area(&text("EyeDropper.help"), 0, 0);
    help.set_editable(false);
    help.set_opaque(false);
    help.set_border(None);
    help.set_prop("lineWrap", true);
    help.set_prop("wrapStyleWord", true);

    let magnifier = Component::panel(BorderLayout::new(0, 0));
    magnifier.set_preferred_size(Some(Dimension::new(scale(100), scale(100))));
    let s = state.clone();
    magnifier.set_painter(move |g, m| {
        const ZOOM: i32 = 10;
        let (w, h) = (m.width(), m.height());
        if let Some((image, _)) = &*s.screen.borrow() {
            let (x, y) = s.pixel.get();
            let n = (w / ZOOM, h / ZOOM);
            let src = Rectangle::new(x - n.0 / 2, y - n.1 / 2, n.0, n.1);
            // pixels outside of the screen are not painted
            for py in src.y.max(0)..(src.y + src.height).min(image.height() as i32) {
                for px in src.x.max(0)..(src.x + src.width).min(image.width() as i32) {
                    if let Some(c) = image.pixel(px as u32, py as u32) {
                        g.set_color(c);
                        g.fill_rect((px - src.x) * ZOOM, (py - src.y) * ZOOM, ZOOM, ZOOM);
                    }
                }
            }
            g.set_color(Color::BLACK);
            g.draw_rect(n.0 / 2 * ZOOM, n.1 / 2 * ZOOM, ZOOM, ZOOM);
        }
        g.set_color(ui_manager::get_color("Component.borderColor").unwrap_or(Color::BLACK));
        g.draw_rect(0, 0, w - 1, h - 1);
    });

    let preview = Component::panel(BorderLayout::new(0, 0));
    preview.set_background(Some(chooser.chooser_color()));
    let (hex, rgb) = (Component::text_field("", 8), Component::text_field("", 8));

    let top = Component::panel(MigLayout::new("insets 0", "[center]", "push[]push"));
    top.add_to(dropper, "width 28,height 28");
    c.add_to(top, "cell 0 0,growx");
    c.add_to(help, "cell 1 0,wmin 0");
    c.add_to(magnifier, "cell 0 1 1 2,width 100,height 100");
    let fields = Component::panel(MigLayout::new("insets 0,gap 6 0", "[right][grow,fill]", "[][]6[grow,fill]"));
    fields.add_to(Component::label("#"), "cell 0 0");
    fields.add_to(hex, "cell 1 0");
    fields.add_to(Component::label("RGB"), "cell 0 1");
    fields.add_to(rgb, "cell 1 1");
    fields.add_to(preview, "cell 1 2");
    c.add_to(fields, "cell 1 1 1 2,grow");

    let update = move |color: Color| {
        preview.set_background(Some(color));
        hex.set_text(&format!("{:02X}{:02X}{:02X}", color.red(), color.green(), color.blue()));
        rgb.set_text(&format!("{}, {}, {}", color.red(), color.green(), color.blue()));
    };
    update(chooser.chooser_color());
    chooser.on_change(move |ch| {
        if hex.is_alive() {
            update(ch.chooser_color());
        }
    });
    let set = move |color: Option<Color>| match color {
        Some(color) => chooser.set_chooser_color(color),
        // reset invalid texts
        None => update(chooser.chooser_color()),
    };
    hex.on_action(move |f| set(flatlaf::defaults::loader::parse_color(&format!("#{}", f.text().trim().trim_start_matches('#'))).ok()));
    rgb.on_action(move |f| {
        let v: Vec<Option<u8>> = f.text().split(',').map(|n| n.trim().parse().ok()).collect();
        set(match v[..] {
            [Some(r), Some(g), Some(b)] => Some(Color::rgb(r, g, b)),
            _ => None,
        });
    });

    flatlaf::ui::add_event_handler(
        dropper,
        Rc::new(move |d, e| {
            let (Event::Mouse(m), Some(w)) = (e, d.window()) else { return false };
            let location = Point::new(w.x() + m.window_x, w.y() + m.window_y);
            match m.kind {
                MouseEventKind::Pressed if m.button == MouseButton::Left => {
                    *state.screen.borrow_mut() = window::capture_screen(Some(w));
                    d.set_cursor(Cursor::Move);
                }
                MouseEventKind::Dragged => {
                    if let Some(color) = state.pick(location) {
                        update(color);
                    }
                }
                MouseEventKind::Released if m.button == MouseButton::Left => {
                    d.set_cursor(Cursor::Default);
                    let color = state.pick(location);
                    *state.screen.borrow_mut() = None;
                    set(color);
                }
                _ => {}
            }
            magnifier.repaint();
            false
        }),
    );
    ColorChooserPanel { name: text("EyeDropper.name"), mnemonic: None, component: c }
}
