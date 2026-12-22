//! Imports and helpers used by all test windows.

pub use flatlaf_demo::connect;
pub use flatlaf_demo::prelude::*;

pub use flatlaf::fonts;
pub use flatlaf::graphics::{Graphics2D, Image};
pub use flatlaf::icons::{ImageIcon, ScaledImageIcon};
pub use flatlaf::laf;
pub use flatlaf::swing::combo;
pub use flatlaf::swing::layout::{BoxLayout, GridLayout};
pub use flatlaf::swing::range::set_slider_labels;
pub use flatlaf::ui::component::SizeKind;
pub use flatlaf::util::font::Font;
pub use flatlaf::util::hidpi::paint_at_scale_1x;
pub use flatlaf::util::ui_scale::{self, scale, scale_f};
pub use std::cell::{Cell, RefCell};

pub use super::enum_fields::*;
pub use super::frame::{FlatTestFrame, FRAME_MENU_BAR, IGNORE};

/// Loads a PNG or GIF image from the resources of the test module.
pub fn image_icon(name: &str) -> Option<Rc<ImageIcon>> {
    Some(Rc::new(ImageIcon::from_data(super::resources::get(name)?)?))
}

/// Same as [`image_icon`], but for use as icon of components.
pub fn test_icon(name: &str) -> Option<Rc<dyn Icon>> {
    Some(image_icon(name)?)
}

/// Panel without layout manager.
pub fn null_panel() -> Component {
    let p = Component::panel(FlowLayout::centered());
    p.set_layout(None);
    p
}

/// Installs all fonts of the FlatLaf font modules.
pub fn install_fonts() {
    flatlaf_fonts_inter::install_lazy();
    flatlaf_fonts_jetbrains_mono::install_lazy();
    flatlaf_fonts_roboto::install_lazy();
    flatlaf_fonts_roboto_mono::install_lazy();
}

/// Fills a combo box with often used font families that are available and selects the current one.
pub fn init_font_combo_box(font_field: Component) {
    let available = fonts::available_families();
    let mut families = vec![
        // regular
        "Arial",
        "Cantarell",
        "DejaVu Sans",
        "Dialog",
        "Helvetica Neue",
        "Liberation Sans",
        "Noto Sans",
        "Open Sans",
        "SansSerif",
        "Segoe UI",
        "Tahoma",
        "Ubuntu",
        "Verdana",
        ".SF NS Text",
        flatlaf_fonts_inter::FAMILY,
        flatlaf_fonts_roboto::FAMILY,
        // light, semibold
        "Segoe UI Light",
        "Segoe UI Semibold",
        "HelveticaNeue-Thin",
        "HelveticaNeue-Medium",
        "Lato Light",
        "Ubuntu Light",
        "Cantarell Light",
        "Lato Semibold",
        "Ubuntu Medium",
        "Montserrat SemiBold",
        flatlaf_fonts_inter::FAMILY_LIGHT,
        flatlaf_fonts_inter::FAMILY_SEMIBOLD,
        flatlaf_fonts_roboto::FAMILY_LIGHT,
        flatlaf_fonts_roboto::FAMILY_SEMIBOLD,
        // monospaced
        "Monospaced",
        "Consolas",
        "Courier New",
        "Menlo",
        "Liberation Mono",
        "Ubuntu Mono",
        flatlaf_fonts_jetbrains_mono::FAMILY,
        flatlaf_fonts_roboto_mono::FAMILY,
    ];
    families.sort_by_key(|f| f.to_ascii_lowercase());
    families.retain(|f| available.iter().any(|a| a == f));
    font_field.set_combo_items(strings(&families));
    if let Some(font) = ui_manager::get_font("Label.font") {
        font_field.set_selected_item(font.family());
    }
}

/// Uses the selected font family for all components.
pub fn apply_font_combo_box(font_field: Component, font_metrics_label: Component) {
    let Some(font) = ui_manager::get_font("defaultFont") else { return };
    let family = font_field.selected_item().as_str().unwrap_or_default().to_string();
    if family.is_empty() || font.family() == family {
        return;
    }
    ui_manager::put("defaultFont", Font::new(&family, font.style(), font.size2d()));
    show_font_metrics(font_metrics_label);
    laf::update_ui_later();
}

/// Shows information about the default font in a label.
pub fn show_font_metrics(label: Component) {
    let Some(font) = ui_manager::get_font("defaultFont") else { return };
    let fm = flatlaf::graphics::FontMetrics::new(&font);
    label.set_text(&format!(
        "{} {}    height {}   ascent {}   descent {}   max ascent {}   max descent {}   leading {}",
        font.family(),
        font.size(),
        fm.height(),
        fm.ascent(),
        fm.descent(),
        fm.max_ascent(),
        fm.max_descent(),
        fm.leading()
    ));
}

/// Paints a border and lines around enlarged pixels.
pub fn paint_pixel_grid(g: &mut Graphics2D, c: Component, pixel_size: f32) {
    paint_at_scale_1x(g, 0, 0, c.width(), c.height(), &mut |g, x, y, w, h, _| {
        g.set_color(Color::MAGENTA);
        g.draw_rect(x, y, w - 1, h - 1);
        if pixel_size < 4.0 {
            return;
        }
        let set_color = |g: &mut Graphics2D, i: i32| g.set_color(Color::from_argb(if i % 4 == 0 { 0x600000ff } else { 0x200000ff }));
        for i in 1..(w as f32 / pixel_size).ceil() as i32 {
            let lx = x + (i as f32 * pixel_size).round() as i32;
            set_color(g, i);
            g.draw_line(lx, y + 1, lx, y + h - 2);
        }
        for i in 1..(h as f32 / pixel_size).ceil() as i32 {
            let ly = y + (i as f32 * pixel_size).round() as i32;
            set_color(g, i);
            g.draw_line(x + 1, ly, x + w - 2, ly);
        }
    });
}

/// Labels `1x` to `6x` for a slider with percent values.
pub fn scale_labels() -> Vec<(i32, Component)> {
    (1..=6).map(|i| (i * 100, Component::label(&format!("{i}x")))).collect()
}

/// Sets the unit increment of both scroll bars of a scroll pane.
pub fn set_unit_increment(scroll_pane: Component, increment: i32) {
    for sb in [scroll_pane.horizontal_scroll_bar(), scroll_pane.vertical_scroll_bar()].into_iter().flatten() {
        sb.set_prop("unitIncrement", scale(increment));
    }
}

const TEST_PANEL: &str = "FlatTestPanel";

/// Panel that is able to paint a pattern, which makes it visible
/// what components paint outside of their borders.
pub fn test_panel() -> Component {
    let p = Component::panel(FlowLayout::centered());
    p.put_client_property(TEST_PANEL, true);
    p
}
/// Whether a component was created with [`test_panel`].
pub fn is_test_panel(c: Component) -> bool {
    c.client_property_bool(TEST_PANEL, false)
}

/// Uses a bold font.
pub fn set_bold(c: Component) {
    if let Some(f) = c.font() {
        c.set_font(Some(f.derive_style(f.style() | Font::BOLD)));
    }
}

/// Runs a function on all components of a container (including the container).
pub fn for_each_component(c: Component, f: &mut dyn FnMut(Component)) {
    f(c);
    for child in c.children() {
        for_each_component(child, f);
    }
}

/// Runs a function each time the UI delegate of a component was changed (e.g. if switching to another theme).
/// Use this instead of overriding `JComponent.updateUI()`.
pub fn on_update_ui(c: Component, f: impl Fn() + 'static) {
    c.add_property_listener(Rc::new(move |_, name, _, _| {
        if name == "UI" {
            f();
        }
    }));
}

/// Component that has the given preferred size (which is scaled) and is painted by a function.
pub fn painted_component(width: i32, height: i32, paint: impl Fn(&mut Graphics2D, Component) + 'static) -> Component {
    let c = null_panel();
    c.set_opaque(false);
    c.set_size_filter(move |c, kind, d| {
        let use_size = matches!(kind, SizeKind::Preferred) && !c.is_preferred_size_set() && (width > 0 || height > 0);
        if use_size { Dimension::new(scale(width), scale(height)) } else { d }
    });
    c.set_painter(paint);
    c
}

/// Value for the client property [`COMPONENT_FOCUS_OWNER`], which lets a component look like it is always focused.
pub fn always_focused() -> Value {
    let always: Rc<dyn Fn(Component) -> bool> = Rc::new(|_| true);
    Value::Object(Rc::new(always))
}
