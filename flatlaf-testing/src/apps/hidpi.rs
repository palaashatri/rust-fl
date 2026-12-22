//! Shows components at locations where scaling to device pixels is problematic (port of `FlatHiDPITest`).
//!
//! In Java, the bounds of components and of clips are sometimes rounded differently if the scale factor
//! is fractional, which causes repaint problems. The test components print the area that they repaint.

use super::prelude::*;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::ui::{add_event_handler, focus};

const SCALE: f64 = 1.25;

/// Lets windows use the scale factor. Must be invoked before the event loop is created. Works only on X11.
pub fn prepare() {
    std::env::set_var("WINIT_X11_SCALE_FACTOR", SCALE.to_string());
}

/// Rounding used for the bounds of components.
fn dev_scale_xy(xy: i32) -> i32 {
    (f64::from(xy) * SCALE) as i32
}
/// Rounding used for clips.
fn usr_scale_xy(xy: i32) -> i32 {
    (f64::from(xy) * SCALE - 0.5).ceil() as i32
}
fn next_problematic_xy(xy: i32) -> i32 {
    (xy..xy + 20).find(|i| dev_scale_xy(*i) != usr_scale_xy(*i)).unwrap_or(xy)
}

pub fn show(_args: &[String]) -> Component {
    println!("Scale factor: {SCALE}");
    for x in 0..=100 {
        let (dev, usr) = (dev_scale_xy(x), usr_scale_xy(x));
        if usr != dev {
            println!("{x}:  {dev} != {usr}");
        }
    }

    laf::set_global_extra_defaults(Some([("@accentColor".to_string(), "#f00".to_string())].into_iter().collect()));
    FlatLightLaf::setup();
    ui_manager::put("Button.pressedBorderColor", Color::BLUE);
    ui_manager::put("TextField.caretBlinkRate", 0);
    ui_manager::put("FormattedTextField.caretBlinkRate", 0);

    let frame = window::frame(&format!("FlatHiDPITest {SCALE}"));
    window::set_close_operation(frame, window::CloseOperation::Dispose);
    window::on_closed(frame, |_| laf::set_global_extra_defaults(None));
    let panel = null_panel();
    let mut y = 0;
    let mut add = |height: i32, w: i32, h: i32, offset: i32, text: &str, create: &dyn Fn() -> Component| {
        add_at_problematic_xy(panel, 0, y, w, h, offset, text, create);
        y += height;
    };
    add(20, 40, 16, 48, "TestComp", &test_component);
    add(20, 40, 16, 48, "JButton", &|| Component::button("B"));
    add(20, 40, 16, 48, "JTextField", &|| Component::text_field("Text", 0));
    add(20, 40, 16, 48, "JComboBox", &|| Component::combo_box([] as [&str; 0]));
    add(20, 40, 16, 48, "JComboBox editable", &|| {
        let c = Component::combo_box([] as [&str; 0]);
        c.set_editable(true);
        c
    });
    add(20, 40, 16, 48, "JSpinner", &|| Component::spinner(Rc::new(SpinnerNumberModel::default())));
    add(20, 80, 16, 88, "JSlider", &|| Component::slider(HORIZONTAL, 0, 100, 50));
    add(20, 80, 16, 88, "JScrollBar", &|| Component::scroll_bar(HORIZONTAL, 0, 10, 0, 100));
    add(60, 16, 40, 20, "JScrollBar", &|| Component::scroll_bar(VERTICAL, 0, 10, 0, 100));
    add(80, 82, 60, 88, "JScrollPane", &|| {
        let sp = Component::new(Kind::ScrollPane);
        sp.set_viewport_view(Some(Component::new(Kind::Tree)));
        sp
    });
    add(20, 80, 16, 88, "JProgressBar", &|| {
        let c = Component::progress_bar(HORIZONTAL, 0, 100);
        c.set_value(60);
        on_pressed(c, move || c.set_value(if c.value() >= 20 { c.value() - 20 } else { 100 }));
        c
    });

    window::content_pane(frame).add_to(panel, BORDER_CENTER);
    frame.set_size(400, 400);
    window::show(frame);
    frame
}

#[allow(clippy::too_many_arguments)]
fn add_at_problematic_xy(panel: Component, x: i32, y: i32, w: i32, h: i32, offset: i32, text: &str, create: &dyn Fn() -> Component) {
    let add = |x: i32, w: i32, h: i32, c: Component| {
        panel.add(c);
        c.set_bounds(flatlaf::Rectangle::new(next_problematic_xy(x), next_problematic_xy(y), w, h));
    };
    // plain component
    add(x, w, h, create());
    // component in (opaque) panel which has same bounds as component
    add(x + offset, w, h, wrap_in_panel(create(), false));
    // component in (opaque) panel which is 1px larger than component
    add(x + offset * 2, w + 1, h + 1, wrap_in_panel(create(), true));

    let l = Component::label(text);
    panel.add(l);
    let size = l.preferred_size();
    l.set_bounds(flatlaf::Rectangle::new(x + offset * 3 + 20, y, size.width, size.height));
}

fn wrap_in_panel(c: Component, with_border: bool) -> Component {
    let p = Component::panel(BorderLayout::new(0, 0));
    if with_border {
        p.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 0, 1, 1)))));
    }
    p.add_to(c, BORDER_CENTER);
    p
}

fn on_pressed(c: Component, f: impl Fn() + 'static) {
    add_event_handler(
        c,
        Rc::new(move |_, e| {
            if matches!(e, Event::Mouse(e) if e.kind == MouseEventKind::Pressed) {
                f();
            }
            false
        }),
    );
}

/// Component that is green if focused, otherwise red.
fn test_component() -> Component {
    let c = null_panel();
    c.set_focusable(true);
    on_pressed(c, move || _ = focus::request_focus(c));
    add_event_handler(
        c,
        Rc::new(|c, e| {
            // avoid repainting when window is deactivated and activated
            if matches!(e, Event::Focus(e) if !e.temporary) {
                c.repaint();
            }
            false
        }),
    );
    c.set_painter(|g, c| {
        if let Some(r) = g.clip_bounds() {
            println!("TestComp: clip xy {:3} {:3}   wh {:3} {:3}", r.x, r.y, r.width, r.height);
        }
        g.set_color(if focus::focus_owner() == Some(c) { Color::GREEN } else { Color::RED });
        g.fill_rect(0, 0, c.width(), c.height());
    });
    c
}
