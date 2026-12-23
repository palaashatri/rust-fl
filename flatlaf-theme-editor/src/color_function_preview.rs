//! Previews the color function at the caret (port of `FlatColorFunctionPreview`).

use std::cell::{Cell, RefCell};

use flatlaf::defaults::loader::{has_option, parse_integer, parse_percentage, split_function_params};
use flatlaf::graphics::{FontMetrics, Graphics2D, Stroke};
use flatlaf::laf;
use flatlaf::ui::flat_ui_utils as fuu;
use flatlaf::util::color_functions::{self, ColorFunction, LRGB, OKLAB, RGB};
use flatlaf::util::hsl;
use flatlaf::util::ui_scale::scale;

use crate::prelude::*;
use crate::syntax_text_area::FlatSyntaxTextArea;
use crate::text_area_actions::color_to_string;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub function_label: Component,
    pub color1_hsllabel: Component,
    pub new_color_hsllabel: Component,
    pub color2_hsllabel: Component,
    pub color1_rgblabel: Component,
    pub new_color_rgblabel: Component,
    pub color2_rgblabel: Component,
    pub color1_preview: Component,
    pub new_color_preview: Component,
    pub color2_preview: Component,
    pub gradient_preview: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let preview_panel = Component::panel(BorderLayout::new(0, 0));
        let function_label = Component::label("");
        let color1_hsllabel = Component::label("");
        let new_color_hsllabel = Component::label("");
        let color2_hsllabel = Component::label("");
        let color1_rgblabel = Component::label("");
        let new_color_rgblabel = Component::label("");
        let color2_rgblabel = Component::label("");
        let color1_preview = color_preview();
        let new_color_preview = color_preview();
        let color2_preview = color_preview();
        let gradient_preview = Component::new(Kind::Panel);
        this.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[grow,fill]",
            "[][]",
        )));
        preview_panel.set_layout(Some(MigLayout::new(
            "fillx,insets 0,hidemode 3",
            "[grow,sizegroup 1,fill]0[grow,sizegroup 1,fill]0[grow,sizegroup 1,fill]",
            "[][]0[]0[30,fill]",
        )));
        function_label.set_text("text");
        function_label.put_client_property(STYLE_CLASS, "h3");
        preview_panel.add_to(function_label, "cell 0 0 3 1,wmax 100%");
        color1_hsllabel.set_text("text");
        preview_panel.add_to(color1_hsllabel, "cell 0 1,wmax 33%");
        new_color_hsllabel.set_text("text");
        preview_panel.add_to(new_color_hsllabel, "cell 1 1,wmax 33%");
        color2_hsllabel.set_text("text");
        preview_panel.add_to(color2_hsllabel, "cell 2 1,wmax 33%");
        color1_rgblabel.set_text("text");
        preview_panel.add_to(color1_rgblabel, "cell 0 2,wmax 33%");
        new_color_rgblabel.set_text("text");
        preview_panel.add_to(new_color_rgblabel, "cell 1 2,wmax 33%");
        color2_rgblabel.set_text("text");
        preview_panel.add_to(color2_rgblabel, "cell 2 2,wmax 33%");
        color1_preview.set_prop("horizontalAlignment", CENTER);
        preview_panel.add_to(color1_preview, "cell 0 3,width 33%");
        new_color_preview.set_prop("horizontalAlignment", CENTER);
        preview_panel.add_to(new_color_preview, "cell 1 3,width 33%");
        color2_preview.set_prop("horizontalAlignment", CENTER);
        preview_panel.add_to(color2_preview, "cell 2 3,width 33%");
        this.add_to(preview_panel, "cell 0 0");
        this.add_to(gradient_preview, "cell 0 1");
        Form {
            this,
            function_label,
            color1_hsllabel,
            new_color_hsllabel,
            color2_hsllabel,
            color1_rgblabel,
            new_color_rgblabel,
            color2_rgblabel,
            color1_preview,
            new_color_preview,
            color2_preview,
            gradient_preview,
        }
    }
}

pub struct FlatColorFunctionPreview {
    form: Form,
    text_area: Component,
    gradient: Rc<Gradient>,
    updating: Cell<bool>,
}

impl Deref for FlatColorFunctionPreview {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

/// Creates a label that shows its background color.
fn color_preview() -> Component {
    let c = Component::label("");
    c.set_painter(|g, c| {
        let bg = c.background().unwrap_or(Color::WHITE);
        let (w, h) = (c.width(), c.height());
        if bg.a != 255 {
            paint_checkerboard(g, w, h);
        }
        g.set_color(bg);
        g.fill_rect(0, 0, w, h);
        c.paint_ui(g);
    });
    c
}

//---- functions ----

/// Function at a position of a line.
#[derive(Debug, PartialEq, Eq)]
struct Function {
    name: String,
    params: String,
}

impl Function {
    fn find(line: &str, caret: usize) -> Option<Function> {
        let text: Vec<char> = line.chars().collect();
        if line.trim().is_empty() {
            return None;
        }
        let start = find_params_start(&text, caret.min(text.len() - 1))?;
        let end = find_params_end(&text, start)?;

        // name
        let mut name_end = start;
        while name_end > 0 && text[name_end - 1].is_whitespace() {
            name_end -= 1;
        }
        let mut name_start = name_end;
        while name_start > 0 && text[name_start - 1].is_alphabetic() {
            name_start -= 1;
        }
        (name_start < name_end).then(|| Function { name: text[name_start..name_end].iter().collect(), params: text[start + 1..end].iter().collect() })
    }
}

fn find_params_start(text: &[char], caret: usize) -> Option<usize> {
    let skip = |from: usize, f: fn(char) -> bool| text[from..].iter().position(|c| !f(*c)).map_or(text.len(), |i| from + i);
    match text[caret] {
        '(' => return Some(caret),

        // function name or whitespace that is followed by '('
        ch if ch.is_alphabetic() || ch.is_whitespace() => {
            let i = skip(skip(caret, char::is_alphabetic), char::is_whitespace);
            if text.get(i) == Some(&'(') {
                return Some(i);
            }
        }
        _ => {}
    }

    // find '(' left to caret, ignore nested '(' and ')'
    let mut level = 0;
    for i in (0..caret).rev() {
        match text[i] {
            ')' => level += 1,
            '(' if level == 0 => return Some(i),
            '(' => level -= 1,
            _ => {}
        }
    }

    // find first '('
    text.iter().position(|c| *c == '(')
}

fn find_params_end(text: &[char], start: usize) -> Option<usize> {
    let mut level = 0;
    for (i, ch) in text.iter().enumerate().skip(start + 1) {
        match ch {
            '(' => level += 1,
            ')' if level == 0 => return Some(i),
            ')' => level -= 1,
            _ => {}
        }
    }
    None
}

/// Color function with a variable weight.
struct ColorFunctionInfo {
    /// Color that is changed.
    base: Color,
    color1: Color,
    color2: Option<Color>,
    weight: f32,
    weight_text: String,
    /// Creates a function for a weight in range 0-1.
    function: Box<dyn Fn(f32) -> ColorFunction>,
}

impl ColorFunctionInfo {
    fn apply(&self, weight: f32) -> Color {
        color_functions::apply_functions(self.base, &[(self.function)(weight)])
    }
}

/// Parses parameters of a color function.
fn parse_color_function(t: &FlatSyntaxTextArea, f: &Function) -> Option<ColorFunctionInfo> {
    let params = split_function_params(&f.params, ',');
    let param = |i: usize| params.get(i).map(|s| s.as_ref() as &str);
    let options = param(2).unwrap_or_default();
    let has = |o: &str| has_option(options, o);
    let color = |s: &str, lazy: bool| if lazy { color_lazy(t, s) } else { parsed_color(t, s) };

    let mut max = 100.0;
    let function: Box<dyn Fn(f32) -> ColorFunction> = match f.name.as_str() {
        "lighten" | "darken" | "saturate" | "desaturate" | "fadein" | "fadeout" => {
            let hsl_index = match f.name.as_str() {
                "lighten" | "darken" => 2,
                "saturate" | "desaturate" => 1,
                _ => 3,
            };
            let increase = matches!(f.name.as_str(), "lighten" | "saturate" | "fadein");
            let relative = has("relative");
            // use autoInverse by default for derived colors, except if noAutoInverse is set
            let auto_inverse = has("autoInverse") || (has("derived") && !has("noAutoInverse"));
            Box::new(move |w| ColorFunction::HslIncreaseDecrease { hsl_index, increase, amount: w * 100.0, relative, auto_inverse })
        }
        "fade" => Box::new(|w| ColorFunction::Fade { amount: w * 100.0 }),
        "spin" => {
            max = 360.0;
            Box::new(|w| ColorFunction::HslIncreaseDecrease { hsl_index: 0, increase: true, amount: w * 360.0, relative: false, auto_inverse: false })
        }
        "changeHue" | "changeSaturation" | "changeLightness" | "changeAlpha" => {
            let hsl_index = ["changeHue", "changeSaturation", "changeLightness", "changeAlpha"].iter().position(|n| *n == f.name)?;
            if hsl_index == 0 {
                max = 360.0;
            }
            Box::new(move |w| ColorFunction::HslChange { hsl_index, value: w * max })
        }
        "mix" | "tint" | "shade" => {
            let (color1, mut i) = match f.name.as_str() {
                "tint" => ("#fff", 0),
                "shade" => ("#000", 0),
                _ => (param(0)?, 1),
            };
            let color2 = param(i)?;
            i += 1;
            let mut weight_text = param(i).unwrap_or("50%").to_string();
            let mut weight = 50;
            if weight_text.starts_with(|c: char| c.is_ascii_digit()) && param(i).is_some() {
                weight = parse_percentage(&weight_text).ok()?;
                i += 1;
            } else {
                weight_text = "50%".to_string();
            }
            let options = param(i).unwrap_or_default();
            let method = if has_option(options, "lrgb") {
                LRGB
            } else if has_option(options, "oklab") {
                OKLAB
            } else {
                RGB
            };
            let color1 = parsed_color(t, color1)?;
            let color2 = color(color2, has_option(options, "lazy"))?;
            let is_mix = f.name == "mix";
            return Some(ColorFunctionInfo {
                base: color2,
                color1: if is_mix { color1 } else { color2 },
                color2: is_mix.then_some(color2),
                weight: weight as f32 / 100.0,
                weight_text,
                function: Box::new(move |w| ColorFunction::Mix2 { color1, weight: w * 100.0, method }),
            });
        }
        // unknown function
        _ => return None,
    };

    let weight_text = param(1)?.to_string();
    let weight = if max == 360.0 { parse_integer(&weight_text).ok()? } else { parse_percentage(&weight_text).ok()? };
    let base = color(param(0)?, has("lazy"))?;
    Some(ColorFunctionInfo { base, color1: base, color2: None, weight: weight as f32 / max, weight_text, function })
}

fn parsed_color(t: &FlatSyntaxTextArea, s: &str) -> Option<Color> {
    t.support().parsed_value("someColor", s)?.as_color()
}

fn color_lazy(t: &FlatSyntaxTextArea, s: &str) -> Option<Color> {
    let support = t.support().clone();
    ui_manager::run_with_ui_defaults_getter(move |key| support.parsed_property(key), || ui_manager::lazy_ui_manager_get(s)).as_color()
}

fn color_to_hsl_string(c: Color) -> String {
    let [h, s, l] = hsl::from_rgb(c).map(|v| v.round() as i32);
    if c.a != 255 {
        format!("HSLA {h} {s} {l} {}", (c.a as f32 / 255.0 * 100.0).round() as i32)
    } else {
        format!("HSL {h} {s} {l}")
    }
}

//---- panel ----

impl FlatColorFunctionPreview {
    pub fn new(text_area: &FlatSyntaxTextArea) -> Rc<FlatColorFunctionPreview> {
        let form = Form::new(Component::panel(BorderLayout::new(0, 0)));
        let gradient: Rc<Gradient> = Rc::default();
        let label = Component::label("123");
        form.gradient_preview.on_dispose(move || label.dispose());
        form.gradient_preview.set_size_filter(move |_, _, _| Dimension::new(scale(100), scale(GRADIENT_HEIGHT + TICK_HEIGHT) + label.preferred_size().height));
        let gradient2 = gradient.clone();
        form.gradient_preview.set_painter(move |g, c| gradient2.paint(g, c));

        let t = Rc::new(FlatColorFunctionPreview { form, text_area: text_area.component(), gradient, updating: Cell::new(false) });
        let t2 = Rc::downgrade(&t);
        text_area.on_selection(move |_| {
            if let Some(t) = t2.upgrade() {
                t.update_later();
            }
        });
        t
    }

    pub fn update_later(self: &Rc<Self>) {
        if self.updating.replace(true) {
            return;
        }
        let t = Rc::downgrade(self);
        invoke_later(move || {
            if let Some(t) = t.upgrade() {
                t.updating.set(false);
                t.update();
            }
        });
    }

    fn update(&self) {
        if !self.this.is_alive() || self.this.parent().is_none() {
            return;
        }
        let info = Some(self.text_area).filter(|t| t.is_alive()).and_then(FlatSyntaxTextArea::of).and_then(|t| {
            let caret = t.caret_position();
            let line = t.line_range(t.line_of_offset(caret));
            let f = Function::find(&t.text_range(line.clone()), caret - line.start)?;
            let info = parse_color_function(&t, &f)?;
            self.function_label.set_text(&format!("{}({})", f.name, f.params));
            Some(info)
        });
        let visible = info.is_some();
        if let Some(info) = info {
            self.show(info);
        }
        self.this.set_visible(visible);
    }

    fn show(&self, info: ColorFunctionInfo) {
        let new_color = info.apply(info.weight);
        for (color, hsl_label, rgb_label, preview) in [
            (Some(info.color1), self.color1_hsllabel, self.color1_rgblabel, self.color1_preview),
            (Some(new_color), self.new_color_hsllabel, self.new_color_rgblabel, self.new_color_preview),
            (info.color2, self.color2_hsllabel, self.color2_rgblabel, self.color2_preview),
        ] {
            for c in [hsl_label, rgb_label, preview] {
                c.set_visible(color.is_some());
            }
            if let Some(color) = color {
                hsl_label.set_text(&color_to_hsl_string(color));
                rgb_label.set_text(&color_to_string(color));
                preview.set_background(Some(color));
            }
        }
        self.new_color_preview.set_foreground(Some(if color_functions::is_dark(new_color) { Color::WHITE } else { Color::BLACK }));
        self.new_color_preview.set_text(&info.weight_text);
        *self.gradient.0.borrow_mut() = Some(info);
        self.gradient_preview.repaint();
    }
}

const GRADIENT_HEIGHT: i32 = 30;
const TICK_HEIGHT: i32 = 8;

/// Paints the result of the function for all weights.
#[derive(Default)]
struct Gradient(RefCell<Option<ColorFunctionInfo>>);

impl Gradient {
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let info = self.0.borrow();
        let Some(info) = &*info else { return };
        let (width, height) = (c.width(), c.height());
        let gradient_height = scale(GRADIENT_HEIGHT);
        paint_checkerboard(g, width, gradient_height);
        for x in 0..width {
            g.set_color(info.apply(x as f32 / width as f32));
            g.fill_rect(x, 0, 1, gradient_height);
        }

        // paint ticks
        fuu::set_rendering_hints(g);
        let tick_height = scale(TICK_HEIGHT);
        let y = gradient_height + scale(2);
        let w10th = width as f32 / 10.0;
        let w20th = (width as f32 / 20.0).round() as i32;
        let tick_x = |i: i32| ((w10th * i as f32).round() as i32).min(width - 1);
        g.set_color(ui_manager::get_color("Slider.tickColor").unwrap_or(Color::GRAY));
        for i in 0..=10 {
            let x = tick_x(i);
            g.draw_line(x, y, x, y + tick_height);
            g.draw_line(x + w20th, y, x + w20th, y + tick_height / 2);
        }

        // paint current weight
        g.set_color(ui_manager::get_color("Objects.RedStatus").unwrap_or(Color::GRAY));
        let wx = ((width as f32 * info.weight).round() as i32).min(width - 1);
        g.with_saved(|g| {
            g.set_stroke(Stroke::new(scale(3) as f32));
            g.draw_line(wx, y, wx, y + tick_height);
        });

        // paint labels
        g.set_color(ui_manager::get_color("Label.foreground").unwrap_or(Color::GRAY));
        let font = ui_manager::get_font("small.font").unwrap_or_else(|| c.font_or_default());
        g.set_font(&font);
        let fm = FontMetrics::new(&font);
        for i in (0..=10).filter(|i| *i != 9) {
            let s = format!("{}%", i * 10);
            let w = fm.string_width(&s);
            g.draw_string_i(&s, (tick_x(i) - w / 2).max(0).min(width - w), height);
        }
    }
}

fn paint_checkerboard(g: &mut Graphics2D, width: i32, height: i32) {
    let c = ui_manager::get_color("Panel.background").unwrap_or(Color::WHITE);
    g.with_saved(|g| {
        g.set_color(if laf::is_laf_dark() { color_functions::lighten(c, 0.2) } else { color_functions::darken(c, 0.2) });
        g.clip_rect_i(0, 0, width, height);
        let size = scale(8);
        for (i, y) in (0..height).step_by(size as usize).enumerate() {
            for x in (i as i32 % 2 * size..width).step_by(size as usize * 2) {
                g.fill_rect(x, y, size, size);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_function() {
        let find = |line: &str, caret: usize| Function::find(line, caret).map(|f| format!("{}|{}", f.name, f.params));
        let line = "a = mix (#f00, lighten(#00f,10%), 5%)";
        assert_eq!(find(line, 0).as_deref(), Some("mix|#f00, lighten(#00f,10%), 5%"));
        assert_eq!(find(line, 5).as_deref(), Some("mix|#f00, lighten(#00f,10%), 5%"));
        assert_eq!(find(line, 17).as_deref(), Some("lighten|#00f,10%"));
        assert_eq!(find(line, 24).as_deref(), Some("lighten|#00f,10%"));
        assert_eq!(find(line, 35).as_deref(), Some("mix|#f00, lighten(#00f,10%), 5%"));
        assert_eq!(find("a = b", 2), None);
        assert_eq!(find("a = lighten(#f00", 6), None);
        assert_eq!(find("", 0), None);
    }

    #[test]
    fn color_functions() {
        let t = FlatSyntaxTextArea::new();
        t.set_text("@x = #000080\n");
        let result = |s: &str| {
            let i = parse_color_function(&t, &Function::find(s, 0)?)?;
            Some((color_to_string(i.apply(i.weight)), color_to_hsl_string(i.color1), i.color2.map(color_to_string), i.weight_text.clone()))
        };
        let expected = |a: &str, b: &str, c: Option<&str>, d: &str| Some((a.to_string(), b.to_string(), c.map(str::to_string), d.to_string()));
        assert_eq!(result("lighten(@x,25%)"), expected("#0101ff", "HSL 240 100 25", None, "25%"));
        assert_eq!(result("mix(#f00,#00f)"), expected("#800080", "HSL 0 100 50", Some("#00f"), "50%"));
        assert_eq!(result("spin(#f00,120)"), expected("#0f0", "HSL 0 100 50", None, "120"));
        assert_eq!(result("fade(#f00,50%)"), expected("#ff000080", "HSL 0 100 50", None, "50%"));
        assert_eq!(result("shade(#fff,100%)"), expected("#000", "HSL 0 0 100", None, "100%"));
        assert_eq!(result("rgb(1,2,3)"), None);
    }
}
