//! The windows with completions and their descriptions (`AutoCompletePopupWindow` and `AutoCompleteDescWindow`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::laf::client_properties::{COMPONENT_FOCUS_OWNER, POPUP_DROP_SHADOW_PAINTED};
use flatlaf::laf::provide_error_feedback;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::list::ListCellRenderer;
use flatlaf::swing::{constants, desktop, scroll};
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::popup::{self, Popup};
use flatlaf::ui::timer::{invoke_later, Timer};
use flatlaf::ui;
use flatlaf::util::ui_scale::scale;
use flatlaf::{Color, Component, Dimension, Insets, Rectangle, Value};

use super::completion::Completion;
use super::renderer::{arrow_icon, value};
use super::{AutoCompletion, WeakAutoCompletion};
use crate::html_pane::HtmlPane;
use crate::messages::message;
use crate::tips::{size_grip, tool_tip_background, tool_tip_panel};

const DESCRIPTION_DELAY: u64 = 120;

/// A list of completions in a scroll pane whose selection is painted as focused.
pub(super) fn completion_list(on_double_click: impl Fn() + 'static) -> (Component, Component) {
    let list = Component::list([] as [&str; 0]);
    list.set_focusable(false);
    let focused: Rc<dyn Fn(Component) -> bool> = Rc::new(|_| true);
    list.put_client_property(COMPONENT_FOCUS_OWNER, Value::Object(Rc::new(focused)));
    let on_double_click = Rc::new(on_double_click);
    ui::add_event_handler(
        list,
        Rc::new(move |_, e| {
            if let Event::Mouse(m) = e {
                if m.kind == MouseEventKind::Clicked && m.click_count == 2 {
                    let f = on_double_click.clone();
                    // the event is still handled by the list
                    invoke_later(move || f());
                }
            }
            false
        }),
    );
    let scroll_pane = Component::scroll_pane(list);
    scroll_pane.set_focusable(false);
    scroll_pane.put_client_property(POPUP_DROP_SHADOW_PAINTED, false);
    (list, scroll_pane)
}

fn unscale(v: i32) -> i32 {
    (v as f32 * 1000.0 / scale(1000) as f32).round() as i32
}
fn scaled(d: Dimension) -> Dimension {
    Dimension::new(scale(d.width), scale(d.height))
}
pub(super) fn dispose_later(c: Component) {
    invoke_later(move || {
        if c.is_alive() {
            c.dispose();
        }
    });
}
/// Location of a window that has the size `w` so that it is on the screen.
pub(super) fn clamp_x(x: i32, w: i32, screen: Rectangle) -> i32 {
    x.min(screen.x + screen.width - w).max(screen.x)
}

/// The window with completions.
pub(super) struct ChoicesWindow {
    ac: WeakAutoCompletion,
    pub list: Component,
    scroll_pane: Component,
    popup: RefCell<Option<Popup>>,
    completions: RefCell<Vec<Rc<Completion>>>,
    size: Cell<Dimension>,
    above_caret: Cell<bool>,
    pub description: RefCell<Option<Rc<DescriptionWindow>>>,
}

impl ChoicesWindow {
    pub fn new(ac: &AutoCompletion, size: Dimension, renderer: ListCellRenderer) -> Rc<ChoicesWindow> {
        let weak = ac.downgrade();
        let (list, scroll_pane) = completion_list({
            let weak = weak.clone();
            move || {
                if let Some(ac) = weak.upgrade() {
                    ac.insert_selected_completion();
                }
            }
        });
        list.set_list_renderer(Some(renderer));
        scroll_pane.set_prop("verticalScrollBarPolicy", scroll::ALWAYS);
        scroll_pane.set_prop("horizontalScrollBarPolicy", scroll::ALWAYS);
        let w = Rc::new(ChoicesWindow {
            ac: weak,
            list,
            scroll_pane,
            popup: RefCell::default(),
            completions: RefCell::default(),
            size: Cell::new(size),
            above_caret: Cell::new(false),
            description: RefCell::default(),
        });
        let w2 = Rc::downgrade(&w);
        let grip = size_grip(move |dx, dy| {
            if let Some(w) = w2.upgrade() {
                let b = w.scroll_pane.size();
                w.set_size(Dimension::new(unscale(b.width + dx).max(80), unscale(b.height + dy).max(60)));
            }
        });
        scroll_pane.set_corner(scroll::LOWER_RIGHT_CORNER, Some(grip));
        let w2 = Rc::downgrade(&w);
        scroll_pane.set_size_filter(move |_, _, d| w2.upgrade().map_or(d, |w| scaled(w.size.get())));
        let w2 = Rc::downgrade(&w);
        list.on_selection(move |_| {
            if let Some(w) = w2.upgrade() {
                w.update_description();
            }
        });
        w
    }
    pub fn set_size(&self, size: Dimension) {
        self.size.set(size);
        if let Some(p) = &*self.popup.borrow() {
            p.pack();
        }
        self.locate_description();
    }
    pub fn is_visible(&self) -> bool {
        self.popup.borrow().as_ref().is_some_and(Popup::is_visible)
    }
    pub fn popup(&self) -> Option<Popup> {
        self.popup.borrow().clone().filter(Popup::is_visible)
    }
    pub fn completions(&self) -> Vec<Rc<Completion>> {
        self.completions.borrow().clone()
    }
    pub fn selected(&self) -> Option<Rc<Completion>> {
        self.list.selected_index().and_then(|i| self.completions.borrow().get(i).cloned())
    }
    /// Number of rows that are completely visible.
    pub fn visible_rows(&self) -> usize {
        let height = self.scroll_pane.viewport().map_or(0, |v| v.height());
        let row = self.list.preferred_size().height / self.list.list_len().max(1) as i32;
        (height / row.max(1)).max(1) as usize
    }
    pub fn select(&self, i: usize) {
        self.list.set_selected_index(Some(i));
        self.list.ensure_index_is_visible(i);
    }
    pub fn set_completions(&self, completions: Vec<Rc<Completion>>) {
        let same = completions.len() == self.list.list_len() && completions.iter().zip(&*self.completions.borrow()).all(|(a, b)| Rc::ptr_eq(a, b));
        if !same {
            let items = completions.iter().map(value).collect();
            *self.completions.borrow_mut() = completions;
            self.list.set_list_items(items);
        }
        self.select(0);
    }
    /// Shows the window below the caret, or above if there is not enough space. The location of the caret is relative to the window.
    pub fn show(&self, owner: Component, caret: Rectangle) {
        self.scroll_pane.update_component_tree_ui();
        self.scroll_pane.set_left_to_right(owner.is_left_to_right());
        self.list.set_left_to_right(owner.is_left_to_right());
        let shows_description = self.ac.upgrade().is_some_and(|ac| ac.is_showing_description_window());
        if shows_description && self.description.borrow().is_none() {
            let d = self.ac.upgrade().map(|ac| DescriptionWindow::new(&ac));
            *self.description.borrow_mut() = d;
        }
        let description = self.description.borrow().clone().filter(|_| shows_description);
        let (size, screen) = (self.scroll_pane.preferred_size(), popup::screen_bounds(owner));
        let height = description.as_ref().map_or(size.height, |d| scale(d.size.get().height).max(size.height));
        let mut y = caret.y + caret.height + 1;
        let above = y + height > screen.y + screen.height && caret.y - 1 - size.height >= screen.y;
        if above {
            y = caret.y - 1 - size.height;
        }
        self.above_caret.set(above);
        let x = if owner.is_left_to_right() { caret.x } else { caret.x - size.width };
        let p = popup::show(Some(owner), self.scroll_pane, clamp_x(x, size.width, screen), y);
        *self.popup.borrow_mut() = Some(p);
        self.select(0);
        if let Some(d) = description {
            d.show(owner, self.description_location(owner, &d));
            self.update_description();
        }
    }
    pub fn hide(&self) {
        let p = self.popup.take();
        if let Some(p) = p {
            p.hide();
        }
        if let Some(d) = &*self.description.borrow() {
            d.hide();
        }
        self.completions.take();
        self.list.set_list_items(Vec::new());
    }
    /// Location next to the list with completions.
    fn description_location(&self, owner: Component, d: &DescriptionWindow) -> (i32, i32) {
        let Some(b) = self.popup.borrow().as_ref().map(Popup::bounds) else { return (0, 0) };
        let (size, screen, gap) = (scaled(d.size.get()), popup::screen_bounds(owner), scale(5));
        let (right, left) = (b.x + b.width + gap, b.x - gap - size.width);
        let x = if owner.is_left_to_right() {
            if right + size.width > screen.x + screen.width { left } else { right }
        } else if left < screen.x {
            right
        } else {
            left
        };
        (x, if self.above_caret.get() { b.y + b.height - size.height } else { b.y })
    }
    fn locate_description(&self) {
        let d = self.description.borrow().clone();
        if let Some((d, p)) = d.and_then(|d| d.popup().map(|p| (d, p))) {
            if let Some(owner) = p.owner() {
                let (x, y) = self.description_location(owner, &d);
                p.set_location(x, y);
            }
        }
    }
    fn update_description(&self) {
        if let (Some(d), Some(c), true) = (&*self.description.borrow(), self.selected(), self.is_visible()) {
            d.show_later(c, None, false);
        }
    }
    pub fn dispose(&self) {
        self.hide();
        dispose_later(self.scroll_pane);
        if let Some(d) = self.description.take() {
            dispose_later(d.contents);
        }
    }
}

struct HistoryEntry {
    completion: Rc<Completion>,
    summary: String,
    anchor: Option<String>,
}

/// The window with the description of the selected completion.
pub(super) struct DescriptionWindow {
    ac: WeakAutoCompletion,
    contents: Component,
    pub pane: HtmlPane,
    scroll_pane: Component,
    pub back: Component,
    pub forward: Component,
    popup: RefCell<Option<Popup>>,
    size: Cell<Dimension>,
    history: RefCell<Vec<HistoryEntry>>,
    position: Cell<usize>,
    timer: Timer,
}

impl DescriptionWindow {
    fn new(ac: &AutoCompletion) -> Rc<DescriptionWindow> {
        let contents = tool_tip_panel(Insets::default());
        contents.put_client_property(POPUP_DROP_SHADOW_PAINTED, false);
        let pane = HtmlPane::new("");
        pane.set_focusable(false);
        let scroll_pane = Component::scroll_pane(pane.component());
        scroll_pane.set_border(None);
        scroll_pane.set_prop("horizontalScrollBarPolicy", scroll::NEVER);
        contents.add_with(scroll_pane, "Center");

        let bottom = Component::panel(BorderLayout::new(0, 0));
        bottom.set_opaque(false);
        bottom.add_with(Component::separator(constants::HORIZONTAL), "North");
        let tool_bar = Component::tool_bar(constants::HORIZONTAL);
        tool_bar.set_prop("floatable", false);
        tool_bar.set_opaque(false);
        let (back, forward) = (Component::button(""), Component::button(""));
        for b in [back, forward] {
            b.set_focusable(false);
            tool_bar.add(b);
        }
        bottom.add_with(tool_bar, "Before");

        let w = Rc::new(DescriptionWindow {
            ac: ac.downgrade(),
            contents,
            pane,
            scroll_pane,
            back,
            forward,
            popup: RefCell::default(),
            size: Cell::new(ac.description_window_size()),
            history: RefCell::default(),
            position: Cell::new(0),
            timer: Timer::new(),
        });
        let w2 = Rc::downgrade(&w);
        bottom.add_with(
            size_grip(move |dx, dy| {
                if let Some(w) = w2.upgrade() {
                    let b = w.contents.size();
                    w.set_size(Dimension::new(unscale(b.width + dx).max(80), unscale(b.height + dy).max(60)));
                }
            }),
            "After",
        );
        contents.add_with(bottom, "South");
        let w2 = Rc::downgrade(&w);
        contents.set_size_filter(move |_, _, d| w2.upgrade().map_or(d, |w| scaled(w.size.get())));
        for (b, forward) in [(back, false), (forward, true)] {
            let w2 = Rc::downgrade(&w);
            b.on_action(move |_| {
                if let Some(w) = w2.upgrade() {
                    w.go(forward);
                }
            });
        }
        let w2 = Rc::downgrade(&w);
        w.pane.on_link(move |url| {
            if let Some(w) = w2.upgrade() {
                w.link_clicked(url);
            }
        });
        w
    }
    pub fn popup(&self) -> Option<Popup> {
        self.popup.borrow().clone().filter(Popup::is_visible)
    }
    pub fn set_size(&self, size: Dimension) {
        self.size.set(size);
        if let Some(p) = self.popup() {
            p.pack();
            self.layout_text();
        }
    }
    fn show(&self, owner: Component, (x, y): (i32, i32)) {
        let ltr = owner.is_left_to_right();
        self.contents.update_component_tree_ui();
        let bg = self.ac.upgrade().and_then(|ac| ac.description_window_color()).unwrap_or(tool_tip_background());
        for c in [self.contents, self.pane.component(), self.scroll_pane].into_iter().chain(self.scroll_pane.viewport()) {
            c.set_background(Some(bg));
            c.set_opaque(true);
        }
        self.contents.set_border(Some(crate::tips::tool_tip_border(Insets::default())));
        let default = |key| flatlaf::defaults::ui_manager::get_color(key);
        self.pane.set_foreground(Some(default("ToolTip.foreground").or(default("Label.foreground")).unwrap_or(Color::BLACK)));
        self.pane.set_font(flatlaf::defaults::ui_manager::get_font("Label.font"));
        self.back.set_icon(arrow_icon(!ltr));
        self.forward.set_icon(arrow_icon(ltr));
        self.pane.set_html("");
        self.set_history(Vec::new());
        *self.popup.borrow_mut() = Some(popup::show(Some(owner), self.contents, x, y));
    }
    fn hide(&self) {
        self.timer.stop();
        let p = self.popup.take();
        if let Some(p) = p {
            p.hide();
        }
        self.set_history(Vec::new());
    }
    /// Lines are wrapped at the width of the window.
    fn layout_text(&self) {
        self.contents.validate();
        let Some(v) = self.scroll_pane.viewport() else { return };
        let view = v.size();
        let mut width = view.width;
        if self.pane.height_for_width(width) > view.height && self.scroll_pane.vertical_scroll_bar().is_some_and(|b| !b.is_visible()) {
            width -= self.scroll_pane.vertical_scroll_bar().map_or(0, |b| b.preferred_size().width);
        }
        self.pane.set_preferred_content_size(Some(Dimension::new(1, self.pane.height_for_width(width))));
        self.contents.validate();
    }
    fn set_history(&self, h: Vec<HistoryEntry>) {
        self.position.set(h.len().saturating_sub(1));
        *self.history.borrow_mut() = h;
        self.update_buttons();
    }
    fn update_buttons(&self) {
        let (h, i) = (self.history.borrow(), self.position.get());
        let update = |b: Component, text: &str, e: Option<&HistoryEntry>| {
            b.set_enabled(e.is_some());
            b.set_tooltip_text(e.map(|e| format!("{text} {}", e.completion.input_text())).as_deref());
        };
        update(self.back, "Back to", i.checked_sub(1).and_then(|i| h.get(i)));
        update(self.forward, "Forward to", h.get(i + 1));
    }
    fn go(&self, forward: bool) {
        let i = if forward { self.position.get() + 1 } else { self.position.get().wrapping_sub(1) };
        let entry = self.history.borrow().get(i).map(|e| (e.summary.clone(), e.anchor.clone()));
        if let Some((summary, anchor)) = entry {
            self.position.set(i);
            self.show_text(&summary, anchor.as_deref());
            self.update_buttons();
        }
    }
    fn show_text(&self, html: &str, anchor: Option<&str>) {
        self.pane.set_html(html);
        self.layout_text();
        let y = anchor.and_then(|a| self.pane.anchor_y(a)).unwrap_or(0);
        let height = self.scroll_pane.viewport().map_or(1, |v| v.height());
        scroll::scroll_rect_to_visible(self.pane.component(), Rectangle::new(0, 0, 1, 1));
        scroll::scroll_rect_to_visible(self.pane.component(), Rectangle::new(0, y, 1, height));
    }
    /// Shows the description of a completion after a short delay.
    pub fn show_later(self: &Rc<Self>, c: Rc<Completion>, anchor: Option<String>, add_to_history: bool) {
        let w = Rc::downgrade(self);
        self.timer.start(DESCRIPTION_DELAY, None, move || {
            let Some(w) = w.upgrade() else { return };
            let summary = c.summary().unwrap_or_else(|| format!("<html><em>{}</em>", message("NoDescAvailable")));
            w.show_text(&summary, anchor.as_deref());
            let mut history = if add_to_history { w.history.take() } else { Vec::new() };
            history.truncate(w.position.get() + 1);
            history.push(HistoryEntry { completion: c.clone(), summary, anchor: anchor.clone() });
            w.set_history(history);
        });
    }
    fn link_clicked(self: &Rc<Self>, url: &str) {
        let Some(ac) = self.ac.upgrade() else { return };
        let is_url = url.contains("://") || url.starts_with("mailto:") || url.starts_with("file:");
        let url = if is_url { super::redirect(url) } else { url.into() };
        let current = self.history.borrow().get(self.position.get()).map(|e| e.completion.clone());
        let Some(current) = current else { return };
        if let Some(h) = ac.link_handler() {
            h(&ac, &url, &current);
        } else if is_url {
            if desktop::browse(&url).is_err() {
                provide_error_feedback(Some(self.pane.component()));
            }
        } else {
            // the name of another completion
            let selected = ac.selected_completion().unwrap_or(current);
            match ac.provider_of(&selected).completions_by_input_text(&url).first() {
                Some(c) => self.show_later(c.clone(), None, true),
                None => provide_error_feedback(Some(self.pane.component())),
            }
        }
    }
}
