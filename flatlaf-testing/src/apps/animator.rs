//! Animator with linear and cubic bezier interpolation (port of `FlatAnimatorTest`).

use super::prelude::*;
use flatlaf::util::animator::{Animator, CubicBezierEasing};

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub linear_scroll_bar: Component,
    pub ease_in_out_scroll_bar: Component,
    pub start_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label1 = Component::label("");
        let linear_scroll_bar = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let label2 = Component::label("");
        let ease_in_out_scroll_bar = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
        let start_button = Component::button("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[fill][grow,fill]",
            "[][][]",
        )));
        label1.set_text("Linear:");
        this.add_to(label1, "cell 0 0");
        linear_scroll_bar.set_orientation(HORIZONTAL);
        linear_scroll_bar.set_prop("blockIncrement", 1);
        this.add_to(linear_scroll_bar, "cell 1 0");
        label2.set_text("Ease in out:");
        this.add_to(label2, "cell 0 1");
        ease_in_out_scroll_bar.set_orientation(HORIZONTAL);
        ease_in_out_scroll_bar.set_prop("blockIncrement", 1);
        this.add_to(ease_in_out_scroll_bar, "cell 1 1");
        start_button.set_text("Start");
        this.add_to(start_button, "cell 0 2");
        Form {
            this,
            linear_scroll_bar,
            ease_in_out_scroll_bar,
            start_button,
        }
    }
}

pub struct FlatAnimatorTest {
    form: Form,
    linear_animator: Animator,
    ease_in_out_animator: Animator,
}

impl Deref for FlatAnimatorTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatAnimatorTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [start_button] => start);
    }
}

impl FlatAnimatorTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatAnimatorTest> {
        let form = Form::new(test_panel());
        let animator = |scroll_bar: Component| Animator::new(1000, move |fraction| scroll_bar.set_value((fraction * scroll_bar.prop_int("maximum") as f32).round() as i32));
        let (linear_animator, ease_in_out_animator) = (animator(form.linear_scroll_bar), animator(form.ease_in_out_scroll_bar));
        ease_in_out_animator.set_interpolator(Some(Rc::new(CubicBezierEasing::EASE_IN_OUT)));
        let t = Rc::new(FlatAnimatorTest { form, linear_animator, ease_in_out_animator });
        t.connect();
        t
    }
    fn start(&self) {
        self.linear_animator.restart();
        self.ease_in_out_animator.restart();
    }
}
