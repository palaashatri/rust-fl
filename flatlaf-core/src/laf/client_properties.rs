//! Client property keys and values (port of `com.formdev.flatlaf.FlatClientProperties`).
//!
//! Client properties are used to customize individual components
//! (e.g. `button.put_client_property(BUTTON_TYPE, BUTTON_TYPE_ROUND_RECT)`).

/// Specifies type of button. `BUTTON_TYPE_SQUARE`,
pub const BUTTON_TYPE: &str = "JButton.buttonType";
/// Paint the button with square corners.
pub const BUTTON_TYPE_SQUARE: &str = "square";
/// Paint the button with round corners.
pub const BUTTON_TYPE_ROUND_RECT: &str = "roundRect";
/// Paint the toggle button in tab style.
pub const BUTTON_TYPE_TAB: &str = "tab";
/// Paint a help button (circle with question mark).
pub const BUTTON_TYPE_HELP: &str = "help";
/// Paint the button in toolbar style.
pub const BUTTON_TYPE_TOOLBAR_BUTTON: &str = "toolBarButton";
/// Paint the button without a border in the unfocused state.
pub const BUTTON_TYPE_BORDERLESS: &str = "borderless";
/// Specifies whether the button preferred size will be made square (quadratically).
pub const SQUARE_SIZE: &str = "JButton.squareSize";
/// Specifies selected state of a checkbox.
pub const SELECTED_STATE: &str = "JButton.selectedState";
/// Paint an indeterminate state on a checkbox.
pub const SELECTED_STATE_INDETERMINATE: &str = "indeterminate";
/// Specifies the style of a component as String in CSS syntax ("key1: value1; key2: value2; ...") or as `java.util.Map`&lt;String, Object&gt; with binary values.
pub const STYLE: &str = "FlatLaf.style";
/// Specifies the style class(es) of a component as String (single class or multiple classes separated by space characters) or as `String\[\]` or `java.util.List`&lt;String&gt; (multiple classes).
pub const STYLE_CLASS: &str = "FlatLaf.styleClass";
/// Specifies minimum width of a component. `javax.swing.JComboBox`, `javax.swing.JSpinner` and `javax.swing.text.JTextComponent`
pub const MINIMUM_WIDTH: &str = "JComponent.minimumWidth";
/// Specifies minimum height of a component.
pub const MINIMUM_HEIGHT: &str = "JComponent.minimumHeight";
/// Paint the component with round corners if set to `true`, or with square corners if set to `false`.
pub const COMPONENT_ROUND_RECT: &str = "JComponent.roundRect";
/// Specifies the outline color of the component border. `javax.swing.JFormattedTextField`, `javax.swing.JPasswordField`,
pub const OUTLINE: &str = "JComponent.outline";
/// Paint the component border in another color (usually reddish) to indicate an error.
pub const OUTLINE_ERROR: &str = "error";
/// Paint the component border in another color (usually yellowish) to indicate a warning.
pub const OUTLINE_WARNING: &str = "warning";
/// Paint the component border in another color (usually greenish) to indicate a success.
pub const OUTLINE_SUCCESS: &str = "success";
/// Specifies a callback that is invoked to check whether a component is permanent focus owner. Used to paint focus indicators.
pub const COMPONENT_FOCUS_OWNER: &str = "JComponent.focusOwner";
/// Specifies whether a component shown in a window title bar area should behave as caption (left-click allows moving window, right-click shows window system menu).
pub const COMPONENT_TITLE_BAR_CAPTION: &str = "JComponent.titleBarCaption";
/// Marks the panel as placeholder for the iconify/maximize/close buttons in fullWindowContent mode. See `FULL_WINDOW_CONTENT`.
pub const FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER: &str = "FlatLaf.fullWindowContent.buttonsPlaceholder";
/// Specifies the popup border corner radius if the component is shown in a popup or if the component is the owner of another component that is shown in a popup.
pub const POPUP_BORDER_CORNER_RADIUS: &str = "Popup.borderCornerRadius";
/// Specifies the popup rounded border width if the component is shown in a popup or if the component is the owner of another component that is shown in a popup.
pub const POPUP_ROUNDED_BORDER_WIDTH: &str = "Popup.roundedBorderWidth";
/// Specifies whether a drop shadow is painted if the component is shown in a popup or if the component is the owner of another component that is shown in a popup.
pub const POPUP_DROP_SHADOW_PAINTED: &str = "Popup.dropShadowPainted";
/// Specifies whether a heavy weight window should be used if the component is shown in a popup or if the component is the owner of another component that is shown in a popup.
pub const POPUP_FORCE_HEAVY_WEIGHT: &str = "Popup.forceHeavyWeight";
/// Specifies whether the progress bar has always the larger height even if no string is painted.
pub const PROGRESS_BAR_LARGE_HEIGHT: &str = "JProgressBar.largeHeight";
/// Specifies whether the progress bar is paint with square corners.
pub const PROGRESS_BAR_SQUARE: &str = "JProgressBar.square";
/// Specifies whether FlatLaf native window decorations should be used for `JFrame` or `JDialog`.
pub const USE_WINDOW_DECORATIONS: &str = "JRootPane.useWindowDecorations";
/// Specifies whether the menu bar is embedded into the window title pane if window decorations are enabled.
pub const MENU_BAR_EMBEDDED: &str = "JRootPane.menuBarEmbedded";
/// Specifies whether the content pane (and the glass pane) should be extended into the window title bar area
pub const FULL_WINDOW_CONTENT: &str = "FlatLaf.fullWindowContent";
/// Contains the current bounds of the iconify/maximize/close buttons (in root pane coordinates) if fullWindowContent mode is enabled.
pub const FULL_WINDOW_CONTENT_BUTTONS_BOUNDS: &str = "FlatLaf.fullWindowContent.buttonsBounds";
/// Specifies whether the window icon should be shown in the window title bar (requires enabled window decorations). Default is UI property `TitlePane.showIcon`.
pub const TITLE_BAR_SHOW_ICON: &str = "JRootPane.titleBarShowIcon";
/// Specifies whether the window title should be shown in the window title bar (requires enabled window decorations). Default is `true`.
pub const TITLE_BAR_SHOW_TITLE: &str = "JRootPane.titleBarShowTitle";
/// Specifies whether the "iconify" button should be shown in the window title bar (requires enabled window decorations). Default is `true`.
pub const TITLE_BAR_SHOW_ICONIFFY: &str = "JRootPane.titleBarShowIconify";
/// Specifies whether the "maximize/restore" button should be shown in the window title bar (requires enabled window decorations). Default is `true`.
pub const TITLE_BAR_SHOW_MAXIMIZE: &str = "JRootPane.titleBarShowMaximize";
/// Specifies whether the "close" button should be shown in the window title bar (requires enabled window decorations). Default is `true`.
pub const TITLE_BAR_SHOW_CLOSE: &str = "JRootPane.titleBarShowClose";
/// Background color of window title bar (requires enabled window decorations). (requires Windows 10/11)
pub const TITLE_BAR_BACKGROUND: &str = "JRootPane.titleBarBackground";
/// Foreground color of window title bar (requires enabled window decorations). (requires Windows 10/11)
pub const TITLE_BAR_FOREGROUND: &str = "JRootPane.titleBarForeground";
/// Specifies the preferred height of title bar (requires enabled window decorations). (requires Windows 10/11)
pub const TITLE_BAR_HEIGHT: &str = "JRootPane.titleBarHeight";
/// Specifies whether the glass pane should have full height and overlap the title bar, if FlatLaf window decorations are enabled. Default is `false`.
pub const GLASS_PANE_FULL_HEIGHT: &str = "JRootPane.glassPaneFullHeight";
/// Specifies the style of the window title bar. Besides the default title bar style, you can use a Utility-style title bar,
pub const WINDOW_STYLE: &str = "Window.style";
/// The window has Utility-style title bar, which is smaller than default title bar. This is the same as using `Window#setType`( `Window.Type#UTILITY` ).
pub const WINDOW_STYLE_SMALL: &str = "small";
/// Specifies whether the decrease/increase arrow buttons of a scrollbar are shown.
pub const SCROLL_BAR_SHOW_BUTTONS: &str = "JScrollBar.showButtons";
/// Specifies whether the scroll pane uses smooth scrolling.
pub const SCROLL_PANE_SMOOTH_SCROLLING: &str = "JScrollPane.smoothScrolling";
/// Specifies what side of the spilt pane is allowed to expand via one-touch expanding arrow buttons.
pub const SPLIT_PANE_EXPANDABLE_SIDE: &str = "JSplitPane.expandableSide";
/// Allow expanding only left/top side of the split pane.
pub const SPLIT_PANE_EXPANDABLE_SIDE_LEFT: &str = "left";
/// Allow expanding only right/bottom side of the split pane.
pub const SPLIT_PANE_EXPANDABLE_SIDE_RIGHT: &str = "right";
/// Specifies type of the selected tab. `TABBED_PANE_TAB_TYPE_UNDERLINED` or
pub const TABBED_PANE_TAB_TYPE: &str = "JTabbedPane.tabType";
/// Paint the selected tab underlined.
pub const TABBED_PANE_TAB_TYPE_UNDERLINED: &str = "underlined";
/// Paint the selected tab as card.
pub const TABBED_PANE_TAB_TYPE_CARD: &str = "card";
/// Specifies whether separators are shown between tabs.
pub const TABBED_PANE_SHOW_TAB_SEPARATORS: &str = "JTabbedPane.showTabSeparators";
/// Specifies whether the separator between tabs area and content area should be shown.
pub const TABBED_PANE_SHOW_CONTENT_SEPARATOR: &str = "JTabbedPane.showContentSeparator";
/// Specifies whether a full border is painted around a tabbed pane.
pub const TABBED_PANE_HAS_FULL_BORDER: &str = "JTabbedPane.hasFullBorder";
/// Specifies whether the tab area should be hidden if it contains only one tab.
pub const TABBED_PANE_HIDE_TAB_AREA_WITH_ONE_TAB: &str = "JTabbedPane.hideTabAreaWithOneTab";
/// Specifies the minimum width of a tab. or tab content components (see `javax.swing.JTabbedPane#setComponentAt(int, java.awt.Component)`)
pub const TABBED_PANE_MINIMUM_TAB_WIDTH: &str = "JTabbedPane.minimumTabWidth";
/// Specifies the maximum width of a tab. Applied only if tab does not have a custom tab component
pub const TABBED_PANE_MAXIMUM_TAB_WIDTH: &str = "JTabbedPane.maximumTabWidth";
/// Specifies the minimum height of a tab.
pub const TABBED_PANE_TAB_HEIGHT: &str = "JTabbedPane.tabHeight";
/// Specifies the insets of a tab. or tab content components (see `javax.swing.JTabbedPane#setComponentAt(int, java.awt.Component)`)
pub const TABBED_PANE_TAB_INSETS: &str = "JTabbedPane.tabInsets";
/// Specifies the insets of the tab area.
pub const TABBED_PANE_TAB_AREA_INSETS: &str = "JTabbedPane.tabAreaInsets";
/// Specifies whether tabs are closable. If set to `true` on a tabbed pane component, all tabs in that tabbed pane are closable.
pub const TABBED_PANE_TAB_CLOSABLE: &str = "JTabbedPane.tabClosable";
/// Specifies the tooltip text used for tab close buttons. or tab content components (see `javax.swing.JTabbedPane#setComponentAt(int, java.awt.Component)`)
pub const TABBED_PANE_TAB_CLOSE_TOOLTIPTEXT: &str = "JTabbedPane.tabCloseToolTipText";
/// Specifies the callback that is invoked when a tab close button is clicked. The callback is responsible for closing the tab.
pub const TABBED_PANE_TAB_CLOSE_CALLBACK: &str = "JTabbedPane.tabCloseCallback";
/// Specifies the display policy for the "more tabs" button, which shows a popup menu with the (partly) hidden tabs.
pub const TABBED_PANE_TABS_POPUP_POLICY: &str = "JTabbedPane.tabsPopupPolicy";
/// Specifies the display policy for the forward/backward scroll arrow buttons. `TABBED_PANE_POLICY_NEVER`,
pub const TABBED_PANE_SCROLL_BUTTONS_POLICY: &str = "JTabbedPane.scrollButtonsPolicy";
/// Display never.
pub const TABBED_PANE_POLICY_NEVER: &str = "never";
/// Display only when needed. If used for `TABBED_PANE_SCROLL_BUTTONS_POLICY`, both scroll arrow buttons
pub const TABBED_PANE_POLICY_AS_NEEDED: &str = "asNeeded";
/// Display single button only when needed. If scroll button placement is trailing, then this option is ignored
pub const TABBED_PANE_POLICY_AS_NEEDED_SINGLE: &str = "asNeededSingle";
/// Specifies the placement of the forward/backward scroll arrow buttons. `TABBED_PANE_PLACEMENT_BOTH` or
pub const TABBED_PANE_SCROLL_BUTTONS_PLACEMENT: &str = "JTabbedPane.scrollButtonsPlacement";
/// The forward/backward scroll arrow buttons are placed on both sides of the tab area. The backward scroll button at the left/top side.
pub const TABBED_PANE_PLACEMENT_BOTH: &str = "both";
/// The forward/backward scroll arrow buttons are placed on the trailing side of the tab area.
pub const TABBED_PANE_PLACEMENT_TRAILING: &str = "trailing";
/// Specifies the alignment of the tab area. `SwingConstants#LEADING` (default),
pub const TABBED_PANE_TAB_AREA_ALIGNMENT: &str = "JTabbedPane.tabAreaAlignment";
/// Specifies the horizontal alignment of the tab title and icon. or tab content components (see `javax.swing.JTabbedPane#setComponentAt(int, java.awt.Component)`)
pub const TABBED_PANE_TAB_ALIGNMENT: &str = "JTabbedPane.tabAlignment";
/// Align to the leading edge.
pub const TABBED_PANE_ALIGN_LEADING: &str = "leading";
/// Align to the trailing edge.
pub const TABBED_PANE_ALIGN_TRAILING: &str = "trailing";
/// Align to center.
pub const TABBED_PANE_ALIGN_CENTER: &str = "center";
/// Stretch to fill all available space.
pub const TABBED_PANE_ALIGN_FILL: &str = "fill";
/// Specifies how the tabs should be sized. `TABBED_PANE_TAB_WIDTH_MODE_PREFERRED` (default),
pub const TABBED_PANE_TAB_WIDTH_MODE: &str = "JTabbedPane.tabWidthMode";
/// Tab width is adjusted to tab icon and title.
pub const TABBED_PANE_TAB_WIDTH_MODE_PREFERRED: &str = "preferred";
/// All tabs in a tabbed pane has same width.
pub const TABBED_PANE_TAB_WIDTH_MODE_EQUAL: &str = "equal";
/// Unselected tabs are smaller because they show only the tab icon, but no tab title. Selected tabs show both.
pub const TABBED_PANE_TAB_WIDTH_MODE_COMPACT: &str = "compact";
/// All tabs are smaller because they show only the tab icon, but no tab title.
pub const TABBED_PANE_TAB_WIDTH_MODE_ICON_ONLY: &str = "iconOnly";
/// Specifies the tab icon placement (relative to tab title). `SwingConstants#LEADING` (default),
pub const TABBED_PANE_TAB_ICON_PLACEMENT: &str = "JTabbedPane.tabIconPlacement";
/// Specifies the rotation of the tabs (title, icon, etc.). `SwingConstants#LEFT`,
pub const TABBED_PANE_TAB_ROTATION: &str = "JTabbedPane.tabRotation";
/// Tabs are not rotated.
pub const TABBED_PANE_TAB_ROTATION_NONE: &str = "none";
/// Tabs are rotated depending on tab placement. For top and bottom tab placement, the tabs are not rotated.
pub const TABBED_PANE_TAB_ROTATION_AUTO: &str = "auto";
/// Tabs are rotated counter-clockwise.
pub const TABBED_PANE_TAB_ROTATION_LEFT: &str = "left";
/// Tabs are rotated clockwise.
pub const TABBED_PANE_TAB_ROTATION_RIGHT: &str = "right";
/// Specifies a component that will be placed at the leading edge of the tabs area. For top and bottom tab placement, the laid out component size will be
pub const TABBED_PANE_LEADING_COMPONENT: &str = "JTabbedPane.leadingComponent";
/// Specifies a component that will be placed at the trailing edge of the tabs area. For top and bottom tab placement, the laid out component size will be
pub const TABBED_PANE_TRAILING_COMPONENT: &str = "JTabbedPane.trailingComponent";
/// Specifies whether all text is selected when the text component gains focus. `javax.swing.JComboBox` (since 3.6) and `javax.swing.JSpinner` (since 3.6)
pub const SELECT_ALL_ON_FOCUS_POLICY: &str = "JTextField.selectAllOnFocusPolicy";
/// Never select all text when the text component gains focus.
pub const SELECT_ALL_ON_FOCUS_POLICY_NEVER: &str = "never";
/// Select all text when the text component gains focus for the first time and selection was not modified (is at end of text).
pub const SELECT_ALL_ON_FOCUS_POLICY_ONCE: &str = "once";
/// Always select all text when the text component gains focus.
pub const SELECT_ALL_ON_FOCUS_POLICY_ALWAYS: &str = "always";
/// Specifies whether all text is selected when when clicking with the mouse into the text field (and if "select all on focus" policy is enabled).
pub const SELECT_ALL_ON_MOUSE_CLICK: &str = "JTextField.selectAllOnMouseClick";
/// Placeholder text that is only painted if the text field is empty.
pub const PLACEHOLDER_TEXT: &str = "JTextField.placeholderText";
/// Specifies the padding of the text. This changes the location and size of the text view within the component bounds,
pub const TEXT_FIELD_PADDING: &str = "JTextField.padding";
/// Specifies an icon that will be placed at the leading edge of the text field.
pub const TEXT_FIELD_LEADING_ICON: &str = "JTextField.leadingIcon";
/// Specifies an icon that will be placed at the trailing edge of the text field.
pub const TEXT_FIELD_TRAILING_ICON: &str = "JTextField.trailingIcon";
/// Specifies a component that will be placed at the leading edge of the text field. The component will be positioned inside and aligned to the visible text field border.
pub const TEXT_FIELD_LEADING_COMPONENT: &str = "JTextField.leadingComponent";
/// Specifies a component that will be placed at the trailing edge of the text field. See `TEXT_FIELD_LEADING_COMPONENT` for details.
pub const TEXT_FIELD_TRAILING_COMPONENT: &str = "JTextField.trailingComponent";
/// Specifies whether a "clear" (or "cancel") button is shown on the trailing side if the text field is not empty, editable and enabled. Default is `false`.
pub const TEXT_FIELD_SHOW_CLEAR_BUTTON: &str = "JTextField.showClearButton";
/// Specifies the callback that is invoked when a "clear" (or "cancel") button is clicked. If a callback is specified than it is responsible for clearing the text field.
pub const TEXT_FIELD_CLEAR_CALLBACK: &str = "JTextField.clearCallback";
/// Placement of underline if toggle button type is `BUTTON_TYPE_TAB` `SwingConstants#BOTTOM` (default),
pub const TAB_BUTTON_UNDERLINE_PLACEMENT: &str = "JToggleButton.tab.underlinePlacement";
/// Thickness of underline if toggle button type is `BUTTON_TYPE_TAB`.
pub const TAB_BUTTON_UNDERLINE_HEIGHT: &str = "JToggleButton.tab.underlineHeight";
/// Color of underline if toggle button type is `BUTTON_TYPE_TAB`.
pub const TAB_BUTTON_UNDERLINE_COLOR: &str = "JToggleButton.tab.underlineColor";
/// Background color if selected and toggle button type is `BUTTON_TYPE_TAB`.
pub const TAB_BUTTON_SELECTED_BACKGROUND: &str = "JToggleButton.tab.selectedBackground";
/// Specifies whether tree shows a wide selection. Default is `true`.
pub const TREE_WIDE_SELECTION: &str = "JTree.wideSelection";
/// Specifies whether tree uses a wide cell renderer. Default is `false`.
pub const TREE_WIDE_CELL_RENDERER: &str = "JTree.wideCellRenderer";
/// Specifies whether tree item selection is painted. Default is `true`. If set to `false`, then the tree cell renderer is responsible for painting selection.
pub const TREE_PAINT_SELECTION: &str = "JTree.paintSelection";
/// Specifies the spacing around the macOS window close/minimize/zoom buttons. Used only if full window content
pub const MACOS_WINDOW_BUTTONS_SPACING: &str = "FlatLaf.macOS.windowButtonsSpacing";
/// Add medium spacing around the macOS window close/minimize/zoom buttons.
pub const MACOS_WINDOW_BUTTONS_SPACING_MEDIUM: &str = "medium";
/// Add large spacing around the macOS window close/minimize/zoom buttons. (requires macOS 11+; "medium" is used on older systems)
pub const MACOS_WINDOW_BUTTONS_SPACING_LARGE: &str = "large";

/// **macOS**: lets the content fill the area of the title bar (client property of root panes; [`bool`]).
pub const APPLE_FULL_WINDOW_CONTENT: &str = "apple.awt.fullWindowContent";
/// **macOS**: does not paint the background of the title bar (client property of root panes; [`bool`]).
pub const APPLE_TRANSPARENT_TITLE_BAR: &str = "apple.awt.transparentTitleBar";
/// **macOS**: whether the title is shown in the title bar (client property of root panes; [`bool`]).
pub const APPLE_WINDOW_TITLE_VISIBLE: &str = "apple.awt.windowTitleVisible";
