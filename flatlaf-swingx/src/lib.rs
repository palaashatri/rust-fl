//! SwingX add-on for FlatLaf (port of `flatlaf-swingx`).
//!
//! Contains the components of [SwingX](https://github.com/ebourg/swingx) that are
//! supported by FlatLaf, and their UI delegates.
//!
//! Call [`install`] before setting up a look and feel.

use std::sync::Arc;

use flatlaf::laf::addons::{register_addon, FlatDefaultsAddon};

pub mod action;
pub mod auth;
pub mod autocomplete;
pub mod blend;
pub mod borders;
mod busy_label;
mod calendar;
pub mod calendar_utils;
mod collapsible;
mod column;
mod column_control;
pub mod combobox;
mod date_picker;
mod date_selection;
mod dialog;
mod combo_box;
mod editor_pane;
pub mod eye_dropper;
mod frame;
mod html_document;
pub mod number_format;
pub mod effects;
pub mod error_pane;
pub mod login_pane;
pub mod error;
pub mod filters;
mod find;
pub mod geom;
mod header;
pub mod graph;
pub mod highlighter;
mod hyperlink;
pub mod icons;
pub mod image_filters;
mod layout;
mod link;
mod list;
mod month_view;
mod multi_split;
pub mod image_view;
pub mod multi_thumb;
pub mod gradient;
pub mod paint_utils;
mod paintable;
pub mod painter;
mod prompt;
pub mod renderer;
mod rollover;
pub mod search;
mod search_field;
mod separator;
mod status_bar;
mod strings;
mod table;
mod task_pane;
pub mod table_utilities;
mod tip_of_the_day;
mod titled_panel;
mod tree;
mod tree_table;
mod util;
pub mod utilities;

pub use busy_label::{Direction, FlatBusyLabelUI, FlatBusyLabelUIStyle, JXBusyLabel};
pub use calendar::{format_date, parse_date, today};
pub use chrono::{NaiveDate, Weekday};
pub use collapsible::{CollapseDirection, JXCollapsiblePane};
pub use column::{default_column_width, set_default_column_factory, ColumnFactory, TableColumnExt};
pub use column_control::set_column_control_visible;
pub use date_picker::{date_cell, date_cell_renderer, DatePickerCellEditor, FlatDatePickerUI, FlatDatePickerUIStyle, JXDatePicker};
pub use date_selection::{DateSelectionEvent, DateSelectionKind, DateSelectionModel};
pub use dialog::{set_close_action, set_execute_action, set_execute_enabled, JXDialog};
pub use find::{
    close_find_bar, install_searchable, is_use_find_bar, set_use_find_bar, show_find_bar, show_find_dialog, show_find_input, JXFindBar, JXFindPanel, JXSearchPanel,
};
pub use header::{FlatHeaderUI, IconPosition, JXHeader};
pub use hyperlink::{FlatHyperlinkUI, FlatHyperlinkUIStyle, JXHyperlink};
pub use layout::{HorizontalLayout, StackLayout, VerticalLayout, WrapLayout};
pub use link::{HyperlinkAction, LinkModel};
pub use list::JXList;
pub use month_view::{FlatMonthViewUI, FlatMonthViewUIStyle, JXMonthView, SelectionMode};
pub use gradient::{gradient_to_string, CycleMethod, GradientParts, GradientPreviewPanel, JXGradientChooser};
pub use multi_thumb::{JXMultiThumbSlider, MultiThumbModel, Thumb, ThumbDataEvent, ThumbEvent};
pub use error_pane::JXErrorPane;
pub use login_pane::{JXLoginPane, LoginStatus, SaveMode};
pub use combo_box::JXComboBox;
pub use editor_pane::JXEditorPane;
pub use eye_dropper::eye_dropper_panel;
pub use frame::{JXFrame, JXRootPane, StartPosition};
pub use number_format::{NumberType, StrictNumberFormatter};
pub use graph::{GraphView, JXGraph};
pub use image_view::JXImageView;
pub use multi_split::{default_model, DividerPainter, JXMultiSplitPane, MinimumSizeMode, MultiSplitLayout, NodeKind, SplitNode};
pub use paintable::{
    background_painter, foreground_painter, is_paint_border_insets, set_background_painter, set_foreground_painter, set_paint_border_insets, JXButton, JXLabel, JXPanel, ScrollableSizeHint, TextAlignment,
};
pub use prompt::{
    add_buddy, add_buddy_gap, buddies, buddy_button, is_buddy, outer_margin, prompt, remove_all_buddies, remove_buddy, set_buddies, set_outer_margin, set_prompt, update_prompt, BuddyPosition,
    FocusBehavior, JXFormattedTextField, JXTextArea, JXTextField, Prompt,
};
pub use search_field::{JXSearchField, LayoutStyle, SearchMode};
pub use separator::{JXColorSelectionButton, JXRadioGroup, JXTitledSeparator};
pub use status_bar::{Constraint, JXStatusBar};
pub use table::JXTable;
pub use task_pane::{task_pane_container, FlatTaskPaneUI, FlatTaskPaneUIStyle, JXTaskPane};
pub use tip_of_the_day::{load_tips, FlatTipOfTheDayUI, FlatTipOfTheDayUIStyle, JXTipOfTheDay, Tip, TipContent};
pub use titled_panel::{FlatTitledPanelUI, FlatTitledPanelUIStyle, JXTitledPanel};
pub use tree::{default_tree_renderer, JXTree};
pub use tree_table::{DefaultTreeTableModel, FileSystemModel, JXTreeTable, TreeTableModel};

/// UI defaults for SwingX components (port of `FlatSwingXDefaultsAddon`).
pub struct FlatSwingXDefaultsAddon;

impl FlatDefaultsAddon for FlatSwingXDefaultsAddon {
    fn get_defaults(&self, laf_class: &str) -> Option<String> {
        match laf_class.rsplit('.').next()? {
            "FlatLaf" => Some(include_str!("../resources/FlatLaf.properties").to_string()),
            "FlatLightLaf" => Some(include_str!("../resources/FlatLightLaf.properties").to_string()),
            "FlatDarkLaf" => Some(include_str!("../resources/FlatDarkLaf.properties").to_string()),
            _ => None,
        }
    }
    fn priority(&self) -> i32 {
        10
    }
    fn id(&self) -> &str {
        "com.formdev.flatlaf.swingx.FlatSwingXDefaultsAddon"
    }
}

/// Registers the add-on (replaces Java's `ServiceLoader` discovery) and the UI delegates.
pub fn install() {
    register_addon(Arc::new(FlatSwingXDefaultsAddon));
    icons::register_classes();
    date_picker::register_classes();
    fn reg(class: &str, f: flatlaf::ui::UIFactory) {
        flatlaf::ui::register_ui(&format!("com.formdev.flatlaf.swingx.ui.{class}"), f);
    }
    reg("FlatBusyLabelUI", |_| std::rc::Rc::new(FlatBusyLabelUI::new()));
    reg("FlatDatePickerUI", |_| std::rc::Rc::new(FlatDatePickerUI::new()));
    reg("FlatHeaderUI", |_| std::rc::Rc::new(FlatHeaderUI));
    reg("FlatHyperlinkUI", |_| std::rc::Rc::new(FlatHyperlinkUI::new()));
    reg("FlatMonthViewUI", |_| std::rc::Rc::new(FlatMonthViewUI::new()));
    reg("FlatTaskPaneUI", |_| std::rc::Rc::new(FlatTaskPaneUI::new()));
    reg("FlatTipOfTheDayUI", |_| std::rc::Rc::new(FlatTipOfTheDayUI::new()));
    reg("FlatTitledPanelUI", |_| std::rc::Rc::new(FlatTitledPanelUI::new()));
}
