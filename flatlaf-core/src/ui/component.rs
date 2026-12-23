//! Component tree (replacement for `java.awt.Component` / `javax.swing.JComponent`).
//!
//! Components live in a thread-local arena (like Swing, the UI is single
//! threaded). A [`Component`] is a cheap `Copy` handle; all state is accessed
//! through short borrows of the arena so that UI delegates, borders and icons
//! can freely query components while painting.

use crate::swing::dnd::DropMode;
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::defaults::value::Value;
use crate::ui::border::Border;
use crate::ui::styling::{self, StyleError, StyleFields, StyleMap, StyleResult};
use crate::ui::{ComponentUI, LayoutManager};
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets, Point, Rectangle};

/// Component types (the Swing classes ported by FlatLaf).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Panel,
    Button,
    /// Small button with an arrow (part of other components)
    ArrowButton,
    ToggleButton,
    CheckBox,
    RadioButton,
    Label,
    TextField,
    PasswordField,
    FormattedTextField,
    TextArea,
    EditorPane,
    TextPane,
    ComboBox,
    List,
    Table,
    TableHeader,
    Tree,
    ScrollPane,
    ScrollBar,
    Viewport,
    SplitPane,
    SplitPaneDivider,
    TabbedPane,
    Slider,
    Spinner,
    ProgressBar,
    Separator,
    ToolBar,
    ToolBarSeparator,
    MenuBar,
    Menu,
    MenuItem,
    CheckBoxMenuItem,
    RadioButtonMenuItem,
    PopupMenu,
    PopupMenuSeparator,
    ToolTip,
    RootPane,
    LayeredPane,
    InternalFrame,
    DesktopPane,
    DesktopIcon,
    OptionPane,
    FileChooser,
    ColorChooser,
    Window,
    Frame,
    Dialog,
    /// Custom component with a UI class ID (e.g. `JXHeaderUI`).
    Custom(&'static str),
}

impl Kind {
    /// Swing UI class ID (`JComponent.getUIClassID()`).
    pub fn ui_class_id(self) -> &'static str {
        use Kind::*;
        match self {
            Panel => "PanelUI",
            Button => "ButtonUI",
            ToggleButton => "ToggleButtonUI",
            CheckBox => "CheckBoxUI",
            RadioButton => "RadioButtonUI",
            Label => "LabelUI",
            TextField => "TextFieldUI",
            PasswordField => "PasswordFieldUI",
            FormattedTextField => "FormattedTextFieldUI",
            TextArea => "TextAreaUI",
            EditorPane => "EditorPaneUI",
            TextPane => "TextPaneUI",
            ComboBox => "ComboBoxUI",
            List => "ListUI",
            Table => "TableUI",
            TableHeader => "TableHeaderUI",
            Tree => "TreeUI",
            ScrollPane => "ScrollPaneUI",
            ScrollBar => "ScrollBarUI",
            Viewport => "ViewportUI",
            SplitPane => "SplitPaneUI",
            SplitPaneDivider => "",
            TabbedPane => "TabbedPaneUI",
            Slider => "SliderUI",
            Spinner => "SpinnerUI",
            ProgressBar => "ProgressBarUI",
            Separator => "SeparatorUI",
            ToolBar => "ToolBarUI",
            ToolBarSeparator => "ToolBarSeparatorUI",
            MenuBar => "MenuBarUI",
            Menu => "MenuUI",
            MenuItem => "MenuItemUI",
            CheckBoxMenuItem => "CheckBoxMenuItemUI",
            RadioButtonMenuItem => "RadioButtonMenuItemUI",
            PopupMenu => "PopupMenuUI",
            PopupMenuSeparator => "PopupMenuSeparatorUI",
            ToolTip => "ToolTipUI",
            RootPane => "RootPaneUI",
            LayeredPane => "",
            InternalFrame => "InternalFrameUI",
            DesktopPane => "DesktopPaneUI",
            DesktopIcon => "DesktopIconUI",
            OptionPane => "OptionPaneUI",
            FileChooser => "FileChooserUI",
            ColorChooser => "ColorChooserUI",
            ArrowButton | Window | Frame | Dialog => "",
            Custom(id) => id,
        }
    }

    /// UI defaults key prefix (e.g. `Button` for `ButtonUI`).
    pub fn defaults_prefix(self) -> &'static str {
        let id = self.ui_class_id();
        id.strip_suffix("UI").unwrap_or(id)
    }

    pub fn is_button(self) -> bool {
        matches!(self, Kind::Button | Kind::ToggleButton | Kind::CheckBox | Kind::RadioButton) || self.is_menu_item()
    }
    pub fn is_toggle(self) -> bool {
        matches!(self, Kind::ToggleButton | Kind::CheckBox | Kind::RadioButton | Kind::CheckBoxMenuItem | Kind::RadioButtonMenuItem)
    }
    pub fn is_menu_item(self) -> bool {
        matches!(self, Kind::Menu | Kind::MenuItem | Kind::CheckBoxMenuItem | Kind::RadioButtonMenuItem)
    }
    pub fn is_text_component(self) -> bool {
        matches!(self, Kind::TextField | Kind::PasswordField | Kind::FormattedTextField | Kind::TextArea | Kind::EditorPane | Kind::TextPane)
    }
    pub fn is_text_field(self) -> bool {
        matches!(self, Kind::TextField | Kind::PasswordField | Kind::FormattedTextField)
    }
    pub fn is_window(self) -> bool {
        matches!(self, Kind::Window | Kind::Frame | Kind::Dialog)
    }
}

/// A property that remembers whether it was set by the look and feel
/// (`UIResource`) or by the application.
#[derive(Clone, Debug)]
pub struct Prop<T> {
    pub value: Option<T>,
    pub ui_resource: bool,
    /// Whether the value was set by a style.
    pub styled: bool,
    /// `ui_resource` of the value that was replaced by a style.
    unstyled_ui_resource: bool,
}

impl<T> Default for Prop<T> {
    fn default() -> Self {
        Prop { value: None, ui_resource: false, styled: false, unstyled_ui_resource: false }
    }
}

impl<T> Prop<T> {
    /// Like Swing `LookAndFeel.installColor...`: only replaces unset or LaF values.
    pub fn is_replaceable(&self) -> bool {
        self.value.is_none() || self.ui_resource
    }

    fn replace(&mut self, value: Option<T>, ui_resource: bool) -> Prop<T> {
        let new = Prop { value, ui_resource, styled: false, unstyled_ui_resource: self.unstyled_ui_resource };
        std::mem::replace(self, new)
    }
}

/// Listener for property changes: (component, property name, old, new).
/// Invokes a function in an environment (see [`Component::set_scope`]).
pub type Scope = Rc<dyn Fn(&mut dyn FnMut())>;
pub type PropertyListener = Rc<dyn Fn(Component, &str, &Value, &Value)>;

/// Paints a component, see [`Component::set_painter`].
pub type Painter = Rc<dyn Fn(&mut crate::graphics::Graphics2D, Component)>;

/// Invoked instead of painting a component with its children, see [`Component::set_paint_filter`].
pub type PaintFilter = Rc<dyn Fn(&mut crate::graphics::Graphics2D, Component, &dyn Fn(&mut crate::graphics::Graphics2D))>;

/// Per-component state.
pub struct ComponentData {
    pub kind: Kind,
    pub name: Option<String>,
    pub parent: Option<Component>,
    pub children: Vec<Component>,
    pub bounds: Rectangle,
    pub visible: bool,
    pub enabled: bool,
    pub focusable: bool,
    pub opaque: bool,
    pub foreground: Prop<Color>,
    pub background: Prop<Color>,
    pub font: Prop<Font>,
    pub border: Prop<Rc<dyn Border>>,
    pub client_properties: IndexMap<String, Value>,
    pub ui: Option<Rc<dyn ComponentUI>>,
    /// Replacement for painting with the UI delegate.
    pub painter: Option<Painter>,
    /// Surrounds painting of the component and its children.
    pub paint_filter: Option<PaintFilter>,
    pub layout: Option<Rc<dyn LayoutManager>>,
    pub layout_constraints: Option<Value>,
    pub preferred_size: Option<Dimension>,
    pub minimum_size: Option<Dimension>,
    pub maximum_size: Option<Dimension>,
    pub tooltip: Option<String>,
    pub ltr: bool,
    pub valid: bool,
    pub cursor: Cursor,
    /// Type-specific model/state (e.g. button model, document, list model).
    pub model: Option<Rc<dyn Any>>,
    pub property_listeners: Vec<PropertyListener>,
    /// Component properties (text, icon, margin, ...); replacement for Java bean properties.
    pub props: Option<Rc<dyn StyleFields>>,
    /// Names of properties set by the application (not by the look and feel).
    pub props_set: HashSet<String>,
    pub listeners: Vec<(ListenerKind, Listener)>,
    /// Whether the border instance is shared with other components (see styling).
    pub border_shared: bool,
    /// Used for painting cells only: no repaint and layout requests.
    pub cell_renderer: bool,
    /// Whether this is the container of a popup (bounds are relative to the owner window).
    pub is_popup: bool,
    /// Owner of the popup.
    pub popup_owner: Option<Component>,
    pub old_style_values: Option<StyleMap>,
    pub ui_factory: Option<UIFactoryFn>,
    pub size_filter: Option<SizeFilter>,
    pub scope: Option<Scope>,
}

/// The size to compute in a [`SizeFilter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeKind {
    Preferred,
    Minimum,
    Maximum,
}

/// Modifies the preferred, minimum or maximum size computed by the delegate or layout manager
/// (instead of overriding `getPreferredSize()` etc.).
pub type SizeFilter = Rc<dyn Fn(Component, SizeKind, Dimension) -> Dimension>;

/// Creates the delegate of a component.
pub type UIFactoryFn = Rc<dyn Fn(Component) -> Rc<dyn ComponentUI>>;

/// Listener for actions, changes and selections.
pub type Listener = Rc<dyn Fn(Component)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListenerKind {
    Action,
    Change,
    Selection,
}

/// Mouse cursors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    #[default]
    Default,
    Text,
    Hand,
    Wait,
    Move,
    ResizeN,
    ResizeS,
    ResizeE,
    ResizeW,
    ResizeNE,
    ResizeNW,
    ResizeSE,
    ResizeSW,
    ResizeEW,
    ResizeNS,
    /// data can be dropped at the current location
    Copy,
    /// data cannot be dropped at the current location
    NoDrop,
}

struct Slot {
    gen: u32,
    data: Option<ComponentData>,
}

thread_local! {
    static ARENA: RefCell<Vec<Slot>> = const { RefCell::new(Vec::new()) };
    static FREE: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    static REPAINT_HOOK: RefCell<Option<Rc<dyn Fn(Component, Rectangle)>>> = const { RefCell::new(None) };
    static REVALIDATE_HOOK: RefCell<Option<Rc<dyn Fn(Component)>>> = const { RefCell::new(None) };
}

/// Handle to a component.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Component {
    idx: u32,
    gen: u32,
}

impl fmt::Debug for Component {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_alive() {
            write!(f, "{:?}#{}", self.kind(), self.idx)
        } else {
            write!(f, "<dead>#{}", self.idx)
        }
    }
}

/// Sets the hook called on repaint requests (installed by the windowing layer).
pub fn set_repaint_hook(f: Option<Rc<dyn Fn(Component, Rectangle)>>) {
    REPAINT_HOOK.with(|h| *h.borrow_mut() = f);
}
/// Sets the hook called on revalidate requests (installed by the windowing layer).
pub fn set_revalidate_hook(f: Option<Rc<dyn Fn(Component)>>) {
    REVALIDATE_HOOK.with(|h| *h.borrow_mut() = f);
}

impl Component {
    /// Creates a new component of the given kind (without UI delegate).
    pub fn new_raw(kind: Kind) -> Component {
        let data = ComponentData {
            kind,
            name: None,
            parent: None,
            children: Vec::new(),
            bounds: Rectangle::default(),
            visible: true,
            enabled: true,
            focusable: false,
            opaque: false,
            foreground: Prop::default(),
            background: Prop::default(),
            font: Prop::default(),
            border: Prop::default(),
            client_properties: IndexMap::new(),
            ui: None,
            painter: None,
            paint_filter: None,
            layout: None,
            layout_constraints: None,
            preferred_size: None,
            minimum_size: None,
            maximum_size: None,
            tooltip: None,
            ltr: true,
            valid: false,
            cursor: Cursor::Default,
            model: None,
            property_listeners: Vec::new(),
            props: None,
            props_set: HashSet::new(),
            listeners: Vec::new(),
            border_shared: true,
            cell_renderer: false,
            is_popup: false,
            popup_owner: None,
            old_style_values: None,
            ui_factory: None,
            size_filter: None,
            scope: None,
        };
        let free = FREE.with(|f| f.borrow_mut().pop());
        ARENA.with(|a| {
            let mut a = a.borrow_mut();
            match free {
                Some(idx) => {
                    let slot = &mut a[idx as usize];
                    slot.data = Some(data);
                    Component { idx, gen: slot.gen }
                }
                None => {
                    a.push(Slot { gen: 0, data: Some(data) });
                    Component { idx: (a.len() - 1) as u32, gen: 0 }
                }
            }
        })
    }

    /// Creates a component and installs its UI delegate from the current look and feel.
    pub fn new(kind: Kind) -> Component {
        let c = Component::new_raw(kind);
        crate::swing::init_component(c);
        c.update_ui();
        c
    }

    /// Destroys this component and all its children.
    pub fn dispose(self) {
        if !self.is_alive() {
            return;
        }
        // remove from window before disposing any descendant because listeners may access them
        // (cell renderers may be attached to a list that no longer exists)
        if let Some(p) = self.parent().filter(|p| p.is_alive()) {
            p.remove(self);
        }
        self.fire_property_change("disposed", &Value::Bool(false), &Value::Bool(true));
        // UI delegates may access children that they have added
        if let Some(ui) = self.ui() {
            ui.uninstall_ui(self);
        }
        for ch in self.children() {
            self.remove(ch);
            ch.dispose();
        }
        crate::swing::dispose_component(self);
        ARENA.with(|a| {
            let mut a = a.borrow_mut();
            let slot = &mut a[self.idx as usize];
            slot.data = None;
            slot.gen = slot.gen.wrapping_add(1);
        });
        FREE.with(|f| f.borrow_mut().push(self.idx));
    }

    /// Invokes a function when this component is destroyed.
    pub fn on_dispose(self, f: impl Fn() + 'static) {
        self.add_property_listener(Rc::new(move |_, name, _, _| {
            if name == "disposed" {
                f();
            }
        }));
    }

    pub fn is_alive(self) -> bool {
        ARENA.with(|a| a.borrow().get(self.idx as usize).map(|s| s.gen == self.gen && s.data.is_some()).unwrap_or(false))
    }

    /// Read access to the component data.
    pub fn with<R>(self, f: impl FnOnce(&ComponentData) -> R) -> R {
        ARENA.with(|a| {
            let a = a.borrow();
            let slot = &a[self.idx as usize];
            assert!(slot.gen == self.gen, "access to disposed component");
            f(slot.data.as_ref().expect("access to disposed component"))
        })
    }

    /// Write access to the component data.
    pub fn with_mut<R>(self, f: impl FnOnce(&mut ComponentData) -> R) -> R {
        ARENA.with(|a| {
            let mut a = a.borrow_mut();
            let slot = &mut a[self.idx as usize];
            assert!(slot.gen == self.gen, "access to disposed component");
            f(slot.data.as_mut().expect("access to disposed component"))
        })
    }

    //---- type ----

    pub fn kind(self) -> Kind {
        self.with(|d| d.kind)
    }
    pub fn ui_class_id(self) -> &'static str {
        self.kind().ui_class_id()
    }
    pub fn name(self) -> Option<String> {
        self.with(|d| d.name.clone())
    }
    pub fn set_name(self, name: Option<&str>) {
        self.with_mut(|d| d.name = name.map(|s| s.to_string()));
    }
    /// Searches for a (grand) child component with the given name (port of `SwingUtils.getComponentByName()`).
    pub fn component_by_name(self, name: &str) -> Option<Component> {
        self.children().into_iter().find_map(|c| if c.name().as_deref() == Some(name) { Some(c) } else { c.component_by_name(name) })
    }

    //---- UI delegate ----

    pub fn ui(self) -> Option<Rc<dyn ComponentUI>> {
        self.with(|d| d.ui.clone())
    }

    /// Sets the UI delegate (uninstalls the old one, installs the new one).
    pub fn set_ui(self, ui: Option<Rc<dyn ComponentUI>>) {
        let old = self.ui();
        if let Some(old) = &old {
            old.uninstall_ui(self);
        }
        self.with_mut(|d| {
            d.ui = ui.clone();
            d.old_style_values = None;
            d.border_shared = true;
        });
        if let Some(ui) = &ui {
            ui.install_ui(self);
            styling::install_style(self);
        }
        let delegate = |ui: Option<Rc<dyn ComponentUI>>| ui.map_or(Value::Null, |ui| Value::Object(Rc::new(ui)));
        self.fire_property_change("UI", &delegate(old), &delegate(ui));
        self.revalidate();
        self.repaint();
    }

    /// Lets the component always use the delegates created by the given function
    /// (instead of overriding `JComponent.updateUI()`).
    pub fn set_ui_factory(self, f: impl Fn(Component) -> Rc<dyn ComponentUI> + 'static) {
        self.with_mut(|d| d.ui_factory = Some(Rc::new(f)));
        self.update_ui();
    }

    /// `JComponent.updateUI()`: creates the UI delegate from the UI defaults.
    pub fn update_ui(self) {
        if let Some(f) = self.with(|d| d.ui_factory.clone()) {
            self.set_ui(Some(f(self)));
            return;
        }
        // delegates of components without class ID are managed by their parent
        if self.ui_class_id().is_empty() {
            return;
        }
        let ui = crate::ui::create_ui(self);
        self.set_ui(ui);
    }

    /// Updates the UI of this component and all its descendants
    /// (`SwingUtilities.updateComponentTreeUI`).
    pub fn update_component_tree_ui(self) {
        self.update_ui();
        for ch in self.children().into_iter().chain(crate::swing::detached_children(self)) {
            if ch.is_alive() {
                ch.update_component_tree_ui();
            }
        }
        self.invalidate();
    }

    pub fn model<T: 'static>(self) -> Option<Rc<T>> {
        self.with(|d| d.model.clone()).and_then(|m| m.downcast::<T>().ok())
    }
    pub fn set_model<T: 'static>(self, m: Rc<T>) {
        self.with_mut(|d| d.model = Some(m));
    }

    //---- hierarchy ----

    pub fn parent(self) -> Option<Component> {
        self.with(|d| d.parent)
    }
    pub fn children(self) -> Vec<Component> {
        self.with(|d| d.children.clone())
    }
    pub fn child_count(self) -> usize {
        self.with(|d| d.children.len())
    }
    pub fn child(self, i: usize) -> Option<Component> {
        self.with(|d| d.children.get(i).copied())
    }
    pub fn index_of(self, child: Component) -> Option<usize> {
        self.with(|d| d.children.iter().position(|c| *c == child))
    }

    pub fn add(self, child: Component) {
        self.insert(child, usize::MAX, None);
    }
    pub fn add_with(self, child: Component, constraints: impl Into<Value>) {
        self.insert(child, usize::MAX, Some(constraints.into()));
    }

    pub fn insert(self, child: Component, index: usize, constraints: Option<Value>) {
        // items of a menu are children of its popup menu
        if self.kind() == Kind::Menu {
            return self.popup_menu().insert(child, index, constraints);
        }
        if let Some(p) = child.parent() {
            p.remove(child);
        }
        child.with_mut(|d| {
            d.parent = Some(self);
            d.layout_constraints = constraints.clone();
        });
        self.with_mut(|d| {
            let i = index.min(d.children.len());
            d.children.insert(i, child);
        });
        if let Some(l) = self.layout() {
            l.add_layout_component(self, child, constraints.as_ref());
        }
        if let Some(ui) = self.ui() {
            ui.component_added(self, child);
        }
        if self.window().is_some() {
            child.fire_ancestor_change(Some(self));
        }
        self.invalidate();
    }

    /// Notifies the component and its descendants that they were added to or removed from a window.
    fn fire_ancestor_change(self, parent: Option<Component>) {
        let none = Value::Null;
        let v = parent.map_or(Value::Null, |p| Value::Object(Rc::new(p)));
        let (old, new) = if parent.is_some() { (&none, &v) } else { (&Value::Bool(true), &none) };
        self.fire_property_change("ancestor", old, new);
        for c in self.children() {
            if c.is_alive() {
                c.fire_ancestor_change(parent.map(|_| self));
            }
        }
    }

    pub fn remove(self, child: Component) {
        let removed = self.with_mut(|d| {
            if let Some(i) = d.children.iter().position(|c| *c == child) {
                d.children.remove(i);
                true
            } else {
                false
            }
        });
        if removed {
            child.with_mut(|d| d.parent = None);
            if let Some(l) = self.layout() {
                l.remove_layout_component(self, child);
            }
            if let Some(ui) = self.ui() {
                ui.component_removed(self, child);
            }
            if self.window().is_some() {
                child.fire_ancestor_change(None);
            }
            self.invalidate();
            self.repaint();
        }
    }

    pub fn remove_all(self) {
        for c in self.children() {
            self.remove(c);
        }
    }

    pub fn layout_constraints(self) -> Option<Value> {
        self.with(|d| d.layout_constraints.clone())
    }
    /// Changes the layout constraints (e.g. `MigLayout.setComponentConstraints()`).
    pub fn set_layout_constraints(self, constraints: Option<Value>) {
        self.with_mut(|d| d.layout_constraints = constraints.clone());
        if let Some(p) = self.parent() {
            if let Some(l) = p.layout() {
                l.add_layout_component(p, self, constraints.as_ref());
            }
            p.revalidate();
        }
    }

    /// Performs an action by its name (`getActionMap().get(action).actionPerformed(…)`), which are the
    /// names that are used in input maps. Returns `false` if the component has no such action.
    pub fn perform_action(self, action: &str) -> bool {
        self.ui().is_some_and(|ui| ui.perform_named_action(self, action)) || crate::laf::action_maps::audio_action_names(self.kind()).contains(&action)
    }

    /// Same as [`perform_action`](Self::perform_action), but with an action command (`ActionEvent.getActionCommand()`),
    /// which is used by some actions. For text components see
    /// [`text::perform_action_with_command`](crate::swing::text::perform_action_with_command); for tabbed panes,
    /// this is the mnemonic of the tab that is selected by the action `setSelectedIndex`.
    pub fn perform_action_with_command(self, action: &str, command: &str) -> bool {
        if self.kind().is_text_component() {
            crate::swing::text::perform_action_with_command(self, action, command)
        } else if self.kind() == Kind::TabbedPane && action == "setSelectedIndex" {
            crate::swing::tabbed_pane::select_mnemonic(self, command);
            true
        } else {
            self.perform_action(action)
        }
    }

    /// Names of all actions of the component (`SwingUtilities.getUIActionMap(c).allKeys()`).
    pub fn action_names(self) -> Vec<&'static str> {
        crate::laf::action_maps::action_names(self.kind())
    }

    /// Top-most ancestor.
    pub fn root(self) -> Component {
        let mut c = self;
        while let Some(p) = c.parent() {
            c = p;
        }
        c
    }

    /// Nearest ancestor (or self) of the given kind.
    pub fn ancestor_of_kind(self, kind: Kind) -> Option<Component> {
        let mut c = self.parent();
        while let Some(p) = c {
            if p.kind() == kind {
                return Some(p);
            }
            c = p.parent();
        }
        None
    }

    pub fn ancestor_matching(self, f: impl Fn(Component) -> bool) -> Option<Component> {
        let mut c = self.parent();
        while let Some(p) = c {
            if f(p) {
                return Some(p);
            }
            c = p.parent();
        }
        None
    }

    pub fn is_ancestor_of(self, mut c: Component) -> bool {
        while let Some(p) = c.parent() {
            if p == self {
                return true;
            }
            c = p;
        }
        false
    }

    /// Window that contains this component.
    pub fn window(self) -> Option<Component> {
        let mut c = Some(self);
        while let Some(x) = c {
            if x.kind().is_window() {
                return Some(x);
            }
            c = x.with(|d| d.parent.or(d.popup_owner)).filter(|p| p.is_alive());
        }
        None
    }

    //---- geometry ----

    pub fn bounds(self) -> Rectangle {
        self.with(|d| d.bounds)
    }
    pub fn set_bounds(self, r: Rectangle) {
        let old = self.bounds();
        if old == r {
            return;
        }
        self.with_mut(|d| d.bounds = r);
        if old.width != r.width || old.height != r.height {
            self.invalidate_self();
        }
        if let Some(p) = self.parent() {
            // renderers are moved while painting, which must not cause another repaint
            if !self.is_in_cell_renderer() {
                p.repaint_rect(old.union(&r));
            }
        } else {
            self.repaint();
            if self.kind().is_window() {
                self.fire_property_change("bounds", &Value::Object(Rc::new(old)), &Value::Object(Rc::new(r)));
            }
        }
    }
    pub fn set_bounds_xywh(self, x: i32, y: i32, w: i32, h: i32) {
        self.set_bounds(Rectangle::new(x, y, w, h));
    }
    pub fn set_location(self, x: i32, y: i32) {
        let b = self.bounds();
        self.set_bounds(Rectangle::new(x, y, b.width, b.height));
    }
    pub fn set_size(self, w: i32, h: i32) {
        let b = self.bounds();
        self.set_bounds(Rectangle::new(b.x, b.y, w, h));
    }
    pub fn x(self) -> i32 {
        self.bounds().x
    }
    pub fn y(self) -> i32 {
        self.bounds().y
    }
    pub fn width(self) -> i32 {
        self.bounds().width
    }
    pub fn height(self) -> i32 {
        self.bounds().height
    }
    pub fn size(self) -> Dimension {
        self.bounds().size()
    }
    pub fn location(self) -> Point {
        self.bounds().location()
    }
    /// Local bounds `(0, 0, width, height)`.
    pub fn local_bounds(self) -> Rectangle {
        let b = self.bounds();
        Rectangle::new(0, 0, b.width, b.height)
    }

    /// Location in the coordinate system of the root component
    /// (or of the owner window for components in popups).
    pub fn location_in_root(self) -> Point {
        let mut p = Point::new(0, 0);
        let mut c = Some(self);
        while let Some(x) = c {
            if x.parent().is_none() && !x.with(|d| d.is_popup) {
                break;
            }
            let b = x.bounds();
            p.x += b.x;
            p.y += b.y;
            c = x.parent();
        }
        p
    }

    /// Converts a point from this component's to another component's coordinates.
    pub fn convert_point(self, p: Point, to: Component) -> Point {
        let a = self.location_in_root();
        let b = to.location_in_root();
        Point::new(p.x + a.x - b.x, p.y + a.y - b.y)
    }

    pub fn contains(self, x: i32, y: i32) -> bool {
        if let Some(ui) = self.ui() {
            if let Some(r) = ui.contains(self, x, y) {
                return r;
            }
        }
        x >= 0 && y >= 0 && x < self.width() && y < self.height()
    }

    /// Deepest visible component at the given point (in this component's coordinates).
    pub fn component_at(self, x: i32, y: i32) -> Option<Component> {
        if !self.is_visible() || !self.contains(x, y) {
            return None;
        }
        for ch in self.children() {
            if !ch.is_visible() {
                continue;
            }
            let b = ch.bounds();
            if let Some(c) = ch.component_at(x - b.x, y - b.y) {
                return Some(c);
            }
        }
        Some(self)
    }

    //---- flags ----

    pub fn is_visible(self) -> bool {
        self.with(|d| d.visible)
    }
    pub fn set_visible(self, v: bool) {
        if self.is_visible() != v {
            self.with_mut(|d| d.visible = v);
            if self.kind().is_window() {
                crate::swing::window::visibility_changed(self, v);
                if !self.is_alive() {
                    return;
                }
            }
            if let Some(p) = self.parent().filter(|_| !self.is_in_cell_renderer()) {
                p.invalidate();
                p.repaint_rect(self.bounds());
            }
            self.fire_property_change("visible", &Value::Bool(!v), &Value::Bool(v));
            if v && self.kind() == Kind::InternalFrame {
                // showing an internal frame also selects it (`JInternalFrame.show()`)
                crate::swing::internal_frame::set_selected(self, true);
            }
        }
    }
    /// Visible and all ancestors visible.
    pub fn is_showing(self) -> bool {
        let mut c = Some(self);
        while let Some(x) = c {
            if !x.is_visible() {
                return false;
            }
            c = x.parent();
        }
        true
    }
    pub fn is_enabled(self) -> bool {
        self.with(|d| d.enabled)
    }
    pub fn set_enabled(self, v: bool) {
        if self.is_enabled() != v {
            self.with_mut(|d| d.enabled = v);
            self.fire_property_change("enabled", &Value::Bool(!v), &Value::Bool(v));
            self.repaint();
        }
    }
    pub fn is_focusable(self) -> bool {
        self.with(|d| d.focusable)
    }
    pub fn set_focusable(self, v: bool) {
        self.with_mut(|d| d.focusable = v);
    }
    pub fn is_opaque(self) -> bool {
        self.with(|d| d.opaque)
    }
    pub fn set_opaque(self, v: bool) {
        self.with_mut(|d| {
            d.opaque = v;
            d.props_set.insert("opaque".to_string());
        });
        self.repaint();
    }
    pub fn is_left_to_right(self) -> bool {
        self.with(|d| d.ltr)
    }
    pub fn set_left_to_right(self, ltr: bool) {
        let old = self.with_mut(|d| std::mem::replace(&mut d.ltr, ltr));
        if self.kind() == Kind::ScrollPane {
            // JScrollPane.setComponentOrientation()
            for sb in [self.vertical_scroll_bar(), self.horizontal_scroll_bar()].into_iter().flatten() {
                sb.set_left_to_right(ltr);
            }
        }
        if old != ltr {
            self.fire_property_change("componentOrientation", &Value::Bool(old), &Value::Bool(ltr));
        }
        self.revalidate();
    }
    /// Sets the orientation of this component and all its descendants (`applyComponentOrientation()`).
    pub fn set_left_to_right_tree(self, ltr: bool) {
        self.set_left_to_right(ltr);
        for c in self.children() {
            c.set_left_to_right_tree(ltr);
        }
    }

    pub fn cursor(self) -> Cursor {
        self.with(|d| d.cursor)
    }
    pub fn set_cursor(self, c: Cursor) {
        self.with_mut(|d| d.cursor = c);
    }
    pub fn tooltip_text(self) -> Option<String> {
        self.with(|d| d.tooltip.clone())
    }
    pub fn set_tooltip_text(self, t: Option<&str>) {
        self.with_mut(|d| d.tooltip = t.map(|s| s.to_string()));
    }

    /// Whether this component currently has the keyboard focus.
    pub fn has_focus(self) -> bool {
        crate::ui::focus::focus_owner() == Some(self)
    }

    /// Whether the focus owner is this component or a descendant.
    pub fn has_focus_within(self) -> bool {
        match crate::ui::focus::focus_owner() {
            Some(f) => f == self || self.is_ancestor_of(f),
            None => false,
        }
    }

    pub fn request_focus(self) {
        crate::ui::focus::request_focus(self);
    }

    //---- colors and font ----

    /// Foreground, inherited from the parent if not set.
    pub fn foreground(self) -> Option<Color> {
        let v = self.with(|d| d.foreground.value);
        v.or_else(|| self.parent().and_then(|p| p.foreground()))
    }
    pub fn is_foreground_set(self) -> bool {
        self.with(|d| d.foreground.value.is_some())
    }
    pub fn set_foreground(self, c: Option<Color>) {
        self.set_foreground_ex(c, false);
    }
    pub fn set_foreground_ex(self, c: Option<Color>, ui_resource: bool) {
        let old = self.with_mut(|d| d.foreground.replace(c, ui_resource));
        if old.value != c {
            self.fire_property_change("foreground", &opt_color(old.value), &opt_color(c));
            self.repaint();
        }
    }
    pub fn foreground_prop(self) -> Prop<Color> {
        self.with(|d| d.foreground.clone())
    }

    /// Background, inherited from the parent if not set.
    pub fn background(self) -> Option<Color> {
        let v = self.with(|d| d.background.value);
        v.or_else(|| self.parent().and_then(|p| p.background()))
    }
    pub fn is_background_set(self) -> bool {
        self.with(|d| d.background.value.is_some())
    }
    pub fn set_background(self, c: Option<Color>) {
        self.set_background_ex(c, false);
    }
    pub fn set_background_ex(self, c: Option<Color>, ui_resource: bool) {
        let old = self.with_mut(|d| d.background.replace(c, ui_resource));
        if old.value != c {
            self.fire_property_change("background", &opt_color(old.value), &opt_color(c));
            self.repaint();
        }
    }
    pub fn background_prop(self) -> Prop<Color> {
        self.with(|d| d.background.clone())
    }

    /// Font, inherited from the parent if not set.
    pub fn font(self) -> Option<Font> {
        let v = self.with(|d| d.font.value.clone());
        v.or_else(|| self.parent().and_then(|p| p.font()))
    }
    pub fn is_font_set(self) -> bool {
        self.with(|d| d.font.value.is_some())
    }
    pub fn set_font(self, f: Option<Font>) {
        self.set_font_ex(f, false);
    }
    pub fn set_font_ex(self, f: Option<Font>, ui_resource: bool) {
        let old = self.with_mut(|d| d.font.replace(f.clone(), ui_resource));
        if old.value != f {
            self.fire_property_change("font", &old.value.map(Value::Font).unwrap_or(Value::Null), &f.map(Value::Font).unwrap_or(Value::Null));
            self.revalidate();
            self.repaint();
        }
    }
    pub fn font_prop(self) -> Prop<Font> {
        self.with(|d| d.font.clone())
    }
    /// Font or default font.
    pub fn font_or_default(self) -> Font {
        self.font().or_else(|| crate::defaults::ui_manager::get_font("defaultFont")).unwrap_or_else(|| Font::new(Font::DIALOG, 0, 12.0))
    }
    pub fn font_metrics(self) -> crate::graphics::FontMetrics {
        crate::graphics::FontMetrics::new(&self.font_or_default())
    }

    //---- border ----

    pub fn border(self) -> Option<Rc<dyn Border>> {
        self.with(|d| d.border.value.clone())
    }
    pub fn border_prop(self) -> Prop<Rc<dyn Border>> {
        self.with(|d| d.border.clone())
    }
    pub fn set_border(self, b: Option<Rc<dyn Border>>) {
        self.set_border_ex(b, false);
    }
    pub fn set_border_ex(self, b: Option<Rc<dyn Border>>, ui_resource: bool) {
        let old = self.with_mut(|d| d.border.replace(b.clone(), ui_resource));
        self.fire_property_change("border", &old.value.map(Value::Border).unwrap_or(Value::Null), &b.map(Value::Border).unwrap_or(Value::Null));
        self.revalidate();
        self.repaint();
    }

    /// Border insets (`JComponent.getInsets()`).
    pub fn insets(self) -> Insets {
        match self.border() {
            Some(b) => b.border_insets(self),
            None => Insets::default(),
        }
    }

    //---- client properties ----

    pub fn client_property(self, key: &str) -> Value {
        self.with(|d| d.client_properties.get(key).cloned().unwrap_or(Value::Null))
    }
    pub fn put_client_property(self, key: &str, value: impl Into<Value>) {
        let value = value.into();
        let old = self.with_mut(|d| {
            if value.is_null() {
                d.client_properties.shift_remove(key).unwrap_or(Value::Null)
            } else {
                d.client_properties.insert(key.to_string(), value.clone()).unwrap_or(Value::Null)
            }
        });
        if old != value {
            self.fire_property_change(key, &old, &value);
        }
    }
    pub fn client_property_bool(self, key: &str, default: bool) -> bool {
        match self.client_property(key) {
            Value::Bool(b) => b,
            Value::Str(s) => s.as_ref() == "true",
            _ => default,
        }
    }
    pub fn client_property_str(self, key: &str) -> Option<String> {
        self.client_property(key).as_str().map(|s| s.to_string())
    }
    pub fn client_property_int(self, key: &str, default: i32) -> i32 {
        self.client_property(key).as_int().unwrap_or(default)
    }
    pub fn client_property_color(self, key: &str) -> Option<Color> {
        self.client_property(key).as_color()
    }

    //---- listeners ----

    pub fn add_property_listener(self, l: PropertyListener) {
        self.with_mut(|d| d.property_listeners.push(l));
    }
    pub fn remove_property_listener(self, l: &PropertyListener) {
        self.with_mut(|d| d.property_listeners.retain(|x| !Rc::ptr_eq(x, l)));
    }
    pub fn fire_property_change(self, name: &str, old: &Value, new: &Value) {
        let ls = self.with(|d| d.property_listeners.clone());
        for l in ls {
            l(self, name, old, new);
        }
        if let Some(ui) = self.ui() {
            ui.property_change(self, name, old, new);
            if name == crate::laf::client_properties::STYLE || name == crate::laf::client_properties::STYLE_CLASS {
                styling::install_style(self);
                self.revalidate();
                self.repaint();
            }
        }
    }

    //---- component properties ----

    /// Typed access to the component properties.
    pub fn props<T: 'static>(self) -> Option<Rc<T>> {
        self.with(|d| d.props.clone()).and_then(|p| p.as_any_rc().downcast::<T>().ok())
    }
    /// Value of a component property (e.g. `text`); `Null` if unknown.
    pub fn prop(self, name: &str) -> Value {
        self.with(|d| d.props.clone()).and_then(|p| p.value(name)).unwrap_or(Value::Null)
    }
    pub fn prop_bool(self, name: &str) -> bool {
        self.prop(name).as_bool().unwrap_or(false)
    }
    pub fn prop_int(self, name: &str) -> i32 {
        self.prop(name).as_int().unwrap_or(0)
    }
    pub fn prop_str(self, name: &str) -> Option<String> {
        self.prop(name).as_str().map(|s| s.to_string())
    }
    fn set_prop_impl(self, name: &str, value: Value) -> bool {
        let Some(p) = self.with(|d| d.props.clone()) else { return false };
        match p.apply(name, &value) {
            Ok(old) => {
                if old != value {
                    self.fire_property_change(name, &old, &value);
                    self.revalidate();
                    self.repaint();
                }
                true
            }
            Err(e) => {
                crate::util::logging::warning(&format!("FlatLaf: {:?}: {}", self.kind(), e));
                false
            }
        }
    }
    /// Sets a component property (application).
    pub fn set_prop(self, name: &str, value: impl Into<Value>) {
        if self.set_prop_impl(name, value.into()) {
            self.with_mut(|d| {
                if !d.props_set.contains(name) {
                    d.props_set.insert(name.to_string());
                }
            });
        }
    }
    /// Sets a component property from the look and feel; does nothing if the
    /// application has set the property (`LookAndFeel.installProperty()`).
    pub fn install_prop(self, name: &str, value: impl Into<Value>) {
        if !self.is_prop_set(name) {
            self.set_prop_impl(name, value.into());
        }
    }
    /// Whether property was set by the application.
    pub fn is_prop_set(self, name: &str) -> bool {
        self.with(|d| d.props_set.contains(name))
    }
    /// `getMargin()`
    pub fn margin(self) -> Option<Insets> {
        self.prop("margin").as_insets()
    }

    /// Sets any property by name (used for styling); returns old value.
    pub fn set_property_value(self, key: &str, value: &Value) -> StyleResult {
        let color = |v: &Value| -> Result<Option<Color>, StyleError> {
            match v {
                Value::Null => Ok(None),
                Value::Color(c) => Ok(Some(c.color)),
                _ => Err(StyleError::Illegal(format!("failed to invoke property methods for '{}'", key))),
            }
        };
        let restoring = styling::is_restoring_old_values();
        // restored values get their old origin back; styled values remember it
        macro_rules! set {
            ($prop:ident, $set:ident, $value:expr) => {{
                let value = $value;
                if restoring {
                    self.$set(value, self.with(|d| d.$prop.unstyled_ui_resource));
                } else {
                    let ui_resource = self.with(|d| if d.$prop.styled { d.$prop.unstyled_ui_resource } else { d.$prop.ui_resource });
                    self.$set(value, false);
                    self.with_mut(|d| {
                        d.$prop.styled = true;
                        d.$prop.unstyled_ui_resource = ui_resource;
                    });
                }
            }};
        }
        match key {
            "background" => {
                let old = self.background_prop();
                set!(background, set_background_ex, color(value)?);
                Ok(opt_color(old.value))
            }
            "foreground" => {
                let old = self.foreground_prop();
                set!(foreground, set_foreground_ex, color(value)?);
                Ok(opt_color(old.value))
            }
            "font" => {
                let old = self.font_prop();
                match value {
                    Value::Null => set!(font, set_font_ex, None),
                    Value::Font(f) => set!(font, set_font_ex, Some(f.clone())),
                    _ => return Err(StyleError::Illegal("failed to invoke property methods for 'font'".into())),
                }
                Ok(old.value.map(Value::Font).unwrap_or(Value::Null))
            }
            "border" => {
                let old = self.border_prop();
                match value {
                    Value::Null => set!(border, set_border_ex, None),
                    Value::Border(b) => set!(border, set_border_ex, Some(b.clone())),
                    _ => return Err(StyleError::Illegal("failed to invoke property methods for 'border'".into())),
                }
                Ok(old.value.map(Value::Border).unwrap_or(Value::Null))
            }
            "opaque" | "enabled" | "focusable" | "visible" => {
                let Value::Bool(b) = value else { return Err(StyleError::Illegal(format!("failed to invoke property methods for '{}'", key))) };
                let old = match key {
                    "opaque" => self.with_mut(|d| std::mem::replace(&mut d.opaque, *b)),
                    "enabled" => {
                        let o = self.is_enabled();
                        self.set_enabled(*b);
                        o
                    }
                    "visible" => {
                        let o = self.is_visible();
                        self.set_visible(*b);
                        o
                    }
                    _ => self.with_mut(|d| std::mem::replace(&mut d.focusable, *b)),
                };
                Ok(Value::Bool(old))
            }
            "dropMode" if matches!(self.kind(), Kind::List | Kind::Table | Kind::Tree) || self.kind().is_text_component() => {
                let mode = value.as_str().and_then(DropMode::from_name);
                let Some(mode) = mode else { return Err(StyleError::Illegal(format!("failed to invoke property methods for '{}'", key))) };
                let old = self.drop_mode();
                self.set_drop_mode(mode);
                Ok(Value::str(old.name()))
            }
            _ => {
                let Some(p) = self.with(|d| d.props.clone()) else { return styling::unknown(key) };
                let old = p.apply(key, value)?;
                if old != *value {
                    self.fire_property_change(key, &old, value);
                }
                Ok(old)
            }
        }
    }

    //---- action, change and selection listeners ----

    pub fn add_listener(self, kind: ListenerKind, l: Listener) {
        self.with_mut(|d| d.listeners.push((kind, l)));
    }
    pub fn on_action(self, f: impl Fn(Component) + 'static) -> Component {
        self.add_listener(ListenerKind::Action, Rc::new(f));
        self
    }
    pub fn on_change(self, f: impl Fn(Component) + 'static) -> Component {
        self.add_listener(ListenerKind::Change, Rc::new(f));
        self
    }
    pub fn on_selection(self, f: impl Fn(Component) + 'static) -> Component {
        self.add_listener(ListenerKind::Selection, Rc::new(f));
        self
    }
    pub fn fire(self, kind: ListenerKind) {
        let ls: Vec<Listener> = self.with(|d| d.listeners.iter().filter(|l| l.0 == kind).map(|l| l.1.clone()).collect());
        for l in ls {
            if !self.is_alive() {
                break;
            }
            l(self);
        }
    }

    //---- sizes ----

    pub fn set_size_filter(self, f: impl Fn(Component, SizeKind, Dimension) -> Dimension + 'static) {
        self.with_mut(|d| d.size_filter = Some(Rc::new(f)));
    }
    /// Sets a function that is used to lay out and to paint this component and its children, and to calculate
    /// its size. This allows using other UI defaults in a part of a window
    /// (see [`run_with_ui_defaults_getter`](crate::defaults::ui_manager::run_with_ui_defaults_getter)).
    pub fn set_scope(self, f: impl Fn(&mut dyn FnMut()) + 'static) {
        self.with_mut(|d| d.scope = Some(Rc::new(f)));
        self.revalidate();
    }
    /// Invokes a function in the scope of this component.
    pub fn run_in_scope<R>(self, f: impl FnOnce() -> R) -> R {
        let Some(scope) = self.with(|d| d.scope.clone()) else { return f() };
        let (mut f, mut result) = (Some(f), None);
        scope(&mut || {
            if let Some(f) = f.take() {
                result = Some(f());
            }
        });
        // run it anyway if the scope function has not invoked it
        result.unwrap_or_else(|| (f.take().expect("invoked once"))())
    }
    /// Invokes a function in the scopes of this component and of its ancestors.
    pub fn run_in_inherited_scope<R>(self, f: impl FnOnce() -> R) -> R {
        let (mut f, mut result) = (Some(f), None);
        self.run_in_scopes(&mut || {
            if let Some(f) = f.take() {
                result = Some(f());
            }
        });
        result.expect("invoked by scope")
    }
    fn run_in_scopes(self, f: &mut dyn FnMut()) {
        match self.parent() {
            Some(p) => p.run_in_scopes(&mut || self.run_in_scope(&mut *f)),
            None => self.run_in_scope(f),
        }
    }
    fn filter_size(self, kind: SizeKind, d: Dimension) -> Dimension {
        match self.with(|x| x.size_filter.clone()) {
            Some(f) => f(self, kind, d),
            None => d,
        }
    }

    pub fn set_preferred_size(self, d: Option<Dimension>) {
        self.with_mut(|x| x.preferred_size = d);
        self.revalidate();
    }
    pub fn set_minimum_size(self, d: Option<Dimension>) {
        self.with_mut(|x| x.minimum_size = d);
    }
    pub fn set_maximum_size(self, d: Option<Dimension>) {
        self.with_mut(|x| x.maximum_size = d);
    }
    pub fn is_preferred_size_set(self) -> bool {
        self.with(|d| d.preferred_size.is_some())
    }

    pub fn preferred_size(self) -> Dimension {
        self.run_in_scope(|| self.filter_size(SizeKind::Preferred, self.unfiltered_preferred_size()))
    }
    /// Size without applying the size filter.
    pub fn unfiltered_preferred_size(self) -> Dimension {
        if let Some(d) = self.with(|d| d.preferred_size) {
            return d;
        }
        if let Some(ui) = self.ui() {
            if let Some(d) = ui.preferred_size(self) {
                return d;
            }
        }
        if let Some(l) = self.layout() {
            return l.preferred_layout_size(self);
        }
        let i = self.insets();
        Dimension::new(i.width(), i.height())
    }

    pub fn minimum_size(self) -> Dimension {
        self.run_in_scope(|| self.filter_size(SizeKind::Minimum, self.unfiltered_minimum_size()))
    }
    /// Size without applying the size filter.
    pub fn unfiltered_minimum_size(self) -> Dimension {
        if let Some(d) = self.with(|d| d.minimum_size) {
            return d;
        }
        if let Some(ui) = self.ui() {
            if let Some(d) = ui.minimum_size(self) {
                return d;
            }
        }
        if let Some(l) = self.layout() {
            return l.minimum_layout_size(self);
        }
        let i = self.insets();
        Dimension::new(i.width(), i.height())
    }

    pub fn maximum_size(self) -> Dimension {
        self.run_in_scope(|| self.filter_size(SizeKind::Maximum, self.unfiltered_maximum_size()))
    }
    /// Size without applying the size filter.
    pub fn unfiltered_maximum_size(self) -> Dimension {
        if let Some(d) = self.with(|d| d.maximum_size) {
            return d;
        }
        if let Some(ui) = self.ui() {
            if let Some(d) = ui.maximum_size(self) {
                return d;
            }
        }
        if let Some(l) = self.layout() {
            return l.maximum_layout_size(self);
        }
        Dimension::new(i16::MAX as i32, i16::MAX as i32)
    }

    pub fn baseline(self, width: i32, height: i32) -> i32 {
        self.ui().map(|ui| ui.baseline(self, width, height)).unwrap_or(-1)
    }

    //---- layout ----

    pub fn layout(self) -> Option<Rc<dyn LayoutManager>> {
        self.with(|d| d.layout.clone())
    }
    pub fn set_layout(self, l: Option<Rc<dyn LayoutManager>>) {
        self.with_mut(|d| d.layout = l.clone());
        if let Some(l) = l {
            for ch in self.children() {
                l.add_layout_component(self, ch, ch.layout_constraints().as_ref());
            }
        }
        self.invalidate();
    }

    pub fn is_valid(self) -> bool {
        self.with(|d| d.valid)
    }

    fn invalidate_self(self) {
        self.with_mut(|d| d.valid = false);
    }

    /// Marks this component and its ancestors as invalid.
    pub fn invalidate(self) {
        let mut c = Some(self);
        while let Some(x) = c {
            x.invalidate_self();
            if x.with(|d| d.cell_renderer) {
                break;
            }
            c = x.parent();
        }
    }

    /// Whether this component or an ancestor is used for painting cells only.
    fn is_in_cell_renderer(self) -> bool {
        let mut c = Some(self);
        while let Some(x) = c {
            if x.with(|d| d.cell_renderer) {
                return true;
            }
            c = x.parent();
        }
        false
    }

    /// Invalidates and schedules a validation of the root.
    pub fn revalidate(self) {
        self.invalidate();
        let hook = REVALIDATE_HOOK.with(|h| h.borrow().clone());
        if let Some(h) = hook {
            if !self.is_in_cell_renderer() {
                h(self.root());
            }
        }
    }

    /// Marks this component and all its descendants as invalid.
    pub fn invalidate_tree(self) {
        self.invalidate_self();
        for c in self.children() {
            c.invalidate_tree();
        }
    }

    /// Lays out this component and its descendants if invalid.
    pub fn validate(self) {
        self.run_in_scope(|| {
            if !self.is_valid() {
                self.do_layout();
            }
            for ch in self.children() {
                ch.validate();
            }
            // at the end because layouts of children may invalidate ancestors (e.g. when changing the visibility)
            self.with_mut(|d| d.valid = true);
        });
    }

    pub fn do_layout(self) {
        if let Some(ui) = self.ui() {
            if ui.layout(self) {
                return;
            }
        }
        if let Some(l) = self.layout() {
            l.layout_container(self);
        }
    }

    //---- painting ----

    pub fn repaint(self) {
        self.repaint_rect(self.local_bounds());
    }

    pub fn repaint_rect(self, r: Rectangle) {
        let hook = REPAINT_HOOK.with(|h| h.borrow().clone());
        if let Some(h) = hook {
            if !self.is_in_cell_renderer() {
                h(self, r);
            }
        }
    }

    /// Overrides painting of the component without border and children (`JComponent.paintComponent`).
    /// The function can invoke [`Component::paint_ui`] to paint with the UI delegate.
    pub fn set_painter(self, f: impl Fn(&mut crate::graphics::Graphics2D, Component) + 'static) {
        self.with_mut(|d| d.painter = Some(Rc::new(f)));
        self.repaint();
    }
    /// The function set with [`Component::set_painter`].
    pub fn painter(self) -> Option<Painter> {
        self.with(|d| d.painter.clone())
    }
    /// Sets or removes the function that overrides painting of the component.
    pub fn replace_painter(self, p: Option<Painter>) {
        self.with_mut(|d| d.painter = p);
        self.repaint();
    }
    /// Sets a function that is invoked for painting the component with border and children
    /// (like overriding `JComponent.paint`). The last parameter does the usual painting.
    pub fn set_paint_filter(self, f: Option<PaintFilter>) {
        self.with_mut(|d| d.paint_filter = f);
        self.repaint();
    }
    /// Paints this component with the UI delegate only.
    pub fn paint_ui(self, g: &mut crate::graphics::Graphics2D) {
        if let Some(ui) = self.ui() {
            ui.update(g, self);
        }
    }

    /// Paints this component and its children (`JComponent.paint`).
    pub fn paint(self, g: &mut crate::graphics::Graphics2D) {
        crate::ui::paint::paint_component(self, g);
    }
}

fn opt_color(c: Option<Color>) -> Value {
    c.map(Value::color).unwrap_or(Value::Null)
}
