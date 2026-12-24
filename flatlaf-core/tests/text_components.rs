//! Background of text components (port of `TestFlatTextComponents`).

mod common;

use common::rgb;
use flatlaf::defaults::ui_manager;
use flatlaf::graphics::Image;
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

/// Fonts, hidden lines and caret filter of a line styler.
#[test]
fn line_styler() {
    use flatlaf::swing::text::{model_to_view, view_to_model, LineStyler, StyledRun};
    use flatlaf::Font;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    #[derive(Default)]
    struct Styler {
        version: Cell<u64>,
        hidden: Cell<Option<usize>>,
        font: RefCell<Option<Font>>,
    }
    impl LineStyler for Styler {
        fn version(&self) -> u64 {
            self.version.get()
        }
        fn line_metrics(&self) -> (i32, i32) {
            (25, 18)
        }
        fn tab_width(&self) -> f32 {
            40.0
        }
        fn is_line_hidden(&self, line: usize) -> bool {
            self.hidden.get() == Some(line)
        }
        fn runs(&self, _: usize, text: &[char]) -> Rc<[StyledRun]> {
            // the first two chars of each line are bigger
            let font = self.font.borrow().clone().unwrap();
            let n = text.len().min(2);
            let run = |len, font| StyledRun { len, font, style: None };
            [run(n, font.derive_size(font.size2d() * 2.0)), run(text.len() - n, font)].into()
        }
        fn filter_dot(&self, dot: usize, _: usize) -> Option<usize> {
            (dot != 5).then_some(if dot == 6 { 7 } else { dot })
        }
    }

    let _lock = common::setup(false);
    let c = Component::text_area("mmmm\n\tab\nxyz", 5, 20);
    c.set_border(None);
    c.set_prop("margin", flatlaf::Insets::default());
    let styler = Rc::new(Styler::default());
    *styler.font.borrow_mut() = Some(c.font_or_default());
    c.set_line_styler(Some(styler.clone()));
    c.set_size(400, 200);
    c.validate();
    let at = |o| {
        let r = model_to_view(c, o);
        (r.x, r.y, r.height)
    };

    // metrics and widths
    let (x0, y0, h) = at(0);
    assert_eq!(h, 25);
    assert_eq!((at(5).1, at(9).1), (y0 + 25, y0 + 50));
    let (big, small) = (at(1).0 - x0, at(3).0 - at(2).0);
    assert!((big - small * 2).abs() <= 2, "{big} {small}");
    assert_eq!(at(6).0, x0 + 40, "tab stop");
    assert_eq!(view_to_model(c, x0 + 41, y0 + 30), 6);

    // hidden line
    styler.hidden.set(Some(1));
    styler.version.set(1);
    assert_eq!(at(9).1, y0 + 25);
    assert_eq!(view_to_model(c, x0, y0 + 30), 9);
    styler.hidden.set(None);
    styler.version.set(2);
    assert_eq!(at(9).1, y0 + 50);

    // the caret is moved or stays
    c.set_caret_position(1);
    c.set_caret_position(5);
    assert_eq!(c.caret_position(), 1);
    c.set_caret_position(6);
    assert_eq!(c.caret_position(), 7);

    // changed text
    c.select(0, 0);
    c.replace_selection("n\n");
    assert_eq!(at(11).1, y0 + 75);
    c.set_line_styler(None);
    assert_ne!(at(0).2, 25);
}

/// Borders around parts of the text, and lines for empty parts.
#[test]
fn outlines() {
    let _lock = common::setup(false);
    let c = Component::text_area("some text", 2, 20);
    let red = rgb(0xff0000);
    c.set_text_outlines("a", vec![(0, 4, red), (9, 9, red)]);
    c.set_text_highlights("b", vec![(5, 7, rgb(0x00ff00))]);
    assert_eq!(c.all_text_highlights(), [(0, 4, red, true), (9, 9, red, true), (5, 7, rgb(0x00ff00), false)]);
    c.set_size(200, 50);
    let image = Image::paint(200, 50, |g| c.paint(g)).unwrap();
    let is_red = |x: i32, y: i32| image.pixel(x as u32, y as u32) == Some(red);
    let at = |offset| flatlaf::swing::text::model_to_view(c, offset);
    let (start, end, line) = (at(0), at(4), at(9));
    // above the letters, because text is painted over the outline
    let y = start.y + 1;
    assert!(is_red(start.x, y) && (is_red(end.x - 1, y) || is_red(end.x, y)) && is_red((start.x + end.x) / 2, start.y));
    assert!(is_red(line.x, y) && !is_red(line.x - 3, y));
    c.set_text_outlines("a", Vec::new());
    assert_eq!(c.all_text_highlights().len(), 1);
}
