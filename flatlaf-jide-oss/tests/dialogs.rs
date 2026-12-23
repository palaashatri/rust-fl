//! Tests for calculator, styled texts, side pane, menus, dialogs, folder chooser and helpers.

mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::*;
use flatlaf::graphics::Graphics2D;
use flatlaf::icons::{FlatIcon, Icon};
use flatlaf::swing::layout::{BorderLayout, FlowAlign, FlowLayout, GridLayout};
use flatlaf::swing::option_pane;
use flatlaf::swing::{input, window};
use flatlaf::ui::event::MouseButton;
use flatlaf::ui::flat_ui_utils::{EAST, NORTH, WEST};
use flatlaf::ui::{focus, popup};
use flatlaf::{Color, Component, Dimension, Font, Point};
use flatlaf_jide_oss::dialog::*;
use flatlaf_jide_oss::support::{arrow_key_navigation, auto_repeat, click_through_label, select_all, selectable_list, sticky};
use flatlaf_jide_oss::*;

fn icon(color: Color) -> Rc<dyn Icon> {
    Rc::new(FlatIcon::new("test", 16, 16, Some(color), |_, g: &mut Graphics2D| g.fill_rect(2, 2, 12, 12)))
}

#[test]
fn calculator() {
    setup();
    // input (c = clear, n = change sign, b = backspace) and display after each character
    let cases: &[(&str, &str)] = &[
        ("12+3=", "1 12 12 3 15"),
        ("12+3*2=", "1 12 12 3 15 2 30"),
        ("5/0=1", "5 5 0 E E"),
        ("1.5.2+1=", "1 1. 1.5 1.5 1.52 1.52 1 2.52"),
        ("9-=", "9 9 0"),
        ("2*3==", "2 2 3 6 18"),
        ("7nb", "7 -7 -"),
        ("12bbb4", "1 12 1   4"),
        ("0.1+0.2=", "0 0. 0.1 0.1 0 0. 0.2 0.30000000000000004"),
        ("2+3=4", "2 2 3 5 4"),
        ("2+3=+4=", "2 2 3 5 5 4 9"),
        ("5n+2=", "5 -5 -5 2 -3"),
        ("2+-3=", "2 2 2 3 5"),
        ("007", "0 00 007"),
    ];
    for (keys, expected) in cases {
        let c = Calculator::new();
        let mut display = Vec::new();
        for k in keys.chars() {
            c.input(match k {
                'n' => CHAR_NEGATIVE,
                'b' => CHAR_BACKSPACE,
                k => k,
            });
            display.push(c.display_text());
        }
        assert_eq!(display.join(" "), *expected, "{keys}");
    }

    let c = Calculator::new();
    assert_eq!(c.preferred_size(), Dimension::new(102, 128));
    assert_eq!(c.display_text(), "");
    c.input('=');
    assert_eq!(c.display_text(), "");
    c.input('1');
    c.input('/');
    assert_eq!(c.operator(), Some(Operator::Divide));
    c.input('3');
    c.commit();
    assert_eq!(c.result(), 1.0 / 3.0);
    assert!(c.is_result_calculated());
    c.clear();
    assert_eq!(c.display_text(), "0");

    // keyboard and mouse
    let field = Component::text_field("", 10);
    let p = Component::panel(BorderLayout::new(0, 0));
    p.add_to(field, "North");
    p.add_to(c.component(), "Center");
    c.register_keyboard_actions(p);
    let w = show(p, 120, 170);
    let l = Component::label("x");
    l.set_focusable(true);
    p.add_to(l, "South");
    l.request_focus();
    type_text(w, "12+8");
    key(w, "ENTER");
    assert_eq!(c.display_text(), "20");
    w.validate();
    click(c.child(0).unwrap());
    assert_eq!(c.display_text(), "7");
    c.unregister_keyboard_actions(p);
    type_text(w, "1");
    assert_eq!(c.display_text(), "7");
    c.set_display_format(|v| format!("{v:.2}"));
    c.input('/');
    c.input('3');
    c.input('=');
    assert_eq!(c.display_text(), "2.33");
}

#[test]
fn styled_label_builder() {
    setup();
    let parse = |s: &str| {
        let l = StyledLabelBuilder::create_styled_label(s);
        let r = l.style_ranges();
        (l.text(), r)
    };
    let (text, r) = parse("a {b:b} {c:i,f:red,b:#0f0} {d:u:blue,ds} \\{x:y\\}");
    assert_eq!(text, "a b c d {x:y}");
    assert_eq!(r.len(), 3);
    assert_eq!((r[0].start, r[0].length, r[0].font_style), (2, Some(1), Font::BOLD));
    assert_eq!((r[1].font_style, r[1].font_color, r[1].background_color), (Font::ITALIC, Some(Color::RED), Some(Color::rgb(0, 255, 0))));
    assert_eq!((r[2].additional_style, r[2].line_color), (StyleRange::UNDERLINED | StyleRange::DOUBLE_STRIKE_THROUGH, Some(Color::BLUE)));
    // later font styles replace earlier font styles
    let (_, r) = parse("{x:b,f:(1,2,3),i}");
    assert_eq!((r[0].font_style, r[0].font_color), (Font::ITALIC, Some(Color::rgb(1, 2, 3))));
    // only a color
    assert_eq!(parse("{x:orange}").1[0].font_color, Some(Color::ORANGE));
    // not closed
    assert_eq!(parse("a {b:b").0, "a {b:b");
    assert_eq!(StyledLabelBuilder::escape("a {b:c} \\ (d)"), "a \\{b:c} \\\\ (d)");
    assert_eq!(parse(&StyledLabelBuilder::escape("a {b:c} \\ (d)")).0, "a {b:c} \\ (d)");

    let mut b = StyledLabelBuilder::new();
    b.register_format("warn", "b,f:red").add("Disk ").add_format("full", "warn").add_annotated(" {now:warn,u}");
    let l = b.create_label();
    assert_eq!(l.text(), "Disk full now");
    let r = l.style_ranges();
    assert_eq!((r[1].start, r[1].font_style, r[1].additional_style, r[1].font_color), (10, Font::BOLD, StyleRange::UNDERLINED, Some(Color::RED)));

    let tip = styled_tool_tip("{Bold:b} tip");
    assert!(tip.preferred_size().width > 30);
    assert!(tip.border().is_some());
}

#[test]
fn side_pane() {
    setup();
    let g = SidePaneGroup::new([
        SidePaneItem::new("Files", Some(icon(Color::BLUE)), None),
        SidePaneItem::new("Search results", Some(icon(Color::RED)), None),
    ]);
    let g2 = SidePaneGroup::new([SidePaneItem::new("Log", None, Some(Component::label("log")))]);
    let events = Rc::new(RefCell::new(Vec::new()));
    let ev = events.clone();
    g.add_listener(move |_, e| ev.borrow_mut().push(e));
    let p = SidePane::new(WEST);
    p.add_group(&g);
    p.add_group(&g2);
    let content = Component::panel(BorderLayout::new(0, 0));
    content.add_to(p.component(), "West");
    let w = show(content, 200, 300);

    let icon_only = p.item_bounds(0, 0).unwrap();
    assert_eq!(icon_only.height, 16 + 12);
    click_at(w, p.convert_point(Point::new(5, icon_only.y + 5), w));
    assert_eq!(g.selected_index(), Some(0));
    let selected = p.item_bounds(0, 0).unwrap();
    assert!(selected.height > icon_only.height + 50, "{selected:?}");
    // rollover
    let r = p.item_bounds(0, 1).unwrap();
    input::mouse_moved(w, p.convert_point(Point::new(5, r.y + 5), w), 0);
    assert_eq!(g.selected_index(), Some(1));
    assert_eq!(*events.borrow(), [SidePaneEvent::TabSelected(0), SidePaneEvent::TabDeselected(0), SidePaneEvent::TabSelected(1)]);
    shot(w, "jide-side-pane");
    // size does not depend on the selected item
    let h = p.preferred_size().height;
    g.set_selected_index(Some(0));
    assert_eq!(p.preferred_size().height, h);
    assert_eq!(g.longest_title(), "Search results");
    p.set_attached_side(NORTH);
    let d = p.preferred_size();
    assert!(d.width > d.height);
    p.set_attached_side(EAST);
    let c = g2.items()[0].component.unwrap();
    assert!(g2.remove_component(c) && g2.is_empty());
    g.remove(0);
    assert_eq!(g.selected_index(), None);
}

#[test]
fn animations_and_timers() {
    setup();
    let c = Component::button("x");
    let w = show(c, 100, 60);
    let a = Animator::with_steps(c, 20, 5, 3);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    a.add_listener(move |_, e| l.borrow_mut().push(e));
    a.start();
    assert!(a.is_running());
    for _ in 0..8 {
        wait(20);
    }
    use AnimationEvent::*;
    assert_eq!(*log.borrow(), [Started, Frame(3, 0), Frame(3, 1), Frame(3, 2), Frame(3, 3), Ended]);

    let on = Rc::new(RefCell::new(Vec::new()));
    let o = on.clone();
    let f = Flashable::new(move |v| o.borrow_mut().push(v));
    f.set_interval(10);
    f.start_flashing();
    for _ in 0..3 {
        wait(12);
    }
    f.stop_flashing();
    // alternating, and finally off; the number depends on the speed of the machine
    let mut on = on.borrow().clone();
    assert_eq!(on.pop(), Some(false));
    assert!(on.len() >= 3 && on.iter().enumerate().all(|(i, v)| *v == (i % 2 == 0)), "{on:?}");

    // the action is repeated, and also invoked when the button is released
    let n = Rc::new(Cell::new(0));
    let m = n.clone();
    c.on_action(move |_| m.set(m.get() + 1));
    auto_repeat::install_with_delays(c, 20, 300);
    let p = center(c);
    input::mouse_pressed(w, p, MouseButton::Left, 0);
    wait(30);
    assert_eq!(n.get(), 0);
    wait(300);
    for _ in 0..4 {
        wait(25);
    }
    let repeated = n.get();
    assert!(repeated >= 2, "{repeated}");
    input::mouse_released(w, p, MouseButton::Left, 0);
    assert_eq!(n.get(), repeated + 1);
    wait(50);
    assert_eq!(n.get(), repeated + 1);
}

#[test]
fn list_helpers() {
    setup();
    let (a, b) = (Component::list(["a", "b", "c"]), Component::list(["x", "y"]));
    let g = SelectionGroup::new();
    g.add(a);
    g.add(b);
    a.set_selected_index(Some(1));
    b.set_selected_index(Some(0));
    assert_eq!((a.selected_index(), b.selected_index()), (None, Some(0)));
    a.set_selected_index(Some(2));
    assert_eq!((a.selected_index(), b.selected_index()), (Some(2), None));

    let w = show(a, 100, 100);
    sticky::install(a);
    input::mouse_moved(w, a.convert_point(Point::new(5, 5), w), 0);
    assert_eq!(a.selected_index(), Some(0));
    sticky::uninstall(a);
    input::mouse_moved(w, a.convert_point(Point::new(5, 25), w), 0);
    assert_eq!(a.selected_index(), Some(0));

    // auto-scrolling
    let directions = Rc::new(RefCell::new(Vec::new()));
    let selections = Rc::new(Cell::new(0));
    let (d, s) = (directions.clone(), selections.clone());
    let auto = AutoScroll::install(a, true, move |x| d.borrow_mut().push(x), move |_, _| s.set(s.get() + 1));
    auto.set_interval(10);
    let start = a.convert_point(Point::new(5, 5), w);
    input::mouse_pressed(w, start, MouseButton::Left, 0);
    input::mouse_moved(w, Point::new(start.x, start.y + 5), 0);
    assert_eq!(selections.get(), 2);
    input::mouse_moved(w, Point::new(start.x, start.y - 50), 0);
    assert_eq!(auto.scroll_direction(), Some(AutoScrollDirection::Up));
    wait(15);
    input::mouse_released(w, start, MouseButton::Left, 0);
    assert!(!auto.is_auto_scrolling());
    assert_eq!(*directions.borrow(), [AutoScrollDirection::Up]);

    let items = Rc::new(RefCell::new(vec![Selectable::new("one"), Selectable { selected: true, ..Selectable::new("two") }, Selectable { enabled: false, ..Selectable::new("three") }]));
    let l = selectable_list(items.clone());
    assert_eq!(l.checked_indices(), [1]);
    l.set_checked(0, true);
    l.set_checked(1, false);
    assert_eq!(items.borrow().iter().map(|i| i.selected).collect::<Vec<_>>(), [true, false, false]);

    let h = NavigationHelper::install(b);
    let w = show(b, 100, 100);
    b.list_selection().clear();
    input::mouse_moved(w, b.convert_point(Point::new(5, 5), w), 0);
    assert_eq!(h.rollover_row(), Some(0));
    input::mouse_left(w);
    assert_eq!(h.rollover_row(), None);
}

#[test]
fn text_helpers() {
    setup();
    let p = Component::panel(GridLayout::new(2, 2, 0, 0));
    let fields: Vec<Component> = ["one", "two", "three", "four"].iter().map(|t| Component::text_field(t, 5)).collect();
    fields.iter().for_each(|f| p.add(*f));
    show(p, 200, 80);
    fields[3].request_focus();
    select_all::install(p, true);
    fields[0].request_focus();
    assert_eq!(fields[0].selected_text().as_deref(), Some("one"));
    fields[0].select(0, 0);
    fields[1].request_focus();
    fields[0].request_focus();
    assert_eq!(fields[0].selected_text(), None);

    // Buttons, because text fields use all arrow keys on macOS. Keys that are used by the focused component do not move the focus.
    let buttons: Vec<Component> = ["one", "two", "three", "four"].iter().map(|t| Component::button(t)).collect();
    let bp = Component::panel(GridLayout::new(2, 2, 0, 0));
    buttons.iter().for_each(|b| bp.add(*b));
    let bw = show(bp, 200, 80);
    buttons[0].request_focus();
    arrow_key_navigation::install_with(bp, &["UP", "DOWN"], |_| true);
    key(bw, "DOWN");
    assert_eq!(focus::focus_owner(), Some(buttons[2]));
    key(bw, "UP");
    assert_eq!(focus::focus_owner(), Some(buttons[0]));
    arrow_key_navigation::uninstall(bp);
    key(bw, "DOWN");
    assert_eq!(focus::focus_owner(), Some(buttons[0]));

    // edits with a short time between them are undone together
    let t = fields[0];
    let u = DelayUndoManager::with_delay(t, 10_000);
    let doc = t.document().unwrap();
    doc.insert(3, "x y");
    doc.remove(0, 1);
    u.commit();
    doc.insert(0, "Z");
    assert_eq!(t.text(), "Znex y");
    u.undo();
    assert_eq!(t.text(), "nex y");
    u.undo();
    assert_eq!(t.text(), "one");
    assert!(!u.can_undo() && u.can_redo());
    u.redo();
    assert_eq!(t.text(), "nex y");

    let undo = Rc::new(UndoableSupport::new());
    let v = Rc::new(Cell::new(0));
    let set = |to: i32| {
        let from = v.replace(to);
        let (a, b) = (v.clone(), v.clone());
        undo.add_edit("Change", move || a.set(from), move || b.set(to));
    };
    set(1);
    undo.begin_compound_edit();
    set(2);
    set(3);
    undo.end_compound_edit("Both");
    assert_eq!(undo.undo_name().as_deref(), Some("Both"));
    undo.undo();
    assert_eq!(v.get(), 1);
    undo.redo();
    assert_eq!(v.get(), 3);
    undo.undo();
    undo.undo();
    assert_eq!((v.get(), undo.can_undo(), undo.can_redo()), (0, false, true));
}

#[test]
fn utilities() {
    setup();
    let c = Component::label("center");
    let p = ui_utils::create_center_panel(c);
    p.set_size(200, 100);
    p.validate();
    assert_eq!(c.x(), (200 - c.width()) / 2);
    let left = Component::label("left");
    let p = ui_utils::create_left_panel(left);
    p.set_size(200, 100);
    p.validate();
    assert_eq!((left.width(), left.height()), (left.preferred_size().width, 100));

    let (a, b, d) = (Component::button("a"), Component::button("b"), Component::button("d"));
    b.set_enabled(false);
    d.set_name(Some("last"));
    let p = Component::panel(FlowLayout::new(FlowAlign::Leading, 0, 0));
    [a, b, d].iter().for_each(|c| p.add(*c));
    ui_utils::set_enabled_recursively(p, false);
    assert!(!a.is_enabled() && !p.is_enabled());
    ui_utils::set_enabled_recursively(p, true);
    assert!(a.is_enabled() && !b.is_enabled() && d.is_enabled());
    assert_eq!(ui_utils::find_first_by_name(p, "last"), Some(d));

    let w = show(p, 200, 60);
    a.request_focus();
    ui_utils::remove_from_parent_with_focus_transfer(a);
    assert_eq!(focus::focus_owner(), Some(d));
    let r = ui_utils::ensure_on_screen(w, flatlaf::Rectangle::new(-50, -20, 100, 50));
    assert_eq!((r.width, r.height), (100, 50));
    assert!(r.x >= 0 || popup::screen_bounds(w).x < 0);

    let m = popup_menu();
    ui_utils::add_separator_if_necessary(m);
    assert_eq!(m.child_count(), 0);
    m.add_separator();
    m.add(Component::menu_item("a"));
    m.add_separator();
    m.add_separator();
    m.add(Component::menu_item("b"));
    m.add_separator();
    ui_utils::remove_extra_separators(m);
    assert_eq!(m.child_count(), 3);

    // synchronized scrolling
    let area = || Component::scroll_pane(Component::text_area(&"line\n".repeat(50), 5, 10));
    let (s1, s2) = (area(), area());
    let p = Component::panel(GridLayout::new(1, 2, 0, 0));
    p.add(s1);
    p.add(s2);
    show(p, 300, 100);
    ui_utils::synchronize_view(s1, s2, false, true);
    ui_utils::synchronize_view(s2, s1, false, true);
    s1.set_view_position(Point::new(0, 100));
    assert_eq!(s2.view_position().y, 100);
    s2.set_view_position(Point::new(0, 40));
    assert_eq!(s1.view_position().y, 40);
    ui_utils::unsynchronize_view(s1, s2);
    s1.set_view_position(Point::new(0, 0));
    assert_eq!(s2.view_position().y, 40);

    let (label, check) = (Component::label("text"), Component::check_box("check"));
    let through = click_through_label("click", check);
    let p = Component::panel(FlowLayout::new(FlowAlign::Leading, 5, 5));
    [label, check, through].iter().for_each(|c| p.add(*c));
    show(p, 300, 60);
    click(through);
    assert!(check.is_selected());
}

#[test]
fn menus() {
    setup();
    let bar = Component::menu_bar();
    let m = JideMenu::new("Recent files");
    let n = Rc::new(Cell::new(0));
    let c = n.clone();
    m.set_menu_creator(move |p| {
        c.set(c.get() + 1);
        for i in 0..20 {
            p.add(Component::menu_item(&format!("File {i}")));
        }
    });
    m.set_popup_menu_customizer(|p| set_visible_menu_item_count(p, 5));
    m.set_popup_horizontal_alignment(PopupAlignment::Right);
    bar.add(m.component());
    let w = window::frame("Test");
    window::set_menu_bar(w, Some(bar));
    w.set_size(500, 600);
    window::show(w);
    window::set_active(Some(w));
    click(m.component());
    let popup_menu = m.popup_menu();
    assert!(popup_menu.is_popup_visible());
    assert_eq!(n.get(), 2);
    assert_eq!(popup_menu.child_count(), 20);
    let p = popup::popups(w).pop().unwrap();
    let item = popup_menu.child(0).unwrap().preferred_size().height;
    assert!(p.contents().height() <= 5 * item + popup_menu.insets().height() + 10, "{}", p.contents().height());
    popup_menu.hide_popup();
}

#[test]
fn overview() {
    setup();
    let text = Component::text_area(&"some text in a line\n".repeat(100), 10, 30);
    let sp = Component::scroll_pane(text);
    let corner = corner_scroller(sp);
    assert_eq!(corner.preferred_size(), Dimension::new(22, 22));
    let w = show(sp, 300, 200);
    let o = ScrollPaneOverview::new(sp, sp);
    o.display();
    assert!(o.is_displayed());
    assert!(o.width() <= 200 && o.height() == 200, "{:?}", o.size());
    let before = o.selection();
    assert_eq!((before.x, before.y), (0, 0));
    // drag to the end
    flatlaf::ui::dispatch_event(o.component(), &mouse_event(o.component(), 5, 199));
    let vp = sp.viewport().unwrap();
    assert_eq!(sp.view_position().y, text.height() - vp.height());
    shot(w, "jide-overview");
    assert_eq!(o.selection().y + o.selection().height, 200);
}

fn mouse_event(_c: Component, x: i32, y: i32) -> flatlaf::ui::event::Event {
    use flatlaf::ui::event::{Event, MouseEvent, MouseEventKind};
    Event::Mouse(MouseEvent { kind: MouseEventKind::Pressed, x, y, window_x: x, window_y: y, button: MouseButton::Left, modifiers: 0, click_count: 1, popup_trigger: false })
}

fn pages(log: &Rc<RefCell<Vec<String>>>) -> PageList {
    let mut l = PageList::new();
    let page = |title: &str| {
        let log2 = log.clone();
        let p = DialogPage::lazy(title, move |p| {
            log2.borrow_mut().push(format!("init {}", p.title()));
            let l = Component::label(&format!("Page {}", p.title()));
            l.set_preferred_size(Some(Dimension::new(200, 100)));
            p.add_to(l, "Center");
        });
        let log = log.clone();
        p.on_page_event(move |p, e| log.borrow_mut().push(format!("{e:?} {}", p.title())));
        p
    };
    let general = page("General").with_icon(icon(Color::BLUE));
    l.append(general.clone());
    l.append(page("Second").with_icon(icon(Color::RED)).with_description("The second page"));
    l.append(page("Child").with_icon(icon(Color::GREEN)).with_parent(general));
    l
}

#[test]
fn multiple_page_dialog() {
    setup();
    for (style, name) in [(PageStyle::Tab, "tab"), (PageStyle::Tree, "tree"), (PageStyle::List, "list"), (PageStyle::Icon, "icon")] {
        let log = Rc::new(RefCell::new(Vec::new()));
        let d = MultiplePageDialog::new(None, "Options", false, style, pages(&log));
        assert_eq!(*log.borrow(), ["init General"], "{name}");
        log.borrow_mut().clear();
        d.show();
        let w = d.dialog().component();
        assert!(d.set_current_page("Second"));
        assert_eq!(*log.borrow(), ["Closing General", "Closed General", "init Second", "Opened Second"]);
        assert!(d.set_current_page("General.Child"));
        let child = d.current_page().unwrap();
        assert_eq!((child.title(), child.full_title()), ("Child".to_string(), "General.Child".to_string()));
        // the index shows the current page
        match style {
            PageStyle::Tab => assert_eq!(d.index_component().selected_tab(), Some(2)),
            PageStyle::List => assert_eq!(d.index_component().selected_index(), Some(2)),
            PageStyle::Tree => assert_eq!(d.index_component().tree_rows().len(), 3),
            PageStyle::Icon => assert!(d.index_component().child(2).unwrap().is_selected()),
        }
        w.set_size(420, 260);
        w.validate();
        shot(w, &format!("jide-pages-{name}"));
        // page that must not be closed
        child.set_allow_closing(false);
        assert!(!d.set_current_page("Second"));
        if style == PageStyle::List {
            d.index_component().set_selected_index(Some(0));
            assert_eq!(d.index_component().selected_index(), Some(2));
        }
        assert_eq!(d.current_page().unwrap().title(), "Child");
        child.set_allow_closing(true);
        d.page_list().page("Second").unwrap().set_page_enabled(false);
        assert!(!d.set_current_page("Second"));

        let buttons = d.dialog().pane().button_panel().unwrap();
        let apply = buttons.button_by_name(button_names::APPLY).unwrap();
        assert!(!apply.is_enabled());
        child.fire_button_event(button_names::APPLY, ButtonEvent::Enable);
        assert!(apply.is_enabled());
        let n = Rc::new(Cell::new(0));
        let m = n.clone();
        d.on_apply(move || m.set(m.get() + 1));
        apply.do_click();
        assert_eq!((n.get(), apply.is_enabled(), w.is_visible()), (1, false, true));
        buttons.button_by_name(button_names::OK).unwrap().do_click();
        assert_eq!((d.dialog().dialog_result(), w.is_visible()), (DialogResult::Affirmed, false));
    }
}

#[test]
fn standard_dialog_and_banner() {
    setup();
    let banner = BannerPanel::new("Title", "A subtitle that describes the dialog");
    assert_eq!(banner.preferred_size().height, 3 + 19 + 5 + 17 + 2);
    banner.set_icon(Some(Rc::new(FlatIcon::new("big", 48, 48, Some(Color::ORANGE), |_, g| g.fill_oval(0.0, 0.0, 48.0, 48.0)))));
    assert_eq!(banner.preferred_size().height, 58);
    banner.set_gradient(Color::WHITE, Color::rgb(180, 200, 240), false);
    let field = Component::text_field("", 20);
    let content = Component::panel(FlowLayout::new(FlowAlign::Leading, 10, 10));
    content.add(field);
    let pane = StandardDialogPane::new(Some(banner.component()), content, Some(StandardDialog::ok_cancel_button_panel()));
    pane.set_initial_focused_component(field);
    let d = StandardDialog::new(None, "Dialog", true, pane);
    d.show();
    let w = d.component();
    assert_eq!(focus::focus_owner(), Some(field));
    shot(w, "jide-standard-dialog");
    key(w, "ENTER");
    assert_eq!((d.dialog_result(), w.is_visible()), (DialogResult::Affirmed, false));
    d.show();
    key(w, "ESCAPE");
    assert_eq!((d.dialog_result(), w.is_visible()), (DialogResult::Cancelled, false));
}

#[test]
fn option_pane_with_details() {
    setup();
    let o = JideOptionPane::new("The file could not be saved.", option_pane::ERROR_MESSAGE, option_pane::OK_CANCEL_OPTION);
    o.set_title("Saving failed");
    o.set_details_text("java.io.IOException\n  at line 1");
    let result = Rc::new(Cell::new(None));
    let r = result.clone();
    let w = o.show_dialog(None, "Error", move |v| r.set(Some(v)));
    let h = w.height();
    shot(w, "jide-option-pane");
    let details = o.button_panel().button_by_name(button_names::DETAILS).unwrap();
    assert!(details.is_visible());
    details.do_click();
    assert!(o.is_details_visible() && w.height() > h + 100);
    shot(w, "jide-option-pane-details");
    details.do_click();
    assert_eq!(w.height(), h);
    o.button_panel().button_by_name(button_names::OK).unwrap().do_click();
    assert_eq!(result.get(), Some(option_pane::OK_OPTION));
    assert!(!w.is_alive());
}

#[test]
fn folder_chooser() {
    setup();
    let dir = std::env::temp_dir().join(format!("flatlaf-folder-chooser-{}", std::process::id()));
    for d in ["b/inner", "A", ".hidden"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    std::fs::write(dir.join("file.txt"), "").unwrap();
    let f = FolderChooser::new(Some(&dir));
    assert_eq!(f.selected_folder(), Some(dir.clone()));
    let w = show(f.component(), 400, 400);
    f.set_navigation_field_visible(true);
    f.set_recent_list(&["/tmp".to_string()]);
    assert!(f.is_recent_list_visible());
    // sorted, without files and hidden folders
    let t = f.tree();
    t.expand_node(t.selected_node().unwrap());
    let names = || {
        let depth = t.tree_rows().iter().find(|r| Some(r.node) == t.selected_node()).unwrap().depth;
        let rows = t.tree_rows();
        let i = rows.iter().position(|r| Some(r.node) == t.selected_node()).unwrap();
        rows[i + 1..].iter().take_while(|r| r.depth > depth).map(|r| t.tree_model().value(r.node).as_str().unwrap().to_string()).collect::<Vec<_>>()
    };
    assert_eq!(names(), ["A", "b"]);
    let created = f.create_folder("c").unwrap();
    assert_eq!(f.selected_folder(), Some(created.clone()));
    std::fs::remove_dir(&created).unwrap();
    f.refresh();
    // the parent is selected if the folder no longer exists
    assert_eq!(f.selected_folder(), Some(dir.clone()));
    f.set_file_filter(|p| !p.ends_with("A"));
    assert_eq!(names(), ["b"]);
    assert!(f.set_selected_folder(Some(&dir.join("b/inner"))));
    w.validate();
    shot(w, "jide-folder-chooser");
    assert!(!f.set_selected_folder(Some(&dir.join("missing"))));
    f.set_available_buttons(folder_button::ALL & !folder_button::DELETE);
    let n = Rc::new(Cell::new(false));
    let m = n.clone();
    f.on_action(move |_| m.set(true));
    f.button_panel().button_by_name(button_names::OPEN).unwrap().do_click();
    assert!(n.get() && f.is_approved() == Some(true));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn contour() {
    setup();
    let target = Component::panel(BorderLayout::new(0, 0));
    target.set_size(200, 100);
    let p = Component::panel(BorderLayout::new(0, 0));
    p.set_layout(None);
    let c = Contour::new();
    p.add(c.component());
    p.add(target);
    target.set_bounds_xywh(20, 10, 200, 100);
    c.attach_to(target, WEST);
    assert_eq!(c.bounds(), flatlaf::Rectangle::new(20, 10, 100, 100));
    c.attach_to(target, 0);
    c.set_tab_docking(true);
    p.set_size(240, 120);
    image(p, 240, 120, "jide-contour");
    assert_eq!(c.attached(), Some((target, 0)));
    c.cleanup();
    assert!(!c.is_visible() && c.attached().is_none());
}

#[test]
fn dialog_size() {
    setup();
    let pages = || {
        let mut l = PageList::new();
        l.append(DialogPage::new("A"));
        l
    };
    let d = MultiplePageDialog::new(None, "Options", false, PageStyle::List, pages());
    let w = d.dialog().component();
    let buttons = [button_names::OK, button_names::CANCEL, button_names::APPLY].map(|n| d.button(n).map(|b| b.text()));
    assert_eq!(buttons, ["OK", "Cancel", "Apply"].map(|s| Some(s.to_string())));
    d.show();
    assert_eq!(w.size(), w.preferred_size());
    // same as in Java
    let d = MultiplePageDialog::new(None, "Options", false, PageStyle::List, pages());
    let w = d.dialog().component();
    w.set_size(450, 300);
    d.show();
    assert_eq!((w.width(), w.height()), (450, 300));
}
