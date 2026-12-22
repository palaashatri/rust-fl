//! Vertical position of text at different scale factors (port of `FlatPaintingStringTest`).
//! The column "flatlaf" of the upstream test (Y correction for bugs in Java text rendering) is not needed here.

use super::prelude::*;
use flatlaf::graphics::Transform;
use flatlaf::util::hidpi::scale_to_1x;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub font_field: Component,
    pub font_metrics_label: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel1 = Component::panel(FlowLayout::centered());
        let font_label = Component::label("");
        let font_field = Component::combo_box([] as [&str; 0]);
        let font_metrics_label = Component::label("");
        this.set_border(None);
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[fill]",
            "[shrink 0,top]unrel[shrink 0,top]",
        )));
        panel1.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][fill][fill]",
            "[]",
        )));
        font_label.set_text("Font:");
        panel1.add_to(font_label, "cell 0 0");
        font_field.set_prop("maximumRowCount", 25);
        panel1.add_to(font_field, "cell 1 0");
        font_metrics_label.set_text("text");
        panel1.add_to(font_metrics_label, "cell 2 0");
        this.add_to(panel1, "north");
        Form {
            this,
            font_field,
            font_metrics_label,
        }
    }
}

pub struct FlatPaintingStringTest {
    form: Form,
}

impl Deref for FlatPaintingStringTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatPaintingStringTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [font_field] => font_changed);
    }
}

//@doc
impl FlatPaintingStringTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        install_fonts();
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatPaintingStringTest> {
        let t = Rc::new(FlatPaintingStringTest { form: Form::new(Component::panel(FlowLayout::centered())) });
        init_font_combo_box(t.font_field);
        show_font_metrics(t.font_metrics_label);
        t.connect();

        let corrections: [(&str, Option<YCorrection>); 14] = [
            ("none", Some(|_, _| 0.0)),
            ("", None),
            ("0.125", Some(|_, _| -0.125)),
            ("0.25", Some(|_, _| -0.25)),
            ("0.5", Some(|_, _| -0.5)),
            ("0.625", Some(|_, _| -0.625)),
            ("0.75", Some(|_, _| -0.75)),
            ("0.875", Some(|_, _| -0.875)),
            ("1", Some(|_, _| -1.0)),
            ("1.25", Some(|_, _| -1.25)),
            ("", None),
            ("0.25*scale", Some(|_, scale| -(0.25 * scale))),
            ("0.5*scale", Some(|_, scale| -(0.5 * scale))),
            ("ty", Some(|g, _| -g.transform().ty.fract())),
        ];
        t.this.add_to(Component::label(""), "newline");
        for (title, _) in corrections {
            t.this.add(Component::label(title));
        }
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 3.0, 3.5, 4.0] {
            t.this.add_to(Component::label(&format!("{scale:?}")), "newline");
            for (_, correction) in corrections {
                let Some(correction) = correction else {
                    t.this.add(Component::label("  "));
                    continue;
                };
                for y_offset in 0..4 {
                    t.this.add_to(text_painter(scale, correction, y_offset), if y_offset == 0 { "split 4, gapx 0 0" } else { "gapx 0 0" });
                }
            }
            t.this.add(Component::label(&format!("{scale:?}")));
        }
        t
    }
    fn font_changed(&self) {
        apply_font_combo_box(self.font_field, self.font_metrics_label);
    }
}

/// Computes the correction of the Y coordinate for a scale factor.
type YCorrection = fn(&Graphics2D, f32) -> f32;

/// Creates a label that is painted scaled. The Y offset simulates different vertical component positions,
/// which may result in different component heights (e.g. at 150% the height 15 results in 22 or 23 pixels).
fn text_painter(scale_factor: f32, correction: YCorrection, y_offset: i32) -> Component {
    let c = Component::label("E");
    c.set_size_filter(move |_, kind, d| {
        if !matches!(kind, SizeKind::Preferred) {
            return d;
        }
        let r = scale_to_1x(Transform::from_scale(scale_factor, scale_factor), 0, y_offset, d.width, d.height);
        Dimension::new(r.width, r.height)
    });
    c.set_painter(move |g, c| {
        let fm = c.font_metrics();
        paint_at_scale_1x(g, 0, 0, c.width(), c.height(), &mut |g, _, _, w, h, scale| {
            g.set_color(Color::BLUE);
            g.draw_line(0, 0, w, 0);
            g.draw_line(0, h - 1, w, h - 1);

            let baseline = (fm.ascent() as f32 * scale as f32 * scale_factor).round() as i32 - 1;
            let topline = h - baseline - 1;
            g.set_color(Color::RED);
            g.draw_line(0, baseline, w, baseline);
            g.draw_line(0, topline, w, topline);
        });

        // simulate different vertical component positions
        let ty = (y_offset as f32 * scale_factor).fract();
        if y_offset > 0 && ty == 0.0 {
            return;
        }
        g.with_saved(|g| {
            g.translate(0.0, ty);
            g.scale(scale_factor, scale_factor);
            let correction = correction(g, scale_factor);
            g.set_color(c.foreground().unwrap_or(Color::BLACK));
            g.draw_string("E", 0.0, fm.ascent() as f32 + correction);

            let t = g.transform();
            let y = t.ty + fm.ascent() as f32 * t.sy;
            c.set_tooltip_text(Some(&format!("{y} + {correction} = {}", y + correction)));
        });
    });
    c
}
