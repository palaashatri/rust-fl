use flatlaf::defaults::ui_manager;
use flatlaf::graphics::shape::Shape;
use flatlaf::graphics::Graphics2D;
use flatlaf::ui::border::Border;
use flatlaf::ui::flat_ui_utils::{draw_string, set_rendering_hints};
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::{Color, Component, Insets};

/// Paints a title above a list cell.
#[derive(Debug)]
pub struct ListCellTitledBorder {
    list: Component,
    title: String,
}

impl ListCellTitledBorder {
    pub fn new(list: Component, title: &str) -> ListCellTitledBorder {
        ListCellTitledBorder { list, title: title.to_string() }
    }
}

impl Border for ListCellTitledBorder {
    fn is_border_opaque(&self) -> bool {
        true
    }
    fn border_insets(&self, _c: Component) -> Insets {
        Insets::new(self.list.font_metrics().height(), 0, 0, 0)
    }
    fn paint_border(&self, _c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, _height: i32) {
        let fm = self.list.font_metrics();
        let (title_width, title_height) = (fm.string_width(&self.title), fm.height());

        // fill background
        g.set_color(self.list.background().unwrap_or(Color::WHITE));
        g.fill_rect(x, y, width, title_height);

        let gap = scale(4);
        g.save();
        set_rendering_hints(g);
        g.set_color(ui_manager::get_color("Label.disabledForeground").unwrap_or(Color::GRAY));

        // paint separator lines
        let sep_width = (width - title_width) / 2 - gap - gap;
        if sep_width > 0 {
            let sy = (y + (title_height as f32 / 2.0).round() as i32) as f32;
            for sx in [x + gap, x + width - gap - sep_width] {
                g.fill(&Shape::rect(sx as f32, sy, sep_width as f32, scale_f(1.0)));
            }
        }

        // draw title
        draw_string(Some(self.list), g, &self.title, x + (width - title_width) / 2, y + fm.ascent());
        g.restore();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
