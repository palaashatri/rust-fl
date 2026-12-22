//! Painting at scale factor 1x (port of `FlatPaintingHiDPITest`).

use super::prelude::*;
use flatlaf::graphics::Transform;
use flatlaf::util::hidpi::paint_at_scale_1x;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub origin_xslider: Component,
    pub origin_yslider: Component,
    pub translate_xslider: Component,
    pub translate_yslider: Component,
    pub scale_xslider: Component,
    pub scale_yslider: Component,
    pub rotate_slider: Component,
    pub t_scale_xlabel: Component,
    pub t_scale_ylabel: Component,
    pub t_shear_xlabel: Component,
    pub t_shear_ylabel: Component,
    pub t_translate_xlabel: Component,
    pub t_translate_ylabel: Component,
    pub c_scale_xlabel: Component,
    pub c_scale_ylabel: Component,
    pub c_rotation_degrees_label: Component,
    pub painter: Component,
    pub reset_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let origin_xlabel = Component::label("");
        let origin_xslider = Component::slider(HORIZONTAL, 0, 100, 50);
        let origin_ylabel = Component::label("");
        let origin_yslider = Component::slider(HORIZONTAL, 0, 100, 50);
        let translate_xlabel = Component::label("");
        let translate_xslider = Component::slider(HORIZONTAL, 0, 100, 50);
        let translate_ylabel = Component::label("");
        let translate_yslider = Component::slider(HORIZONTAL, 0, 100, 50);
        let scale_xlabel = Component::label("");
        let scale_xslider = Component::slider(HORIZONTAL, 0, 100, 50);
        let scale_ylabel = Component::label("");
        let scale_yslider = Component::slider(HORIZONTAL, 0, 100, 50);
        let rotate_label = Component::label("");
        let rotate_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let panel1 = Component::panel(FlowLayout::centered());
        let t_label = Component::label("");
        let x_label = Component::label("");
        let y_label = Component::label("");
        let t_scale_label = Component::label("");
        let t_scale_xlabel = Component::label("");
        let t_scale_ylabel = Component::label("");
        let t_shear_label = Component::label("");
        let t_shear_xlabel = Component::label("");
        let t_shear_ylabel = Component::label("");
        let t_translate_label = Component::label("");
        let t_translate_xlabel = Component::label("");
        let t_translate_ylabel = Component::label("");
        let c_label = Component::label("");
        let c_scale_label = Component::label("");
        let c_scale_xlabel = Component::label("");
        let c_scale_ylabel = Component::label("");
        let c_rotation_label = Component::label("");
        let c_rotation_degrees_label = Component::label("");
        let reset_button = Component::button("");
        let painter = painted_component(0, 0, paint);
        this.set_border(None);
        this.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][400,fill]para[grow,fill]",
            "[][][][][][][][grow]",
        )));
        origin_xlabel.set_text("OriginX:");
        this.add_to(origin_xlabel, "cell 0 0");
        origin_xslider.set_prop("maximum", 500);
        origin_xslider.set_prop("majorTickSpacing", 100);
        origin_xslider.set_prop("minorTickSpacing", 25);
        origin_xslider.set_value(20);
        origin_xslider.set_prop("paintTicks", true);
        this.add_to(origin_xslider, "cell 1 0");
        origin_ylabel.set_text("OriginY:");
        this.add_to(origin_ylabel, "cell 0 1");
        origin_yslider.set_prop("maximum", 500);
        origin_yslider.set_prop("paintLabels", true);
        origin_yslider.set_prop("paintTicks", true);
        origin_yslider.set_prop("majorTickSpacing", 100);
        origin_yslider.set_prop("minorTickSpacing", 25);
        origin_yslider.set_value(10);
        this.add_to(origin_yslider, "cell 1 1");
        translate_xlabel.set_text("TranslateX:");
        this.add_to(translate_xlabel, "cell 0 2");
        translate_xslider.set_prop("maximum", 500);
        translate_xslider.set_prop("paintTicks", true);
        translate_xslider.set_prop("majorTickSpacing", 100);
        translate_xslider.set_prop("minorTickSpacing", 25);
        translate_xslider.set_value(100);
        this.add_to(translate_xslider, "cell 1 2");
        translate_ylabel.set_text("TranslateY:");
        this.add_to(translate_ylabel, "cell 0 3");
        translate_yslider.set_prop("maximum", 500);
        translate_yslider.set_prop("paintLabels", true);
        translate_yslider.set_prop("paintTicks", true);
        translate_yslider.set_prop("majorTickSpacing", 100);
        translate_yslider.set_prop("minorTickSpacing", 25);
        translate_yslider.set_value(100);
        this.add_to(translate_yslider, "cell 1 3");
        scale_xlabel.set_text("ScaleX:");
        this.add_to(scale_xlabel, "cell 0 4");
        scale_xslider.set_prop("maximum", 400);
        scale_xslider.set_value(100);
        scale_xslider.set_prop("paintTicks", true);
        scale_xslider.set_prop("majorTickSpacing", 50);
        scale_xslider.set_prop("snapToTicks", true);
        scale_xslider.set_prop("minorTickSpacing", 5);
        scale_xslider.set_prop("minimum", -100);
        this.add_to(scale_xslider, "cell 1 4");
        scale_ylabel.set_text("ScaleY:");
        this.add_to(scale_ylabel, "cell 0 5");
        scale_yslider.set_prop("maximum", 400);
        scale_yslider.set_value(100);
        scale_yslider.set_prop("paintTicks", true);
        scale_yslider.set_prop("paintLabels", true);
        scale_yslider.set_prop("majorTickSpacing", 50);
        scale_yslider.set_prop("snapToTicks", true);
        scale_yslider.set_prop("minorTickSpacing", 5);
        scale_yslider.set_prop("minimum", -100);
        this.add_to(scale_yslider, "cell 1 5");
        rotate_label.set_text("Rotate:");
        this.add_to(rotate_label, "cell 0 6");
        rotate_slider.set_prop("maximum", 360);
        rotate_slider.set_prop("minimum", -360);
        rotate_slider.set_value(0);
        rotate_slider.set_prop("majorTickSpacing", 90);
        rotate_slider.set_prop("paintLabels", true);
        rotate_slider.set_prop("paintTicks", true);
        this.add_to(rotate_slider, "cell 1 6");
        panel1.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][50,fill][50,fill]",
            "[][]0[]0[]para[][]0[]",
        )));
        t_label.set_text("AffineTransform:");
        panel1.add_to(t_label, "cell 0 0");
        x_label.set_text("X");
        panel1.add_to(x_label, "cell 1 0,alignx center,growx 0");
        y_label.set_text("Y");
        panel1.add_to(y_label, "cell 2 0,alignx center,growx 0");
        t_scale_label.set_text("Scale:");
        panel1.add_to(t_scale_label, "cell 0 1,gapx indent");
        t_scale_xlabel.set_text("text");
        panel1.add_to(t_scale_xlabel, "cell 1 1");
        t_scale_ylabel.set_text("text");
        panel1.add_to(t_scale_ylabel, "cell 2 1");
        t_shear_label.set_text("Shear:");
        panel1.add_to(t_shear_label, "cell 0 2,gapx indent");
        t_shear_xlabel.set_text("text");
        panel1.add_to(t_shear_xlabel, "cell 1 2");
        t_shear_ylabel.set_text("text");
        panel1.add_to(t_shear_ylabel, "cell 2 2");
        t_translate_label.set_text("Translate:");
        panel1.add_to(t_translate_label, "cell 0 3,gapx indent");
        t_translate_xlabel.set_text("text");
        panel1.add_to(t_translate_xlabel, "cell 1 3");
        t_translate_ylabel.set_text("text");
        panel1.add_to(t_translate_ylabel, "cell 2 3");
        c_label.set_text("Computed:");
        panel1.add_to(c_label, "cell 0 4");
        c_scale_label.set_text("Scale:");
        panel1.add_to(c_scale_label, "cell 0 5,gapx indent");
        c_scale_xlabel.set_text("text");
        panel1.add_to(c_scale_xlabel, "cell 1 5");
        c_scale_ylabel.set_text("text");
        panel1.add_to(c_scale_ylabel, "cell 2 5");
        c_rotation_label.set_text("Rotation:");
        panel1.add_to(c_rotation_label, "cell 0 6,gapx indent");
        c_rotation_degrees_label.set_text("text");
        panel1.add_to(c_rotation_degrees_label, "cell 1 6");
        this.add_to(panel1, "cell 2 2 1 4,growy");
        reset_button.set_text("Reset");
        this.add_to(reset_button, "cell 2 6,align left bottom,grow 0 0");
        this.add_to(painter, "cell 0 7 3 1,grow,width 600,height 400");
        Form {
            this,
            origin_xslider,
            origin_yslider,
            translate_xslider,
            translate_yslider,
            scale_xslider,
            scale_yslider,
            rotate_slider,
            t_scale_xlabel,
            t_scale_ylabel,
            t_shear_xlabel,
            t_shear_ylabel,
            t_translate_xlabel,
            t_translate_ylabel,
            c_scale_xlabel,
            c_scale_ylabel,
            c_rotation_degrees_label,
            painter,
            reset_button,
        }
    }
}

pub struct FlatPaintingHiDPITest {
    form: Form,
}

impl Deref for FlatPaintingHiDPITest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatPaintingHiDPITest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_change, [origin_xslider, origin_yslider, translate_xslider, translate_yslider, scale_xslider, scale_yslider, rotate_slider] => slider_changed);
        connect!(self, on_action, [reset_button] => reset);
    }
}

impl FlatPaintingHiDPITest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatPaintingHiDPITest> {
        let t = Rc::new(FlatPaintingHiDPITest { form: Form::new(Component::panel(FlowLayout::centered())) });
        t.connect();
        t.reset();
        t.slider_changed();
        t
    }
    fn slider_changed(&self) {
        let p = Params {
            origin_x: self.origin_xslider.value(),
            origin_y: self.origin_yslider.value(),
            translate_x: self.translate_xslider.value(),
            translate_y: self.translate_yslider.value(),
            scale_x: self.scale_xslider.value(),
            scale_y: self.scale_yslider.value(),
            rotate: self.rotate_slider.value(),
        };
        self.painter.put_client_property(PARAMS, Value::Object(Rc::new(p)));
        self.painter.repaint();

        let t = p.transform();
        for (label, value) in [
            (self.t_scale_xlabel, t.sx),
            (self.t_scale_ylabel, t.sy),
            (self.t_shear_xlabel, t.kx),
            (self.t_shear_ylabel, t.ky),
            (self.t_translate_xlabel, t.tx),
            (self.t_translate_ylabel, t.ty),
            (self.c_scale_xlabel, t.sx.hypot(t.kx) * if t.sx < 0.0 { -1.0 } else { 1.0 }),
            (self.c_scale_ylabel, t.sy.hypot(t.ky) * if t.sy < 0.0 { -1.0 } else { 1.0 }),
            (self.c_rotation_degrees_label, t.ky.atan2(t.sy).to_degrees()),
        ] {
            label.set_text(&format!("{value:?}"));
        }
    }
    fn reset(&self) {
        let scale_factor = (window::scale_factor(self.this) * 100.0) as i32;
        self.origin_xslider.set_value(20);
        self.origin_yslider.set_value(10);
        self.translate_xslider.set_value(100);
        self.translate_yslider.set_value(100);
        self.scale_xslider.set_value(scale_factor);
        self.scale_yslider.set_value(scale_factor);
        self.rotate_slider.set_value(0);
    }
}

const PARAMS: &str = "params";

#[derive(Clone, Copy, Default)]
struct Params {
    origin_x: i32,
    origin_y: i32,
    translate_x: i32,
    translate_y: i32,
    scale_x: i32,
    scale_y: i32,
    rotate: i32,
}

impl Params {
    fn transform(&self) -> Transform {
        Transform::from_translate(self.translate_x as f32, self.translate_y as f32)
            .pre_scale(self.scale_x as f32 / 100.0, self.scale_y as f32 / 100.0)
            .pre_concat(Transform::from_rotate(self.rotate as f32))
    }
}

fn paint(g: &mut Graphics2D, c: Component) {
    let p = c.client_property(PARAMS).as_object::<Params>().copied().unwrap_or_default();
    let (w, h) = (c.width(), c.height());
    g.with_saved(|g| {
        g.set_antialiasing(true);
        g.set_color(Color::BLUE);
        g.draw_rect(0, 0, w - 1, h - 1);

        g.set_color(Color::CYAN);
        g.draw_line(0, p.translate_y, w, p.translate_y);
        g.draw_line(p.translate_x, 0, p.translate_x, h);

        let t = g.transform().pre_concat(p.transform());
        g.set_transform(t);

        g.set_color(Color::RED);
        g.fill_rect(p.origin_x, p.origin_y, 100, 50);

        g.set_color(Color::GREEN);
        paint_at_scale_1x(g, p.origin_x, p.origin_y, 100, 50, &mut |g, x, y, w, h, _| g.fill_rect(x + 10, y + 10, w - 20, h - 20));
    });
}
