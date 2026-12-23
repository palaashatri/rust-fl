//! Color choosers (`JColorChooser`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::layout::{BorderLayout, FlowAlign, FlowLayout, CENTER, SOUTH};
use super::{button, window};
use crate::defaults::ui_manager;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::{Event, KeyEventKind};
use crate::ui::flat::color_chooser as ui;
use crate::Color;

/// Component that lets the user choose a color (`AbstractColorChooserPanel`).
#[derive(Clone)]
pub struct ColorChooserPanel {
    pub name: String,
    pub mnemonic: Option<char>,
    pub component: Component,
}

pub(crate) struct ColorChooserModel {
    pub color: Cell<Color>,
    /// additional panels
    pub panels: RefCell<Vec<ColorChooserPanel>>,
    /// `None` for the default preview panel, `Some(None)` for no preview
    pub preview: Cell<Option<Option<Component>>>,
    /// recently chosen swatches; newest first
    pub recent: RefCell<Vec<Color>>,
}

pub(crate) fn init(c: Component) {
    c.set_model(Rc::new(ColorChooserModel { color: Cell::new(Color::WHITE), panels: RefCell::default(), preview: Cell::new(None), recent: RefCell::default() }));
}

pub(crate) fn model(c: Component) -> Rc<ColorChooserModel> {
    c.model::<ColorChooserModel>().expect("color chooser")
}

impl Component {
    /// Creates a color chooser.
    pub fn color_chooser(color: Color) -> Component {
        let c = Component::new(Kind::ColorChooser);
        c.set_chooser_color(color);
        ui::clear_old_color(c);
        c
    }
    /// The chosen color.
    pub fn chooser_color(self) -> Color {
        model(self).color.get()
    }
    pub fn set_chooser_color(self, color: Color) {
        if model(self).color.replace(color) != color {
            ui::color_changed(self);
            self.fire(ListenerKind::Change);
        }
    }
    /// Adds a panel with a component that sets the color with [`Component::set_chooser_color`].
    pub fn add_color_chooser_panel(self, p: ColorChooserPanel) {
        model(self).panels.borrow_mut().push(p);
        ui::rebuild(self);
    }
    /// Sets the component that shows a preview of the color; `None` for no preview.
    pub fn set_color_preview(self, p: Option<Component>) {
        model(self).preview.set(Some(p));
        ui::rebuild(self);
    }
}

/// Shows a color chooser in a modal dialog (`JColorChooser.showDialog()`). The function returns
/// immediately; `on_close` is invoked with the chosen color, or with `None` if canceled.
pub fn show_dialog(parent: Option<Component>, title: &str, initial: Color, on_close: impl FnOnce(Option<Color>) + 'static) -> Component {
    show_chooser(parent, title, Component::color_chooser(initial), on_close)
}

/// Shows an existing color chooser in a modal dialog. The color chooser is disposed when closed.
pub fn show_chooser(parent: Option<Component>, title: &str, chooser: Component, on_close: impl FnOnce(Option<Color>) + 'static) -> Component {
    let text = |k: &str| ui_manager::get_string(k).unwrap_or_default();
    let initial = chooser.chooser_color();
    let d = window::dialog(parent.and_then(|p| p.window()), title, true);
    let content = window::content_pane(d);
    content.set_layout(Some(BorderLayout::new(0, 0)));
    content.add_with(chooser, CENTER);

    let buttons = Component::panel(FlowLayout::new(FlowAlign::Center, 5, 5));
    let result: Rc<Cell<Option<Color>>> = Rc::default();
    let ok = Component::button(&text("ColorChooser.okText"));
    let r = result.clone();
    ok.on_action(move |_| {
        r.set(Some(chooser.chooser_color()));
        window::close(d);
    });
    let cancel = Component::button(&text("ColorChooser.cancelText"));
    cancel.on_action(move |_| window::close(d));
    let reset = Component::button(&text("ColorChooser.resetText"));
    if let Some(m) = ui_manager::get_string("ColorChooser.resetMnemonic").and_then(|s| s.parse().ok()).and_then(char::from_u32) {
        reset.set_mnemonic(m);
    }
    reset.on_action(move |_| chooser.set_chooser_color(initial));
    for b in [ok, cancel, reset] {
        buttons.add(b);
    }
    content.add_with(buttons, SOUTH);

    window::set_dialog_decoration_style(d, window::decoration::COLOR_CHOOSER_DIALOG);
    crate::ui::add_event_handler(
        content,
        Rc::new(move |_, e| match e {
            Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key_stroke().to_string() == "ESCAPE" => {
                window::close(d);
                true
            }
            _ => false,
        }),
    );
    if let Some(p) = parent {
        ui::apply_orientation(d, p.is_left_to_right());
    }
    window::pack(d);
    window::set_location_relative_to(d, parent);
    let f = RefCell::new(Some(Box::new(on_close)));
    window::on_closed(d, move |d| {
        if let Some(f) = f.take() {
            let r = result.get();
            d.dispose();
            f(r);
        }
    });
    window::show(d);
    if let Some(rp) = window::root_pane(ok) {
        button::set_default_button(rp, Some(ok));
    }
    d
}
