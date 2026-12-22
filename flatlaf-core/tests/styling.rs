//! Parsing and applying styles (port of `TestFlatStyling`).

mod common;

use flatlaf::defaults::ui_manager;
use flatlaf::laf::set_global_extra_defaults;
use flatlaf::swing::dnd::DropMode;
use flatlaf::ui::styling::{self, StyleError, StyleMap};
use flatlaf::ui::{Component, Kind};
use flatlaf::util::color_functions::{darken, saturate};
use flatlaf::util::geom::{Dimension, Insets};
use flatlaf::{Color, Value};

fn setup() -> std::sync::MutexGuard<'static, ()> {
    let vars = [("@var1", "#f00"), ("@var2", "@var1"), ("var2Resolved", "@var2")];
    set_global_extra_defaults(Some(vars.map(|(k, v)| (k.to_string(), v.to_string())).into_iter().collect()));
    common::setup(false)
}

fn map<const N: usize>(entries: [(&str, Value); N]) -> Option<StyleMap> {
    Some(entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
#[track_caller]
fn style(key: &str, expected: impl Into<Value>, value: &str) {
    assert_eq!(styling::parse(&format!("{key}: {value}")).unwrap(), map([(key, expected.into())]));
}
#[track_caller]
fn color(argb: u32, value: &str) {
    style("background", Color::from_argb(argb), value);
}

#[test]
fn parse() {
    let _lock = setup();
    for s in ["", "  ", ";", " ; ; "] {
        assert_eq!(styling::parse(s).unwrap(), None, "'{s}'");
    }
    let (white, black) = (Color::WHITE.into(), Color::BLACK.into());
    assert_eq!(styling::parse("background: #fff").unwrap(), map([("background", Color::WHITE.into())]));
    assert_eq!(styling::parse("background: #fff; foreground: #000").unwrap(), map([("background", Color::WHITE.into()), ("foreground", Color::BLACK.into())]));
    assert_eq!(styling::parse("background: #fff; foreground: #000; someWidth: 20").unwrap(), map([("background", white), ("foreground", black), ("someWidth", 20.into())]));
}

#[test]
fn parse_if_function() {
    let _lock = setup();
    color(0xff00ff00, "if(#000,#0f0,#dfd)");
    color(0xffddffdd, "if(null,#0f0,#dfd)");
    color(0xff00ff00, "if(true,#0f0,#dfd)");
    color(0xffddffdd, "if(false,#0f0,#dfd)");
    color(0xff00ff00, "if(1,#0f0,#dfd)");
    color(0xffddffdd, "if(0,#0f0,#dfd)");

    // nested
    color(0xffff6666, "if(true,lighten(#f00,20%),darken(#f00,20%))");
    color(0xff990000, "if(false,lighten(#f00,20%),darken(#f00,20%))");
    color(0xffddffdd, "if($undefinedProp,#0f0,#dfd)");
    color(0xff33ff33, "lighten(if(#000,#0f0,#dfd), 10%)");
}

#[test]
fn parse_color_functions() {
    let _lock = setup();
    // rgb, rgba, hsl, hsla
    color(0xff0c2238, "rgb(12,34,56)");
    color(0x4e0c2238, "rgba(12,34,56,78)");
    color(0xffb57869, "hsl(12,34%,56%)");
    color(0xc7b57869, "hsla(12,34%,56%,78%)");

    // lighten, darken
    color(0xffff6666, "lighten(#f00,20%)");
    color(0xff990000, "darken(#f00,20%)");

    // saturate, desaturate
    color(0xff9c3030, "saturate(#844,20%)");
    color(0xff745858, "desaturate(#844,20%)");

    // fadein, fadeout, fade
    color(0x4dff0000, "fadein(#ff000000,30%)");
    color(0x99ff0000, "fadeout(#ff0000,40%)");
    color(0x80ff0000, "fade(#ff0000,50%)");

    // spin
    color(0xffffaa00, "spin(#f00,40)");
    color(0xffff00aa, "spin(#f00,-40)");

    // changeHue, changeSaturation, changeLightness, changeAlpha
    color(0xff00ffff, "changeHue(#f00,180)");
    color(0xffbf4040, "changeSaturation(#f00,50%)");
    color(0xffff9999, "changeLightness(#f00,80%)");
    color(0x80ff0000, "changeAlpha(#f00,50%)");

    // mix
    color(0xff1ae600, "mix(#f00,#0f0,10%)");
    color(0xff40bf00, "mix(#f00,#0f0,25%)");
    color(0xff808000, "mix(#f00,#0f0)");
    color(0xffbf4000, "mix(#f00,#0f0,75%)");
    color(0xffe61a00, "mix(#f00,#0f0,90%)");

    // tint
    color(0xffff40ff, "tint(#f0f,25%)");
    color(0xffff80ff, "tint(#f0f)");
    color(0xffffbfff, "tint(#f0f,75%)");

    // shade
    color(0xffbf00bf, "shade(#f0f,25%)");
    color(0xff800080, "shade(#f0f)");
    color(0xff400040, "shade(#f0f,75%)");

    // contrast
    color(0xffffffff, "contrast(#111,#000,#fff)");
    color(0xff000000, "contrast(#eee,#000,#fff)");

    // nested
    color(0xffd1c7c7, "saturate(darken(#fff,20%),10%)");
    color(0xffcf00cf, "shade(shade(#f0f,10%),10%)");
    color(0xffba00ba, "shade(shade(shade(#f0f,10%),10%),10%)");
    color(0xff000000, "contrast(contrast(#222,#111,#eee),contrast(#eee,#000,#fff),contrast(#111,#000,#fff))");
}

#[test]
fn parse_references() {
    let _lock = setup();
    ui_manager::put("Test.background", Color::WHITE);
    assert_eq!(ui_manager::get_color("Test.background"), Some(Color::WHITE));

    color(0xffffffff, "$Test.background");
    color(0xffcccccc, "darken($Test.background,20%)");
    color(0xffd1c7c7, "saturate(darken($Test.background,20%),10%)");

    style("hideMnemonics", true, "$Component.hideMnemonics");
    style("arc", 6, "$Button.arc");
    style("dropShadowOpacity", 0.15, "$Popup.dropShadowOpacity");
    style("margin", Insets::new(2, 14, 2, 14), "$Button.margin");
    style("iconSize", Dimension::new(64, 64), "$DesktopIcon.iconSize");
    style("arrowType", "chevron", "$Component.arrowType");
}

#[test]
fn parse_variables() {
    let _lock = setup();
    let background = ui_manager::get_color("Panel.background").unwrap();
    color(background.argb(), "@background");
    color(darken(background, 0.2).argb(), "darken(@background,20%)");
    color(saturate(darken(background, 0.2), 0.1).argb(), "saturate(darken(@background,20%),10%)");
}

#[test]
fn parse_recursive_variables() {
    let _lock = setup();
    color(ui_manager::get_color("var2Resolved").unwrap().argb(), "@var2");
}

#[test]
fn component_properties() {
    let _lock = setup();
    let b = Component::new(Kind::Button);
    for s in ["background: #fff", "foreground: #fff", "border: 2,2,2,2,#f00", "font: italic 12 monospaced", "margin: 2,2,2,2", "iconTextGap: 4"] {
        styling::apply_style(b, &s.into()).unwrap();
    }
    let list = Component::new(Kind::List);
    styling::apply_style(list, &"dropMode: INSERT".into()).unwrap();
    assert_eq!(list.drop_mode(), DropMode::Insert);
}

#[test]
fn unknown_style() {
    let _lock = setup();
    let radio = Component::new(Kind::RadioButton);
    assert!(matches!(styling::apply_style(radio, &"foo: 1".into()), Err(StyleError::Unknown(_))));
    assert_eq!(styling::styleable_value(radio, "foo"), None);
}

/// Properties that are not in a new style get their old values back.
#[test]
fn old_values() {
    let _lock = setup();
    let (value, value2) = (std::cell::Cell::new(123), std::cell::Cell::new(888));
    let apply = |old: Option<StyleMap>, style: &str| {
        let mut apply = |key: &str, v: &Value| {
            let field = if key == "value" { &value } else { &value2 };
            Ok(field.replace(v.as_int().unwrap()).into())
        };
        styling::parse_and_apply(old, &style.into(), &mut apply).unwrap()
    };
    let old = apply(None, "value: 345");
    assert_eq!(old, map([("value", 123.into())]));
    assert_eq!((value.get(), value2.get()), (345, 888));

    let old = apply(old, "value2: 999");
    assert_eq!(old, map([("value2", 888.into())]));
    assert_eq!((value.get(), value2.get()), (123, 999));

    assert_eq!(apply(old, ""), None);
    assert_eq!((value.get(), value2.get()), (123, 888));
}
