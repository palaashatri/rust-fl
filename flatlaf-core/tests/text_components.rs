//! Background of text components (port of `TestFlatTextComponents`).

mod common;

use common::rgb;
use flatlaf::defaults::ui_manager;
use flatlaf::laf::client_properties::STYLE;
use flatlaf::ui::{Component, Kind};
use flatlaf::Value;

#[test]
fn update_background() {
    let _lock = common::setup(false);
    for (kind, prefix) in [
        (Kind::EditorPane, "EditorPane"),
        (Kind::FormattedTextField, "FormattedTextField"),
        (Kind::PasswordField, "PasswordField"),
        (Kind::TextArea, "TextArea"),
        (Kind::TextField, "TextField"),
        (Kind::TextPane, "TextPane"),
    ] {
        ui_manager::put(&format!("{prefix}.background"), rgb(0xff0000));
        ui_manager::put(&format!("{prefix}.inactiveBackground"), rgb(0x00ff00));
        ui_manager::put(&format!("{prefix}.disabledBackground"), rgb(0x0000ff));

        let c = Component::new(kind);
        let check = |expected: u32, state: &str| assert_eq!(c.background(), Some(rgb(expected)), "{prefix} {state}");
        let toggle = |inactive: u32, disabled: u32| {
            check(0xff0000, "initial");
            c.set_editable(false);
            check(inactive, "not editable");
            c.set_enabled(false);
            check(disabled, "disabled");
            c.set_editable(true);
            check(disabled, "disabled and editable");
            c.set_enabled(true);
            check(0xff0000, "enabled");
        };

        // without styling
        toggle(0x00ff00, 0x0000ff);

        // with styling
        let style1 = "inactiveBackground: #00ee00; disabledBackground: #0000ee";
        let style2 = "inactiveBackground: #00dd00; disabledBackground: #0000dd";
        c.put_client_property(STYLE, style1);
        toggle(0x00ee00, 0x0000ee);
        c.put_client_property(STYLE, Value::Null);
        check(0xff0000, "style removed");

        c.set_editable(false);
        c.put_client_property(STYLE, style1);
        check(0x00ee00, "not editable, styled");
        c.put_client_property(STYLE, Value::Null);
        check(0x00ff00, "not editable, style removed");

        c.set_enabled(false);
        c.put_client_property(STYLE, style1);
        check(0x0000ee, "disabled, styled");

        // change from style1 to style2
        c.put_client_property(STYLE, style2);
        check(0x0000dd, "disabled, style 2");
        c.set_enabled(true);
        check(0x00dd00, "not editable, style 2");

        // remove style
        c.put_client_property(STYLE, Value::Null);
        check(0x00ff00, "style 2 removed");
    }
}

/// Editor and text panes follow the viewport width, but do not get smaller than their minimum width.
#[test]
fn scrollable_width() {
    let _lock = common::setup(false);
    for kind in [Kind::TextPane, Kind::EditorPane] {
        let c = Component::new(kind);
        c.set_text("hello world of wrapping text wordlonglong x\nab");
        let min = c.minimum_size().width;
        let sp = Component::scroll_pane(c);
        let width = |w: i32| {
            sp.set_size(w, 400);
            sp.validate();
            c.width()
        };
        assert!(min > 80, "{kind:?} {min}");
        assert_eq!(width(80), min, "{kind:?}");
        assert_eq!(width(400), sp.viewport().unwrap().width(), "{kind:?}");
    }
}

#[test]
fn input_methods() {
    use flatlaf::swing::text::{commit_composed_text, composed_text, set_composed_text};
    let _lock = common::setup(false);
    let c = Component::text_field("abc", 10);
    let doc = c.document().unwrap();
    doc.set_undo_enabled(true);
    c.set_size(200, 30);

    let seen = std::rc::Rc::new(std::cell::RefCell::new(None));
    let seen2 = seen.clone();
    c.on_text_change(move |c| *seen2.borrow_mut() = composed_text(c));

    // the selection is replaced
    c.select(1, 2);
    set_composed_text(c, "ni", Some((2, 2)));
    assert_eq!((c.text(), composed_text(c), c.caret_position()), ("anic".into(), Some("ni".into()), 3));
    set_composed_text(c, "ni hao", Some((0, 2)));
    assert_eq!(seen.borrow().as_deref(), Some("ni hao"));
    assert_eq!((c.text(), c.caret_position()), ("ani haoc".into(), 3));
    let paint = || flatlaf::graphics::Image::paint(200, 30, |g| c.paint(g)).unwrap().encode_png().unwrap();
    let composed = paint();
    set_composed_text(c, "ni hao", Some((6, 6)));
    assert_ne!(paint(), composed, "converted part is emphasized");

    // commit
    set_composed_text(c, "", None);
    assert_eq!((c.text(), composed_text(c)), ("ac".into(), None));
    c.replace_selection("\u{4f60}\u{597d}");
    assert_eq!((c.text(), c.caret_position()), ("a\u{4f60}\u{597d}c".into(), 3));
    // composed text is not part of the history
    doc.undo();
    assert_eq!(c.text(), "ac");
    doc.undo();
    assert_eq!(c.text(), "abc");

    // the application changes the text
    set_composed_text(c, "x", None);
    c.set_text("new");
    assert_eq!(composed_text(c), None);
    set_composed_text(c, "", None);
    assert_eq!(c.text(), "new");

    // the text is kept if the component loses the focus
    c.set_caret_position(3);
    set_composed_text(c, "er", None);
    commit_composed_text(c);
    assert_eq!((c.text(), composed_text(c)), ("newer".into(), None));

    c.set_editable(false);
    set_composed_text(c, "x", None);
    assert_eq!(c.text(), "newer");
}
