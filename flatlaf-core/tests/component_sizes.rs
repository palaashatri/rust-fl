//! Components that are expected to have the same size (port of `TestFlatComponentSizes`
//! and `TestFlatComponentSizesWithFocus`).

mod common;

use std::rc::Rc;

use common::FACTORS;
use flatlaf::swing::{combo, list::ListCellRenderer};
use flatlaf::ui::border::{Border, LineBorder};
use flatlaf::ui::{Component, Kind};
use flatlaf::util::geom::Insets;
use flatlaf::util::ui_scale::scale;
use flatlaf::Color;

fn sizes(with_focus: bool) {
    let _lock = common::setup(with_focus);
    for factor in FACTORS {
        common::scale_font(factor);
        let size = |c: Component| c.preferred_size();

        // same default size (minimumWidth is 64)
        let text_field = size(Component::new(Kind::TextField));
        for kind in [Kind::FormattedTextField, Kind::PasswordField, Kind::Spinner] {
            assert_eq!(size(Component::new(kind)), text_field, "{kind:?} {factor}");
        }

        // same default size (minimumWidth is 72)
        let button = size(Component::button("text"));
        let combo_box = Component::new(Kind::ComboBox);
        assert_eq!(size(combo_box), button, "{factor}");
        combo_box.set_editable(true);
        assert_eq!(size(combo_box), button, "editable {factor}");

        // same height
        assert_eq!(button.height, text_field.height, "{factor}");
        assert_eq!(size(Component::toggle_button("text")).height, text_field.height, "{factor}");

        // same size
        assert_eq!(size(Component::check_box("text")), size(Component::radio_button("text")), "{factor}");

        // same size
        let menu = size(Component::menu("text"));
        assert_eq!(size(Component::menu_item("text")), menu, "{factor}");
        assert_eq!(size(Component::check_box_menu_item("text", false)), menu, "{factor}");
        assert_eq!(size(Component::radio_button_menu_item("text", false)), menu, "{factor}");
    }
}

#[test]
fn sizes_without_focus() {
    sizes(false);
}

#[test]
fn sizes_with_focus() {
    sizes(true);
}

#[derive(Debug)]
struct BorderWithIcon;
impl Border for BorderWithIcon {
    fn border_insets(&self, _c: Component) -> Insets {
        Insets::new(0, 0, 0, scale(16) + 4)
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Like `BasicComboBoxRenderer`: selection colors, no focus indicator.
fn custom_renderer(border: Option<Rc<dyn Border>>) -> Option<ListCellRenderer> {
    let label = Component::label("");
    label.set_opaque(true);
    label.set_border(border);
    Some(Rc::new(move |list, value, _| {
        label.set_font(list.font());
        // empty text would have no height
        label.set_text(value.as_str().filter(|s| !s.is_empty()).unwrap_or(" "));
        label
    }))
}

/// Custom borders of renderers and editors do not change the size, except if they are thicker than the cell padding.
#[test]
fn combo_box_with_custom_borders() {
    for with_focus in [false, true] {
        let _lock = common::setup(with_focus);
        for factor in FACTORS {
            common::scale_font(factor);
            for editable in [false, true] {
                let combo_box = |border: Option<Option<Rc<dyn Border>>>| {
                    let c = Component::combo_box(["t"]);
                    c.set_editable(editable);
                    if let Some(border) = border {
                        if editable {
                            let editor = Component::new(Kind::TextField);
                            if border.is_some() {
                                editor.set_border(border);
                            }
                            combo::set_editor(c, editor);
                        } else {
                            c.set_combo_renderer(custom_renderer(border));
                        }
                    }
                    c.preferred_size()
                };
                let size = combo_box(None);
                let line = combo_box(Some(Some(Rc::new(LineBorder::new(Color::ORANGE, scale(6))))));
                assert_eq!(line.width, size.width, "{factor} {editable}");
                assert_eq!(line.height, size.height - 2 * scale(2) + 2 * scale(6), "{factor} {editable}");
                assert_eq!(combo_box(Some(Some(Rc::new(BorderWithIcon)))), size, "{factor} {editable}");
                assert_eq!(combo_box(Some(None)), size, "{factor} {editable}");
            }
        }
    }
}
