//! JIDE Common Layer components.

use super::*;
use flatlaf::swing::constants::{BOTTOM, CENTER, LEFT, RIGHT, TOP, VERTICAL};
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::tabbed_pane::WRAP_TAB_LAYOUT;
use flatlaf::ui::border::FlatMatteBorder;
use flatlaf::ui::event::{Event, MouseButton, MouseEvent, MouseEventKind};
use flatlaf::ui::{dispatch_event, with_ui};
use flatlaf::{Color, Dimension, Insets};
use flatlaf_jide_oss::*;

const STYLES: [(&str, ButtonStyle); 4] = [("toolbar", ButtonStyle::Toolbar), ("toolbox", ButtonStyle::Toolbox), ("flat", ButtonStyle::Flat), ("link", ButtonStyle::Hyperlink)];

fn icon() -> Option<Rc<dyn Icon>> {
    ui_icon("FileView.directoryIcon")
}
/// Moves the mouse to the given location, and optionally presses the mouse button.
fn mouse(c: Component, x: i32, y: i32, press: bool) {
    let d = c.preferred_size();
    c.set_size(d.width, d.height);
    let mut kinds = vec![MouseEventKind::Entered, MouseEventKind::Moved];
    if press {
        kinds.push(MouseEventKind::Pressed);
    }
    for kind in kinds {
        dispatch_event(c, &Event::Mouse(MouseEvent {
                kind,
                x,
                y,
                window_x: x,
                window_y: y,
                button: MouseButton::Left,
                modifiers: 0,
                click_count: 1,
                popup_trigger: false,
            }));
    }
}

fn buttons(s: &mut Scenes) {
    for (name, style) in STYLES {
        for i in 0..8 {
            let (sel, state) = (i / 4 == 1, i % 4);
            let n = format!("-{name}{}{}", if sel { "-sel" } else { "" }, ["", "-disabled", "-hover", "-pressed"][state]);
            let setup = |b: JideButton| {
                b.set_button_style(style);
                b.set_selected(sel);
                b.set_enabled(state != 1);
                b.set_rollover(state >= 2);
                b.set_armed(state == 3);
                b.set_pressed(state == 3);
                b.component()
            };
            s.put(&format!("btn{n}"), setup(JideButton::new("Button")));
            if state < 2 {
                s.put(&format!("toggle{n}"), setup(JideButton::toggle("Button")));
            }
        }
    }
    let button = || JideButton::with_icon("Button", icon());
    s.put("btn-icon", button().into());
    s.put("btn-icononly", JideButton::with_icon("", icon()).into());
    let b = button();
    b.set_rollover(true);
    s.put("btn-icon-hover", b.into());
    for (name, style) in &STYLES[..3] {
        let b = button();
        b.set_button_style(*style);
        b.set_orientation(VERTICAL);
        b.set_selected(true);
        s.put(&format!("btn-vert-{name}"), b.into());
    }
    let b = button();
    b.set_left_to_right(false);
    s.put("btn-rtl", b.into());
    let b = JideButton::new("Button");
    b.set_mnemonic('u');
    s.put("btn-mnemonic", b.into());
    let b = JideButton::new("Button");
    b.set_foreground(Some(Color::rgb(255, 0, 0)));
    b.set_background(Some(Color::rgb(255, 255, 0)));
    s.put("btn-focuscolor", b.into());
}

fn split_buttons(s: &mut Scenes) {
    for (name, style) in &STYLES[..3] {
        let split = |toggle: bool| {
            let b = if toggle { JideSplitButton::toggle("Button") } else { JideSplitButton::new("Button") };
            b.set_button_style(*style);
            b
        };
        for (i, state) in ["", "-bsel", "-bdisabled", "-disabled", "-always", "-always-bsel"].iter().enumerate() {
            let b = split(false);
            b.set_button_selected(i == 1 || i == 5);
            b.set_button_enabled(i != 2);
            b.set_enabled(i != 3);
            b.set_always_dropdown(i >= 4);
            s.put(&format!("split-{name}{state}"), b.into());
            if i < 2 {
                let b = split(true);
                b.set_button_selected(i == 1);
                s.put(&format!("tsplit-{name}{state}"), b.into());
            }
        }
        for (sel, always) in [(false, false), (true, false), (false, true)] {
            for (i, state) in ["-mbtn", "-marrow", "-pbtn", "-parrow", "-focus", "-selected"].iter().enumerate() {
                if always && i > 3 {
                    continue;
                }
                let b = split(false);
                b.set_button_selected(sel);
                b.set_always_dropdown(always);
                if i < 4 {
                    let x = if i % 2 == 0 { 10 } else { b.preferred_size().width - 5 };
                    mouse(b.component(), x, 10, i == 2);
                }
                b.set_selected(i == 3 || i == 5);
                s.put(&format!("splitm-{name}{}{}{state}", if sel { "-bsel" } else { "" }, if always { "-always" } else { "" }), b.into());
            }
        }
    }
    let split = || JideSplitButton::with_icon("Button", icon());
    s.put("split-icon", split().into());
    s.put("split-icononly", JideSplitButton::with_icon("", icon()).into());
    for (name, rtl, vert) in [("split-rtl", true, false), ("splitm-rtl-marrow", true, false), ("split-rtl-disabled", true, false), ("split-vert", false, true), ("split-vert-sel", false, true), ("splitm-vert-mbtn", false, true), ("splitm-vert-marrow", false, true), ("splitm-bdis-mbtn", false, false), ("splitm-bdis-marrow", false, false)] {
        let b = split();
        b.set_left_to_right(!rtl);
        if vert {
            b.set_orientation(VERTICAL);
        }
        b.set_enabled(!name.ends_with("-disabled"));
        b.set_button_selected(name.ends_with("-sel"));
        b.set_button_enabled(!name.contains("-bdis"));
        let w = b.preferred_size().width;
        match name {
            "splitm-rtl-marrow" => mouse(b.component(), 5, 10, false),
            "splitm-vert-mbtn" | "splitm-bdis-mbtn" => mouse(b.component(), 10, 10, false),
            "splitm-vert-marrow" => mouse(b.component(), 10, 78, false),
            "splitm-bdis-marrow" => mouse(b.component(), w - 5, 10, false),
            _ => {}
        }
        s.put(name, b.into());
    }
}

fn labels(s: &mut Scenes) {
    for (name, vert, cw, ic) in [("label", false, true, false), ("label-disabled", false, true, false), ("label-vert", true, true, true), ("label-vert-ccw", true, false, true), ("label-vert-disabled", true, true, false)] {
        let l = JideLabel::new("Label");
        if vert {
            l.set_orientation(VERTICAL);
        }
        l.set_clockwise(cw);
        if ic {
            l.set_icon(icon());
        }
        l.set_enabled(!name.ends_with("-disabled"));
        s.put(name, l.into());
    }
    s.put("styled", StyledLabel::new("Styled label").into());
    let l = StyledLabel::new("Styled label");
    l.set_enabled(false);
    s.put("styled-disabled", l.into());
    let l = StyledLabel::new("Bold red strike sub super under dotted");
    l.set_style_ranges(vec![
        StyleRange::new(0, 4).font_style(Font::BOLD),
        StyleRange::new(5, 3).color(Color::rgb(255, 0, 0)),
        StyleRange::new(9, 6).style(StyleRange::STRIKE_THROUGH),
        StyleRange::new(16, 3).style(StyleRange::SUBSCRIPT),
        StyleRange::new(20, 5).style(StyleRange::SUPERSCRIPT),
        StyleRange::new(26, 5).style(StyleRange::UNDERLINED),
        StyleRange::new(32, 6).style(StyleRange::DOTTED),
    ]);
    s.put("styled-ranges", l.into());
    let l = StyledLabel::new("wave double background");
    l.set_style_ranges(vec![
        StyleRange::new(0, 4).style(StyleRange::WAVED),
        StyleRange::new(5, 6).style(StyleRange::DOUBLE_STRIKE_THROUGH),
        StyleRange::new(12, 10).font_style(Font::ITALIC).color(Color::rgb(0, 0, 255)).background(Color::rgb(255, 255, 0)),
    ]);
    s.put("styled-ranges2", l.into());
    for (i, state) in [TristateState::Unselected, TristateState::Selected, TristateState::Mixed, TristateState::Mixed].into_iter().enumerate() {
        let b = TristateCheckBox::new("three states");
        b.set_state(state);
        b.set_enabled(i < 3);
        s.put(&format!("tri-{i}"), b.into());
    }
}

fn range_sliders(s: &mut Scenes) {
    use RangeHandle::*;
    for n in ["", "-hover1", "-hover2", "-hovermid", "-disabled", "-ticks", "-vert", "-vert-ticks", "-rtl", "-full", "-fg", "-same", "-press1", "-pressmid"] {
        let r = RangeSlider::new(0, 100, 20, 70);
        r.set_enabled(n != "-disabled");
        if n.ends_with("-ticks") {
            r.set_prop("majorTickSpacing", 20);
            r.set_prop("minorTickSpacing", 5);
            r.set_prop("paintTicks", true);
            r.set_prop("paintLabels", true);
        }
        if n.starts_with("-vert") {
            Component::set_orientation(r.component(), VERTICAL);
        }
        r.set_left_to_right(n != "-rtl");
        match n {
            "-full" => r.set_range(0, 100),
            "-same" => r.set_range(50, 50),
            "-fg" => {
                r.set_foreground(Some(Color::rgb(255, 0, 0)));
                r.set_background(Some(Color::rgb(255, 255, 0)));
            }
            _ => {}
        }
        let (hover, pressed) = match n {
            "-hover1" => (Low, None),
            "-hover2" => (High, None),
            "-hovermid" => (Middle, None),
            "-press1" => (None, Low),
            "-pressmid" => (None, Middle),
            _ => (None, None),
        };
        with_ui::<FlatRangeSliderUI, _>(r.component(), |ui| ui.set_state(r.component(), hover, pressed));
        s.put(&format!("range{n}"), r.into());
    }
}

pub fn add(s: &mut Scenes) {
    buttons(s);
    split_buttons(s);
    labels(s);
    range_sliders(s);
    tabbed_panes(s);
}

fn tabs(count: usize, f: impl FnOnce(&JideTabbedPane)) -> Component {
    let t = JideTabbedPane::new();
    for i in 1..=count {
        let p = Component::panel(BorderLayout::new(0, 0));
        let l = Component::label(&format!("content {i}"));
        l.set_prop("horizontalAlignment", CENTER);
        p.add(l);
        let title = match i {
            2 => "Second Tab".to_string(),
            3 => "Disabled".to_string(),
            _ => format!("Tab {i}"),
        };
        t.add_tab(&title, p);
    }
    if count > 2 {
        t.set_tab_enabled_at(2, false);
    }
    t.set_preferred_size(Some(Dimension::new(300, 120)));
    f(&t);
    t.component()
}
fn color_label(text: &str, color: Color) -> Option<Component> {
    let l = Component::label(text);
    l.set_opaque(true);
    l.set_background(Some(color));
    Some(l)
}

fn tabbed_panes(s: &mut Scenes) {
    for (name, placement) in [("top", TOP), ("bottom", BOTTOM), ("left", LEFT), ("right", RIGHT)] {
        let tabs = |count, height, f: &dyn Fn(&JideTabbedPane)| {
            tabs(count, |t| {
                t.set_tab_placement(placement);
                if placement == LEFT || placement == RIGHT {
                    t.set_preferred_size(Some(Dimension::new(200, height)));
                }
                f(t);
            })
        };
        s.put(&format!("tab-{name}"), tabs(3, 260, &|_| {}));
        s.put(&format!("tab-wrap-{name}"), tabs(6, 260, &|t| t.set_tab_layout_policy(WRAP_TAB_LAYOUT)));
        s.put(&format!("tab-scroll-{name}"), tabs(8, 260, &|_| {}));
        s.put(&format!("tab-close-{name}"), tabs(3, 360, &close_on_tab));
        s.put(&format!("tab-card-{name}"), tabs(3, 260, &|t| {
            t.put_client_property("JTabbedPane.tabType", "card");
            t.put_client_property("JTabbedPane.hasFullBorder", true);
            t.put_client_property("JTabbedPane.showTabSeparators", true);
            t.set_selected_tab(Some(1));
        }));
        s.put(&format!("tab-lt-{name}"), tabs(3, 260, &|t| {
            t.set_tab_leading_component(color_label("L", Color::rgb(0, 255, 255)));
            t.set_tab_trailing_component(color_label("Trail", Color::rgb(255, 200, 0)));
        }));
        s.put(&format!("tab-icon-{name}"), tabs(3, 320, &|t| {
            icons(t);
            t.set_selected_tab(Some(1));
        }));
    }
    fn close_on_tab(t: &JideTabbedPane) {
        t.set_show_close_button_on_tab(true);
        t.set_show_close_button(true);
    }
    fn icons(t: &JideTabbedPane) {
        for i in 0..t.tab_count() {
            t.set_tab_icon_at(i, icon());
        }
    }
    type Setup = fn(&JideTabbedPane);
    let red = Some(Color::rgb(255, 0, 0));
    let all: [(&str, usize, Setup); 30] = [
        ("pref", 3, |t| t.set_preferred_size(None)),
        ("closebtn", 3, |t| t.set_show_close_button(true)),
        ("scroll-closebtn", 8, |t| t.set_show_close_button(true)),
        ("scroll-close", 8, close_on_tab),
        ("close-selected", 3, |t| {
            close_on_tab(t);
            t.set_show_close_button_on_selected_tab(true);
        }),
        ("close-second", 3, |t| {
            close_on_tab(t);
            t.set_tab_closable_at(1, false);
        }),
        ("buttons", 3, |t| t.set_show_tab_buttons(true)),
        ("hideone", 1, |t| t.set_hide_one_tab(true)),
        ("center", 2, |t| t.set_center_tabs(true)),
        ("center-wrap", 2, |t| {
            t.set_center_tabs(true);
            t.set_tab_layout_policy(WRAP_TAB_LAYOUT);
        }),
        ("fit", 8, |t| t.set_tab_resize_mode(TabResizeMode::Fit)),
        ("fit2", 2, |t| t.set_tab_resize_mode(TabResizeMode::Fit)),
        ("fixed", 3, |t| t.set_tab_resize_mode(TabResizeMode::Fixed)),
        ("fixed-icon", 3, |t| {
            t.set_tab_resize_mode(TabResizeMode::Fixed);
            icons(t);
        }),
        ("compressed", 3, |t| {
            t.set_tab_resize_mode(TabResizeMode::Compressed);
            icons(t);
        }),
        ("compressed-noicon", 3, |t| t.set_tab_resize_mode(TabResizeMode::Compressed)),
        ("fit-left", 8, |t| {
            t.set_tab_placement(LEFT);
            t.set_tab_resize_mode(TabResizeMode::Fit);
        }),
        ("bold", 3, |t| t.set_bold_active_tab(true)),
        ("gripper", 3, |t| t.set_show_gripper(true)),
        ("gripper-left", 3, |t| {
            t.set_show_gripper(true);
            t.set_tab_placement(LEFT);
            t.set_preferred_size(Some(Dimension::new(200, 300)));
        }),
        ("insets", 3, |t| t.set_tab_insets(Some(Insets::new(2, 2, 2, 2)))),
        ("areainsets", 3, |t| t.set_tab_area_insets(Some(Insets::new(5, 5, 10, 10)))),
        ("contentinsets", 3, |t| t.set_content_border_insets(Some(Insets::new(5, 5, 10, 10)))),
        ("disabled", 3, |t| t.set_enabled(false)),
        ("rtl", 3, |t| t.set_left_to_right_tree(false)),
        ("rtl-scroll", 8, |t| {
            close_on_tab(t);
            t.set_left_to_right_tree(false);
        }),
        ("html", 3, |t| t.set_tab_title_at(0, Some("<html><b>Bold</b> Tab<br>Second <i>Line</i> "))),
        ("noarea", 3, |t| t.set_show_tab_area(false)),
        ("nocontent", 3, |t| {
            t.set_show_tab_content(false);
            t.set_preferred_size(None);
        }),
        ("separators", 3, |t| t.put_client_property("JTabbedPane.showTabSeparators", true)),
    ];
    for (name, count, f) in all {
        s.put(&format!("tab-{name}"), tabs(count, f));
    }
    s.put("tab-border", tabs(3, |t| t.set_border(Some(Rc::new(FlatMatteBorder::new(Insets::new(10, 20, 25, 35), Color::rgb(0, 255, 0)))))));
    s.put("tab-colors", tabs(3, |t| {
        t.set_tab_background_at(0, red);
        t.set_tab_foreground_at(1, red);
    }));
    s.put("tab-custom", tabs(3, |t| t.set_tab_component_at(1, Some(Component::button("Button")))));
    s.put("tab-empty", tabs(0, |_| {}));
    let t = tabs(3, |_| {});
    mouse(t, 70, 10, false);
    s.put("tab-hover", t);
}
