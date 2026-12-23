use std::cell::Cell;

use flatlaf::ui::timer;
use flatlaf::util::hsl::{from_rgb, to_rgb};
use flatlaf_extras::ColorFilter;

use crate::prelude::*;

#[derive(Clone)]
pub struct Form {
    pub this: Component,
    pub label4: Component,
    pub label1: Component,
    pub tri_state_check_box1: FlatTriStateCheckBox,
    pub tri_state_label1: Component,
    pub label2: Component,
    pub svg_icons_panel: Component,
    pub label3: Component,
    pub separator1: Component,
    pub label5: Component,
    pub label6: Component,
    pub rainbow_icon: Component,
    pub label7: Component,
    pub red_toggle_button: Component,
    pub brighter_toggle_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label4 = Component::label("");
        let label1 = Component::label("");
        let tri_state_check_box1 = FlatTriStateCheckBox::new("");
        let tri_state_label1 = Component::label("");
        let label2 = Component::label("");
        let svg_icons_panel = Component::panel(FlowLayout::centered());
        let label3 = Component::label("");
        let separator1 = Component::separator(HORIZONTAL);
        let label5 = Component::label("");
        let label6 = Component::label("");
        let rainbow_icon = Component::label("");
        let label7 = Component::label("");
        let red_toggle_button = Component::toggle_button("");
        let brighter_toggle_button = Component::toggle_button("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[][][left]",
            "[]para[][][][][][][]",
        )));
        label4.set_text("Note: Components on this page require the flatlaf-extras library.");
        this.add_to(label4, "cell 0 0 3 1");
        label1.set_text("TriStateCheckBox:");
        this.add_to(label1, "cell 0 1");
        tri_state_check_box1.set_text("Three States");
        this.add_to(*tri_state_check_box1, "cell 1 1");
        tri_state_label1.set_text("text");
        tri_state_label1.set_enabled(false);
        this.add_to(tri_state_label1, "cell 2 1,gapx 30");
        label2.set_text("SVG Icons:");
        this.add_to(label2, "cell 0 2");
        svg_icons_panel.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill]",
            "[grow,center]",
        )));
        this.add_to(svg_icons_panel, "cell 1 2 2 1");
        label3.set_text("The icons may change colors when switching to another theme.");
        this.add_to(label3, "cell 1 3 2 1");
        this.add_to(separator1, "cell 1 4 2 1,growx");
        label5.set_text("Color filters can be also applied to icons. Globally or for each instance.");
        this.add_to(label5, "cell 1 5 2 1");
        label6.set_text("Rainbow color filter");
        this.add_to(label6, "cell 1 6 2 1");
        this.add_to(rainbow_icon, "cell 1 6 2 1");
        label7.set_text("Global icon color filter");
        this.add_to(label7, "cell 1 7 2 1");
        red_toggle_button.set_text("Toggle RED");
        this.add_to(red_toggle_button, "cell 1 7 2 1");
        brighter_toggle_button.set_text("Toggle brighter");
        this.add_to(brighter_toggle_button, "cell 1 7 2 1");
        Form {
            this,
            label4,
            label1,
            tri_state_check_box1,
            tri_state_label1,
            label2,
            svg_icons_panel,
            label3,
            separator1,
            label5,
            label6,
            rainbow_icon,
            label7,
            red_toggle_button,
            brighter_toggle_button,
        }
    }
}

pub struct ExtrasPanel {
    form: Form,
}

impl Deref for ExtrasPanel {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl ExtrasPanel {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [tri_state_check_box1] => tri_state_check_box1_changed);
        connect!(self, on_action, [red_toggle_button] => red_changed);
        connect!(self, on_action, [brighter_toggle_button] => brighter_changed);
    }
}

/// Resources folder of the SVG icons.
const SVG: &str = "com/formdev/flatlaf/demo/extras/svg/";

/// Shows features of the `flatlaf-extras` library.
impl ExtrasPanel {
    pub fn new() -> Rc<ExtrasPanel> {
        let t = Rc::new(ExtrasPanel { form: Form::new(Component::panel(FlowLayout::centered())) });
        t.connect();
        t.tri_state_check_box1_changed();
        for name in [
            "actions/copy.svg",
            "actions/colors.svg",
            "actions/execute.svg",
            "actions/suspend.svg",
            "actions/intentionBulb.svg",
            "actions/quickfixOffBulb.svg",
            "objects/abstractClass.svg",
            "objects/abstractMethod.svg",
            "objects/annotationtype.svg",
            "objects/annotationtype.svg",
            "objects/css.svg",
            "objects/javaScript.svg",
            "objects/xhtml.svg",
            "errorDialog.svg",
            "informationDialog.svg",
            "warningDialog.svg",
        ] {
            let l = Component::label("");
            l.set_icon(svg_icon(&format!("{SVG}{name}")));
            t.svg_icons_panel.add(l);
        }
        t.init_rainbow_icon();
        t
    }

    fn init_rainbow_icon(&self) {
        let icon = FlatSVGIcon::new(&format!("{SVG}informationDialog.svg"));
        let counter = Cell::new(0);
        icon.set_color_filter(Some(Rc::new(ColorFilter::with_mapper(move |_| {
            counter.set((counter.get() + 1) % 255);
            to_rgb(counter.get() as f32 / 255.0 * 360.0, 100.0, 50.0, 1.0)
        }))));
        self.rainbow_icon.set_icon(Some(Rc::new(icon)));

        // repaint icon while this panel is showing
        let label = self.rainbow_icon;
        let id = timer::start(30, Some(30), move || {
            if label.is_alive() && label.is_showing() {
                label.repaint();
            }
        });
        self.this.on_dispose(move || timer::stop(id));
    }

    fn tri_state_check_box1_changed(&self) {
        self.tri_state_label1.set_text(match self.tri_state_check_box1.state() {
            State::Unselected => "UNSELECTED",
            State::Indeterminate => "INDETERMINATE",
            State::Selected => "SELECTED",
        });
    }

    fn red_changed(&self) {
        self.brighter_toggle_button.set_selected(false);
        let mapper: Option<Rc<dyn Fn(Color) -> Color>> = self.red_toggle_button.is_selected().then(|| {
            let red = from_rgb(Color::RED);
            Rc::new(move |c| to_rgb(red[0], 70.0, from_rgb(c)[2], 1.0)) as _
        });
        self.set_mapper(mapper);
    }

    fn brighter_changed(&self) {
        self.red_toggle_button.set_selected(false);
        let mapper: Option<Rc<dyn Fn(Color) -> Color>> = self.brighter_toggle_button.is_selected().then(|| Rc::new(|c| brighter(brighter(c))) as _);
        self.set_mapper(mapper);
    }

    fn set_mapper(&self, mapper: Option<Rc<dyn Fn(Color) -> Color>>) {
        ColorFilter::global().set_mapper(mapper);
        if let Some(w) = self.this.window() {
            w.repaint();
        }
    }
}

/// `Color.brighter()`
fn brighter(c: Color) -> Color {
    let a = c.alpha();
    let [r, g, b] = [c.red(), c.green(), c.blue()];
    if [r, g, b] == [0, 0, 0] {
        return Color::from_ints(3, 3, 3, a);
    }
    let f = |v: i32| if v > 0 { ((f64::from(v.max(3)) / 0.7) as i32).min(255) } else { 0 };
    Color::from_ints(f(r), f(g), f(b), a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brighter_color() {
        assert_eq!(brighter(Color::rgb(100, 0, 1)), Color::rgb(142, 0, 4));
        assert_eq!(brighter(Color::BLACK), Color::rgb(3, 3, 3));
        assert_eq!(brighter(Color::WHITE), Color::WHITE);
    }
}
