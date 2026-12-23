//! HTML titles of titled borders. Expected sizes were computed with Java.

use std::rc::Rc;

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::layout::{FlowAlign, FlowLayout};
use flatlaf::ui::border::Border;
use flatlaf::ui::titled_border::{TitleJustification, TitlePosition, TitledBorder};
use flatlaf::{ui_manager, Component, Dimension, Font};

#[test]
fn html_title() {
    flatlaf_fonts_inter::install();
    ui_manager::put("defaultFont", Font::new("Inter", 0, 14.0));
    FlatLightLaf::setup();

    let check = |title: &str, position: TitlePosition, top: i32, bottom: i32, baseline: i32| {
        let p = Component::panel(FlowLayout::new(FlowAlign::Center, 5, 5));
        let b = Rc::new(TitledBorder::new(title).with_position(position).with_justification(TitleJustification::Right));
        p.set_border(Some(b.clone()));
        p.set_preferred_size(Some(Dimension::new(180, 90)));
        let i = p.insets();
        assert_eq!((i.top, i.left, i.bottom, i.right), (top, 5, bottom, 5), "{title}");
        assert_eq!(b.baseline(p, 180, 90), baseline, "{title}");
    };
    check("<html>Some <b>bold</b> title", TitlePosition::Top, 20, 5, 14);
    check("<html>Two<br><i>lines</i>", TitlePosition::Top, 38, 5, 14);
    check("<html>x</html>", TitlePosition::AboveTop, 21, 5, 14);
    check("<html>Two<br><i>lines</i>", TitlePosition::BelowTop, 41, 5, 17);
    check("<html>Two<br><i>lines</i>", TitlePosition::Bottom, 5, 38, 68);
}
