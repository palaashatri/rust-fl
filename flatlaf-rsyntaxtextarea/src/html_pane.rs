//! A component that shows HTML text with links (a small `JEditorPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::swing::html::HtmlView;
use flatlaf::ui::component::{Cursor, Kind};
use flatlaf::ui;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::{Color, Component, Dimension, Rectangle};

const BORDER: i32 = 5;

type LinkListener = Rc<dyn Fn(&str)>;

pub struct HtmlPaneData {
    html: RefCell<String>,
    size: Cell<Option<Dimension>>,
    listener: RefCell<Option<LinkListener>>,
}

flatlaf::component_type! {
    /// Shows HTML text.
    HtmlPane, HtmlPaneData
}

impl HtmlPane {
    pub fn new(html: &str) -> HtmlPane {
        let c = Component::new(Kind::Panel);
        c.set_focusable(true);
        let p = HtmlPane::attach(c, HtmlPaneData { html: RefCell::new(html.into()), size: Cell::default(), listener: RefCell::default() });
        c.set_painter(|g, c| {
            let Some(p) = HtmlPane::of(c) else { return };
            if let Some(bg) = c.background().filter(|_| c.is_opaque()) {
                g.set_color(bg);
                g.fill_rect(0, 0, c.width(), c.height());
            }
            let r = Rectangle::new(BORDER, BORDER, c.width() - BORDER * 2, c.height() - BORDER * 2);
            p.view().paint(g, r, c.foreground().unwrap_or(Color::BLACK), true);
        });
        c.set_size_filter(|c, _, d| HtmlPane::of(c).map_or(d, |p| p.data.size.get().unwrap_or_else(|| p.text_size())));
        ui::add_event_handler(c, Rc::new(|c, e| HtmlPane::of(c).is_some_and(|p| p.handle_event(e))));
        p
    }
    fn view(&self) -> Rc<HtmlView> {
        HtmlView::of_document(&self.data.html.borrow(), &self.component.font_or_default())
    }
    /// Size without wrapped lines.
    fn text_size(&self) -> Dimension {
        let v = self.view();
        Dimension::new(v.width + BORDER * 2, v.height + BORDER * 2)
    }
    pub fn html(&self) -> String {
        self.data.html.borrow().clone()
    }
    pub fn set_html(&self, html: &str) {
        *self.data.html.borrow_mut() = html.into();
        self.component.revalidate();
        self.component.repaint();
    }
    /// Sets a function that gets the address of a link that was clicked.
    pub fn on_link(&self, l: impl Fn(&str) + 'static) {
        *self.data.listener.borrow_mut() = Some(Rc::new(l));
    }
    /// Sets the preferred size so that the text is not wider than necessary, but wrapped at the maximum width.
    pub fn fit(&self, max: Dimension) {
        let d = self.text_size();
        let width = (d.width + 25).min(max.width);
        let height = self.height_for_width(width);
        self.set_preferred_content_size(Some(Dimension::new(width, d.height.min(max.height).max(height))));
    }
    pub fn height_for_width(&self, width: i32) -> i32 {
        self.view().height_for_width((width - BORDER * 2).max(1)) + BORDER * 2
    }
    /// Y location of an element with an `id` or `<a name="…">`.
    pub fn anchor_y(&self, name: &str) -> Option<i32> {
        self.view().anchor_y((self.component.width() - BORDER * 2).max(1), name).map(|y| y + BORDER)
    }
    pub fn set_preferred_content_size(&self, size: Option<Dimension>) {
        self.data.size.set(size);
        self.component.revalidate();
    }
    fn link_at(&self, x: i32, y: i32) -> Option<String> {
        self.view().link_at(self.component.width() - BORDER * 2, x - BORDER, y - BORDER)
    }
    fn handle_event(&self, e: &Event) -> bool {
        let Event::Mouse(m) = e else { return false };
        match m.kind {
            MouseEventKind::Moved => self.component.set_cursor(if self.link_at(m.x, m.y).is_some() { Cursor::Hand } else { Cursor::Default }),
            MouseEventKind::Clicked if m.is_left() => {
                let listener = self.data.listener.borrow().clone();
                if let (Some(link), Some(l)) = (self.link_at(m.x, m.y), listener) {
                    l(&link);
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}
