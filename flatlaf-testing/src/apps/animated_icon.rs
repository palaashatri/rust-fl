//! Animated icons (port of `FlatAnimatedIconTest`).

use super::prelude::*;
use flatlaf::icons::{Animated, AnimatedIcon, FlatAnimatedIcon};
use flatlaf::util::color_functions;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub radio_button1: Component,
    pub radio_button2: Component,
    pub radio_button3: Component,
    pub check_box1: Component,
    pub check_box2: Component,
    pub duration_label: Component,
    pub duration_field: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let radio_button1 = Component::radio_button("");
        let radio_button2 = Component::radio_button("");
        let radio_button3 = Component::radio_button("");
        let check_box1 = Component::check_box("");
        let check_box2 = Component::check_box("");
        let duration_label = Component::label("");
        let duration_field = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[]para[fill]",
            "[][][]para[][][grow][]",
        )));
        radio_button1.set_text("radio 1");
        radio_button1.set_selected(true);
        this.add_to(radio_button1, "cell 0 0");
        radio_button2.set_text("radio 2");
        this.add_to(radio_button2, "cell 0 1");
        radio_button3.set_text("radio 3");
        this.add_to(radio_button3, "cell 0 2");
        check_box1.set_text("switch");
        this.add_to(check_box1, "cell 0 3");
        check_box2.set_text("minimal");
        this.add_to(check_box2, "cell 0 4");
        duration_label.set_text("Duration:");
        this.add_to(duration_label, "cell 0 6 2 1");
        duration_field.set_spinner_model(Rc::new(SpinnerNumberModel::int(200, Some(100), None, 50)));
        this.add_to(duration_field, "cell 0 6 2 1");
        let button_group1 = ButtonGroup::new();
        button_group1.add(radio_button1);
        button_group1.add(radio_button2);
        button_group1.add(radio_button3);
        Form {
            this,
            radio_button1,
            radio_button2,
            radio_button3,
            check_box1,
            check_box2,
            duration_label,
            duration_field,
        }
    }
}

pub struct FlatAnimatedIconTest {
    form: Form,
}

impl Deref for FlatAnimatedIconTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatAnimatedIconTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatAnimatedIconTest> {
        let t = Rc::new(FlatAnimatedIconTest { form: Form::new(test_panel()) });
        let duration = t.duration_field;
        for c in [t.radio_button1, t.radio_button2, t.radio_button3] {
            c.set_icon(Some(Rc::new(FlatAnimatedIcon::new(AnimatedRadioButtonIcon(duration), None))));
        }
        t.check_box1.set_icon(Some(Rc::new(FlatAnimatedIcon::new(AnimatedSwitchIcon(duration), None))));
        t.check_box2.set_icon(Some(Rc::new(Animated::new(AnimatedMinimalTestIcon(duration)))));
        t
    }
}

const OFF_COLOR: Color = Color::LIGHT_GRAY;
const ON_COLOR: Color = Color::RED;

fn value(c: Component) -> f32 {
    if c.is_selected() { 1.0 } else { 0.0 }
}
fn duration(field: Component) -> u64 {
    field.spinner_value().as_int().unwrap_or(0) as u64
}

/// Experimental radio button icon that:
/// - fades icon color from off to on color
/// - animates size of center dot from zero to full size
struct AnimatedRadioButtonIcon(Component);

impl AnimatedIcon for AnimatedRadioButtonIcon {
    fn icon_width(&self) -> i32 {
        16
    }
    fn icon_height(&self) -> i32 {
        16
    }
    fn value(&self, c: Component) -> f32 {
        value(c)
    }
    fn animation_duration(&self) -> u64 {
        duration(self.0)
    }
    fn paint_icon_animated(&self, c: Option<Component>, g: &mut Graphics2D, _x: i32, _y: i32, value: f32) {
        const SIZE: f32 = 16.0;
        const BORDER_SIZE: f32 = 2.0;
        const DOT_SIZE: f32 = 8.0;

        let color = color_functions::mix(ON_COLOR, OFF_COLOR, value);
        // border
        g.set_color(color);
        g.fill_oval(0.0, 0.0, SIZE, SIZE);
        // background
        g.set_color(c.and_then(|c| c.background()).unwrap_or(Color::WHITE));
        let size = SIZE - BORDER_SIZE * 2.0;
        g.fill_oval(BORDER_SIZE, BORDER_SIZE, size, size);
        // dot
        let diameter = DOT_SIZE * value;
        let xy = (SIZE - diameter) / 2.0;
        g.set_color(color);
        g.fill_oval(xy, xy, diameter, diameter);
    }
}

struct AnimatedSwitchIcon(Component);

impl AnimatedIcon for AnimatedSwitchIcon {
    fn icon_width(&self) -> i32 {
        28
    }
    fn icon_height(&self) -> i32 {
        16
    }
    fn value(&self, c: Component) -> f32 {
        value(c)
    }
    fn animation_duration(&self) -> u64 {
        duration(self.0)
    }
    fn paint_icon_animated(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32, value: f32) {
        let (x, y, width, height) = (x as f32, y as f32, 28.0, 16.0);
        g.set_color(color_functions::mix(ON_COLOR, OFF_COLOR, value));
        g.fill_round_rect(x, y, width, height, height, height);

        let thumb_size = height - 4.0;
        g.set_color(Color::WHITE);
        g.fill_oval(x + 2.0 + (width - 4.0 - thumb_size) * value, y + 2.0, thumb_size, thumb_size);
    }
}

/// Minimal example for an animated icon.
struct AnimatedMinimalTestIcon(Component);

impl AnimatedIcon for AnimatedMinimalTestIcon {
    fn icon_width(&self) -> i32 {
        100
    }
    fn icon_height(&self) -> i32 {
        20
    }
    fn value(&self, c: Component) -> f32 {
        value(c)
    }
    fn animation_duration(&self) -> u64 {
        duration(self.0)
    }
    fn paint_icon_animated(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32, value: f32) {
        g.set_color(Color::RED);
        g.draw_rect(x, y, 99, 19);
        g.fill_rect(x, y, (100.0 * value).round() as i32, 20);
    }
}
