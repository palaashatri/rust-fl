//! Preview of system colors (port of `FlatSystemColorsTest`).

use super::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub system_colors_panel: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let system_colors_panel = Component::panel(FlowLayout::centered());
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[fill]",
            "[grow,fill]",
        )));
        system_colors_panel.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill]",
            "[]",
        )));
        this.add_to(system_colors_panel, "cell 0 0");
        Form {
            this,
            system_colors_panel,
        }
    }
}

pub struct FlatSystemColorsTest {
    form: Form,
}

impl Deref for FlatSystemColorsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatSystemColorsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatSystemColorsTest> {
        let t = Rc::new(FlatSystemColorsTest { form: Form::new(test_panel()) });
        for color in SYSTEM_COLORS {
            t.system_colors_panel.add(Component::label(color));
            t.system_colors_panel.add_to(preview(color), "wrap");
        }
        t
    }
}

const SYSTEM_COLORS: [&str; 26] = [
    "desktop", "activeCaption", "activeCaptionText", "activeCaptionBorder", "inactiveCaption", "inactiveCaptionText",
    "inactiveCaptionBorder", "window", "windowBorder", "windowText", "menu", "menuText", "text", "textText", "textHighlight",
    "textHighlightText", "textInactiveText", "control", "controlText", "controlHighlight", "controlLtHighlight", "controlShadow",
    "controlDkShadow", "scrollbar", "info", "infoText",
];

fn preview(color_key: &'static str) -> Component {
    let p = Component::panel(MigLayout::new("ltr,insets 0", "[50,fill][]", "[fill]0"));
    let color_preview = Component::panel(FlowLayout::centered());
    color_preview.set_opaque(true);
    let color_code = Component::label("");
    p.add(color_preview);
    p.add_to(color_code, "wrap");
    let update = move || {
        let color = ui_manager::get_color(color_key);
        color_preview.set_background(color);
        color_code.set_text(&color.map_or("-".to_string(), |c| format!("#{:06x}", c.rgb_u32())));
    };
    update();
    on_update_ui(p, update);
    p
}
