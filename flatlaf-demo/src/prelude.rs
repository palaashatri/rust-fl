//! Imports and helpers used by all panels.

pub use std::ops::Deref;
pub use std::rc::Rc;

pub use flatlaf::defaults::ui_manager;
pub use flatlaf::icons::Icon;
pub use flatlaf::laf::client_properties::*;
pub use flatlaf::swing::button::ButtonGroup;
pub use flatlaf::swing::constants::*;
pub use flatlaf::swing::layout::{BorderLayout, FlowAlign, FlowLayout, CENTER as BORDER_CENTER, EAST, NORTH, SOUTH, WEST};
pub use flatlaf::swing::mig_layout::MigLayout;
pub use flatlaf::swing::option_pane::{self, *};
pub use flatlaf::swing::spinner::NumberModel as SpinnerNumberModel;
pub use flatlaf::swing::split_pane::{HORIZONTAL_SPLIT, VERTICAL_SPLIT};
pub use flatlaf::swing::tabbed_pane::{Tab, SCROLL_TAB_LAYOUT, WRAP_TAB_LAYOUT};
pub use flatlaf::swing::table::DefaultTableModel;
pub use flatlaf::swing::text::DefaultFormatter;
pub use flatlaf::swing::tree::DefaultTreeModel;
pub use flatlaf::swing::window;
pub use flatlaf::ui::border::{Border, EmptyBorder, LineBorder};
pub use flatlaf::ui::component::Kind;
pub use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
pub use flatlaf::ui::timer::invoke_later;
pub use flatlaf::{Color, Component, Dimension, Insets, Value};
pub use flatlaf_extras::components::*;
pub use flatlaf_extras::FlatSVGIcon;

use std::cell::RefCell;
use std::sync::Once;

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::scroll;
use flatlaf::ui::component::Cursor;
use flatlaf::ui::titled_border::TitledBorder;
use flatlaf::util::ui_scale;

pub const VERTICAL_SCROLLBAR_NEVER: i32 = scroll::NEVER;
pub const VERTICAL_SCROLLBAR_ALWAYS: i32 = scroll::ALWAYS;
pub const HORIZONTAL_SCROLLBAR_NEVER: i32 = scroll::NEVER;
pub const HORIZONTAL_SCROLLBAR_ALWAYS: i32 = scroll::ALWAYS;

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
pub fn svg_icon_with_size(name: &str, size: i32) -> Option<Rc<dyn Icon>> {
    Some(Rc::new(FlatSVGIcon::with_size(name, size, size)))
}

pub fn empty_border() -> Option<Rc<dyn Border>> {
    Some(Rc::new(EmptyBorder::new(Insets::default())))
}
pub fn titled_border(title: &str) -> Option<Rc<dyn Border>> {
    Some(Rc::new(TitledBorder::new(title)))
}
pub fn gray_line_border() -> Option<Rc<dyn Border>> {
    Some(Rc::new(LineBorder::new(Color::GRAY, 1)))
}

pub fn strings(items: &[&str]) -> Vec<Value> {
    items.iter().map(|s| Value::str(s)).collect()
}

/// Key stroke with the menu shortcut key of the platform.
pub fn menu_key(key: &str) -> String {
    format!("{} {key}", if cfg!(target_os = "macos") { "meta" } else { "ctrl" })
}

/// Invokes a function if the mouse is clicked.
pub fn on_click(c: Component, f: impl Fn(Component) + 'static) {
    flatlaf::ui::add_event_handler(
        c,
        Rc::new(move |c, e| {
            if matches!(e, Event::Mouse(m) if m.kind == MouseEventKind::Clicked) {
                f(c);
            }
            false
        }),
    );
}

/// Invokes a function if a key is pressed in a window
/// (`registerKeyboardAction()` with `WHEN_ANCESTOR_OF_FOCUSED_COMPONENT`).
pub fn register_key(content_pane: Component, key_stroke: &str, f: impl Fn() + 'static) {
    let key = KeyStroke::parse(key_stroke).unwrap_or_else(|| panic!("invalid key stroke '{key_stroke}'"));
    flatlaf::ui::add_event_handler(
        content_pane,
        Rc::new(move |_, e| {
            let pressed = matches!(e, Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key_stroke() == key);
            if pressed {
                f();
            }
            pressed
        }),
    );
}

/// Creates a label that looks like a link.
pub fn link_label(text: &str, f: impl Fn(Component) + 'static) -> Component {
    let l = Component::label(&format!("<html><a href=\"#\">{text}</a></html>"));
    l.set_cursor(Cursor::Hand);
    on_click(l, f);
    l
}

/// Invokes an action (`cut`, `copy` or `paste`) of the focused text component.
pub fn text_action(item: Component, action: fn(Component)) {
    item.on_action(move |_| {
        if let Some(c) = flatlaf::ui::focus::focus_owner().filter(|c| c.kind().is_text_component()) {
            action(c);
        }
    });
}

const ICONS: &str = "com/formdev/flatlaf/demo/icons/";

/// Icon from the `icons` folder.
pub fn demo_icon(name: &str) -> Option<Rc<dyn Icon>> {
    svg_icon(&format!("{ICONS}{name}.svg"))
}
pub fn demo_icon_with_size(name: &str, size: i32) -> Option<Rc<dyn Icon>> {
    svg_icon_with_size(&format!("{ICONS}{name}.svg"), size)
}
pub fn icon_value(icon: Option<Rc<dyn Icon>>) -> Value {
    icon.map_or(Value::Null, Value::Icon)
}

/// Sets a client property that holds a component.
pub fn put_component(c: Component, key: &str, value: Component) {
    c.put_client_property(key, Value::Object(Rc::new(value)));
}

/// Modifies the MigLayout of a container.
pub fn with_mig_layout(c: Component, f: impl FnOnce(&MigLayout)) {
    if let Some(l) = c.layout() {
        if let Some(l) = l.as_any().and_then(|l| l.downcast_ref()) {
            f(l);
        }
    }
}

/// Listens to changes of the UI manager as long as the component exists.
pub fn on_ui_manager_change(owner: Component, f: impl Fn(&str) + 'static) {
    let id = ui_manager::add_property_change_listener(move |name, _, _| f(name));
    owner.on_dispose(move || ui_manager::remove_property_change_listener(id));
}

type ScaleListener = Rc<dyn Fn(&str, f32, f32)>;

thread_local! {
    static SCALE_LISTENERS: RefCell<Vec<(Component, ScaleListener)>> = const { RefCell::new(Vec::new()) };
}

/// Listens to changes of the scale and zoom factor as long as the component exists.
pub fn on_scale_change(owner: Component, f: impl Fn(&str, f32, f32) + 'static) {
    static INSTALLED: Once = Once::new();
    INSTALLED.call_once(|| {
        ui_scale::add_property_change_listener(|name, old, new| {
            for (_, l) in SCALE_LISTENERS.with(|l| l.borrow().clone()) {
                l(name, old, new);
            }
        });
    });
    SCALE_LISTENERS.with(|l| l.borrow_mut().push((owner, Rc::new(f))));
    owner.on_dispose(move || SCALE_LISTENERS.with(|l| l.borrow_mut().retain(|(c, _)| *c != owner)));
}
