//! Small test windows that have their own frame: ports of `FlatStressTest`, `SwingFrameStateTest`,
//! `HtmlButtonTest` and `FlatScreenshotsBackground`.

use super::prelude::*;
use flatlaf::laf::themes::*;
use flatlaf::ui::timer;
use flatlaf::Rectangle;

fn create_frame(title: &str) -> Component {
    let frame = window::frame(title);
    window::set_close_operation(frame, window::CloseOperation::Dispose);
    frame
}

//---- FlatStressTest ----

/// Random numbers (xorshift).
struct Random(u64);

impl Random {
    fn new() -> Random {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        Random(t.as_nanos() as u64 | 1)
    }
    fn next(&mut self) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as i32
    }
    fn next_below(&mut self, n: i32) -> i32 {
        self.next().rem_euclid(n)
    }
}

/// Changes a combo box again and again. Components can be used only on the UI thread,
/// so (unlike Java) this can not be done in other threads.
pub fn stress(_args: &[String]) -> Component {
    FlatLightLaf::setup();
    let frame = create_frame("FlatStressTest");
    let content_pane = window::content_pane(frame);
    content_pane.set_layout(Some(FlowLayout::centered()));

    let mut random = Random::new();
    let items: Vec<Value> = (0..100).map(|_| Value::str(&random.next().to_string())).collect();
    let combo_box = Component::combo_box([] as [&str; 0]);
    combo_box.put_client_property(MINIMUM_WIDTH, 0);
    combo_box.set_combo_items(items);
    content_pane.add(combo_box);

    let random = RefCell::new(random);
    let timer = timer::start(1, Some(1), move || {
        for _ in 0..20 {
            let (index, width) = {
                let mut r = random.borrow_mut();
                (r.next_below(100), r.next_below(500))
            };
            combo::set_selected_index(combo_box, Some(index as usize));
            combo_box.put_client_property(MINIMUM_WIDTH, width);
        }
    });
    window::on_closed(frame, move |_| timer::stop(timer));

    frame.set_size(800, 600);
    window::set_location_relative_to(frame, None);
    window::show(frame);
    frame
}

//---- SwingFrameStateTest ----

/// Maximizes a frame vertically, horizontally or in both directions.
pub fn frame_state(_args: &[String]) -> Component {
    FlatLightLaf::setup();
    if cfg!(target_os = "linux") {
        window::set_default_frame_decorated(true);
    }
    let frame = create_frame("SwingFrameStateTest");
    window::set_default_frame_decorated(false);

    let state = Rc::new(Cell::new((false, false)));
    let panel = Component::panel(FlowLayout::centered());
    for (text, vertical, horizontal) in [("Restore", false, false), ("Max. Vert.", true, false), ("Max. Horiz.", false, true), ("Max. Both", true, true)] {
        let button = Component::button(text);
        let state = state.clone();
        button.on_action(move |_| {
            window::set_maximized(frame, false);
            state.set((vertical, horizontal));
            if !vertical && !horizontal {
                return;
            }
            // window systems can usually maximize only in both directions
            let (screen, mut b) = (window::screen_bounds(Some(frame)), frame.bounds());
            if vertical {
                b = Rectangle::new(b.x, screen.y, b.width, screen.height);
            }
            if horizontal {
                b = Rectangle::new(screen.x, b.y, screen.width, b.height);
            }
            window::set_maximized_bounds(frame, (!vertical || !horizontal).then_some(b));
            window::set_maximized(frame, true);
        });
        panel.add(button);
    }

    let state_info = Component::label("");
    frame.add_property_listener(Rc::new(move |_, name, _, _| {
        if name == "maximized" {
            let (mut vertical, mut horizontal) = state.get();
            if !window::is_maximized(frame) {
                (vertical, horizontal) = (false, false);
            } else if !vertical && !horizontal {
                // maximized by the user
                (vertical, horizontal) = (true, true);
            }
            state_info.set_text(&format!(" state {}{}", if vertical { "VERT " } else { "" }, if horizontal { "HORIZ " } else { "" }));
        }
    }));
    panel.add(state_info);

    window::content_pane(frame).add_to(panel, BORDER_CENTER);
    frame.set_size(700, 300);
    window::set_location_relative_to(frame, None);
    window::show(frame);
    frame
}

//---- HtmlButtonTest ----

/// Compares the alignment of plain and HTML text in buttons.
pub fn html_button(_args: &[String]) -> Component {
    FlatLightLaf::setup();
    let frame = create_frame("HTML Button Test");
    let panel = Component::panel(MigLayout::new("insets 20,wrap 1", "[grow,fill]", ["[]8[]"; 6].join("28").as_str()));
    let margin = Some(Insets::new(30, 4, 4, 4));
    for (text, horizontal, vertical, margin) in [
        ("center", CENTER, CENTER, None),
        ("left", LEFT, CENTER, None),
        ("right", RIGHT, CENTER, None),
        ("center with margin 30,4,4,4", CENTER, CENTER, margin),
        ("left with margin 30,4,4,4", LEFT, CENTER, margin),
        ("left/top with margin 30,4,4,4", LEFT, TOP, margin),
    ] {
        for text in [text.to_string(), format!("<html>HTML {text}</html>")] {
            let button = Component::button(&text);
            button.set_prop("horizontalAlignment", horizontal);
            button.set_prop("verticalAlignment", vertical);
            if let Some(m) = margin {
                button.set_prop("margin", m);
            }
            panel.add(button);
        }
    }
    let content_pane = window::content_pane(frame);
    content_pane.add_to(Component::label(&format!("FlatLaf for Rust {}", env!("CARGO_PKG_VERSION"))), NORTH);
    content_pane.add_to(panel, BORDER_CENTER);
    window::pack(frame);
    window::show(frame);
    frame
}

//---- FlatScreenshotsBackground ----

/// Fills the entire screen with white or black.
/// Use as background when taking screenshots to avoid that light/dark background
/// shines through window border.
pub fn screenshots_background(_args: &[String]) -> Component {
    FlatLightLaf::setup();
    let frame = create_frame("FlatScreenshotsBackground");
    let content_pane = window::content_pane(frame);

    // register ESC key to close frame
    register_key(content_pane, "ESCAPE", move || window::request_close(frame));

    let set_color = move |color: Color| {
        content_pane.set_background(Some(color));
        if let Some(rp) = window::root_pane(frame) {
            rp.put_client_property(TITLE_BAR_BACKGROUND, color);
        }
        frame.repaint();
    };
    let black = Component::check_box("black");
    black.set_opaque(false);
    black.set_prop("verticalAlignment", TOP);
    black.on_action(move |_| {
        let is_black = black.is_selected();
        if is_black {
            FlatDarkLaf::setup();
        } else {
            FlatLightLaf::setup();
        }
        laf::update_ui();
        set_color(if is_black { Color::BLACK } else { Color::WHITE });
    });
    content_pane.add_to(black, BORDER_CENTER);
    set_color(Color::WHITE);

    frame.set_size(800, 600);
    window::set_maximized(frame, true);
    window::show(frame);
    frame
}
