//! A window with some components.
//!
//! Set the environment variable `DECORATED=1` to use title bars painted by FlatLaf.

use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::laf::{self, client_properties};
use flatlaf::swing::layout::{BorderLayout, FlowAlign, FlowLayout, CENTER, SOUTH};
use flatlaf::swing::{button, color_chooser, option_pane, window};
use flatlaf::{Color, Component};

fn main() {
    flatlaf_winit::run(|| {
        FlatLightLaf::setup();
        if std::env::var_os("DECORATED").is_some() {
            window::set_default_frame_decorated(true);
            window::set_default_dialog_decorated(true);
        }

        let f = window::frame("FlatLaf for Rust");
        window::set_close_operation(f, window::CloseOperation::Exit);

        let menu_bar = Component::menu_bar();
        let file = Component::menu("File");
        file.set_mnemonic('F');
        let open = Component::menu_item("Open...");
        open.on_action(move |_| {
            Component::file_chooser(None).show_open_dialog(Some(f), move |c, approved| {
                if let Some(p) = c.selected_file().filter(|_| approved) {
                    f.set_prop("title", p.to_string_lossy().as_ref());
                }
                c.dispose();
            });
        });
        file.add(open);
        let color = Component::menu_item("Accent color...");
        color.on_action(move |_| {
            color_chooser::show_dialog(Some(f), "Accent Color", Color::from_rgb_u32(0x2675bf), |c| {
                if let Some(c) = c {
                    laf::set_system_color_getter(Some(Box::new(move |name| (name == "accent").then_some(c))));
                    if laf::is_laf_dark() {
                        FlatDarkLaf::setup();
                    } else {
                        FlatLightLaf::setup();
                    }
                    laf::update_ui();
                }
            });
        });
        file.add(color);
        file.add_separator();
        let exit = Component::menu_item("Exit");
        exit.on_action(move |_| window::request_close(f));
        file.add(exit);
        menu_bar.add(file);
        let view = Component::menu("View");
        view.set_mnemonic('V');
        let dark = Component::check_box_menu_item("Dark theme", false);
        dark.on_action(|c| {
            if c.is_selected() {
                FlatDarkLaf::setup();
            } else {
                FlatLightLaf::setup();
            }
            laf::update_ui();
        });
        view.add(dark);
        menu_bar.add(view);
        window::set_menu_bar(f, Some(menu_bar));

        let content = window::content_pane(f);
        content.set_layout(Some(BorderLayout::new(0, 0)));
        let form = Component::panel(FlowLayout::new(FlowAlign::Center, 8, 12));
        let name = Component::text_field("", 14);
        name.put_client_property(client_properties::PLACEHOLDER_TEXT, "Your name");
        form.add(name);
        let combo = Component::combo_box(["Apple", "Banana", "Cherry", "Date", "Elderberry", "Fig", "Grape", "Honeydew"]);
        form.add(combo);
        form.add(Component::check_box("Check me"));
        content.add_with(form, CENTER);

        let buttons = Component::panel(FlowLayout::new(FlowAlign::Trailing, 8, 8));
        let ok = Component::button("OK");
        ok.on_action(move |_| {
            let text = name.text();
            option_pane::show_message_dialog(Some(f), format!("Hello {}!", if text.is_empty() { "World" } else { &text }).as_str(), Some("Message"), option_pane::INFORMATION_MESSAGE);
        });
        buttons.add(ok);
        let cancel = Component::button("Cancel");
        cancel.on_action(move |_| window::request_close(f));
        buttons.add(cancel);
        content.add_with(buttons, SOUTH);
        button::set_default_button(f, Some(ok));

        window::pack(f);
        window::set_location_relative_to(f, None);
        window::show(f);
    })
    .unwrap();
}
