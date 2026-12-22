//! Borders painted at a large scale factor (port of `FlatPaintingTest`).

use super::prelude::*;
use flatlaf::graphics::Paint;
use flatlaf::ui::flat_ui_utils as fuu;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub focus_width_fraction_slider: Component,
    pub focus_inner_width_slider: Component,
    pub translucent_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let flat_test_panel1 = test_panel();
        let border_painter9 = border_painter();
        let border_painter1 = border_painter();
        let border_painter6 = border_painter();
        let border_painter13 = border_painter();
        let border_painter25 = border_painter();
        let border_painter17 = border_painter();
        let border_painter21 = border_painter();
        let border_painter29 = border_painter();
        let border_painter10 = border_painter();
        let border_painter2 = border_painter();
        let border_painter7 = border_painter();
        let border_painter14 = border_painter();
        let border_painter30 = border_painter();
        let border_painter18 = border_painter();
        let border_painter22 = border_painter();
        let border_painter28 = border_painter();
        let border_painter11 = border_painter();
        let border_painter3 = border_painter();
        let border_painter5 = border_painter();
        let border_painter15 = border_painter();
        let border_painter31 = border_painter();
        let border_painter19 = border_painter();
        let border_painter23 = border_painter();
        let border_painter27 = border_painter();
        let border_painter12 = border_painter();
        let border_painter4 = border_painter();
        let border_painter8 = border_painter();
        let border_painter16 = border_painter();
        let border_painter32 = border_painter();
        let border_painter20 = border_painter();
        let border_painter24 = border_painter();
        let border_painter26 = border_painter();
        let label1 = Component::label("");
        let label2 = Component::label("");
        let label3 = Component::label("");
        let label4 = Component::label("");
        let label8 = Component::label("");
        let label5 = Component::label("");
        let label6 = Component::label("");
        let label7 = Component::label("");
        let panel6 = Component::panel(FlowLayout::centered());
        let panel7 = Component::panel(FlowLayout::centered());
        let focus_width_fraction_label = Component::label("");
        let focus_width_fraction_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let focus_inner_width_label = Component::label("");
        let focus_inner_width_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let translucent_check_box = Component::check_box("");
        this.set_border(None);
        flat_test_panel1.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[fill][fill][fill][fill][fill][fill][fill][fill][fill]",
            "[top][top][top][top][]para[]",
        )));
        border(border_painter9, |p| { p.scale = 8.0; p.paint_border = false; p.paint_focus = false; p.focus_width = 0; });
        flat_test_panel1.add_to(border_painter9, "cell 0 0");
        border(border_painter1, |p| { p.scale = 8.0; p.paint_border = false; p.paint_focus = false; });
        flat_test_panel1.add_to(border_painter1, "cell 1 0");
        border(border_painter6, |p| { p.scale = 8.0; p.paint_border = false; p.paint_focus = false; p.w = 25; p.arc = 10; });
        flat_test_panel1.add_to(border_painter6, "cell 2 0");
        border(border_painter13, |p| { p.scale = 8.0; p.paint_border = false; p.paint_focus = false; p.w = 25; p.arc = 20; });
        flat_test_panel1.add_to(border_painter13, "cell 3 0");
        border(border_painter25, |p| { p.scale = 8.0; p.paint_border = false; p.paint_focus = false; p.arc = 20; });
        flat_test_panel1.add_to(border_painter25, "cell 4 0");
        border(border_painter17, |p| { p.scale = 8.0; p.paint_border = false; p.paint_focus = false; p.focus_width = 0; p.arc = 0; });
        flat_test_panel1.add_to(border_painter17, "cell 5 0");
        border(border_painter21, |p| { p.scale = 8.0; p.paint_border = false; p.paint_focus = false; p.arc = 0; });
        flat_test_panel1.add_to(border_painter21, "cell 6 0");
        border(border_painter29, |p| { p.scale = 8.0; p.arc = 3; p.focus_width = 1; p.line_width = 3; });
        flat_test_panel1.add_to(border_painter29, "cell 8 0");
        border(border_painter10, |p| { p.scale = 8.0; p.paint_background = false; p.paint_focus = false; p.focus_width = 0; });
        flat_test_panel1.add_to(border_painter10, "cell 0 1");
        border(border_painter2, |p| { p.scale = 8.0; p.paint_background = false; p.paint_focus = false; });
        flat_test_panel1.add_to(border_painter2, "cell 1 1");
        border(border_painter7, |p| { p.scale = 8.0; p.paint_background = false; p.paint_focus = false; p.w = 25; p.arc = 10; });
        flat_test_panel1.add_to(border_painter7, "cell 2 1");
        border(border_painter14, |p| { p.scale = 8.0; p.paint_background = false; p.paint_focus = false; p.w = 25; p.arc = 20; });
        flat_test_panel1.add_to(border_painter14, "cell 3 1");
        border(border_painter30, |p| { p.scale = 8.0; p.paint_background = false; p.paint_focus = false; p.arc = 20; });
        flat_test_panel1.add_to(border_painter30, "cell 4 1");
        border(border_painter18, |p| { p.scale = 8.0; p.paint_background = false; p.paint_focus = false; p.focus_width = 0; p.arc = 0; });
        flat_test_panel1.add_to(border_painter18, "cell 5 1");
        border(border_painter22, |p| { p.scale = 8.0; p.paint_background = false; p.paint_focus = false; p.arc = 0; });
        flat_test_panel1.add_to(border_painter22, "cell 6 1");
        border(border_painter28, |p| { p.scale = 8.0; p.arc = 2; p.focus_width = 1; p.line_width = 3; });
        flat_test_panel1.add_to(border_painter28, "cell 8 1");
        border(border_painter11, |p| { p.scale = 8.0; p.paint_border = false; p.paint_background = false; p.focus_width = 0; });
        flat_test_panel1.add_to(border_painter11, "cell 0 2");
        border(border_painter3, |p| { p.scale = 8.0; p.paint_border = false; p.paint_background = false; });
        flat_test_panel1.add_to(border_painter3, "cell 1 2");
        border(border_painter5, |p| { p.scale = 8.0; p.paint_border = false; p.paint_background = false; p.arc = 10; p.w = 25; });
        flat_test_panel1.add_to(border_painter5, "cell 2 2");
        border(border_painter15, |p| { p.scale = 8.0; p.paint_border = false; p.paint_background = false; p.arc = 20; p.w = 25; });
        flat_test_panel1.add_to(border_painter15, "cell 3 2");
        border(border_painter31, |p| { p.scale = 8.0; p.paint_border = false; p.paint_background = false; p.arc = 20; });
        flat_test_panel1.add_to(border_painter31, "cell 4 2");
        border(border_painter19, |p| { p.scale = 8.0; p.paint_border = false; p.paint_background = false; p.focus_width = 0; p.arc = 0; });
        flat_test_panel1.add_to(border_painter19, "cell 5 2");
        border(border_painter23, |p| { p.scale = 8.0; p.paint_border = false; p.paint_background = false; p.arc = 0; });
        flat_test_panel1.add_to(border_painter23, "cell 6 2");
        border(border_painter27, |p| { p.scale = 8.0; p.arc = 1; p.focus_width = 1; p.line_width = 3; });
        flat_test_panel1.add_to(border_painter27, "cell 8 2");
        border(border_painter12, |p| { p.scale = 8.0; p.focus_width = 0; });
        flat_test_panel1.add_to(border_painter12, "cell 0 3");
        border(border_painter4, |p| p.scale = 8.0);
        flat_test_panel1.add_to(border_painter4, "cell 1 3");
        border(border_painter8, |p| { p.scale = 8.0; p.w = 25; p.arc = 10; });
        flat_test_panel1.add_to(border_painter8, "cell 2 3");
        border(border_painter16, |p| { p.scale = 8.0; p.w = 25; p.arc = 20; });
        flat_test_panel1.add_to(border_painter16, "cell 3 3");
        border(border_painter32, |p| { p.scale = 8.0; p.arc = 20; });
        flat_test_panel1.add_to(border_painter32, "cell 4 3");
        border(border_painter20, |p| { p.scale = 8.0; p.focus_width = 0; p.arc = 0; });
        flat_test_panel1.add_to(border_painter20, "cell 5 3");
        border(border_painter24, |p| { p.scale = 8.0; p.arc = 0; });
        flat_test_panel1.add_to(border_painter24, "cell 6 3");
        border(border_painter26, |p| { p.scale = 8.0; p.arc = 0; p.focus_width = 1; p.line_width = 3; });
        flat_test_panel1.add_to(border_painter26, "cell 8 3");
        label1.set_text("fw 0,  lw 1,  arc 6");
        flat_test_panel1.add_to(label1, "cell 0 4");
        label2.set_text("fw 2,  lw 1,  arc 6");
        flat_test_panel1.add_to(label2, "cell 1 4");
        label3.set_text("fw 2,  lw 1,  arc 10");
        flat_test_panel1.add_to(label3, "cell 2 4");
        label4.set_text("fw 2,  lw 1,  arc 20");
        flat_test_panel1.add_to(label4, "cell 3 4");
        label8.set_text("fw 2,  lw 1,  arc 20");
        flat_test_panel1.add_to(label8, "cell 4 4");
        label5.set_text("fw 0,  lw 1,  arc 0");
        flat_test_panel1.add_to(label5, "cell 5 4");
        label6.set_text("fw 2,  lw 1,  arc 0");
        flat_test_panel1.add_to(label6, "cell 6 4");
        label7.set_text("fw 1,  lw 3,  arc 3,2,1,0");
        flat_test_panel1.add_to(label7, "cell 8 4");
        panel6.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[grow,fill]",
            "[]unrel",
        )));
        panel7.set_border(titled_border("Outlined Component Control"));
        panel7.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][fill]",
            "[][][]",
        )));
        focus_width_fraction_label.set_text("Focus width fraction:");
        panel7.add_to(focus_width_fraction_label, "cell 0 0");
        focus_width_fraction_slider.set_value(100);
        focus_width_fraction_slider.set_prop("majorTickSpacing", 25);
        focus_width_fraction_slider.set_prop("paintLabels", true);
        panel7.add_to(focus_width_fraction_slider, "cell 1 0");
        focus_inner_width_label.set_text("Focus inner width:");
        panel7.add_to(focus_inner_width_label, "cell 0 1");
        focus_inner_width_slider.set_prop("paintLabels", true);
        focus_inner_width_slider.set_value(10);
        focus_inner_width_slider.set_prop("maximum", 50);
        panel7.add_to(focus_inner_width_slider, "cell 1 1");
        translucent_check_box.set_text("translucent");
        panel7.add_to(translucent_check_box, "cell 0 2 2 1,alignx left,growx 0");
        panel6.add_to(panel7, "cell 0 0");
        flat_test_panel1.add_to(panel6, "cell 6 5 3 1,aligny top,growy 0");
        this.set_viewport_view(Some(flat_test_panel1));
        Form {
            this,
            focus_width_fraction_slider,
            focus_inner_width_slider,
            translucent_check_box,
        }
    }
}

pub struct FlatPaintingTest {
    form: Form,
}

impl Deref for FlatPaintingTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatPaintingTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_change, [focus_width_fraction_slider] => focus_width_fraction_changed);
        connect!(self, on_change, [focus_inner_width_slider] => focus_inner_width_changed);
        connect!(self, on_action, [translucent_check_box] => translucent_changed);
    }
}

impl FlatPaintingTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatPaintingTest> {
        let t = Rc::new(FlatPaintingTest { form: Form::new(Component::new(Kind::ScrollPane)) });
        t.connect();
        set_slider_labels(t.focus_inner_width_slider, (0..=5).map(|i| (i * 10, Component::label(&i.to_string()))).collect());
        set_unit_increment(t.this, 25);
        let this = t.this;
        on_update_ui(t.this, move || set_unit_increment(this, 25));
        t
    }
    fn update_borders(&self, f: impl Fn(&mut BorderSpec)) {
        for_each_component(self.this, &mut |c| border(c, &f));
        self.this.repaint();
    }
    fn focus_width_fraction_changed(&self) {
        let fraction = self.focus_width_fraction_slider.value() as f32 / 100.0;
        self.update_borders(|p| p.focus_width_fraction = fraction);
    }
    fn focus_inner_width_changed(&self) {
        let width = self.focus_inner_width_slider.value() as f32 / 10.0;
        self.update_borders(|p| p.focus_inner_width = width);
    }
    fn translucent_changed(&self) {
        let translucent = self.translucent_check_box.is_selected();
        self.update_borders(|p| p.translucent = translucent);
    }
}

const BORDER: &str = "border";

#[derive(Clone)]
struct BorderSpec {
    w: i32,
    h: i32,
    focus_width: i32,
    line_width: i32,
    arc: i32,
    scale: f32,
    paint_background: bool,
    paint_border: bool,
    paint_focus: bool,
    focus_width_fraction: f32,
    focus_inner_width: f32,
    translucent: bool,
}

/// Creates a component that paints a border, which may be modified with [`border`].
fn border_painter() -> Component {
    let b = BorderSpec {
        w: 20,
        h: 20,
        focus_width: 2,
        line_width: 1,
        arc: 6,
        scale: 1.0,
        paint_background: true,
        paint_border: true,
        paint_focus: true,
        focus_width_fraction: 1.0,
        focus_inner_width: 1.0,
        translucent: false,
    };
    let b = Rc::new(RefCell::new(b));
    let (size, painter) = (b.clone(), b.clone());
    let c = painted_component(0, 0, move |g, _| painter.borrow().clone().paint(g));
    c.set_size_filter(move |_, kind, d| {
        let b = size.borrow();
        let s = |i: i32| scale(((i + 2) as f32 * b.scale) as i32);
        if matches!(kind, SizeKind::Maximum) { d } else { Dimension::new(s(b.w), s(b.h)) }
    });
    c.put_client_property(BORDER, Value::Object(b));
    c
}

/// Modifies the border of a component (if it has one).
fn border(c: Component, f: impl FnOnce(&mut BorderSpec)) {
    if let Some(b) = c.client_property(BORDER).as_object::<RefCell<BorderSpec>>() {
        f(&mut b.borrow_mut());
    }
}

impl BorderSpec {
    fn paint(&self, g: &mut Graphics2D) {
        let old = fuu::set_rendering_hints(g);
        g.scale(self.scale, self.scale);
        g.translate(1.0, 1.0);

        let (width, height) = (scale(self.w), scale(self.h));
        let color = |paint: bool, color: Color| paint.then(|| if self.translucent { color.with_alpha(0x88) } else { color }).map(Paint::Color);
        fuu::paint_outlined_component(
            g,
            0,
            0,
            width,
            height,
            scale_f(self.focus_width as f32),
            self.focus_width_fraction,
            scale_f(self.focus_inner_width),
            scale_f(self.line_width as f32),
            scale_f(self.arc as f32),
            color(self.paint_focus, Color::BLUE),
            color(self.paint_border, Color::RED),
            self.paint_background.then(|| Paint::Color(Color::GREEN)),
        );
        paint_at_scale_1x(g, 0, 0, width, height, &mut |g, x, y, w, h, _| {
            const GAP: i32 = 3;
            g.set_color(Color::MAGENTA);
            g.draw_rect(x - GAP, y - GAP, w + GAP * 2 - 1, h + GAP * 2 - 1);
        });
        fuu::reset_rendering_hints(g, old);
    }
}
