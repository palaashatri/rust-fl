//! Styling in scaled user interfaces (port of `TestFlatStylingScale`).

mod common;

use flatlaf::laf::client_properties::STYLE;
use flatlaf::ui::{styling, Component, Kind};

#[test]
fn scaled() {
    let _lock = common::setup(false);
    for factor in [1.0, 1.5, 2.0] {
        common::scale_font(factor);

        for kind in [Kind::Button, Kind::CheckBox, Kind::RadioButton] {
            let c = Component::new(kind);
            c.put_client_property(STYLE, "iconTextGap: 100");
            assert_eq!(c.prop_int("iconTextGap"), (100.0 * factor) as i32, "{kind:?} {factor}");
        }

        let c = Component::new(Kind::TabbedPane);
        c.put_client_property(STYLE, "textIconGap: 100");
        assert_eq!(styling::styleable_value(c, "textIconGap"), Some(100.into()));

        for (kind, height) in [(Kind::Table, 100), (Kind::Tree, 10)] {
            let c = Component::new(kind);
            c.put_client_property(STYLE, format!("rowHeight: {height}"));
            assert_eq!(c.prop_int("rowHeight"), (height as f32 * factor) as i32, "{kind:?} {factor}");
        }
    }
    common::reset_font();
}
