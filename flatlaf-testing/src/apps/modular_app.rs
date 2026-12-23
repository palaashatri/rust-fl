//! Application that brings its own themes, icons and UI delegate (port of `FlatModularAppTest`).
//!
//! In Java, this checks whether FlatLaf is able to load them from the module of the application.

use super::prelude::*;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::laf::CustomDefaultsSource;
use flatlaf::ui::flat::button::FlatButtonUI;
use flatlaf::ui::{register_ui, ComponentUI};
use flatlaf_extras::{resources, svg_utils};

const PACKAGE: &str = "com.formdev.flatlaf.testing.modular.app";
const ICON: &str = "com/formdev/flatlaf/testing/modular/app/icons/copy.svg";

/// UI delegate of the application (port of `MyButtonUI`). It is specified in `themes3/FlatLightLaf.properties`.
struct MyButtonUI;

impl MyButtonUI {
    fn create_ui(_c: Component) -> Rc<dyn ComponentUI> {
        println!("MyButtonUI");
        Rc::new(FlatButtonUI::new())
    }
}

/// Source with a single file.
struct Themes3;

impl CustomDefaultsSource for Themes3 {
    fn load(&self, laf_class: &str) -> Option<String> {
        (laf_class == "FlatLightLaf").then(|| include_str!("../../resources/modular_app/themes3/FlatLightLaf.properties").to_string())
    }
    fn id(&self) -> String {
        format!("{PACKAGE}.themes3")
    }
}

/// Themes that are registered as map (with name of the package).
const THEMES: [(&str, &str); 2] = [
    ("themes", include_str!("../../resources/modular_app/themes/FlatLightLaf.properties")),
    ("themes2", include_str!("../../resources/modular_app/themes2/FlatLightLaf.properties")),
];

pub fn show(_args: &[String]) -> Component {
    flatlaf_fonts_inter::install_basic();
    resources::register(ICON, include_bytes!("../../resources/modular_app/icons/copy.svg").as_slice());
    register_ui(&format!("{PACKAGE}.plaf.MyButtonUI"), MyButtonUI::create_ui);

    for (name, content) in THEMES {
        laf::register_custom_defaults_source_map(&format!("{PACKAGE}.{name}"), [("FlatLightLaf".to_string(), content.to_string())].into());
    }
    laf::register_custom_defaults_source(std::sync::Arc::new(Themes3));

    FlatLightLaf::setup();

    let button1 = Component::button("Hello");
    let button2 = Component::button("World");
    let scroll_bar = Component::scroll_bar(VERTICAL, 0, 10, 0, 100);
    scroll_bar.put_client_property(STYLE, "track: #0f0");

    button1.set_icon(Some(Rc::new(FlatSVGIcon::new(ICON))));

    let panel = Component::panel(FlowLayout::centered());
    for c in [Component::label("Hello World"), button1, button2, scroll_bar] {
        panel.add(c);
    }

    let frame = window::frame("FlatModularAppTest");
    window::set_icon_images(frame, svg_utils::create_window_icon_images(ICON));
    window::set_close_operation(frame, window::CloseOperation::Dispose);
    window::content_pane(frame).add(panel);
    // do not use the themes in other windows
    window::on_closed(frame, |_| {
        for (name, _) in THEMES {
            laf::unregister_custom_defaults_source_map(&format!("{PACKAGE}.{name}"));
        }
        laf::unregister_custom_defaults_source(&Themes3.id());
    });
    window::pack(frame);
    window::set_location_relative_to(frame, None);
    window::show(frame);
    frame
}
