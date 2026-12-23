//! Windows for testing components interactively (port of the windows in the upstream `flatlaf-testing` module).
//!
//! Run them with `cargo run -p flatlaf-testing --bin flatlaf-test -- <Name>`.

mod animated_icon;
mod animator;
mod awt;
mod baseline;
mod class_loader;
mod color_chooser;
mod color_functions;
mod component_state;
mod components;
mod components2;
mod container;
mod custom_borders;
mod disabled_icons;
mod draw_string;
mod enum_fields;
mod extras;
mod file_chooser;
mod focus_lost;
mod fonts;
mod frame;
mod glazed_lists;
mod hidpi;
mod html;
mod html_wrapping_fix;
mod internal_frame;
mod jide_oss;
mod jide_oss_container;
mod macos;
mod menus;
mod mnemonics;
mod modular_app;
mod native_dialogs;
mod native_window_border;
mod netbeans;
mod option_pane;
mod painting;
mod painting_arrows;
mod painting_hidpi;
mod painting_icons;
mod painting_string;
mod popup;
mod prelude;
mod radio_buttons;
mod range_slider;
mod resources;
mod rounded_scroll_pane;
mod scaled_image_icon;
mod single_component;
mod small;
mod sub_menus;
mod swingx;
mod system_colors;
mod system_file_chooser;
mod system_file_chooser_linux;
mod system_file_chooser_mac;
mod system_file_chooser_windows;
mod text_components;
mod text_select_all_on_focus;
mod tool_bar;
mod typography;
mod window_decorations;
mod windows11_dwm;

pub use frame::*;

use std::rc::Rc;

/// Function that adds the content of a test window to a frame.
pub type ShowFn = fn(&Rc<FlatTestFrame>);

/// Names of the test windows and functions that add their content to a frame.
pub const TESTS: &[(&str, ShowFn)] = &[
    ("FlatAnimatedIconTest", animated_icon::FlatAnimatedIconTest::show),
    ("FlatAnimatorTest", animator::FlatAnimatorTest::show),
    ("FlatBaselineTest", baseline::FlatBaselineTest::show),
    ("FlatColorChooserTest", color_chooser::FlatColorChooserTest::show),
    ("FlatColorFunctionsTest", color_functions::FlatColorFunctionsTest::show),
    ("FlatComponentStateTest", component_state::FlatComponentStateTest::show),
    ("FlatComponents2Test", components2::FlatComponents2Test::show),
    ("FlatComponentsTest", components::FlatComponentsTest::show),
    ("FlatContainerTest", container::FlatContainerTest::show),
    ("FlatCustomBordersTest", custom_borders::FlatCustomBordersTest::show),
    ("FlatDisabledIconsTest", disabled_icons::FlatDisabledIconsTest::show),
    ("FlatDrawStringTest", draw_string::FlatDrawStringTest::show),
    ("FlatExtrasTest", extras::FlatExtrasTest::show),
    ("FlatFileChooserTest", file_chooser::FlatFileChooserTest::show),
    ("FlatFocusLostTest", focus_lost::FlatFocusLostTest::show),
    ("FlatFontsTest", fonts::FlatFontsTest::show),
    ("FlatGlazedListsTest", glazed_lists::FlatGlazedListsTest::show),
    ("FlatHtmlTest", html::FlatHtmlTest::show),
    ("FlatHtmlWrappingFixTest", html_wrapping_fix::show),
    ("FlatInternalFrameTest", internal_frame::FlatInternalFrameTest::show),
    ("FlatJideOssContainerTest", jide_oss_container::FlatJideOssContainerTest::show),
    ("FlatJideOssTest", jide_oss::FlatJideOssTest::show),
    ("FlatMacOSTest", macos::FlatMacOSTest::show),
    ("FlatMenusTest", menus::FlatMenusTest::show),
    ("FlatMnemonicsTest", mnemonics::FlatMnemonicsTest::show),
    ("FlatNativeWindowBorderTest", native_window_border::FlatNativeWindowBorderTest::show),
    ("FlatNetBeansTest", netbeans::FlatNetBeansTest::show),
    ("FlatOptionPaneTest", option_pane::FlatOptionPaneTest::show),
    ("FlatPaintingArrowsTest", painting_arrows::FlatPaintingArrowsTest::show),
    ("FlatPaintingHiDPITest", painting_hidpi::FlatPaintingHiDPITest::show),
    ("FlatPaintingIconsTest", painting_icons::FlatPaintingIconsTest::show),
    ("FlatPaintingStringTest", painting_string::FlatPaintingStringTest::show),
    ("FlatPaintingTest", painting::FlatPaintingTest::show),
    ("FlatPopupTest", popup::FlatPopupTest::show),
    ("FlatRadioButtonsTest", radio_buttons::FlatRadioButtonsTest::show),
    ("FlatRangeSliderTest", range_slider::FlatRangeSliderTest::show),
    ("FlatRoundedScrollPaneTest", rounded_scroll_pane::FlatRoundedScrollPaneTest::show),
    ("FlatScaledImageIconTest", scaled_image_icon::show),
    ("FlatSubMenusTest", sub_menus::FlatSubMenusTest::show),
    ("FlatSwingXTest", swingx::FlatSwingXTest::show),
    ("FlatSystemColorsTest", system_colors::FlatSystemColorsTest::show),
    ("FlatSystemFileChooserLinuxTest", system_file_chooser_linux::FlatSystemFileChooserLinuxTest::show),
    ("FlatSystemFileChooserMacTest", system_file_chooser_mac::FlatSystemFileChooserMacTest::show),
    ("FlatSystemFileChooserTest", system_file_chooser::FlatSystemFileChooserTest::show),
    ("FlatSystemFileChooserWindowsTest", system_file_chooser_windows::FlatSystemFileChooserWindowsTest::show),
    ("FlatTextComponentsTest", text_components::FlatTextComponentsTest::show),
    ("FlatTextSelectAllOnFocusTest", text_select_all_on_focus::FlatTextSelectAllOnFocusTest::show),
    ("FlatToolBarTest", tool_bar::FlatToolBarTest::show),
    ("FlatTypographyTest", typography::FlatTypographyTest::show),
    ("FlatWindowDecorationsTest", window_decorations::FlatWindowDecorationsTest::show),
    ("FlatWindows11DwmTest", windows11_dwm::FlatWindows11DwmTest::show),
];

/// Function that opens a frame and returns it. The parameter is the class name of a look and feel (if given).
pub type OpenFn = fn(&[String]) -> flatlaf::Component;

/// Names of the test windows that do not use [`FlatTestFrame`] and functions that open them.
pub const STANDALONE_TESTS: &[(&str, OpenFn)] = &[
    ("FlatAWTTest", awt::show),
    ("FlatClassLoaderTest", class_loader::show),
    ("FlatHiDPITest", hidpi::show),
    ("FlatModularAppTest", modular_app::show),
    ("FlatScreenshotsBackground", small::screenshots_background),
    ("FlatSingleComponentTest", single_component::show),
    ("FlatStressTest", small::stress),
    ("FlatTableHiDPIRenderingTest", single_component::show_table),
    ("HtmlButtonTest", small::html_button),
    ("SwingFrameStateTest", small::frame_state),
];

fn short_name(name: &str) -> String {
    name.trim_start_matches("Flat").trim_end_matches("Test").to_ascii_lowercase()
}

/// Must be invoked with the program arguments before the event loop is created.
pub fn prepare(args: &[String]) {
    if args.first().is_some_and(|a| short_name(a) == "hidpi") {
        hidpi::prepare();
    }
}

/// Returns the name and function of a test window. The prefix `Flat` and the suffix `Test` may be omitted.
pub fn find(name: &str) -> Option<(&'static str, ShowFn)> {
    TESTS.iter().find(|(n, _)| short_name(n) == short_name(name)).copied()
}

/// Opens a test window. The class name of a look and feel may follow the name of the test in the arguments.
pub fn start(args: &[String]) -> Result<(), String> {
    if let Some((_, open)) = args.first().and_then(|a| STANDALONE_TESTS.iter().find(|(n, _)| short_name(n) == short_name(a))) {
        open(&args[1..]);
        return Ok(());
    }
    let (name, add_content) = args.first().and_then(|a| find(a)).ok_or_else(|| {
        let names: Vec<&str> = TESTS.iter().map(|(n, _)| *n).chain(STANDALONE_TESTS.iter().map(|(n, _)| *n)).collect();
        format!("Usage: flatlaf-test <Name> [<LaF class name>]\nNames:\n  {}", names.join("\n  "))
    })?;
    init(&args[1..]);
    let frame = FlatTestFrame::new(name);
    add_content(&frame);
    frame.show();
    Ok(())
}
