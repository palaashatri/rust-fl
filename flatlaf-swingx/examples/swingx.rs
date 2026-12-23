//! Shows all supported SwingX components (port of `FlatSwingXTest`).
//! The second tab contains tables, trees and the status bar, the third tab components that FlatLaf has no delegates for.
//!
//! Pass `dark` as argument to use a dark theme.

use std::rc::Rc;

use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::swing::table::DefaultTableModel;
use flatlaf::swing::tree::DefaultTreeModel;
use flatlaf::swing::window;
use flatlaf::{ui_manager, Color, Component, Dimension};
use flatlaf_swingx::auth::LoginService;
use flatlaf_swingx::error::ErrorInfo;
use flatlaf_swingx::*;

fn main() {
    flatlaf_winit::run(|| {
        flatlaf_swingx::install();
        if std::env::args().nth(1).as_deref() == Some("dark") {
            FlatDarkLaf::setup();
        } else {
            FlatLightLaf::setup();
        }
        let f = window::frame("SwingX Test");
        window::set_close_operation(f, window::CloseOperation::Exit);
        let tabs = Component::tabbed_pane();
        tabs.add_tab("Components", create_panel());
        tabs.add_tab("Tables and trees", tables_and_trees());
        tabs.add_tab("More components", more_components());
        window::set_content_pane(f, tabs);
        window::pack(f);
        window::set_location_relative_to(f, None);
        window::show(f);
    })
    .unwrap();
}

fn label(p: Component, text: &str, constraints: &str) {
    p.add_to(Component::label(text), constraints);
}

fn month_view(enabled: bool) -> JXMonthView {
    let m = JXMonthView::new();
    m.set_traversable(true);
    m.set_showing_leading_days(true);
    m.set_showing_trailing_days(true);
    m.set_showing_week_number(true);
    m.set_enabled(enabled);
    let day = |d| NaiveDate::from_ymd_opt(2024, 3, d).unwrap();
    if enabled {
        m.set_first_displayed_day(day(1));
        m.set_selection_date(Some(day(2)));
        m.set_flagged_dates([day(9)]);
        m.set_unselectable_dates([day(16)]);
    }
    m
}

fn task_pane(title: &str, links: &[&str]) -> JXTaskPane {
    let p = JXTaskPane::new(title);
    for l in links {
        p.add(JXHyperlink::new(l));
    }
    p
}

fn titled_panel() -> JXTitledPanel {
    let p = JXTitledPanel::new("Title");
    let c = p.content_container();
    c.set_layout(Some(MigLayout::new("hidemode 3", "[fill][100,fill]", "[][]")));
    for i in 0..2 {
        label(c, "text", &format!("cell 0 {i}"));
        c.add_to(Component::text_field("", 0), &format!("cell 1 {i}"));
    }
    p
}

fn create_panel() -> Component {
    let p = Component::panel(MigLayout::new("ltr,insets dialog,hidemode 3", "[left][][][][fill]", "[]0[][]0[top][][][][][][][][][top]"));

    // date pickers
    label(p, "JXDatePicker:", "cell 0 1");
    for (text, col, row, editable, enabled) in
        [("enabled", 1, 0, true, true), ("disabled", 2, 0, true, false), ("not editable", 1, 2, false, true), ("not editable disabled", 2, 2, false, false)]
    {
        label(p, text, &format!("cell {col} {row}"));
        let d = JXDatePicker::new(Some(today()));
        d.set_editable(editable);
        d.set_enabled(enabled);
        p.add_to(d.component(), &format!("cell {col} {}", row + 1));
    }

    // table with dates and column control
    label(p, "DatePickerCellEditor:", "cell 3 0");
    let date = |y, m, d| date_cell(NaiveDate::from_ymd_opt(y, m, d));
    let model = DefaultTableModel::new(&["Date", "Name"], vec![vec![date(2019, 11, 25), "one".into()], vec![date(2018, 2, 1), "two".into()]]);
    let table = Component::table(Rc::new(model));
    table.set_preferred_scrollable_viewport_size(Dimension::new(200, 50));
    if let Some(c) = table.table_column(0) {
        *c.renderer.borrow_mut() = Some(date_cell_renderer("MMM d, yyyy"));
        *c.editor.borrow_mut() = Some(Rc::new(DatePickerCellEditor::new()));
    }
    let sp = Component::scroll_pane(table);
    set_column_control_visible(table, true);
    p.add_to(sp, "cell 3 1 1 3,growy");

    label(p, "JXMonthView:", "cell 0 4,aligny top,growy 0");
    p.add_to(month_view(true).component(), "cell 1 4 2 1");
    p.add_to(month_view(false).component(), "cell 3 4");

    label(p, "JXHyperlink:", "cell 0 5");
    p.add_to(JXHyperlink::new("enabled").component(), "cell 1 5 2 1");
    let link = JXHyperlink::new("disabled");
    link.set_enabled(false);
    p.add_to(link.component(), "cell 3 5");

    label(p, "JXBusyLabel:", "cell 0 6");
    let busy1 = JXBusyLabel::new("enabled");
    p.add_to(busy1.component(), "cell 1 6 2 1");
    let busy2 = JXBusyLabel::new("disabled");
    busy2.set_enabled(false);
    p.add_to(busy2.component(), "cell 3 6,growx");
    let busy = Component::check_box("busy");
    busy.set_mnemonic('Y');
    busy.on_action(move |c| {
        busy1.set_busy(c.is_selected());
        busy2.set_busy(c.is_selected());
    });
    p.add_to(busy, "cell 3 6");

    // task panes
    let tasks = task_pane_container();
    tasks.add(task_pane("Basic Tasks", &["New", "Open", "Save"]).component());
    let other = task_pane("Other Tasks", &["Duplicate", "Delete"]);
    other.set_icon(ui_manager::get_icon("Tree.closedIcon"));
    tasks.add(other.component());
    let special = task_pane("Special Tasks", &["Go to space"]);
    special.set_special(true);
    tasks.add(special.component());
    let collapsed = task_pane("Collapsed", &["text", "text"]);
    collapsed.set_collapsed(true);
    tasks.add(collapsed.component());
    let right = Component::panel(MigLayout::new("ltr,insets 0,hidemode 3", "[fill]", "[][][]"));
    label(right, "JXTaskPaneContainer:", "cell 0 0");
    label(right, "JXTaskPane:", "cell 0 1");
    right.add_to(Component::scroll_pane(tasks), "cell 0 2,width 150,height 350");
    p.add_to(right, "cell 4 0 1 8,aligny top,growy 0");

    label(p, "JXHeader:", "cell 0 7,aligny top,growy 0");
    let header = JXHeader::with_icon("Title", "Description\nMore description", ui_manager::get_icon("TipOfTheDay.icon"));
    p.add_to(header.component(), "cell 1 7 3 1,width 200");

    label(p, "JXTitledPanel:", "cell 0 8,aligny top,growy 0");
    p.add_to(titled_panel().component(), "cell 1 8 2 1,grow");
    let titled = titled_panel();
    titled.set_left_decoration(Some(Component::button("<")));
    titled.set_right_decoration(Some(Component::button(">")));
    p.add_to(titled.component(), "cell 3 8,grow");

    label(p, "JXSearchField:", "cell 0 9");
    for (row, recent) in [(9, false), (10, true)] {
        for (col, enabled) in [(1, true), (2, false)] {
            let s = JXSearchField::new("Search");
            s.set_text("abc");
            s.set_enabled(enabled);
            if recent {
                s.set_recent_searches(Some(vec!["first".into(), "second".into()]));
            }
            p.add_to(s.component(), &format!("cell {col} {row},growx"));
        }
    }

    label(p, "JXTipOfTheDay:", "cell 0 12");
    let tips = vec![
        Tip::new("testTip", "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua."),
        Tip::new("html", "<html>This is <b>HTML</b> text.</html>"),
    ];
    p.add_to(JXTipOfTheDay::new(tips.clone()).component(), "cell 1 12 3 1");
    let show = Component::button("Show Dialog...");
    show.on_action(move |c| {
        JXTipOfTheDay::new(tips.clone()).show_dialog(Some(c), true, |show| println!("show tips on startup: {show}"));
    });
    p.add_to(show, "cell 1 12 3 1");
    p
}

fn tables_and_trees() -> Component {
    let p = Component::panel(MigLayout::new("insets dialog", "[grow,fill][grow,fill]", "[][grow,fill][][grow,fill][]"));

    label(p, "JXTable:", "cell 0 0");
    let model = DefaultTableModel::new(
        &["Name", "City"],
        vec![vec!["Alice".into(), "Berlin".into()], vec!["Bob".into(), "Paris".into()], vec!["Carol".into(), "Rome".into()]],
    );
    let table = JXTable::new(Rc::new(model));
    table.set_column_control_visible(true);
    table.set_visible_row_count(6);
    table.set_highlighters(vec![highlighter::simple_striping()]);
    p.add_to(Component::scroll_pane(table.component()), "cell 0 1");

    label(p, "JXTree:", "cell 1 0");
    let model = DefaultTreeModel::new("Root");
    for folder in ["Fruits", "Vegetables"] {
        let node = model.add(0, folder);
        for i in 1..=3 {
            model.add(node, format!("{folder} {i}"));
        }
    }
    let tree = JXTree::new(Rc::new(model));
    tree.set_rollover_enabled(true);
    tree.expand_all();
    p.add_to(Component::scroll_pane(tree.component()), "cell 1 1");

    label(p, "JXTreeTable:", "cell 0 2 2 1");
    let model = DefaultTreeTableModel::new(&["Name", "Size"], vec!["Root".into(), "".into()]);
    for (folder, files) in [("src", ["main.rs", "lib.rs"]), ("tests", ["a.rs", "b.rs"])] {
        let node = model.add(0, vec![folder.into(), "".into()]);
        for (i, file) in files.into_iter().enumerate() {
            model.add(node, vec![file.into(), format!("{} KB", i + 1).into()]);
        }
    }
    let tree_table = JXTreeTable::new(Rc::new(model));
    tree_table.set_root_visible(true);
    tree_table.expand_all();
    tree_table.table().set_visible_row_count(7);
    p.add_to(Component::scroll_pane(tree_table.component()), "cell 0 3 2 1");

    let status_bar = JXStatusBar::new();
    status_bar.add_constrained(Component::label("JXStatusBar"), Constraint::fill());
    status_bar.add_constrained(Component::label("fixed width"), Constraint::fixed_width(120));
    p.add_to(status_bar.component(), "cell 0 4 2 1");
    p
}

fn more_components() -> Component {
    let p = Component::panel(MigLayout::new("insets dialog", "[grow,fill][grow,fill]", "[]"));

    p.add_to(JXTitledSeparator::with("JXTitledSeparator", 0, None).component(), "span 2,growx,wrap");

    label(p, "JXGraph:", "");
    label(p, "JXMultiSplitPane:", "wrap");
    let graph = JXGraph::new();
    graph.add_plot(Color::rgb(0x38, 0x75, 0xd6), |x| (x * 6.0).sin());
    graph.set_preferred_size(Some(Dimension::new(260, 180)));
    p.add_to(graph.component(), "");
    let split = JXMultiSplitPane::new(MultiSplitLayout::default_model());
    for (text, name) in [("left", default_model::LEFT), ("top", default_model::TOP), ("bottom", default_model::BOTTOM)] {
        split.add(Component::scroll_pane(Component::text_area(text, 0, 0)), name);
    }
    split.set_preferred_size(Some(Dimension::new(260, 180)));
    p.add_to(split.component(), "wrap");

    label(p, "JXEditorPane:", "");
    label(p, "JXCollapsiblePane:", "wrap");
    let editor = JXEditorPane::new("text/html", "<html><body><h2>Title</h2><p>Text with <b>bold</b> and <i>italic</i> words.</p><ul><li>one</li><li>two</li></ul></body></html>");
    let scroll = Component::scroll_pane(editor.component());
    scroll.set_preferred_size(Some(Dimension::new(260, 130)));
    p.add_to(scroll, "top");
    let right = Component::panel(VerticalLayout::new(5));
    let toggle = Component::button("Collapse or expand");
    let pane = JXCollapsiblePane::new(CollapseDirection::Up);
    pane.add(Component::label("Content of the pane"));
    let (c, action) = (pane.component(), pane.toggle_action());
    toggle.on_action(move |_| action.perform());
    right.add(toggle);
    right.add(c);
    p.add_to(right, "top,wrap");

    let service = LoginService::new(|c| Ok(!c.password.is_empty()));
    let login = Component::button("JXLoginPane...");
    login.on_action(move |b| {
        JXLoginPane::new(service.clone()).show_dialog(b.window(), |_| {});
    });
    let gradient = Component::button("JXGradientChooser...");
    gradient.on_action(|b| {
        JXGradientChooser::show_dialog(b.window(), "Choose a gradient", None, |_| {});
    });
    let error = Component::button("JXErrorPane...");
    error.on_action(|b| {
        JXErrorPane::show_dialog(b.window(), ErrorInfo::new("Error", "The file could not be saved.").with_details("The disk is full."));
    });
    p.add_to(login, "span 2,split 3");
    p.add_to(gradient, "");
    p.add_to(error, "");
    p
}
