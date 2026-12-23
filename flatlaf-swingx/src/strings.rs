//! Texts of the components. They can be replaced with UI defaults that have the same key.

use flatlaf::ui_manager;

const TEXTS: &[(&str, &str)] = &[
    ("Search.searchFieldLabel", "Find"),
    ("Search.searchTitle", "Find"),
    ("Search.matchCase", "Case sensitive"),
    ("Search.wrapSearch", "Wrap Search"),
    ("Search.backwardsSearch", "Backward"),
    ("Search.match", "Find"),
    ("Search.findNext", "Find Next"),
    ("Search.findPrevious", "Find Previous"),
    ("Search.notFound", "Value not found"),
    ("Search.contains", "contains"),
    ("Search.equals", "equals"),
    ("Search.startsWith", "starts with"),
    ("Search.endsWith", "ends with"),
    ("JXDialog.close", "Close"),
    ("ColorSelectionButton.title", "Choose a color"),
    ("ImageView.open", "Open"),
    ("ImageView.save", "Save"),
    ("ImageView.rotateClockwise", "Rotate Clockwise"),
    ("ImageView.rotateCounterClockwise", "Rotate CounterClockwise"),
    ("ImageView.zoomIn", "Zoom In"),
    ("ImageView.zoomOut", "Zoom Out"),
    ("GradientChooser.color", "Color:"),
    ("GradientChooser.location", "Location:"),
    ("GradientChooser.opacity", "Opacity:"),
    ("GradientChooser.add", "Add"),
    ("GradientChooser.delete", "Delete"),
    ("GradientChooser.gradient", "Gradient"),
    ("GradientChooser.preview", "Preview"),
    ("GradientChooser.style", "Style:"),
    ("GradientChooser.type", "Type:"),
    ("GradientChooser.linear", "Linear"),
    ("GradientChooser.radial", "Radial"),
    ("GradientChooser.none", "None"),
    ("GradientChooser.reflect", "Reflect"),
    ("GradientChooser.repeat", "Repeat"),
    ("GradientChooser.reverse", "Reverse"),
    ("EyeDropper.name", "Grab from Screen"),
    ("EyeDropper.help", "Click the eyedropper and drag it to a color on the screen."),
];

pub(crate) fn text(key: &str) -> String {
    ui_manager::get_string(key).unwrap_or_else(|| TEXTS.iter().find(|t| t.0 == key).map_or(key, |t| t.1).to_string())
}
