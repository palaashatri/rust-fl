//! Color choosers (port of `FlatColorChooserUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::option_pane::apply_component_orientation;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::{FontMetrics, Graphics2D, Image};
use crate::swing::button::ButtonGroup;
use crate::swing::color_chooser::model;
use crate::swing::constants::{HORIZONTAL, TRAILING};
use crate::swing::layout::{BorderLayout, FlowAlign, FlowLayout, FnLayout, CENTER, SOUTH};
use crate::swing::spinner::NumberModel;
use crate::swing::text::Formatter;
use crate::ui::border::{Border, CompoundBorder, EmptyBorder, LineBorder};
use crate::ui::component::{Component, Kind};
use crate::ui::event::{Event, KeyEventKind, MouseEventKind};
use crate::ui::titled_border::TitledBorder;
use crate::ui::{add_event_handler, install_colors_and_font, with_ui, ComponentUI};
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::ui_scale::scale;
use crate::Color;

fn text(key: &str) -> String {
    ui_manager::get_string(key).unwrap_or_default()
}
fn mnemonic(key: &str) -> Option<char> {
    ui_manager::get_string(key).and_then(|s| s.parse::<u32>().ok()).and_then(char::from_u32)
}

//---- color models ----

/// Components of a color; each component is in the range 0 to 1. The last one is alpha
/// (or transparency).
type Values = [f32; 5];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColorModel {
    Hsv,
    Hsl,
    Rgb,
    Cmyk,
}

impl ColorModel {
    const ALL: [ColorModel; 4] = [ColorModel::Hsv, ColorModel::Hsl, ColorModel::Rgb, ColorModel::Cmyk];

    fn key(self) -> &'static str {
        match self {
            ColorModel::Hsv => "hsv",
            ColorModel::Hsl => "hsl",
            ColorModel::Rgb => "rgb",
            ColorModel::Cmyk => "cmyk",
        }
    }
    /// Names (UI keys) and maximum values of the components.
    fn components(self) -> &'static [(&'static str, i32)] {
        match self {
            ColorModel::Hsv => &[("hsvHue", 360), ("hsvSaturation", 100), ("hsvValue", 100), ("hsvTransparency", 100)],
            ColorModel::Hsl => &[("hslHue", 360), ("hslSaturation", 100), ("hslLightness", 100), ("hslTransparency", 100)],
            ColorModel::Rgb => &[("rgbRed", 255), ("rgbGreen", 255), ("rgbBlue", 255), ("rgbAlpha", 255)],
            ColorModel::Cmyk => &[("cmykCyan", 255), ("cmykMagenta", 255), ("cmykYellow", 255), ("cmykBlack", 255), ("cmykAlpha", 255)],
        }
    }
    /// Values of the components that are not changed by the vertical color strip.
    fn strip_values(self, selected: usize, v: &Values) -> Values {
        match self {
            ColorModel::Hsv => [v[0], 1.0, 1.0, 0.0, 0.0],
            ColorModel::Hsl => [v[0], 1.0, if selected == 2 { v[2] } else { 0.5 }, 0.0, 0.0],
            ColorModel::Rgb => [0.0, 0.0, 0.0, 1.0, 0.0],
            ColorModel::Cmyk => [0.0, 0.0, 0.0, v[3], 1.0],
        }
    }
    fn to_rgb(self, v: &Values) -> [f32; 3] {
        match self {
            ColorModel::Rgb => [v[0], v[1], v[2]],
            ColorModel::Hsv => hsv_to_rgb(v[0], v[1], v[2]),
            ColorModel::Hsl => {
                let value = v[2] + v[1] * v[2].min(1.0 - v[2]);
                hsv_to_rgb(v[0], if value > 0.0 { 2.0 * (1.0 - v[2] / value) } else { 0.0 }, value)
            }
            ColorModel::Cmyk => [0, 1, 2].map(|i| (1.0 - v[3]) * (1.0 - v[i])),
        }
    }
    fn alpha(self, v: &Values) -> f32 {
        match self {
            ColorModel::Hsv | ColorModel::Hsl => 1.0 - v[3],
            ColorModel::Rgb => v[3],
            ColorModel::Cmyk => v[4],
        }
    }
    fn from_color(self, c: Color) -> Values {
        let [r, g, b, a] = [c.r, c.g, c.b, c.a].map(|v| v as f32 / 255.0);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        match self {
            ColorModel::Rgb => [r, g, b, a, 0.0],
            ColorModel::Hsv => [hue(r, g, b), if max > 0.0 { (max - min) / max } else { 0.0 }, max, 1.0 - a, 0.0],
            ColorModel::Hsl => {
                let l = (max + min) / 2.0;
                let d = 1.0 - (2.0 * l - 1.0).abs();
                [hue(r, g, b), if d > 0.0 { ((max - min) / d).min(1.0) } else { 0.0 }, l, 1.0 - a, 0.0]
            }
            ColorModel::Cmyk => {
                if max == 0.0 {
                    [0.0, 0.0, 0.0, 1.0, a]
                } else {
                    [(max - r) / max, (max - g) / max, (max - b) / max, 1.0 - max, a]
                }
            }
        }
    }
    fn to_color(self, v: &Values) -> Color {
        let [r, g, b] = self.to_rgb(v);
        Color::from_floats(r, g, b, self.alpha(v))
    }
}

fn hue(r: f32, g: f32, b: f32) -> f32 {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    if d == 0.0 {
        return 0.0;
    }
    let h = if max == r {
        let h = (g - b) / d;
        if h < 0.0 {
            h + 6.0
        } else {
            h
        }
    } else if max == g {
        2.0 + (b - r) / d
    } else {
        4.0 + (r - g) / d
    };
    h / 6.0
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = (h - h.floor()) * 6.0;
    let f = h.fract();
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match h as i32 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// Converts between hex code and value of the color code field.
struct HexFormatter;

impl Formatter for HexFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6).map(|v| Value::Int(v as i32))
    }
    fn value_to_string(&self, v: &Value) -> String {
        format!("{:06x}", v.as_int().unwrap_or(0) & 0xffffff)
    }
    fn accepts(&self, text: &str) -> bool {
        text.len() <= 6 && text.chars().all(|c| c.is_ascii_hexdigit())
    }
}

//---- custom painted components ----

type Paint = Rc<dyn Fn(Component, &mut Graphics2D)>;

struct PaintUI {
    paint: Paint,
    size: Rc<dyn Fn() -> Dimension>,
    tooltip: Option<Rc<dyn Fn(i32, i32) -> Option<String>>>,
}

impl ComponentUI for PaintUI {
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        (self.paint)(c, g)
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let (d, i) = ((self.size)(), c.insets());
        Some(Dimension::new(d.width + i.width(), d.height + i.height()))
    }
    fn tooltip_text(&self, _c: Component, x: i32, y: i32) -> Option<String> {
        self.tooltip.as_ref().and_then(|t| t(x, y))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn painted(size: impl Fn() -> Dimension + 'static, paint: impl Fn(Component, &mut Graphics2D) + 'static, tooltip: Option<Rc<dyn Fn(i32, i32) -> Option<String>>>) -> Component {
    let c = Component::new_raw(Kind::Custom(""));
    let (paint, size): (Paint, Rc<dyn Fn() -> Dimension>) = (Rc::new(paint), Rc::new(size));
    c.set_ui_factory(move |_| Rc::new(PaintUI { paint: paint.clone(), size: size.clone(), tooltip: tooltip.clone() }));
    c
}

/// Shows a component in its preferred size in the center (`javax.swing.colorchooser.CenterLayout`).
fn centered(child: Component) -> Component {
    let p = Component::panel(Rc::new(FnLayout(
        move |p: Component| {
            let (d, i) = (child.preferred_size(), p.insets());
            Dimension::new(d.width + i.width(), d.height + i.height())
        },
        move |p: Component| {
            let (d, i) = (child.preferred_size(), p.insets());
            child.set_bounds_xywh((p.width() - d.width + i.left - i.right) / 2, (p.height() - d.height + i.top - i.bottom) / 2, d.width, d.height);
        },
    )));
    p.add(child);
    p
}

//---- swatches ----

const SWATCH_COLUMNS: i32 = 31;
const SWATCH_ROWS: i32 = 9;
const RECENT_COLUMNS: i32 = 5;
const RECENT_ROWS: i32 = 7;
const GAP: i32 = 1;

/// Color of a swatch. The first column contains gray colors. All others contain web colors:
/// the hue changes with the column; the first rows contain bright and the last rows dark colors.
fn swatch_color(column: i32, row: i32) -> Color {
    if column == 0 {
        let v = [255, 204, 204, 153, 153, 102, 102, 51, 0][row as usize];
        return Color::rgb(v, v, v);
    }
    if (column, row) == (SWATCH_COLUMNS - 1, SWATCH_ROWS - 1) {
        return Color::rgb(51, 51, 51);
    }
    // walk from cyan via blue, magenta, red, yellow and green back to cyan
    let i = column - 1;
    let v = (i % 5) * 51;
    let (up, down) = (v, 255 - v);
    let rgb = match i / 5 {
        0 => [0, down, 255],
        1 => [up, 0, 255],
        2 => [255, 0, down],
        3 => [255, up, 0],
        4 => [down, 255, 0],
        _ => [0, 255, up],
    };
    let level = 51 * (4 - row).abs();
    let [r, g, b] = rgb.map(|v: i32| if row < 4 { v.max(level) } else { v.min(255 - level) } as u8);
    Color::rgb(r, g, b)
}

/// Panel with swatches (`SwatchPanel`).
fn swatch_panel(chooser: Component, size_key: &str, columns: i32, rows: i32, color: Rc<dyn Fn(i32) -> Color>) -> Component {
    let size = ui_manager::get_dimension(size_key).unwrap_or(Dimension::new(16, 16));
    let (sw, sh) = (size.width, size.height);
    let selected = Rc::new(Cell::new((0, 0)));
    let at = move |x: i32, y: i32| {
        let (c, r) = (x.div_euclid(sw + GAP), y.div_euclid(sh + GAP));
        ((0..columns).contains(&c) && (0..rows).contains(&r)).then_some((c, r))
    };
    let (col, sel) = (color.clone(), selected.clone());
    let paint = move |p: Component, g: &mut Graphics2D| {
        g.set_color(Color::WHITE);
        g.fill_rect(0, 0, p.width(), p.height());
        let ltr = p.is_left_to_right();
        for r in 0..rows {
            for c in 0..columns {
                let color = col(r * columns + c);
                let x = (if ltr { c } else { columns - 1 - c }) * (sw + GAP);
                let y = r * (sh + GAP);
                g.set_color(color);
                g.fill_rect(x, y, sw, sh);
                g.set_color(Color::BLACK);
                g.fill_rect(x + sw - 1, y, 1, sh);
                g.fill_rect(x, y + sh - 1, sw, 1);
                if sel.get() == (c, r) && p.has_focus() {
                    let dark = color.red() + color.green() + color.blue() < 380;
                    g.set_color(if dark { Color::WHITE } else { Color::BLACK });
                    g.draw_rect(x, y, sw - 1, sh - 1);
                    g.draw_line(x, y, x + sw - 1, y + sh - 1);
                    g.draw_line(x, y + sh - 1, x + sw - 1, y);
                }
            }
        }
    };
    let col = color.clone();
    let tooltip: Rc<dyn Fn(i32, i32) -> Option<String>> = Rc::new(move |x, y| at(x, y).map(|(c, r)| col(r * columns + c)).map(|c| format!("{}, {}, {}", c.r, c.g, c.b)));
    let p = painted(move || Dimension::new(columns * (sw + GAP) - GAP, rows * (sh + GAP) - GAP), paint, Some(tooltip));
    p.set_focusable(true);
    add_event_handler(
        p,
        Rc::new(move |p, e| {
            match e {
                Event::Mouse(e) if e.kind == MouseEventKind::Pressed && e.is_left() => {
                    let Some((mut c, r)) = at(e.x, e.y) else { return true };
                    if !p.is_left_to_right() {
                        c = columns - 1 - c;
                    }
                    selected.set((c, r));
                    p.request_focus();
                    choose_swatch(chooser, color(r * columns + c));
                }
                Event::Key(k) if k.kind == KeyEventKind::Pressed => {
                    let (c, r) = selected.get();
                    let step = if p.is_left_to_right() { 1 } else { -1 };
                    let n = match k.key_stroke().to_string().as_str() {
                        "UP" => (c, r - 1),
                        "DOWN" => (c, r + 1),
                        "LEFT" => (c - step, r),
                        "RIGHT" => (c + step, r),
                        "HOME" => (0, r),
                        "END" => (columns - 1, r),
                        "SPACE" => {
                            choose_swatch(chooser, color(r * columns + c));
                            return true;
                        }
                        _ => return false,
                    };
                    selected.set((n.0.clamp(0, columns - 1), n.1.clamp(0, rows - 1)));
                }
                Event::Focus(_) => {}
                _ => return false,
            }
            p.repaint();
            true
        }),
    );
    p
}

fn choose_swatch(chooser: Component, color: Color) {
    let m = model(chooser);
    {
        let mut v = m.recent.borrow_mut();
        v.insert(0, color);
        v.truncate((RECENT_COLUMNS * RECENT_ROWS) as usize);
    }
    chooser.set_chooser_color(color);
    chooser.repaint();
}

/// `DefaultSwatchChooserPanel`
fn create_swatches(chooser: Component) -> Component {
    let border = || -> Rc<dyn Border> { Rc::new(CompoundBorder::new(Some(Rc::new(LineBorder::new(Color::BLACK, 1))), Some(Rc::new(LineBorder::new(Color::WHITE, 1))))) };
    let framed = |p: Component| {
        let f = Component::panel(BorderLayout::new(0, 0));
        f.set_border(Some(border()));
        f.add_with(p, CENTER);
        f
    };
    let main = framed(swatch_panel(chooser, "ColorChooser.swatchesSwatchSize", SWATCH_COLUMNS, SWATCH_ROWS, Rc::new(|i| swatch_color(i % SWATCH_COLUMNS, i / SWATCH_COLUMNS))));
    let default = ui_manager::get_color("ColorChooser.swatchesDefaultRecentColor").unwrap_or(Color::rgb(238, 238, 238));
    let recent_color = move |i: i32| {
        if !chooser.is_alive() {
            return default;
        }
        model(chooser).recent.borrow().get(i as usize).copied().unwrap_or(default)
    };
    let recent = framed(swatch_panel(chooser, "ColorChooser.swatchesRecentSwatchSize", RECENT_COLUMNS, RECENT_ROWS, Rc::new(recent_color)));
    let label = Component::label(&text("ColorChooser.swatchesRecentText"));

    const RECENT_GAP: i32 = 10;
    let p = Component::panel(Rc::new(FnLayout(
        move |_: Component| {
            let (m, r, l) = (main.preferred_size(), recent.preferred_size(), label.preferred_size());
            Dimension::new(m.width + RECENT_GAP + r.width.max(l.width) + 2, m.height.max(r.height + l.height))
        },
        move |p: Component| {
            let (m, r, l) = (main.preferred_size(), recent.preferred_size(), label.preferred_size());
            let h = p.height();
            let ltr = p.is_left_to_right();
            let x = |x: i32, w: i32| if ltr { x } else { p.width() - x - w };
            main.set_bounds_xywh(x(0, m.width), 0, m.width, m.height);
            let rx = m.width + RECENT_GAP;
            label.set_bounds_xywh(x(rx, l.width), h - r.height - l.height, l.width, l.height);
            recent.set_bounds_xywh(x(rx, r.width), h - r.height, r.width, r.height);
        },
    )));
    label.set_label_for(recent.child(0));
    p.add(main);
    p.add(label);
    p.add(recent);
    let outer = Component::panel(FlowLayout::new(FlowAlign::Center, 5, 5));
    outer.add(p);
    outer
}

//---- panels with diagram, sliders and spinners ----

/// Tab for a color model (`javax.swing.colorchooser.ColorChooserPanel`).
struct ModelPanel {
    chooser: Component,
    model: ColorModel,
    values: Cell<Values>,
    /// component changed by the vertical color strip
    selected: Cell<usize>,
    rows: RefCell<Vec<Row>>,
    code: Cell<Option<Component>>,
    square: Cell<Option<Component>>,
    strip: Cell<Option<Component>>,
    updating: Cell<bool>,
}

#[derive(Clone, Copy)]
struct Row {
    label: Component,
    slider: Component,
    spinner: Component,
}

/// Space around the contents and between diagrams.
const PANEL_GAP: i32 = 10;
/// Space between labels, sliders, spinners and rows.
const FIELD_GAP: i32 = 5;
/// Location of the first label and spinner.
const FIRST_LABEL_Y: i32 = 5;
const FIRST_SPINNER_Y: i32 = 1;

impl ModelPanel {
    fn create(chooser: Component, m: ColorModel) -> (Rc<ModelPanel>, Component) {
        let panel = Rc::new(ModelPanel {
            chooser,
            model: m,
            values: Cell::new(m.from_color(chooser.chooser_color())),
            selected: Cell::new(0),
            rows: RefCell::default(),
            code: Cell::new(None),
            square: Cell::new(None),
            strip: Cell::new(None),
            updating: Cell::new(false),
        });
        let c = panel.clone().create_components();
        panel.update();
        (panel, c)
    }

    fn create_components(self: Rc<Self>) -> Component {
        let group = ButtonGroup::new();
        for (i, (key, max)) in self.model.components().iter().enumerate() {
            let t = text(&format!("ColorChooser.{key}Text"));
            // the first three components can be selected for the vertical color strip
            let label = if i < 3 {
                let b = Component::radio_button(&t);
                group.add(b);
                b.set_selected(i == 0);
                let s = self.clone();
                b.on_action(move |_| {
                    s.selected.set(i);
                    s.repaint_diagrams();
                });
                b
            } else {
                let l = Component::label(&t);
                // align with text of radio buttons
                let r = Component::radio_button("");
                let (ri, icon) = (r.insets(), ui_manager::get_icon("RadioButton.icon").map_or(0, |i| i.icon_width()));
                let left = ri.left + icon + scale(2);
                r.dispose();
                l.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(ri.top, left, ri.bottom, ri.right)))));
                l
            };
            let slider = Component::slider(HORIZONTAL, 0, *max, 0);
            let spinner = Component::spinner(Rc::new(NumberModel::int(0, Some(0), Some(*max), 1)));
            if let Some(f) = spinner.spinner_editor().and_then(|e| crate::swing::spinner::editor_text_field(e)) {
                // all spinners have the same width
                f.set_prop("columns", 3);
            }
            let (s, max) = (self.clone(), *max);
            slider.on_change(move |c| s.component_changed(i, c.range().value, max));
            let s = self.clone();
            spinner.on_change(move |c| s.component_changed(i, c.spinner_value().as_int().unwrap_or(0), max));
            self.rows.borrow_mut().push(Row { label, slider, spinner });
        }

        let code = (self.model == ColorModel::Rgb).then(|| {
            let l = Component::label(&text("ColorChooser.rgbHexCodeText"));
            if let Some(m) = mnemonic("ColorChooser.rgbHexCodeMnemonic") {
                l.set_mnemonic(m);
            }
            l.set_prop("horizontalAlignment", TRAILING);
            let f = Component::formatted_text_field(Rc::new(HexFormatter), 0);
            f.set_prop("columns", 6);
            f.set_prop("horizontalAlignment", TRAILING);
            l.set_label_for(Some(f));
            let s = self.clone();
            if let Some(d) = f.document() {
                d.add_listener(Rc::new(move |_| s.code_changed()));
            }
            self.code.set(Some(f));
            (l, f)
        });

        let (square, strip) = (self.clone().create_diagram(true), self.clone().create_diagram(false));
        self.square.set(Some(square));
        self.strip.set(Some(strip));

        let (s, s2) = (self.clone(), self.clone());
        let panel = Component::panel(Rc::new(FnLayout(move |_: Component| s.layout_size(), move |p: Component| s2.layout(p, code))));
        for r in self.rows.borrow().iter() {
            panel.add(r.label);
        }
        for r in self.rows.borrow().iter() {
            panel.add(r.slider);
        }
        for r in self.rows.borrow().iter() {
            panel.add(r.spinner);
        }
        if let Some((l, f)) = code {
            panel.add(l);
            panel.add(f);
        }
        panel.add(strip);
        panel.add(square);
        panel
    }

    //---- layout ----

    /// Widths of labels, sliders and spinners and height of diagrams.
    fn metrics(&self) -> (i32, i32, i32, i32) {
        let rows = self.rows.borrow();
        let max = |f: fn(&Row) -> i32| rows.iter().map(f).max().unwrap_or(0);
        let spinner_h = max(|r| r.spinner.preferred_size().height);
        // height of six rows
        let h = 6 * spinner_h + 5 * (PANEL_GAP) + 1;
        (max(|r| r.label.preferred_size().width), max(|r| r.slider.preferred_size().width), max(|r| r.spinner.preferred_size().width), h)
    }
    /// Same width as height of spinners, but always odd.
    fn strip_width(&self) -> i32 {
        self.rows.borrow().first().map_or(0, |r| r.spinner.preferred_size().height) | 1
    }
    fn layout_size(&self) -> Dimension {
        let (l, s, f, h) = self.metrics();
        Dimension::new(4 * PANEL_GAP + h + self.strip_width() + l + s + f + 2 * FIELD_GAP, h + 2 * PANEL_GAP)
    }
    fn layout(&self, p: Component, code: Option<(Component, Component)>) {
        let (lw, sw, fw, h) = self.metrics();
        let ltr = p.is_left_to_right();
        let place = |c: Component, x: i32, y: i32, w: i32, h: i32| c.set_bounds_xywh(if ltr { x } else { p.width() - x - w }, y, w, h);
        let strip_w = self.strip_width();
        if let (Some(square), Some(strip)) = (self.square.get(), self.strip.get()) {
            place(square, PANEL_GAP, PANEL_GAP, h, h);
            place(strip, 2 * PANEL_GAP + h, PANEL_GAP, strip_w, h);
        }
        let x = 3 * PANEL_GAP + h + strip_w;
        let mut y = PANEL_GAP + FIRST_SPINNER_Y;
        for (i, r) in self.rows.borrow().iter().enumerate() {
            let [ld, sd, fd] = [r.label, r.slider, r.spinner].map(|c| c.preferred_size());
            let ly = if i == 0 { PANEL_GAP + FIRST_LABEL_Y } else { y + (fd.height - ld.height) / 2 };
            place(r.label, x, ly, lw, ld.height);
            place(r.slider, x + lw + FIELD_GAP, y + (fd.height - sd.height) / 2, sw, sd.height);
            place(r.spinner, x + lw + sw + 2 * FIELD_GAP, y, fw, fd.height);
            y = (y + fd.height).max(ly + ld.height) + FIELD_GAP;
        }
        if let Some((l, f)) = code {
            let (ld, fd) = (l.preferred_size(), f.preferred_size());
            let right = x + lw + sw + fw + 2 * FIELD_GAP;
            let y = PANEL_GAP + h - fd.height;
            place(f, right - fd.width, y, fd.width, fd.height);
            place(l, x, y + (fd.height - ld.height) / 2, right - x - fd.width - FIELD_GAP, ld.height);
        }
    }

    //---- diagrams ----

    /// Components shown in the square diagram: horizontal and vertical direction.
    fn square_components(&self) -> (usize, usize) {
        match self.selected.get() {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        }
    }

    fn create_diagram(self: Rc<Self>, square: bool) -> Component {
        let s = self.clone();
        let paint = move |c: Component, g: &mut Graphics2D| {
            let i = c.insets();
            let r = Rectangle::new(i.left, i.top, c.width() - i.width(), c.height() - i.height());
            if r.width > 1 && r.height > 1 {
                if let Some(img) = s.diagram_image(square, r.width, r.height) {
                    g.draw_image(&img, r.x as f32, r.y as f32);
                }
            }
        };
        let d = painted(|| Dimension::new(1, 1), paint, None);
        d.set_border(ui_manager::get_border("ScrollPane.border").or_else(|| ui_manager::get_border("TextField.border")));
        let s = self.clone();
        add_event_handler(
            d,
            Rc::new(move |c, e| {
                let Event::Mouse(e) = e else { return false };
                if !matches!(e.kind, MouseEventKind::Pressed | MouseEventKind::Dragged) || !e.is_left() {
                    return false;
                }
                let i = c.insets();
                let (w, h) = (c.width() - i.width() - 1, c.height() - i.height() - 1);
                if w <= 0 || h <= 0 {
                    return true;
                }
                let x = ((e.x - i.left) as f32 / w as f32).clamp(0.0, 1.0);
                let y = 1.0 - ((e.y - i.top) as f32 / h as f32).clamp(0.0, 1.0);
                let mut v = s.values.get();
                if square {
                    let (cx, cy) = s.square_components();
                    v[cx] = x;
                    v[cy] = y;
                } else {
                    v[s.selected.get()] = y;
                }
                s.set_values(v);
                true
            }),
        );
        d
    }

    /// Colors with a marker for the current value.
    fn diagram_image(&self, square: bool, w: i32, h: i32) -> Option<Image> {
        let v = self.values.get();
        let sel = self.selected.get();
        let (cx, cy) = self.square_components();
        // location of current value
        let vertical = if square { cy } else { sel };
        let my = ((1.0 - v[vertical]) * (h - 1) as f32) as i32;
        let mx = (v[cx] * (w - 1) as f32) as i32;
        const MARKER: i32 = 8;
        let is_marker = |x: i32, y: i32| {
            if square {
                let (dx, dy) = ((x - mx).abs(), (y - my).abs());
                (dx == 0) != (dy == 0) && dx <= MARKER && dy <= MARKER
            } else {
                y == my
            }
        };
        let mut data = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let fy = 1.0 - y as f32 / (h - 1) as f32;
            let mut p = if square { v } else { self.model.strip_values(sel, &v) };
            p[vertical] = fy;
            let mut row = None;
            for x in 0..w {
                if square {
                    p[cx] = x as f32 / (w - 1) as f32;
                }
                let mut rgb = match row {
                    Some(r) if !square => r,
                    _ => self.model.to_rgb(&p).map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8),
                };
                row = Some(rgb);
                if is_marker(x, y) {
                    rgb = rgb.map(|v| !v);
                }
                data.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
        }
        Image::from_rgba(w as u32, h as u32, &data)
    }

    fn repaint_diagrams(&self) {
        for d in [self.square.get(), self.strip.get()].into_iter().flatten() {
            d.repaint();
        }
    }

    //---- updates ----

    /// A slider or spinner was changed by the user.
    fn component_changed(&self, i: usize, value: i32, max: i32) {
        if self.updating.get() {
            return;
        }
        let mut v = self.values.get();
        v[i] = value as f32 / max as f32;
        self.set_values(v);
    }
    /// The color code was changed by the user.
    fn code_changed(&self) {
        if self.updating.get() {
            return;
        }
        let Some(f) = self.code.get().filter(|f| f.is_alive()) else { return };
        if let Some(c) = HexFormatter.string_to_value(&f.text()).and_then(|v| v.as_int()) {
            let alpha = self.chooser.chooser_color().a;
            self.values.set(self.model.from_color(Color::from_rgb_u32(c as u32).with_alpha(alpha)));
            self.update_components(false);
            self.chooser.set_chooser_color(self.model.to_color(&self.values.get()));
        }
    }
    fn set_values(&self, v: Values) {
        self.values.set(v);
        self.update();
        self.chooser.set_chooser_color(self.model.to_color(&v));
    }
    /// The color of the color chooser was changed.
    fn color_changed(&self, c: Color) {
        // keep values (e.g. hue of gray colors) if they represent the color
        if self.model.to_color(&self.values.get()) != c {
            self.values.set(self.model.from_color(c));
            self.update();
        }
    }
    fn update(&self) {
        self.update_components(true);
    }
    fn update_components(&self, update_code: bool) {
        self.updating.set(true);
        let v = self.values.get();
        for (i, r) in self.rows.borrow().iter().enumerate() {
            let value = (v[i] * self.model.components()[i].1 as f32) as i32;
            r.slider.set_value(value);
            r.spinner.set_spinner_value(Value::Int(value));
        }
        if let Some(f) = self.code.get().filter(|_| update_code) {
            f.set_text(&format!("{:06x}", self.model.to_color(&v).rgb_u32()));
        }
        self.updating.set(false);
        self.repaint_diagrams();
    }
}

//---- preview ----

const SQUARE_SIZE: i32 = 25;
const SQUARE_GAP: i32 = 5;
const INNER_GAP: i32 = 5;
const TEXT_GAP: i32 = 5;
const SWATCH_WIDTH: i32 = 50;

/// `DefaultPreviewPanel`
fn create_preview(chooser: Component, old_color: Rc<Cell<Option<Color>>>) -> Component {
    let sample = text("ColorChooser.sampleText");
    let sample2 = sample.clone();
    let squares = 3 * (SQUARE_SIZE + SQUARE_GAP);
    let metrics = move || chooser.font().map(|f| FontMetrics::new(&f));
    let size = move || {
        let Some(fm) = metrics() else { return Dimension::default() };
        Dimension::new(squares + fm.string_width(&sample) + 2 * TEXT_GAP + SWATCH_WIDTH, (3 * (fm.height() + 2) + 3 * 3).max(2 * SQUARE_SIZE + SQUARE_GAP))
    };
    let paint = move |p: Component, g: &mut Graphics2D| {
        if !chooser.is_alive() {
            return;
        }
        let color = chooser.chooser_color();
        g.set_color(p.background().unwrap_or(Color::WHITE));
        g.fill_rect(0, 0, p.width(), p.height());

        // squares
        let mut squares_at = |row: i32, column: i32, outer: Color, inner: Option<Color>, innermost: Option<Color>| {
            let (mut x, mut y, mut s) = (column * (SQUARE_SIZE + SQUARE_GAP), row * (SQUARE_SIZE + SQUARE_GAP), SQUARE_SIZE);
            for c in [Some(outer), inner, innermost].into_iter().flatten() {
                g.set_color(c);
                g.fill_rect(x, y, s, s);
                (x, y, s) = (x + INNER_GAP, y + INNER_GAP, s - 2 * INNER_GAP);
            }
        };
        let (b, w) = (Color::BLACK, Color::WHITE);
        squares_at(0, 0, w, Some(color), Some(w));
        squares_at(0, 1, b, Some(color), Some(w));
        squares_at(0, 2, w, Some(color), Some(b));
        squares_at(1, 0, color, None, None);
        squares_at(1, 1, w, Some(color), None);
        squares_at(1, 2, b, Some(color), None);

        // texts
        let (Some(fm), Some(font)) = (metrics(), chooser.font()) else { return };
        let tw = fm.string_width(&sample2) + TEXT_GAP;
        let h = fm.height() + 2;
        g.set_font(&font);
        for (i, (bg, fg)) in [(None, color), (Some(color), b), (Some(w), color)].into_iter().enumerate() {
            let y = i as i32 * (h + 3);
            if let Some(bg) = bg {
                g.set_color(bg);
                g.fill_rect(squares, y, tw, h);
            }
            g.set_color(fg);
            crate::ui::flat_ui_utils::draw_string(Some(p), g, &sample2, squares + TEXT_GAP / 2, y + fm.ascent() + 2);
        }

        // new and old color
        let x = squares + tw + TEXT_GAP;
        let h = 2 * SQUARE_SIZE + SQUARE_GAP - 1;
        g.set_color(color);
        g.fill_rect(x, 0, SWATCH_WIDTH, h);
        if let Some(c) = old_color.get() {
            g.set_color(c);
            g.fill_rect(x, 0, SWATCH_WIDTH, h / 2);
        }
    };
    let p = painted(size, paint, None);
    p.set_font(chooser.font());
    p
}

//---- delegate ----

#[derive(Default)]
pub struct FlatColorChooserUI {
    panels: RefCell<Vec<Rc<ModelPanel>>>,
    created: RefCell<Vec<Component>>,
    tabs: Cell<Option<Component>>,
    last_color: Cell<Option<Color>>,
    /// color shown at top of the preview
    old_color: Rc<Cell<Option<Color>>>,
}

impl FlatColorChooserUI {
    pub fn new() -> FlatColorChooserUI {
        FlatColorChooserUI::default()
    }

    fn install_components(&self, c: Component) {
        let m = model(c);
        c.set_layout(Some(BorderLayout::new(0, 0)));
        self.last_color.set(Some(c.chooser_color()));
        let tabs = Component::tabbed_pane();
        let add = |title: &str, mnemonic: Option<char>, p: Component| {
            tabs.add_tab(title, centered(p));
            tabs.set_tab_mnemonic_at(tabs.tab_count() - 1, mnemonic);
        };
        add(&text("ColorChooser.swatchesText"), mnemonic("ColorChooser.swatchesMnemonic"), create_swatches(c));
        for x in ColorModel::ALL {
            let (p, component) = ModelPanel::create(c, x);
            self.panels.borrow_mut().push(p);
            let k = x.key();
            add(&text(&format!("ColorChooser.{k}Text")), mnemonic(&format!("ColorChooser.{k}Mnemonic")), component);
        }
        for p in m.panels.borrow().iter() {
            add(&p.name, p.mnemonic, p.component);
        }
        c.add_with(tabs, CENTER);
        self.tabs.set(Some(tabs));
        self.created.borrow_mut().push(tabs);

        let preview = match m.preview.get() {
            None => Some(create_preview(c, self.old_color.clone())),
            Some(p) => p.filter(|p| p.is_alive()),
        };
        if let Some(p) = preview {
            let panel = centered(p);
            if m.preview.get().is_none() {
                panel.set_border(Some(Rc::new(TitledBorder::new(&text("ColorChooser.previewText")))));
            }
            c.add_with(panel, SOUTH);
            self.created.borrow_mut().push(panel);
        }
        for x in self.created.borrow().iter() {
            apply_component_orientation(*x, c.is_left_to_right());
        }
    }
    fn uninstall_components(&self, c: Component) {
        // these components belong to the application
        let m = model(c);
        let own = m.panels.borrow().iter().map(|p| p.component).chain(m.preview.get().flatten()).collect::<Vec<_>>();
        for x in own {
            if let Some(p) = x.is_alive().then(|| x.parent()).flatten() {
                p.remove(x);
            }
        }
        self.tabs.set(None);
        self.panels.take();
        for x in self.created.take() {
            if x.is_alive() {
                x.dispose();
            }
        }
    }
}

/// Forgets the previous color, which is shown in the preview.
pub(crate) fn clear_old_color(c: Component) {
    with_ui::<FlatColorChooserUI, _>(c, |ui| ui.old_color.set(None));
}
pub(crate) fn color_changed(c: Component) {
    with_ui::<FlatColorChooserUI, _>(c, |ui| {
        let color = c.chooser_color();
        ui.old_color.set(ui.last_color.replace(Some(color)));
        let panels = ui.panels.borrow().clone();
        for p in panels {
            p.color_changed(color);
        }
    });
    c.repaint();
}
/// Creates all components again and keeps the selected tab.
pub(crate) fn rebuild(c: Component) {
    with_ui::<FlatColorChooserUI, _>(c, |ui| {
        let selected = ui.tabs.get().and_then(|t| t.selected_tab());
        ui.uninstall_components(c);
        ui.install_components(c);
        if let Some(t) = ui.tabs.get() {
            t.set_selected_tab(selected);
        }
    });
    c.revalidate();
    c.repaint();
}
pub(crate) fn apply_orientation(c: Component, ltr: bool) {
    apply_component_orientation(c, ltr);
}

impl ComponentUI for FlatColorChooserUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "ColorChooser.");
        self.install_components(c);
    }
    fn uninstall_ui(&self, c: Component) {
        self.uninstall_components(c);
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        if name == "componentOrientation" {
            for x in self.created.borrow().iter() {
                apply_component_orientation(*x, c.is_left_to_right());
            }
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_models() {
        let c = Color::from_rgb_u32(0x336699);
        let ints = |m: ColorModel| m.components().iter().enumerate().map(|(i, x)| (m.from_color(c)[i] * x.1 as f32) as i32).collect::<Vec<_>>();
        assert_eq!(ints(ColorModel::Hsv), [210, 66, 60, 0]);
        assert_eq!(ints(ColorModel::Hsl), [210, 50, 40, 0]);
        assert_eq!(ints(ColorModel::Rgb), [51, 102, 153, 255]);
        assert_eq!(ints(ColorModel::Cmyk), [170, 85, 0, 101, 255]);
        for rgb in [0u32, 0xffffff, 0x336699, 0xff0000, 0x00ff80, 0x123456, 0x808080] {
            let c = Color::from_rgb_u32(rgb).with_alpha(51);
            for m in ColorModel::ALL {
                assert_eq!(m.to_color(&m.from_color(c)), c, "{m:?}");
            }
        }
    }

    #[test]
    fn swatches() {
        let hex = |c, r| format!("{:06x}", swatch_color(c, r).rgb_u32());
        assert_eq!(hex(1, 0), "ccffff");
        assert_eq!(hex(2, 3), "33ccff");
        assert_eq!(hex(11, 4), "ff00ff");
        assert_eq!(hex(13, 4), "ff0099");
        assert_eq!(hex(22, 5), "cccc00");
        assert_eq!(hex(30, 7), "006666");
        assert_eq!(hex(30, 8), "333333");
    }
}
