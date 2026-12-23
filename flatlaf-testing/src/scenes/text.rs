use super::range::sized;
use super::*;
use flatlaf::swing::document::{Align, CharStyle};
use flatlaf::util::color::Color;
use flatlaf::util::geom::Insets;

fn field(t: &str) -> Component {
    Component::text_field(t, 0)
}
fn area(t: &str) -> Component {
    Component::text_area(t, 0, 0)
}
/// Selects text and shows a not blinking caret.
pub fn caret(c: Component, mark: usize, dot: usize) {
    prop(c, "caretBlinkRate", 0);
    c.select(mark, dot);
    c.set_caret_visible(true);
    c.set_selection_visible(true);
}
fn icon(key: &str) -> Value {
    ui_icon(key).into()
}
fn comp(c: Component) -> Value {
    Value::Object(Rc::new(c))
}

pub fn styled_text(t: Component) {
    let d = t.document().unwrap();
    let st = CharStyle::default;
    for (text, s) in [
        ("Plain ", st()),
        ("bold ", CharStyle { bold: Some(true), ..st() }),
        ("under ", CharStyle { underline: true, ..st() }),
        ("strike ", CharStyle { strike_through: true, ..st() }),
        ("red\n", CharStyle { foreground: Some(Color::rgb(255, 0, 0)), ..st() }),
        ("Second ", st()),
        ("BIG", CharStyle { size: Some(24.0), ..st() }),
        (" bg", CharStyle { background: Some(Color::rgb(255, 255, 0)), ..st() }),
        ("\nx", st()),
        ("2", CharStyle { superscript: true, ..st() }),
        (" H", st()),
        ("2", CharStyle { subscript: true, ..st() }),
        ("O", st()),
    ] {
        d.append_styled(text, s);
    }
    d.set_paragraph_style(d.len() - 1, 1, |p| p.align = Align::Center);
}

pub fn add(s: &mut Scenes) {
    let mut with = |n: &str, c: Component, f: &dyn Fn(Component)| {
        f(c);
        s.put(n, c);
    };
    let none = |_: Component| {};
    with("text-empty", field(""), &none);
    with("text-hello", field("Hello world"), &none);
    with("text-long", field("This is a much longer text field text"), &none);
    with("text-cols", Component::text_field("Columns", 15), &none);
    with("text-cols-long", Component::text_field("This is a much longer text field text", 10), &none);
    with("text-disabled", field("Disabled"), &|c| c.set_enabled(false));
    with("text-readonly", field("Read only"), &|c| c.set_editable(false));
    with("text-focused", field("Focused"), &focus);
    with("text-selection", field("Some selection"), &|c| {
        focus(c);
        caret(c, 2, 8)
    });
    with("text-caret", field("Caret"), &|c| {
        focus(c);
        caret(c, 5, 5)
    });
    for a in [0, 2, 4, 10, 11] {
        with(&format!("text-align{a}"), Component::text_field("Align", 10), &|c| c.set_prop("horizontalAlignment", a));
    }
    with("text-rtl", Component::text_field("RTL", 10), &|c| c.set_left_to_right(false));
    with("text-placeholder", field(""), &|c| prop(c, "JTextField.placeholderText", "Placeholder text is long"));
    with("text-placeholder-center", field(""), &|c| {
        c.set_prop("horizontalAlignment", 0);
        prop(c, "JTextField.placeholderText", "Place")
    });
    with("text-icons", field("Icons"), &|c| {
        prop(c, "JTextField.leadingIcon", icon("FileView.directoryIcon"));
        prop(c, "JTextField.trailingIcon", icon("FileView.fileIcon"));
    });
    with("text-icons-rtl", field("Icons"), &|c| {
        prop(c, "JTextField.leadingIcon", icon("FileView.directoryIcon"));
        c.set_left_to_right(false)
    });
    with("text-clear", field("Clear"), &|c| prop(c, "JTextField.showClearButton", true));
    with("text-comps", field("Comps"), &|c| {
        prop(c, "JTextField.leadingComponent", comp(new(Kind::Button, "A")));
        let t = new(Kind::ToggleButton, "Bc");
        t.set_selected(true);
        prop(c, "JTextField.trailingComponent", comp(t));
        prop(c, "JTextField.showClearButton", true);
    });
    with("text-padding", field("Padding"), &|c| prop(c, "JTextField.padding", Insets::new(4, 10, 2, 6)));
    with("text-round", field("Round"), &|c| prop(c, "JComponent.roundRect", true));
    for o in ["error", "warning", "success"] {
        with(&format!("text-{o}"), field("Outline"), &|c| prop(c, "JComponent.outline", o));
    }
    with("text-styled", field("Styled"), &|c| style(c, "arc:10; borderColor:#f00; borderWidth:2; background:#ff0; foreground:#00f; minimumWidth:100; showClearButton:true"));
    with("text-margin", field("Margin"), &|c| c.set_prop("margin", Insets::new(10, 10, 10, 10)));
    with("text-bg", field("Bg"), &|c| c.set_background(Some(Color::rgb(0, 255, 255))));
    with("text-noborder", field("No border"), &|c| c.set_border(None));
    let pw = |t| Component::password_field(t, 0);
    with("password", pw("password"), &none);
    with("password-reveal", pw("password"), &|c| style(c, "showRevealButton:true"));
    with("password-sel", pw("password"), &|c| {
        style(c, "showCapsLock:false");
        focus(c);
        caret(c, 2, 5)
    });
    with("formatted", Component::new(Kind::FormattedTextField), &|c| c.set_text("Formatted"));
    with("area-empty", area(""), &none);
    with("area", area("Hello\n\tTabbed text\nlast line"), &none);
    with("area-cols", Component::text_area("Rows and columns", 3, 12), &none);
    with("area-sel", area("Some\nselected\n\nlines of\ntext"), &|c| {
        focus(c);
        caret(c, 2, 18)
    });
    with("area-wrap", area("This is a longer text which needs to be wrapped at some point"), &|c| {
        c.set_prop("lineWrap", true);
        sized(c, 100, 100);
        c.set_size(100, 100);
    });
    with("area-wrapword", area("This is a longer text which needs to be wrapped at some point\nabcdefghijklmnopqrstuvwxyz"), &|c| {
        c.set_prop("lineWrap", true);
        c.set_prop("wrapStyleWord", true);
        caret(c, 4, 50);
        sized(c, 100, 120);
    });
    with("area-wrap-pref", Component::text_area("Wrap pref", 0, 5), &|c| c.set_prop("lineWrap", true));
    with("area-disabled", area("Disabled"), &|c| c.set_enabled(false));
    with("area-readonly", area("Read only"), &|c| c.set_editable(false));
    with("editor", Component::new(Kind::EditorPane), &|c| c.set_text("Editor pane\nplain text"));
    with("textpane", Component::new(Kind::TextPane), &styled_text);
    with("textpane-wrap", Component::new(Kind::TextPane), &|c| {
        styled_text(c);
        sized(c, 110, 120);
    });
    with("textpane-disabled", Component::new(Kind::TextPane), &|c| {
        styled_text(c);
        c.set_enabled(false)
    });
}
