//! UI delegates, borders and the component toolkit
//! (port of `com.formdev.flatlaf.ui` plus the needed parts of Swing).

use std::any::Any;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{OnceLock, RwLock};

use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::util::geom::{Dimension, Rectangle};

pub mod border;
pub mod component;
pub mod flat_ui_utils;
pub mod event;
pub mod focus;
pub mod paint;
pub mod popup;
pub mod styles;
pub mod timer;
pub mod titled_border;
pub mod styling;
pub mod flat;
pub mod flat_border;

pub use component::{Component, Kind};
pub use event::Event;

/// UI delegate (port of `javax.swing.plaf.ComponentUI`).
pub trait ComponentUI: Any {
    /// Path of the type, for tools that show information about components.
    fn type_name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
    fn install_ui(&self, _c: Component) {}
    fn uninstall_ui(&self, _c: Component) {}

    /// `ComponentUI.update`: fills the background if opaque, then paints.
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            if let Some(bg) = c.background() {
                g.set_color(bg);
                g.fill_rect(0, 0, c.width(), c.height());
            }
        }
        self.paint(g, c);
    }
    fn paint(&self, _g: &mut Graphics2D, _c: Component) {}
    /// Painted after the children (e.g. focus indicators, drop targets).
    fn paint_overlay(&self, _g: &mut Graphics2D, _c: Component) {}

    fn preferred_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    /// `None` uses the default rectangle test.
    fn contains(&self, _c: Component, _x: i32, _y: i32) -> Option<bool> {
        None
    }
    fn baseline(&self, _c: Component, _w: i32, _h: i32) -> i32 {
        -1
    }
    /// Lays out the children; return `true` if handled (otherwise the layout manager is used).
    fn layout(&self, _c: Component) -> bool {
        false
    }
    fn property_change(&self, _c: Component, _name: &str, _old: &Value, _new: &Value) {}
    /// Invoked after a child was added (`ContainerListener.componentAdded()`).
    fn component_added(&self, _c: Component, _child: Component) {}
    /// Invoked after a child was removed (`ContainerListener.componentRemoved()`).
    fn component_removed(&self, _c: Component, _child: Component) {}
    /// Handles an input event; returns `true` if consumed.
    fn handle_event(&self, _c: Component, _e: &Event) -> bool {
        false
    }
    /// Performs an action of the component by its name in the action map (e.g. `"selectNextRow"`);
    /// returns `false` if there is no such action. See [`Component::perform_action`].
    fn perform_named_action(&self, _c: Component, _action: &str) -> bool {
        false
    }
    /// Whether a custom component wants to receive mouse events
    /// (otherwise they are dispatched to a component below or to an ancestor).
    fn is_mouse_interested(&self, _c: Component) -> bool {
        false
    }
    /// Arc used by `FlatLineBorder` with arc `-1` (`FlatLabelUI.arc` / `FlatPanelUI.arc`).
    fn border_arc(&self) -> i32 {
        -1
    }
    /// Bounds of the text in a text component.
    fn text_editor_rect(&self, _c: Component) -> Option<Rectangle> {
        None
    }
    /// Width of the arrow buttons of a macOS style spinner.
    /// Location (relative to the combo box) and size (without popup border) of the popup of a combo box.
    fn combo_popup_bounds(&self, _c: Component) -> Option<Rectangle> {
        None
    }
    fn mac_style_buttons_width(&self, _c: Component) -> Option<i32> {
        None
    }

    /// Whether the title bar caption is at a location of a component that handles mouse events
    /// (`FlatTitlePane.TitleBarCaptionHitTest`). `Some(None)` to check the children.
    fn is_title_bar_caption_at(&self, _c: Component, _x: i32, _y: i32) -> Option<Option<bool>> {
        None
    }

    /// Bounds of a tab, for delegates of tabbed panes (`TabbedPaneUI.getTabBounds()`).
    fn tab_bounds(&self, _c: Component, _index: usize) -> Option<Rectangle> {
        None
    }
    /// The tab at a location, for delegates of tabbed panes (`TabbedPaneUI.tabForCoordinate()`).
    fn tab_at(&self, _c: Component, _x: i32, _y: i32) -> Option<usize> {
        None
    }

    /// Tool tip text at a location (`JComponent.getToolTipText(MouseEvent)`).
    fn tooltip_text(&self, _c: Component, _x: i32, _y: i32) -> Option<String> {
        None
    }

    /// Paints into the viewport of a scroll pane that contains this component
    /// (`FlatViewportUI.ViewportPainter`).
    fn paint_viewport(&self, _g: &mut Graphics2D, _c: Component, _viewport: Component) {}

    //---- styling (`StyleableUI`) ----

    /// Style type (e.g. `Button`); `None` if not styleable.
    fn style_type(&self, _c: Component) -> Option<String> {
        None
    }
    /// Styleable fields (class first, then superclasses).
    fn style_fields(&self) -> Vec<&dyn styling::StyleFields> {
        Vec::new()
    }
    /// Applies a style property; returns the old value.
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> styling::StyleResult {
        styling::apply_to_fields_or_component(&self.style_fields(), c, key, value)
    }
    /// Invoked after all style properties have been applied.
    fn style_applied(&self, _c: Component) {}
    fn styleable_infos(&self, _c: Component) -> Vec<(String, &'static str)> {
        styling::infos_chain(&self.style_fields())
    }
    fn styleable_value(&self, _c: Component, key: &str) -> Option<Value> {
        styling::value_chain(&self.style_fields(), key)
    }
    fn as_any(&self) -> &dyn Any;
}

/// Downcasts the UI delegate of a component.
pub fn with_ui<T: 'static, R>(c: Component, f: impl FnOnce(&T) -> R) -> Option<R> {
    let ui = c.ui()?;
    ui.as_any().downcast_ref::<T>().map(f)
}

/// `LookAndFeel.installColorsAndFont()`; `prefix` ends with a dot (e.g. `Button.`).
pub fn install_colors_and_font(c: Component, prefix: &str) {
    if c.background_prop().is_replaceable() {
        c.set_background_ex(crate::defaults::ui_manager::get_color(&format!("{}background", prefix)), true);
    }
    if c.foreground_prop().is_replaceable() {
        c.set_foreground_ex(crate::defaults::ui_manager::get_color(&format!("{}foreground", prefix)), true);
    }
    if c.font_prop().is_replaceable() {
        c.set_font_ex(crate::defaults::ui_manager::get_font(&format!("{}font", prefix)), true);
    }
}
/// `LookAndFeel.installBorder()`
pub fn install_border(c: Component, prefix: &str) {
    if c.border_prop().is_replaceable() {
        c.set_border_ex(crate::defaults::ui_manager::get_border(&format!("{}border", prefix)), true);
    }
}
/// `LookAndFeel.installProperty(c, "opaque", ...)`
pub fn install_opaque(c: Component, opaque: bool) {
    if !c.is_prop_set("opaque") {
        c.with_mut(|d| d.opaque = opaque);
    }
}

/// Layout manager (port of `java.awt.LayoutManager2`).
pub trait LayoutManager: Any {
    /// Path of the type, for tools that show information about components.
    fn type_name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
    /// Allows access to the concrete layout manager.
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        None
    }
    fn add_layout_component(&self, _parent: Component, _c: Component, _constraints: Option<&Value>) {}
    fn remove_layout_component(&self, _parent: Component, _c: Component) {}
    fn preferred_layout_size(&self, parent: Component) -> Dimension;
    fn minimum_layout_size(&self, parent: Component) -> Dimension {
        self.preferred_layout_size(parent)
    }
    fn maximum_layout_size(&self, _parent: Component) -> Dimension {
        Dimension::new(i16::MAX as i32, i16::MAX as i32)
    }
    fn layout_container(&self, parent: Component);
}

/// Factory for UI delegates (`static ComponentUI createUI(JComponent c)`).
pub type UIFactory = fn(Component) -> Rc<dyn ComponentUI>;

fn ui_factories() -> &'static RwLock<HashMap<String, UIFactory>> {
    static F: OnceLock<RwLock<HashMap<String, UIFactory>>> = OnceLock::new();
    F.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Registers a UI delegate factory for a (fully qualified or simple) class name.
pub fn register_ui(class_name: &str, f: UIFactory) {
    let mut m = ui_factories().write().unwrap_or_else(|e| e.into_inner());
    m.insert(class_name.to_string(), f);
    if let Some(i) = class_name.rfind('.') {
        m.entry(class_name[i + 1..].to_string()).or_insert(f);
    }
}

fn find_ui_factory(class_name: &str) -> Option<UIFactory> {
    crate::registry::ensure_init();
    let m = ui_factories().read().unwrap_or_else(|e| e.into_inner());
    m.get(class_name).copied().or_else(|| {
        let simple = class_name.rsplit(['.', '$']).next()?;
        m.get(simple).copied()
    })
}

/// `UIManager.getUI(c)`: creates the UI delegate for a component.
pub fn create_ui(c: Component) -> Option<Rc<dyn ComponentUI>> {
    let id = c.ui_class_id();
    if id.is_empty() {
        return None;
    }
    create_ui_for_class_id(c, id)
}

/// Creates the UI delegate for a UI class ID (e.g. `ButtonUI`).
///
/// Use this together with [`Component::set_ui_factory`] for components that are based on a
/// standard component, but use another UI class ID (e.g. `HyperlinkUI` for a special button).
pub fn create_ui_for_class_id(c: Component, id: &str) -> Option<Rc<dyn ComponentUI>> {
    let class_name = crate::defaults::ui_manager::get_string(id)?;
    match find_ui_factory(&class_name) {
        Some(f) => Some(f(c)),
        None => {
            crate::util::logging::warning(&format!("FlatLaf: no UI delegate registered for '{}' ({})", class_name, id));
            None
        }
    }
}

/// Sets a factory that creates the delegate that is registered for the UI class ID
/// (see [`create_ui_for_class_id`]).
pub fn set_ui_class(c: Component, id: &'static str, fallback: UIFactory) {
    c.set_ui_factory(move |c| create_ui_for_class_id(c, id).unwrap_or_else(|| fallback(c)));
}

/// Defines a component type: a handle that dereferences to [`flatlaf::Component`] and
/// has access to additional data, which is owned by the component.
///
/// `X::attach(component, data)` (private) creates the handle and `X::of(component)` returns it later.
#[macro_export]
macro_rules! component_type {
    ($(#[$m:meta])* $name:ident, $data:ident) => {
        $(#[$m])*
        #[derive(Clone)]
        pub struct $name {
            component: $crate::Component,
            data: ::std::rc::Rc<$data>,
        }
        impl $name {
            const DATA_KEY: &'static str = concat!("__", module_path!(), "::", stringify!($name));

            /// The underlying component.
            pub fn component(&self) -> $crate::Component {
                self.component
            }
            /// The handle for a component that was created by this type.
            pub fn of(c: $crate::Component) -> Option<$name> {
                match c.client_property(Self::DATA_KEY) {
                    $crate::Value::Object(o) => o.downcast::<$data>().ok().map(|data| $name { component: c, data }),
                    _ => None,
                }
            }
            #[allow(dead_code)]
            fn attach(component: $crate::Component, data: $data) -> $name {
                let data = ::std::rc::Rc::new(data);
                component.put_client_property(Self::DATA_KEY, $crate::Value::Object(data.clone()));
                $name { component, data }
            }
        }
        impl ::std::ops::Deref for $name {
            type Target = $crate::Component;
            fn deref(&self) -> &$crate::Component {
                &self.component
            }
        }
        impl From<&$name> for $crate::Component {
            fn from(c: &$name) -> $crate::Component {
                c.component
            }
        }
        impl From<$name> for $crate::Component {
            fn from(c: $name) -> $crate::Component {
                c.component
            }
        }
    };
}
/// Dispatches an event to a component's UI delegate and event handlers.
pub fn dispatch_event(c: Component, e: &Event) -> bool {
    if !c.is_alive() {
        return false;
    }
    let handlers = event_handlers(c);
    for h in handlers {
        if h(c, e) {
            return true;
        }
    }
    if let Some(ui) = c.ui() {
        return ui.handle_event(c, e);
    }
    false
}

/// Whether a component wants to receive mouse events.
/// Mouse events for other components are dispatched to a component below or to an ancestor.
pub fn is_mouse_interested(c: Component) -> bool {
    use Kind::*;
    if !event_handlers(c).is_empty() || c.tooltip_text().is_some() {
        return true;
    }
    match c.kind() {
        Custom(_) => c.ui().is_some_and(|ui| ui.is_mouse_interested(c)),
        Label | Panel | Viewport | RootPane | LayeredPane | DesktopPane | OptionPane | Separator | PopupMenuSeparator | ToolBarSeparator | ProgressBar | MenuBar
        | PopupMenu | ToolTip | Window | Frame | Dialog | FileChooser | ColorChooser => false,
        // scroll panes handle the mouse wheel only
        ScrollPane => false,
        _ => true,
    }
}

/// The component that receives mouse events at a location of the given component.
pub fn mouse_target(c: Component, x: i32, y: i32) -> Option<Component> {
    if !c.is_visible() || !c.contains(x, y) {
        return None;
    }
    let child = c.children().into_iter().find_map(|ch| {
        let b = ch.bounds();
        mouse_target(ch, x - b.x, y - b.y)
    });
    child.or_else(|| is_mouse_interested(c).then_some(c))
}

/// Application event handler; returns `true` to consume the event.
pub type EventHandler = Rc<dyn Fn(Component, &Event) -> bool>;

const EVENT_HANDLERS_KEY: &str = "__flatlaf.eventHandlers";

pub fn add_event_handler(c: Component, h: EventHandler) {
    let mut v = event_handlers(c);
    v.push(h);
    c.with_mut(|d| {
        d.client_properties.insert(EVENT_HANDLERS_KEY.to_string(), Value::Object(Rc::new(v)));
    });
}

fn event_handlers(c: Component) -> Vec<EventHandler> {
    c.with(|d| match d.client_properties.get(EVENT_HANDLERS_KEY) {
        Some(Value::Object(o)) => o.downcast_ref::<Vec<EventHandler>>().cloned().unwrap_or_default(),
        _ => Vec::new(),
    })
}

/// Registers all instantiable classes (borders) of this module.
pub(crate) fn register_classes() {
    border::register_classes();
    flat_border::register_classes();
    flat::register_classes();
}
