//! Arrows painted at different scale factors (port of `FlatPaintingArrowsTest`).

use super::prelude::*;
use flatlaf::defaults::value::UIColor;
use flatlaf::ui::flat::arrow_button::{ArrowStyle, FlatArrowButtonUI, DEFAULT_ARROW_WIDTH};
use flatlaf::ui::flat_ui_utils as fuu;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub scroll_pane: Component,
    pub panel: Component,
    pub arrow_painter5: Component,
    pub arrow_painter6: Component,
    pub arrow_painter7: Component,
    pub arrow_painter8: Component,
    pub arrow_painter13: Component,
    pub arrow_painter14: Component,
    pub arrow_painter15: Component,
    pub arrow_painter16: Component,
    pub scale_slider: Component,
    pub pixels_check_box: Component,
    pub vector_check_box: Component,
    pub pixels_scale_label: Component,
    pub pixels_scale_slider: Component,
    pub arrow_width_spinner: Component,
    pub arrow_height_spinner: Component,
    pub arrow_size_spinner: Component,
    pub arrow_thickness_spinner: Component,
    pub offset_spinner: Component,
    pub button_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let scroll_pane = Component::new(Kind::ScrollPane);
        let panel = test_panel();
        let arrow_painter1 = arrow_painter();
        let arrow_painter2 = arrow_painter();
        let arrow_painter3 = arrow_painter();
        let arrow_painter4 = arrow_painter();
        let panel2 = Component::panel(FlowLayout::centered());
        let arrow_painter5 = arrow_painter();
        let arrow_painter6 = arrow_painter();
        let panel3 = Component::panel(FlowLayout::centered());
        let arrow_painter7 = arrow_painter();
        let arrow_painter8 = arrow_painter();
        let arrow_painter9 = arrow_painter();
        let arrow_painter10 = arrow_painter();
        let arrow_painter11 = arrow_painter();
        let arrow_painter12 = arrow_painter();
        let panel4 = Component::panel(FlowLayout::centered());
        let arrow_painter13 = arrow_painter();
        let arrow_painter14 = arrow_painter();
        let panel5 = Component::panel(FlowLayout::centered());
        let arrow_painter15 = arrow_painter();
        let arrow_painter16 = arrow_painter();
        let panel1 = Component::panel(FlowLayout::centered());
        let scale_label = Component::label("");
        let scale_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let pixels_check_box = Component::check_box("");
        let vector_check_box = Component::check_box("");
        let pixels_scale_label = Component::label("");
        let pixels_scale_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let panel55 = Component::panel(FlowLayout::centered());
        let arrow_width_label = Component::label("");
        let arrow_width_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let arrow_height_label = Component::label("");
        let arrow_height_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let arrow_size_label = Component::label("");
        let arrow_size_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let arrow_thickness_label = Component::label("");
        let arrow_thickness_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let offset_label = Component::label("");
        let offset_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let button_check_box = Component::check_box("");
        this.set_layout(Some(BorderLayout::new(0, 0)));
        scroll_pane.set_border(None);
        panel.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[fill][fill][fill][fill][fill][fill]",
            "para[][]",
        )));
        panel.add_to(arrow_painter1, "cell 0 0,align left top,grow 0 0");
        arrow(arrow_painter2, |p| p.direction = fuu::NORTH);
        panel.add_to(arrow_painter2, "cell 1 0,align left top,grow 0 0");
        arrow(arrow_painter3, |p| p.direction = fuu::WEST);
        panel.add_to(arrow_painter3, "cell 2 0,align left top,grow 0 0");
        arrow(arrow_painter4, |p| p.direction = fuu::EAST);
        panel.add_to(arrow_painter4, "cell 3 0,align left top,grow 0 0");
        panel2.set_layout(Some(BoxLayout::vertical()));
        arrow(arrow_painter5, |p| { p.direction = fuu::NORTH; p.h = 10; p.half_height = true; p.y_offset = 1.0; });
        panel2.add(arrow_painter5);
        arrow(arrow_painter6, |p| { p.h = 10; p.half_height = true; p.y_offset = -1.0; });
        panel2.add(arrow_painter6);
        panel.add_to(panel2, "cell 4 0,align left top,grow 0 0");
        panel3.set_layout(Some(BoxLayout::horizontal()));
        arrow(arrow_painter7, |p| { p.direction = fuu::WEST; p.w = 10; p.half_width = true; p.x_offset = 1.0; });
        panel3.add(arrow_painter7);
        arrow(arrow_painter8, |p| { p.direction = fuu::EAST; p.w = 10; p.half_width = true; p.x_offset = -1.0; });
        panel3.add(arrow_painter8);
        panel.add_to(panel3, "cell 5 0,align left top,grow 0 0");
        arrow(arrow_painter9, |p| p.chevron = false);
        panel.add_to(arrow_painter9, "cell 0 1,align left top,grow 0 0");
        arrow(arrow_painter10, |p| { p.direction = fuu::NORTH; p.chevron = false; });
        panel.add_to(arrow_painter10, "cell 1 1,align left top,grow 0 0");
        arrow(arrow_painter11, |p| { p.direction = fuu::WEST; p.chevron = false; });
        panel.add_to(arrow_painter11, "cell 2 1,align left top,grow 0 0");
        arrow(arrow_painter12, |p| { p.direction = fuu::EAST; p.chevron = false; });
        panel.add_to(arrow_painter12, "cell 3 1,align left top,grow 0 0");
        panel4.set_layout(Some(BoxLayout::vertical()));
        arrow(arrow_painter13, |p| { p.direction = fuu::NORTH; p.h = 10; p.chevron = false; p.half_height = true; p.y_offset = 1.0; });
        panel4.add(arrow_painter13);
        arrow(arrow_painter14, |p| { p.h = 10; p.chevron = false; p.half_height = true; p.y_offset = -1.0; });
        panel4.add(arrow_painter14);
        panel.add_to(panel4, "cell 4 1,align left top,grow 0 0");
        panel5.set_layout(Some(BoxLayout::horizontal()));
        arrow(arrow_painter15, |p| { p.direction = fuu::WEST; p.w = 10; p.chevron = false; p.half_width = true; p.x_offset = 1.0; });
        panel5.add(arrow_painter15);
        arrow(arrow_painter16, |p| { p.direction = fuu::EAST; p.w = 10; p.chevron = false; p.half_width = true; p.x_offset = -1.0; });
        panel5.add(arrow_painter16);
        panel.add_to(panel5, "cell 5 1,align left top,grow 0 0");
        scroll_pane.set_viewport_view(Some(panel));
        this.add_to(scroll_pane, BORDER_CENTER);
        panel1.set_layout(Some(MigLayout::new(
            "flowy,hidemode 3",
            "[fill][grow,fill]para[fill][fill][fill]",
            "[][]",
        )));
        scale_label.set_text("Scale:");
        scale_label.set_label_for(Some(scale_slider));
        scale_label.set_mnemonic('S');
        panel1.add_to(scale_label, "cell 0 0");
        scale_slider.set_prop("maximum", 64);
        scale_slider.set_value(16);
        scale_slider.set_prop("paintTicks", true);
        scale_slider.set_prop("majorTickSpacing", 8);
        scale_slider.set_prop("paintLabels", true);
        scale_slider.set_prop("minorTickSpacing", 1);
        scale_slider.set_prop("snapToTicks", true);
        panel1.add_to(scale_slider, "cell 1 0");
        pixels_check_box.set_text("pixels");
        pixels_check_box.set_mnemonic('P');
        pixels_check_box.set_selected(true);
        panel1.add_to(pixels_check_box, "cell 2 0");
        vector_check_box.set_text("vector");
        vector_check_box.set_mnemonic('V');
        vector_check_box.set_selected(true);
        panel1.add_to(vector_check_box, "cell 2 0");
        pixels_scale_label.set_text("Scale:");
        pixels_scale_label.set_label_for(Some(pixels_scale_slider));
        pixels_scale_label.set_mnemonic('C');
        panel1.add_to(pixels_scale_label, "cell 3 0");
        pixels_scale_slider.set_prop("minimum", 100);
        pixels_scale_slider.set_prop("maximum", 600);
        pixels_scale_slider.set_prop("minorTickSpacing", 25);
        pixels_scale_slider.set_prop("majorTickSpacing", 100);
        pixels_scale_slider.set_prop("snapToTicks", true);
        pixels_scale_slider.set_prop("paintTicks", true);
        pixels_scale_slider.set_prop("paintLabels", true);
        panel1.add_to(pixels_scale_slider, "cell 4 0");
        panel55.set_border(titled_border("Arrow Control"));
        panel55.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][fill]unrel[fill][fill]unrel[fill][fill]unrel[fill][fill]unrel[fill][fill]unrel[fill]",
            "[]",
        )));
        arrow_width_label.set_text("Width:");
        panel55.add_to(arrow_width_label, "cell 0 0");
        arrow_width_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(20, Some(0), None, 1)));
        panel55.add_to(arrow_width_spinner, "cell 1 0");
        arrow_height_label.set_text("Height:");
        panel55.add_to(arrow_height_label, "cell 2 0");
        arrow_height_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(20, Some(0), None, 1)));
        panel55.add_to(arrow_height_spinner, "cell 3 0");
        arrow_size_label.set_text("Arrow Size:");
        panel55.add_to(arrow_size_label, "cell 4 0");
        arrow_size_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(9, Some(2), None, 1)));
        panel55.add_to(arrow_size_spinner, "cell 5 0");
        arrow_thickness_label.set_text("Arrow Thickness:");
        panel55.add_to(arrow_thickness_label, "cell 6 0");
        arrow_thickness_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::float(1.0, Some(0.25), None, 0.25)));
        panel55.add_to(arrow_thickness_spinner, "cell 7 0");
        offset_label.set_text("Offset:");
        panel55.add_to(offset_label, "cell 8 0");
        offset_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::float(1.0, None, None, 0.05)));
        panel55.add_to(offset_spinner, "cell 9 0");
        button_check_box.set_text("FlatArrowButton");
        panel55.add_to(button_check_box, "cell 10 0,alignx left,growx 0");
        panel1.add_to(panel55, "cell 0 1 5 1");
        this.add_to(panel1, NORTH);
        Form {
            this,
            scroll_pane,
            panel,
            arrow_painter5,
            arrow_painter6,
            arrow_painter7,
            arrow_painter8,
            arrow_painter13,
            arrow_painter14,
            arrow_painter15,
            arrow_painter16,
            scale_slider,
            pixels_check_box,
            vector_check_box,
            pixels_scale_label,
            pixels_scale_slider,
            arrow_width_spinner,
            arrow_height_spinner,
            arrow_size_spinner,
            arrow_thickness_spinner,
            offset_spinner,
            button_check_box,
        }
    }
}

pub struct FlatPaintingArrowsTest {
    form: Form,
}

impl Deref for FlatPaintingArrowsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatPaintingArrowsTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_change, [scale_slider] => scale_changed);
        connect!(self, on_action, [pixels_check_box, vector_check_box] => pixels_changed);
        connect!(self, on_change, [pixels_scale_slider] => pixels_scale_changed);
        connect!(self, on_change, [arrow_width_spinner, arrow_height_spinner, arrow_size_spinner, arrow_thickness_spinner] => arrow_size_changed);
        connect!(self, on_change, [offset_spinner] => offset_changed);
        connect!(self, on_action, [button_check_box] => arrow_button_changed);
    }
}

impl FlatPaintingArrowsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatPaintingArrowsTest> {
        let t = Rc::new(FlatPaintingArrowsTest { form: Form::new(Component::panel(FlowLayout::centered())) });
        t.connect();
        set_slider_labels(t.pixels_scale_slider, scale_labels());
        set_unit_increment(t.scroll_pane, 25);
        t.scale_changed();
        t.pixels_changed();
        t
    }
    fn update_arrows(&self, f: impl Fn(&mut Arrow)) {
        for_each_component(self.panel, &mut |c| arrow(c, &f));
        self.panel.repaint();
    }
    fn scale_changed(&self) {
        let scale = self.scale_slider.value().max(1);
        self.update_arrows(|p| p.scale = scale);
    }
    fn pixels_changed(&self) {
        let paint_pixels = self.pixels_check_box.is_selected();
        let paint_vector = self.vector_check_box.is_selected();
        self.vector_check_box.set_enabled(paint_pixels);
        self.update_arrows(|p| {
            p.paint_pixels = paint_pixels;
            p.paint_vector = paint_vector;
        });
    }
    fn pixels_scale_changed(&self) {
        let scale = self.pixels_scale_slider.value() as f32 / 100.0;
        self.update_arrows(|p| p.paint_pixels_scale = scale);
    }
    fn arrow_size_changed(&self) {
        let int = |spinner: Component| spinner.spinner_value().as_int().unwrap_or_default();
        let (width, height) = (int(self.arrow_width_spinner), int(self.arrow_height_spinner));
        let arrow_size = int(self.arrow_size_spinner);
        let thickness = self.arrow_thickness_spinner.spinner_value().as_float().unwrap_or(1.0);
        self.update_arrows(|p| {
            p.w = if p.half_width { width / 2 } else { width };
            p.h = if p.half_height { height / 2 } else { height };
            p.arrow_size = arrow_size;
            p.arrow_thickness = thickness;
        });
    }
    fn offset_changed(&self) {
        let offset = self.offset_spinner.spinner_value().as_float().unwrap_or_default();
        arrow(self.arrow_painter5, |p| p.y_offset = offset);
        arrow(self.arrow_painter6, |p| p.y_offset = -offset);
        arrow(self.arrow_painter7, |p| p.x_offset = offset);
        arrow(self.arrow_painter8, |p| p.x_offset = -offset);
        arrow(self.arrow_painter13, |p| p.y_offset = offset);
        arrow(self.arrow_painter14, |p| p.y_offset = -offset);
        arrow(self.arrow_painter15, |p| p.x_offset = offset);
        arrow(self.arrow_painter16, |p| p.x_offset = -offset);
        self.panel.repaint();
    }
    fn arrow_button_changed(&self) {
        let button = self.button_check_box.is_selected();
        self.update_arrows(|p| p.button = button);
    }
}

const ARROW: &str = "arrow";

#[derive(Clone)]
struct Arrow {
    w: i32,
    h: i32,
    direction: i32,
    chevron: bool,
    x_offset: f32,
    y_offset: f32,
    half_width: bool,
    half_height: bool,
    /// paint an arrow button in addition
    button: bool,
    arrow_size: i32,
    arrow_thickness: f32,
    scale: i32,
    paint_pixels: bool,
    paint_vector: bool,
    paint_pixels_scale: f32,
}

/// Creates a component that paints an arrow, which may be modified with [`arrow`].
fn arrow_painter() -> Component {
    let a = Arrow {
        w: 20,
        h: 20,
        direction: fuu::SOUTH,
        chevron: true,
        x_offset: 0.0,
        y_offset: 0.0,
        half_width: false,
        half_height: false,
        button: false,
        arrow_size: DEFAULT_ARROW_WIDTH,
        arrow_thickness: 1.0,
        scale: 4,
        paint_pixels: false,
        paint_vector: false,
        paint_pixels_scale: 1.0,
    };
    let a = Rc::new(RefCell::new(a));
    let (size, painter) = (a.clone(), a.clone());
    let c = painted_component(0, 0, move |g, c| painter.borrow().clone().paint(g, c));
    c.set_size_filter(move |_, kind, d| {
        let a = size.borrow();
        if matches!(kind, SizeKind::Maximum) { d } else { Dimension::new(scale(a.w * a.scale), scale(a.h * a.scale)) }
    });
    c.put_client_property(ARROW, Value::Object(a));
    c
}

/// Modifies the arrow of a component (if it has one).
fn arrow(c: Component, f: impl FnOnce(&mut Arrow)) {
    if let Some(a) = c.client_property(ARROW).as_object::<RefCell<Arrow>>() {
        f(&mut a.borrow_mut());
        c.revalidate();
    }
}

impl Arrow {
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let old = fuu::set_rendering_hints(g);
        let (width, height) = (scale(self.w), scale(self.h));
        let zoom = self.scale as f32;
        if !self.paint_pixels {
            // paint arrow as vector
            g.with_saved(|g| {
                g.scale(zoom, zoom);
                self.paint_arrow(g, Color::BLUE, width, height);
            });
        } else {
            // paint arrow to an image and draw enlarged image
            let s = self.paint_pixels_scale;
            let size = |i: i32| (i as f32 * s).round().max(1.0) as u32;
            let image = Image::paint(size(width), size(height), |g| {
                fuu::set_rendering_hints(g);
                g.scale(s, s);
                self.paint_arrow(g, Color::BLUE, width, height);
            });
            if let Some(image) = image {
                g.draw_image_scaled(&image, 0.0, 0.0, c.width() as f32, c.height() as f32);
            }
            if self.paint_vector {
                g.with_saved(|g| {
                    g.scale(zoom, zoom);
                    self.paint_arrow(g, Color::from_argb(0xa0ff0000), width, height);
                });
            }
        }
        paint_pixel_grid(g, c, zoom / self.paint_pixels_scale);
        fuu::reset_rendering_hints(g, old);
    }
    fn paint_arrow(&self, g: &mut Graphics2D, color: Color, width: i32, height: i32) {
        g.set_color(color);
        fuu::paint_arrow(g, 0, 0, width, height, self.direction, self.chevron, self.arrow_size, self.arrow_thickness, self.x_offset, self.y_offset);
        if self.button {
            let style = ArrowStyle { arrow_type: (!self.chevron).then(|| "triangle".to_string()), foreground: Some(UIColor::plain(Color::BLACK)), ..ArrowStyle::default() };
            let ui = FlatArrowButtonUI::new(self.direction, style);
            ui.arrow_width.set(self.arrow_size);
            ui.x_offset.set(self.x_offset);
            ui.y_offset.set(self.y_offset);
            let button = ui.into_component();
            button.set_size(width, height);
            button.paint(g);
            button.dispose();
        }
    }
}
