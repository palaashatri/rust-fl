//! Shows all supported JIDE components
//! (port of `FlatJideOssTest`, `FlatJideOssContainerTest` and `FlatRangeSliderTest`).
//! The last tab contains components that FlatLaf has no delegates for.
//!
//! Pass `dark` as argument to use a dark theme.

use std::rc::Rc;

use flatlaf::laf::client_properties::TABBED_PANE_TAB_TYPE;
use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::swing::layout::{BorderLayout, GridLayout};
use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::swing::spinner::NumberModel;
use flatlaf::swing::tree::DefaultTreeModel;
use flatlaf::swing::window;
use flatlaf::swing::constants::{BOTTOM, HORIZONTAL, LEFT, RIGHT, TOP, VERTICAL};
use flatlaf::ui::border::EmptyBorder;
use flatlaf::{ui_manager, Color, Component, Dimension, Insets, Value};
use flatlaf::swing::option_pane;
use flatlaf::ui::flat_ui_utils::WEST;
use flatlaf_jide_oss::dialog::{DialogPage, JideOptionPane, MultiplePageDialog, PageList, PageStyle};
use flatlaf_jide_oss::hints::{IntelliHints, ListDataHints};
use flatlaf_jide_oss::*;

fn main() {
    flatlaf_winit::run(|| {
        flatlaf_jide_oss::install();
        if std::env::args().nth(1).as_deref() == Some("dark") {
            FlatDarkLaf::setup();
        } else {
            FlatLightLaf::setup();
        }
        let tabs = Component::tabbed_pane();
        tabs.add_tab("Components", components());
        tabs.add_tab("JideTabbedPane", tabbed_panes());
        tabs.add_tab("RangeSlider", range_sliders());
        tabs.add_tab("CheckBoxTree and CheckBoxList", check_boxes());
        tabs.add_tab("More components", more_components());
        let f = window::frame("JIDE Test");
        window::set_close_operation(f, window::CloseOperation::Exit);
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
fn disabled_label(p: Component, text: &str, constraints: &str) {
    let l = Component::label(text);
    l.set_enabled(false);
    p.add_to(l, constraints);
}
fn check(p: Component, text: &str, selected: bool, constraints: &str, f: impl Fn(bool) + 'static) {
    let c = Component::check_box(text);
    c.set_selected(selected);
    c.on_action(move |c| f(c.is_selected()));
    p.add_to(c, constraints);
}
fn combo<T: Copy + 'static>(p: Component, items: &'static [(&'static str, T)], constraints: &str, f: impl Fn(T) + 'static) {
    let c = Component::combo_box(items.iter().map(|i| i.0));
    c.on_action(move |c| {
        if let Some((_, v)) = c.selected_index().and_then(|i| items.get(i)) {
            f(*v);
        }
    });
    p.add_to(c, constraints);
}

//---- components -------------------------------------------------------------

const STYLES: [(&str, ButtonStyle); 4] =
    [("TOOLBAR", ButtonStyle::Toolbar), ("TOOLBOX", ButtonStyle::Toolbox), ("FLAT", ButtonStyle::Flat), ("HYPERLINK", ButtonStyle::Hyperlink)];

/// All components that are changed by the check boxes.
#[derive(Default)]
struct All {
    buttons: Vec<JideButton>,
    split_buttons: Vec<JideSplitButton>,
    labels: Vec<JideLabel>,
}

impl All {
    fn components(&self) -> impl Iterator<Item = Component> + '_ {
        let buttons = self.buttons.iter().map(|b| b.component());
        buttons.chain(self.split_buttons.iter().map(|b| b.component())).chain(self.labels.iter().map(|l| l.component()))
    }
}

fn html_text(text: &str, html: bool) -> String {
    let (prefix, suffix) = ("<html>", " <i>italic</i></html>");
    let plain = text.strip_prefix(prefix).and_then(|t| t.strip_suffix(suffix)).unwrap_or(text);
    if html {
        format!("{prefix}{plain}{suffix}")
    } else {
        plain.to_string()
    }
}

fn components() -> Component {
    let p = Component::panel(MigLayout::new("insets dialog,hidemode 3", "[][left][fill][fill][fill]", "[][][]para[][][][]para[][][][]para[][]"));
    let mut all = All::default();

    // popups
    label(p, "JidePopup:", "cell 0 0");
    let b = Component::button("show JidePopup");
    let popup = JidePopup::new();
    popup.set_movable(true);
    let content = popup.content_pane();
    content.set_layout(Some(MigLayout::new("", "", "")));
    content.add(Component::label("Name:"));
    content.add(Component::text_field("", 20));
    b.on_action(move |b| popup.show_popup(b));
    p.add_to(b, "cell 1 0,growx");
    label(p, "JidePopupMenu:", "cell 0 1");
    let b = Component::button("show JidePopupMenu");
    b.on_action(|b| {
        let menu = popup_menu();
        for i in 1..=100 {
            menu.add(Component::menu_item(&format!("menu item {i}")));
        }
        menu.show_popup(b, 0, b.height());
    });
    p.add_to(b, "cell 1 1,growx");

    label(p, "TristateCheckBox:", "cell 0 2");
    let t = TristateCheckBox::new("three states");
    let state = Component::label("Unselected");
    state.set_enabled(false);
    p.add_to(t.component(), "cell 1 2");
    t.component().on_action(move |_| state.set_text(&format!("{:?}", t.state())));
    p.add_to(state, "cell 2 2");

    // buttons
    let mut row = 3;
    for toggle in [false, true] {
        let name = if toggle { "JideToggleButton" } else { "JideButton" };
        let new = if toggle { JideButton::toggle } else { JideButton::new };
        for selected in [false, true] {
            if selected {
                disabled_label(p, "selected", &format!("cell 0 {row},alignx right,growx 0"));
            } else {
                label(p, &format!("{name}:"), &format!("cell 0 {row}"));
            }
            let cell = format!("cell 1 {row} 3 1");
            for (text, style) in STYLES {
                let b = new(text);
                b.set_button_style(style);
                b.set_selected(selected);
                p.add_to(b.component(), &cell);
                all.buttons.push(b);
            }
            let bar = Component::tool_bar(HORIZONTAL);
            let b = new(name);
            b.set_selected(selected);
            bar.add(b.component());
            all.buttons.push(b);
            let b = if toggle { Component::toggle_button("JToggleButton") } else { Component::button("JButton") };
            b.set_selected(selected && toggle);
            bar.add(b);
            p.add_to(bar, &cell);
            row += 1;
        }
    }
    for toggle in [false, true] {
        let name = if toggle { "JideToggleSplitButton" } else { "JideSplitButton" };
        for selected in [false, true] {
            if selected {
                disabled_label(p, "selected", &format!("cell 0 {row},alignx right,growx 0"));
            } else {
                label(p, &format!("{name}:"), &format!("cell 0 {row}"));
            }
            for (text, style) in &STYLES[..3] {
                let b = if toggle { JideSplitButton::toggle(text) } else { JideSplitButton::new(text) };
                b.set_button_style(*style);
                b.set_button_selected(selected);
                for i in 1..=3 {
                    b.add_item(Component::menu_item(&format!("Item {i}")));
                }
                p.add_to(b.component(), &format!("cell 1 {row} 3 1"));
                all.split_buttons.push(b);
            }
            row += 1;
        }
    }

    // labels
    label(p, "JideLabel:", "cell 0 11");
    label(p, "StyledLabel:", "cell 0 12");
    for enabled in [true, false] {
        let text = if enabled { "enabled" } else { "disabled" };
        let l = JideLabel::new(text);
        l.set_enabled(enabled);
        p.add_to(l.component(), "cell 1 11");
        all.labels.push(l);
        let l = StyledLabel::new(text);
        l.set_enabled(enabled);
        p.add_to(l.component(), "cell 1 12");
    }
    let l = StyledLabel::new("bold colored");
    l.set_style_ranges(vec![StyleRange::new(0, 4).font_style(1), StyleRange::new(5, 7).color(Color::rgb(220, 0, 0))]);
    p.add_to(l.component(), "cell 1 12");

    // options
    let all = Rc::new(all);
    let a = all.clone();
    check(p, "vertical", false, "cell 4 3", move |v| {
        let o = if v { VERTICAL } else { HORIZONTAL };
        a.buttons.iter().for_each(|b| b.set_orientation(o));
        a.split_buttons.iter().for_each(|b| b.set_orientation(o));
        a.labels.iter().for_each(|b| b.set_orientation(o));
    });
    let a = all.clone();
    check(p, "clockwise", true, "cell 4 3", move |v| a.labels.iter().for_each(|b| b.set_clockwise(v)));
    let a = all.clone();
    check(p, "icon", false, "cell 4 4", move |v| {
        let icon = v.then(|| ui_manager::get_icon("Tree.closedIcon")).flatten();
        a.components().for_each(|c| c.set_icon(icon.clone()));
    });
    let a = all.clone();
    check(p, "HTML", false, "cell 4 4", move |v| a.components().for_each(|c| c.set_text(&html_text(&c.text(), v))));
    let a = all.clone();
    check(p, "always dropdown", false, "cell 4 7", move |v| a.split_buttons.iter().for_each(|b| b.set_always_dropdown(v)));
    check(p, "button enabled", true, "cell 4 8", move |v| all.split_buttons.iter().for_each(|b| b.set_button_enabled(v)));
    p
}

//---- tabbed panes -----------------------------------------------------------

type Panes = Rc<[JideTabbedPane]>;

fn set_tab_count(t: &JideTabbedPane, count: usize) {
    while t.tab_count() > count {
        t.remove_tab(t.tab_count() - 1);
    }
    for i in t.tab_count()..count {
        let content = Component::panel(MigLayout::new("align center center", "[fill][fill][fill]", "[fill]"));
        content.set_opaque(false);
        content.add_to(Component::label(&format!("Content of tab {}", i + 1)), "cell 0 0");
        content.add_to(Component::text_field("some text", 0), "cell 1 0");
        content.add_to(Component::button("..."), "cell 2 0");
        t.add_tab(&if i == 1 { "Second Tab".to_string() } else { format!("Tab {}", i + 1) }, content);
        if i == 2 {
            t.set_tab_enabled_at(i, false);
            t.set_tab_title_at(i, Some("Disabled"));
        }
    }
}

fn tabbed_panes() -> Component {
    let panes: Panes = [TOP, BOTTOM, LEFT, RIGHT]
        .into_iter()
        .map(|placement| {
            let t = JideTabbedPane::new();
            t.set_tab_placement(placement);
            set_tab_count(&t, 4);
            t
        })
        .collect();
    let grid = Component::panel(GridLayout::new(2, 2, 10, 10));
    for i in [0, 2, 1, 3] {
        panes[i].set_preferred_size(Some(Dimension::new(400, 200)));
        grid.add(panes[i].component());
    }

    let c = Component::panel(MigLayout::new("insets 0,hidemode 3", "[][][]", "[][][][][][]para[][][]"));
    // Adds a check box that changes a property of all tabbed panes.
    let option = |text: &str, selected: bool, cell: &str, f: fn(&JideTabbedPane, bool)| {
        let panes = panes.clone();
        check(c, text, selected, cell, move |v| panes.iter().for_each(|t| f(t, v)));
    };
    label(c, "Tab count:", "cell 0 0");
    let count = Component::spinner(Rc::new(NumberModel::int(4, Some(0), None, 1)));
    let ps = panes.clone();
    count.on_change(move |s| {
        let n = s.spinner_value().as_int().unwrap_or(0) as usize;
        ps.iter().for_each(|t| set_tab_count(t, n));
    });
    c.add_to(count, "cell 1 0,width 80");
    label(c, "Tab placement:", "cell 0 1");
    let ps = panes.clone();
    combo(c, &[("default", None), ("top", Some(TOP)), ("bottom", Some(BOTTOM)), ("left", Some(LEFT)), ("right", Some(RIGHT))], "cell 1 1", move |v| {
        for (t, default) in ps.iter().zip([TOP, BOTTOM, LEFT, RIGHT]) {
            t.set_tab_placement(v.unwrap_or(default));
        }
    });
    label(c, "Tab alignment:", "cell 0 2");
    let ps = panes.clone();
    combo(c, &[("leading", false), ("center", true)], "cell 1 2", move |v| ps.iter().for_each(|t| t.set_center_tabs(v)));
    label(c, "Tab resize mode:", "cell 0 3");
    let ps = panes.clone();
    let modes = &[
        ("none", TabResizeMode::None),
        ("fit", TabResizeMode::Fit),
        ("fixed", TabResizeMode::Fixed),
        ("compressed", TabResizeMode::Compressed),
    ];
    combo(c, modes, "cell 1 3", move |v| ps.iter().for_each(|t| t.set_tab_resize_mode(v)));
    label(c, "Tab type:", "cell 0 4");
    let ps = panes.clone();
    combo(c, &[("default", None), ("underlined", Some("underlined")), ("card", Some("card"))], "cell 1 4", move |v| {
        ps.iter().for_each(|t| t.put_client_property(TABBED_PANE_TAB_TYPE, v.map_or(Value::Null, Value::str)));
    });

    option("Use scroll layout", true, "cell 2 0", |t, v| t.set_tab_layout_policy(v as i32));
    option("HTML", false, "cell 2 0", |t, v| {
        if t.tab_count() > 0 {
            t.set_tab_title_at(0, Some(if v { "<html><b>Bold</b> Tab<br>Second <i>Line</i> 1" } else { "Tab 1" }));
        }
    });
    option("Tab back/foreground", false, "cell 2 1", |t, v| {
        let red = v.then_some(Color::rgb(255, 0, 0));
        t.set_tab_background_at(0, red);
        t.set_tab_foreground_at(1, red);
    });
    option("Tab icons", false, "cell 2 1", |t, v| {
        for i in 0..t.tab_count() {
            t.set_tab_icon_at(i, v.then(|| ui_manager::get_icon(if i % 2 == 0 { "Tree.closedIcon" } else { "Tree.leafIcon" })).flatten());
        }
    });
    option("Tabs closable", false, "cell 2 2", JideTabbedPane::set_show_close_button);
    option("on tab", false, "cell 2 2", JideTabbedPane::set_show_close_button_on_tab);
    option("show on selected", false, "cell 2 3", JideTabbedPane::set_show_close_button_on_selected_tab);
    option("show on hover", false, "cell 2 3", JideTabbedPane::set_show_close_button_on_mouse_over);
    option("Second tab closable", true, "cell 2 4", |t, v| t.set_tab_closable_at(1, v));

    option("Leading component", false, "cell 0 6", |t, v| t.set_tab_leading_component(v.then(|| edge("L", Color::rgb(0, 255, 255)))));
    option("Trailing component", false, "cell 1 6", |t, v| t.set_tab_trailing_component(v.then(|| edge("Trailing", Color::rgb(255, 200, 0)))));
    option("Tab area insets (5,5,10,10)", false, "cell 2 6", |t, v| t.set_tab_area_insets(v.then(|| Insets::new(5, 5, 10, 10))));
    option("Bold active tab", false, "cell 0 7", JideTabbedPane::set_bold_active_tab);
    option("Show tab buttons always", false, "cell 1 7", JideTabbedPane::set_show_tab_buttons);
    option("Smaller tab insets (2,2,2,2)", false, "cell 2 7", |t, v| t.set_tab_insets(v.then(|| Insets::new(2, 2, 2, 2))));
    option("Show gripper", false, "cell 0 8", JideTabbedPane::set_show_gripper);
    option("Tab editing allowed", false, "cell 1 8", JideTabbedPane::set_tab_editing_allowed);
    option("Hide tab area with one tab", false, "cell 2 8", JideTabbedPane::set_hide_one_tab);

    let p = Component::panel(BorderLayout::new(0, 15));
    p.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(10, 10, 10, 10)))));
    p.add_to(grid, "Center");
    p.add_to(c, "South");
    p
}

fn edge(text: &str, color: Color) -> Component {
    let l = Component::label(text);
    l.set_opaque(true);
    l.set_background(Some(color));
    l.set_foreground(Some(Color::rgb(0, 0, 0)));
    l.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(4, 4, 4, 4)))));
    l
}

//---- range sliders ----------------------------------------------------------

fn range_sliders() -> Component {
    let p = Component::panel(MigLayout::new("insets dialog,hidemode 3", "[left][240,left][fill]", "[center][][][][grow,fill][]"));
    label(p, "Horizontal", "cell 0 0");
    label(p, "Vertical", "cell 0 4,aligny top,growy 0");
    let value = Component::label("slider value");
    let mut with_ticks = Vec::new();
    let mut all = Vec::new();
    let mut row = 0;
    for orientation in [HORIZONTAL, VERTICAL] {
        for ticks in [true, false] {
            let range = RangeSlider::new(0, 100, 30, 80);
            range.set_orientation(orientation);
            let range_component = range.component();
            range_component.on_change(move |c| {
                value.set_text(&format!("{} - {}  {}", range.low_value(), range.high_value(), c.range().adjusting));
            });
            let slider = Component::slider(orientation, 0, 100, 30);
            slider.on_change(move |c| value.set_text(&format!("{}  {}", c.value(), c.range().adjusting)));
            for s in [range_component, slider] {
                if ticks {
                    set(&[s], &[("majorTickSpacing", Value::Int(10)), ("minorTickSpacing", Value::Int(5))]);
                    set(&[s], &[("paintTicks", Value::Bool(true)), ("paintLabels", Value::Bool(true))]);
                    with_ticks.push(s);
                }
                all.push(s);
                if orientation == HORIZONTAL {
                    p.add_to(s, &format!("cell 1 {row},growx"));
                    row += 1;
                } else {
                    p.add_to(s, "cell 1 4,alignx left,growx 0");
                }
            }
        }
    }
    let ticks: Rc<[Component]> = with_ticks.into();
    for (text, name) in [("PaintTicks", "paintTicks"), ("PaintLabels", "paintLabels")] {
        let ticks = ticks.clone();
        check(p, text, true, "cell 0 5 3 1", move |v| set(&ticks, &[(name, Value::Bool(v))]));
    }
    check(p, "snap to ticks", false, "cell 0 5 3 1", move |v| set(&all, &[("snapToTicks", Value::Bool(v))]));
    for (name, value) in [("majorTickSpacing", 10), ("minorTickSpacing", 5)] {
        let s = Component::spinner(Rc::new(NumberModel::int(value, Some(0), Some(100), 5)));
        let ticks = ticks.clone();
        s.on_change(move |s| set(&ticks, &[(name, s.spinner_value())]));
        p.add_to(s, "cell 0 5 3 1");
    }
    p.add_to(value, "cell 0 5 3 1");
    p
}

fn set(sliders: &[Component], props: &[(&'static str, Value)]) {
    for s in sliders {
        for (name, value) in props {
            s.set_prop(name, value.clone());
        }
        s.revalidate();
        s.repaint();
    }
}

fn check_boxes() -> Component {
    let p = Component::panel(MigLayout::new("insets dialog", "[grow,fill][grow,fill]", "[][grow,fill][]"));
    label(p, "CheckBoxTree:", "cell 0 0");
    let model = DefaultTreeModel::new("Root");
    let mut checked = Vec::new();
    for folder in ["Fruits", "Vegetables"] {
        let node = model.add(0, folder);
        checked = (1..=3).map(|i| model.add(node, format!("{folder} {i}"))).collect();
    }
    let tree = CheckBoxTree::new(Rc::new(model));
    for row in [2, 1] {
        tree.component().expand_row(row);
    }
    tree.set_checked_nodes(&checked[..2]);
    p.add_to(Component::scroll_pane(tree.component()), "cell 0 1");

    label(p, "CheckBoxList:", "cell 1 0");
    let list = CheckBoxList::new((1..=10).map(|i| format!("Item {i}")));
    list.set_checked_indices(&[1, 3]);
    p.add_to(Component::scroll_pane(list.component()), "cell 1 1");

    let (t, l) = (tree.clone(), list.clone());
    check(p, "Click in check box only", true, "cell 0 2", move |v| {
        t.set_click_in_check_box_only(v);
        l.set_click_in_check_box_only(v);
    });
    let t = tree.clone();
    check(p, "Check children with parent (dig in)", true, "cell 0 2", move |v| t.set_dig_in(v));
    check(p, "Check boxes enabled", true, "cell 1 2", move |v| {
        tree.set_check_box_enabled(v);
        list.set_check_box_enabled(v);
    });
    p
}

fn more_components() -> Component {
    let content = Component::panel(MigLayout::new("insets dialog", "[][grow,fill]", "[]"));

    label(content, "IntelliHints:", "");
    let hints = Component::text_field("", 20);
    hints.put_client_property("JTextField.placeholderText", Value::str("type a, b or c"));
    IntelliHints::new(hints, ListDataHints::new(["Amsterdam", "Athens", "Barcelona", "Berlin", "Copenhagen"]));
    content.add_to(hints, "wrap");

    label(content, "Overlayable:", "");
    let field = Component::text_field("", 20);
    content.add_to(Overlayable::with_overlay(field, Component::label("overlay"), OverlayLocation::Center).component(), "wrap");

    label(content, "AutoCompletionComboBox:", "");
    let combo = Component::combo_box(["Apple", "Apricot", "Banana", "Cherry"].map(Value::str).to_vec());
    combo.set_prop("editable", true);
    AutoCompletion::for_combo_box(combo);
    content.add_to(combo, "wrap");

    label(content, "Searchable (type to search):", "top");
    let list = Component::list(["Alpha", "Beta", "Delta", "Gamma", "Omega"].map(Value::str).to_vec());
    install_searchable(list);
    content.add_to(Component::scroll_pane(list), "h 110!,wrap");

    label(content, "Calculator:", "top");
    content.add_to(Calculator::new().component(), "growx 0,wrap");

    let folder = Component::button("FolderChooser...");
    folder.on_action(|b| {
        FolderChooser::new(None).show_dialog(b.window(), "Select folder", |_| {});
    });
    let options = Component::button("JideOptionPane...");
    options.on_action(|b| {
        let p = JideOptionPane::new("The file could not be saved.", option_pane::ERROR_MESSAGE, option_pane::OK_CANCEL_OPTION);
        p.set_title("Error");
        p.set_details_text("The disk is full.");
        p.show_dialog(b.window(), "Save", |_| {});
    });
    let pages = Component::button("MultiplePageDialog...");
    pages.on_action(|b| {
        let mut l = PageList::new();
        for title in ["General", "Editor", "Network"] {
            l.append(DialogPage::lazy(title, |p| {
                p.add_to(Component::label(&format!("Page {}", p.title())), "Center");
            }));
        }
        let d = MultiplePageDialog::new(b.window(), "Options", true, PageStyle::List, l);
        d.dialog().component().set_size(450, 300);
        d.show();
    });
    content.add_to(folder, "span 2,split 3");
    content.add_to(options, "");
    content.add_to(pages, "");

    // the side pane only shows the titles; the application shows the component of the selected item
    let p = Component::panel(BorderLayout::new(0, 0));
    let west = Component::panel(BorderLayout::new(0, 0));
    let page = |text: &str| Some(Component::scroll_pane(Component::text_area(text, 5, 15)));
    let group = SidePaneGroup::new([SidePaneItem::new("Files", None, page("Files")), SidePaneItem::new("Search", None, page("Search"))]);
    group.add_listener(move |g, e| {
        let (SidePaneEvent::TabSelected(i) | SidePaneEvent::TabDeselected(i)) = e;
        if let Some(c) = g.items().get(i).and_then(|item| item.component) {
            match e {
                SidePaneEvent::TabSelected(_) => west.add_to(c, "Center"),
                SidePaneEvent::TabDeselected(_) => west.remove(c),
            };
            west.revalidate();
            west.repaint();
        }
    });
    let side = SidePane::new(WEST);
    side.add_group(&group);
    west.add_to(side.component(), "West");
    p.add_to(west, "West");
    let split = JideSplitPane::new(HORIZONTAL);
    split.set_show_gripper(true);
    split.add_pane(content);
    split.add_pane(MultilineLabel::new("MultilineLabel in the second pane of a JideSplitPane. The text is wrapped to the width of the pane.").component());
    p.add_to(split.component(), "Center");
    p
}
