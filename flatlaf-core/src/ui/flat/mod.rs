//! The Flat UI delegates (port of `com.formdev.flatlaf.ui.Flat*UI`).

pub mod arrow_button;
pub mod button;
pub mod color_chooser;
pub mod combo_box;
pub mod desktop;
pub mod file_chooser;
pub mod internal_frame;
pub mod label;
pub mod list;
pub mod menu;
pub mod option_pane;
pub mod progress_bar;
pub mod root_pane;
pub mod scroll_bar;
pub mod scroll_pane;
pub mod separator;
pub mod slider;
pub mod split_pane;
pub mod spinner;
pub mod tabbed_pane;
pub mod table;
pub mod table_header;
pub mod text;
pub mod title_pane;
pub mod tool_bar;
pub mod tooltip;
pub mod tree;
pub mod window_resizer;

use std::rc::Rc;

use super::{Component, ComponentUI};

/// Registers UI delegates by their Java class names.
pub(crate) fn register_classes() {
    fn reg(class: &str, f: super::UIFactory) {
        super::register_ui(&format!("com.formdev.flatlaf.ui.{}", class), f);
    }
    fn ui(u: impl ComponentUI) -> Rc<dyn ComponentUI> {
        Rc::new(u)
    }
    macro_rules! regs {
        ($($name:literal => $e:expr),* $(,)?) => { $(reg($name, |c: Component| { let f: fn(Component) -> _ = $e; ui(f(c)) });)* };
    }
    regs! {
        "FlatButtonUI" => |_| button::FlatButtonUI::new(),
        "FlatToggleButtonUI" => |_| button::FlatButtonUI::toggle(),
        "FlatRadioButtonUI" => |_| button::FlatRadioButtonUI::new("RadioButton"),
        "FlatCheckBoxUI" => |_| button::FlatRadioButtonUI::new("CheckBox"),
        "FlatLabelUI" => |_| label::FlatLabelUI::new(),
        "FlatPanelUI" => |_| label::FlatPanelUI::new(),
        "FlatScrollPaneUI" => |_| scroll_pane::FlatScrollPaneUI::new(),
        "FlatViewportUI" => |_| scroll_pane::FlatViewportUI,
        "FlatListUI" => |_| list::FlatListUI::new(),
        "FlatComboBoxUI" => |_| combo_box::FlatComboBoxUI::new(),
        "FlatTabbedPaneUI" => |_| tabbed_pane::FlatTabbedPaneUI::new(),
        "FlatTreeUI" => |_| tree::FlatTreeUI::new(),
        "FlatTableUI" => |_| table::FlatTableUI::new(),
        "FlatTableHeaderUI" => |_| table_header::FlatTableHeaderUI::new(),
        "FlatSplitPaneUI" => |_| split_pane::FlatSplitPaneUI::new(),
        "FlatSpinnerUI" => |_| spinner::FlatSpinnerUI::new(),
        "FlatMenuBarUI" => |_| menu::FlatMenuBarUI::new(),
        "FlatMenuUI" => |_| menu::FlatMenuItemUI::new("Menu"),
        "FlatMenuItemUI" => |_| menu::FlatMenuItemUI::new("MenuItem"),
        "FlatCheckBoxMenuItemUI" => |_| menu::FlatMenuItemUI::new("CheckBoxMenuItem"),
        "FlatRadioButtonMenuItemUI" => |_| menu::FlatMenuItemUI::new("RadioButtonMenuItem"),
        "FlatPopupMenuUI" => |_| menu::FlatPopupMenuUI::new(),
        "FlatToolTipUI" => |_| tooltip::FlatToolTipUI,
        "FlatScrollBarUI" => |_| scroll_bar::FlatScrollBarUI::new(),
        "FlatSliderUI" => |_| slider::FlatSliderUI::new(),
        "FlatProgressBarUI" => |_| progress_bar::FlatProgressBarUI::new(),
        "FlatTextFieldUI" => |_| text::FlatTextFieldUI::new("TextField"),
        "FlatPasswordFieldUI" => |_| text::FlatTextFieldUI::new("PasswordField"),
        "FlatFormattedTextFieldUI" => |_| text::FlatTextFieldUI::new("FormattedTextField"),
        "FlatTextAreaUI" => |_| text::FlatTextAreaUI::new("TextArea"),
        "FlatEditorPaneUI" => |_| text::FlatTextAreaUI::new("EditorPane"),
        "FlatTextPaneUI" => |_| text::FlatTextAreaUI::new("TextPane"),
        "FlatSeparatorUI" => |_| separator::FlatSeparatorUI::new("Separator"),
        "FlatPopupMenuSeparatorUI" => |_| separator::FlatSeparatorUI::new("PopupMenuSeparator"),
        "FlatOptionPaneUI" => |_| option_pane::FlatOptionPaneUI::new(),
        "FlatColorChooserUI" => |_| color_chooser::FlatColorChooserUI::new(),
        "FlatFileChooserUI" => |_| file_chooser::FlatFileChooserUI::new(),
        "FlatRootPaneUI" => |_| root_pane::FlatRootPaneUI::new(),
        "FlatInternalFrameUI" => |_| internal_frame::FlatInternalFrameUI::new(),
        "FlatDesktopPaneUI" => |_| desktop::FlatDesktopPaneUI::new(),
        "FlatDesktopIconUI" => |_| desktop::FlatDesktopIconUI::new(),
        "FlatToolBarUI" => |_| tool_bar::FlatToolBarUI::new(),
        "FlatToolBarSeparatorUI" => |_| separator::FlatToolBarSeparatorUI::new(),
    }
}
