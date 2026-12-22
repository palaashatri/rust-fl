//! JIDE range sliders (port of `FlatRangeSliderTest`).

use super::prelude::*;
use flatlaf_jide_oss::RangeSlider;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub horizontal_range_slider: Component,
    pub horizontal_slider: Component,
    pub horizontal_range_slider2: Component,
    pub horizontal_slider2: Component,
    pub vertical_range_slider: Component,
    pub vertical_slider: Component,
    pub vertical_range_slider2: Component,
    pub vertical_slider2: Component,
    pub paint_tick: Component,
    pub paint_label: Component,
    pub slider_snap_to_ticks_check_box: Component,
    pub major_tick_spacing_spinner: Component,
    pub minor_tick_spacing_spinner: Component,
    pub slider_value_label: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let tabbed_pane_label = Component::label("");
        let horizontal_label = Component::label("");
        let horizontal_range_slider = RangeSlider::new(0, 100, 30, 80).component();
        let horizontal_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let horizontal_range_slider2 = RangeSlider::new(0, 100, 30, 80).component();
        let horizontal_slider2 = Component::slider(HORIZONTAL, 0, 100, 50);
        let vertical_label = Component::label("");
        let vertical_range_slider = RangeSlider::new(0, 100, 30, 80).component();
        let vertical_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let vertical_range_slider2 = RangeSlider::new(0, 100, 30, 80).component();
        let vertical_slider2 = Component::slider(HORIZONTAL, 0, 100, 50);
        let paint_tick = Component::check_box("");
        let paint_label = Component::check_box("");
        let slider_snap_to_ticks_check_box = Component::check_box("");
        let major_tick_spacing_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let minor_tick_spacing_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let slider_value_label = Component::label("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[left][240,left][fill]",
            "[fill][center][][][][grow,fill][]",
        )));
        tabbed_pane_label.set_text("RangeSlider:");
        this.add_to(tabbed_pane_label, "cell 0 0");
        horizontal_label.set_text("Horizontal");
        this.add_to(horizontal_label, "cell 0 1");
        horizontal_range_slider.set_prop("majorTickSpacing", 10);
        horizontal_range_slider.set_prop("minorTickSpacing", 5);
        horizontal_range_slider.set_prop("paintTicks", true);
        horizontal_range_slider.set_prop("paintLabels", true);
        this.add_to(horizontal_range_slider, "cell 1 1,growx");
        horizontal_slider.set_prop("minorTickSpacing", 5);
        horizontal_slider.set_prop("paintTicks", true);
        horizontal_slider.set_prop("majorTickSpacing", 10);
        horizontal_slider.set_prop("paintLabels", true);
        horizontal_slider.set_value(30);
        this.add_to(horizontal_slider, "cell 1 2,growx");
        this.add_to(horizontal_range_slider2, "cell 1 3,growx");
        horizontal_slider2.set_value(30);
        this.add_to(horizontal_slider2, "cell 1 4,growx");
        vertical_label.set_text("Vertical");
        this.add_to(vertical_label, "cell 0 5,aligny top,growy 0");
        vertical_range_slider.set_orientation(VERTICAL);
        vertical_range_slider.set_prop("majorTickSpacing", 10);
        vertical_range_slider.set_prop("minorTickSpacing", 5);
        vertical_range_slider.set_prop("paintTicks", true);
        vertical_range_slider.set_prop("paintLabels", true);
        this.add_to(vertical_range_slider, "cell 1 5,alignx left,growx 0");
        vertical_slider.set_prop("minorTickSpacing", 5);
        vertical_slider.set_prop("paintTicks", true);
        vertical_slider.set_prop("majorTickSpacing", 10);
        vertical_slider.set_prop("paintLabels", true);
        vertical_slider.set_orientation(VERTICAL);
        vertical_slider.set_value(30);
        this.add_to(vertical_slider, "cell 1 5");
        vertical_range_slider2.set_orientation(VERTICAL);
        this.add_to(vertical_range_slider2, "cell 1 5");
        vertical_slider2.set_orientation(VERTICAL);
        vertical_slider2.set_value(30);
        this.add_to(vertical_slider2, "cell 1 5");
        paint_tick.set_text("PaintTicks");
        paint_tick.set_mnemonic('T');
        paint_tick.set_selected(true);
        this.add_to(paint_tick, "cell 0 6 3 1");
        paint_label.set_text("PaintLabels");
        paint_label.set_mnemonic('L');
        paint_label.set_selected(true);
        this.add_to(paint_label, "cell 0 6 3 1");
        slider_snap_to_ticks_check_box.set_text("snap to ticks");
        this.add_to(slider_snap_to_ticks_check_box, "cell 0 6 3 1");
        major_tick_spacing_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(10, Some(0), Some(100), 5)));
        this.add_to(major_tick_spacing_spinner, "cell 0 6 3 1");
        minor_tick_spacing_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(5, Some(0), Some(100), 5)));
        this.add_to(minor_tick_spacing_spinner, "cell 0 6 3 1");
        slider_value_label.set_text("slider value");
        this.add_to(slider_value_label, "cell 0 6 3 1");
        Form {
            this,
            horizontal_range_slider,
            horizontal_slider,
            horizontal_range_slider2,
            horizontal_slider2,
            vertical_range_slider,
            vertical_slider,
            vertical_range_slider2,
            vertical_slider2,
            paint_tick,
            paint_label,
            slider_snap_to_ticks_check_box,
            major_tick_spacing_spinner,
            minor_tick_spacing_spinner,
            slider_value_label,
        }
    }
}

pub struct FlatRangeSliderTest {
    form: Form,
}

impl Deref for FlatRangeSliderTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatRangeSliderTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [paint_tick] => paint_ticks);
        connect!(self, on_action, [paint_label] => paint_labels);
        connect!(self, on_action, [slider_snap_to_ticks_check_box] => slider_snap_to_ticks_changed);
        connect!(self, on_change, [major_tick_spacing_spinner] => major_thick_spacing_changed);
        connect!(self, on_change, [minor_tick_spacing_spinner] => minor_thick_spacing_changed);
    }
}

impl FlatRangeSliderTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatRangeSliderTest> {
        let t = Rc::new(FlatRangeSliderTest { form: Form::new(test_panel()) });
        t.connect();
        for slider in t.all_sliders() {
            let this = t.clone();
            slider.on_change(move |c| this.slider_changed(c));
        }
        t
    }
    fn directional_sliders(&self) -> [Component; 4] {
        [self.horizontal_range_slider, self.vertical_range_slider, self.horizontal_slider, self.vertical_slider]
    }
    fn all_sliders(&self) -> impl Iterator<Item = Component> {
        self.directional_sliders().into_iter().chain([self.horizontal_range_slider2, self.vertical_range_slider2, self.horizontal_slider2, self.vertical_slider2])
    }
    fn slider_changed(&self, slider: Component) {
        let adjusting = slider.range().adjusting;
        self.slider_value_label.set_text(&match RangeSlider::of(slider) {
            Some(s) => format!("{} - {}  {adjusting}", s.low_value(), s.high_value()),
            None => format!("{}  {adjusting}", slider.value()),
        });
    }
    fn paint_labels(&self) {
        let selected = self.paint_label.is_selected();
        self.directional_sliders().iter().for_each(|s| s.set_prop("paintLabels", selected));
    }
    fn paint_ticks(&self) {
        let selected = self.paint_tick.is_selected();
        self.directional_sliders().iter().for_each(|s| s.set_prop("paintTicks", selected));
    }
    fn slider_snap_to_ticks_changed(&self) {
        let snap_to_ticks = self.slider_snap_to_ticks_check_box.is_selected();
        self.all_sliders().for_each(|s| s.set_prop("snapToTicks", snap_to_ticks));
    }
    fn major_thick_spacing_changed(&self) {
        let spacing = self.major_tick_spacing_spinner.spinner_value().as_int().unwrap_or(0);
        self.directional_sliders().iter().for_each(|s| s.set_prop("majorTickSpacing", spacing));
    }
    fn minor_thick_spacing_changed(&self) {
        let spacing = self.minor_tick_spacing_spinner.spinner_value().as_int().unwrap_or(0);
        self.directional_sliders().iter().for_each(|s| s.set_prop("minorTickSpacing", spacing));
    }
}
