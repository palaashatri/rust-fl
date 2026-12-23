//! Components of SwingX (port of `FlatSwingXTest`).

use super::prelude::*;
use flatlaf::swing::table::DefaultTableModel;
use flatlaf_swingx::*;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub month_view1: JXMonthView,
    pub month_view2: JXMonthView,
    pub x_busy_label1: JXBusyLabel,
    pub x_busy_label2: JXBusyLabel,
    pub busy_check_box: Component,
    pub table: Component,
    pub status_bar1: JXStatusBar,
    pub x_tip_of_the_day1: JXTipOfTheDay,
    pub show_tip_of_the_day_dialog_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label1 = Component::label("");
        let label3 = Component::label("");
        let label6 = Component::label("");
        let date_picker_label = Component::label("");
        let x_date_picker1 = JXDatePicker::new(Some(today()));
        let label4 = Component::label("");
        let x_date_picker3 = JXDatePicker::new(Some(today()));
        let month_view_label = Component::label("");
        let month_view1 = JXMonthView::new();
        let month_view2 = JXMonthView::new();
        let hyperlink_label = Component::label("");
        let x_hyperlink1 = JXHyperlink::new("");
        let x_hyperlink2 = JXHyperlink::new("");
        let label2 = Component::label("");
        let x_busy_label1 = JXBusyLabel::new("");
        let x_busy_label2 = JXBusyLabel::new("");
        let busy_check_box = Component::check_box("");
        let panel2 = Component::panel(FlowLayout::centered());
        let task_pane_container_label = Component::label("");
        let task_pane_label = Component::label("");
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let x_task_pane_container1 = task_pane_container();
        let x_task_pane3 = JXTaskPane::new("");
        let x_hyperlink3 = JXHyperlink::new("");
        let x_hyperlink4 = JXHyperlink::new("");
        let x_hyperlink5 = JXHyperlink::new("");
        let x_task_pane4 = JXTaskPane::new("");
        let x_hyperlink6 = JXHyperlink::new("");
        let x_hyperlink7 = JXHyperlink::new("");
        let x_task_pane5 = JXTaskPane::new("");
        let x_hyperlink8 = JXHyperlink::new("");
        let x_task_pane6 = JXTaskPane::new("");
        let x_hyperlink9 = JXHyperlink::new("");
        let x_hyperlink10 = JXHyperlink::new("");
        let x_date_picker2 = JXDatePicker::new(Some(today()));
        let label5 = Component::label("");
        let x_date_picker4 = JXDatePicker::new(Some(today()));
        let scroll_pane2 = Component::new(Kind::ScrollPane);
        let table = Component::table(Rc::new(DefaultTableModel::default()));
        let header_label = Component::label("");
        let x_header1 = JXHeader::new("Title", "Description\nMore description");
        let x_titled_panel1 = JXTitledPanel::new("");
        let label7 = Component::label("");
        let text_field1 = Component::text_field("", 0);
        let label8 = Component::label("");
        let text_field2 = Component::text_field("", 0);
        let titled_panel_label = Component::label("");
        let x_titled_panel2 = JXTitledPanel::new("");
        let label9 = Component::label("");
        let text_field3 = Component::text_field("", 0);
        let label10 = Component::label("");
        let text_field4 = Component::text_field("", 0);
        let label11 = Component::label("");
        let x_search_field1 = JXSearchField::new("");
        let x_search_field2 = JXSearchField::new("");
        let x_search_field3 = JXSearchField::new("");
        let x_search_field4 = JXSearchField::new("");
        let label12 = Component::label("");
        let status_bar1 = JXStatusBar::new();
        let label13 = Component::label("");
        let x_tip_of_the_day1 = JXTipOfTheDay::new(vec![Tip::new("testTip", LOREM_IPSUM)]);
        let show_tip_of_the_day_dialog_button = Component::button("");
        let button1 = Component::button("");
        let button2 = Component::button("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[left][][][][fill]",
            "[]0[][]0[top][][][][][][][][][top][37]",
        )));
        label1.set_text("enabled");
        this.add_to(label1, "cell 1 0");
        label3.set_text("disabled");
        this.add_to(label3, "cell 2 0");
        label6.set_text("DatePickerCellEditor:");
        this.add_to(label6, "cell 3 0");
        date_picker_label.set_text("JXDatePicker:");
        this.add_to(date_picker_label, "cell 0 1");
        this.add_to(x_date_picker1.component(), "cell 1 1");
        label4.set_text("not editable");
        this.add_to(label4, "cell 1 2");
        x_date_picker3.set_editable(false);
        this.add_to(x_date_picker3.component(), "cell 1 3");
        month_view_label.set_text("JXMonthView:");
        this.add_to(month_view_label, "cell 0 4,aligny top,growy 0");
        month_view1.set_traversable(true);
        month_view1.set_showing_leading_days(true);
        month_view1.set_showing_trailing_days(true);
        month_view1.set_showing_week_number(true);
        this.add_to(month_view1.component(), "cell 1 4 2 1");
        month_view2.set_traversable(true);
        month_view2.set_showing_leading_days(true);
        month_view2.set_showing_trailing_days(true);
        month_view2.set_showing_week_number(true);
        month_view2.set_enabled(false);
        this.add_to(month_view2.component(), "cell 3 4");
        hyperlink_label.set_text("JXHyperlink:");
        this.add_to(hyperlink_label, "cell 0 5");
        x_hyperlink1.set_text("enabled");
        this.add_to(x_hyperlink1.component(), "cell 1 5 2 1");
        x_hyperlink2.set_text("disabled");
        x_hyperlink2.set_enabled(false);
        this.add_to(x_hyperlink2.component(), "cell 3 5");
        label2.set_text("JXBusyLabel:");
        this.add_to(label2, "cell 0 6");
        x_busy_label1.set_text("enabled");
        this.add_to(x_busy_label1.component(), "cell 1 6 2 1");
        x_busy_label2.set_text("disabled");
        x_busy_label2.set_enabled(false);
        this.add_to(x_busy_label2.component(), "cell 3 6,growx");
        busy_check_box.set_text("busy");
        busy_check_box.set_mnemonic('Y');
        this.add_to(busy_check_box, "cell 3 6");
        panel2.set_layout(Some(MigLayout::new(
            "ltr,insets 0,hidemode 3",
            "[fill]",
            "[][][]",
        )));
        task_pane_container_label.set_text("JXTaskPaneContainer:");
        panel2.add_to(task_pane_container_label, "cell 0 0");
        task_pane_label.set_text("JXTaskPane:");
        panel2.add_to(task_pane_label, "cell 0 1");
        x_task_pane3.set_title( "Basic Tasks");
        let x_task_pane3_content_pane = x_task_pane3.content_pane();
        x_hyperlink3.set_text("New");
        x_task_pane3_content_pane.add(x_hyperlink3.component());
        x_hyperlink4.set_text("Open");
        x_task_pane3_content_pane.add(x_hyperlink4.component());
        x_hyperlink5.set_text("Save");
        x_task_pane3_content_pane.add(x_hyperlink5.component());
        x_task_pane_container1.add(x_task_pane3.component());
        x_task_pane4.set_title( "Other Tasks");
        x_task_pane4.set_icon(ui_manager::get_icon("Tree.closedIcon"));
        let x_task_pane4_content_pane = x_task_pane4.content_pane();
        x_hyperlink6.set_text("Duplicate");
        x_task_pane4_content_pane.add(x_hyperlink6.component());
        x_hyperlink7.set_text("Delete");
        x_task_pane4_content_pane.add(x_hyperlink7.component());
        x_task_pane_container1.add(x_task_pane4.component());
        x_task_pane5.set_title( "Special Tasks");
        x_task_pane5.set_special(true);
        let x_task_pane5_content_pane = x_task_pane5.content_pane();
        x_hyperlink8.set_text("Go to space");
        x_task_pane5_content_pane.add(x_hyperlink8.component());
        x_task_pane_container1.add(x_task_pane5.component());
        x_task_pane6.set_title( "Collapsed");
        x_task_pane6.set_collapsed(true);
        let x_task_pane6_content_pane = x_task_pane6.content_pane();
        x_hyperlink9.set_text("text");
        x_task_pane6_content_pane.add(x_hyperlink9.component());
        x_hyperlink10.set_text("text");
        x_task_pane6_content_pane.add(x_hyperlink10.component());
        x_task_pane_container1.add(x_task_pane6.component());
        scroll_pane1.set_viewport_view(Some(x_task_pane_container1));
        panel2.add_to(scroll_pane1, "cell 0 2,width 150,height 350");
        this.add_to(panel2, "cell 4 0 1 8,aligny top,growy 0");
        x_date_picker2.set_enabled(false);
        this.add_to(x_date_picker2.component(), "cell 2 1");
        label5.set_text("not editable disabled");
        this.add_to(label5, "cell 2 2");
        x_date_picker4.set_enabled(false);
        x_date_picker4.set_editable(false);
        this.add_to(x_date_picker4.component(), "cell 2 3");
        init_table(table);
        table.set_preferred_scrollable_viewport_size(Dimension::new(150, 50));
        scroll_pane2.set_viewport_view(Some(table));
        this.add_to(scroll_pane2, "cell 3 1 1 3,growy");
        header_label.set_text("JXHeader:");
        this.add_to(header_label, "cell 0 7,aligny top,growy 0");
        x_header1.set_icon(ui_manager::get_icon("TipOfTheDay.icon"));
        this.add_to(x_header1.component(), "cell 1 7 3 1,width 200");
        x_titled_panel1.set_title( "Title");
        x_titled_panel1.set_opaque(true);
        let x_titled_panel1_content_container = x_titled_panel1.content_container();
        x_titled_panel1_content_container.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][100,fill]",
            "[][]",
        )));
        label7.set_text("text");
        x_titled_panel1_content_container.add_to(label7, "cell 0 0");
        x_titled_panel1_content_container.add_to(text_field1, "cell 1 0");
        label8.set_text("text");
        x_titled_panel1_content_container.add_to(label8, "cell 0 1");
        x_titled_panel1_content_container.add_to(text_field2, "cell 1 1");
        this.add_to(x_titled_panel1.component(), "cell 1 8 2 1,grow");
        titled_panel_label.set_text("JXTitledPanel:");
        this.add_to(titled_panel_label, "cell 0 8,aligny top,growy 0");
        x_titled_panel2.set_title( "Title");
        x_titled_panel2.set_opaque(true);
        x_titled_panel2.set_left_decoration(Some(button1));
        x_titled_panel2.set_right_decoration(Some(button2));
        let x_titled_panel2_content_container = x_titled_panel2.content_container();
        x_titled_panel2_content_container.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][100,fill]",
            "[][]",
        )));
        label9.set_text("text");
        x_titled_panel2_content_container.add_to(label9, "cell 0 0");
        x_titled_panel2_content_container.add_to(text_field3, "cell 1 0");
        label10.set_text("text");
        x_titled_panel2_content_container.add_to(label10, "cell 0 1");
        x_titled_panel2_content_container.add_to(text_field4, "cell 1 1");
        this.add_to(x_titled_panel2.component(), "cell 3 8,grow");
        label11.set_text("JXSearchField:");
        this.add_to(label11, "cell 0 9");
        x_search_field1.set_text("abc");
        this.add_to(x_search_field1.component(), "cell 1 9,growx");
        x_search_field2.set_enabled(false);
        x_search_field2.set_text("abc");
        this.add_to(x_search_field2.component(), "cell 2 9,growx");
        x_search_field3.set_recent_searches(Some(Vec::new()));
        x_search_field3.set_text("abc");
        this.add_to(x_search_field3.component(), "cell 1 10,growx");
        x_search_field4.set_recent_searches(Some(Vec::new()));
        x_search_field4.set_enabled(false);
        x_search_field4.set_text("abc");
        this.add_to(x_search_field4.component(), "cell 2 10,growx");
        label12.set_text("JXStatusBar:");
        this.add_to(label12, "cell 0 11");
        this.add_to(status_bar1.component(), "cell 1 11 3 1,grow");
        label13.set_text("JXTipOfTheDay:");
        this.add_to(label13, "cell 0 12");
        this.add_to(x_tip_of_the_day1.component(), "cell 1 12 3 1");
        show_tip_of_the_day_dialog_button.set_text("Show Dialog...");
        this.add_to(show_tip_of_the_day_dialog_button, "cell 1 12 3 1");
        button1.set_text("<");
        button2.set_text(">");
        Form {
            this,
            month_view1,
            month_view2,
            x_busy_label1,
            x_busy_label2,
            busy_check_box,
            table,
            status_bar1,
            x_tip_of_the_day1,
            show_tip_of_the_day_dialog_button,
        }
    }
}

pub struct FlatSwingXTest {
    form: Form,
}

impl Deref for FlatSwingXTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatSwingXTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [busy_check_box] => busy_changed);
        connect!(self, on_action, [show_tip_of_the_day_dialog_button] => show_tip_of_the_day_dialog);
    }
}

const LOREM_IPSUM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.";

impl FlatSwingXTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.use_apply_component_orientation.set(true);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatSwingXTest> {
        let t = Rc::new(FlatSwingXTest { form: Form::new(test_panel()) });
        t.connect();

        // days of the current month
        let day = |day: u32| parse_date("yyyy-MM-dd", &format!("{}{day:02}", format_date("yyyy-MM-", today())));
        t.month_view1.set_selection_date(day(2));
        t.month_view1.set_flagged_dates(day(9));
        t.month_view1.set_unselectable_dates(day(16));

        // status bar
        t.status_bar1.add_constrained(Component::label("Ready"), Constraint::fixed_width(100));
        t.status_bar1.add_constrained(Component::label("0 files loaded"), Constraint::fixed_width(100));
        let status_progress_bar = Component::progress_bar(HORIZONTAL, 0, 100);
        status_progress_bar.set_value(50);
        t.status_bar1.add_constrained(status_progress_bar, Constraint::fill());
        t
    }
    fn busy_changed(&self) {
        let busy = self.busy_check_box.is_selected();
        self.x_busy_label1.set_busy(busy);
        self.x_busy_label2.set_busy(busy);
    }
    fn show_tip_of_the_day_dialog(&self) {
        JXTipOfTheDay::new(self.x_tip_of_the_day1.tips()).show_dialog(Some(self.this), true, |_| {});
    }
}

fn init_table(table: Component) {
    let dates = [(2019, 11, 25), (2018, 2, 1)].map(|(y, m, d)| vec![date_cell(NaiveDate::from_ymd_opt(y, m, d))]);
    table.set_table_model(Rc::new(DefaultTableModel::new(&["Date"], dates.to_vec())));
    if let Some(c) = table.table_column(0) {
        *c.renderer.borrow_mut() = Some(date_cell_renderer("MMM d, yyyy"));
        *c.editor.borrow_mut() = Some(Rc::new(DatePickerCellEditor::new()));
    }
}
