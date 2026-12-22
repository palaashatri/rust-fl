//! Components with typed access to the client properties of FlatLaf
//! (port of the package `com.formdev.flatlaf.extras.components`).
//!
//! Each type wraps a [`Component`] and dereferences to it:
//!
//! ```no_run
//! use flatlaf_extras::components::{ButtonType, FlatButton, FlatStyleableComponent};
//!
//! let help = FlatButton::new("");
//! help.set_button_type(ButtonType::Help);
//! help.set_enabled(false);
//! help.set_style(Some("borderWidth: 2"));
//! ```

use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::icons::Icon;
use flatlaf::laf::client_properties::*;
use flatlaf::swing::constants::{BOTTOM, HORIZONTAL, LEADING};
use flatlaf::swing::tabbed_pane::TabCloseCallback;
use flatlaf::ui::styling::{style_map_value, StyleMap};
use flatlaf::ui::Kind;
use flatlaf::util::logging;
use flatlaf::{Color, Component, Insets, Value};

mod tri_state_check_box;

pub use tri_state_check_box::{FlatTriStateCheckBox, State};

/// Access to the client properties that specify the style of a component.
pub trait FlatStyleableComponent {
    /// The wrapped component.
    fn component(&self) -> Component;

    /// Returns the style of the component if it is a string.
    fn style(&self) -> Option<String> {
        self.component().client_property_str(STYLE)
    }
    /// Specifies the style of the component as string in CSS syntax ("key1: value1; key2: value2; ...").
    fn set_style(&self, style: Option<&str>) {
        self.component().put_client_property(STYLE, style);
    }
    /// Returns the style of the component if it is a map.
    fn style_map(&self) -> Option<StyleMap> {
        self.component().client_property(STYLE).as_object::<StyleMap>().cloned()
    }
    /// Specifies the style of the component as map.
    fn set_style_map(&self, style: Option<StyleMap>) {
        self.component().put_client_property(STYLE, style.map_or(Value::Null, style_map_value));
    }
    /// Returns the style classes of the component.
    fn style_class(&self) -> Option<String> {
        self.component().client_property_str(STYLE_CLASS)
    }
    /// Specifies the style classes of the component (separated by spaces).
    fn set_style_class(&self, style_class: Option<&str>) {
        self.component().put_client_property(STYLE_CLASS, style_class);
    }
}

/// Defines an enum whose values are used as strings in client properties.
macro_rules! property_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $value:ident = $string:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name {
            $($(#[$vdoc])* $value),+
        }
        impl $name {
            /// All values.
            pub const VALUES: &'static [$name] = &[$($name::$value),+];
            /// String that is used in client properties.
            pub fn as_str(self) -> &'static str {
                match self { $($name::$value => $string),+ }
            }
            fn parse(s: &str) -> Option<$name> {
                match s { $($string => Some($name::$value),)+ _ => None }
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

property_enum! {
    /// Type of buttons and toggle buttons.
    ButtonType {
        None = "none", Square = "square", RoundRect = "roundRect", Tab = "tab", Help = "help",
        ToolBarButton = "toolBarButton", Borderless = "borderless",
    }
}
property_enum! {
    /// Typography of labels.
    LabelType {
        H00 = "h00", H0 = "h0", H1 = "h1", H2 = "h2", H3 = "h3", H4 = "h4", Large = "large", Regular = "regular",
        Medium = "medium", Small = "small", Mini = "mini", Monospaced = "monospaced",
    }
}
property_enum! {
    /// Whether all text is selected when a text field gains focus.
    SelectAllOnFocusPolicy { Never = "never", Once = "once", Always = "always" }
}
property_enum! {
    /// Side(s) of a split pane that can be collapsed.
    ExpandableSide { Both = "both", Left = "left", Right = "right" }
}
property_enum! {
    TabType { Underlined = "underlined", Card = "card" }
}
property_enum! {
    TabsPopupPolicy { Never = "never", AsNeeded = "asNeeded" }
}
property_enum! {
    ScrollButtonsPolicy { Never = "never", AsNeeded = "asNeeded", AsNeededSingle = "asNeededSingle" }
}
property_enum! {
    ScrollButtonsPlacement { Both = "both", Trailing = "trailing" }
}
property_enum! {
    TabAreaAlignment { Leading = "leading", Trailing = "trailing", Center = "center", Fill = "fill" }
}
property_enum! {
    TabAlignment { Leading = "leading", Trailing = "trailing", Center = "center" }
}
property_enum! {
    TabWidthMode { Preferred = "preferred", Equal = "equal", Compact = "compact", IconOnly = "iconOnly" }
}
property_enum! {
    TabRotation { None = "none", Auto = "auto", Left = "left", Right = "right" }
}

//---- access to client properties ----

fn get_bool(c: Component, key: &str, ui_key: &str) -> bool {
    c.client_property(key).as_bool().unwrap_or_else(|| ui_manager::get_bool(ui_key))
}
fn get_int(c: Component, key: &str, ui_key: &str) -> i32 {
    c.client_property(key).as_int().unwrap_or_else(|| ui_manager::get_int(ui_key))
}
/// Removes the property if the value is negative.
fn put_int(c: Component, key: &str, value: i32) {
    c.put_client_property(key, (value >= 0).then_some(value));
}
fn get_enum<T>(c: Component, key: &str, parse: fn(&str) -> Option<T>, ui_key: Option<&str>, default: T) -> T {
    let Some(value) = c.client_property_str(key).or_else(|| ui_key.and_then(ui_manager::get_string)) else { return default };
    parse(&value).unwrap_or_else(|| {
        logging::severe(&format!("FlatLaf: Unknown value '{value}' of client property '{key}'."));
        default
    })
}
fn get_component(c: Component, key: &str) -> Option<Component> {
    c.client_property(key).as_object::<Component>().copied()
}
fn put_component(c: Component, key: &str, value: Option<Component>) {
    c.put_client_property(key, value.map_or(Value::Null, |v| Value::Object(Rc::new(v))));
}

/// Defines a component type.
macro_rules! component_type {
    ($(#[$doc:meta])* $name:ident, ($($arg:ident: $ty:ty),*) => $create:expr, { $($members:tt)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name(Component);

        #[allow(clippy::new_without_default)]
        impl $name {
            pub fn new($($arg: $ty),*) -> $name {
                $name($create)
            }
            /// Wraps an existing component, which should be of the same kind as a new one.
            pub fn wrap(c: Component) -> $name {
                $name(c)
            }
            $($members)*
        }
        impl std::ops::Deref for $name {
            type Target = Component;
            fn deref(&self) -> &Component {
                &self.0
            }
        }
        impl From<$name> for Component {
            fn from(c: $name) -> Component {
                c.0
            }
        }
        impl FlatStyleableComponent for $name {
            fn component(&self) -> Component {
                self.0
            }
        }
    };
}

/// Defines getters and setters of client properties.
///
/// - `ui_bool`, `ui_int`, `ui_color`, `ui_insets`: default value from UI defaults
/// - `bool`, `int`: constant default value; property is removed if set to the default value
macro_rules! properties {
    ($name:ident { $($kind:ident $get:ident $set:ident $key:ident $(= $default:expr)?;)+ }) => {
        impl $name {
            $(properties!(@ $kind $get $set $key $($default)?);)+
        }
    };
    (@ ui_bool $get:ident $set:ident $key:ident $default:expr) => {
        pub fn $get(&self) -> bool { get_bool(self.0, $key, $default) }
        pub fn $set(&self, value: bool) { self.0.put_client_property($key, value); }
    };
    (@ bool $get:ident $set:ident $key:ident $default:expr) => {
        pub fn $get(&self) -> bool { self.0.client_property_bool($key, $default) }
        pub fn $set(&self, value: bool) { self.0.put_client_property($key, (value != $default).then_some(value)); }
    };
    (@ ui_int $get:ident $set:ident $key:ident $default:expr) => {
        pub fn $get(&self) -> i32 { get_int(self.0, $key, $default) }
        /// A negative value resets to the default.
        pub fn $set(&self, value: i32) { put_int(self.0, $key, value); }
    };
    (@ int $get:ident $set:ident $key:ident $default:expr) => {
        pub fn $get(&self) -> i32 { self.0.client_property_int($key, $default) }
        /// A negative value resets to the default.
        pub fn $set(&self, value: i32) { put_int(self.0, $key, value); }
    };
    (@ ui_color $get:ident $set:ident $key:ident $default:expr) => {
        pub fn $get(&self) -> Option<Color> { self.0.client_property_color($key).or_else(|| ui_manager::get_color($default)) }
        pub fn $set(&self, value: Option<Color>) { self.0.put_client_property($key, value); }
    };
    (@ ui_insets $get:ident $set:ident $key:ident $default:expr) => {
        pub fn $get(&self) -> Option<Insets> { self.0.client_property($key).as_insets().or_else(|| ui_manager::get_insets($default)) }
        pub fn $set(&self, value: Option<Insets>) { self.0.put_client_property($key, value); }
    };
    (@ insets $get:ident $set:ident $key:ident) => {
        pub fn $get(&self) -> Option<Insets> { self.0.client_property($key).as_insets() }
        pub fn $set(&self, value: Option<Insets>) { self.0.put_client_property($key, value); }
    };
    (@ string $get:ident $set:ident $key:ident) => {
        pub fn $get(&self) -> Option<String> { self.0.client_property_str($key) }
        pub fn $set(&self, value: Option<&str>) { self.0.put_client_property($key, value); }
    };
    (@ icon $get:ident $set:ident $key:ident) => {
        pub fn $get(&self) -> Option<Rc<dyn Icon>> { self.0.client_property($key).as_icon() }
        pub fn $set(&self, value: Option<Rc<dyn Icon>>) { self.0.put_client_property($key, value); }
    };
    (@ component $get:ident $set:ident $key:ident) => {
        pub fn $get(&self) -> Option<Component> { get_component(self.0, $key) }
        pub fn $set(&self, value: Option<Component>) { put_component(self.0, $key, value); }
    };
    // outline color: "error", "warning", "success", a color, or an array of two colors
    (@ value $get:ident $set:ident $key:ident) => {
        pub fn $get(&self) -> Value { self.0.client_property($key) }
        pub fn $set(&self, value: impl Into<Value>) { self.0.put_client_property($key, value); }
    };
}

/// Getter and setter of an enum property. With `reset`, that value removes the property.
macro_rules! enum_property {
    ($name:ident, $get:ident, $set:ident, $key:ident, $type:ident, $ui_key:expr, $default:ident $(, $reset:ident)?) => {
        impl $name {
            pub fn $get(&self) -> $type {
                get_enum(self.0, $key, $type::parse, $ui_key, $type::$default)
            }
            pub fn $set(&self, value: $type) {
                $(if value == $type::$reset {
                    return self.0.put_client_property($key, Value::Null);
                })?
                self.0.put_client_property($key, value.as_str());
            }
        }
    };
}

//---- buttons ----

component_type! {
    /// Button.
    FlatButton, (text: &str) => Component::button(text), {}
}
enum_property!(FlatButton, button_type, set_button_type, BUTTON_TYPE, ButtonType, None, None, None);
properties!(FlatButton {
    bool is_square_size set_square_size SQUARE_SIZE = false;
    ui_int minimum_width set_minimum_width MINIMUM_WIDTH = "Button.minimumWidth";
    int minimum_height set_minimum_height MINIMUM_HEIGHT = 0;
    value outline set_outline OUTLINE;
});

component_type! {
    /// Toggle button.
    FlatToggleButton, (text: &str) => Component::toggle_button(text), {}
}
enum_property!(FlatToggleButton, button_type, set_button_type, BUTTON_TYPE, ButtonType, None, None, None);
properties!(FlatToggleButton {
    bool is_square_size set_square_size SQUARE_SIZE = false;
    ui_int minimum_width set_minimum_width MINIMUM_WIDTH = "ToggleButton.minimumWidth";
    int minimum_height set_minimum_height MINIMUM_HEIGHT = 0;
    value outline set_outline OUTLINE;
    int tab_underline_placement set_tab_underline_placement TAB_BUTTON_UNDERLINE_PLACEMENT = BOTTOM;
    ui_int tab_underline_height set_tab_underline_height TAB_BUTTON_UNDERLINE_HEIGHT = "ToggleButton.tab.underlineHeight";
    ui_color tab_underline_color set_tab_underline_color TAB_BUTTON_UNDERLINE_COLOR = "ToggleButton.tab.underlineColor";
    ui_color tab_selected_background set_tab_selected_background TAB_BUTTON_SELECTED_BACKGROUND = "ToggleButton.tab.selectedBackground";
});

component_type! {
    /// Check box.
    FlatCheckBox, (text: &str) => Component::check_box(text), {}
}
component_type! {
    /// Radio button.
    FlatRadioButton, (text: &str) => Component::radio_button(text), {}
}

//---- label ----

component_type! {
    /// Label.
    FlatLabel, (text: &str) => Component::label(text), {}
}
enum_property!(FlatLabel, label_type, set_label_type, STYLE_CLASS, LabelType, None, Regular, Regular);

//---- text components ----

macro_rules! text_field_type {
    ($(#[$doc:meta])* $name:ident, ($($arg:ident: $ty:ty),*) => $create:expr) => {
        component_type! { $(#[$doc])* $name, ($($arg: $ty),*) => $create, {} }
        enum_property!($name, select_all_on_focus_policy, set_select_all_on_focus_policy, SELECT_ALL_ON_FOCUS_POLICY,
            SelectAllOnFocusPolicy, Some("TextComponent.selectAllOnFocusPolicy"), Once);
        properties!($name {
            string placeholder_text set_placeholder_text PLACEHOLDER_TEXT;
            icon leading_icon set_leading_icon TEXT_FIELD_LEADING_ICON;
            icon trailing_icon set_trailing_icon TEXT_FIELD_TRAILING_ICON;
            component leading_component set_leading_component TEXT_FIELD_LEADING_COMPONENT;
            component trailing_component set_trailing_component TEXT_FIELD_TRAILING_COMPONENT;
            bool is_show_clear_button set_show_clear_button TEXT_FIELD_SHOW_CLEAR_BUTTON = false;
            insets padding set_padding TEXT_FIELD_PADDING;
            ui_int minimum_width set_minimum_width MINIMUM_WIDTH = "Component.minimumWidth";
            bool is_round_rect set_round_rect COMPONENT_ROUND_RECT = false;
            value outline set_outline OUTLINE;
        });
    };
}
text_field_type! {
    /// Text field.
    FlatTextField, (text: &str, columns: i32) => Component::text_field(text, columns)
}
text_field_type! {
    /// Password field.
    FlatPasswordField, (text: &str, columns: i32) => Component::password_field(text, columns)
}
text_field_type! {
    /// Formatted text field.
    FlatFormattedTextField, (formatter: Rc<dyn flatlaf::swing::text::Formatter>, value: Value) => Component::formatted_text_field(formatter, value)
}

component_type! {
    /// Text area.
    FlatTextArea, (text: &str, rows: i32, columns: i32) => Component::text_area(text, rows, columns), {}
}
component_type! {
    /// Editor pane.
    FlatEditorPane, () => Component::new(Kind::EditorPane), {}
}
component_type! {
    /// Text pane.
    FlatTextPane, () => Component::new(Kind::TextPane), {}
}
properties!(FlatTextArea { ui_int minimum_width set_minimum_width MINIMUM_WIDTH = "Component.minimumWidth"; });
properties!(FlatEditorPane { ui_int minimum_width set_minimum_width MINIMUM_WIDTH = "Component.minimumWidth"; });
properties!(FlatTextPane { ui_int minimum_width set_minimum_width MINIMUM_WIDTH = "Component.minimumWidth"; });

//---- combo box, spinner, list, table, tree ----

component_type! {
    /// Combo box.
    FlatComboBox, (items: Vec<Value>) => Component::combo_box(items), {}
}
properties!(FlatComboBox {
    string placeholder_text set_placeholder_text PLACEHOLDER_TEXT;
    ui_int minimum_width set_minimum_width MINIMUM_WIDTH = "ComboBox.minimumWidth";
    bool is_round_rect set_round_rect COMPONENT_ROUND_RECT = false;
    value outline set_outline OUTLINE;
});

component_type! {
    /// Spinner.
    FlatSpinner, (model: Rc<dyn flatlaf::swing::spinner::SpinnerModel>) => Component::spinner(model), {}
}
properties!(FlatSpinner {
    ui_int minimum_width set_minimum_width MINIMUM_WIDTH = "Component.minimumWidth";
    bool is_round_rect set_round_rect COMPONENT_ROUND_RECT = false;
    value outline set_outline OUTLINE;
});

component_type! {
    /// List.
    FlatList, (items: Vec<Value>) => Component::list(items), {}
}
component_type! {
    /// Table.
    FlatTable, (model: Rc<dyn flatlaf::swing::table::TableModel>) => Component::table(model), {}
}
component_type! {
    /// Table header; the header of a table is created by the table (see [`FlatTableHeader::of`]).
    FlatTableHeader, () => Component::new(Kind::TableHeader), {
        /// Table header of a table.
        pub fn of(table: Component) -> Option<FlatTableHeader> {
            table.table_header().map(FlatTableHeader)
        }
    }
}
component_type! {
    /// Tree.
    FlatTree, (model: Rc<dyn flatlaf::swing::tree::TreeModel>) => Component::tree(model), {}
}
properties!(FlatTree {
    ui_bool is_wide_selection set_wide_selection TREE_WIDE_SELECTION = "Tree.wideSelection";
    ui_bool is_wide_cell_renderer set_wide_cell_renderer TREE_WIDE_CELL_RENDERER = "Tree.wideCellRenderer";
    bool is_paint_selection set_paint_selection TREE_PAINT_SELECTION = true;
});

//---- ranges ----

component_type! {
    /// Progress bar.
    FlatProgressBar, (min: i32, max: i32) => Component::progress_bar(HORIZONTAL, min, max), {}
}
properties!(FlatProgressBar {
    bool is_large_height set_large_height PROGRESS_BAR_LARGE_HEIGHT = false;
    bool is_square set_square PROGRESS_BAR_SQUARE = false;
});
component_type! {
    /// Slider.
    FlatSlider, (orientation: i32, min: i32, max: i32, value: i32) => Component::slider(orientation, min, max, value), {}
}
component_type! {
    /// Scroll bar.
    FlatScrollBar, (orientation: i32, value: i32, extent: i32, min: i32, max: i32) => Component::scroll_bar(orientation, value, extent, min, max), {}
}
properties!(FlatScrollBar { ui_bool is_show_buttons set_show_buttons SCROLL_BAR_SHOW_BUTTONS = "ScrollBar.showButtons"; });

//---- containers ----

component_type! {
    /// Scroll pane.
    FlatScrollPane, (view: Component) => Component::scroll_pane(view), {}
}
properties!(FlatScrollPane {
    ui_bool is_show_buttons set_show_buttons SCROLL_BAR_SHOW_BUTTONS = "ScrollBar.showButtons";
    ui_bool is_smooth_scrolling set_smooth_scrolling SCROLL_PANE_SMOOTH_SCROLLING = "ScrollPane.smoothScrolling";
    value outline set_outline OUTLINE;
});
component_type! {
    /// Split pane.
    FlatSplitPane, (orientation: i32, left: Component, right: Component) => Component::split_pane(orientation, left, right), {}
}
enum_property!(FlatSplitPane, expandable_side, set_expandable_side, SPLIT_PANE_EXPANDABLE_SIDE, ExpandableSide, None, Both);
component_type! {
    /// Internal frame.
    FlatInternalFrame, (title: &str, resizable: bool, closable: bool, maximizable: bool, iconable: bool) =>
        Component::internal_frame(title, resizable, closable, maximizable, iconable), {}
}
component_type! {
    /// Tool bar.
    FlatToolBar, (orientation: i32) => Component::tool_bar(orientation), {}
}

//---- menus ----

component_type! {
    /// Menu bar.
    FlatMenuBar, () => Component::menu_bar(), {}
}
component_type! {
    /// Menu.
    FlatMenu, (text: &str) => Component::menu(text), {}
}
component_type! {
    /// Menu item.
    FlatMenuItem, (text: &str) => Component::menu_item(text), {}
}
component_type! {
    /// Menu item that can be selected.
    FlatCheckBoxMenuItem, (text: &str, selected: bool) => Component::check_box_menu_item(text, selected), {}
}
component_type! {
    /// Menu item that is part of a group in which only one item can be selected.
    FlatRadioButtonMenuItem, (text: &str, selected: bool) => Component::radio_button_menu_item(text, selected), {}
}
component_type! {
    /// Popup menu.
    FlatPopupMenu, () => Component::new_popup_menu(), {}
}

//---- separators ----

component_type! {
    /// Separator.
    FlatSeparator, (orientation: i32) => Component::separator(orientation), {}
}
component_type! {
    /// Separator in a popup menu.
    FlatPopupMenuSeparator, () => Component::new(Kind::PopupMenuSeparator), {}
}
component_type! {
    /// Separator in a tool bar.
    FlatToolBarSeparator, () => Component::new(Kind::ToolBarSeparator), {}
}

//---- tabbed pane ----

component_type! {
    /// Tabbed pane.
    ///
    /// Methods with names that contain `_at` set properties of a single tab,
    /// which are stored in the content component of the tab.
    FlatTabbedPane, () => Component::tabbed_pane(), {
        fn content(&self, index: usize) -> Option<Component> {
            self.0.tab(index).and_then(|t| t.component)
        }
        fn tab_property(&self, index: usize, key: &str) -> Value {
            self.content(index).map_or(Value::Null, |c| c.client_property(key))
        }
        fn put_tab_property(&self, index: usize, key: &str, value: impl Into<Value>) {
            if let Some(c) = self.content(index) {
                c.put_client_property(key, value);
            }
        }

        pub fn minimum_tab_width_at(&self, index: usize) -> i32 {
            self.tab_property(index, TABBED_PANE_MINIMUM_TAB_WIDTH).as_int().unwrap_or(0)
        }
        /// A negative value resets to the default.
        pub fn set_minimum_tab_width_at(&self, index: usize, width: i32) {
            self.put_tab_property(index, TABBED_PANE_MINIMUM_TAB_WIDTH, (width >= 0).then_some(width));
        }
        pub fn maximum_tab_width_at(&self, index: usize) -> i32 {
            self.tab_property(index, TABBED_PANE_MAXIMUM_TAB_WIDTH).as_int().unwrap_or(0)
        }
        /// A negative value resets to the default.
        pub fn set_maximum_tab_width_at(&self, index: usize, width: i32) {
            self.put_tab_property(index, TABBED_PANE_MAXIMUM_TAB_WIDTH, (width >= 0).then_some(width));
        }
        pub fn tab_insets_at(&self, index: usize) -> Option<Insets> {
            self.tab_property(index, TABBED_PANE_TAB_INSETS).as_insets()
        }
        pub fn set_tab_insets_at(&self, index: usize, insets: Option<Insets>) {
            self.put_tab_property(index, TABBED_PANE_TAB_INSETS, insets);
        }
        pub fn is_tab_closable_at(&self, index: usize) -> bool {
            self.tab_property(index, TABBED_PANE_TAB_CLOSABLE).as_bool().unwrap_or_else(|| self.is_tabs_closable())
        }
        pub fn set_tab_closable_at(&self, index: usize, closable: bool) {
            self.put_tab_property(index, TABBED_PANE_TAB_CLOSABLE, closable);
        }
        pub fn tab_close_tool_tip_text_at(&self, index: usize) -> Option<String> {
            self.tab_property(index, TABBED_PANE_TAB_CLOSE_TOOLTIPTEXT).as_str().map(str::to_string)
        }
        pub fn set_tab_close_tool_tip_text_at(&self, index: usize, text: Option<&str>) {
            self.put_tab_property(index, TABBED_PANE_TAB_CLOSE_TOOLTIPTEXT, text);
        }

        /// Function that is invoked if a close button is clicked.
        pub fn tab_close_callback(&self) -> Option<TabCloseCallback> {
            self.0.client_property(TABBED_PANE_TAB_CLOSE_CALLBACK).as_object::<TabCloseCallback>().cloned()
        }
        pub fn set_tab_close_callback(&self, callback: Option<TabCloseCallback>) {
            self.0.put_client_property(TABBED_PANE_TAB_CLOSE_CALLBACK, callback.map_or(Value::Null, |f| Value::Object(Rc::new(f))));
        }
        /// Function that is invoked if the close button of this tab is clicked.
        pub fn tab_close_callback_at(&self, index: usize) -> Option<TabCloseCallback> {
            self.tab_property(index, TABBED_PANE_TAB_CLOSE_CALLBACK).as_object::<TabCloseCallback>().cloned()
        }
        pub fn set_tab_close_callback_at(&self, index: usize, callback: Option<TabCloseCallback>) {
            self.put_tab_property(index, TABBED_PANE_TAB_CLOSE_CALLBACK, callback.map_or(Value::Null, |f| Value::Object(Rc::new(f))));
        }
    }
}
properties!(FlatTabbedPane {
    ui_bool is_show_tab_separators set_show_tab_separators TABBED_PANE_SHOW_TAB_SEPARATORS = "TabbedPane.showTabSeparators";
    bool is_show_content_separators set_show_content_separators TABBED_PANE_SHOW_CONTENT_SEPARATOR = true;
    ui_bool is_has_full_border set_has_full_border TABBED_PANE_HAS_FULL_BORDER = "TabbedPane.hasFullBorder";
    bool is_hide_tab_area_with_one_tab set_hide_tab_area_with_one_tab TABBED_PANE_HIDE_TAB_AREA_WITH_ONE_TAB = false;
    ui_int minimum_tab_width set_minimum_tab_width TABBED_PANE_MINIMUM_TAB_WIDTH = "TabbedPane.minimumTabWidth";
    ui_int maximum_tab_width set_maximum_tab_width TABBED_PANE_MAXIMUM_TAB_WIDTH = "TabbedPane.maximumTabWidth";
    ui_int tab_height set_tab_height TABBED_PANE_TAB_HEIGHT = "TabbedPane.tabHeight";
    ui_insets tab_insets set_tab_insets TABBED_PANE_TAB_INSETS = "TabbedPane.tabInsets";
    ui_insets tab_area_insets set_tab_area_insets TABBED_PANE_TAB_AREA_INSETS = "TabbedPane.tabAreaInsets";
    bool is_tabs_closable set_tabs_closable TABBED_PANE_TAB_CLOSABLE = false;
    string tab_close_tool_tip_text set_tab_close_tool_tip_text TABBED_PANE_TAB_CLOSE_TOOLTIPTEXT;
    int tab_icon_placement set_tab_icon_placement TABBED_PANE_TAB_ICON_PLACEMENT = LEADING;
    component leading_component set_leading_component TABBED_PANE_LEADING_COMPONENT;
    component trailing_component set_trailing_component TABBED_PANE_TRAILING_COMPONENT;
});
enum_property!(FlatTabbedPane, tab_type, set_tab_type, TABBED_PANE_TAB_TYPE, TabType, Some("TabbedPane.tabType"), Underlined);
enum_property!(FlatTabbedPane, tabs_popup_policy, set_tabs_popup_policy, TABBED_PANE_TABS_POPUP_POLICY, TabsPopupPolicy, Some("TabbedPane.tabsPopupPolicy"), AsNeeded);
enum_property!(FlatTabbedPane, scroll_buttons_policy, set_scroll_buttons_policy, TABBED_PANE_SCROLL_BUTTONS_POLICY, ScrollButtonsPolicy, Some("TabbedPane.scrollButtonsPolicy"), AsNeededSingle);
enum_property!(FlatTabbedPane, scroll_buttons_placement, set_scroll_buttons_placement, TABBED_PANE_SCROLL_BUTTONS_PLACEMENT, ScrollButtonsPlacement, Some("TabbedPane.scrollButtonsPlacement"), Both);
enum_property!(FlatTabbedPane, tab_area_alignment, set_tab_area_alignment, TABBED_PANE_TAB_AREA_ALIGNMENT, TabAreaAlignment, Some("TabbedPane.tabAreaAlignment"), Leading);
enum_property!(FlatTabbedPane, tab_alignment, set_tab_alignment, TABBED_PANE_TAB_ALIGNMENT, TabAlignment, Some("TabbedPane.tabAlignment"), Center);
enum_property!(FlatTabbedPane, tab_width_mode, set_tab_width_mode, TABBED_PANE_TAB_WIDTH_MODE, TabWidthMode, Some("TabbedPane.tabWidthMode"), Preferred);
enum_property!(FlatTabbedPane, tab_rotation, set_tab_rotation, TABBED_PANE_TAB_ROTATION, TabRotation, Some("TabbedPane.tabRotation"), None);
