//! Icons can be painted without component (port of `TestFlatIconPaintingNullComponent`, for all icons).

mod common;

use flatlaf::defaults::value::InstanceParams;
use flatlaf::graphics::Image;
use flatlaf::{registry, Color};

const ICONS: &[&str] = &[
    "FlatCheckBoxIcon",
    "FlatRadioButtonIcon",
    "FlatCheckBoxMenuItemIcon",
    "FlatRadioButtonMenuItemIcon",
    "FlatMenuArrowIcon",
    "FlatMenuItemArrowIcon",
    "FlatHelpButtonIcon",
    "FlatCapsLockIcon",
    "FlatRevealIcon",
    "FlatAscendingSortIcon",
    "FlatDescendingSortIcon",
    "FlatOptionPaneErrorIcon",
    "FlatOptionPaneInformationIcon",
    "FlatOptionPaneQuestionIcon",
    "FlatOptionPaneWarningIcon",
    "FlatFileChooserDetailsViewIcon",
    "FlatFileChooserHomeFolderIcon",
    "FlatFileChooserListViewIcon",
    "FlatFileChooserNewFolderIcon",
    "FlatFileChooserUpFolderIcon",
    "FlatFileViewComputerIcon",
    "FlatFileViewDirectoryIcon",
    "FlatFileViewFileIcon",
    "FlatFileViewFloppyDriveIcon",
    "FlatFileViewHardDriveIcon",
    "FlatInternalFrameCloseIcon",
    "FlatInternalFrameIconifyIcon",
    "FlatInternalFrameMaximizeIcon",
    "FlatInternalFrameRestoreIcon",
    "FlatTabbedPaneCloseIcon",
    "FlatTreeClosedIcon",
    "FlatTreeCollapsedIcon",
    "FlatTreeExpandedIcon",
    "FlatTreeLeafIcon",
    "FlatTreeOpenIcon",
    "FlatWindowCloseIcon",
    "FlatWindowIconifyIcon",
    "FlatWindowMaximizeIcon",
    "FlatWindowRestoreIcon",
    "FlatSearchIcon",
    "FlatSearchWithHistoryIcon",
    "FlatClearIcon",
];

#[test]
fn paint_without_component() {
    let _lock = common::setup(false);
    for name in ICONS {
        let params = InstanceParams { class_name: format!("com.formdev.flatlaf.icons.{name}"), params: Vec::new(), resolved: Vec::new() };
        let icon = registry::create_instance(&params).as_icon().unwrap_or_else(|| panic!("{name}"));
        let image = Image::paint(64, 64, |g| {
            g.set_color(Color::WHITE);
            icon.paint_icon(None, g, 0, 0);
        });
        assert!(icon.icon_width() > 0 && icon.icon_height() > 0, "{name}");
        // some icons are only visible in a state of the component or use its foreground
        if !name.contains("MenuItem") && !name.contains("InternalFrame") && name != &"FlatTabbedPaneCloseIcon" {
            assert!(image.unwrap().pixmap().data().iter().any(|b| *b != 0), "{name}");
        }
    }
}
