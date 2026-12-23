//! Windows with information about the text: tooltips that can be focused (`FocusableTip` and `TipWindow`)
//! and the line of a bracket (`MatchedBracketPopup`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::swing::constants;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::scroll;
use flatlaf::ui::border::{Border, CompoundBorder, EmptyBorder, FlatLineBorder, LineBorder};
use flatlaf::ui::component::{Cursor, Kind};
use flatlaf::ui::popup::{self, Popup};
use flatlaf::ui::timer::{invoke_later, Timer};
use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
use flatlaf::ui::{self, focus};
use flatlaf::util::ui_scale::scale;
use flatlaf::{Color, Component, Dimension, Insets, Point, Rectangle};

use crate::html_pane::HtmlPane;
use crate::html_util;
use crate::messages::message;
use crate::parser::Parser;
use crate::text_area::{HyperlinkEvent, HyperlinkEventKind, RSyntaxTextArea};

const MATCHED_BRACKET_DELAY: u64 = 350;
const TIP_DELAY: u64 = 750;

/// A tooltip that can be focused.
pub(crate) struct Tip {
    popup: Popup,
    contents: Component,
    pane: HtmlPane,
    /// The text of the notice.
    text: String,
    focused: Cell<bool>,
}

#[derive(Default)]
pub(crate) struct Tips {
    tip: RefCell<Option<Rc<Tip>>>,
    timer: Timer,
    bracket_timer: Timer,
    bracket_popup: RefCell<Option<Popup>>,
    max_size: Cell<Option<Dimension>>,
}

pub(crate) fn tool_tip_background() -> Color {
    ui_manager::get_color("ToolTip.background").unwrap_or(Color::rgb(255, 255, 225))
}
/// Border of a window that has the color of the border of tooltips.
pub(crate) fn tool_tip_border(insets: Insets) -> Rc<dyn Border> {
    let empty: Rc<dyn Border> = Rc::new(EmptyBorder::new(insets));
    let border = ui_manager::get("ToolTip.border").as_border();
    let line: Option<Rc<dyn Border>> = match border {
        Some(b) => match b.as_any().downcast_ref::<FlatLineBorder>() {
            Some(l) => l.line_color().map(|c| Rc::new(LineBorder::new(c, 1)) as Rc<dyn Border>),
            None => b.as_any().is::<LineBorder>().then_some(b),
        },
        None => None,
    };
    match line {
        Some(l) => Rc::new(CompoundBorder::new(Some(l), Some(empty))),
        None => empty,
    }
}
/// A panel for a popup window that looks like a tooltip.
pub(crate) fn tool_tip_panel(insets: Insets) -> Component {
    let p = Component::panel(BorderLayout::new(0, 0));
    p.set_border(Some(tool_tip_border(insets)));
    p.set_background(Some(tool_tip_background()));
    p.set_opaque(true);
    p
}

/// A component that resizes its window if it is dragged.
pub(crate) fn size_grip(on_drag: impl Fn(i32, i32) + 'static) -> Component {
    let grip = Component::new(Kind::Panel);
    grip.set_opaque(false);
    grip.set_cursor(Cursor::ResizeSE);
    grip.set_size_filter(|_, _, _| Dimension::new(scale(16), scale(16)));
    grip.set_painter(|g, c| {
        g.set_color(ui_manager::get_color("SplitPaneDivider.gripColor").unwrap_or(Color::GRAY));
        let (w, h, s) = (c.width(), c.height(), scale(2));
        for (col, row) in [(1, 1), (2, 1), (3, 1), (1, 2), (2, 2), (1, 3)] {
            g.fill_rect(w - col * s * 2, h - row * s * 2, s, s);
        }
    });
    on_mouse_drag(grip, on_drag);
    grip
}
/// Invokes a function with the distance that the mouse was dragged.
fn on_mouse_drag(c: Component, f: impl Fn(i32, i32) + 'static) {
    let last = Cell::new(None);
    ui::add_event_handler(
        c,
        Rc::new(move |_, e| {
            let Event::Mouse(m) = e else { return false };
            let p = Point::new(m.window_x, m.window_y);
            match m.kind {
                MouseEventKind::Pressed => last.set(Some(p)),
                MouseEventKind::Dragged => {
                    if let Some(old) = last.replace(Some(p)) {
                        f(p.x - old.x, p.y - old.y);
                    }
                }
                MouseEventKind::Released => last.set(None),
                _ => return false,
            }
            true
        }),
    );
}

impl RSyntaxTextArea {
    //---- tooltips ----

    /// Text of the tooltip at a location and the parser that has created it.
    fn tip_at(&self, p: Point) -> Option<(String, Option<Rc<dyn Parser>>)> {
        if let Some((notice, parser)) = self.notice_at(p.x, p.y) {
            return Some((notice.tool_tip_text().into(), Some(parser)));
        }
        self.tool_tip_supplier().and_then(|s| s(self, p)).map(|s| (s, None))
    }
    /// The text of normal tooltips; `None` if focusable tips are used.
    pub(crate) fn tool_tip_at(&self, p: Point) -> Option<String> {
        if self.is_using_focusable_tips() { None } else { self.tip_at(p).map(|t| t.0) }
    }
    /// Maximum size of focusable tips. The default is 600x400.
    pub fn max_tip_size(&self) -> Option<Dimension> {
        self.tips().max_size.get()
    }
    pub fn set_max_tip_size(&self, size: Option<Dimension>) {
        self.tips().max_size.set(size);
    }
    /// The window with a tooltip that is currently visible, if it is a focusable tip.
    pub fn focusable_tip(&self) -> Option<Popup> {
        self.tips().tip.borrow().as_ref().map(|t| t.popup.clone())
    }
    /// Shows the tip for a location of this component without delay, or closes the tip if there is none.
    pub fn show_focusable_tip(&self, p: Point) {
        self.tips().timer.stop();
        let Some((text, parser)) = self.tip_at(p).filter(|t| !t.0.is_empty()) else { return self.close_tip() };
        if self.tips().tip.borrow().as_ref().is_some_and(|t| t.text == text) {
            return;
        }
        self.close_tip();
        let c = self.component();
        let is_html = text.get(..6).is_some_and(|s| s.eq_ignore_ascii_case("<html>"));
        let pane = HtmlPane::new(&if is_html { text.clone() } else { format!("<html>{}", html_util::escape(&text, "<br>", false)) });
        if let Some(f) = ui_manager::get_font("ToolTip.font").or_else(|| ui_manager::get_font("Label.font")) {
            pane.set_font(Some(f));
        }
        pane.set_opaque(true);
        pane.set_background(Some(tool_tip_background()));
        pane.set_foreground(Some(ui_manager::get_color("ToolTip.foreground").unwrap_or(Color::BLACK)));
        pane.fit(self.max_tip_size().unwrap_or(Dimension::new(scale(600), scale(400))));
        if let Some(max) = self.max_tip_size() {
            let d = pane.preferred_size();
            pane.set_preferred_content_size(Some(Dimension::new(d.width.min(max.width), d.height.min(max.height))));
        }
        pane.on_link(move |url| {
            let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() else { return };
            let event = HyperlinkEvent { kind: HyperlinkEventKind::Activated, url: Some(url.into()) };
            if let Some(p) = &parser {
                p.link_clicked(&a, &event);
            }
            a.close_tip();
        });

        let contents = tool_tip_panel(Insets::default());
        contents.add_with(pane.component(), "Center");
        let label = Component::label(&message("FocusHotkey"));
        let font = pane.font_or_default();
        label.set_font(Some(font.derive_size(font.size2d() - 1.0)));
        label.set_foreground(Some(ui_manager::get_color("Label.disabledForeground").unwrap_or(Color::GRAY)));
        label.set_prop("horizontalAlignment", constants::TRAILING);
        label.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 5, 0, 5)))));
        let bottom = Component::panel(BorderLayout::new(0, 0));
        bottom.set_opaque(false);
        bottom.add_with(Component::separator(constants::HORIZONTAL), "North");
        bottom.add_with(label, "Center");
        contents.add_with(bottom, "South");

        // clicking the tip makes it a normal window
        for part in [pane.component(), label, bottom] {
            ui::add_event_handler(
                part,
                Rc::new(move |_, e| {
                    let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() else { return false };
                    if let Event::Mouse(m) = e {
                        match m.kind {
                            MouseEventKind::Pressed => a.focus_tip(),
                            MouseEventKind::Exited => a.close_tip_if_outside(Point::new(m.window_x, m.window_y)),
                            _ => {}
                        }
                    }
                    false
                }),
            );
        }
        ui::add_event_handler(
            pane.component(),
            Rc::new(move |_, e| {
                let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() else { return false };
                match e {
                    Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key == "ESCAPE" => {
                        a.close_tip();
                        a.request_focus();
                        true
                    }
                    Event::Focus(f) if !f.gained => {
                        a.close_tip_if_unfocused();
                        false
                    }
                    _ => false,
                }
            }),
        );

        let size = contents.preferred_size();
        let mouse = popup::to_window(c, p);
        let screen = popup::screen_bounds(c);
        let (dx, dy) = (scale(18), scale(12));
        let mut y = mouse.y + dy;
        if y + size.height >= screen.y + screen.height {
            y = mouse.y - dy - size.height;
            if y < screen.y {
                y = screen.y + dy;
            }
        }
        let x = if self.is_left_to_right() { mouse.x - dx } else { mouse.x - size.width + dx };
        let x = x.min(screen.x + screen.width - size.width).max(screen.x);
        let popup = popup::show(Some(c), contents, x, y);
        *self.tips().tip.borrow_mut() = Some(Rc::new(Tip { popup, contents, pane, text, focused: Cell::new(false) }));
    }
    /// Closes the visible focusable tip.
    pub fn close_tip(&self) {
        self.tips().timer.stop();
        let tip = self.tips().tip.take();
        if let Some(t) = tip {
            let had_focus = t.has_focus();
            t.popup.hide();
            if had_focus {
                self.request_focus();
            }
            // this may be invoked by an event handler of the tip
            invoke_later(move || {
                if t.contents.is_alive() {
                    t.contents.dispose();
                }
            });
        }
    }
    fn close_tip_if_outside(&self, p: Point) {
        let tip = self.tips().tip.borrow().clone();
        if tip.is_some_and(|t| !t.focused.get() && !t.popup.bounds().contains(p.x, p.y)) {
            self.close_tip();
        }
    }
    fn close_tip_if_unfocused(&self) {
        let c = self.component();
        invoke_later(move || {
            let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() else { return };
            let tip = a.tips().tip.borrow().clone();
            if tip.is_some_and(|t| !t.has_focus() && !(focus::focus_owner() == Some(c) && !t.focused.get())) {
                a.close_tip();
            }
        });
    }
    /// Makes the visible tip focusable, movable and resizable.
    pub fn focus_tip(&self) {
        let tip = self.tips().tip.borrow().clone();
        let Some(t) = tip.filter(|t| !t.focused.replace(true)) else { return };
        let size = t.contents.size();
        t.contents.remove_all();
        let sp = Component::scroll_pane(t.pane.component());
        sp.set_border(None);
        sp.set_background(Some(tool_tip_background()));
        if let Some(v) = sp.viewport() {
            v.set_background(Some(tool_tip_background()));
        }
        sp.set_prop("horizontalScrollBarPolicy", scroll::NEVER);
        t.contents.add_with(sp, "Center");

        let bottom = Component::panel(BorderLayout::new(0, 0));
        bottom.add_with(Component::separator(constants::HORIZONTAL), "North");
        let popup = t.popup.clone();
        on_mouse_drag(bottom, move |dx, dy| {
            let b = popup.bounds();
            popup.set_location(b.x + dx, b.y + dy);
        });
        let (popup, pane) = (t.popup.clone(), t.pane.clone());
        bottom.add_with(
            size_grip(move |dx, dy| {
                let b = popup.bounds();
                let (w, h) = ((b.width + dx).max(scale(60)), (b.height + dy).max(scale(40)));
                pane.set_preferred_content_size(Some(Dimension::new(1, pane.height_for_width(w - scale(20)))));
                popup.set_size(w, h);
            }),
            "East",
        );
        t.contents.add_with(bottom, "South");
        let preferred = t.contents.preferred_size();
        t.popup.set_size(size.width.max(preferred.width), size.height.max(preferred.height).min(size.height + scale(20)));
        t.contents.validate();
        t.pane.request_focus();
    }

    /// Handles events of this component before other listeners.
    pub(crate) fn handle_tip_event(&self, e: &Event) -> bool {
        let tip = self.tips().tip.borrow().clone();
        let focused = tip.as_ref().is_some_and(|t| t.focused.get());
        match e {
            Event::Key(k) if k.kind == KeyEventKind::Pressed => {
                self.tips().timer.stop();
                self.close_matched_bracket_popup();
                if let Some(t) = tip {
                    if k.key == "F2" && !t.focused.get() {
                        self.focus_tip();
                        return true;
                    }
                    if k.key == "ESCAPE" {
                        self.close_tip();
                        return true;
                    }
                }
            }
            Event::Focus(f) if !f.gained => {
                self.tips().timer.stop();
                self.close_tip_if_unfocused();
            }
            Event::Mouse(m) if m.kind == MouseEventKind::Moved && !focused && self.is_using_focusable_tips() => {
                if let Some(t) = tip {
                    let b = t.popup.bounds();
                    let near = Rectangle::new(b.x, b.y - scale(15), b.width, b.height + scale(30));
                    if !near.contains(m.window_x, m.window_y) {
                        self.close_tip();
                    }
                }
                let (c, p) = (self.component(), Point::new(m.x, m.y));
                self.tips().timer.start(TIP_DELAY, None, move || {
                    if let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() {
                        a.show_focusable_tip(p);
                    }
                });
            }
            Event::Mouse(m) if matches!(m.kind, MouseEventKind::Exited | MouseEventKind::Pressed) => self.tips().timer.stop(),
            Event::Wheel(_) if !focused => {
                self.close_tip();
                self.close_matched_bracket_popup();
            }
            _ => {}
        }
        false
    }

    //---- matched bracket ----

    /// Shows the line of a bracket after a delay if it is above the visible area.
    pub(crate) fn show_matched_bracket_popup(&self, offset: Option<usize>) {
        self.close_matched_bracket_popup();
        let Some(offset) = offset.filter(|_| self.is_showing_matched_bracket_popup()) else { return };
        let c = self.component();
        self.tips().bracket_timer.start(MATCHED_BRACKET_DELAY, None, move || {
            if let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() {
                a.show_matched_bracket_popup_now(offset);
            }
        });
    }
    fn show_matched_bracket_popup_now(&self, offset: usize) {
        let c = self.component();
        let visible = scroll::visible_rect(c);
        if !self.is_showing() || offset > self.doc().len() || self.char_rect(offset).y >= visible.y {
            return;
        }
        let line = self.line_of_offset(offset);
        let mut html = format!("<html><style>body {{ font-size:\"{}pt\" }}</style><nobr>", self.font_or_default().size());
        // also the previous line if there is only the bracket
        let short = self.line_text(line).iter().filter(|c| !c.is_whitespace()).count() <= 1;
        for l in line - (short && line > 0) as usize..=line {
            html_util::append_line(&mut html, self, l);
            html.push_str("<br>");
        }
        let contents = tool_tip_panel(Insets::new(2, 5, 5, 5));
        let label = Component::label(&html);
        label.set_font(Some(self.font_or_default()));
        label.set_foreground(Some(self.foreground().unwrap_or(Color::BLACK)));
        contents.add_with(label, "Center");
        contents.set_size_filter(|_, _, d| Dimension::new(d.width.min(scale(800)), d.height));
        let p = popup::to_window(c, Point::new(visible.x, visible.y));
        let screen = popup::screen_bounds(c);
        let popup = popup::show(Some(c), contents, (p.x - 5).max(screen.x), (p.y - 24).max(screen.y));
        *self.tips().bracket_popup.borrow_mut() = Some(popup);
    }
    /// The popup window with the line of the matching bracket if it is visible.
    pub fn matched_bracket_popup(&self) -> Option<Popup> {
        self.tips().bracket_popup.borrow().clone()
    }
    pub(crate) fn close_matched_bracket_popup(&self) {
        self.tips().bracket_timer.stop();
        let popup = self.tips().bracket_popup.take();
        if let Some(p) = popup {
            p.hide();
            p.contents().dispose();
        }
    }
}

impl Tip {
    fn has_focus(&self) -> bool {
        focus::focus_owner().is_some_and(|f| self.contents.is_alive() && (f == self.contents || self.contents.is_ancestor_of(f)))
    }
}
