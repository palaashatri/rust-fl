//! Names of the actions of all components (`SwingUtilities.getUIActionMap()`). They are used as values in the
//! [input maps](super::input_maps) and can be performed with
//! [`Component::perform_action`](crate::ui::component::Component::perform_action).

use crate::ui::component::Kind;

const BUTTON: &[&str] = &[
    "pressed", "released",
];
const COMBO_BOX: &[&str] = &[
    "endPassThrough", "enterPressed", "hidePopup", "homePassThrough", "pageDownPassThrough", "pageUpPassThrough", "selectNext", "selectNext2",
    "selectPrevious", "selectPrevious2", "spacePopup", "togglePopup",
];
const DESKTOP_PANE: &[&str] = &[
    "close", "down", "escape", "left", "maximize", "minimize", "move", "navigateNext", "navigatePrevious", "resize", "restore", "right",
    "selectNextFrame", "selectPreviousFrame", "shrinkDown", "shrinkLeft", "shrinkRight", "shrinkUp", "up",
];
/// Actions of all text components (`DefaultEditorKit`).
const EDITOR: &[&str] = &[
    "beep", "caret-backward", "caret-begin", "caret-begin-line", "caret-begin-paragraph", "caret-begin-word", "caret-down", "caret-end",
    "caret-end-line", "caret-end-paragraph", "caret-end-word", "caret-forward", "caret-next-word", "caret-previous-word", "caret-up", "copy",
    "copy-to-clipboard", "cut", "cut-to-clipboard", "default-typed", "delete-next", "delete-next-word", "delete-previous", "delete-previous-word",
    "dump-model", "insert-break", "insert-content", "insert-tab", "page-down", "page-up", "paste", "paste-from-clipboard", "requestFocus",
    "select-all", "select-line", "select-paragraph", "select-word", "selection-backward", "selection-begin", "selection-begin-line",
    "selection-begin-paragraph", "selection-begin-word", "selection-down", "selection-end", "selection-end-line", "selection-end-paragraph",
    "selection-end-word", "selection-forward", "selection-next-word", "selection-page-down", "selection-page-left", "selection-page-right",
    "selection-page-up", "selection-previous-word", "selection-up", "set-read-only", "set-writable", "toggle-componentOrientation", "unselect",
];
const FILE_CHOOSER: &[&str] = &[
    "Go Up", "New Folder", "approveSelection", "cancelSelection", "editFileName", "refresh", "viewTypeDetails", "viewTypeList",
];
const LIST: &[&str] = &[
    "addToSelection", "clearSelection", "copy", "cut", "extendTo", "moveSelectionTo", "paste", "scrollDown", "scrollDownChangeLead",
    "scrollDownExtendSelection", "scrollUp", "scrollUpChangeLead", "scrollUpExtendSelection", "selectAll", "selectFirstRow",
    "selectFirstRowChangeLead", "selectFirstRowExtendSelection", "selectLastRow", "selectLastRowChangeLead", "selectLastRowExtendSelection",
    "selectNextColumn", "selectNextColumnChangeLead", "selectNextColumnExtendSelection", "selectNextRow", "selectNextRowChangeLead",
    "selectNextRowExtendSelection", "selectPreviousColumn", "selectPreviousColumnChangeLead", "selectPreviousColumnExtendSelection",
    "selectPreviousRow", "selectPreviousRowChangeLead", "selectPreviousRowExtendSelection", "toggleAndAnchor",
];
const SCROLL_BAR: &[&str] = &[
    "maxScroll", "minScroll", "negativeBlockIncrement", "negativeUnitIncrement", "positiveBlockIncrement", "positiveUnitIncrement",
];
const SCROLL_PANE: &[&str] = &[
    "scrollDown", "scrollEnd", "scrollHome", "scrollLeft", "scrollRight", "scrollUp", "unitScrollDown", "unitScrollLeft", "unitScrollRight",
    "unitScrollUp",
];
const SPLIT_PANE: &[&str] = &[
    "focusOutBackward", "focusOutForward", "negativeIncrement", "positiveIncrement", "selectMax", "selectMin", "startResize", "toggleFocus",
];
const TABBED_PANE: &[&str] = &[
    "navigateDown", "navigateLeft", "navigateNext", "navigatePageDown", "navigatePageUp", "navigatePrevious", "navigateRight", "navigateUp",
    "requestFocus", "requestFocusForVisibleComponent", "scrollTabsBackwardAction", "scrollTabsForwardAction", "selectTabWithFocus",
    "setSelectedIndex",
];
const TABLE: &[&str] = &[
    "addToSelection", "cancel", "clearSelection", "copy", "cut", "extendTo", "focusHeader", "moveSelectionTo", "paste", "scrollDownChangeSelection",
    "scrollDownExtendSelection", "scrollLeftChangeSelection", "scrollLeftExtendSelection", "scrollRightChangeSelection", "scrollRightExtendSelection",
    "scrollUpChangeSelection", "scrollUpExtendSelection", "selectAll", "selectFirstColumn", "selectFirstColumnExtendSelection", "selectFirstRow",
    "selectFirstRowExtendSelection", "selectLastColumn", "selectLastColumnExtendSelection", "selectLastRow", "selectLastRowExtendSelection",
    "selectNextColumn", "selectNextColumnCell", "selectNextColumnChangeLead", "selectNextColumnExtendSelection", "selectNextRow", "selectNextRowCell",
    "selectNextRowChangeLead", "selectNextRowExtendSelection", "selectPreviousColumn", "selectPreviousColumnCell", "selectPreviousColumnChangeLead",
    "selectPreviousColumnExtendSelection", "selectPreviousRow", "selectPreviousRowCell", "selectPreviousRowChangeLead",
    "selectPreviousRowExtendSelection", "startEditing", "toggleAndAnchor",
];
const TABLE_HEADER: &[&str] = &[
    "focusTable", "moveColumnLeft", "moveColumnRight", "resizeLeft", "resizeRight", "selectColumnToLeft", "selectColumnToRight", "toggleSortOrder",
];
const TREE: &[&str] = &[
    "addToSelection", "cancel", "clearSelection", "collapse", "copy", "cut", "expand", "extendTo", "moveSelectionTo", "moveSelectionToParent",
    "paste", "scrollDownChangeLead", "scrollDownChangeSelection", "scrollDownExtendSelection", "scrollLeft", "scrollLeftChangeLead",
    "scrollLeftExtendSelection", "scrollRight", "scrollRightChangeLead", "scrollRightExtendSelection", "scrollUpChangeLead",
    "scrollUpChangeSelection", "scrollUpExtendSelection", "selectAll", "selectChild", "selectChildChangeLead", "selectFirst", "selectFirstChangeLead",
    "selectFirstExtendSelection", "selectLast", "selectLastChangeLead", "selectLastExtendSelection", "selectNext", "selectNextChangeLead",
    "selectNextExtendSelection", "selectParent", "selectParentChangeLead", "selectPrevious", "selectPreviousChangeLead",
    "selectPreviousExtendSelection", "startEditing", "toggle", "toggleAndAnchor",
];
/// Additional actions of text panes (`StyledEditorKit`).
const STYLED_EDITOR: &[&str] = &[
    "center-justify", "font-bold", "font-family-Monospaced", "font-family-SansSerif", "font-family-Serif", "font-italic", "font-size-10",
    "font-size-12", "font-size-14", "font-size-16", "font-size-18", "font-size-24", "font-size-36", "font-size-48", "font-size-8", "font-underline",
    "left-justify", "right-justify",
];
/// Actions that play sounds. FlatLaf does not specify sounds, so these actions do nothing.
const AUDIO: &[&str] = &[
    "CheckBoxMenuItem.commandSound", "InternalFrame.closeSound", "InternalFrame.maximizeSound", "InternalFrame.minimizeSound",
    "InternalFrame.restoreDownSound", "InternalFrame.restoreUpSound", "MenuItem.commandSound", "OptionPane.errorSound", "OptionPane.informationSound",
    "OptionPane.questionSound", "OptionPane.warningSound", "PopupMenu.popupSound", "RadioButtonMenuItem.commandSound",
];

/// Actions that play sounds (`AuditoryCues`), which are available for some components.
pub fn audio_action_names(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Menu | Kind::MenuItem | Kind::CheckBoxMenuItem | Kind::RadioButtonMenuItem | Kind::InternalFrame | Kind::OptionPane => AUDIO,
        _ => &[],
    }
}

/// Sorted names of all actions of a component.
pub fn action_names(kind: Kind) -> Vec<&'static str> {
    let (names, more): (&[&str], &[&str]) = match kind {
        Kind::Button | Kind::ToggleButton | Kind::CheckBox | Kind::RadioButton => (BUTTON, &[]),
        Kind::MenuItem | Kind::CheckBoxMenuItem | Kind::RadioButtonMenuItem => (&["doClick"], &[]),
        Kind::Menu => (&["doClick", "selectMenu"], &[]),
        Kind::MenuBar => (&["takeFocus"], &[]),
        Kind::ComboBox => (COMBO_BOX, &[]),
        Kind::DesktopPane => (DESKTOP_PANE, &[]),
        Kind::EditorPane => (EDITOR, &[]),
        Kind::TextArea => (EDITOR, &[]),
        Kind::TextField | Kind::PasswordField => (EDITOR, &["notify-field-accept"]),
        Kind::FormattedTextField => (EDITOR, &["notify-field-accept", "reset-field-edit"]),
        Kind::TextPane => (EDITOR, STYLED_EDITOR),
        Kind::FileChooser => (FILE_CHOOSER, &[]),
        Kind::InternalFrame => (&["showSystemMenu"], &[]),
        Kind::List => (LIST, &[]),
        Kind::OptionPane => (&["close"], &[]),
        Kind::RootPane => (&["postPopup", "press", "release"], &[]),
        Kind::ScrollBar | Kind::Slider => (SCROLL_BAR, &[]),
        Kind::ScrollPane => (SCROLL_PANE, &[]),
        Kind::Spinner => (&["decrement", "increment"], &[]),
        Kind::SplitPane => (SPLIT_PANE, &[]),
        Kind::TabbedPane => (TABBED_PANE, &[]),
        Kind::Table => (TABLE, &[]),
        Kind::TableHeader => (TABLE_HEADER, &[]),
        Kind::ToolBar => (&["navigateDown", "navigateLeft", "navigateRight", "navigateUp"], &[]),
        Kind::Tree => (TREE, &[]),
        _ => (&[], &[]),
    };
    let mut v = [names, more, audio_action_names(kind)].concat();
    v.sort_unstable();
    v
}
