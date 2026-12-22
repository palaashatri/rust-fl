//! Imports and helpers used by all test windows.

pub use flatlaf_demo::connect;
pub use flatlaf_demo::prelude::*;

pub use flatlaf::graphics::{Graphics2D, Image};
pub use flatlaf::icons::{ImageIcon, ScaledImageIcon};
pub use flatlaf::laf;
pub use flatlaf::swing::combo;
pub use flatlaf::swing::layout::{BoxLayout, GridLayout};
pub use flatlaf::ui::component::SizeKind;
pub use flatlaf::util::font::Font;
pub use flatlaf::util::ui_scale::{self, scale, scale_f};
pub use std::cell::{Cell, RefCell};

pub use super::frame::{FlatTestFrame, FRAME_MENU_BAR, IGNORE};

/// Loads a PNG or GIF image from the resources of the test module.
pub fn image_icon(name: &str) -> Option<Rc<ImageIcon>> {
    Some(Rc::new(ImageIcon::from_data(super::resources::get(name)?)?))
}

/// Panel without layout manager.
pub fn null_panel() -> Component {
    let p = Component::panel(FlowLayout::centered());
    p.set_layout(None);
    p
}

const TEST_PANEL: &str = "FlatTestPanel";

/// Panel that is able to paint a pattern, which makes it visible
/// what components paint outside of their borders.
pub fn test_panel() -> Component {
    let p = Component::panel(FlowLayout::centered());
    p.put_client_property(TEST_PANEL, true);
    p
}
/// Whether a component was created with [`test_panel`].
pub fn is_test_panel(c: Component) -> bool {
    c.client_property_bool(TEST_PANEL, false)
}

/// Uses a bold font.
pub fn set_bold(c: Component) {
    if let Some(f) = c.font() {
        c.set_font(Some(f.derive_style(f.style() | Font::BOLD)));
    }
}

/// Runs a function on all components of a container (including the container).
pub fn for_each_component(c: Component, f: &mut dyn FnMut(Component)) {
    f(c);
    for child in c.children() {
        for_each_component(child, f);
    }
}

/// Runs a function each time the UI delegate of a component was changed (e.g. if switching to another theme).
/// Use this instead of overriding `JComponent.updateUI()`.
pub fn on_update_ui(c: Component, f: impl Fn() + 'static) {
    c.add_property_listener(Rc::new(move |_, name, _, _| {
        if name == "UI" {
            f();
        }
    }));
}

/// Component that has the given preferred size (which is scaled) and is painted by a function.
pub fn painted_component(width: i32, height: i32, paint: impl Fn(&mut Graphics2D, Component) + 'static) -> Component {
    let c = null_panel();
    c.set_opaque(false);
    c.set_size_filter(move |c, kind, d| {
        let use_size = matches!(kind, SizeKind::Preferred) && !c.is_preferred_size_set() && (width > 0 || height > 0);
        if use_size { Dimension::new(scale(width), scale(height)) } else { d }
    });
    c.set_painter(paint);
    c
}

/// Value for the client property [`COMPONENT_FOCUS_OWNER`], which lets a component look like it is always focused.
pub fn always_focused() -> Value {
    let always: Rc<dyn Fn(Component) -> bool> = Rc::new(|_| true);
    Value::Object(Rc::new(always))
}
