//! Overview of the contents of a scroll pane (`ScrollPaneOverview`, `CornerScroller`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Image;
use flatlaf::icons::FlatIcon;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::ui::component::{Cursor, Kind};
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::{add_event_handler, popup};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension, Point, Rectangle};

use crate::{popup_menu, JideButton};

struct Data {
    scroll_pane: Component,
    owner: Component,
    popup: Component,
    image: std::cell::RefCell<Option<Image>>,
    scale: Cell<f64>,
    selection_color: Cell<Color>,
}

component_type! {
    /// Shows the view of a scroll pane scaled down, with a rectangle at the visible area.
    /// The user can drag the rectangle to scroll.
    ScrollPaneOverview, Data
}

/// Maximum size of the overview.
const MAX_SIZE: i32 = 200;

impl ScrollPaneOverview {
    /// The overview is shown at `owner`.
    pub fn new(scroll_pane: Component, owner: Component) -> ScrollPaneOverview {
        let c = Component::new_raw(Kind::Custom("ScrollPaneOverview"));
        let menu = popup_menu();
        menu.set_layout(Some(BorderLayout::new(0, 0)));
        menu.add_to(c, "Center");
        let o = ScrollPaneOverview::attach(c, Data { scroll_pane, owner, popup: menu, image: Default::default(), scale: Cell::new(1.0), selection_color: Cell::new(Color::BLACK) });
        c.set_cursor(Cursor::Move);
        c.set_painter(|g, c| {
            let Some(o) = ScrollPaneOverview::of(c) else { return };
            if let Some(i) = &*o.data.image.borrow() {
                g.draw_image_scaled(i, 0.0, 0.0, c.width() as f32, c.height() as f32);
            }
            g.set_color(o.data.selection_color.get());
            let r = o.selection();
            g.draw_rect(r.x, r.y, r.width - 1, r.height - 1);
            // easier to see
            g.draw_rect(r.x + 1, r.y + 1, r.width - 3, r.height - 3);
        });
        add_event_handler(
            c,
            Rc::new(|c, e| {
                let (Event::Mouse(m), Some(o)) = (e, ScrollPaneOverview::of(c)) else { return false };
                match m.kind {
                    MouseEventKind::Pressed | MouseEventKind::Dragged => o.scroll_to(m.point()),
                    MouseEventKind::Released => o.data.popup.hide_popup(),
                    _ => return false,
                }
                true
            }),
        );
        o
    }
    /// Color of the rectangle; default is black.
    pub fn selection_border_color(&self) -> Color {
        self.data.selection_color.get()
    }
    pub fn set_selection_border_color(&self, c: Color) {
        self.data.selection_color.set(c);
        self.component.repaint();
    }
    /// The rectangle that shows the visible area.
    pub fn selection(&self) -> Rectangle {
        let Some(vp) = self.data.scroll_pane.viewport() else { return Rectangle::default() };
        let (p, s) = (vp.view_position(), self.data.scale.get());
        let f = |v: i32| (v as f64 * s).round() as i32;
        let (x, y) = (f(p.x), f(p.y));
        Rectangle::new(x, y, f(vp.width()).min(self.component.width() - x), f(vp.height()).min(self.component.height() - y))
    }
    /// Scrolls so that the given location is in the center of the visible area.
    fn scroll_to(&self, p: Point) {
        let sp = self.data.scroll_pane;
        let (Some(vp), Some(view)) = (sp.viewport(), sp.view()) else { return };
        let s = self.data.scale.get();
        let x = (p.x as f64 / s) as i32 - vp.width() / 2;
        let y = (p.y as f64 / s) as i32 - vp.height() / 2;
        sp.set_view_position(Point::new(x.min(view.width() - vp.width()).max(0), y.min(view.height() - vp.height()).max(0)));
        self.component.repaint();
    }
    pub fn is_displayed(&self) -> bool {
        self.data.popup.is_popup_visible()
    }
    /// Shows the overview, with the visible area at the owner.
    pub fn display(&self) {
        let d = &self.data;
        let Some(view) = d.scroll_pane.view().filter(|v| v.width() > 0 && v.height() > 0) else { return };
        let max = scale(MAX_SIZE) as f64;
        let s = (max / view.width() as f64).min(max / view.height() as f64).min(1.0);
        d.scale.set(s);
        let size = Dimension::new(((view.width() as f64 * s) as i32).max(1), ((view.height() as f64 * s) as i32).max(1));
        *d.image.borrow_mut() = Image::paint(size.width as u32, size.height as u32, |g| {
            g.set_color(view.background().or_else(|| ui_manager::get_color("Panel.background")).unwrap_or(Color::WHITE));
            g.fill_rect(0, 0, size.width, size.height);
            g.scale(s as f32, s as f32);
            view.paint(g);
        });
        self.component.set_size(size.width, size.height);
        self.component.set_preferred_size(Some(size));
        // the center of the rectangle is at the center of the owner
        let r = self.selection();
        let i = d.popup.insets();
        d.popup.show_popup(d.owner, d.owner.width() / 2 - r.x - r.width / 2 - i.left, d.owner.height() / 2 - r.y - r.height / 2 - i.top);
    }
}

/// Creates a small button for the lower right corner of a scroll pane, which shows an
/// overview of the view (`CornerScroller`).
pub fn corner_scroller(scroll_pane: Component) -> JideButton {
    let b = JideButton::with_icon(
        "",
        Some(Rc::new(FlatIcon::new("jide.cornerScroller", 16, 16, None, |c, g| {
            let color = ui_manager::get_color(if c.is_none_or(|c| c.is_enabled()) { "Label.foreground" } else { "Label.disabledForeground" });
            g.set_color(color.unwrap_or(Color::GRAY));
            // page with visible area
            g.draw_rect(2, 2, 11, 11);
            g.fill_rect(7, 7, 5, 5);
        }))),
    );
    let c = b.component();
    c.set_focusable(false);
    let overview = ScrollPaneOverview::new(scroll_pane, c);
    let popup = overview.data.popup;
    c.on_action(move |_| overview.display());
    c.on_dispose(move || {
        if popup.is_alive() && popup::top_level(popup) == popup {
            popup.dispose();
        }
    });
    b
}
