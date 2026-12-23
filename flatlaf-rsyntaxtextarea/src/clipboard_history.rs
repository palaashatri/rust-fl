//! Texts that were copied recently (`ClipboardHistory` and `ClipboardHistoryPopup`).

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use flatlaf::laf::provide_error_feedback;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::text;
use flatlaf::ui::popup;
use flatlaf::ui::timer::invoke_later;
use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
use flatlaf::ui::{self, focus};
use flatlaf::util::ui_scale::scale;
use flatlaf::{Component, Dimension, Insets, Point, Value};

use crate::messages::message;
use crate::text_area::RSyntaxTextArea;
use crate::tips::tool_tip_panel;

/// Texts that were copied in all text areas.
pub struct ClipboardHistory;

thread_local! {
    static HISTORY: RefCell<VecDeque<String>> = const { RefCell::new(VecDeque::new()) };
    static MAX_SIZE: Cell<usize> = const { Cell::new(12) };
}

impl ClipboardHistory {
    /// Adds a text or moves it to the front.
    pub fn add(text: &str) {
        HISTORY.with_borrow_mut(|h| {
            h.retain(|t| t != text);
            h.push_front(text.into());
        });
        ClipboardHistory::trim();
    }
    /// All texts; the last one that was copied is the first one.
    pub fn texts() -> Vec<String> {
        HISTORY.with_borrow(|h| h.iter().cloned().collect())
    }
    pub fn clear() {
        HISTORY.with_borrow_mut(|h| h.clear());
    }
    pub fn max_size() -> usize {
        MAX_SIZE.get()
    }
    pub fn set_max_size(size: usize) {
        MAX_SIZE.set(size);
        ClipboardHistory::trim();
    }
    fn trim() {
        HISTORY.with_borrow_mut(|h| h.truncate(MAX_SIZE.get()));
    }
}

/// Beginning of the first line.
fn label(text: &str) -> String {
    let line = text.split('\n').next().unwrap_or_default();
    let mut s: String = line.chars().take(50).collect();
    if s.len() < text.len() {
        s += "...";
    }
    s
}

/// Shows the texts below the caret. The selected one is inserted with Enter or a double-click.
pub(crate) fn show_popup(area: &RSyntaxTextArea) {
    let texts = ClipboardHistory::texts();
    if texts.is_empty() {
        return provide_error_feedback(Some(area.component()));
    }
    let c = area.component();
    let contents = tool_tip_panel(Insets::new(2, 5, 5, 5));
    contents.add_with(Component::label(&message("Action.ClipboardHistory.Popup.Label")), "North");
    let list = Component::list([] as [&str; 0]);
    list.set_list_items(texts.iter().map(|t| Value::from(label(t))).collect());
    list.set_prop("visibleRowCount", texts.len().min(8) as i32);
    list.set_selected_index(Some(0));
    contents.add_with(Component::scroll_pane(list), "Center");
    contents.set_size_filter(|_, _, d| Dimension::new(d.width.clamp(scale(200), scale(300)), d.height));

    let r = text::model_to_view(c, area.caret_position());
    let p = popup::to_window(c, Point::new(r.x, r.y));
    let (size, screen) = (contents.preferred_size(), popup::screen_bounds(c));
    let mut y = p.y + r.height + 1;
    if y + size.height > screen.y + screen.height && p.y - 1 - size.height >= screen.y {
        y = p.y - 1 - size.height;
    }
    let popup = popup::show(Some(c), contents, p.x.min(screen.x + screen.width - size.width).max(screen.x), y);

    let close = {
        let popup = popup.clone();
        Rc::new(move |text: Option<&str>| {
            if !popup.is_visible() {
                return;
            }
            popup.hide();
            let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() else { return };
            if let Some(t) = text {
                a.replace_selection(t);
                ClipboardHistory::add(t);
            }
            if focus::focus_owner().is_none_or(|f| !f.is_showing()) || text.is_some() {
                a.request_focus();
            }
            invoke_later(move || {
                if contents.is_alive() {
                    contents.dispose();
                }
            });
        })
    };
    let insert = {
        let close = close.clone();
        move || close(list.selected_index().and_then(|i| texts.get(i)).map(String::as_str))
    };
    ui::add_event_handler(
        list,
        Rc::new(move |list, e| {
            let count = list.list_items().len();
            let move_to = |i: usize| {
                list.set_selected_index(Some(i));
                list.ensure_index_is_visible(i);
            };
            match e {
                Event::Key(k) if k.kind == KeyEventKind::Pressed => {
                    let i = list.selected_index().unwrap_or(0);
                    match k.key.as_str() {
                        "ESCAPE" => {
                            close(None);
                            if c.is_alive() {
                                c.request_focus();
                            }
                        }
                        "ENTER" => insert(),
                        "UP" if i == 0 => move_to(count - 1),
                        "DOWN" if i + 1 == count => move_to(0),
                        _ => return false,
                    }
                    true
                }
                Event::Mouse(m) if m.kind == MouseEventKind::Clicked && m.is_left() && m.click_count == 2 => {
                    insert();
                    true
                }
                Event::Focus(f) if !f.gained => {
                    close(None);
                    false
                }
                _ => false,
            }
        }),
    );
    list.request_focus();
}
