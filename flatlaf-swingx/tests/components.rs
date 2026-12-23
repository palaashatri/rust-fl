//! Panels, labels, text fields and other components. Expected sizes and colors are from SwingX
//! for Java with `FlatLightLaf`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::graphics::Image;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::constants::{CENTER, LEADING, LEFT, RIGHT, TRAILING, VERTICAL};
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::window;
use flatlaf::ui::border::FlatEmptyBorder;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use flatlaf::{Color, Component, Dimension, Insets, Rectangle, Value};
use flatlaf_swingx::painter::{MattePainter, Painter};
use flatlaf_swingx::*;

fn setup() {
    flatlaf_swingx::install();
    FlatLightLaf::setup();
    // same sizes on all platforms
    flatlaf_fonts_inter::install_lazy();
    flatlaf::ui_manager::put("defaultFont", flatlaf::Font::new(flatlaf_fonts_inter::FAMILY, 0, 13.0));
}

/// Paints a component on a green background.
fn image(c: Component, w: i32, h: i32) -> Image {
    let p = Component::panel(BorderLayout::new(0, 0));
    p.set_background(Some(Color::rgb(0, 255, 0)));
    p.add(c);
    p.set_size(w, h);
    p.validate();
    let i = Image::paint(w as u32, h as u32, |g| p.paint(g)).unwrap();
    p.remove(c);
    i
}
fn assert_pixel(i: &Image, x: u32, y: u32, expected: u32, what: &str) {
    let c = i.pixel(x, y).unwrap();
    let e = Color::from_rgb_u32(expected);
    let diff = |a: i32, b: i32| (a - b).abs() <= 2;
    assert!(diff(c.red(), e.red()) && diff(c.green(), e.green()) && diff(c.blue(), e.blue()), "{what}: {c:?} at {x},{y}, expected {expected:06x}");
}
fn half_red() -> Option<Rc<dyn Painter>> {
    Some(Rc::new(MattePainter::new(Color::rgba(255, 0, 0, 128))))
}
fn sized(w: i32, h: i32) -> Component {
    let p = Component::panel(BorderLayout::new(0, 0));
    p.set_preferred_size(Some(Dimension::new(w, h)));
    p.set_minimum_size(Some(Dimension::new(w / 2, h / 2)));
    p
}

#[test]
fn background_painters() {
    setup();
    let border = || Some(Rc::new(FlatEmptyBorder::new(Insets::new(5, 5, 5, 5))) as Rc<dyn flatlaf::ui::border::Border>);
    for (painter, alpha, expected) in [(false, 1.0, 0xffffff), (true, 1.0, 0xff7f7f), (false, 0.5, 0x80ff80), (true, 0.5, 0x80bf40)] {
        let p = JXPanel::new(BorderLayout::new(0, 0));
        p.set_border(border());
        p.set_background(Some(Color::rgb(255, 255, 255)));
        p.set_background_painter(half_red().filter(|_| painter));
        p.set_alpha(alpha);
        let i = image(p.component(), 40, 40);
        assert_pixel(&i, 2, 2, expected, "panel");
        assert_pixel(&i, 20, 20, expected, "panel");
    }
    for (insets, opaque, outer, inner) in [(true, false, 0x807f00, 0x807f00), (false, false, 0x00ff00, 0x807f00), (true, true, 0xff7f7f, 0xff7f7f), (false, true, 0xffffff, 0xff7f7f)] {
        let l = JXLabel::new("");
        l.set_border(border());
        l.set_background(Some(Color::rgb(255, 255, 255)));
        l.set_opaque(opaque);
        l.set_background_painter(half_red());
        l.set_paint_border_insets(insets);
        let i = image(l.component(), 40, 40);
        assert_pixel(&i, 2, 2, outer, "label");
        assert_pixel(&i, 20, 20, inner, "label");
    }
    let b = JXButton::new("Ab");
    assert_pixel(&image(b.component(), 72, 23), 10, 5, 0xffffff, "button");
    b.set_background_painter(half_red());
    assert_pixel(&image(b.component(), 72, 23), 10, 5, 0x807f00, "button");
    b.set_background_painter(None);
    assert_pixel(&image(b.component(), 72, 23), 10, 5, 0xffffff, "button");
    // the painter is used for the text only
    b.set_foreground_painter(Some(Rc::new(MattePainter::new(Color::rgb(255, 0, 0)))));
    let i = image(b.component(), 72, 23);
    assert_pixel(&i, 10, 5, 0xffffff, "button");
    let red = (0..72 * 23).filter(|n| i.pixel(n % 72, n / 72).is_some_and(|c| c.red() > 200 && c.green() < 80)).count();
    assert!(red > 10, "{red}");
}

#[test]
fn translucent_panels() {
    setup();
    let outer = JXPanel::new(BorderLayout::new(0, 0));
    outer.set_background(Some(Color::rgb(255, 255, 255)));
    let p = JXPanel::new(BorderLayout::new(0, 0));
    p.set_background(Some(Color::rgb(0, 0, 255)));
    let l = Component::label("");
    l.set_opaque(true);
    l.set_background(Some(Color::rgb(255, 0, 0)));
    l.set_preferred_size(Some(Dimension::new(20, 10)));
    p.component().add_with(l, "West");
    outer.component().add(p.component());
    p.set_alpha(0.5);
    let i = image(outer.component(), 40, 40);
    assert_pixel(&i, 10, 20, 0xff7f7f, "child");
    assert_pixel(&i, 30, 20, 0x7f7fff, "panel");

    let inner = JXPanel::new(BorderLayout::new(0, 0));
    inner.set_alpha(0.8);
    assert_eq!(inner.effective_alpha(), 0.8);
    p.component().add(inner.component());
    assert_eq!(inner.effective_alpha(), 0.5);
    inner.set_inherit_alpha(false);
    assert_eq!(inner.effective_alpha(), 0.8);
}

#[test]
fn scrollable_panels() {
    setup();
    let p = JXPanel::new(BorderLayout::new(0, 0));
    p.set_preferred_size(Some(Dimension::new(100, 100)));
    p.set_minimum_size(Some(Dimension::new(60, 60)));
    let s = flatlaf::swing::scroll::scrollable(p.component()).unwrap();
    use ScrollableSizeHint::*;
    for (size, expected) in [(50, [false, true, false, false]), (100, [false, true, true, false]), (200, [false, true, true, true])] {
        for (h, e) in [None, Fit, MinimumStretch, PreferredStretch].into_iter().zip(expected) {
            p.set_scrollable_width_hint(h);
            assert_eq!(s.tracks_width(p.component(), Dimension::new(size, size)), e, "{h:?} {size}");
        }
    }
    assert_eq!(s.unit_increment(p.component(), Rectangle::new(0, 0, 100, 50), VERTICAL, 1), 5);
    assert_eq!(s.block_increment(p.component(), Rectangle::new(0, 0, 100, 50), VERTICAL, 1), 50);
}

#[test]
fn labels() {
    setup();
    let l = JXLabel::new("rotated");
    let d = l.preferred_size();
    for (r, vertical) in [(0.0, false), (JXLabel::INVERTED, false), (JXLabel::VERTICAL_LEFT, true), (JXLabel::VERTICAL_RIGHT, true)] {
        l.set_text_rotation(r);
        assert_eq!(l.preferred_size(), if vertical { Dimension::new(d.height, d.width) } else { d }, "{r}");
    }
    l.set_text_rotation(std::f64::consts::FRAC_PI_4);
    let s = ((d.width + d.height) as f64 * 0.5f64.sqrt()) as i32;
    assert_eq!(l.preferred_size(), Dimension::new(s, s));

    let text = "A longer text that wraps in several lines if it is too wide";
    let l = JXLabel::new(text);
    let single = l.preferred_size();
    l.set_line_wrap(true);
    assert_eq!(l.preferred_size(), single);
    l.set_max_line_span(Some(120));
    assert_eq!(l.preferred_size(), Dimension::new(120, single.height * 4));
    l.set_max_line_span(None);
    l.set_size(150, 100);
    assert_eq!(l.preferred_size().height, single.height * 3);

    // text is where it is expected
    let area = |l: &JXLabel, w: i32, h: i32| {
        let i = image(l.component(), w, h);
        let dark = |x: i32, y: i32| i.pixel(x as u32, y as u32).unwrap().green() < 128;
        let xs: Vec<i32> = (0..w).filter(|x| (0..h).any(|y| dark(*x, y))).collect();
        let ys: Vec<i32> = (0..h).filter(|y| (0..w).any(|x| dark(x, *y))).collect();
        (xs[0], ys[0], xs[xs.len() - 1], ys[ys.len() - 1])
    };
    l.set_text_alignment(TextAlignment::Justify);
    let (x1, y1, x2, y2) = area(&l, 150, 100);
    assert!(x1 <= 2 && x2 >= 146 && (24..32).contains(&y1) && (70..78).contains(&y2), "{x1} {y1} {x2} {y2}");
    let l = JXLabel::new("Rotated");
    l.set_text_rotation(JXLabel::VERTICAL_LEFT);
    let (x1, y1, x2, y2) = area(&l, 80, 80);
    assert!(x1 > 30 && x2 < 50 && y1 > 25 && y2 >= 76, "{x1} {y1} {x2} {y2}");
    l.set_text_rotation(JXLabel::VERTICAL_RIGHT);
    let (x1, y1, x2, y2) = area(&l, 80, 80);
    assert!(x1 > 30 && x2 < 50 && y1 <= 3 && y2 < 55, "{x1} {y1} {x2} {y2}");
}

#[test]
fn collapsible_pane() {
    setup();
    for (d, vertical) in [(CollapseDirection::Up, true), (CollapseDirection::Down, true), (CollapseDirection::Left, false), (CollapseDirection::Trailing, false)] {
        let p = JXCollapsiblePane::new(d);
        p.add(sized(100, 50));
        let changes = Rc::new(Cell::new(0));
        let n = changes.clone();
        p.on_change(move |_| n.set(n.get() + 1));
        assert_eq!(p.preferred_size(), Dimension::new(100, 50));
        let a = p.toggle_action();
        assert!(a.is_selected());
        a.perform();
        assert!(p.is_collapsed() && !a.is_selected() && !p.content_pane().is_visible());
        let collapsed = if vertical { Dimension::new(100, 0) } else { Dimension::new(0, 50) };
        assert_eq!((p.preferred_size(), p.minimum_size()), (collapsed, collapsed));
        p.set_collapsed(false);
        assert_eq!((p.preferred_size(), changes.get()), (Dimension::new(100, 50), 2));
    }
}

#[test]
fn text_prompts_and_buddies() {
    setup();
    let f = JXTextField::new("Prompt");
    assert_eq!(f.component().preferred_size(), Component::text_field("", 0).preferred_size());
    f.set_prompt_colors(Some(Color::rgb(255, 0, 0)), Some(Color::rgb(255, 255, 0)));
    let has = |c: Component, r: bool| {
        let i = image(c, 120, 23);
        (0..120 * 23).any(|n| i.pixel(n % 120, n / 120).is_some_and(|c| if r { c.red() > 200 && c.green() < 80 } else { c.red() > 250 && c.green() > 250 && c.blue() < 5 }))
    };
    assert!(has(f.component(), true) && has(f.component(), false));
    assert_eq!(f.component().background(), Component::text_field("", 0).background());
    f.component().set_text("x");
    assert!(!has(f.component(), true) && !has(f.component(), false));
    let a = JXTextArea::new("Prompt");
    a.set_prompt_colors(Some(Color::rgb(255, 0, 0)), None);
    assert!(has(a.component(), true));
    assert_eq!(a.prompt().focus_behavior, FocusBehavior::HidePrompt);

    let f = JXTextField::new("");
    let (b, l) = (buddy_button("b"), Component::label("rr"));
    f.add_buddy(b, BuddyPosition::Left);
    f.add_gap(10, BuddyPosition::Left);
    f.add_buddy(l, BuddyPosition::Right);
    f.set_size(200, 24);
    f.component().validate();
    let x = |c: Component| c.convert_point(flatlaf::Point::new(0, 0), f.component()).x;
    assert_eq!((x(b), x(l) + l.width()), (1, 199));
    assert!(is_buddy(f.component(), b) && f.buddies(BuddyPosition::Left).len() == 2);
    f.set_outer_margin(Insets::new(0, 5, 0, 7));
    f.component().validate();
    assert_eq!((x(b), x(l) + l.width()), (6, 192));
    remove_buddy(f.component(), l);
    assert!(f.buddies(BuddyPosition::Right).is_empty());
}

#[test]
fn titled_separators() {
    setup();
    // location of label and separators in a component with width 200
    for (alignment, label, lines) in [
        (LEADING, 0, vec![(29, 171)]),
        (LEFT, 0, vec![(29, 171)]),
        (CENTER, 87, vec![(0, 84), (116, 84)]),
        (TRAILING, 174, vec![(0, 171)]),
        (RIGHT, 174, vec![(0, 171)]),
    ] {
        let s = JXTitledSeparator::with("Title", alignment, None);
        // make independent of fonts
        let l = s.children()[1];
        l.set_preferred_size(Some(Dimension::new(26, 17)));
        assert_eq!(s.preferred_size(), Dimension::new(if alignment == CENTER { 32 } else { 29 }, 17));
        s.set_size(200, 30);
        s.do_layout();
        assert_eq!(l.bounds(), Rectangle::new(label, 6, 26, 17), "{alignment}");
        let bounds: Vec<_> = [0, 2].into_iter().map(|i| s.children()[i]).filter(|c| c.is_visible()).map(|c| (c.x(), c.width())).collect();
        assert_eq!(bounds, lines, "{alignment}");
        assert_eq!(s.children()[2].preferred_size().height, 3);
    }
}

#[test]
fn radio_group() {
    setup();
    let g = JXRadioGroup::new(["One", "Two"]);
    let log = Rc::new(RefCell::new(String::new()));
    let (l1, l2) = (log.clone(), log.clone());
    g.on_selection(move |_| l1.borrow_mut().push('s'));
    g.on_action(move |_| l2.borrow_mut().push('a'));
    assert!(g.selected_value().is_none());
    assert!(g.set_selected_value(&"Two") && g.button(&"Two").unwrap().is_selected());
    g.buttons()[0].do_click();
    assert_eq!((g.selected_value(), log.take()), (Some("One"), "ssa".to_string()));
    assert!(!g.set_selected_value(&"x"));
    g.add("Three");
    g.set_orientation(VERTICAL);
    assert_eq!(g.preferred_size().height, 3 * g.buttons()[0].preferred_size().height);
    g.set_values(["A"]);
    assert_eq!((g.values(), g.selected_value()), (vec!["A"], None));
    g.set_enabled(false);
    assert!(!g.buttons()[0].is_enabled());
}

#[test]
fn color_selection_button() {
    setup();
    let b = JXColorSelectionButton::new(Color::rgb(255, 0, 0));
    assert_eq!(b.preferred_size(), Dimension::new(88, 41));
    let i = image(b.component(), 88, 41);
    for (x, y, c) in [(20, 20, 0xff0000), (5, 5, 0x00ff00), (44, 20, 0x00ff00), (1, 1, 0x00ff00)] {
        assert_pixel(&i, x, y, c, "button");
    }
    assert_pixel(&image(b.component(), 60, 60), 30, 30, 0xff0000, "button");
}

fn describe(n: &SplitNode) -> String {
    let r = n.bounds();
    let mut s = match n.kind() {
        NodeKind::Row => "ROW".to_string(),
        NodeKind::Column => "COL".to_string(),
        NodeKind::Leaf => n.name(),
        NodeKind::Divider => "D".to_string(),
    };
    s += &format!("[{},{},{},{}", r.x, r.y, r.width, r.height);
    if !n.is_visible() {
        s += " hidden";
    }
    if n.weight() > 0.0 {
        s += &format!(" w{}", n.weight());
    }
    s.push(']');
    if n.is_split() {
        s += &format!("({} )", n.children().iter().map(describe).collect::<Vec<_>>().join(" "));
    }
    s
}

#[test]
fn multi_split_layout() {
    setup();
    let mut java = include_str!("data/multi_split.txt").lines();
    let mut next = |prefix: &str| java.next().unwrap().strip_prefix(prefix).unwrap_or_else(|| panic!("{prefix}")).trim().to_string();
    let m1 = "(ROW (LEAF name=left weight=0.25) (COLUMN weight=0.75 top bottom) right)";
    let m2 = "(COLUMN (ROW weight=0.6 left middle) bottom)";
    for by_weight in [false, true] {
        for (m, names) in [(m1, &["left", "top", "bottom", "right"][..]), (m2, &["left", "middle", "bottom"])] {
            let model = SplitNode::parse(m).unwrap();
            assert_eq!(model.to_string(), m);
            let l = MultiSplitLayout::new(model.clone());
            l.set_layout_by_weight(by_weight);
            let p = Component::panel(l.clone());
            p.set_border(Some(Rc::new(FlatEmptyBorder::new(Insets::new(1, 2, 3, 4)))));
            for (k, n) in names.iter().enumerate() {
                let k = k as i32;
                p.add_with(sized(60 + 20 * k, 30 + 10 * k), *n);
            }
            let (a, b) = (p.preferred_size(), p.minimum_size());
            assert_eq!(format!("{}x{} {}x{} 5 true true 0 20", a.width, a.height, b.width, b.height), next("pref"));
            for (w, h) in [(400, 300), (500, 350), (200, 120), (400, 300)] {
                p.set_size(w, h);
                p.do_layout();
                let expected = next(&format!("{by_weight} {w} {h}"));
                if w == 200 && m == m1 && !by_weight {
                    // Java makes the components too large (3 pixels) for the container
                    assert_eq!(model.bounds(), Rectangle::new(2, 1, 194, 116));
                    assert_eq!(model.children().iter().map(|c| c.bounds().width).sum::<i32>(), 194);
                } else {
                    assert_eq!(describe(&model), expected);
                }
            }
            assert_eq!(p.children()[0].bounds(), model.node_for_name("left").unwrap().bounds());
            let d = (0..400).find_map(|x| l.divider_at(x, 100)).unwrap();
            let r = d.bounds();
            assert_eq!(format!("{},{},{},{} vertical=true", r.x, r.y, r.width, r.height), next("div"));
            assert!(l.move_divider(p, &d, 50));
            assert_eq!(describe(&model), next("moved"));
            p.set_size(500, 300);
            p.do_layout();
            assert_eq!(describe(&model), next("moved+100"));
            let n = if m == m1 { "top" } else { "middle" };
            l.display_node(n, false);
            p.do_layout();
            assert_eq!(describe(&model), next("hide"));
            l.display_node(n, true);
            p.do_layout();
            assert_eq!(describe(&model), next("show"));
            // not smaller than the minimum size
            l.move_divider(p, &d, -1000);
            assert_eq!(model.node_for_name("left").unwrap().bounds().width, 30);
        }
    }
    assert!(java.next().is_none());
}

#[test]
fn multi_split_model() {
    setup();
    for s in ["", "(", "(ROW a", "(X a)", "(ROW a) b", "(LEAF name=a b)", "(ROW weight=x a)", "(ROW size=1 a)", ")"] {
        assert!(SplitNode::parse(s).is_err(), "{s}");
    }
    let m = SplitNode::parse("(row name=all a (column b c) d)").unwrap();
    assert_eq!(m.to_string(), "(ROW name=all a (COLUMN b c) d)");
    let l = MultiSplitLayout::new(m);
    l.remove_node("b");
    assert_eq!(l.model().to_string(), "(ROW name=all a c d)");
    let d = l.model().children().iter().filter(|c| c.is_divider()).count();
    assert_eq!(d, 2);
    l.remove_node("d");
    assert_eq!(l.model().to_string(), "(ROW name=all a c)");

    // hiding all children hides the column too
    let m = SplitNode::parse("(ROW a (COLUMN b c) d)").unwrap();
    for n in ["b", "c"] {
        m.node_for_name(n).unwrap().set_visible(false);
    }
    m.children()[2].is_visible();
    assert_eq!(MultiSplitLayout::default_model().to_string(), "(ROW left (COLUMN top bottom))");
}

#[test]
fn multi_split_pane() {
    use flatlaf::ui::event::*;
    setup();
    let p = JXMultiSplitPane::new(MultiSplitLayout::default_model());
    p.add(sized(40, 40), default_model::LEFT);
    p.add(sized(50, 60), default_model::TOP);
    p.add(sized(80, 90), default_model::BOTTOM);
    p.set_size(400, 300);
    p.do_layout();
    assert_eq!(describe(&p.model()), "ROW[0,0,400,300](left[0,0,40,300] D[40,0,5,300] COL[45,0,355,300](top[45,0,355,60] D[45,60,355,5] bottom[45,65,355,235] ) )");
    let mouse = |kind, x, y| {
        let e = MouseEvent { kind, x, y, window_x: x, window_y: y, button: MouseButton::Left, modifiers: 0, click_count: 1, popup_trigger: false };
        flatlaf::ui::dispatch_event(p.component(), &Event::Mouse(e));
    };
    let changes = Rc::new(Cell::new(0));
    let n = changes.clone();
    p.on_change(move |_| n.set(n.get() + 1));
    let width = |p: &JXMultiSplitPane| p.model().node_for_name("left").unwrap().bounds().width;
    for continuous in [true, false] {
        p.set_continuous_layout(continuous);
        let w = width(&p);
        mouse(MouseEventKind::Pressed, w + 2, 100);
        assert!(p.active_divider().is_some());
        mouse(MouseEventKind::Dragged, 0, 100);
        // limited by the minimum size
        assert_eq!(width(&p), if continuous { 20 } else { w });
        mouse(MouseEventKind::Dragged, w + 102, 100);
        assert_eq!(width(&p), if continuous { w + 100 } else { w });
        mouse(MouseEventKind::Released, w + 102, 100);
        assert_eq!(width(&p), w + 100);
    }
    assert_eq!(changes.get(), 2);
    mouse(MouseEventKind::Pressed, 100, 100);
    assert!(p.active_divider().is_none());
}

/// Writes an image into the directory `SHOTS`, for looking at it.
fn shot(name: &str, i: &Image) {
    if let Ok(d) = std::env::var("SHOTS") {
        std::fs::write(format!("{d}/{name}.png"), i.encode_png().unwrap()).unwrap();
    }
}

fn mouse(c: Component, kind: flatlaf::ui::event::MouseEventKind, x: i32, y: i32) {
    use flatlaf::ui::event::*;
    let e = MouseEvent { kind, x, y, window_x: x, window_y: y, button: MouseButton::Left, modifiers: 0, click_count: 1, popup_trigger: false };
    flatlaf::ui::dispatch_event(c, &Event::Mouse(e));
}

#[test]
fn graph() {
    use flatlaf::ui::event::{Event, MouseEventKind::*, MouseWheelEvent};
    setup();
    let g = JXGraph::new();
    assert_eq!(g.preferred_size(), Dimension::new(400, 400));
    let id = g.add_plot(Color::rgb(255, 0, 0), |x| (x * 6.0).sin());
    let i = image(g.component(), 400, 400);
    shot("graph", &i);
    for (x, y, c) in [(3, 0, 0xb6b6b6), (10, 3, 0xdcdcdc), (40, 3, 0xb6b6b6), (3, 120, 0xb6b6b6), (3, 200, 0), (200, 3, 0), (160, 197, 0), (197, 160, 0), (3, 3, 0xffffff)] {
        assert_pixel(&i, x, y, c, "graph");
    }
    let red = |i: &Image| (0..160000).filter(|n| i.pixel(n % 400, n / 400).is_some_and(|c| c.red() > 200 && c.green() < 80)).count();
    assert!(red(&i) > 300);
    g.remove_plot(id);
    assert_eq!(red(&image(g.component(), 400, 400)), 0);

    let near = |a: GraphView, b: (f64, f64, f64, f64)| {
        for (a, b) in [(a.x, b.0), (a.y, b.1), (a.width, b.2), (a.height, b.3)] {
            assert!((a - b).abs() < 1e-6, "{a} {b}");
        }
    };
    g.set_size(400, 400);
    let c = g.component();
    mouse(c, Pressed, 100, 100);
    mouse(c, Dragged, 140, 100);
    near(g.view(), (-1.2, -1.0, 2.0, 2.0));
    mouse(c, Dragged, 140, 120);
    mouse(c, Released, 140, 120);
    near(g.view(), (-1.2, -0.9, 2.0, 2.0));
    let wheel = |d: f64| flatlaf::ui::dispatch_event(c, &Event::Wheel(MouseWheelEvent { x: 100, y: 300, modifiers: 0, delta_x: 0.0, delta_y: d, precise: false }));
    wheel(1.0);
    near(g.view(), (-1.3, -1.0, 2.2, 2.2));
    assert!((g.major().0 - 0.22).abs() < 1e-9);
    wheel(-1.0);
    wheel(-1.0);
    near(g.view(), (-1.109090909, -0.809090909, 1.818181818, 1.818181818));
    g.reset_view();
    near(g.view(), (-1.0, -1.0, 2.0, 2.0));
    assert_eq!((g.x_to_pixel(0.5), g.y_to_pixel(0.5), g.pixel_to_x(300.0), g.pixel_to_y(100.0)), (300.0, 100.0, 0.5, 0.5));
    assert_eq!(JXGraph::with_view(GraphView::new(0.0, 0.0, 10.0, 4.0)).origin(), (5.0, 2.0));
    // functions with gaps, and a view without size
    g.add_plot(Color::rgb(0, 0, 255), |x| 1.0 / x);
    g.add_plot(Color::rgb(0, 0, 255), f64::sqrt);
    image(c, 100, 100);
    g.set_view(GraphView::new(0.0, 0.0, 0.0, 1.0));
    image(c, 100, 100);
}

#[test]
fn image_view() {
    use flatlaf::ui::event::MouseEventKind::*;
    setup();
    let v = JXImageView::new();
    let c = v.component();
    let (r, b) = (0xffff0000, 0xff0000ff);
    let img = Image::from_argb(2, 3, &[r, b, b, b, b, b]).unwrap();
    assert_pixel(&image(c, 100, 100), 3, 3, 0xfafafa, "checker");
    v.set_image(Some(img.clone()));
    v.zoom_in();
    v.zoom_in();
    v.set_scale(10.0);
    let i = image(c, 100, 100);
    assert_pixel(&i, 43, 38, 0xff0000, "image");
    assert_pixel(&i, 57, 60, 0x0000ff, "image");
    assert_pixel(&i, 39, 50, 0xffffff, "image");
    v.rotate_clockwise_action().perform();
    assert_eq!(v.image().unwrap().to_argb(), [b, b, r, b, b, b]);
    v.rotate(false);
    assert_eq!(v.image().unwrap().to_argb(), img.to_argb());
    v.rotate(false);
    assert_eq!(v.image().unwrap().to_argb(), [b, b, b, r, b, b]);

    c.set_size(100, 100);
    mouse(c, Pressed, 10, 10);
    mouse(c, Dragged, 15, 7);
    mouse(c, Released, 15, 7);
    assert_eq!(v.image_location(), Some((55.0, 47.0)));
    v.set_editable(false);
    mouse(c, Pressed, 10, 10);
    mouse(c, Dragged, 15, 7);
    assert_eq!(v.image_location(), Some((55.0, 47.0)));

    let f = std::env::temp_dir().join(format!("flatlaf-image-view-{}.png", std::process::id()));
    v.save(&f).unwrap();
    let v2 = JXImageView::new();
    v2.set_image_file(&f).unwrap();
    assert_eq!((v2.image().unwrap().to_argb(), v2.scale(), v2.export_name()), (vec![b, b, b, r, b, b], 1.0, f.file_stem().unwrap().to_string_lossy().into_owned()));
    std::fs::remove_file(&f).unwrap();
    assert!(v2.set_image_file(&f).is_err());
    let names: Vec<_> = [v.open_action(), v.save_action(), v.rotate_clockwise_action(), v.rotate_counter_clockwise_action(), v.zoom_in_action(), v.zoom_out_action()].iter().map(|a| a.name()).collect();
    assert_eq!(names, ["Open", "Save", "Rotate Clockwise", "Rotate CounterClockwise", "Zoom In", "Zoom Out"]);
}

#[test]
fn multi_thumb_model() {
    let m = MultiThumbModel::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    m.on_change(move |e| l.borrow_mut().push(e));
    assert_eq!([m.add(0.5, "a"), m.add(0.1, "b"), m.add(0.3, "c")], [0, 1, 2]);
    m.insert(0.9, "d", 1);
    m.set_position(0, 0.7);
    m.set_value(0, "x");
    m.remove(0);
    use ThumbDataEvent::*;
    assert_eq!(log.take(), [Added(0), Added(1), Added(2), Added(1), PositionChanged(0), ValueChanged(0), Removed(0)]);
    assert_eq!(m.sorted_thumbs().iter().map(|t| t.value).collect::<Vec<_>>(), ["b", "c", "d"]);
}

#[test]
fn multi_thumb_slider() {
    use flatlaf::ui::event::MouseEventKind::*;
    setup();
    let s = JXMultiThumbSlider::<i32>::new();
    assert_eq!(s.preferred_size(), Dimension::new(60, 16));
    s.model().add(0.2, 1);
    s.model().add(0.8, 2);
    s.set_size(300, 40);
    assert_eq!([0, 1].map(|i| s.thumb_bounds(i).unwrap()), [Rectangle::new(58, 0, 10, 10), Rectangle::new(232, 0, 10, 10)]);
    s.set_size(200, 40);
    let log = Rc::new(RefCell::new(String::new()));
    let l = log.clone();
    s.on_thumb_event(move |e| *l.borrow_mut() += &format!("{e:?} "));
    let c = s.component();
    mouse(c, Pressed, 42, 5);
    mouse(c, Dragged, 102, 5);
    assert_eq!(s.thumb_bounds(0), Some(Rectangle::new(97, 0, 10, 10)));
    mouse(c, Dragged, 400, 5);
    mouse(c, Released, 400, 5);
    mouse(c, Pressed, 100, 20);
    mouse(c, Dragged, 120, 20);
    assert_eq!(
        log.take(),
        "Selected(Some(0)) Pressed { x: 42, y: 5 } Moved { index: 0, position: 0.5105263 } Moved { index: 0, position: 1.0 } Selected(None) Pressed { x: 100, y: 20 } "
    );
    // the same thumb remains selected
    s.set_selected_index(Some(1));
    s.model().insert(0.5, 3, 0);
    assert_eq!(s.selected_index(), Some(2));
    s.model().remove(1);
    assert_eq!(s.selected_index(), Some(1));
    s.model().remove(1);
    assert_eq!(s.selected_index(), None);
    s.model().set_maximum(10.0);
    s.model().set_position(0, 5.0);
    assert_eq!(s.thumb_bounds(0).unwrap().x, 95);
}

#[test]
fn gradients() {
    use flatlaf::graphics::Paint;
    setup();
    let (r, b) = (Color::rgb(255, 0, 0), Color::rgb(0, 0, 255));
    let linear = Paint::LinearGradient { x1: 10.0, y1: 10.0, x2: 90.0, y2: 90.0, fractions: vec![0.0, 1.0], colors: vec![r, b] };
    assert_eq!(gradient_to_string(&linear), "LinearGradientPaint[#ffff0000:0.0, #ff0000ff:1.0, ]");
    let g = GradientParts::from_paint(&linear).unwrap();
    assert_eq!(g.to_paint(), linear);
    let repeated = GradientParts { cycle: CycleMethod::Repeat, start: (0.0, 0.0), end: (20.0, 0.0), ..g.clone() };
    let reflected = GradientParts { cycle: CycleMethod::Reflect, ..repeated.clone() };
    assert_eq!(GradientParts::from_paint(&reflected.to_paint()), Some(reflected.clone()));
    let paint = |p: Paint| {
        Image::paint(80, 10, |g| {
            g.set_paint(p.clone());
            g.fill_rect(0, 0, 80, 10);
        })
        .unwrap()
    };
    let (i, j) = (paint(repeated.to_paint()), paint(reflected.to_paint()));
    for (x, a, b) in [(1, 0xec0013, 0xec0013), (18, 0x1300ec, 0x1300ec), (21, 0xec0013, 0x1300ec), (38, 0x1300ec, 0xec0013), (41, 0xec0013, 0xec0013)] {
        assert_pixel(&i, x, 5, a, "repeat");
        assert_pixel(&j, x, 5, b, "reflect");
    }
    let radial = GradientParts { radial: true, ..g };
    assert!(matches!(radial.to_paint(), Paint::RadialGradient { x, y, radius, .. } if x == 10.0 && y == 10.0 && (radius - 113.137).abs() < 0.01));
}

#[test]
fn gradient_chooser() {
    use flatlaf::ui::event::MouseEventKind::*;
    setup();
    let g = JXGradientChooser::new();
    assert_eq!(gradient_to_string(&g.gradient()), "LinearGradientPaint[#ff000000:0.0, #ffff0000:0.5, #ffffffff:1.0, ]");
    let d = g.preferred_size();
    shot("gradient0", &image(g.component(), d.width, d.height));
    assert!((255..285).contains(&d.width) && (340..372).contains(&d.height), "{d:?}");

    g.set_size(d.width, d.height);
    g.component().validate();
    let find = |name: &str| -> Component {
        fn all(c: Component, v: &mut Vec<Component>) {
            for c in c.children() {
                v.push(c);
                all(c, v);
            }
        }
        let mut v = Vec::new();
        all(g.component(), &mut v);
        v.into_iter().find(|c| c.text() == name).unwrap_or_else(|| panic!("{name}"))
    };
    let (add, delete) = (find("Add"), find("Delete"));
    let changes = Rc::new(Cell::new(0));
    let n = changes.clone();
    g.on_change(move |_| n.set(n.get() + 1));
    assert!(!delete.is_enabled());
    add.do_click();
    assert!(delete.is_enabled() && changes.get() > 0);
    assert_eq!(gradient_to_string(&g.gradient()), "LinearGradientPaint[#ff000000:0.0, #ff000000:0.2, #ffff0000:0.5, #ffffffff:1.0, ]");
    let s = g.slider();
    mouse(s.component(), Pressed, 24 + s.width() / 5 - 24, 5);
    mouse(s.component(), Dragged, s.width() - 1, 5);
    mouse(s.component(), Released, s.width() - 1, 5);
    assert_eq!(gradient_to_string(&g.gradient()), "LinearGradientPaint[#ff000000:0.0, #ffff0000:0.5, #ffffffff:1.0, #ff000000:1.0, ]");
    shot("gradient1", &image(g.component(), d.width, d.height));
    g.component().validate();
    delete.do_click();
    assert!(!delete.is_enabled());
    find("Reverse").do_click();
    find("Repeat").do_click();
    assert_eq!(gradient_to_string(&g.gradient()), "LinearGradientPaint[#ffffffff:0.0, #ffff0000:0.5, #ff000000:1.0, ]");
    assert!(matches!(g.gradient(), flatlaf::graphics::Paint::Cyclic { reflect: false, .. }));

    let radial = GradientParts { radial: true, cycle: CycleMethod::Reflect, start: (30.0, 40.0), end: (60.0, 40.0), stops: vec![(0.0, Color::rgb(255, 0, 0)), (1.0, Color::rgba(0, 0, 255, 100))] };
    g.set_gradient(&radial.to_paint());
    assert_eq!(GradientParts::from_paint(&g.gradient()), Some(radial.clone()));
    assert!(find("Reflect").is_selected() && !find("Reverse").is_selected());
    shot("gradient2", &image(g.component(), d.width, d.height));
    // drag center and radius
    let p = g.preview().component();
    for (from, to) in [((30, 40), (40, 45)), ((70, 45), (80, 45))] {
        mouse(p, Pressed, from.0, from.1);
        mouse(p, Dragged, to.0, to.1);
        mouse(p, Released, to.0, to.1);
    }
    assert_eq!(GradientParts::from_paint(&g.gradient()), Some(GradientParts { start: (40.0, 45.0), end: (80.0, 45.0), ..radial }));
}

/// Button or label with a text.
fn find(root: Component, text: &str) -> Component {
    flatlaf_swingx::utilities::all_components(root).into_iter().find(|c| c.text() == text).unwrap_or_else(|| panic!("{text}"))
}

#[test]
fn error_pane() {
    use flatlaf::swing::{clipboard, window};
    use flatlaf_swingx::error::*;
    setup();
    let io = || Rc::new(std::io::Error::other("io failed")) as Rc<dyn std::error::Error>;
    let info = ErrorInfo::new("Title", "Something basic has failed.").with_details("The <b>details</b> of it").with_error(io());
    let p = JXErrorPane::new(info.clone());
    assert_eq!(p.details_as_text(), "The details of it");
    let c = p.component();
    assert!(!find(c, "Report Error").is_visible());
    let reported = Rc::new(RefCell::new(String::new()));
    let r = reported.clone();
    p.set_reporter(Some(Rc::new(move |i: &ErrorInfo| *r.borrow_mut() = i.title.clone())));
    assert!(find(c, "Report Error").is_visible());
    find(c, "Report Error").do_click();
    assert_eq!(*reported.borrow(), "Title");
    let w = p.create_dialog(None);
    w.validate();
    shot("error0", &Image::paint(c.width() as u32, c.height() as u32, |g| c.paint(g)).unwrap());
    let h = w.height();
    find(c, "Details >>").do_click();
    assert!(p.is_expanded());
    w.validate();
    assert!((w.height() - h - 300).abs() < 15, "{} {h}", w.height());
    shot("error1", &Image::paint(c.width() as u32, c.height() as u32, |g| c.paint(g)).unwrap());
    find(c, "Copy to Clipboard").do_click();
    assert_eq!(clipboard::get_text().as_deref(), Some("The details of it"));
    find(c, "Details <<").do_click();
    assert_eq!(w.height(), h);

    // details are created from the error
    let p2 = JXErrorPane::new(ErrorInfo::new("A <b", "<html>1 &lt; <i>2</i></html>").with_error(io()).with_level(ErrorLevel::Warning).with_category("cat"));
    let t = p2.details_as_text();
    assert!(t.starts_with("A <b\nMessage: 1 < 2\nLevel: ") && t.ends_with("Category: cat\nError:\nio failed"), "{t:?}");
    let d = p2.preferred_size();
    p2.set_expanded(true);
    let e = p2.preferred_size();
    shot("error2", &image(p2.component(), e.width, e.height));
    assert!(d.width < 480 && e.height > d.height + 200);
    // no details
    p2.set_error_info(ErrorInfo::new("Title", &"many words ".repeat(50)));
    assert!(!p2.is_expanded() && !find(p2.component(), "Details >>").is_visible());
    let e = p2.preferred_size();
    assert!(e.width < 600 && e.height > 150, "{e:?}");

    let closed = Rc::new(Cell::new(false));
    let x = closed.clone();
    let p3 = JXErrorPane::new(ErrorInfo::new("Title", "x").with_level(ErrorLevel::Fatal));
    p3.set_fatal_action(move || x.set(true));
    let w = p3.create_frame(None);
    window::show(w);
    find(p3.component(), "Exit Application").do_click();
    assert!(closed.get() && !w.is_alive() || !w.is_visible());

    let desktop = Component::desktop_pane();
    desktop.set_size(800, 600);
    let p4 = JXErrorPane::show_internal_frame(desktop, info);
    let f = desktop.children()[0];
    assert!(f.x() > 100 && f.is_visible());
    find(p4.component(), "Close").do_click();
    assert!(desktop.children().is_empty());
}

struct Passwords(RefCell<Vec<(String, Option<String>, String)>>);
impl flatlaf_swingx::auth::PasswordStore for Passwords {
    fn get(&self, user: &str, server: Option<&str>) -> Option<String> {
        self.0.borrow().iter().find(|e| e.0 == user && e.1.as_deref() == server).map(|e| e.2.clone())
    }
    fn set(&self, user: &str, server: Option<&str>, password: &str) -> bool {
        self.0.borrow_mut().push((user.into(), server.map(Into::into), password.into()));
        true
    }
    fn remove(&self, user: &str) {
        self.0.borrow_mut().retain(|e| e.0 != user);
    }
}

#[test]
fn login_pane() {
    use flatlaf_swingx::auth::*;
    setup();
    let service = LoginService::new(|c| Ok(c.user_name == "ok" && c.password == "x" && c.server.as_deref() != Some("s1")));
    service.set_synchronous(true);
    let p = JXLoginPane::new(service.clone());
    assert_eq!((p.save_mode(), p.status(), p.banner_text().as_str(), p.message().as_str()), (SaveMode::None, LoginStatus::NotStarted, "Login", ""));
    let d = p.preferred_size();
    assert!(d.width == 400 && (170..185).contains(&d.height), "{d:?}");

    let passwords = Rc::new(Passwords(RefCell::default()));
    passwords.set("other", Some("s2"), "secret");
    let names = Rc::new(UserNameStore::new());
    names.set_user_names(vec!["other".into()]);
    let p = JXLoginPane::with(service.clone(), Some(passwords.clone()), Some(names.clone()), vec!["s1".into(), "s2".into()]);
    assert_eq!((p.save_mode(), p.server().as_deref(), service.server().as_deref()), (SaveMode::Both, Some("s1"), Some("s1")));
    let result = Rc::new(Cell::new(None));
    let r = result.clone();
    let w = p.show_dialog(None, move |s| r.set(Some(s)));
    let c = flatlaf::swing::window::content_pane(w);
    let paint = |name: &str| {
        w.validate();
        shot(name, &Image::paint(c.width() as u32, c.height() as u32, |g| c.paint(g)).unwrap());
    };
    p.set_message("Please log in");
    paint("login0");
    let h = w.height();
    p.set_user_name("ok");
    p.set_password("x");
    p.set_remember(true);
    let login = flatlaf_swingx::utilities::all_components(c).into_iter().rfind(|c| c.text() == "Login").unwrap();
    login.do_click();
    assert_eq!((p.status(), result.get()), (LoginStatus::Failed, None));
    paint("login1");
    assert!(w.height() > h + 60, "{h} {}", w.height());
    // choose the other server
    let combo = flatlaf_swingx::utilities::all_components(c).into_iter().rfind(|c| c.kind() == flatlaf::ui::component::Kind::ComboBox).unwrap();
    combo.set_selected_index(Some(1));
    combo.fire(flatlaf::ui::component::ListenerKind::Action);
    // password is stored
    p.set_user_name("other");
    assert_eq!(p.password(), "secret");
    p.set_user_name("ok");
    p.set_password("x");
    login.do_click();
    assert_eq!((p.status(), result.get()), (LoginStatus::Succeeded, Some(LoginStatus::Succeeded)));
    assert_eq!((names.user_names(), passwords.get("ok", Some("s2")).as_deref()), (vec!["other".to_string(), "ok".into()], Some("x")));

    // asynchronous
    service.set_synchronous(false);
    let p = JXLoginPane::new(service.clone());
    let r = result.clone();
    let w = p.show_frame(move |s| r.set(Some(s)));
    p.start_login();
    assert_eq!(p.status(), LoginStatus::InProgress);
    w.validate();
    let c = flatlaf::swing::window::content_pane(w);
    shot("login2", &Image::paint(c.width() as u32, c.height() as u32, |g| c.paint(g)).unwrap());
    find(c, "Stop login").do_click();
    assert_eq!(p.status(), LoginStatus::Cancelled);
    find(c, "Cancel").do_click();
    assert_eq!(result.get(), Some(LoginStatus::Cancelled));
}

#[test]
fn number_formats() {
    use flatlaf::swing::text::Formatter;
    use flatlaf::Value;
    use flatlaf_swingx::number_format::*;
    let f = StrictNumberFormatter::int(Some(-100), Some(1000));
    let range = Err("Value not within min/max range".to_string());
    for (s, e) in [("5", Ok(Value::Int(5))), ("1000", Ok(Value::Int(1000))), ("1001", range.clone()), ("-101", range.clone()), ("99999999999", range.clone()), ("12abc", Ok(Value::Int(12)))] {
        assert_eq!(f.parse(s), e, "{s}");
    }
    assert!(f.parse("abc").is_err() && f.parse("").is_err() && f.string_to_value("1001").is_none());
    let f = StrictNumberFormatter::int(None, None);
    assert_eq!((f.parse("2147483648"), f.parse("-2147483648")), (range.clone(), Ok(Value::Int(i32::MIN))));
    assert_eq!(f.value_to_string(&Value::Int(-1234567)), "-1,234,567");
    let f = StrictNumberFormatter::float(None, None);
    assert_eq!((f.parse("1e50"), f.parse("3.5"), f.parse("1E50"), f.parse(".25")), (Ok(Value::Float(1.0)), Ok(Value::Float(3.5)), range, Ok(Value::Float(0.25))));
    assert_eq!([parse_number_strict("1,234.5"), parse_number_strict("12abc"), parse_number_strict("5 "), parse_number_strict(" 7")], [Ok(1234.5), Err(2), Err(1), Err(0)]);
    assert_eq!((parse_number_prefix("1.5E-3x"), parse_number_prefix("-"), parse_number_prefix("1E")), (Some((0.0015, 6)), None, Some((1.0, 1))));
}

#[test]
fn combo_box() {
    use flatlaf_swingx::highlighter::{predicate, Highlighter};
    setup();
    let b = JXComboBox::new(["b", "a"]);
    assert!(b.is_highlight_current_value());
    assert_eq!((b.string_at(0), b.string_at(1)), ("b".into(), "a".into()));
    let yellow = Color::rgb(255, 255, 0);
    b.set_highlighters(vec![Highlighter::color(predicate::always(), Some(yellow), None)]);
    b.set_string_value(Rc::new(|v| format!("<{}>", v.as_str().unwrap_or_default())));
    assert_eq!(b.string_at(1), "<a>");
    // FlatLaf always uses the colors of the combo box for the current value, but not in the popup
    assert_pixel(&image(b.component(), 100, 24), 40, 5, 0xffffff, "current value");
    let popup = b.component().combo_popup().unwrap();
    let i = image(popup.list, 100, 60);
    assert_pixel(&i, 60, 25, 0xffff00, "item");
    let selection = flatlaf::ui_manager::get_color("ComboBox.selectionBackground").unwrap();
    assert_eq!(i.pixel(60, 5), Some(selection));
    // other effects are used
    let count = Rc::new(Cell::new(0));
    let n = count.clone();
    b.set_highlighters(vec![Highlighter::new(predicate::always(), move |_, a| n.set(n.get() + 1 + a.row as i32))]);
    b.component().set_selected_index(Some(1));
    count.set(0);
    image(b.component(), 100, 24);
    assert!(count.get() > 0 && count.get() % 2 == 0, "{}", count.get());
    b.set_highlight_current_value(false);
    count.set(0);
    image(b.component(), 100, 24);
    assert_eq!(count.get(), 0);
}

#[test]
fn frame() {
    use flatlaf::swing::{input, window};
    use flatlaf::ui::component::Cursor;
    use flatlaf::ui::event::*;
    setup();
    let f = JXFrame::new("Title");
    let w = f.component();
    assert_eq!((f.start_position(), f.is_waiting(), f.is_idle(), f.idle_threshold()), (StartPosition::Manual, false, false, 0));
    let content = sized(300, 200);
    f.content_pane().add(content);
    let tools = sized(10, 25);
    let status = JXStatusBar::new();
    let label = Component::label("x");
    status.component().add(label);
    f.set_tool_bar(Some(tools));
    f.set_status_bar(Some(status.clone()));
    let ok = Component::button("OK");
    f.content_pane().add_with(ok, "South");
    window::pack(w);
    f.set_start_position(StartPosition::CenterInScreen);
    f.show();
    w.validate();
    let y = |c: Component| c.convert_point(flatlaf::Point::new(0, 0), f.root_pane().component()).y;
    assert_eq!((y(tools), y(content), y(ok)), (0, 25, 225));
    assert!(y(status.component()) > 240);
    let screen = window::screen_bounds(None);
    assert!((w.x() + w.width() / 2 - screen.width / 2).abs() < 3);

    // cancel button
    let clicks = Rc::new(Cell::new(0));
    let n = clicks.clone();
    ok.on_action(move |_| n.set(n.get() + 1));
    f.set_cancel_button(Some(ok));
    let key = |k: &str| input::key_event(w, &KeyEvent { kind: KeyEventKind::Pressed, key: k.into(), ch: None, modifiers: 0, consumed: false });
    assert!(key("ESCAPE"));
    ok.request_focus();
    key("ESCAPE");
    assert_eq!(clicks.get(), 2);
    let keys = Rc::new(RefCell::new(String::new()));
    let k2 = keys.clone();
    f.set_key_preview(Some(move |k: &KeyEvent| {
        *k2.borrow_mut() += &k.key;
        k.key == "ESCAPE"
    }));
    key("ESCAPE");
    key("X");
    assert_eq!((clicks.get(), keys.borrow().as_str()), (2, "ESCAPEX"));

    // waiting
    let pane = Component::panel(BorderLayout::new(0, 0));
    f.set_wait_pane(Some(pane));
    assert!(!pane.is_visible());
    f.set_waiting(true);
    assert!(pane.is_visible() && f.is_wait_cursor_visible() && w.cursor() == Cursor::Wait);
    f.set_waiting(false);
    assert!(!pane.is_visible() && w.cursor() == Cursor::Default);

    // idle
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    f.on_idle_change(move |v| l.borrow_mut().push(v));
    f.set_idle_threshold(30);
    flatlaf::ui::timer::run_due(std::time::Instant::now() + std::time::Duration::from_millis(40));
    assert!(f.is_idle());
    key("X");
    assert_eq!(log.take(), [true, false]);
    window::close(w);
}

#[test]
fn eye_dropper() {
    use flatlaf::swing::window::{self, WindowHost};
    use flatlaf::ui::event::*;
    struct Host;
    impl WindowHost for Host {
        fn window_shown(&self, _: Component) {}
        fn window_hidden(&self, _: Component) {}
        fn capture_screen(&self, _: Option<Component>) -> Option<(Image, Rectangle)> {
            // screen with scale factor 2
            let i = Image::paint(400, 400, |g| {
                for (n, c) in [0xff0000, 0x00ff00, 0x0000ff, 0x123456].into_iter().enumerate() {
                    g.set_color(Color::from_rgb_u32(c));
                    g.fill_rect(n as i32 * 100, 0, 100, 400);
                }
            });
            i.map(|i| (i, Rectangle::new(1000, 0, 200, 200)))
        }
    }
    setup();
    window::set_window_host(Some(Rc::new(Host)));
    let chooser = Component::color_chooser(Color::rgb(1, 2, 3));
    let p = eye_dropper_panel(chooser);
    assert_eq!(p.name, "Grab from Screen");
    let w = window::frame("");
    window::set_content_pane(w, p.component);
    window::pack(w);
    w.set_bounds(Rectangle::new(1000, 100, w.width(), w.height()));
    w.validate();
    shot("dropper0", &image_of(p.component));
    let all = flatlaf_swingx::utilities::all_components(p.component);
    let button = *all.iter().find(|c| c.name().as_deref() == Some("EyeDropper.button")).unwrap();
    let field = |text: &str| all.iter().copied().find(|c| c.text() == text).unwrap_or_else(|| panic!("{text}"));
    let (hex, rgb) = (field("010203"), field("1, 2, 3"));
    let send = |kind, x: i32| {
        let e = MouseEvent { kind, x: 0, y: 0, window_x: x, window_y: 20, button: MouseButton::Left, modifiers: 0, click_count: 1, popup_trigger: false };
        flatlaf::ui::dispatch_event(button, &Event::Mouse(e));
    };
    send(MouseEventKind::Pressed, 10);
    send(MouseEventKind::Dragged, 60);
    assert_eq!((hex.text().as_str(), chooser.chooser_color()), ("00FF00", Color::rgb(1, 2, 3)));
    send(MouseEventKind::Dragged, 101);
    shot("dropper1", &image_of(p.component));
    send(MouseEventKind::Released, 160);
    assert_eq!((rgb.text().as_str(), chooser.chooser_color()), ("18, 52, 86", Color::rgb(0x12, 0x34, 0x56)));
    hex.set_text("#ff8000");
    hex.fire(flatlaf::ui::component::ListenerKind::Action);
    assert_eq!(chooser.chooser_color(), Color::rgb(255, 128, 0));
    rgb.set_text("1, 2, 300");
    rgb.fire(flatlaf::ui::component::ListenerKind::Action);
    assert_eq!(rgb.text(), "255, 128, 0");
    window::set_window_host(None);
}
fn image_of(c: Component) -> Image {
    Image::paint(c.width() as u32, c.height() as u32, |g| c.paint(g)).unwrap()
}

/// Body of an HTML text without line breaks between blocks.
fn body(p: &JXEditorPane) -> String {
    let t = p.text();
    let a = t.find("<body>\n").unwrap() + 7;
    t[a..t.find("  </body>").unwrap()].trim_end().replace(">\n", ">")
}

#[test]
fn editor_pane_html() {
    setup();
    let html = |s: &str| body(&JXEditorPane::new("text/html", s));
    // unchanged
    for s in [
        "<p>one <b>two</b></p><p align=\"center\">three<br>four</p><h2>H &lt;<i>x</i></h2><pre>a  b\nc</pre>",
        "<ul><li>a</li><li>b<ol><li>c</li><li></li></ol></li><li>d</li></ul><p>x</p>",
        "<div>one</div><hr><div>two<br><br><u>three</u></div>",
        "a <a href=\"http://x?a&amp;b\">link</a> <span style=\"color: #ff0000; font-size: 18px\">red</span><code>c</code><sup>2</sup>",
        "<blockquote><p>q</p></blockquote>",
        "<p>i <img src=\"none.png\" alt=\"n\"> j</p>",
    ] {
        assert_eq!(html(s), s);
    }
    // like in Java
    assert_eq!(
        html("<ul><li>a<li>b</ul><ol><li>x</ol>one<br>two<hr>three &amp; <a href='http://x'>link</a><font color=red size=5>f</font><h2>H</h2>"),
        "<ul><li>a</li><li>b</li></ul><ol><li>x</li></ol><div>one<br>two</div><hr><div>three &amp; <a href=\"http://x\">link</a><span style=\"color: #ff0000; font-size: 18px\">f</span></div><h2>H</h2>"
    );
    assert_eq!(html("<head><title>t</title></head>  <p>  a\n b  </p> <p></p>\n<div align=right>c</div>"), "<p>a b</p><p></p><div align=\"right\">c</div>");
    assert_eq!(html("<table><tr><td>a<td>b<tr><td>c</table>"), "a\tb<br>c");
    assert_eq!((html(""), html("x")), (String::new(), "x".into()));
}

#[test]
fn editor_pane_commands() {
    setup();
    const TEXT: &str = "<p>one two</p><p>three</p>";
    let run = |from: usize, to: usize, command: &str| {
        let p = JXEditorPane::new("text/html", TEXT);
        // positions in Java start at 1
        p.component().select(from - 1, to - 1);
        assert!(p.do_command(command), "{command}");
        let r = body(&p);
        p.do_command("undo");
        assert_eq!(body(&p), TEXT, "undo {command}");
        p.do_command("redo");
        assert_eq!(body(&p), r, "redo {command}");
        r
    };
    for (c, expected) in [
        ("font-bold", "<p>one <b>two</b></p><p>three</p>"),
        ("font-italic", "<p>one <i>two</i></p><p>three</p>"),
        ("font-underline", "<p>one <u>two</u></p><p>three</p>"),
        ("center-justify", "<p align=\"center\">one two</p><p>three</p>"),
        ("right-justify", "<p align=\"right\">one two</p><p>three</p>"),
        ("InsertOrderedList", "<p>one </p><ol><li></li></ol><p>two</p><p>three</p>"),
        ("InsertUnorderedListItem", "<p>one </p><ul><li></li></ul><p>two</p><p>three</p>"),
        ("InsertPre", "<p>one </p><pre></pre><p>two</p><p>three</p>"),
        ("InsertHR", "<p>one </p><hr><p>two</p><p>three</p>"),
        ("cut", "<p>one </p><p>three</p>"),
    ] {
        assert_eq!(run(5, 8, c), expected, "{c}");
    }
    assert_eq!(run(3, 12, "center-justify"), "<p align=\"center\">one two</p><p align=\"center\">three</p>");

    let p = JXEditorPane::new("text/html", TEXT);
    p.component().select(4, 7);
    p.do_command("font-bold");
    p.do_command("font-bold");
    assert_eq!(body(&p), TEXT);
    p.component().select(2, 11);
    p.do_command("font-bold");
    assert_eq!(body(&p), "<p>on<b>e two</b></p><p><b>thr</b>ee</p>");

    let commands = p.commands();
    assert!(commands.len() == 88 && commands.contains(&"InsertHR") && p.has_command("cut") && !p.has_command("xyz") && !p.do_command("xyz"));
    let p = JXEditorPane::new("text/plain", "line");
    assert_eq!((p.commands().len(), p.has_command("font-bold")), (64, false));
    p.component().set_caret_position(4);
    p.component().replace_selection("x\ny");
    assert_eq!(p.text(), "linex\ny");
    p.do_command("undo");
    assert_eq!(p.text(), "line");
}

#[test]
fn editor_pane_paragraphs() {
    use flatlaf::swing::input;
    use flatlaf::ui::component::ListenerKind;
    use flatlaf::ui::event::*;
    setup();
    let p = JXEditorPane::new("text/html", "<p>one two</p><p>three</p>");
    let s = p.paragraph_selector();
    assert_eq!((s.combo_len(), s.selected_item().as_str()), (8, Some("p")));
    let choose = |i: usize| {
        s.set_selected_index(Some(i));
        s.fire(ListenerKind::Action);
    };
    p.component().set_caret_position(2);
    choose(1);
    assert_eq!(body(&p), "<h1>one two</h1><p>three</p>");
    p.component().set_caret_position(9);
    assert_eq!(s.selected_item().as_str(), Some("p"));
    p.component().set_caret_position(2);
    assert_eq!(s.selected_item().as_str(), Some("h1"));
    p.component().select(2, 11);
    choose(7);
    assert_eq!(body(&p), "<pre>one two</pre><pre>three</pre>");

    // enter key
    let w = flatlaf::swing::window::frame("");
    flatlaf::swing::window::content_pane(w).add(p.component());
    w.set_size(400, 300);
    flatlaf::swing::window::show(w);
    p.component().request_focus();
    let enter = || {
        let e = KeyEvent { kind: KeyEventKind::Pressed, key: "ENTER".into(), ch: None, modifiers: 0, consumed: false };
        assert!(input::key_event(w, &e));
    };
    p.component().set_caret_position(3);
    enter();
    assert_eq!(body(&p), "<pre>one\n two</pre><pre>three</pre>");
    p.set_text("<h1>H</h1>");
    p.component().set_caret_position(1);
    enter();
    assert_eq!((body(&p).as_str(), p.paragraph_tag()), ("<h1>H</h1><p></p>", "p"));
    p.set_text("<ul><li>a</li></ul>");
    p.component().set_caret_position(1);
    enter();
    p.component().replace_selection("b");
    assert_eq!(body(&p), "<ul><li>a</li><li>b</li></ul>");
    enter();
    enter();
    assert_eq!(body(&p), "<ul><li>a</li><li>b</li></ul><div></div>");

    // find
    let a = p.searchable().search(Some(&regex::Regex::new("b").unwrap()), None, false);
    assert_eq!((a, p.component().selected_text().as_deref()), (Some(2), Some("b")));

    p.set_text("<h1>Heading 1</h1><h2>Heading 2</h2><p>Text with <b>bold</b>, <i>italic</i> and <a href='x'>link</a>.</p><ul><li>item</li><li>item with a long text that is wrapped at the end of the line<ol><li>one</li><li>two</li></ol></li></ul><hr><pre>mono\n  spaced</pre><p align=center>center</p>");
    p.component().set_caret_visible(false);
    shot("editor", &image(p.component(), 330, 360));
}

#[test]
fn search_field_options() {
    use flatlaf_swingx::search::RecentSearches;
    use flatlaf_swingx::{LayoutStyle, SearchMode};
    setup();
    let f = JXSearchField::new("Search");
    let c = f.component();
    let p = Component::panel(BorderLayout::new(0, 0));
    p.add_to(c, "Center");
    let w = window::frame("Test");
    window::set_content_pane(w, p);
    w.set_size(300, 60);
    window::show(w);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    f.on_search(move |s| l.borrow_mut().push(s.to_string()));
    // find, clear and popup button; the x location is compared with the center
    let buttons = || {
        w.validate();
        [f.find_button(), f.cancel_button(), f.popup_button()].map(|b| {
            if !b.is_visible() || !b.parent().unwrap().is_visible() {
                "-"
            } else if b.location_in_root().x < 150 {
                "left"
            } else {
                "right"
            }
        })
    };
    // same as in Java
    assert_eq!(buttons(), ["left", "-", "-"]);
    c.set_text("abc");
    assert_eq!(buttons(), ["left", "right", "-"]);
    f.set_layout_style(LayoutStyle::Vista);
    assert_eq!(buttons(), ["-", "right", "-"]);
    f.set_search_mode(SearchMode::Regular);
    assert_eq!(buttons(), ["right", "-", "-"]);
    f.set_layout_style(LayoutStyle::Mac);
    let menu = Component::new_popup_menu();
    f.set_find_popup_menu(Some(menu));
    assert_eq!(buttons(), ["-", "right", "left"]);
    f.set_use_separate_popup_button(true);
    c.set_text("");
    assert_eq!(buttons(), ["left", "-", "right"]);
    f.set_layout_style(LayoutStyle::Vista);
    assert_eq!(buttons(), ["right", "-", "right"]);
    assert!(f.find_button().location_in_root().x < f.popup_button().location_in_root().x);
    f.set_find_popup_menu(None);
    f.set_use_separate_popup_button(false);
    f.set_layout_style(LayoutStyle::Mac);

    // regular mode searches only on request
    assert!(log.borrow().is_empty());
    c.set_text("one");
    f.find_button().do_click();
    assert!(log.borrow().is_empty() && c.has_focus());
    f.find_button().do_click();
    assert_eq!(log.take(), ["one"]);
    f.cancel_button().do_click();
    assert!(c.text().is_empty() && log.borrow().is_empty());
    c.set_enabled(false);
    assert!(!f.find_button().is_enabled() && !f.cancel_button().is_enabled());
    c.set_enabled(true);
    c.set_editable(false);
    assert!(f.find_button().is_enabled() && !f.cancel_button().is_enabled());
    c.set_editable(true);

    // recent searches in a file
    let file = std::env::temp_dir().join(format!("flatlaf-recent-{}", std::process::id())).join("searches.txt");
    f.set_recent_searches_store(Some(Rc::new(RecentSearches::with_file(&file))));
    assert_eq!(buttons(), ["-", "-", "left"]);
    f.set_find_popup_menu(None);
    for s in ["one", "two"] {
        c.set_text(s);
        assert!(flatlaf::swing::input::key_event(w, &KeyEvent { kind: KeyEventKind::Pressed, key: "ENTER".into(), ch: None, modifiers: 0, consumed: false }));
    }
    assert_eq!(f.recent_searches().unwrap(), ["two", "one"]);
    assert_eq!(RecentSearches::with_file(&file).texts(), ["two", "one"]);
    std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn month_view_options() {
    setup();
    let day = |m, d| NaiveDate::from_ymd_opt(2024, m, d).unwrap();
    let m = JXMonthView::new();
    m.set_first_displayed_day(day(3, 1));
    let size = m.preferred_size();
    m.set_flagged_dates([day(3, 1)]);
    m.add_flagged_dates([day(3, 4)]);
    assert_eq!(m.flagged_dates().len(), 2);
    m.remove_flagged_dates([day(3, 1)]);
    assert_eq!(m.flagged_dates().into_iter().collect::<Vec<_>>(), [day(3, 4)]);

    assert_eq!(m.days_of_the_week(), ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]);
    m.set_days_of_the_week(Some(["long name", "b", "c", "d", "e", "f", "g"]));
    assert!(m.preferred_size().width > size.width);
    m.set_days_of_the_week(None);
    assert_eq!(m.preferred_size(), size);

    // the title is a link
    let zoomed = Rc::new(Cell::new(0));
    let z = zoomed.clone();
    m.on_zoom(move |_| z.set(z.get() + 1));
    m.set_traversable(true);
    let size = m.preferred_size();
    m.set_size(size.width, size.height);
    let click = |x, y| {
        let e = MouseEvent { kind: MouseEventKind::Pressed, x, y, window_x: x, window_y: y, button: MouseButton::Left, modifiers: 0, click_count: 1, popup_trigger: false };
        flatlaf::ui::dispatch_event(m.component(), &Event::Mouse(e));
    };
    click(size.width / 2, 14);
    assert_eq!(zoomed.get(), 0);
    m.set_zoomable(true);
    assert_eq!(m.preferred_size(), size);
    click(size.width / 2, 14);
    assert_eq!(zoomed.get(), 1);
}

#[test]
fn table_options() {
    use flatlaf::swing::table::{DefaultTableModel, SortOrder};
    setup();
    let rows = [["b", "1", "x"], ["a", "2", "y"]].iter().map(|r| r.map(Value::str).to_vec()).collect();
    let t = JXTable::new(Rc::new(DefaultTableModel::new(&["A", "B", "C"], rows)));
    let c = t.component();
    let text = |r, col| t.string_at(r, col);
    // same as in Java
    assert_eq!(t.sorted_column(), None);
    t.set_sort_order(0, SortOrder::Ascending);
    assert_eq!((t.sorted_column(), text(0, 0).as_str()), (Some(0), "a"));
    c.set_cell_value(Value::str("z"), 0, 0);
    assert_eq!(text(0, 0), "b");
    t.set_sorts_on_updates(false);
    c.set_cell_value(Value::str("a"), 1, 0);
    assert_eq!((text(0, 0), text(1, 0)), ("b".into(), "a".into()));
    t.sort();
    assert_eq!(text(0, 0), "a");
    t.set_column_sequence(&["C", "A"]);
    assert_eq!(c.table_columns().iter().map(|c| c.model_index).collect::<Vec<_>>(), [2, 0, 1]);
    assert_eq!(t.column_margin(), 0);
    t.set_column_margin(9);
    assert_eq!(t.column_margin(), 9);

    // editing stops if the focus moves to another component
    let field = Component::text_field("", 5);
    let p = Component::panel(BorderLayout::new(0, 0));
    p.add_to(Component::scroll_pane(c), "Center");
    p.add_to(field, "South");
    let w = window::frame("Test");
    window::set_content_pane(w, p);
    w.set_size(300, 200);
    window::show(w);
    for terminate in [true, false] {
        t.set_terminate_edit_on_focus_lost(terminate);
        c.request_focus();
        assert!(c.edit_cell_at(0, 2));
        let e = c.table_editor_component().unwrap();
        e.request_focus();
        e.set_text(if terminate { "new" } else { "no" });
        field.request_focus();
        assert_eq!((c.is_table_editing(), text(0, 2).as_str()), (!terminate, "new"));
    }
}

#[test]
fn tree_utilities() {
    use flatlaf::swing::tree::{DefaultTreeModel, TreeModel};
    use flatlaf_swingx::utilities::{set_tree_enabled, tree_nodes, TreeOrder};
    let m = DefaultTreeModel::new("r");
    for s in ["a", "b"] {
        let n = m.add(0, s);
        m.add(n, format!("{s}1"));
        m.add(n, format!("{s}2"));
    }
    let names = |from, o| tree_nodes(&m, from, o).into_iter().map(|n| flatlaf::swing::renderer::value_text(&m.value(n))).collect::<Vec<_>>().join(" ");
    // same as in Java
    assert_eq!(names(None, TreeOrder::Preorder), "r a a1 a2 b b1 b2");
    assert_eq!(names(None, TreeOrder::BreadthFirst), "r a b a1 a2 b1 b2");
    assert_eq!(names(None, TreeOrder::Postorder), "a1 a2 a b1 b2 b r");
    assert_eq!(names(m.child(0, 1), TreeOrder::Preorder), "b b1 b2");

    let p = Component::panel(BorderLayout::new(0, 0));
    let b = Component::button("x");
    p.add_to(b, "Center");
    set_tree_enabled(p, false);
    assert!(!p.is_enabled() && !b.is_enabled());
}
