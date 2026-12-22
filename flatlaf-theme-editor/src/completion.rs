//! Popup that shows completions, and assistance for entering parameters of functions
//! (replacement for `AutoCompletion` of AutoComplete library).

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use flatlaf::Color;
use flatlaf::graphics::Graphics2D;
use flatlaf::laf::client_properties::{COMPONENT_FOCUS_OWNER, POPUP_DROP_SHADOW_PAINTED};
use flatlaf::swing::{list, scroll, text};
use flatlaf::ui::component::{Cursor, Kind};
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind, MouseEventKind};
use flatlaf::ui::popup::{self, Popup};
use flatlaf::ui::timer::{invoke_later, Timer};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui, Component, Dimension, Point, Value};

use crate::completion_provider::{kind_at_caret, line_before_caret, CompletionProvider, Match, Parameter};
use flatlaf::defaults::ui_manager;
use flatlaf::ui::border::LineBorder;
use crate::syntax_text_area::FlatSyntaxTextArea;

const AUTO_ACTIVATION_DELAY: u64 = 300;

/// Shows completions for a text area.
pub struct AutoCompletion {
    text_area: Component,
    provider: CompletionProvider,
    popup: RefCell<Option<Popup>>,
    list: Component,
    scroll_pane: Component,
    size: Cell<Dimension>,
    matches: RefCell<Vec<Match>>,
    /// Line in which the popup was opened.
    line: Cell<usize>,
    activation_timer: Timer,
    typed: Cell<Option<char>>,
    updating: Cell<bool>,

    parameters: RefCell<Rc<Vec<Parameter>>>,
    parameter_index: Cell<usize>,
    /// The user has closed the list of values.
    choices_closed: Cell<bool>,
    /// popup shows values for the current parameter
    showing_choices: Cell<bool>,
    parameter_popup: RefCell<Option<Popup>>,
}

fn size_grip(on_drag: impl Fn(i32, i32) + 'static) -> Component {
    let grip = Component::new(Kind::Panel);
    grip.set_cursor(Cursor::ResizeSE);
    grip.set_painter(|g: &mut Graphics2D, c: Component| {
        g.set_color(ui_manager::get_color("SplitPaneDivider.gripColor").unwrap_or(Color::GRAY));
        let (w, h, s) = (c.width(), c.height(), scale(2));
        for (col, row) in [(1, 1), (2, 1), (1, 2), (2, 2)] {
            g.fill_rect(w - col * s * 2, h - row * s * 2, s, s);
        }
    });
    let start: Cell<Option<Point>> = Cell::new(None);
    ui::add_event_handler(
        grip,
        Rc::new(move |_, e| {
            let Event::Mouse(m) = e else { return false };
            let p = Point::new(m.window_x, m.window_y);
            match m.kind {
                MouseEventKind::Pressed => start.set(Some(p)),
                MouseEventKind::Dragged => {
                    if let Some(old) = start.replace(Some(p)) {
                        on_drag(p.x - old.x, p.y - old.y);
                    }
                }
                MouseEventKind::Released => start.set(None),
                _ => return false,
            }
            true
        }),
    );
    grip
}

impl AutoCompletion {
    pub fn install(t: &FlatSyntaxTextArea) -> Rc<AutoCompletion> {
        let list = Component::list([] as [&str; 0]);
        list.set_focusable(false);
        let scroll_pane = Component::scroll_pane(list);
        scroll_pane.set_focusable(false);
        scroll_pane.put_client_property(POPUP_DROP_SHADOW_PAINTED, false);

        let a = Rc::new(AutoCompletion {
            text_area: t.component(),
            provider: CompletionProvider::default(),
            popup: RefCell::new(None),
            list,
            scroll_pane,
            size: Cell::new(Dimension::new(300, 400)),
            matches: RefCell::default(),
            line: Cell::new(0),
            activation_timer: Timer::new(),
            typed: Cell::new(None),
            updating: Cell::new(false),
            parameters: RefCell::default(),
            parameter_index: Cell::new(0),
            choices_closed: Cell::new(false),
            showing_choices: Cell::new(false),
            parameter_popup: RefCell::new(None),
        });

        // paint selection of completions as focused
        let a2 = Rc::downgrade(&a);
        let focused: Rc<dyn Fn(Component) -> bool> = Rc::new(move |_| a2.upgrade().is_some_and(|a| !a.is_choosing_parameter()));
        list.put_client_property(COMPONENT_FOCUS_OWNER, Value::Object(Rc::new(focused)));

        let a2 = Rc::downgrade(&a);
        let grip = size_grip(move |dx, dy| {
            if let Some(a) = a2.upgrade() {
                a.resize(dx, dy);
            }
        });
        scroll_pane.set_corner(scroll::LOWER_RIGHT_CORNER, Some(grip));
        let a2 = Rc::downgrade(&a);
        scroll_pane.set_size_filter(move |_, _, d| a2.upgrade().map_or(d, |a| a.popup_size(d)));

        // insert if double-clicked
        let a2 = Rc::downgrade(&a);
        ui::add_event_handler(
            list,
            Rc::new(move |_, e| {
                if let Event::Mouse(m) = e {
                    if m.kind == MouseEventKind::Clicked && m.click_count == 2 {
                        let a2 = a2.clone();
                        invoke_later(move || {
                            if let Some(a) = a2.upgrade() {
                                a.insert_selected();
                            }
                        });
                    }
                }
                false
            }),
        );

        let a2 = Rc::downgrade(&a);
        ui::add_event_handler(
            t.component(),
            Rc::new(move |_, e| {
                let Some(a) = a2.upgrade() else { return false };
                match e {
                    Event::Key(k) => a.handle_key(k),
                    Event::Focus(_) => {
                        // the focus may be moved temporarily
                        let a2 = Rc::downgrade(&a);
                        invoke_later(move || {
                            if let Some(a) = a2.upgrade().filter(|a| flatlaf::ui::focus::focus_owner() != Some(a.text_area)) {
                                a.close();
                            }
                        });
                        false
                    }
                    _ => false,
                }
            }),
        );
        let a2 = Rc::downgrade(&a);
        t.on_text_change(move |_| {
            if let Some(a) = a2.upgrade() {
                a.text_changed();
            }
        });
        let a2 = Rc::downgrade(&a);
        t.on_selection(move |_| {
            if let Some(a) = a2.upgrade() {
                a.update_later();
            }
        });
        t.on_dispose(move || {
            for c in [list, scroll_pane] {
                if c.is_alive() {
                    c.dispose();
                }
            }
        });
        a
    }

    fn text_area(&self) -> Option<FlatSyntaxTextArea> {
        Some(self.text_area).filter(|t| t.is_alive()).and_then(FlatSyntaxTextArea::of)
    }

    //---- popup ----

    pub fn is_popup_visible(&self) -> bool {
        self.popup.borrow().is_some()
    }

    /// Texts shown in the popup.
    pub fn visible_completions(&self) -> Vec<String> {
        self.matches.borrow().iter().map(|m| m.completion.to_string()).collect()
    }

    fn is_choosing_parameter(&self) -> bool {
        !self.current_choices().is_empty()
    }

    fn popup_size(&self, preferred: Dimension) -> Dimension {
        if self.is_choosing_parameter() {
            return Dimension::new(preferred.width.max(scale(150)), preferred.height);
        }
        let s = self.size.get();
        Dimension::new(scale(s.width), scale(s.height))
    }

    fn resize(&self, dx: i32, dy: i32) {
        let b = self.scroll_pane.size();
        let unscale = |v: i32| (v as f32 / scale(1000) as f32 * 1000.0) as i32;
        self.size.set(Dimension::new(unscale(b.width + dx).max(80), unscale(b.height + dy).max(60)));
        if let Some(p) = &*self.popup.borrow() {
            p.pack();
        }
    }

    /// Shows completions for the text at the caret.
    pub fn show(&self) {
        let Some(t) = self.text_area().filter(|t| t.is_editable()) else { return };
        let mut matches = self.current_choices();
        let choosing_parameter = !matches.is_empty();
        if matches.is_empty() {
            matches = self.provider.completions(&t);
        }
        if matches.is_empty() {
            return self.hide();
        }

        self.showing_choices.set(choosing_parameter);

        // update list
        let changed = matches != *self.matches.borrow();
        if changed {
            self.list.set_list_items(matches.iter().map(|m| Value::from(m.completion.to_string())).collect());
            self.list.set_prop("visibleRowCount", matches.len().min(10) as i32);
            *self.matches.borrow_mut() = matches;
        }
        let policy = if choosing_parameter { scroll::AS_NEEDED } else { scroll::ALWAYS };
        self.scroll_pane.set_prop("verticalScrollBarPolicy", policy);
        self.scroll_pane.set_prop("horizontalScrollBarPolicy", policy);

        // show popup below the caret, or above if there is not enough space
        if self.popup.borrow().is_none() {
            self.scroll_pane.update_component_tree_ui();
            self.scroll_pane.set_border(Some(Rc::new(LineBorder::new(ui_manager::get_color("PopupMenu.borderColor").unwrap_or(Color::GRAY), 1))));
            let offset = if choosing_parameter { self.matches.borrow()[0].range.start } else { t.caret_position() };
            let r = text::model_to_view(t.component(), offset);
            let gap = scale(if choosing_parameter { 5 } else { 1 });
            let p = popup::to_window(t.component(), Point::new(r.x, r.y));
            let (size, screen) = (self.scroll_pane.preferred_size(), popup::screen_bounds(t.component()));
            let mut y = p.y + r.height + gap;
            if y + size.height > screen.y + screen.height && p.y - size.height >= screen.y {
                y = p.y - size.height;
            }
            let x = p.x.min(screen.x + screen.width - size.width).max(screen.x);
            self.line.set(t.line_of_offset(t.caret_position()));
            *self.popup.borrow_mut() = Some(popup::show(Some(t.component()), self.scroll_pane, x, y));
            self.select(0);
        } else if changed {
            if choosing_parameter {
                if let Some(p) = &*self.popup.borrow() {
                    p.pack();
                }
            }
            self.select(0);
        }
    }

    fn select(&self, i: usize) {
        self.list.set_selected_index(Some(i));
        self.list.ensure_index_is_visible(i);
    }

    pub fn hide(&self) {
        self.activation_timer.stop();
        self.matches.borrow_mut().clear();
        let popup = self.popup.borrow_mut().take();
        if let Some(p) = popup {
            p.hide();
        }
    }

    fn close(&self) {
        self.hide();
        self.end_parameters();
    }

    //---- events ----

    fn text_changed(self: &Rc<Self>) {
        self.activation_timer.stop();
        if let Some(ch) = self.typed.take() {
            let a = Rc::downgrade(self);
            self.activation_timer.start(AUTO_ACTIVATION_DELAY, None, move || {
                let Some(a) = a.upgrade().filter(|a| !a.is_popup_visible()) else { return };
                let Some(t) = a.text_area() else { return };
                if kind_at_caret(&t).is_some_and(|k| k.is_auto_activation_char(ch)) && line_before_caret(&t).ends_with(ch) {
                    a.show();
                }
            });
        }
        self.update_later();
    }

    /// Updates the popups after the text and the caret were changed.
    fn update_later(self: &Rc<Self>) {
        if (!self.is_popup_visible() && !self.is_entering_parameters()) || self.updating.replace(true) {
            return;
        }
        let a = Rc::downgrade(self);
        invoke_later(move || {
            let Some(a) = a.upgrade() else { return };
            a.updating.set(false);
            let Some(t) = a.text_area() else { return };
            a.update_parameters(&t);
            let caret_line = t.line_of_offset(t.caret_position());
            if a.is_popup_visible() {
                // do not show other completions if no parameter value matches
                if caret_line == a.line.get() && a.showing_choices.get() == a.is_choosing_parameter() {
                    a.show();
                } else {
                    a.hide();
                }
            }
        });
    }

    fn handle_key(self: &Rc<Self>, e: &KeyEvent) -> bool {
        self.typed.set(None);
        match e.kind {
            KeyEventKind::Pressed => {}
            KeyEventKind::Typed => {
                if e.ch == Some(')') && self.is_entering_parameters() && !self.is_popup_visible() {
                    if let Some(t) = self.text_area() {
                        // type over closing parenthesis
                        let ranges = t.parameter_ranges();
                        if ranges.last().is_some_and(|r| r.end == t.caret_position()) {
                            self.go_to_end();
                            return true;
                        }
                    }
                }
                self.typed.set(e.ch);
                return false;
            }
            _ => return false,
        }

        let key = e.key_stroke().to_string();
        if key == "ctrl SPACE" {
            self.choices_closed.set(false);
            self.show();
            return true;
        }
        if self.is_popup_visible() {
            let action = match key.as_str() {
                "UP" => "selectPreviousRow",
                "DOWN" => "selectNextRow",
                "PAGE_UP" => "scrollUp",
                "PAGE_DOWN" => "scrollDown",
                "HOME" => "selectFirstRow",
                "END" => "selectLastRow",
                "ENTER" => {
                    self.insert_selected();
                    return true;
                }
                "TAB" if !self.is_choosing_parameter() => {
                    self.insert_selected();
                    return true;
                }
                "ESCAPE" => {
                    self.choices_closed.set(true);
                    self.hide();
                    return true;
                }
                _ => "",
            };
            if !action.is_empty() {
                let (selected, len) = (self.list.selected_index().unwrap_or(0), self.list.list_len());
                // wrap around
                match action {
                    "selectPreviousRow" if selected == 0 => self.select(len - 1),
                    "selectNextRow" if selected == len - 1 => self.select(0),
                    _ => {
                        list::perform_action(self.list, action);
                    }
                }
                return true;
            }
        }
        if self.is_entering_parameters() {
            match key.as_str() {
                "TAB" => self.move_to_parameter(1),
                "shift TAB" => self.move_to_parameter(-1),
                "ENTER" => self.go_to_end(),
                "ESCAPE" => self.close(),
                _ => return false,
            }
            return true;
        }
        false
    }

    /// Inserts the selected completion.
    pub fn insert_selected(self: &Rc<Self>) {
        let Some(t) = self.text_area() else { return };
        let Some(m) = self.list.selected_index().and_then(|i| self.matches.borrow().get(i).cloned()) else { return };
        let choosing_parameter = self.is_choosing_parameter();
        self.hide();
        match &m.completion.parameters {
            Some(p) => self.start_parameters(&t, &m, p.clone()),
            None => {
                t.replace_range(&m.completion.text, m.range.clone());
                t.set_caret_position(m.range.start + m.completion.text.chars().count());
                if choosing_parameter {
                    if self.parameter_index.get() + 1 < self.parameters.borrow().len() {
                        self.move_to_parameter(1);
                    } else {
                        self.go_to_end();
                    }
                }
            }
        }
        t.request_focus();
    }

    //---- parameters ----

    pub fn is_entering_parameters(&self) -> bool {
        !self.parameters.borrow().is_empty()
    }

    fn start_parameters(self: &Rc<Self>, t: &FlatSyntaxTextArea, m: &Match, parameters: Rc<Vec<Parameter>>) {
        self.end_parameters();
        let mut s = format!("{}(", m.completion.text);
        let mut ranges = Vec::new();
        for (i, p) in parameters.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            let start = m.range.start + s.len();
            s.push_str(p.name);
            ranges.push(start..start + p.name.len());
        }
        s.push(')');
        t.replace_range(&s, m.range.clone());
        t.set_parameter_ranges(ranges);
        *self.parameters.borrow_mut() = parameters;
        self.select_parameter(t, 0);
    }

    fn select_parameter(self: &Rc<Self>, t: &FlatSyntaxTextArea, i: usize) {
        let Some(r) = t.parameter_ranges().get(i).cloned() else { return };
        self.parameter_index.set(i);
        self.choices_closed.set(false);
        t.select(r.start, r.end);
        self.show_parameter_popup(t);
        if self.is_choosing_parameter() {
            self.show();
        }
    }

    fn move_to_parameter(self: &Rc<Self>, d: i32) {
        self.hide();
        let n = self.parameters.borrow().len() as i32;
        if let Some(t) = self.text_area().filter(|_| n > 0) {
            self.select_parameter(&t, (self.parameter_index.get() as i32 + d).rem_euclid(n) as usize);
        }
    }

    /// Moves the caret behind the closing parenthesis.
    fn go_to_end(&self) {
        if let Some(t) = self.text_area() {
            let end = t.parameter_ranges().last().map(|r| r.end + 1);
            self.close();
            if let Some(end) = end {
                t.set_caret_position(end);
            }
        }
    }

    fn end_parameters(&self) {
        *self.parameters.borrow_mut() = Rc::default();
        if let Some(t) = self.text_area().filter(|t| !t.parameter_ranges().is_empty()) {
            t.set_parameter_ranges(Vec::new());
        }
        let popup = self.parameter_popup.borrow_mut().take();
        if let Some(p) = popup {
            let contents = p.contents();
            p.hide();
            contents.dispose();
        }
    }

    fn update_parameters(self: &Rc<Self>, t: &FlatSyntaxTextArea) {
        if !self.is_entering_parameters() {
            return;
        }
        let caret = t.caret_position();
        let index = t.parameter_ranges().iter().position(|r: &Range<usize>| r.start <= caret && caret <= r.end);
        match index {
            Some(i) if i == self.parameter_index.get() => {}
            Some(i) => {
                self.parameter_index.set(i);
                self.choices_closed.set(false);
                self.hide();
                self.show_parameter_popup(t);
            }
            None => return self.end_parameters(),
        }
        if !self.is_popup_visible() && self.is_choosing_parameter() {
            self.show();
        }
    }

    /// Values for the current parameter that start with the text before the caret.
    fn current_choices(&self) -> Vec<Match> {
        let index = self.parameter_index.get();
        let Some(parameter) = self.parameters.borrow().get(index).copied() else { return Vec::new() };
        let Some(t) = self.text_area().filter(|_| !self.choices_closed.get()) else { return Vec::new() };
        let Some(mut range) = t.parameter_ranges().get(index).cloned() else { return Vec::new() };
        let entered = t.text_range(range.start..t.selection_start().clamp(range.start, range.end));
        // there may be several options separated by spaces
        let word = entered.rsplit(' ').next().unwrap_or_default();
        range.start += entered.chars().count() - word.chars().count();
        let choices = parameter.choices().into_iter().filter(|c| c.text.starts_with(word) && c.text != word);
        let mut choices: Vec<Match> = choices.map(|completion| Match { completion, range: range.clone() }).collect();
        choices.sort_by_key(|m| m.completion.text.to_lowercase());
        choices
    }

    /// Shows the parameters and the description of the current parameter above the text.
    fn show_parameter_popup(&self, t: &FlatSyntaxTextArea) {
        let old = self.parameter_popup.borrow_mut().take();
        if let Some(p) = old {
            let contents = p.contents();
            p.hide();
            contents.dispose();
        }
        let index = self.parameter_index.get();
        let parameters = self.parameters.borrow().clone();
        let names: Vec<String> = parameters.iter().enumerate().map(|(i, p)| if i == index { format!("<b>{}</b>", p.name) } else { p.name.to_string() }).collect();
        let tip = Component::new(Kind::ToolTip);
        tip.put_client_property(POPUP_DROP_SHADOW_PAINTED, false);
        tip.set_prop("tipText", format!("<html>{}<br>{}</html>", names.join(","), parameters[index].description));
        let Some(start) = t.parameter_ranges().first().map(|r| r.start) else { return };
        let r = text::model_to_view(t.component(), start);
        let p = popup::to_window(t.component(), Point::new(r.x, r.y));
        let (size, screen) = (tip.preferred_size(), popup::screen_bounds(t.component()));
        let mut y = p.y - size.height - scale(5);
        if y < screen.y {
            // below the text and the list of values
            y = p.y + r.height + scale(2) + if self.is_choosing_parameter() { self.scroll_pane.preferred_size().height } else { 0 };
        }
        let x = (p.x - scale(7)).min(screen.x + screen.width - size.width).max(screen.x);
        *self.parameter_popup.borrow_mut() = Some(popup::show(Some(t.component()), tip, x, y));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flatlaf::swing::window;
    use flatlaf::swing::input;
    use std::time::{Duration, Instant};

    struct Fixture {
        window: Component,
        t: FlatSyntaxTextArea,
        a: Rc<AutoCompletion>,
    }

    impl Fixture {
        fn new(text: &str) -> Fixture {
            crate::resources::install();
            flatlaf::laf::themes::FlatLightLaf::setup();
            let t = FlatSyntaxTextArea::new();
            t.set_text(text);
            let a = AutoCompletion::install(&t);
            let w = window::frame("");
            window::set_content_pane(w, t.component());
            w.set_size(600, 400);
            window::show(w);
            w.validate();
            t.set_caret_position(text.chars().count());
            t.request_focus();
            let f = Fixture { window: w, t, a };
            f.run(0);
            f
        }
        fn run(&self, ms: u64) {
            for _ in 0..4 {
                flatlaf::ui::timer::run_due(Instant::now() + Duration::from_millis(ms));
            }
        }
        fn key(&self, stroke: &str) {
            let (modifiers, key) = match stroke.rsplit_once(' ') {
                Some((m, k)) => (flatlaf::laf::input_maps::KeyStroke::parse(&format!("{} A", m)).unwrap().modifiers, k),
                None => (0, stroke),
            };
            input::key_event(self.window, &KeyEvent { kind: KeyEventKind::Pressed, key: key.into(), ch: None, modifiers, consumed: false });
            self.run(0);
        }
        fn typed(&self, s: &str) {
            for ch in s.chars() {
                input::key_event(self.window, &KeyEvent { kind: KeyEventKind::Typed, key: "".into(), ch: Some(ch), modifiers: 0, consumed: false });
                self.run(0);
            }
        }
        fn text(&self) -> String {
            self.t.doc().text()
        }
    }

    #[test]
    fn popup() {
        let f = Fixture::new("");
        f.typed("Button.back");
        assert!(!f.a.is_popup_visible());
        // shown automatically
        f.run(AUTO_ACTIVATION_DELAY + 1);
        assert!(f.a.is_popup_visible());
        assert_eq!(f.a.visible_completions(), ["Button.background = "]);
        f.key("ESCAPE");
        assert!(!f.a.is_popup_visible());

        f.key("ctrl SPACE");
        assert!(f.a.is_popup_visible());
        // updated while typing
        f.key("BACK_SPACE");
        f.key("BACK_SPACE");
        let n = f.a.visible_completions().len();
        assert!(f.a.is_popup_visible() && n >= 1, "{}", n);
        f.key("UP");
        assert_eq!(f.a.list.selected_index(), Some(n - 1));
        f.key("DOWN");
        assert_eq!(f.a.list.selected_index(), Some(0));
        f.key("ENTER");
        assert_eq!(f.text(), "Button.background = ");
        assert!(!f.a.is_popup_visible());
        f.window.dispose();
    }

    #[test]
    fn parameters() {
        let f = Fixture::new("a = lighte");
        f.key("ctrl SPACE");
        assert!(f.a.visible_completions()[0].starts_with("lighten"), "{:?}", f.a.visible_completions());
        f.key("ENTER");
        assert!(f.a.is_entering_parameters());
        f.typed("#f00");
        f.key("TAB");
        f.typed("10%");
        assert!(f.text().starts_with("a = lighten(#f00,10%"), "{}", f.text());
        assert!(f.text().ends_with(')'), "{}", f.text());
        // choose option
        f.key("TAB");
        assert!(f.a.is_popup_visible());
        f.key("ESCAPE");
        assert!(!f.a.is_popup_visible() && f.a.is_entering_parameters());
        f.key("ENTER");
        assert!(!f.a.is_entering_parameters());
        assert_eq!(f.t.caret_position(), f.text().chars().count());
        f.window.dispose();
    }
}
