//! Cell renderers of lists, combo boxes, tables and trees (`CellRendererPane`,
//! `DefaultListCellRenderer`, `DefaultTableCellRenderer`, ...).

use std::cell::RefCell;
use std::fmt::Display;
use std::rc::Rc;

use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::ui::component::{Component, Kind};
use crate::ui::paint::paint_child;
use crate::util::color::Color;
use crate::util::geom::{Dimension, Rectangle};

/// Client property of default renderers, which use the (rounded) selection painted by the owner.
const KEY_DEFAULT_RENDERER: &str = "__flatlaf.defaultRenderer";

/// Creates a component that is used for painting cells only. It does not request
/// repaints or layouts and it is not a child of the component that uses it.
pub fn new_renderer(kind: Kind) -> Component {
    let c = Component::new(kind);
    as_renderer(c)
}
/// Marks a component as cell renderer.
pub fn as_renderer(c: Component) -> Component {
    c.with_mut(|d| d.cell_renderer = true);
    c
}
/// Creates a label used as default renderer.
pub fn new_default_renderer() -> Component {
    let c = new_renderer(Kind::Label);
    c.put_client_property(KEY_DEFAULT_RENDERER, Value::Bool(true));
    c
}
pub fn is_default_renderer(c: Component) -> bool {
    c.client_property_bool(KEY_DEFAULT_RENDERER, false)
}

/// Sets the parent of a renderer component (without adding it to the children).
pub fn attach(renderer: Component, owner: Component) {
    if renderer.parent() != Some(owner) {
        renderer.with_mut(|d| {
            d.parent = Some(owner);
            d.cell_renderer = true;
        });
    }
}

/// A renderer component that is updated when the look and feel of a component that
/// uses it changes. It is destroyed together with the last one of these components.
pub struct SharedRenderer {
    renderer: Component,
    owners: Rc<RefCell<Vec<Component>>>,
}

impl SharedRenderer {
    pub fn new(renderer: Component) -> SharedRenderer {
        SharedRenderer { renderer: as_renderer(renderer), owners: Rc::default() }
    }
    /// The renderer, prepared for use in the given component.
    pub fn attach(&self, owner: Component) -> Component {
        let r = self.renderer;
        if !self.owners.borrow().contains(&owner) {
            self.owners.borrow_mut().push(owner);
            owner.add_property_listener(Rc::new(move |_, name, _, _| {
                if name == "UI" && r.is_alive() {
                    r.update_component_tree_ui();
                }
            }));
            let owners = self.owners.clone();
            owner.on_dispose(move || {
                owners.borrow_mut().retain(|c| *c != owner);
                if owners.borrow().is_empty() && r.is_alive() {
                    r.dispose();
                }
            });
        }
        attach(r, owner);
        r
    }
}

/// `CellRendererPane.paintComponent()`
pub fn paint_renderer(g: &mut Graphics2D, renderer: Component, owner: Component, r: Rectangle) {
    attach(renderer, owner);
    renderer.set_bounds(r);
    if renderer.child_count() > 0 {
        renderer.invalidate();
        renderer.validate();
    }
    paint_child(renderer, g);
}

/// Text shown for a value (`Object.toString()`).
pub fn value_text(v: &Value) -> String {
    match v {
        Value::Null | Value::Icon(_) => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => format!("{:?}", f),
        Value::Char(c) => c.to_string(),
        Value::Object(o) => o.downcast_ref::<Rc<dyn Display>>().map(|d| d.to_string()).unwrap_or_default(),
        v => v.as_str().unwrap_or("").to_string(),
    }
}
/// Wraps an object that has a text representation.
pub fn display_value(d: impl Display + 'static) -> Value {
    let d: Rc<dyn Display> = Rc::new(d);
    Value::Object(Rc::new(d))
}

/// Selection background and foreground of a list, table or tree; colors set by the
/// application win over the (active or inactive) colors of the look and feel
/// (`FlatListUI.toggleSelectionColors()`).
pub fn selection_colors(c: Component) -> (Option<Color>, Option<Color>) {
    let focused = crate::ui::flat_ui_utils::is_permanent_focus_owner(c)
        || matches!(c.kind(), Kind::Table | Kind::Tree) && c.has_focus_within() && crate::ui::flat_ui_utils::is_in_active_window(c);
    selection_colors_for(c, focused)
}
pub fn selection_colors_for(c: Component, focused: bool) -> (Option<Color>, Option<Color>) {
    let get = |prop: &str, inactive: &str| {
        if c.is_prop_set(prop) {
            return c.prop(prop).as_color();
        }
        crate::ui::styling::styleable_value(c, if focused { prop } else { inactive }).and_then(|v| v.as_color())
    };
    (get("selectionBackground", "selectionInactiveBackground"), get("selectionForeground", "selectionInactiveForeground"))
}

/// Preferred size of a renderer.
pub fn renderer_size(renderer: Component, owner: Component) -> Dimension {
    attach(renderer, owner);
    renderer.preferred_size()
}
