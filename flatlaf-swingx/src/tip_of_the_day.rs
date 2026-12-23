//! Tip of the day (port of `FlatTipOfTheDayUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::ui::set_ui_class;
use flatlaf::graphics::Graphics2D;
use flatlaf::style_fields;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::{is_html, window};
use flatlaf::ui::border::{EmptyBorder, FlatEmptyBorder};
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::styling::StyleFields;
use flatlaf::ui::{install_border, install_opaque, with_ui, ComponentUI, Kind, LayoutManager};
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Component, Dimension, Insets};


/// Content of a tip.
#[derive(Clone)]
pub enum TipContent {
    /// Text or HTML.
    Text(String),
    /// Creates a component that shows the tip.
    Component(Rc<dyn Fn() -> Component>),
}

/// A tip with a name.
#[derive(Clone)]
pub struct Tip {
    pub name: String,
    pub content: TipContent,
}

impl Tip {
    pub fn new(name: &str, text: &str) -> Tip {
        Tip { name: name.into(), content: TipContent::Text(text.into()) }
    }
    pub fn with_component(name: &str, f: impl Fn() -> Component + 'static) -> Tip {
        Tip { name: name.into(), content: TipContent::Component(Rc::new(f)) }
    }
}

/// Reads tips from the text of a properties file (`TipLoader`): `tip.1.description`, `tip.1.name`,
/// `tip.2.description` etc. The name is optional. Fails if a tip has only a name.
pub fn load_tips(properties: &str) -> Result<Vec<Tip>, String> {
    let p = flatlaf::defaults::properties::parse_properties(properties);
    let mut tips = Vec::new();
    loop {
        let i = tips.len() + 1;
        let get = |k: &str| p.iter().rev().find(|x| x.0 == format!("tip.{i}.{k}")).map(|x| x.1.clone());
        match (get("name"), get("description")) {
            (n, Some(d)) => tips.push(Tip::new(&n.unwrap_or_default(), &d)),
            (Some(n), None) => return Err(format!("No description for name {n}")),
            _ => return Ok(tips),
        }
    }
}

struct Data {
    tips: RefCell<Vec<Tip>>,
    current: Cell<usize>,
}

component_type! {
    /// Shows tips (`JXTipOfTheDay`).
    ///
    /// Fires [change listeners](Component::on_change) if another tip is shown.
    JXTipOfTheDay, Data
}

impl JXTipOfTheDay {
    pub fn new(tips: Vec<Tip>) -> JXTipOfTheDay {
        let c = Component::new_raw(Kind::Custom("swingx/TipOfTheDayUI"));
        let t = JXTipOfTheDay::attach(c, Data { tips: RefCell::new(tips), current: Cell::new(0) });
        c.set_layout(Some(BorderLayout::new(0, 0)));
        set_ui_class(c, "swingx/TipOfTheDayUI", |_| Rc::new(FlatTipOfTheDayUI::new()));
        t
    }

    pub fn tips(&self) -> Vec<Tip> {
        self.data.tips.borrow().clone()
    }
    pub fn set_tips(&self, tips: Vec<Tip>) {
        *self.data.tips.borrow_mut() = tips;
        self.data.current.set(0);
        self.show_current_tip();
    }
    /// Index of the shown tip.
    pub fn current_tip(&self) -> usize {
        self.data.current.get()
    }
    /// Shows the tip with the given index.
    ///
    /// # Panics
    /// If there is no such tip.
    pub fn set_current_tip(&self, i: usize) {
        assert!(i < self.data.tips.borrow().len(), "invalid tip index");
        if self.data.current.replace(i) != i {
            self.show_current_tip();
            self.component.fire(ListenerKind::Change);
        }
    }
    pub fn next_tip(&self) {
        let n = self.data.tips.borrow().len();
        if n > 0 {
            self.set_current_tip((self.current_tip() + 1) % n);
        }
    }
    pub fn previous_tip(&self) {
        let n = self.data.tips.borrow().len();
        if n > 0 {
            self.set_current_tip((self.current_tip() + n - 1) % n);
        }
    }
    fn show_current_tip(&self) {
        with_ui::<FlatTipOfTheDayUI, _>(self.component, |ui| ui.show_current_tip(self));
    }

    /// Shows the tips in a dialog. The function returns immediately; `on_close` gets the state
    /// of the check box "Show tips on startup".
    pub fn show_dialog(&self, parent: Option<Component>, show_on_startup: bool, on_close: impl FnOnce(bool) + 'static) -> Component {
        let text = |key: &str, default: &str| ui_manager::get_string(key).unwrap_or_else(|| default.to_string());
        let d = window::dialog(parent.and_then(|p| p.window()), &text("TipOfTheDay.dialogTitle", "Tip of the Day"), true);
        let content = window::content_pane(d);
        content.set_border(Some(Rc::new(FlatEmptyBorder::new_tlbr(10, 10, 10, 10))));
        content.set_layout(Some(BorderLayout::new(scale(10), scale(10))));
        content.add_to(self.component, "Center");

        let bottom = Component::panel(BorderLayout::new(0, 0));
        let show = Component::check_box(&text("TipOfTheDay.showOnStartupText", "Show tips on startup"));
        show.set_selected(show_on_startup);
        bottom.add_to(show, "Center");
        let buttons = Component::panel(Rc::new(ButtonsLayout));
        let back = Component::button(&text("TipOfTheDay.previousTipText", "< Back"));
        let next = Component::button(&text("TipOfTheDay.nextTipText", "Next >"));
        let close = Component::button(&text("TipOfTheDay.closeText", "Close"));
        for b in [back, next, close] {
            buttons.add(b);
        }
        bottom.add_to(buttons, "After");
        content.add_to(bottom, "South");

        let this = self.clone();
        back.on_action(move |_| this.previous_tip());
        let this = self.clone();
        next.on_action(move |_| this.next_tip());
        close.on_action(move |_| window::close(d));
        flatlaf::swing::button::set_default_button(d, Some(close));

        let c = self.component;
        let on_close = RefCell::new(Some(on_close));
        window::on_closed(d, move |d| {
            let selected = show.is_selected();
            // the component may be shown again
            if let Some(p) = c.parent() {
                p.remove(c);
            }
            if let Some(f) = on_close.take() {
                f(selected);
            }
            d.dispose();
        });
        window::pack(d);
        window::set_location_relative_to(d, parent);
        window::show(d);
        close.request_focus();
        d
    }
}

/// Arranges the buttons with equal width.
struct ButtonsLayout;

impl ButtonsLayout {
    const GAP: i32 = 9;

    fn button_size(parent: Component) -> Dimension {
        parent.children().iter().map(|c| c.preferred_size()).fold(Dimension::default(), |a, b| Dimension::new(a.width.max(b.width), a.height.max(b.height)))
    }
}

impl LayoutManager for ButtonsLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        let d = ButtonsLayout::button_size(parent);
        let n = parent.children().len() as i32;
        Dimension::new(d.width * n + scale(ButtonsLayout::GAP) * (n - 1), d.height)
    }
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        self.preferred_layout_size(parent)
    }
    fn layout_container(&self, parent: Component) {
        let d = ButtonsLayout::button_size(parent);
        let n = parent.children().len() as i32;
        for (i, c) in parent.children().into_iter().enumerate() {
            let i = if parent.is_left_to_right() { i as i32 } else { n - 1 - i as i32 };
            c.set_bounds_xywh(i * (d.width + scale(ButtonsLayout::GAP)), (parent.height() - d.height) / 2, d.width, d.height);
        }
    }
}

style_fields! {
    pub struct FlatTipOfTheDayUIStyle {
        "tipAreaInsets" tip_area_insets: Insets = ui_manager::get_insets("TipOfTheDay.tipAreaInsets").unwrap_or_default(),
    }
}

/// Delegate for tips.
pub struct FlatTipOfTheDayUI {
    pub s: FlatTipOfTheDayUIStyle,
    label: Cell<Option<Component>>,
    tip_area: Cell<Option<Component>>,
}

impl FlatTipOfTheDayUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatTipOfTheDayUI {
        FlatTipOfTheDayUI { s: FlatTipOfTheDayUIStyle::new(), label: Cell::new(None), tip_area: Cell::new(None) }
    }

    fn show_current_tip(&self, t: &JXTipOfTheDay) {
        let Some(area) = self.tip_area.get() else { return };
        for c in area.children() {
            area.remove(c);
            c.dispose();
        }
        let Some(tip) = t.data.tips.borrow().get(t.current_tip()).cloned() else { return };
        let view = match tip.content {
            TipContent::Component(f) => f(),
            TipContent::Text(text) => {
                let view = if is_html(&text) {
                    let v = Component::new(Kind::EditorPane);
                    v.set_prop("contentType", "text/html");
                    v.set_text(&text);
                    v
                } else {
                    let v = Component::text_area(&text, 0, 0);
                    v.set_prop("lineWrap", true);
                    v.set_prop("wrapStyleWord", true);
                    v
                };
                view.set_font_ex(ui_manager::get_font("TipOfTheDay.font"), false);
                view.set_editable(false);
                view.set_opaque(false);
                view.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
                view.set_caret_position(0);
                view
            }
        };
        let sp = Component::scroll_pane(view);
        sp.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
        sp.set_opaque(false);
        if let Some(vp) = sp.viewport() {
            vp.set_opaque(false);
        }
        area.add_to(sp, "Center");
        area.revalidate();
        area.repaint();
    }
}

impl ComponentUI for FlatTipOfTheDayUI {
    fn install_ui(&self, c: Component) {
        if c.background_prop().is_replaceable() {
            c.set_background_ex(ui_manager::get_color("TipOfTheDay.background"), true);
        }
        if c.font_prop().is_replaceable() {
            c.set_font_ex(ui_manager::get_font("TipOfTheDay.font"), true);
        }
        install_border(c, "TipOfTheDay.");
        install_opaque(c, true);

        let text = ui_manager::get_string("TipOfTheDay.didYouKnowText").unwrap_or_else(|| "Did you know...".into());
        let label = Component::label(&text);
        label.set_icon(ui_manager::get_icon("TipOfTheDay.icon"));
        label.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(22, 15, 22, 15)))));
        c.add_to(label, "North");
        self.label.set(Some(label));

        let area = Component::panel(BorderLayout::new(0, 0));
        area.set_opaque(false);
        c.add_to(area, "Center");
        self.tip_area.set(Some(area));
        self.style_applied(c);
        if let Some(t) = JXTipOfTheDay::of(c) {
            self.show_current_tip(&t);
        }
    }
    fn uninstall_ui(&self, c: Component) {
        for x in [self.label.take(), self.tip_area.take()].into_iter().flatten() {
            c.remove(x);
            x.dispose();
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if let Some(bg) = c.background().filter(|_| c.is_opaque()) {
            g.set_color(bg);
            g.fill_rect(0, 0, c.width(), c.height());
        }
    }
    fn paint(&self, _g: &mut Graphics2D, _c: Component) {}
    fn preferred_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(scale(420), scale(175)))
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("JXTipOfTheDay".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn style_applied(&self, _c: Component) {
        if let Some(area) = self.tip_area.get() {
            area.set_border(Some(Rc::new(FlatEmptyBorder::new(self.s.tip_area_insets.get()))));
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
