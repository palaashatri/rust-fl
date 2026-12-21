use super::*;
use flatlaf::swing::constants::*;
use flatlaf::ui::border::FlatLineBorder;
use flatlaf::util::color::Color;
use flatlaf::util::geom::{Dimension, Insets};

pub fn add(s: &mut Scenes) {
    use Kind::*;
    let btn = |s: &mut Scenes, name: &str, text: &str, f: &dyn Fn(Component)| {
        let b = new(Button, text);
        f(b);
        s.put(name, b);
    };
    btn(s, "button", "Button", &|_| {});
    btn(s, "button-disabled", "Disabled", &|b| b.set_enabled(false));
    btn(s, "button-rollover", "Rollover", &|b| b.set_rollover(true));
    btn(s, "button-pressed", "Pressed", &|b| {
        b.set_armed(true);
        b.set_pressed(true);
    });
    btn(s, "button-ok", "OK", &|_| {});
    btn(s, "button-dots", "...", &|_| {});
    let dir = || ui_icon("FileView.directoryIcon");
    btn(s, "button-icon", "", &|b| b.set_icon(ui_icon("FileView.fileIcon")));
    btn(s, "button-icontext", "Text", &|b| b.set_icon(dir()));
    btn(s, "button-icontext-disabled", "Text", &|b| {
        b.set_icon(dir());
        b.set_enabled(false);
    });
    btn(s, "button-below", "Below", &|b| {
        b.set_icon(dir());
        b.set_prop("horizontalTextPosition", CENTER);
        b.set_prop("verticalTextPosition", BOTTOM);
    });
    btn(s, "button-help", "", &|b| prop(b, "JButton.buttonType", "help"));
    for t in ["square", "roundRect", "borderless", "toolBarButton"] {
        btn(s, &format!("button-type-{t}"), "Type", &|b| prop(b, "JButton.buttonType", t));
    }
    for t in ["borderless", "toolBarButton"] {
        btn(s, &format!("button-type-{t}-hover"), "Hover", &|b| {
            b.set_rollover(true);
            prop(b, "JButton.buttonType", t);
        });
    }
    btn(s, "button-squareSize", "Sq", &|b| prop(b, "JButton.squareSize", true));
    for t in ["error", "warning", "success"] {
        btn(s, &format!("button-outline-{t}"), "Outline", &|b| prop(b, "JComponent.outline", t));
    }
    btn(s, "button-outline-color", "Outline", &|b| prop(b, "JComponent.outline", Color::rgb(255, 0, 255)));
    btn(s, "button-styled", "Styled", &|b| style(b, "arc:999; borderColor:#f00; background:#ff0; foreground:#00f; borderWidth:3; margin:4,20,4,20"));
    btn(s, "button-bg", "Bg", &|b| {
        b.set_background(Some(Color::rgb(0, 255, 255)));
        b.set_foreground(Some(Color::rgb(255, 0, 0)));
    });
    btn(s, "button-rtl", "RTL", &|b| {
        b.set_icon(dir());
        b.set_left_to_right(false);
    });
    btn(s, "button-h2", "Large", &|b| style_class(b, "h2"));

    let tgl = |s: &mut Scenes, name: &str, text: &str, sel: bool, f: &dyn Fn(Component)| {
        let b = new(ToggleButton, text);
        b.set_selected(sel);
        f(b);
        s.put(name, b);
    };
    tgl(s, "toggle", "Toggle", false, &|_| {});
    tgl(s, "toggle-selected", "Selected", true, &|_| {});
    tgl(s, "toggle-selected-disabled", "Dis sel", true, &|b| b.set_enabled(false));
    tgl(s, "toggle-tab-selected", "Tab", true, &|b| prop(b, "JButton.buttonType", "tab"));
    tgl(s, "toggle-tab-hover", "Tab", false, &|b| {
        b.set_rollover(true);
        prop(b, "JButton.buttonType", "tab");
    });
    for k in [CheckBox, RadioButton] {
        for sel in [false, true] {
            for (i, st) in ["", "-disabled", "-hover", "-pressed"].iter().enumerate() {
                let b = new(k, if k == CheckBox { "Check" } else { "Radio" });
                b.set_selected(sel);
                match i {
                    1 => b.set_enabled(false),
                    2 => b.set_rollover(true),
                    3 => {
                        b.set_armed(true);
                        b.set_pressed(true);
                    }
                    _ => {}
                }
                s.put(&format!("{}{}{st}", if k == CheckBox { "checkbox" } else { "radio" }, if sel { "-sel" } else { "" }), b);
            }
        }
    }
    let b = new(CheckBox, "Indet");
    prop(b, "JButton.selectedState", "indeterminate");
    s.put("checkbox-indet", b);
    let b = new(CheckBox, "Styled");
    b.set_selected(true);
    style(b, "icon.checkmarkColor:#f00; icon.selectedBackground:#ff0; icon.focusWidth:3");
    s.put("checkbox-styled", b);

    s.put("label", new(Label, "Label"));
    let l = new(Label, "Disabled");
    l.set_enabled(false);
    s.put("label-disabled", l);
    let l = new(Label, "Icon");
    l.set_icon(dir());
    s.put("label-icon", l);
    let l = new(Label, "Arc bg");
    l.set_opaque(false);
    l.set_background(Some(Color::rgb(255, 200, 0)));
    l.set_border(Some(Rc::new(FlatLineBorder::new(Insets::new(2, 8, 2, 8), Some(Color::rgb(255, 0, 0)), 1.0, 16))));
    s.put("label-lineborder", l);
    for h in ["h00", "h0", "h1", "h2", "h3", "h4", "large", "medium", "small", "mini", "monospaced", "light", "semibold"] {
        let l = new(Label, "Typography");
        style_class(l, h);
        s.put(&format!("label-{h}"), l);
    }
    let p = Component::new(Panel);
    style(p, "arc:20; background:#8cf");
    p.set_preferred_size(Some(Dimension::new(60, 40)));
    s.put("panel-arc", p);
}
