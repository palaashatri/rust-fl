//! Color choosers (port of `FlatColorChooserTest`).

use super::prelude::*;
use flatlaf::ui::border::FlatMatteBorder;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let color_chooser_label = Component::label("");
        let panel2 = Component::panel(FlowLayout::centered());
        let color_chooser1 = Component::color_chooser(Color::WHITE);
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[][grow]",
            "[top]",
        )));
        color_chooser_label.set_text("JColorChooser:");
        this.add_to(color_chooser_label, "cell 0 0");
        panel2.set_border(Some(Rc::new(FlatMatteBorder::new(Insets::uniform(4), Color::RED))));
        panel2.set_layout(Some(BorderLayout::new(0, 0)));
        panel2.add_to(color_chooser1, BORDER_CENTER);
        this.add_to(panel2, "cell 1 0");
        Form {
            this,
        }
    }
}

pub struct FlatColorChooserTest {
    form: Form,
}

impl Deref for FlatColorChooserTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatColorChooserTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatColorChooserTest> {
        let t = Rc::new(FlatColorChooserTest { form: Form::new(test_panel()) });
        t
    }
}
