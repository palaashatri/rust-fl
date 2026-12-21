//! The Flat UI delegates (port of `com.formdev.flatlaf.ui.Flat*UI`).

pub mod button;
pub mod label;
pub mod menu;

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
    }
}
