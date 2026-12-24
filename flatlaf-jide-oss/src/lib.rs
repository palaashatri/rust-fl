//! JIDE Common Layer add-on for FlatLaf (port of `flatlaf-jide-oss`).
//!
//! Call [`install`] before setting up a look and feel.

use std::rc::Rc;
use std::sync::Arc;

use flatlaf::laf::addons::{register_addon, FlatDefaultsAddon};
use flatlaf::laf::client_properties as cp;
use flatlaf::{FlatLaf, UIDefaults, Value};

mod auto_completion;
mod borders;
mod button;
mod button_panel;
mod calculator;
mod check_box_list;
mod check_box_tree;
pub mod comparator;
mod context;
mod decorations;
pub mod dialog;
mod folder_chooser;
pub mod converter;
pub mod decimal;
pub mod grouper;
pub mod hints;
pub mod icons;
mod label;
mod layouts;
mod menu;
mod navigation;
mod overlay;
mod overview;
mod painter;
mod popup;
pub mod range;
mod range_slider;
mod resizable;
mod scroll_pane;
mod searchable;
mod searchable_bar;
mod side_pane;
pub mod spinner;
mod split_button;
mod split_pane;
mod styled_label;
mod styled_text;
pub mod support;
mod tabbed_pane;
mod text_components;
mod tristate_check_box;
pub mod ui_utils;
pub mod utils;
pub mod validation;

pub use auto_completion::{AutoCompletion, AutoCompletionComboBox};
pub use borders::{side, titled_border, IconBorder, PartialEtchedBorder, PartialGradientLineBorder, PartialLineBorder};
pub use button_panel::{button_names, ButtonEvent, ButtonPanel, ButtonType, SizeConstraint, KEEP_PREFERRED_WIDTH};
pub use button::{ButtonState, FlatJideButtonUI, JideButton};
pub use calculator::{Calculator, Operator, CHAR_BACKSPACE, CHAR_CLEAR, CHAR_NEGATIVE};
pub use check_box_list::{CheckBoxList, ALL_ENTRY};
pub use check_box_tree::{check_box_tree_cell_renderer, CheckBoxTree};
pub use context::{date_value, double_value, value_to_date, AnyNumber, AnyValue, Context, RegistrationEvent, Registry, TypeKey};
pub use decorations::{
    create_shadow, fill_gradient, Gripper, GripperUI, HeaderBox, MarqueePane, MeterProgressBar, MeterProgressBarUI, MeterStyle, PaintPanel, ScrollDirection, SeparatorType, TitledSeparator,
};
pub use folder_chooser::{folder_button, FolderChooser};
pub use label::{FlatJideLabelUI, JideLabel};
pub use layouts::{JideBorderLayout, JideBoxLayout, FIX, FLEXIBLE, VARY};
pub use menu::{popup_menu_with_visible_items, set_visible_menu_item_count, JideMenu, PopupAlignment};
pub use navigation::{Contour, NavigationHelper, OutlineMode};
pub use overlay::{overlay_icon, overlay_label, InfiniteProgressPanel, OverlayIcon, OverlayLocation, Overlayable};
pub use overview::{corner_scroller, ScrollPaneOverview};
pub use painter::{ButtonStyle, FlatJidePainter};
pub use popup::{popup_menu, JidePopup, MoveOperation};
pub use spinner::{DateSpinner, PointSpinner};
pub use range_slider::{FlatRangeSliderUI, RangeHandle, RangeSlider};
pub use resizable::{corner, make_window_resizable, resizable_panel, Resizable};
pub use scroll_pane::{JideScrollPane, SimpleScrollPane, COLUMN_FOOTER, HORIZONTAL_LEFT, HORIZONTAL_RIGHT, ROW_FOOTER, SUB_COLUMN_HEADER, SUB_UPPER_LEFT, SUB_UPPER_RIGHT, VERTICAL_BOTTOM, VERTICAL_TOP};
pub use searchable::{install_searchable, uninstall_searchable, Match, Position, SearchOptions, SearchTarget, Searchable, SearchableEvent, TableSearchable, TreeSearchable};
pub use searchable_bar::{SearchableBar, VisibleButtons};
pub use side_pane::{FlatSidePaneUI, SidePane, SidePaneEvent, SidePaneGroup, SidePaneItem};
pub use split_button::{FlatJideSplitButtonUI, JideSplitButton, SplitButtonGroup};
pub use split_pane::{DividerState, JideSplitPane};
pub use styled_label::{StyleRange, StyledLabel, StyledLabelUI};
pub use styled_text::{styled_list_renderer, styled_tool_tip, styled_tree_renderer, StyledLabelBuilder};
pub use support::{AnimationEvent, Animator, AutoScroll, AutoScrollDirection, DelayUndoManager, Flashable, Selectable, SelectionGroup, UndoableSupport};
pub use tabbed_pane::{CloseAction, FlatJideTabbedPaneUI, JideTabbedPane, TabEditingEvent, TabResizeMode};
pub use text_components::{AutoResizingTextArea, LabeledTextField, MultilineLabel, MultilineToggleButton};
pub use tristate_check_box::{TristateCheckBox, TristateState};

/// UI defaults for JIDE components (port of `FlatJideOssDefaultsAddon`).
pub struct FlatJideOssDefaultsAddon;

impl FlatDefaultsAddon for FlatJideOssDefaultsAddon {
    fn get_defaults(&self, laf_class: &str) -> Option<String> {
        match laf_class.rsplit('.').next()? {
            "FlatLaf" => Some(include_str!("../resources/FlatLaf.properties").to_string()),
            _ => None,
        }
    }

    fn after_defaults_loading(&self, _laf: &FlatLaf, defaults: &mut UIDefaults) {
        // TristateCheckBox
        defaults.put("TristateCheckBox.icon", Value::Null);
        defaults.put(
            "TristateCheckBox.setMixed.clientProperty",
            Value::List(Rc::new(vec![Value::str(cp::SELECTED_STATE), Value::str(cp::SELECTED_STATE_INDETERMINATE)])),
        );
        defaults.put("TristateCheckBox.clearMixed.clientProperty", Value::List(Rc::new(vec![Value::str(cp::SELECTED_STATE), Value::Null])));
    }

    fn priority(&self) -> i32 {
        11
    }
    fn id(&self) -> &str {
        "com.formdev.flatlaf.jideoss.FlatJideOssDefaultsAddon"
    }
}

/// Registers the add-on (replaces Java's `ServiceLoader` discovery) and the UI delegates.
pub fn install() {
    register_addon(Arc::new(FlatJideOssDefaultsAddon));
    fn reg(class: &str, f: flatlaf::ui::UIFactory) {
        flatlaf::ui::register_ui(&format!("com.formdev.flatlaf.jideoss.ui.{class}"), f);
    }
    reg("FlatJideButtonUI", |_| Rc::new(FlatJideButtonUI::new()));
    reg("FlatJideLabelUI", |_| Rc::new(FlatJideLabelUI::new()));
    reg("FlatJidePopupMenuUI", |_| Rc::new(flatlaf::ui::flat::menu::FlatPopupMenuUI::new()));
    reg("FlatJideSplitButtonUI", |_| Rc::new(FlatJideSplitButtonUI::new()));
    reg("FlatJideTabbedPaneUI", |_| Rc::new(FlatJideTabbedPaneUI::new()));
    reg("FlatRangeSliderUI", |_| Rc::new(FlatRangeSliderUI::new()));
}
