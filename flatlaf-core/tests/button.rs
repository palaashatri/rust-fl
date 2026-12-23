//! Button colors in all states (port of `TestFlatButton`).

mod common;

use std::rc::Rc;

use common::rgb;
use flatlaf::defaults::ui_manager;
use flatlaf::laf::client_properties::{COMPONENT_FOCUS_OWNER, STYLE};
use flatlaf::laf::set_global_extra_defaults;
use flatlaf::swing::{button::set_default_button, window};
use flatlaf::ui::flat::button::FlatButtonUI;
use flatlaf::ui::{Component, Kind};
use flatlaf::{Color, Value};

fn setup() -> std::sync::MutexGuard<'static, ()> {
    let defs = [
        ("Button.background", "#000001"),
        ("Button.foreground", "#000002"),
        ("Button.focusedBackground", "#000003"),
        ("Button.focusedForeground", "#000004"),
        ("Button.hoverBackground", "#000005"),
        ("Button.hoverForeground", "#000006"),
        ("Button.pressedBackground", "#000007"),
        ("Button.pressedForeground", "#000008"),
        ("Button.selectedBackground", "#000009"),
        ("Button.selectedForeground", "#00000a"),
        ("Button.disabledBackground", "#00000b"),
        ("Button.disabledText", "#00000c"),
        ("Button.disabledSelectedBackground", "#00000d"),
        ("Button.disabledSelectedForeground", "#00000e"),
        ("Button.default.background", "#000101"),
        ("Button.default.foreground", "#000102"),
        ("Button.default.focusedBackground", "#000103"),
        ("Button.default.focusedForeground", "#000104"),
        ("Button.default.hoverBackground", "#000105"),
        ("Button.default.hoverForeground", "#000106"),
        ("Button.default.pressedBackground", "#000107"),
        ("Button.default.pressedForeground", "#000108"),
        ("Button.toolbar.hoverBackground", "#000201"),
        ("Button.toolbar.hoverForeground", "#000202"),
        ("Button.toolbar.pressedBackground", "#000203"),
        ("Button.toolbar.pressedForeground", "#000204"),
        ("Button.toolbar.selectedBackground", "#000205"),
        ("Button.toolbar.selectedForeground", "#000206"),
        ("Button.toolbar.disabledSelectedBackground", "#000207"),
        ("Button.toolbar.disabledSelectedForeground", "#000208"),
    ];
    set_global_extra_defaults(Some(defs.map(|(k, v)| (k.to_string(), v.to_string())).into_iter().collect()));
    common::setup(false)
}

fn ui(key: &str) -> Option<Color> {
    ui_manager::get_color(key)
}

fn default_button(b: Component) -> Component {
    let root = Component::new(Kind::RootPane);
    window::content_pane(root).add(b);
    set_default_button(root, Some(b));
    root
}
fn remove(root: Component, b: Component) {
    window::content_pane(root).remove(b);
}

type Get = fn(&FlatButtonUI, Component) -> Option<Color>;
const BACKGROUND: Get = |ui, c| ui.background(c).map(|c| c.color);
const FOREGROUND: Get = |ui, c| ui.foreground(c);

/// Checks colors of enabled, disabled, focused, hover and pressed button. The latter three are not checked if `None`.
#[track_caller]
fn check(b: Component, get: Get, [enabled, disabled, focused, hover, pressed]: [Option<Color>; 5]) {
    let ui = b.ui().unwrap();
    let ui = (&*ui as &dyn std::any::Any).downcast_ref::<FlatButtonUI>().unwrap();
    assert_eq!(get(ui, b), enabled, "enabled");

    b.set_enabled(false);
    assert_eq!(get(ui, b), disabled, "disabled");
    b.set_enabled(true);

    if focused.is_some() {
        let owner: Rc<dyn Fn(Component) -> bool> = Rc::new(|_| true);
        b.put_client_property(COMPONENT_FOCUS_OWNER, Value::Object(Rc::new(owner)));
        assert_eq!(get(ui, b), focused, "focused");
        b.put_client_property(COMPONENT_FOCUS_OWNER, Value::Null);
    }
    if hover.is_some() {
        b.set_rollover(true);
        assert_eq!(get(ui, b), hover, "hover");
        b.set_rollover(false);
    }
    if pressed.is_some() {
        b.set_pressed(true);
        assert_eq!(get(ui, b), pressed, "pressed");
        b.set_pressed(false);
    }
}

#[test]
fn background() {
    let _lock = setup();
    let b = Component::new(Kind::Button);

    check(b, BACKGROUND, [ui("Button.background"), ui("Button.disabledBackground"), ui("Button.focusedBackground"), ui("Button.hoverBackground"), ui("Button.pressedBackground")]);

    // selected
    b.set_selected(true);
    check(b, BACKGROUND, [ui("Button.selectedBackground"), ui("Button.disabledSelectedBackground"), None, None, ui("Button.pressedBackground")]);
    b.set_selected(false);

    // default
    let root = default_button(b);
    check(b, BACKGROUND, [ui("Button.default.background"), ui("Button.disabledBackground"), ui("Button.default.focusedBackground"), ui("Button.default.hoverBackground"), ui("Button.default.pressedBackground")]);
    remove(root, b);
}

#[test]
fn foreground() {
    let _lock = setup();
    let b = Component::new(Kind::Button);

    check(b, FOREGROUND, [ui("Button.foreground"), ui("Button.disabledText"), ui("Button.focusedForeground"), ui("Button.hoverForeground"), ui("Button.pressedForeground")]);

    // selected
    b.set_selected(true);
    check(b, FOREGROUND, [ui("Button.selectedForeground"), ui("Button.disabledSelectedForeground").or(ui("Button.disabledText")), None, None, ui("Button.pressedForeground")]);
    b.set_selected(false);

    // default
    let root = default_button(b);
    check(b, FOREGROUND, [ui("Button.default.foreground"), ui("Button.disabledText"), ui("Button.default.focusedForeground"), ui("Button.default.hoverForeground"), ui("Button.default.pressedForeground")]);
    remove(root, b);
}

#[test]
fn background_explicit() {
    let _lock = setup();
    let b = Component::new(Kind::Button);

    let c = Some(rgb(0x020001));
    b.set_background(c);

    check(b, BACKGROUND, [c, ui("Button.disabledBackground"), None, ui("Button.hoverBackground"), ui("Button.pressedBackground")]);

    // selected
    b.set_selected(true);
    check(b, BACKGROUND, [ui("Button.selectedBackground"), ui("Button.disabledSelectedBackground"), None, None, ui("Button.pressedBackground")]);
    b.set_selected(false);

    // default
    let root = default_button(b);
    check(b, BACKGROUND, [c, ui("Button.disabledBackground"), None, ui("Button.default.hoverBackground"), ui("Button.default.pressedBackground")]);
    remove(root, b);
}

#[test]
fn foreground_explicit() {
    let _lock = setup();
    let b = Component::new(Kind::Button);

    let c = Some(rgb(0x020001));
    b.set_foreground(c);

    check(b, FOREGROUND, [c, ui("Button.disabledText"), None, ui("Button.hoverForeground"), ui("Button.pressedForeground")]);

    // selected
    b.set_selected(true);
    check(b, FOREGROUND, [c, ui("Button.disabledSelectedForeground").or(ui("Button.disabledText")), None, None, ui("Button.pressedForeground")]);
    b.set_selected(false);

    // default
    let root = default_button(b);
    check(b, FOREGROUND, [c, ui("Button.disabledText"), None, ui("Button.default.hoverForeground"), ui("Button.default.pressedForeground")]);
    remove(root, b);
}

#[test]
fn background_styled() {
    let _lock = setup();
    let b = Component::new(Kind::Button);

    b.put_client_property(STYLE, "background: #020001; disabledBackground: #020002; focusedBackground: #020003; hoverBackground: #020004; pressedBackground: #020005; selectedBackground: #020006; disabledSelectedBackground: #020007;");

    check(b, BACKGROUND, [Some(rgb(0x020001)), Some(rgb(0x020002)), Some(rgb(0x020003)), Some(rgb(0x020004)), Some(rgb(0x020005))]);

    // selected
    b.set_selected(true);
    check(b, BACKGROUND, [Some(rgb(0x020006)), Some(rgb(0x020007)), None, None, Some(rgb(0x020005))]);
    b.set_selected(false);


    let c = Some(rgb(0x0a0001));
    b.set_background(c);
    check(b, BACKGROUND, [c, Some(rgb(0x020002)), c, Some(rgb(0x020004)), Some(rgb(0x020005))]);
    b.set_selected(true);
    check(b, BACKGROUND, [Some(rgb(0x020006)), Some(rgb(0x020007)), None, None, Some(rgb(0x020005))]);
    b.set_selected(false);


    let b = Component::new(Kind::Button);
    b.put_client_property(STYLE, "default.background: #020101; disabledBackground: #020102; default.focusedBackground: #020103; default.hoverBackground: #020104; default.pressedBackground: #020105;");

    // default
    let root = default_button(b);
    check(b, BACKGROUND, [Some(rgb(0x020101)), Some(rgb(0x020102)), Some(rgb(0x020103)), Some(rgb(0x020104)), Some(rgb(0x020105))]);
    remove(root, b);
}

#[test]
fn foreground_styled() {
    let _lock = setup();
    let b = Component::new(Kind::Button);

    b.put_client_property(STYLE, "foreground: #020001; disabledText: #020002; focusedForeground: #020003; hoverForeground: #020004; pressedForeground: #020005; selectedForeground: #020006; disabledSelectedForeground: #020007;");

    check(b, FOREGROUND, [Some(rgb(0x020001)), Some(rgb(0x020002)), Some(rgb(0x020003)), Some(rgb(0x020004)), Some(rgb(0x020005))]);

    // selected
    b.set_selected(true);
    check(b, FOREGROUND, [Some(rgb(0x020006)), Some(rgb(0x020007)), None, None, Some(rgb(0x020005))]);
    b.set_selected(false);


    let c = Some(rgb(0x0a0001));
    b.set_foreground(c);
    check(b, FOREGROUND, [c, Some(rgb(0x020002)), c, Some(rgb(0x020004)), Some(rgb(0x020005))]);
    b.set_selected(true);
    check(b, FOREGROUND, [c, Some(rgb(0x020007)), None, None, Some(rgb(0x020005))]);
    b.set_selected(false);


    let b = Component::new(Kind::Button);
    b.put_client_property(STYLE, "default.foreground: #020101; disabledText: #020102; default.focusedForeground: #020103; default.hoverForeground: #020104; default.pressedForeground: #020105;");

    // default
    let root = default_button(b);
    check(b, FOREGROUND, [Some(rgb(0x020101)), Some(rgb(0x020102)), Some(rgb(0x020103)), Some(rgb(0x020104)), Some(rgb(0x020105))]);
    remove(root, b);
}

#[test]
fn background_styled_without_state_colors() {
    let _lock = setup();
    // issue #1096: styled background must not be replaced by focused background from UI defaults
    let b = Component::new(Kind::Button);
    b.put_client_property(STYLE, "background: #020001");
    let c = Some(rgb(0x020001));

    check(b, BACKGROUND, [c, ui("Button.disabledBackground"), c, ui("Button.hoverBackground"), ui("Button.pressedBackground")]);

    // selected
    b.set_selected(true);
    check(b, BACKGROUND, [ui("Button.selectedBackground"), ui("Button.disabledSelectedBackground"), None, None, ui("Button.pressedBackground")]);
    b.set_selected(false);

    // default
    let root = default_button(b);
    check(b, BACKGROUND, [c, ui("Button.disabledBackground"), c, ui("Button.default.hoverBackground"), ui("Button.default.pressedBackground")]);

    // default with styled default focused background
    b.put_client_property(STYLE, "background: #020001; default.focusedBackground: #020002");
    check(b, BACKGROUND, [c, ui("Button.disabledBackground"), Some(rgb(0x020002)), ui("Button.default.hoverBackground"), ui("Button.default.pressedBackground")]);
    remove(root, b);

    // remove style
    b.put_client_property(STYLE, Value::Null);
    check(b, BACKGROUND, [ui("Button.background"), ui("Button.disabledBackground"), ui("Button.focusedBackground"), ui("Button.hoverBackground"), ui("Button.pressedBackground")]);
}

#[test]
fn foreground_styled_without_state_colors() {
    let _lock = setup();
    // issue #1096: styled foreground must not be replaced by focused/selected foreground from UI defaults
    let b = Component::new(Kind::Button);
    b.put_client_property(STYLE, "foreground: #020001");
    let c = Some(rgb(0x020001));

    check(b, FOREGROUND, [c, ui("Button.disabledText"), c, ui("Button.hoverForeground"), ui("Button.pressedForeground")]);

    // selected
    b.set_selected(true);
    check(b, FOREGROUND, [c, ui("Button.disabledSelectedForeground").or(ui("Button.disabledText")), None, None, ui("Button.pressedForeground")]);
    b.set_selected(false);

    // default
    let root = default_button(b);
    check(b, FOREGROUND, [c, ui("Button.disabledText"), c, ui("Button.default.hoverForeground"), ui("Button.default.pressedForeground")]);

    // default with styled default focused foreground
    b.put_client_property(STYLE, "foreground: #020001; default.focusedForeground: #020002");
    check(b, FOREGROUND, [c, ui("Button.disabledText"), Some(rgb(0x020002)), ui("Button.default.hoverForeground"), ui("Button.default.pressedForeground")]);
    remove(root, b);

    // remove style
    b.put_client_property(STYLE, Value::Null);
    check(b, FOREGROUND, [ui("Button.foreground"), ui("Button.disabledText"), ui("Button.focusedForeground"), ui("Button.hoverForeground"), ui("Button.pressedForeground")]);
}

#[test]
fn borderless_styled() {
    let _lock = setup();
    // issue #1096
    let bg = Some(rgb(0x030001));
    let fg = Some(rgb(0x030002));
    let b = Component::new(Kind::Button);
    b.put_client_property(STYLE, "buttonType: borderless; background: #030001; foreground: #030002");

    check(b, BACKGROUND, [bg, None, bg, ui("Button.toolbar.hoverBackground"), ui("Button.toolbar.pressedBackground")]);
    check(b, FOREGROUND, [fg, ui("Button.disabledText"), fg, ui("Button.toolbar.hoverForeground"), ui("Button.toolbar.pressedForeground")]);
}

#[test]
fn toggle_button_selected_foreground_styled() {
    let _lock = setup();
    // issue #1017
    let b = Component::new(Kind::ToggleButton);
    b.put_client_property(STYLE, "foreground: #030001; selectedForeground: #030002");

    b.set_selected(true);
    check(b, FOREGROUND, [Some(rgb(0x030002)), ui("ToggleButton.disabledSelectedForeground").or(ui("ToggleButton.disabledText")), None, None, ui("ToggleButton.pressedForeground")]);

    // explicitly set foreground has higher priority than styled selected foreground
    let c = Some(rgb(0x0a0001));
    b.set_foreground(c);
    check(b, FOREGROUND, [c, ui("ToggleButton.disabledSelectedForeground").or(ui("ToggleButton.disabledText")), None, None, ui("ToggleButton.pressedForeground")]);
}

#[test]
fn explicit_colors_restored_by_style_change() {
    let _lock = setup();
    // explicitly set colors that are restored when a style is replaced
    // must still win over styled state colors
    let c = Some(rgb(0x0a0001));
    let b = Component::new(Kind::Button);
    b.set_background(c);
    b.set_foreground(c);

    b.put_client_property(STYLE, "background: #020001; foreground: #020001; focusedBackground: #020003; focusedForeground: #020003; selectedForeground: #020006;");
    b.put_client_property(STYLE, "focusedBackground: #020003; focusedForeground: #020003; selectedForeground: #020006;");

    check(b, BACKGROUND, [c, ui("Button.disabledBackground"), c, ui("Button.hoverBackground"), ui("Button.pressedBackground")]);
    check(b, FOREGROUND, [c, ui("Button.disabledText"), c, ui("Button.hoverForeground"), ui("Button.pressedForeground")]);

    // selected
    b.set_selected(true);
    check(b, FOREGROUND, [c, ui("Button.disabledSelectedForeground").or(ui("Button.disabledText")), None, None, ui("Button.pressedForeground")]);
    b.set_selected(false);
}
