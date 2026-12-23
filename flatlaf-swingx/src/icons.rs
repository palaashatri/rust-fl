//! Icons (port of `com.formdev.flatlaf.swingx.icons`).

use std::rc::Rc;

use flatlaf::graphics::{Path2D, Shape, Stroke};
use flatlaf::icons::FlatIcon;
use flatlaf::ui::flat_ui_utils::{self as fuu, CURVE_TO, EAST, WEST};
use flatlaf::{ui_manager, Value};

/// Icon of the button that controls the visible columns of a table (`FlatColumnControlIcon`).
pub fn column_control_icon() -> FlatIcon {
    let color = ui_manager::get_color("ColumnControlButton.iconColor");
    FlatIcon::new("FlatColumnControlIcon", 10, 10, color, |_, g| {
        // table without area for arrow
        let mut table = Path2D::even_odd();
        for (x, y, w, h) in [(1.0, 0.0, 8.0, 8.0), (2.0, 1.0, 2.0, 1.0), (5.0, 1.0, 3.0, 1.0), (2.0, 3.0, 2.0, 4.0), (5.0, 3.0, 3.0, 4.0)] {
            table.append_rect(x, y, w, h);
        }
        g.fill_subtracted(&Shape::Path(table), &[Shape::rect(3.0, 5.0, 7.0, 5.0)]);

        // paint triangle arrow
        g.fill(&fuu::create_path(&[3.0, 6.0, 6.5, 10.0, 10.0, 6.0]));
    })
}

fn month_icon(name: &'static str, direction: i32) -> FlatIcon {
    let chevron = fuu::is_chevron(ui_manager::get_string("Component.arrowType").as_deref());
    let color = ui_manager::get_color("JXMonthView.arrowColor");
    let disabled = ui_manager::get_color("JXMonthView.disabledArrowColor");
    FlatIcon::new(name, 20, 20, None, move |c, g| {
        let (w, h) = if chevron { (4.0f32, 8.0f32) } else { (5.0, 9.0) };
        let (x, y) = (((20.0 - w) / 2.0 + 0.5).floor(), ((20.0 - h) / 2.0 + 0.5).floor());
        if let Some(col) = if c.is_none_or(|c| c.is_enabled()) { color } else { disabled } {
            g.set_color(col);
        }
        g.translate(x, y);
        let arrow = fuu::create_arrow_shape(direction, chevron, w, h);
        if chevron {
            g.set_stroke(Stroke::new(1.0));
            g.draw(&arrow);
        } else {
            g.fill(&arrow);
        }
        g.translate(-x, -y);
    })
}

/// Icon for "previous month" (`FlatMonthDownIcon`).
pub fn month_down_icon() -> FlatIcon {
    month_icon("FlatMonthDownIcon", WEST)
}
/// Icon for "next month" (`FlatMonthUpIcon`).
pub fn month_up_icon() -> FlatIcon {
    month_icon("FlatMonthUpIcon", EAST)
}

/// Red circle with a cross for failed logins.
pub(crate) fn login_error_icon() -> FlatIcon {
    let color = ui_manager::get_color("OptionPane.icon.errorColor").or_else(|| ui_manager::get_color("Actions.Red"));
    FlatIcon::new("LoginErrorIcon", 16, 16, color, |_, g| {
        g.fill(&Shape::ellipse(0.5, 0.5, 15.0, 15.0));
        g.set_color(flatlaf::Color::WHITE);
        g.set_stroke(Stroke::new(2.0));
        g.draw_line_f(5.0, 5.0, 11.0, 11.0);
        g.draw_line_f(11.0, 5.0, 5.0, 11.0);
    })
}

/// Light bulb (`FlatTipOfTheDayIcon`).
pub fn tip_of_the_day_icon() -> FlatIcon {
    let bulb = ui_manager::get_color("TipOfTheDay.icon.bulbColor");
    let socket = ui_manager::get_color("TipOfTheDay.icon.socketColor");
    FlatIcon::new("FlatTipOfTheDayIcon", 24, 24, None, move |_, g| {
        // source: https://intellij-icons.jetbrains.design/#AllIcons-expui-codeInsight-intentionBulb
        // Copyright 2000-2023 JetBrains s.r.o. and contributors.
        // Use of this source code is governed by the Apache 2.0 license.

        // scale because SVG coordinates are for 16x16 icon, but this icon is 24x24
        g.scale(1.5, 1.5);
        if let Some(c) = socket {
            g.set_color(c);
            g.fill_rect_f(5.70142, 12.0, 4.6, 1.0);
            g.fill(&fuu::create_path(&[
                6.0, 14.0, 10.0, 14.0, CURVE_TO, 10.0, 14.5523, 9.55228, 15.0, 9.0, 15.0, 7.0, 15.0, CURVE_TO, 6.44772, 15.0, 6.0, 14.5523, 6.0, 14.0,
            ]));
        }
        if let Some(c) = bulb {
            g.set_color(c);
            g.fill(&fuu::create_path(&[
                10.8704, 9.14748, CURVE_TO, 12.0417, 8.27221, 12.8, 6.87465, 12.8, 5.3, CURVE_TO, 12.8, 2.64903, 10.6509, 0.5, 7.99995, 0.5, CURVE_TO, 5.34898, 0.5, 3.19995, 2.64903, 3.19995,
                5.3, CURVE_TO, 3.19995, 6.87464, 3.95817, 8.27218, 5.12943, 9.14746, 5.49994, 11.0, 10.4999, 11.0, 10.8704, 9.14748,
            ]));
        }
    })
}

pub(crate) fn register_classes() {
    fn icon(i: FlatIcon) -> Option<Value> {
        Some(Value::Icon(Rc::new(i)))
    }
    fn reg(class: &str, f: flatlaf::registry::Factory) {
        flatlaf::registry::register(&format!("com.formdev.flatlaf.swingx.icons.{class}"), f);
    }
    reg("FlatColumnControlIcon", |_| icon(column_control_icon()));
    reg("FlatMonthDownIcon", |_| icon(month_down_icon()));
    reg("FlatMonthUpIcon", |_| icon(month_up_icon()));
    reg("FlatTipOfTheDayIcon", |_| icon(tip_of_the_day_icon()));
}
