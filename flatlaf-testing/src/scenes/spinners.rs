use super::range::sized;
use super::*;
use flatlaf::swing::spinner::*;

fn number(v: i32) -> Component {
    Component::spinner(Rc::new(NumberModel::int(v, None, None, 1)))
}

pub fn add(s: &mut Scenes) {
    s.put("spinner", number(123));
    s.put("spinner-minmax", Component::spinner(Rc::new(NumberModel::int(5, Some(0), Some(100000), 5))));
    s.put("spinner-float", Component::spinner(Rc::new(NumberModel::float(1234.5678, None, None, 0.1))));
    s.put("spinner-list", Component::spinner(Rc::new(ListModel::new(["Monday", "Tuesday"]))));
    for x in ["disabled", "focused", "rtl", "error", "round", "styled", "none", "mac", "mac-rtl", "mac-disabled", "wide", "bg", "minwidth"] {
        let c = number(42);
        match x {
            "disabled" => c.set_enabled(false),
            "focused" => focus(c),
            "rtl" => c.set_left_to_right(false),
            "error" => prop(c, "JComponent.outline", "error"),
            "round" => prop(c, "JComponent.roundRect", true),
            "styled" => style(c, "padding:4,10,4,10; arc:10; borderColor:#f00; buttonBackground:#ff0; buttonArrowColor:#00f; background:#efe; foreground:#090; arrowType:triangle; buttonSeparatorColor:#0f0; buttonSeparatorWidth:3"),
            "none" => style(c, "buttonStyle:none"),
            "mac" => style(c, "buttonStyle:mac"),
            "mac-rtl" => {
                style(c, "buttonStyle:mac");
                c.set_left_to_right(false);
            }
            "mac-disabled" => {
                style(c, "buttonStyle:mac");
                c.set_enabled(false);
            }
            "wide" => {
                sized(c, 150, 40);
            }
            "bg" => c.set_background(flatlaf::util::color::Color::rgb(255, 255, 0).into()),
            _ => prop(c, "JComponent.minimumWidth", 120),
        }
        s.put(&format!("spinner-{x}"), c);
    }
}
