//! Scaled and rotated text (port of `FlatDrawStringTest`).
//! Each text is painted like in a label, with antialiasing and without antialiasing.
//! LCD antialiasing (and its contrast) is not supported.

use super::prelude::*;
use flatlaf::graphics::Transform;
use flatlaf::util::hidpi::scale_to_1x;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub font_field: Component,
    pub font_metrics_label: Component,
    pub text_field: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel1 = Component::panel(FlowLayout::centered());
        let font_label = Component::label("");
        let font_field = Component::combo_box([] as [&str; 0]);
        let font_metrics_label = Component::label("");
        let text_label = Component::label("");
        let text_field = Component::text_field("", 0);
        this.set_border(None);
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[left]",
            "[top][top]",
        )));
        panel1.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][fill][fill]",
            "[][][]",
        )));
        font_label.set_text("Font:");
        panel1.add_to(font_label, "cell 0 0");
        font_field.set_prop("maximumRowCount", 25);
        panel1.add_to(font_field, "cell 1 0");
        font_metrics_label.set_text("text");
        panel1.add_to(font_metrics_label, "cell 2 0");
        text_label.set_text("Text:");
        panel1.add_to(text_label, "cell 0 2");
        text_field.set_text("Hello World");
        panel1.add_to(text_field, "cell 1 2 2 1");
        this.add_to(panel1, "north");
        Form {
            this,
            font_field,
            font_metrics_label,
            text_field,
        }
    }
}

pub struct FlatDrawStringTest {
    form: Form,
    painters: Vec<(Component, Rc<RefCell<String>>)>,
}

impl Deref for FlatDrawStringTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatDrawStringTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [font_field] => font_changed);
    }
}

//@doc
impl FlatDrawStringTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        install_fonts();
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatDrawStringTest> {
        let form = Form::new(Component::panel(FlowLayout::centered()));
        init_font_combo_box(form.font_field);
        show_font_metrics(form.font_metrics_label);

        let text = form.text_field.text();
        let mut painters = Vec::new();
        for scale in [1.0, 1.25, 1.5, 1.75] {
            form.this.add_to(Component::label(&format!("{scale:?}")), "newline");
            for angle in [270, 0, 90, 180] {
                let text = Rc::new(RefCell::new(text.clone()));
                let c = text_painter(text.clone(), scale, angle);
                form.this.add_to(c, if angle == 270 { "split 4" } else { "" });
                painters.push((c, text));
            }
        }

        let t = Rc::new(FlatDrawStringTest { form, painters });
        t.connect();
        let this = t.clone();
        t.text_field.on_text_change(move |_| this.text_changed());
        t
    }
    fn font_changed(&self) {
        apply_font_combo_box(self.font_field, self.font_metrics_label);
    }
    fn text_changed(&self) {
        for (c, text) in &self.painters {
            *text.borrow_mut() = self.text_field.text();
            c.revalidate();
            c.repaint();
        }
    }
}

const ROWS: i32 = 3;

/// Creates a component that paints text scaled and rotated by 0, 90, 180 or 270 degrees.
fn text_painter(text: Rc<RefCell<String>>, scale: f32, angle: i32) -> Component {
    let c = Component::label("");
    let t = text.clone();
    c.set_size_filter(move |c, kind, d| {
        if !matches!(kind, SizeKind::Preferred) {
            return d;
        }
        let fm = c.font_metrics();
        let r = scale_to_1x(Transform::from_scale(scale, scale), 0, 0, fm.string_width(&t.borrow()), fm.height() + fm.ascent() * (ROWS - 1));
        if angle % 180 == 0 { Dimension::new(r.width, r.height) } else { Dimension::new(r.height, r.width) }
    });
    c.set_painter(move |g, c| {
        let (w, h) = (c.width() as f32, c.height() as f32);
        let fm = c.font_metrics();
        let text = text.borrow();
        g.with_saved(|g| {
            match angle {
                90 => g.translate(w, 0.0),
                180 => g.translate(w, h),
                270 => g.translate(0.0, h),
                _ => {}
            }
            g.rotate((angle as f32).to_radians());
            g.scale(scale, scale);
            g.set_font(&c.font_or_default());
            g.set_color(c.foreground().unwrap_or(Color::BLACK));

            let mut y = fm.ascent();
            flatlaf::ui::flat_ui_utils::draw_string_underline_char_at(Some(c), g, &text, -1, 0, y);
            for antialiasing in [true, false] {
                y += fm.ascent();
                g.set_text_antialiasing(antialiasing);
                g.draw_string_i(&text, 0, y);
            }
            g.set_text_antialiasing(true);
        });
    });
    c
}
