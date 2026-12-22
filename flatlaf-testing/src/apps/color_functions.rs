//! Color functions (port of `FlatColorFunctionsTest`).

use super::prelude::*;
use flatlaf::util::color_functions;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub mix_rgbpreview: GradientPreview,
    pub color1_chooser: Component,
    pub color2_chooser: Component,
    pub mix_linear_rgbpreview: GradientPreview,
    pub mix_oklab_preview: GradientPreview,
    pub tint_rgbpreview: GradientPreview,
    pub tint_linear_rgbpreview: GradientPreview,
    pub tint_oklab_preview: GradientPreview,
    pub shade_rgbpreview: GradientPreview,
    pub shade_linear_rgbpreview: GradientPreview,
    pub shade_oklab_preview: GradientPreview,
    pub lighten_preview: GradientPreview,
    pub darken_preview: GradientPreview,
    pub saturate_preview: GradientPreview,
    pub desaturate_preview: GradientPreview,
    pub spin_preview: GradientPreview,
}

impl Form {
    fn new(this: Component) -> Form {
        let mix_label = Component::label("");
        let label4 = Component::label("");
        let mix_rgbpreview = GradientPreview::new();
        let panel1 = Component::panel(FlowLayout::centered());
        let color1_chooser = Component::color_chooser(Color::WHITE);
        let color2_chooser = Component::color_chooser(Color::WHITE);
        let label5 = Component::label("");
        let mix_linear_rgbpreview = GradientPreview::new();
        let label6 = Component::label("");
        let mix_oklab_preview = GradientPreview::new();
        let tint_label = Component::label("");
        let label1 = Component::label("");
        let tint_rgbpreview = GradientPreview::new();
        let label2 = Component::label("");
        let tint_linear_rgbpreview = GradientPreview::new();
        let label3 = Component::label("");
        let tint_oklab_preview = GradientPreview::new();
        let shade_label = Component::label("");
        let label7 = Component::label("");
        let shade_rgbpreview = GradientPreview::new();
        let label8 = Component::label("");
        let shade_linear_rgbpreview = GradientPreview::new();
        let label9 = Component::label("");
        let shade_oklab_preview = GradientPreview::new();
        let lighten_label = Component::label("");
        let lighten_preview = GradientPreview::new();
        let darken_label = Component::label("");
        let darken_preview = GradientPreview::new();
        let saturate_label = Component::label("");
        let saturate_preview = GradientPreview::new();
        let desaturate_label = Component::label("");
        let desaturate_preview = GradientPreview::new();
        let spin_label = Component::label("");
        let spin_preview = GradientPreview::new();
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[76,fill][fill][fill]",
            "[][][]para[][][]para[][][]para[][]para[][]para[]",
        )));
        mix_label.set_text("mix");
        this.add_to(mix_label, "cell 0 0");
        label4.set_text("RGB");
        this.add_to(label4, "cell 0 0,alignx right,growx 0");
        this.add_to(mix_rgbpreview.1, "cell 1 0");
        panel1.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill]",
            "[][]",
        )));
        panel1.add_to(color1_chooser, "cell 0 0");
        panel1.add_to(color2_chooser, "cell 0 1");
        this.add_to(panel1, "cell 2 0 1 14");
        label5.set_text("linear RGB");
        this.add_to(label5, "cell 0 1,alignx right,growx 0");
        this.add_to(mix_linear_rgbpreview.1, "cell 1 1");
        label6.set_text("Oklab");
        this.add_to(label6, "cell 0 2,alignx right,growx 0");
        this.add_to(mix_oklab_preview.1, "cell 1 2");
        tint_label.set_text("tint");
        this.add_to(tint_label, "cell 0 3");
        label1.set_text("RGB");
        this.add_to(label1, "cell 0 3,alignx right,growx 0");
        this.add_to(tint_rgbpreview.1, "cell 1 3");
        label2.set_text("linear RGB");
        this.add_to(label2, "cell 0 4,alignx right,growx 0");
        this.add_to(tint_linear_rgbpreview.1, "cell 1 4");
        label3.set_text("Oklab");
        this.add_to(label3, "cell 0 5,alignx right,growx 0");
        this.add_to(tint_oklab_preview.1, "cell 1 5");
        shade_label.set_text("shade");
        this.add_to(shade_label, "cell 0 6");
        label7.set_text("RGB");
        this.add_to(label7, "cell 0 6,alignx right,growx 0");
        this.add_to(shade_rgbpreview.1, "cell 1 6");
        label8.set_text("linear RGB");
        this.add_to(label8, "cell 0 7,alignx right,growx 0");
        this.add_to(shade_linear_rgbpreview.1, "cell 1 7");
        label9.set_text("Oklab");
        this.add_to(label9, "cell 0 8,alignx right,growx 0");
        this.add_to(shade_oklab_preview.1, "cell 1 8");
        lighten_label.set_text("lighten");
        this.add_to(lighten_label, "cell 0 9");
        this.add_to(lighten_preview.1, "cell 1 9");
        darken_label.set_text("darken");
        this.add_to(darken_label, "cell 0 10");
        this.add_to(darken_preview.1, "cell 1 10");
        saturate_label.set_text("saturate");
        this.add_to(saturate_label, "cell 0 11");
        this.add_to(saturate_preview.1, "cell 1 11");
        desaturate_label.set_text("desaturate");
        this.add_to(desaturate_label, "cell 0 12");
        this.add_to(desaturate_preview.1, "cell 1 12");
        spin_label.set_text("spin");
        this.add_to(spin_label, "cell 0 13");
        this.add_to(spin_preview.1, "cell 1 13");
        Form {
            this,
            mix_rgbpreview,
            color1_chooser,
            color2_chooser,
            mix_linear_rgbpreview,
            mix_oklab_preview,
            tint_rgbpreview,
            tint_linear_rgbpreview,
            tint_oklab_preview,
            shade_rgbpreview,
            shade_linear_rgbpreview,
            shade_oklab_preview,
            lighten_preview,
            darken_preview,
            saturate_preview,
            desaturate_preview,
            spin_preview,
        }
    }
}

pub struct FlatColorFunctionsTest {
    form: Form,
}

impl Deref for FlatColorFunctionsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatColorFunctionsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatColorFunctionsTest> {
        let t = Rc::new(FlatColorFunctionsTest { form: Form::new(test_panel()) });
        use color_functions::*;
        let previews: [(&GradientPreview, ColorMethod); 14] = [
            (&t.mix_rgbpreview, |c1, c2, weight| mix_method(c1, c2, 1.0 - weight, RGB)),
            (&t.mix_linear_rgbpreview, |c1, c2, weight| mix_method(c1, c2, 1.0 - weight, LRGB)),
            (&t.mix_oklab_preview, |c1, c2, weight| mix_method(c1, c2, 1.0 - weight, OKLAB)),
            (&t.tint_rgbpreview, |c1, _, weight| tint_method(c1, weight, RGB)),
            (&t.tint_linear_rgbpreview, |c1, _, weight| tint_method(c1, weight, LRGB)),
            (&t.tint_oklab_preview, |c1, _, weight| tint_method(c1, weight, OKLAB)),
            (&t.shade_rgbpreview, |c1, _, weight| shade_method(c1, weight, RGB)),
            (&t.shade_linear_rgbpreview, |c1, _, weight| shade_method(c1, weight, LRGB)),
            (&t.shade_oklab_preview, |c1, _, weight| shade_method(c1, weight, OKLAB)),
            (&t.lighten_preview, |c1, _, weight| lighten(c1, weight)),
            (&t.darken_preview, |c1, _, weight| darken(c1, weight)),
            (&t.saturate_preview, |c1, _, weight| saturate(c1, weight)),
            (&t.desaturate_preview, |c1, _, weight| desaturate(c1, weight)),
            (&t.spin_preview, |c1, _, weight| spin(c1, weight * 360.0)),
        ];
        let previews = previews.map(|(p, method)| {
            p.0.method.set(method);
            p.clone()
        });
        let p = previews.clone();
        t.color1_chooser.on_change(move |c| p.iter().for_each(|p| p.set_color1(c.chooser_color())));
        t.color2_chooser.on_change(move |c| previews.iter().for_each(|p| p.set_color2(c.chooser_color())));
        t
    }
}

type ColorMethod = fn(Color, Color, f32) -> Color;

/// Paints the result of a color function for weights from zero (left) to one (right).
#[derive(Clone)]
pub struct GradientPreview(Rc<Preview>, Component);

struct Preview {
    color1: Cell<Color>,
    color2: Cell<Color>,
    method: Cell<ColorMethod>,
    image: RefCell<Option<Image>>,
}

impl GradientPreview {
    fn new() -> GradientPreview {
        let p = Rc::new(Preview {
            color1: Cell::new(Color::RED),
            color2: Cell::new(Color::GREEN),
            method: Cell::new(|c1, c2, weight| color_functions::mix(c1, c2, 1.0 - weight)),
            image: RefCell::default(),
        });
        let preview = p.clone();
        let c = painted_component(400, 40, move |g, c| {
            let width = c.width().max(1) as u32;
            let mut image = p.image.borrow_mut();
            if image.as_ref().is_none_or(|i| i.width() != width) {
                *image = Image::paint(width, 1, |g| {
                    for i in 0..width as i32 {
                        g.set_color(p.method.get()(p.color1.get(), p.color2.get(), i as f32 / width as f32));
                        g.fill_rect(i, 0, 1, 1);
                    }
                });
            }
            if let Some(i) = &*image {
                g.draw_image_scaled(i, 0.0, 0.0, width as f32, c.height() as f32);
            }
        });
        GradientPreview(preview, c)
    }
    fn set_color1(&self, color: Color) {
        self.0.color1.set(color);
        self.changed();
    }
    fn set_color2(&self, color: Color) {
        self.0.color2.set(color);
        self.changed();
    }
    fn changed(&self) {
        *self.0.image.borrow_mut() = None;
        self.1.repaint();
    }
}
