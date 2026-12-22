//! Simple components in a frame (port of `FlatAWTTest`).
//!
//! In Java, this window is used to test AWT components on macOS, which internally use Swing components and
//! are painted by the look and feel. The same components are used here.

use super::prelude::*;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::menu;
use flatlaf::ui::event::MouseButton;

/// Scroll pane that always shows its scroll bars.
fn scroll_pane(view: Component) -> Component {
    let sp = Component::scroll_pane(view);
    sp.set_prop("verticalScrollBarPolicy", VERTICAL_SCROLLBAR_ALWAYS);
    sp.set_prop("horizontalScrollBarPolicy", HORIZONTAL_SCROLLBAR_ALWAYS);
    sp
}

/// `java.awt.ScrollPane` with its default size.
fn empty_scroll_pane() -> Component {
    let sp = scroll_pane(null_panel());
    sp.set_preferred_size(Some(Dimension::new(scale(100), scale(100))));
    sp
}

fn items(n: usize) -> Vec<Value> {
    (1..=n).map(|i| Value::str(&format!("item {i}"))).collect()
}

pub fn show(_args: &[String]) -> Component {
    FlatLightLaf::setup();

    let frame = window::frame("FlatAWTTest");
    window::set_close_operation(frame, window::CloseOperation::Dispose);
    let content_pane = window::content_pane(frame);
    content_pane.set_layout(Some(FlowLayout::centered()));

    content_pane.add(Component::label("text"));
    content_pane.add(Component::button("text"));
    content_pane.add(Component::check_box("text"));

    let group = ButtonGroup::new();
    for i in 1..=3 {
        let radio = Component::radio_button(&format!("radio {i}"));
        radio.set_selected(i == 1);
        group.add(radio);
        content_pane.add(radio);
    }

    content_pane.add(Component::combo_box(items(20)));
    content_pane.add(Component::text_field("text", 0));
    let lines: String = (1..=15).map(|i| format!("\n{i}")).collect();
    content_pane.add(scroll_pane(Component::text_area(&format!("text{lines}"), 10, 60)));

    let list = Component::list(items(10));
    list.set_prop("visibleRowCount", 4);
    list.list_selection().set_interval(1, 1);
    content_pane.add(Component::scroll_pane(list));

    content_pane.add(Component::scroll_bar(VERTICAL, 0, 10, 0, 100));
    content_pane.add(empty_scroll_pane());
    content_pane.add(Component::panel(FlowLayout::centered()));
    content_pane.add(null_panel());

    let test_components = content_pane.children();
    let control_panel = Component::panel(FlowLayout::centered());
    content_pane.add(control_panel);

    let enabled_check_box = Component::check_box("enabled");
    enabled_check_box.set_selected(true);
    let components = test_components.clone();
    enabled_check_box.on_action(move |_| {
        for c in &components {
            for_each_component(*c, &mut |c| c.set_enabled(enabled_check_box.is_selected()));
        }
    });
    control_panel.add(enabled_check_box);

    let explicit_colors_check_box = Component::check_box("explicit colors");
    explicit_colors_check_box.on_action(move |_| {
        let explicit = explicit_colors_check_box.is_selected();
        for c in &test_components {
            // AWT text areas and lists are not separated from their scroll pane
            let view = Some(*c).filter(|c| c.kind() == Kind::ScrollPane).and_then(|c| c.view());
            for c in [Some(*c), view].into_iter().flatten() {
                c.set_background(explicit.then_some(Color::GREEN));
                c.set_foreground(explicit.then_some(Color::RED));
                if !explicit {
                    // colors of the look and feel
                    c.update_ui();
                }
            }
        }
    });
    control_panel.add(explicit_colors_check_box);

    let background_color_check_box = Component::check_box("background color");
    let old_background = Cell::new(None);
    background_color_check_box.on_action(move |_| {
        if old_background.get().is_none() {
            old_background.set(content_pane.background());
        }
        content_pane.set_background(if background_color_check_box.is_selected() { Some(Color::ORANGE) } else { old_background.get() });
    });
    control_panel.add(background_color_check_box);

    let file_menu = Component::menu("File");
    for text in ["New", "Open", "Save"] {
        file_menu.add(Component::menu_item(text));
    }
    let menu_bar = Component::new(Kind::MenuBar);
    menu_bar.add(file_menu);
    window::set_menu_bar(frame, Some(menu_bar));

    let popup_menu = Component::new_popup_menu();
    for i in 1..=3 {
        popup_menu.add(Component::menu_item(&format!("item {i}")));
    }
    let owner = popup_menu;
    flatlaf::ui::add_event_handler(
        list,
        Rc::new(move |c, e| match e {
            Event::Mouse(m) if m.kind == MouseEventKind::Pressed && m.button == MouseButton::Right => {
                owner.show_popup(c, 0, 0);
                true
            }
            _ => false,
        }),
    );
    window::on_closed(frame, move |_| {
        menu::clear_selected_path();
        popup_menu.dispose();
    });

    frame.set_size(scale(800), scale(600));
    window::show(frame);
    frame
}
