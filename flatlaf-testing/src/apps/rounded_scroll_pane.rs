//! Scroll panes with rounded corners (port of `FlatRoundedScrollPaneTest`).

use super::prelude::*;
use flatlaf::swing::scroll::{AS_NEEDED, COLUMN_HEADER, LOWER_LEFT_CORNER, LOWER_RIGHT_CORNER, NEVER, ROW_HEADER, UPPER_LEFT_CORNER, UPPER_RIGHT_CORNER};
use flatlaf::swing::table::{AUTO_RESIZE_OFF, AUTO_RESIZE_SUBSEQUENT_COLUMNS};
use flatlaf::ui::border::{CompoundBorder, FlatMatteBorder};
use flatlaf::ui::flat_border::FlatBorder;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub split_pane2: Component,
    pub panel1: Component,
    pub list_label: Component,
    pub padding_label: Component,
    pub padding_field: Component,
    pub tree_label: Component,
    pub table_label: Component,
    pub auto_resize_mode_check_box: Component,
    pub list_scroll_pane: Component,
    pub list: Component,
    pub tree_scroll_pane: Component,
    pub tree: Component,
    pub table_scroll_pane: Component,
    pub table: Component,
    pub panel2: Component,
    pub text_area_label: Component,
    pub text_pane_label: Component,
    pub editor_pane_label: Component,
    pub custom_label: Component,
    pub text_area_scroll_pane: Component,
    pub text_area: Component,
    pub text_pane_scroll_pane: Component,
    pub text_pane: Component,
    pub editor_pane_scroll_pane: Component,
    pub editor_pane: Component,
    pub custom_scroll_pane: Component,
    pub button1: Component,
    pub panel3: Component,
    pub arc_slider: Component,
    pub corners_check_box: Component,
    pub column_header_check_box: Component,
    pub horizontal_scroll_bar_check_box: Component,
    pub viewport_border_check_box: Component,
    pub row_header_check_box: Component,
    pub vertical_scroll_bar_check_box: Component,
    pub empty_viewport_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let split_pane2 = Component::new(Kind::SplitPane);
        let panel1 = test_panel();
        let list_label = Component::label("");
        let padding_label = Component::label("");
        let padding_field = Component::label("");
        let tree_label = Component::label("");
        let table_label = Component::label("");
        let auto_resize_mode_check_box = Component::check_box("");
        let list_scroll_pane = Component::new(Kind::ScrollPane);
        let list = Component::list([] as [&str; 0]);
        let tree_scroll_pane = Component::new(Kind::ScrollPane);
        let tree = Component::tree(Rc::new(DefaultTreeModel::sample()));
        let table_scroll_pane = Component::new(Kind::ScrollPane);
        let table = Component::table(Rc::new(DefaultTableModel::default()));
        let panel2 = test_panel();
        let text_area_label = Component::label("");
        let text_pane_label = Component::label("");
        let editor_pane_label = Component::label("");
        let custom_label = Component::label("");
        let text_area_scroll_pane = Component::new(Kind::ScrollPane);
        let text_area = Component::text_area("", 0, 0);
        let text_pane_scroll_pane = Component::new(Kind::ScrollPane);
        let text_pane = Component::new(Kind::TextPane);
        let editor_pane_scroll_pane = Component::new(Kind::ScrollPane);
        let editor_pane = Component::new(Kind::EditorPane);
        let custom_scroll_pane = Component::new(Kind::ScrollPane);
        let button1 = Component::button("");
        let panel3 = Component::panel(FlowLayout::centered());
        let arc_label = Component::label("");
        let arc_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let corners_check_box = Component::check_box("");
        let column_header_check_box = Component::check_box("");
        let horizontal_scroll_bar_check_box = Component::check_box("");
        let viewport_border_check_box = Component::check_box("");
        let row_header_check_box = Component::check_box("");
        let vertical_scroll_bar_check_box = Component::check_box("");
        let empty_viewport_check_box = Component::check_box("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[200,grow,fill]",
            "[grow,fill][]",
        )));
        split_pane2.set_orientation(VERTICAL_SPLIT);
        split_pane2.set_resize_weight(0.5);
        panel1.set_layout(Some(MigLayout::new(
            "ltr,insets 3,hidemode 3",
            "[200,grow,fill][200,grow,fill][200,grow,fill][200,grow,fill]",
            "[]0[200,grow,fill]",
        )));
        list_label.set_text("JList:");
        list_label.set_prop("horizontalTextPosition", LEADING);
        panel1.add_to(list_label, "cell 0 0,aligny top,growy 0");
        padding_label.set_text("Padding:");
        panel1.add_to(padding_label, "cell 0 0,alignx trailing,growx 0");
        padding_field.set_text("0");
        panel1.add_to(padding_field, "cell 0 0,alignx trailing,growx 0");
        tree_label.set_text("JTree:");
        tree_label.set_prop("horizontalTextPosition", LEADING);
        panel1.add_to(tree_label, "cell 1 0");
        table_label.set_text("JTable:");
        table_label.set_prop("horizontalTextPosition", LEADING);
        panel1.add_to(table_label, "cell 2 0 2 1");
        auto_resize_mode_check_box.set_text("Auto-resize mode");
        auto_resize_mode_check_box.set_selected(true);
        panel1.add_to(auto_resize_mode_check_box, "cell 2 0 2 1,alignx right,growx 0");
        list_scroll_pane.set_viewport_view(Some(list));
        panel1.add_to(list_scroll_pane, "cell 0 1,growx");
        tree_scroll_pane.set_viewport_view(Some(tree));
        panel1.add_to(tree_scroll_pane, "cell 1 1");
        table_scroll_pane.set_viewport_view(Some(table));
        panel1.add_to(table_scroll_pane, "cell 2 1 2 1,width 100,height 100");
        split_pane2.set_left_component(Some(panel1));
        panel2.set_layout(Some(MigLayout::new(
            "ltr,insets 3,hidemode 3",
            "[200,grow,fill][200,grow,fill][200,grow,fill][200,grow,fill]",
            "[]0[200,grow,fill]",
        )));
        text_area_label.set_text("JTextArea:");
        text_area_label.set_prop("horizontalTextPosition", LEADING);
        panel2.add_to(text_area_label, "cell 0 0");
        text_pane_label.set_text("JTextPane:");
        text_pane_label.set_prop("horizontalTextPosition", LEADING);
        panel2.add_to(text_pane_label, "cell 1 0");
        editor_pane_label.set_text("JEditorPane:");
        editor_pane_label.set_prop("horizontalTextPosition", LEADING);
        panel2.add_to(editor_pane_label, "cell 2 0");
        custom_label.set_text("Custom:");
        panel2.add_to(custom_label, "cell 3 0");
        text_area_scroll_pane.set_viewport_view(Some(text_area));
        panel2.add_to(text_area_scroll_pane, "cell 0 1");
        text_pane_scroll_pane.set_viewport_view(Some(text_pane));
        panel2.add_to(text_pane_scroll_pane, "cell 1 1");
        editor_pane_scroll_pane.set_viewport_view(Some(editor_pane));
        panel2.add_to(editor_pane_scroll_pane, "cell 2 1");
        button1.set_text("I'm a large button, but do not implement Scrollable interface");
        button1.set_preferred_size(Some(Dimension::new(800, 800)));
        button1.set_prop("horizontalAlignment", LEADING);
        button1.set_prop("verticalAlignment", TOP);
        custom_scroll_pane.set_viewport_view(Some(button1));
        panel2.add_to(custom_scroll_pane, "cell 3 1");
        split_pane2.set_right_component(Some(panel2));
        this.add_to(split_pane2, "cell 0 0");
        panel3.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][grow,fill]para[][][]",
            "[][][]",
        )));
        arc_label.set_text("Arc:");
        panel3.add_to(arc_label, "cell 0 0");
        arc_slider.set_prop("maximum", 40);
        arc_slider.set_value(20);
        arc_slider.set_prop("snapToTicks", true);
        arc_slider.set_prop("majorTickSpacing", 10);
        arc_slider.set_prop("minorTickSpacing", 1);
        arc_slider.set_prop("paintTicks", true);
        arc_slider.set_prop("paintLabels", true);
        panel3.add_to(arc_slider, "cell 1 0 1 2");
        corners_check_box.set_text("Corners");
        panel3.add_to(corners_check_box, "cell 2 0");
        column_header_check_box.set_text("Column Header");
        panel3.add_to(column_header_check_box, "cell 3 0");
        horizontal_scroll_bar_check_box.set_text("Horizontal ScrollBar");
        horizontal_scroll_bar_check_box.set_selected(true);
        panel3.add_to(horizontal_scroll_bar_check_box, "cell 4 0");
        viewport_border_check_box.set_text("Viewport border");
        panel3.add_to(viewport_border_check_box, "cell 2 1");
        row_header_check_box.set_text("Row Header");
        panel3.add_to(row_header_check_box, "cell 3 1");
        vertical_scroll_bar_check_box.set_text("Vertical ScrollBar");
        vertical_scroll_bar_check_box.set_selected(true);
        panel3.add_to(vertical_scroll_bar_check_box, "cell 4 1");
        empty_viewport_check_box.set_text("Empty viewport");
        panel3.add_to(empty_viewport_check_box, "cell 2 2");
        this.add_to(panel3, "cell 0 1");
        Form {
            this,
            split_pane2,
            panel1,
            list_label,
            padding_label,
            padding_field,
            tree_label,
            table_label,
            auto_resize_mode_check_box,
            list_scroll_pane,
            list,
            tree_scroll_pane,
            tree,
            table_scroll_pane,
            table,
            panel2,
            text_area_label,
            text_pane_label,
            editor_pane_label,
            custom_label,
            text_area_scroll_pane,
            text_area,
            text_pane_scroll_pane,
            text_pane,
            editor_pane_scroll_pane,
            editor_pane,
            custom_scroll_pane,
            button1,
            panel3,
            arc_slider,
            corners_check_box,
            column_header_check_box,
            horizontal_scroll_bar_check_box,
            viewport_border_check_box,
            row_header_check_box,
            vertical_scroll_bar_check_box,
            empty_viewport_check_box,
        }
    }
}

pub struct FlatRoundedScrollPaneTest {
    form: Form,
    all_scroll_panes: [Component; 7],
    views: RefCell<Vec<Option<Component>>>,
}

impl Deref for FlatRoundedScrollPaneTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatRoundedScrollPaneTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [auto_resize_mode_check_box] => auto_resize_mode_changed);
        connect!(self, on_change, [arc_slider] => arc_slider_changed);
        connect!(self, on_action, [corners_check_box] => corners_changed);
        connect!(self, on_action, [column_header_check_box] => column_header_changed);
        connect!(self, on_action, [horizontal_scroll_bar_check_box] => horizontal_scroll_bar_changed);
        connect!(self, on_action, [viewport_border_check_box] => viewport_border_changed);
        connect!(self, on_action, [row_header_check_box] => row_header_changed);
        connect!(self, on_action, [vertical_scroll_bar_check_box] => vertical_scroll_bar_changed);
        connect!(self, on_action, [empty_viewport_check_box] => empty_viewport_changed);
    }
}

impl FlatRoundedScrollPaneTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.use_apply_component_orientation.set(true);
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatRoundedScrollPaneTest> {
        let f = Form::new(test_panel());
        let all_scroll_panes =
            [f.list_scroll_pane, f.tree_scroll_pane, f.table_scroll_pane, f.text_area_scroll_pane, f.text_pane_scroll_pane, f.editor_pane_scroll_pane, f.custom_scroll_pane];
        let t = Rc::new(FlatRoundedScrollPaneTest { form: f, all_scroll_panes, views: RefCell::default() });
        t.connect();

        // items "0", "11", "222", ..., "AAAAAAAAAAAAAAAAAA", ...
        let items: Vec<String> = ('0'..'J').filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_string().repeat(c as usize - '0' as usize + 1)).collect();
        t.list.set_list_items(items.iter().map(|s| Value::str(s)).collect());

        let model = DefaultTreeModel::new(items[0].as_str());
        let mut last = 0;
        for (i, item) in items.iter().enumerate().skip(1) {
            if i % 5 == 1 {
                last = model.add(0, item.as_str());
            } else {
                model.add(last, item.as_str());
            }
        }
        t.tree.set_tree_model(Rc::new(model));
        for row in (0..t.tree.tree_rows().len()).rev() {
            t.tree.expand_row(row);
        }

        let n = items.len();
        let rows = (0..n).map(|row| (0..4).map(|column| Value::str(&items[(n + row - n / 4 * column) % n])).collect()).collect();
        t.table.set_table_model(Rc::new(DefaultTableModel::new(&["A", "B", "C", "D"], rows)));

        // select some rows to better see smooth scrolling issues
        for i in (5..n).step_by(10) {
            t.list.list_selection().add_interval(i, i);
            if let Some(node) = t.tree.node_of_row(i) {
                t.tree.add_selected_node(node);
            }
            t.table.row_selection().add_interval(i, i);
        }

        // text components
        let text = items.join("\n") + "\n";
        t.text_area.set_text(&format!("{} {}\n{text}", items.join(" "), items[..n.min(20)].join(" ")));
        t.text_pane.set_text(&text);
        t.editor_pane.set_text(&text);
        for c in [t.text_area, t.text_pane, t.editor_pane] {
            c.select(0, 0);
        }

        t.arc_slider_changed();
        let list = t.list;
        invoke_later(move || list.request_focus());
        t
    }
    fn auto_resize_mode_changed(&self) {
        self.table.set_prop("autoResizeMode", if self.auto_resize_mode_check_box.is_selected() { AUTO_RESIZE_SUBSEQUENT_COLUMNS } else { AUTO_RESIZE_OFF });
    }
    fn corners_changed(&self) {
        let selected = self.corners_check_box.is_selected();
        for sp in self.all_scroll_panes {
            let ltr = sp.is_left_to_right();
            for (left_key, right_key, leading_color, trailing_color) in
                [(UPPER_LEFT_CORNER, UPPER_RIGHT_CORNER, Color::MAGENTA, Color::RED), (LOWER_LEFT_CORNER, LOWER_RIGHT_CORNER, Color::CYAN, Color::PINK)]
            {
                let (left, right) = if ltr { (leading_color, trailing_color) } else { (trailing_color, leading_color) };
                sp.set_corner(left_key, selected.then(|| corner(left)));
                sp.set_corner(right_key, selected.then(|| corner(right)));
            }
        }
    }
    fn column_header_changed(&self) {
        for sp in self.all_scroll_panes {
            if sp != self.table_scroll_pane {
                sp.set_header_view(COLUMN_HEADER, self.column_header_check_box.is_selected().then(|| header(Color::CYAN, 0, 20)));
            }
        }
    }
    fn row_header_changed(&self) {
        for sp in self.all_scroll_panes {
            sp.set_header_view(ROW_HEADER, self.row_header_check_box.is_selected().then(|| header(Color::rgb(255, 255, 0), 20, 0)));
        }
    }
    fn horizontal_scroll_bar_changed(&self) {
        let policy = if self.horizontal_scroll_bar_check_box.is_selected() { AS_NEEDED } else { NEVER };
        self.set_all("horizontalScrollBarPolicy", policy);
    }
    fn vertical_scroll_bar_changed(&self) {
        let policy = if self.vertical_scroll_bar_check_box.is_selected() { AS_NEEDED } else { NEVER };
        self.set_all("verticalScrollBarPolicy", policy);
    }
    fn set_all(&self, name: &str, value: impl Into<Value>) {
        let value = value.into();
        for sp in self.all_scroll_panes {
            sp.set_prop(name, value.clone());
            sp.revalidate();
            sp.repaint();
        }
    }
    fn arc_slider_changed(&self) {
        let arc = self.arc_slider.value();
        for sp in self.all_scroll_panes {
            sp.put_client_property(STYLE, format!("arc: {arc}"));
        }
        let sp = self.all_scroll_panes[0];
        let padding = sp.border().and_then(|b| b.as_any().downcast_ref::<FlatBorder>().map(|b| b.left_right_padding(sp)));
        self.padding_field.set_text(&padding.map_or("?".to_string(), |p| p.to_string()));
    }
    fn viewport_border_changed(&self) {
        let border = self.viewport_border_check_box.is_selected().then(|| {
            let matte = |insets, color| Some(Rc::new(FlatMatteBorder::new(insets, color)) as Rc<dyn Border>);
            Rc::new(CompoundBorder::new(matte(Insets::new(1, 1, 0, 0), Color::RED), matte(Insets::new(0, 0, 1, 1), Color::BLUE))) as Rc<dyn Border>
        });
        self.set_all("viewportBorder", border.map_or(Value::Null, Value::Border));
    }
    fn empty_viewport_changed(&self) {
        let empty = self.empty_viewport_check_box.is_selected();
        let mut views = self.views.borrow_mut();
        let old_views = std::mem::take(&mut *views);
        for (i, sp) in self.all_scroll_panes.into_iter().enumerate() {
            if empty {
                views.push(sp.view());
                sp.set_viewport_view(Some(empty_view()));
            } else {
                sp.set_viewport_view(old_views.get(i).copied().flatten());
            }
            if let Some(viewport) = sp.viewport() {
                viewport.set_opaque(!empty);
            }
            sp.revalidate();
            sp.repaint();
        }
    }
}

/// Creates a component that is filled with a color
/// (which does not change if check box "explicit colors" is selected).
fn corner(color: Color) -> Component {
    painted_component(0, 0, move |g, c| {
        g.set_color(color);
        g.fill_rect(0, 0, c.width(), c.height());
    })
}

fn header(color: Color, width: i32, height: i32) -> Component {
    let c = corner(color);
    c.set_preferred_size(Some(Dimension::new(scale(width), scale(height))));
    c
}

/// Creates a focusable component without content that paints a dotted border.
fn empty_view() -> Component {
    let c = painted_component(0, 0, |g, c| {
        g.set_color(Color::RED);
        let (x2, y2) = (c.width() - 1, c.height() - 1);
        for x in (0..=x2).step_by(4) {
            g.fill_rect(x, 0, 1, 1);
            g.fill_rect(x, y2, 1, 1);
        }
        for y in (0..=y2).step_by(4) {
            g.fill_rect(0, y, 1, 1);
            g.fill_rect(x2, y, 1, 1);
        }
    });
    c.set_focusable(true);
    flatlaf::ui::add_event_handler(
        c,
        Rc::new(|c, e| {
            if matches!(e, Event::Mouse(m) if m.kind == MouseEventKind::Pressed) {
                c.request_focus();
            }
            false
        }),
    );
    c
}
