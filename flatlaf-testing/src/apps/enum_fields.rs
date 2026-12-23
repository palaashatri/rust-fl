//! Components for selecting one value of an enumeration
//! (port of `FlatTestEnumComboBox` and `FlatTestEnumSelector`).

use super::prelude::*;

use flatlaf::swing::list::configure_default_renderer;
use flatlaf::ui::component::ListenerKind;

const DEFAULT: &str = "(default)";
const VALUE: &str = "FlatTestEnumSelector.value";

/// Fills a combo box with names. If `support_default` is `true`, then the first item is `(default)`,
/// which has the value [`Value::Null`].
pub fn init_enum_combo_box(combo_box: Component, values: &[&str], support_default: bool) {
    let renderer = Component::label("");
    let default_text = Value::str(DEFAULT);
    combo_box.set_combo_renderer(Some(Rc::new(move |list, value, st| {
        let is_default = value.is_null();
        configure_default_renderer(renderer, list, if is_default { &default_text } else { value }, st);
        renderer.set_enabled(!is_default || st.selected);
        renderer
    })));
    let default = support_default.then_some(Value::Null);
    combo_box.set_combo_items(default.into_iter().chain(strings(values)).collect());
    combo_box.set_selected_index(Some(0));
}

/// Selected name or `None` for `(default)`.
pub fn selected_enum(combo_box: Component) -> Option<String> {
    combo_box.selected_item().as_str().map(str::to_string)
}

/// Tool bar with a toggle button for each value, of which one is always selected.
pub fn enum_selector() -> Component {
    let c = Component::panel(BorderLayout::new(0, 0));
    let tool_bar = Component::tool_bar(HORIZONTAL);
    tool_bar.put_client_property(STYLE, "border: 1,1,1,1,$Component.borderColor,1,8; separatorWidth: 1");
    c.add(tool_bar);
    c
}

/// Adds the buttons to a component created with [`enum_selector`].
pub fn init_enum_selector(selector: Component, values: &[&str], support_default: bool) {
    let Some(tool_bar) = selector.child(0) else { return };
    let group = ButtonGroup::new();
    for value in support_default.then_some(None).into_iter().chain(values.iter().copied().map(Some)) {
        if value.is_some() {
            tool_bar.add_separator();
        }
        let button = Component::toggle_button(value.unwrap_or(DEFAULT));
        button.put_client_property(VALUE, value.map_or(Value::Null, Value::str));
        button.put_client_property(STYLE, "toolbar.spacingInsets: 0,0,0,0");
        button.set_enabled(selector.is_enabled());
        button.on_action(move |_| selector.fire(ListenerKind::Action));
        group.add(button);
        tool_bar.add(button);
    }
    // select first button
    if let Some(button) = group.buttons().first() {
        button.set_selected(true);
    }
}

/// Selects a value of a component created with [`enum_selector`]; `None` for `(default)`.
pub fn set_selected_enum_button(selector: Component, value: Option<&str>) {
    for button in selector.child(0).into_iter().flat_map(|t| t.children()) {
        if button.kind() == Kind::ToggleButton && button.client_property(VALUE).as_str() == value {
            button.set_selected(true);
        }
    }
}

/// Selected value of a component created with [`enum_selector`] or `None` for `(default)`.
pub fn selected_enum_button(selector: Component) -> Option<String> {
    let button = selector.child(0)?.children().into_iter().find(|b| b.is_selected())?;
    button.client_property(VALUE).as_str().map(str::to_string)
}
