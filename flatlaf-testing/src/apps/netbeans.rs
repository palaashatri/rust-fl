//! Combo boxes for choosing a color (port of `FlatNetBeansTest`).
//!
//! The Java version uses the class `ColorComboBox` of the NetBeans platform.

use super::prelude::*;
use flatlaf::icons::Icon;
use flatlaf::swing::list;
use flatlaf::swing::{color_chooser, renderer};

//---- ColorComboBox ----

/// Item of a color combo box.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ColorValue {
    text: &'static str,
    /// `None` for the item that opens a color chooser
    color: Option<Color>,
}

const COLORS: [ColorValue; 13] = [
    ColorValue { text: "Black", color: Some(Color::BLACK) },
    ColorValue { text: "Blue", color: Some(Color::BLUE) },
    ColorValue { text: "Cyan", color: Some(Color::CYAN) },
    ColorValue { text: "Dark Gray", color: Some(Color::DARK_GRAY) },
    ColorValue { text: "Gray", color: Some(Color::GRAY) },
    ColorValue { text: "Green", color: Some(Color::GREEN) },
    ColorValue { text: "Light Gray", color: Some(Color::LIGHT_GRAY) },
    ColorValue { text: "Magenta", color: Some(Color::MAGENTA) },
    ColorValue { text: "Orange", color: Some(Color::ORANGE) },
    ColorValue { text: "Pink", color: Some(Color::PINK) },
    ColorValue { text: "Red", color: Some(Color::RED) },
    ColorValue { text: "White", color: Some(Color::WHITE) },
    ColorValue { text: "Yellow", color: Some(Color::YELLOW) },
];
const CUSTOM: ColorValue = ColorValue { text: "Custom...", color: None };

/// Square that is filled with a color.
#[derive(Debug)]
struct ColorIcon(Color);

impl Icon for ColorIcon {
    fn icon_width(&self) -> i32 {
        scale(12)
    }
    fn icon_height(&self) -> i32 {
        scale(12)
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let (w, h) = (self.icon_width(), self.icon_height());
        g.set_color(self.0);
        g.fill_rect(x, y, w, h);
        g.set_color(c.and_then(|c| c.foreground()).unwrap_or(Color::BLACK));
        g.draw_rect(x, y, w - 1, h - 1);
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn color_value(v: &Value) -> Option<ColorValue> {
    v.as_object::<ColorValue>().copied()
}

/// Combo box with often used colors and an item for choosing any other color.
fn color_combo_box() -> Component {
    let items: Vec<Value> = COLORS.iter().chain([&CUSTOM]).map(|c| Value::Object(Rc::new(*c))).collect();
    let combo_box = Component::combo_box(items);
    let label = renderer::new_renderer(Kind::Label);
    combo_box.set_combo_renderer(Some(Rc::new(move |l, value, st| {
        let item = color_value(value);
        list::configure_default_renderer(label, l, &Value::str(item.map_or("", |i| i.text)), st);
        label.set_icon(item.and_then(|i| i.color).map(|c| Rc::new(ColorIcon(c)) as Rc<dyn Icon>));
        label
    })));

    let last_color = Rc::new(Cell::new(selected_color(combo_box)));
    combo_box.on_action(move |_| match color_value(&combo_box.selected_item()) {
        Some(CUSTOM) => {
            let last = last_color.get();
            let last_color = last_color.clone();
            color_chooser::show_dialog(Some(combo_box), "Select Color", last.unwrap_or(Color::WHITE), move |color| {
                if let Some(c) = color.or(last) {
                    set_selected_color(combo_box, c);
                    last_color.set(Some(c));
                }
            });
        }
        item => last_color.set(item.and_then(|i| i.color)),
    });
    combo_box
}

/// `ColorComboBox.getSelectedColor()`
fn selected_color(combo_box: Component) -> Option<Color> {
    color_value(&combo_box.selected_item())?.color
}

/// `ColorComboBox.setSelectedColor()`; adds the color if necessary.
fn set_selected_color(combo_box: Component, color: Color) {
    let find = || combo_box.combo_items().iter().position(|v| color_value(v).is_some_and(|i| i.color == Some(color)));
    let index = find().unwrap_or_else(|| {
        // insert before the last item
        let index = combo_box.combo_len() - 1;
        combo_box.insert_combo_item(index, Value::Object(Rc::new(ColorValue { text: "Custom", color: Some(color) })));
        index
    });
    combo::set_selected_index(combo_box, Some(index));
}

//---- FlatNetBeansTest ----

pub struct FlatNetBeansTest;

impl FlatNetBeansTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| {
            let combo_box = || Component::combo_box(["JComboBox", "a", "bb", "ccc", "dd", "e", "ff", "ggg", "hh", "i", "jj", "kkk"]);

            let this = test_panel();
            this.set_layout(Some(MigLayout::new("insets dialog,hidemode 3", "[][fill][fill]", "[][][]")));
            this.add_to(Component::label("ColorComboBox:"), "cell 0 0");
            this.add_to(color_combo_box(), "cell 1 0");
            this.add_to(combo_box(), "cell 2 0,growx");
            let color_combo_box2 = color_combo_box();
            set_selected_color(color_combo_box2, Color::rgb(176, 62, 62));
            this.add_to(color_combo_box2, "cell 1 1");
            this.add_to(combo_box(), "cell 1 2,growx");
            this
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_combo_box_selection() {
        flatlaf::laf::themes::FlatLightLaf::setup();
        let c = color_combo_box();
        assert_eq!(selected_color(c), Some(Color::BLACK));
        set_selected_color(c, Color::PINK);
        assert_eq!((selected_color(c), c.combo_len()), (Some(Color::PINK), 14));
        let color = Color::rgb(176, 62, 62);
        for _ in 0..2 {
            set_selected_color(c, color);
            assert_eq!((selected_color(c), c.combo_len()), (Some(color), 15));
        }
    }
}
