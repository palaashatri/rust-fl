//! Components with a bounded range (`JScrollBar`, `JSlider`, `JProgressBar`) and separators.

use std::cell::RefCell;
use std::rc::Rc;

use super::constants::*;
use crate::defaults::value::Value;
use crate::style_fields;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::util::geom::Dimension;

style_fields! {
    /// Properties of scroll bars.
    pub struct ScrollBarProps {
        "value" value: i32 = 0,
        "visibleAmount" extent: i32 = 10,
        "minimum" minimum: i32 = 0,
        "maximum" maximum: i32 = 100,
        "valueIsAdjusting" adjusting: bool = false,
        "orientation" orientation: i32 = VERTICAL,
        "unitIncrement" unit_increment: i32 = 1,
        "blockIncrement" block_increment: i32 = 10,
    }
}

style_fields! {
    /// Properties of sliders.
    pub struct SliderProps {
        "value" value: i32 = 50,
        "extent" extent: i32 = 0,
        "minimum" minimum: i32 = 0,
        "maximum" maximum: i32 = 100,
        "valueIsAdjusting" adjusting: bool = false,
        "orientation" orientation: i32 = HORIZONTAL,
        "inverted" inverted: bool = false,
        "majorTickSpacing" major_tick_spacing: i32 = 0,
        "minorTickSpacing" minor_tick_spacing: i32 = 0,
        "snapToTicks" snap_to_ticks: bool = false,
        "paintTicks" paint_ticks: bool = false,
        "paintTrack" paint_track: bool = true,
        "paintLabels" paint_labels: bool = false,
    }
}

style_fields! {
    /// Properties of progress bars.
    pub struct ProgressBarProps {
        "value" value: i32 = 0,
        "extent" extent: i32 = 0,
        "minimum" minimum: i32 = 0,
        "maximum" maximum: i32 = 100,
        "valueIsAdjusting" adjusting: bool = false,
        "orientation" orientation: i32 = HORIZONTAL,
        "indeterminate" indeterminate: bool = false,
        "stringPainted" string_painted: bool = false,
        "string" string: Option<String> = None,
        "borderPainted" border_painted: bool = true,
    }
}

style_fields! {
    /// Properties of separators.
    pub struct SeparatorProps {
        "orientation" orientation: i32 = HORIZONTAL,
        "separatorSize" separator_size: Option<Dimension> = None,
    }
}

/// The values of a `BoundedRangeModel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Range {
    pub value: i32,
    pub extent: i32,
    pub min: i32,
    pub max: i32,
    pub adjusting: bool,
}

impl Range {
    fn normalized(mut self) -> Range {
        self.min = self.min.min(self.max);
        self.max = self.max.max(self.value);
        self.min = self.min.min(self.value);
        if self.extent as i64 + self.value as i64 > self.max as i64 {
            self.extent = self.max - self.value;
        }
        self.extent = self.extent.max(0);
        self
    }
}

fn extent_name(c: Component) -> &'static str {
    if c.kind() == Kind::ScrollBar {
        "visibleAmount"
    } else {
        "extent"
    }
}

impl Component {
    /// Creates a scroll bar.
    pub fn scroll_bar(orientation: i32, value: i32, extent: i32, min: i32, max: i32) -> Component {
        let c = Component::new(Kind::ScrollBar);
        c.set_orientation(orientation);
        c.set_range(Range { value, extent, min, max, adjusting: false });
        c
    }
    /// Creates a slider.
    pub fn slider(orientation: i32, min: i32, max: i32, value: i32) -> Component {
        let c = Component::new(Kind::Slider);
        c.set_orientation(orientation);
        c.set_range(Range { value, extent: 0, min, max, adjusting: false });
        c
    }
    /// Creates a progress bar.
    pub fn progress_bar(orientation: i32, min: i32, max: i32) -> Component {
        let c = Component::new(Kind::ProgressBar);
        c.set_orientation(orientation);
        c.set_range(Range { value: min, extent: 0, min, max, adjusting: false });
        c
    }
    pub fn separator(orientation: i32) -> Component {
        let c = Component::new(Kind::Separator);
        c.set_orientation(orientation);
        c
    }

    /// Orientation (`HORIZONTAL` or `VERTICAL`) of scroll bars, sliders, separators, tool bars, ...
    pub fn orientation(self) -> i32 {
        self.prop_int("orientation")
    }
    pub fn set_orientation(self, o: i32) {
        self.set_prop("orientation", o);
    }
    pub fn is_horizontal(self) -> bool {
        self.orientation() == HORIZONTAL
    }

    /// The bounded range values.
    pub fn range(self) -> Range {
        Range {
            value: self.prop_int("value"),
            extent: self.prop_int(extent_name(self)),
            min: self.prop_int("minimum"),
            max: self.prop_int("maximum"),
            adjusting: self.prop_bool("valueIsAdjusting"),
        }
    }
    /// Sets all bounded range values at once.
    pub fn set_range(self, r: Range) {
        let old = self.range();
        let new = r.normalized();
        if old == new {
            return;
        }
        let Some(p) = self.with(|d| d.props.clone()) else { return };
        let _ = p.apply("value", &Value::Int(new.value));
        let _ = p.apply(extent_name(self), &Value::Int(new.extent));
        let _ = p.apply("minimum", &Value::Int(new.min));
        let _ = p.apply("maximum", &Value::Int(new.max));
        let _ = p.apply("valueIsAdjusting", &Value::Bool(new.adjusting));
        if let Some(ui) = self.ui() {
            ui.property_change(self, "value", &Value::Int(old.value), &Value::Int(new.value));
        }
        self.fire(ListenerKind::Change);
        self.repaint();
    }
    /// Value of a scroll bar, slider or progress bar.
    pub fn value(self) -> i32 {
        self.prop_int("value")
    }
    pub fn set_value(self, v: i32) {
        let mut r = self.range();
        let v = v.min(i32::MAX - r.extent).max(r.min);
        r.value = if v + r.extent > r.max { r.max - r.extent } else { v };
        self.set_range(r);
    }
    pub fn set_minimum(self, v: i32) {
        let mut r = self.range();
        r.max = r.max.max(v);
        r.value = r.value.max(v);
        r.extent = r.extent.min(r.max - r.value);
        r.min = v;
        self.set_range(r);
    }
    pub fn set_maximum(self, v: i32) {
        let mut r = self.range();
        r.min = r.min.min(v);
        r.extent = r.extent.min(v - r.min);
        r.value = r.value.min(v - r.extent);
        r.max = v;
        self.set_range(r);
    }
    pub fn set_extent(self, v: i32) {
        let mut r = self.range();
        r.extent = v.max(0);
        self.set_range(r);
    }
    pub fn set_value_adjusting(self, v: bool) {
        let mut r = self.range();
        r.adjusting = v;
        self.set_range(r);
    }
    /// `JProgressBar.getPercentComplete()`
    pub fn percent_complete(self) -> f64 {
        let r = self.range();
        let span = r.max as f64 - r.min as f64;
        if span == 0.0 {
            0.0
        } else {
            (r.value as f64 - r.min as f64) / span
        }
    }
    /// `JProgressBar.getString()`
    pub fn progress_string(self) -> String {
        self.prop_str("string").unwrap_or_else(|| format!("{}%", (self.percent_complete() * 100.0).round_ties_even() as i64))
    }
}

/// Labels of a slider (value, label component), stored as slider model.
#[derive(Default)]
pub struct SliderLabels(pub RefCell<Vec<(i32, Component)>>);

/// Sets the labels painted below or beside a slider (`JSlider.setLabelTable()`).
pub fn set_slider_labels(slider: Component, labels: Vec<(i32, Component)>) {
    if let Some(old) = slider.model::<SliderLabels>() {
        for (_, l) in old.0.take() {
            l.dispose();
        }
    }
    for (_, l) in &labels {
        l.set_prop("horizontalAlignment", CENTER);
    }
    slider.set_model(Rc::new(SliderLabels(RefCell::new(labels))));
    slider.revalidate();
    slider.repaint();
}

/// `JSlider.createStandardLabels()`
pub fn create_standard_labels(slider: Component, increment: i32) -> Vec<(i32, Component)> {
    let r = slider.range();
    let mut v = Vec::new();
    if increment <= 0 {
        return v;
    }
    let mut i = r.min;
    while i <= r.max {
        let l = Component::new(Kind::Label);
        l.set_text(&i.to_string());
        v.push((i, l));
        i += increment;
    }
    v
}

/// Labels of a slider; standard labels are created if necessary.
pub fn slider_labels(slider: Component) -> Vec<(i32, Component)> {
    if slider.model::<SliderLabels>().is_none() {
        let major = slider.prop_int("majorTickSpacing");
        if major <= 0 || !slider.prop_bool("paintLabels") {
            return Vec::new();
        }
        let l = create_standard_labels(slider, major);
        slider.set_model(Rc::new(SliderLabels(RefCell::new(l))));
    }
    let labels = slider.model::<SliderLabels>().map(|m| m.0.borrow().clone()).unwrap_or_default();
    let enabled = slider.is_enabled();
    for (_, l) in &labels {
        // standard labels use font and foreground of the slider
        if l.font_prop().is_replaceable() {
            l.set_font_ex(slider.font(), true);
        }
        if l.foreground_prop().is_replaceable() {
            l.set_foreground_ex(slider.foreground(), true);
        }
        if l.is_enabled() != enabled {
            l.set_enabled(enabled);
        }
        let d = l.preferred_size();
        l.set_size(d.width, d.height);
    }
    labels
}

/// Scroll amount for one unit or block (`JScrollBar.getUnitIncrement(direction)`).
pub fn scroll_increment(sb: Component, direction: i32, block: bool) -> i32 {
    if let Some(i) = super::scroll::scroll_pane_increment(sb, direction, block) {
        return i;
    }
    sb.prop_int(if block { "blockIncrement" } else { "unitIncrement" })
}

/// Scrolls by one unit or block.
pub fn scroll(sb: Component, direction: i32, block: bool) {
    let inc = scroll_increment(sb, direction, block);
    let delta = if direction > 0 { inc } else { -inc };
    sb.set_value(sb.value().saturating_add(delta));
}
