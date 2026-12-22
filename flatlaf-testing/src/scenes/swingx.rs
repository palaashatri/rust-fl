//! SwingX components.

use super::*;
use flatlaf::swing::table::DefaultTableModel;
use flatlaf::{Color, Dimension};
use flatlaf_swingx::*;

fn d(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}
fn pane(title: &str, links: &[&str]) -> JXTaskPane {
    let p = JXTaskPane::new(title);
    p.set_animated(false);
    for l in links {
        p.add(JXHyperlink::new(l));
    }
    p
}
fn month() -> JXMonthView {
    let m = JXMonthView::new();
    m.set_first_displayed_day(d(2024, 3, 1));
    m
}
fn full_month() -> JXMonthView {
    let m = month();
    m.set_traversable(true);
    m.set_showing_leading_days(true);
    m.set_showing_trailing_days(true);
    m.set_showing_week_number(true);
    m.set_flagged_dates([d(2024, 3, 9)]);
    m.set_unselectable_dates([d(2024, 3, 16)]);
    m.set_selection_date(Some(d(2024, 3, 2)));
    m
}
fn titled() -> JXTitledPanel {
    let p = JXTitledPanel::new("Title");
    p.content_container().add_to(Component::label("Some content"), "Center");
    p
}
fn tip() -> JXTipOfTheDay {
    JXTipOfTheDay::new(vec![
        Tip::new("testTip", "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua."),
        Tip::new("html", "<html>This is <b>HTML</b> text"),
    ])
}

pub fn add(s: &mut Scenes) {
    let link = || JXHyperlink::new("Hyperlink");
    s.put("link", link().into());
    let c = link();
    c.set_enabled(false);
    s.put("link-disabled", c.into());
    let c = link();
    c.set_rollover(true);
    s.put("link-hover", c.into());
    let c = link();
    c.set_clicked(true);
    s.put("link-clicked", c.into());
    let c = link();
    c.set_icon(ui_icon("FileView.directoryIcon"));
    s.put("link-icon", c.into());

    s.put("busy", JXBusyLabel::new("Busy").into());
    s.put("busy-big", JXBusyLabel::with_size("Busy", Dimension::new(60, 40)).into());
    let c = JXBusyLabel::new("Busy");
    c.set_frame(2);
    s.put("busy-busy", c.into());
    let c = JXBusyLabel::new("Busy");
    c.set_enabled(false);
    s.put("busy-disabled", c.into());
    s.put("busy-notext", JXBusyLabel::new("").into());

    let date = || JXDatePicker::new(Some(d(2024, 3, 15)));
    s.put("date-null", JXDatePicker::new(None).into());
    for (name, editable, enabled) in [("date", true, true), ("date-disabled", true, false), ("date-ro", false, true), ("date-ro-disabled", false, false)] {
        let c = date();
        c.set_editable(editable);
        c.set_enabled(enabled);
        s.put(name, c.into());
    }
    let c = date();
    c.set_left_to_right_tree(false);
    s.put("date-rtl", c.into());
    let c = date();
    style(c.component(), "padding:4,10,4,10; borderColor:#f00; buttonBackground:#ff0; arc:12");
    s.put("date-styled", c.into());
    let c = date();
    c.set_formats(&["yyyy-MM-dd"]);
    s.put("date-format", c.into());

    s.put("month", month().into());
    s.put("month-full", full_month().into());
    let c = full_month();
    c.set_enabled(false);
    s.put("month-disabled", c.into());
    let c = month();
    c.set_traversable(true);
    s.put("month-traversable", c.into());
    let c = month();
    c.set_showing_week_number(true);
    s.put("month-weeks", c.into());
    let c = full_month();
    c.set_traversable(false);
    c.set_preferred_column_count(2);
    c.set_preferred_row_count(2);
    s.put("month-grid", c.into());
    let c = month();
    c.set_selection_mode(SelectionMode::SingleInterval);
    c.set_selection_interval(d(2024, 3, 5), d(2024, 3, 12));
    s.put("month-interval", c.into());
    let c = month();
    c.set_first_day_of_week(Weekday::Mon);
    s.put("month-monday", c.into());
    let c = full_month();
    c.set_left_to_right_tree(false);
    s.put("month-rtl", c.into());
    let c = full_month();
    c.set_box_padding_x(6);
    c.set_box_padding_y(5);
    s.put("month-fonts", c.into());

    let info = || ui_icon("OptionPane.informationIcon");
    s.put("header", JXHeader::new("Title", "Description\nMore description").into());
    s.put("header-icon", JXHeader::with_icon("Title", "Description\nMore description", info()).into());
    let c = JXHeader::with_icon("Title", "Description", info());
    c.set_icon_position(IconPosition::Left);
    s.put("header-left", c.into());
    let c = JXHeader::with_icon("Title", "Description that is so long that it needs to be wrapped", info());
    c.set_preferred_size(Some(Dimension::new(220, 100)));
    s.put("header-wide", c.into());

    s.put("task", pane("Basic Tasks", &["New", "Open", "Save"]).into());
    let c = pane("Other Tasks", &["Duplicate", "Delete"]);
    c.set_icon(ui_icon("Tree.closedIcon"));
    s.put("task-icon", c.into());
    let c = pane("Special Tasks", &["Go to space"]);
    c.set_special(true);
    s.put("task-special", c.into());
    let c = pane("Collapsed", &["text", "text"]);
    c.set_collapsed(true);
    s.put("task-collapsed", c.into());
    let c = pane("Right to left", &["text", "text"]);
    c.set_icon(ui_icon("Tree.closedIcon"));
    c.set_left_to_right_tree(false);
    s.put("task-rtl", c.into());
    let c = pane("Styled", &["text", "text"]);
    style(c.component(), "titleForeground:#f00; titleBackgroundGradientStart:#ff0; borderColor:#00f");
    s.put("task-styled", c.into());
    let c = pane("Bg", &["text"]);
    c.content_pane().set_background(Some(Color::rgb(0, 255, 255)));
    s.put("task-noanim-bg", c.into());
    let c = task_pane_container();
    c.add(pane("Basic Tasks", &["New", "Open", "Save"]).component());
    let p = pane("Special Tasks", &["Go to space"]);
    p.set_special(true);
    c.add(p.component());
    let p = pane("Collapsed", &["text"]);
    p.set_collapsed(true);
    c.add(p.component());
    s.put("tasks", c);

    s.put("titled", titled().into());
    let c = titled();
    c.set_left_decoration(Some(Component::button("<")));
    c.set_right_decoration(Some(Component::button(">")));
    s.put("titled-deco", c.into());
    let c = titled();
    style(c.component(), "titleBackground:#ff0; borderColor:#f00; captionInsets:10,20,10,20; titleForeground:#00f");
    s.put("titled-styled", c.into());

    s.put("tip", tip().into());
    let c = tip();
    c.set_current_tip(1);
    s.put("tip-html", c.into());
    let c = tip();
    style(c.component(), "tipAreaInsets:20,20,20,20");
    s.put("tip-styled", c.into());

    let row = |a: &str, b: &str| vec![Value::str(a), Value::str(b)];
    let t = Component::table(Rc::new(DefaultTableModel::new(&["One", "Two"], vec![row("a", "b"), row("c", "d")])));
    t.set_preferred_scrollable_viewport_size(Dimension::new(200, 60));
    let sp = Component::scroll_pane(t);
    set_column_control_visible(t, true);
    s.put("table-control", sp);
}
