//! Uses a look and feel that is created by its class name (port of `FlatClassLoaderTest`).
//!
//! In Java, this checks whether FlatLaf works if it is not in the class path of the application, but loaded by
//! another class loader. The Rust counterpart is creating the look and feel only from the class registry.

use super::frame::create_laf;
use super::prelude::*;
use flatlaf::laf::themes::FlatDarkLaf;

fn create_panel() -> Component {
    let panel = Component::panel(FlowLayout::centered());
    let combo_box = || Component::combo_box([] as [&str; 0]);

    let table = Component::table(Rc::new(DefaultTableModel::default()));
    table.set_preferred_scrollable_viewport_size(Dimension::new(100, 80));
    let tree = Component::tree(Rc::new(DefaultTreeModel::sample()));
    tree.set_prop("visibleRowCount", 6);

    let box_panel = Component::panel(FlowLayout::centered());
    box_panel.set_layout(Some(Rc::new(BoxLayout { vertical: false })));

    let tool_bar = Component::tool_bar(HORIZONTAL);
    tool_bar.add_separator();

    let menu = Component::menu("text");
    menu.add(Component::menu_item("text"));
    menu.add(Component::check_box_menu_item("text", false));
    menu.add(Component::radio_button_menu_item("text", false));
    menu.add_separator();
    let menu_bar = Component::new(Kind::MenuBar);
    menu_bar.add(menu);

    for c in [
        Component::label("text"),
        Component::text_field("", 0),
        combo_box(),
        Component::button("text"),
        Component::check_box("text"),
        Component::radio_button("text"),
        Component::toggle_button("text"),
        Component::scroll_pane(Component::text_area("", 0, 0)),
        Component::formatted_text_field(Rc::new(DefaultFormatter), Value::Null),
        Component::password_field("", 0),
        Component::scroll_pane(Component::new(Kind::TextPane)),
        Component::scroll_pane(Component::new(Kind::EditorPane)),
        Component::spinner(Rc::new(SpinnerNumberModel::default())),
        Component::scroll_pane(Component::list([] as [&str; 0])),
        Component::scroll_pane(table),
        Component::scroll_pane(tree),
        Component::progress_bar(HORIZONTAL, 0, 100),
        Component::scroll_bar(VERTICAL, 0, 10, 0, 100),
        Component::separator(HORIZONTAL),
        Component::slider(HORIZONTAL, 0, 100, 50),
        box_panel,
        Component::tabbed_pane(),
        Component::split_pane(HORIZONTAL_SPLIT, Component::button("left button"), Component::button("right button")),
        tool_bar,
        menu_bar,
    ] {
        panel.add(c);
    }
    panel
}

pub fn show(_args: &[String]) -> Component {
    match create_laf(FlatDarkLaf::CLASS_NAME) {
        Some(laf) => laf.setup(),
        None => panic!("look and feel class '{}' not registered", FlatDarkLaf::CLASS_NAME),
    };

    let frame = window::frame("FlatClassloaderTest");
    window::set_close_operation(frame, window::CloseOperation::Dispose);
    window::set_content_pane(frame, create_panel());
    frame.set_bounds_xywh(100, 100, 600, 400);
    window::show(frame);
    frame
}
