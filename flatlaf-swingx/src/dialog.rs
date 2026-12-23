//! Dialogs for components that provide actions (`JXDialog`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::swing::layout::{BorderLayout, FnLayout};
use flatlaf::swing::window;
use flatlaf::ui::border::FlatEmptyBorder;
use flatlaf::util::ui_scale::scale;
use flatlaf::{Component, Dimension, Rectangle, Value};

use crate::status_bar::JXStatusBar;
use crate::strings::text;

struct Action {
    text: String,
    f: RefCell<Rc<dyn Fn()>>,
    enabled: Cell<bool>,
    button: Cell<Option<Component>>,
}

const EXECUTE_KEY: &str = "__flatlaf.swingx.execute";
const CLOSE_KEY: &str = "__flatlaf.swingx.close";

fn action(c: Component, key: &str) -> Option<Rc<Action>> {
    match c.client_property(key) {
        Value::Object(o) => o.downcast::<Action>().ok(),
        _ => None,
    }
}
fn set_action(c: Component, key: &str, text: &str, f: impl Fn() + 'static) {
    c.put_client_property(key, Value::Object(Rc::new(Action { text: text.into(), f: RefCell::new(Rc::new(f)), enabled: Cell::new(true), button: Cell::new(None) })));
}

/// Sets the action of the default button of a [`JXDialog`] that shows the component.
pub fn set_execute_action(content: Component, text: &str, f: impl Fn() + 'static) {
    set_action(content, EXECUTE_KEY, text, f);
}
pub fn set_execute_enabled(content: Component, enabled: bool) {
    if let Some(a) = action(content, EXECUTE_KEY) {
        a.enabled.set(enabled);
        if let Some(b) = a.button.get().filter(|b| b.is_alive()) {
            b.set_enabled(enabled);
        }
    }
}
/// Sets an additional action that is invoked before the dialog is closed.
pub fn set_close_action(content: Component, text: &str, f: impl Fn() + 'static) {
    set_action(content, CLOSE_KEY, text, f);
}

/// A dialog that shows a component, and buttons for its actions (`JXDialog`).
/// The title is the name of the component.
#[derive(Clone)]
pub struct JXDialog {
    window: Component,
    root: Component,
    content: Component,
}

impl JXDialog {
    /// The dialog does not block other windows. It must be sized (for example with
    /// [`window::pack`]) and shown.
    pub fn new(owner: Option<Component>, content: Component) -> JXDialog {
        let w = window::dialog(owner, &content.name().unwrap_or_default(), false);
        let root = Component::panel(BorderLayout::new(0, 0));
        let center = Component::panel(BorderLayout::new(0, 0));
        center.set_border(Some(Rc::new(FlatEmptyBorder::new_tlbr(14, 14, 14, 14))));
        center.add_with(content, "Center");
        let d = JXDialog { window: w, root, content };
        center.add_with(d.button_panel(), "South");
        root.add_with(center, "Center");
        window::set_content_pane(w, root);
        d
    }
    pub fn window(&self) -> Component {
        self.window
    }
    pub fn content(&self) -> Component {
        self.content
    }
    /// Closes the dialog like its close button.
    pub fn close(&self) {
        if let Some(a) = action(self.content, CLOSE_KEY) {
            let f = a.f.borrow().clone();
            f();
        }
        if self.window.is_alive() {
            window::close(self.window);
        }
    }
    pub fn set_status_bar(&self, b: &JXStatusBar) {
        self.root.add_with(b.component(), "South");
    }
    pub fn set_tool_bar(&self, b: Component) {
        self.root.add_with(b, "North");
    }

    fn button_panel(&self) -> Component {
        const GAP: i32 = 6;
        let p = Component::panel(Rc::new(FnLayout(
            |p| {
                let d = button_size(p);
                let n = p.child_count() as i32;
                let i = p.insets();
                Dimension::new(n * d.width + (n - 1).max(0) * scale(GAP) + i.width(), d.height + i.height())
            },
            |p| {
                // buttons are centered and have the same size
                let d = button_size(p);
                let n = p.child_count() as i32;
                let i = p.insets();
                let mut x = (p.width() - n * d.width - (n - 1).max(0) * scale(GAP)) / 2;
                for c in p.children() {
                    c.set_bounds(Rectangle::new(x, i.top, d.width, d.height));
                    x += d.width + scale(GAP);
                }
            },
        )));
        p.set_border(Some(Rc::new(FlatEmptyBorder::new_tlbr(9, 0, 0, 0))));
        if let Some(a) = action(self.content, EXECUTE_KEY) {
            let b = Component::button(&a.text);
            b.set_enabled(a.enabled.get());
            a.button.set(Some(b));
            b.on_action(move |_| {
                let f = a.f.borrow().clone();
                f();
            });
            p.add(b);
            if let Some(rp) = window::root_pane(self.window) {
                flatlaf::swing::button::set_default_button(rp, Some(b));
            }
        }
        let label = action(self.content, CLOSE_KEY).map_or_else(|| text("JXDialog.close"), |a| a.text.clone());
        let b = Component::button(&label);
        let this = self.clone();
        b.on_action(move |_| this.close());
        p.add(b);
        p
    }
}

fn button_size(p: Component) -> Dimension {
    p.children().into_iter().map(|c| c.preferred_size()).fold(Dimension::new(0, 0), |a, d| Dimension::new(a.width.max(d.width), a.height.max(d.height)))
}
