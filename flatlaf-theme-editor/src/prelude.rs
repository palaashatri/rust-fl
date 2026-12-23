//! Imports and helpers used by panels.

pub use std::ops::Deref;
pub use std::rc::Rc;

pub use flatlaf::defaults::ui_manager;
pub use flatlaf::icons::Icon;
pub use flatlaf::laf::client_properties::*;
pub use flatlaf::swing::button::ButtonGroup;
pub use flatlaf::swing::constants::*;
pub use flatlaf::swing::layout::{BorderLayout, CENTER as BORDER_CENTER, EAST, NORTH, SOUTH, WEST};
pub use flatlaf::swing::mig_layout::MigLayout;
pub use flatlaf::swing::option_pane::{self, *};
pub use flatlaf::swing::spinner::NumberModel as SpinnerNumberModel;
pub use flatlaf::swing::split_pane::{HORIZONTAL_SPLIT, VERTICAL_SPLIT};
pub use flatlaf::swing::tabbed_pane::{Tab, SCROLL_TAB_LAYOUT, WRAP_TAB_LAYOUT};
pub use flatlaf::swing::table::DefaultTableModel;
pub use flatlaf::swing::tree::DefaultTreeModel;
pub use flatlaf::swing::window;
pub use flatlaf::ui::border::{Border, EmptyBorder, FlatMatteBorder, LineBorder};
pub use flatlaf::ui::component::Kind;
pub use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
pub use flatlaf::ui::timer::invoke_later;
pub use flatlaf::{Color, Component, Dimension, Insets, Point, Rectangle, Value};
pub use flatlaf_extras::components::*;
pub use flatlaf_extras::FlatSVGIcon;

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::text::DefaultFormatter;
use flatlaf::ui::titled_border::TitledBorder;

/// Invokes methods of `self` if something happens in components (which are fields of `self`).
#[macro_export]
macro_rules! connect {
    ($this:ident, $on:ident, [$($c:ident),* $(,)?] => $handler:ident($arg:ident)) => {
        $({
            let this = $this.clone();
            $this.$c.$on(move |$arg| this.$handler($arg));
        })*
    };
    ($this:ident, $on:ident, [$($c:ident),* $(,)?] => $handler:ident) => {
        $({
            let this = $this.clone();
            $this.$c.$on(move |_| this.$handler());
        })*
    };
}
pub use crate::connect;

pub fn svg_icon(name: &str) -> Option<Rc<dyn Icon>> {
    Some(Rc::new(FlatSVGIcon::new(name)))
}
pub fn empty_border() -> Option<Rc<dyn Border>> {
    Some(Rc::new(EmptyBorder::new(Insets::default())))
}
pub fn titled_border(title: &str) -> Option<Rc<dyn Border>> {
    Some(Rc::new(TitledBorder::new(title)))
}
pub fn formatted_text_field() -> Component {
    Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null)
}
pub fn strings(items: &[&str]) -> Vec<Value> {
    items.iter().map(|s| Value::str(s)).collect()
}
pub fn icon_value(icon: Option<Rc<dyn Icon>>) -> Value {
    icon.map_or(Value::Null, Value::Icon)
}

/// Key stroke with the menu shortcut key of the platform.
pub fn menu_key(key: &str) -> String {
    format!("{} {key}", if cfg!(target_os = "macos") { "meta" } else { "ctrl" })
}

/// Invokes a function if a key is pressed in a component or in its children
/// (`registerKeyboardAction()` with `WHEN_ANCESTOR_OF_FOCUSED_COMPONENT`).
pub fn register_key(c: Component, key_stroke: &str, f: impl Fn() + 'static) {
    let key = KeyStroke::parse(key_stroke).unwrap_or_else(|| panic!("invalid key stroke '{key_stroke}'")).to_string();
    flatlaf::ui::add_event_handler(
        c,
        Rc::new(move |_, e| {
            let pressed = matches!(e, Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key_stroke().to_string() == key);
            if pressed {
                f();
            }
            pressed
        }),
    );
}

/// Listens to changes of the look and feel as long as the component exists.
pub fn on_laf_change(owner: Component, f: impl Fn() + 'static) {
    let id = ui_manager::add_property_change_listener(move |name, _, _| {
        if name == "lookAndFeel" {
            f();
        }
    });
    owner.on_dispose(move || ui_manager::remove_property_change_listener(id));
}
