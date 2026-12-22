//! Styling of the SwingX components (port of `TestFlatSwingXStyling`).

use flatlaf::defaults::value::Value;
use flatlaf::laf::client_properties::STYLE;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::ui::styling;
use flatlaf::util::ui_scale::scale_insets;
use flatlaf::{Color, Component, Insets};
use flatlaf_swingx::*;

const RED: Color = Color::rgb(255, 0, 0);
const GREEN: Color = Color::rgb(0, 255, 0);
const BLUE: Color = Color::rgb(0, 0, 255);

fn setup() {
    flatlaf_swingx::install();
    FlatLightLaf::setup();
}
fn style(c: Component, s: &str) {
    c.put_client_property(STYLE, if s.is_empty() { Value::Null } else { s.into() });
}
fn value(c: Component, key: &str) -> Value {
    styling::styleable_value(c, key).unwrap_or(Value::Null)
}
/// Applies a style and compares the value of all keys.
fn check(c: Component, s: &str, expected: &[(&str, Value)]) {
    style(c, s);
    for (key, v) in expected {
        assert_eq!(value(c, key), *v, "{key}");
    }
}
fn check_types(c: Component, expected: &[(&str, &str)]) {
    let infos = styling::styleable_infos(c);
    for (key, ty) in expected {
        assert_eq!(infos.iter().find(|(k, _)| k == key).map(|(_, t)| *t), Some(*ty), "{key}");
    }
}

const COLOR: &str = "java.awt.Color";
const INSETS: &str = "java.awt.Insets";

#[test]
fn date_picker() {
    setup();
    let c = JXDatePicker::new(None).component();
    let border_color = value(c, "borderColor");
    let insets = Insets::new(1, 2, 3, 4);
    check(c, "padding: 1,2,3,4", &[("padding", insets.into())]);
    check(c, "arrowType: chevron", &[("arrowType", "chevron".into())]);
    for key in ["disabledBackground", "inactiveBackground", "buttonBackground", "buttonArrowColor", "buttonDisabledArrowColor", "buttonHoverArrowColor", "buttonPressedArrowColor"] {
        check(c, &format!("{key}: #fff"), &[(key, Color::WHITE.into())]);
    }
    // border
    check(c, "borderColor: #f00; disabledBorderColor: #0f0; arc: 10", &[("borderColor", RED.into()), ("disabledBorderColor", GREEN.into()), ("arc", 10.into())]);
    // reset style
    style(c, "");
    assert_eq!(value(c, "borderColor"), border_color);
    assert_ne!(value(c, "padding"), insets.into());
    // component properties
    style(c, "background: #fff; foreground: #000");
    assert_eq!((c.background(), c.foreground()), (Some(Color::WHITE), Some(Color::BLACK)));
    check_types(c, &[("padding", INSETS), ("arrowType", "java.lang.String"), ("buttonBackground", COLOR), ("borderColor", COLOR), ("focusWidth", "int"), ("outlineColor", COLOR)]);
}

#[test]
fn busy_label() {
    setup();
    let c = JXBusyLabel::new("").component();
    let default = value(c, "disabledForeground");
    check(c, "disabledForeground: #f00; foreground: #0f0", &[("disabledForeground", RED.into())]);
    assert_eq!(c.foreground(), Some(GREEN));
    check_types(c, &[("disabledForeground", COLOR)]);
    check(c, "", &[("disabledForeground", default)]);
}

#[test]
fn hyperlink() {
    setup();
    let l = JXHyperlink::new("");
    let c = l.component();
    let default = value(c, "disabledText");
    check(c, "disabledText: #f00; unclickedColor: #0f0; clickedColor: #00f", &[("disabledText", RED.into())]);
    assert_eq!((l.unclicked_color(), l.clicked_color()), (Some(GREEN), Some(BLUE)));
    check_types(c, &[("disabledText", COLOR)]);
    check(c, "", &[("disabledText", default)]);
}

#[test]
fn month_view() {
    setup();
    let c = JXMonthView::new().component();
    let width = c.preferred_size().width;
    check(c, "todayColor: #f00; todayBackground: #0f0; boxPaddingX: 50", &[("todayColor", RED.into())]);
    assert!(c.preferred_size().width > width + 7 * 50);
    check_types(c, &[("todayColor", COLOR)]);
}

#[test]
fn task_pane() {
    setup();
    let c = JXTaskPane::new("").component();
    let default = value(c, "borderColor");
    check(c, "titleHeight: 30; roundHeight: 8", &[("titleHeight", 30.into()), ("roundHeight", 8.into())]);
    check(
        c,
        "borderColor: #f00; titleForeground: #0f0; specialTitleBackground: #00f; specialTitleForeground: #ff0; titleBackgroundGradientStart: #0ff; titleOver: #f0f; specialTitleOver: #fff",
        &[
            ("borderColor", RED.into()),
            ("titleForeground", GREEN.into()),
            ("specialTitleBackground", BLUE.into()),
            ("specialTitleForeground", Color::rgb(255, 255, 0).into()),
            ("titleBackgroundGradientStart", Color::rgb(0, 255, 255).into()),
            ("titleOver", Color::rgb(255, 0, 255).into()),
            ("specialTitleOver", Color::WHITE.into()),
        ],
    );
    check(c, "", &[("borderColor", default)]);
    check_types(c, &[("titleHeight", "int"), ("roundHeight", "int"), ("borderColor", COLOR), ("specialTitleOver", COLOR)]);
}

#[test]
fn tip_of_the_day() {
    setup();
    let c = JXTipOfTheDay::new(Vec::new()).component();
    // the tip area is in the center
    let has_area = |i: Insets| c.children().iter().any(|a| a.insets() == scale_insets(i));
    let default = value(c, "tipAreaInsets");
    let insets = Insets::new(1, 2, 3, 4);
    check(c, "tipAreaInsets: 1,2,3,4; background: #f00", &[("tipAreaInsets", insets.into())]);
    assert!(has_area(insets));
    assert_eq!(c.background(), Some(RED));
    check_types(c, &[("tipAreaInsets", INSETS)]);
    check(c, "", &[("tipAreaInsets", default.clone())]);
    assert!(has_area(default.as_insets().unwrap()));
}

#[test]
fn titled_panel() {
    setup();
    let c = JXTitledPanel::new("").component();
    let insets = Insets::new(1, 2, 3, 4);
    check(c, "titleBackground: #f00; borderColor: #0f0; captionInsets: 1,2,3,4; titleForeground: #00f", &[("titleBackground", RED.into()), ("borderColor", GREEN.into()), ("captionInsets", insets.into())]);
    let caption = c.children()[0].children()[0];
    assert_eq!(caption.foreground(), Some(BLUE));
    check_types(c, &[("titleBackground", COLOR), ("borderColor", COLOR), ("captionInsets", INSETS)]);
}
