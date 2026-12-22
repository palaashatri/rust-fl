//! Windows for testing components interactively (port of the windows in the upstream `flatlaf-testing` module).
//!
//! Run them with `cargo run -p flatlaf-testing --bin flatlaf-test -- <Name>`.

mod animated_icon;
mod animator;
mod baseline;
mod color_chooser;
mod color_functions;
mod extras;
mod focus_lost;
mod frame;
mod html;
mod html_wrapping_fix;
mod internal_frame;
mod mnemonics;
mod option_pane;
mod painting_hidpi;
mod prelude;
mod radio_buttons;
mod resources;
mod scaled_image_icon;
mod system_colors;
mod text_select_all_on_focus;
mod tool_bar;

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
    ("FlatExtrasTest", extras::FlatExtrasTest::show),
    ("FlatFocusLostTest", focus_lost::FlatFocusLostTest::show),
    ("FlatHtmlTest", html::FlatHtmlTest::show),
    ("FlatHtmlWrappingFixTest", html_wrapping_fix::show),
    ("FlatInternalFrameTest", internal_frame::FlatInternalFrameTest::show),
    ("FlatMnemonicsTest", mnemonics::FlatMnemonicsTest::show),
    ("FlatOptionPaneTest", option_pane::FlatOptionPaneTest::show),
    ("FlatPaintingHiDPITest", painting_hidpi::FlatPaintingHiDPITest::show),
    ("FlatRadioButtonsTest", radio_buttons::FlatRadioButtonsTest::show),
    ("FlatScaledImageIconTest", scaled_image_icon::show),
    ("FlatSystemColorsTest", system_colors::FlatSystemColorsTest::show),
    ("FlatTextSelectAllOnFocusTest", text_select_all_on_focus::FlatTextSelectAllOnFocusTest::show),
    ("FlatToolBarTest", tool_bar::FlatToolBarTest::show),
];

/// Returns the name and function of a test window. The prefix `Flat` and the suffix `Test` may be omitted.
pub fn find(name: &str) -> Option<(&'static str, ShowFn)> {
    let short = |s: &str| s.trim_start_matches("Flat").trim_end_matches("Test").to_ascii_lowercase();
    TESTS.iter().find(|(n, _)| short(n) == short(name)).copied()
}

/// Opens a test window. The class name of a look and feel may follow the name of the test in the arguments.
pub fn start(args: &[String]) -> Result<Rc<FlatTestFrame>, String> {
    let (name, add_content) = args.first().and_then(|a| find(a)).ok_or_else(|| {
        let names: Vec<&str> = TESTS.iter().map(|(n, _)| *n).collect();
        format!("Usage: flatlaf-test <Name> [<LaF class name>]\nNames:\n  {}", names.join("\n  "))
    })?;
    init(&args[1..]);
    let frame = FlatTestFrame::new(name);
    add_content(&frame);
    frame.show();
    Ok(frame)
}
