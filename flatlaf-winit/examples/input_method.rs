//! Prints the text of text components while using an input method (e.g. for Chinese or Japanese).

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::{mig_layout::MigLayout, text, window};
use flatlaf::{Color, Component};

fn main() -> Result<(), flatlaf_winit::EventLoopError> {
    flatlaf_winit::run(|| {
        FlatLightLaf::setup();
        let frame = window::frame("Input method");
        let panel = window::content_pane(frame);
        panel.set_layout(Some(MigLayout::new("insets 20,wrap", "[grow,fill]", "[][grow,fill]")));
        for (name, c) in [("field", Component::text_field("", 30)), ("area", Component::text_area("", 5, 30))] {
            c.set_foreground(Some(Color::BLACK));
            c.on_text_change(move |c| println!("{name}: {:?} composed {:?}", c.text(), text::composed_text(c)));
            panel.add(c);
        }
        window::pack(frame);
        window::show(frame);
    })
}
