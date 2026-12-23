//! Tests for the small components, with sizes and locations as in Java.

mod common;

use std::rc::Rc;

use common::*;
use flatlaf::graphics::Paint;
use flatlaf::swing::constants::*;
use flatlaf::swing::layout::{BorderLayout, FlowAlign, FlowLayout};
use flatlaf::ui::border::Border;
use flatlaf::ui::titled_border::{TitleJustification, TitlePosition};
use flatlaf::{Color, Component, Dimension, Insets};
use flatlaf_jide_oss::*;

fn with_border(b: Rc<dyn Border>, text: &str) -> Component {
    let p = Component::panel(BorderLayout::new(0, 0));
    p.add(Component::label(text));
    p.set_border(Some(b));
    p
}
fn bounds(c: Component) -> [i32; 4] {
    let b = c.bounds();
    [b.x, b.y, b.width, b.height]
}
fn layout(c: Component, w: i32, h: i32) {
    c.set_size(w, h);
    c.validate();
}

#[test]
fn partial_borders() {
    setup();
    let red = Color::RED;
    let l = Component::label("");
    let b = PartialLineBorder::new(red, 2, side::NORTH | side::WEST);
    assert_eq!(b.border_insets(l), Insets::new(2, 2, 0, 0));
    assert_eq!(PartialEtchedBorder::new(side::SOUTH).border_insets(l), Insets::new(0, 0, 2, 0));
    assert_eq!(PartialGradientLineBorder::new(vec![red], 3, side::ALL).border_insets(l), Insets::new(3, 3, 3, 3));

    let i = image(with_border(Rc::new(b), ""), 60, 30, "line");
    assert_pixel(&i, 30, 1, 0xff0000);
    assert_pixel(&i, 1, 15, 0xff0000);
    assert_pixel(&i, 59, 15, 0xf2f2f2);
    assert_pixel(&i, 30, 29, 0xf2f2f2);
    let i = image(with_border(Rc::new(PartialEtchedBorder::new(side::HORIZONTAL)), ""), 60, 30, "etched");
    for (y, c) in [(0, 0xa9a9a9), (1, 0xffffff), (2, 0xf2f2f2), (28, 0xa9a9a9), (29, 0xffffff)] {
        assert_pixel(&i, 30, y, c);
    }
    let i = image(with_border(Rc::new(PartialGradientLineBorder::new(vec![Color::BLUE, Color::WHITE], 3, side::SOUTH)), ""), 100, 30, "gradient");
    assert_pixel(&i, 0, 28, 0x0101ff);
    assert_pixel(&i, 50, 28, 0x8080ff);
    assert_pixel(&i, 99, 28, 0xfefeff);
}

#[test]
fn titled_and_icon_borders() {
    setup();
    let l = Component::label("x");
    let line = || Rc::new(PartialLineBorder::new(Color::GRAY, 1, side::ALL));
    use TitlePosition::*;
    let expected = [(AboveTop, 20, 5), (Top, 19, 5), (BelowTop, 22, 5), (AboveBottom, 5, 22), (Bottom, 5, 19), (BelowBottom, 5, 20)];
    for (p, top, bottom) in expected {
        let b = titled_border("T", line()).with_position(p).with_justification(TitleJustification::Left);
        assert_eq!(b.border_insets(l), Insets::new(top, 5, bottom, 5), "{p:?}");
    }
    assert_eq!(titled_border("T", Rc::new(PartialEtchedBorder::new(side::NORTH))).border_insets(l), Insets::new(19, 4, 4, 4));

    let icon = Rc::new(overlay_icon(OverlayIcon::Info));
    let b = IconBorder::new(icon.clone(), TOP);
    assert_eq!(b.border_insets(l), Insets::new(0, 0, 0, 12));
    b.set_horizontal_icon_alignment(LEFT);
    assert_eq!(b.border_insets(l), Insets::new(0, 12, 0, 0));
    assert_eq!(IconBorder::with_insets(icon, Insets::new(0, 20, 0, 0)).border_insets(l), Insets::new(0, 20, 0, 0));
}

#[test]
fn button_panel() {
    setup();
    let p = ButtonPanel::new(TRAILING);
    let fixed = |w: i32| {
        let b = Component::button("");
        b.set_preferred_size(Some(Dimension::new(w, 20)));
        b
    };
    let (ok, cancel, help, other) = (fixed(60), fixed(90), fixed(50), fixed(30));
    p.add_button(help, ButtonType::Help);
    p.add_button(other, ButtonType::Other);
    p.add_button(cancel, ButtonType::Cancel);
    p.add(ok);
    // three buttons with the same width and the help button with the minimum width
    assert_eq!(p.preferred_size(), Dimension::new(3 * 90 + 75 + 3 * 5, 20));
    layout(p.component(), 500, 20);
    assert_eq!([bounds(ok), bounds(cancel), bounds(other), bounds(help)], [[220, 0, 90, 20], [315, 0, 90, 20], [410, 0, 90, 20], [0, 0, 75, 20]]);
    p.set_alignment(LEADING);
    layout(p.component(), 500, 20);
    assert_eq!([ok.x(), cancel.x(), other.x(), help.x()], [0, 95, 190, 425]);
    p.set_button_order("CAO");
    p.set_alignment(CENTER);
    layout(p.component(), 460, 20);
    // the opposite group is before the other buttons
    assert_eq!([help.x(), cancel.x(), ok.x(), other.x()], [50, 130, 225, 320]);
    p.set_size_constraint(SizeConstraint::NoLessThan);
    layout(p.component(), 460, 20);
    assert_eq!([help.width(), cancel.width(), ok.width(), other.width()], [75, 90, 75, 75]);
    other.put_client_property(KEEP_PREFERRED_WIDTH, true);
    p.set_button_gap(5);
    layout(p.component(), 460, 20);
    assert_eq!(other.width(), 30);
    // vertical
    p.set_size_constraint(SizeConstraint::SameSize);
    p.set_alignment(TOP);
    assert_eq!(p.preferred_size(), Dimension::new(90, 4 * 20 + 3 * 5));
    layout(p.component(), 100, 200);
    assert_eq!([bounds(cancel), bounds(ok), bounds(help)], [[0, 0, 100, 20], [0, 25, 100, 20], [0, 180, 100, 20]]);
}

#[test]
fn button_events() {
    setup();
    let p = ButtonPanel::new(TRAILING);
    let (ok, cancel) = (button_names::button(button_names::OK), button_names::button(button_names::CANCEL));
    p.add_button(ok, ButtonType::Affirmative);
    p.add_button(cancel, ButtonType::Cancel);
    let w = show(p.component(), 300, 100);
    assert_eq!((ok.text(), cancel.text()), ("OK".to_string(), "Cancel".to_string()));
    p.fire(button_names::OK, ButtonEvent::Disable);
    assert!(!ok.is_enabled());
    p.fire(button_names::OK, ButtonEvent::Enable);
    p.fire(button_names::OK, ButtonEvent::Text("Install".into()));
    p.fire(button_names::OK, ButtonEvent::SetDefault);
    p.fire(button_names::OK, ButtonEvent::Focus);
    p.fire(button_names::CANCEL, ButtonEvent::Hide);
    w.validate();
    assert_eq!(ok.text(), "Install");
    assert!(ok.is_default_button() && ok.has_focus() && !cancel.is_visible());
    p.fire(button_names::OK, ButtonEvent::ClearDefault);
    assert!(!ok.is_default_button());
}

#[test]
fn overlayable() {
    setup();
    let field = Component::text_field("", 10);
    let label = Component::label("");
    label.set_preferred_size(Some(Dimension::new(12, 12)));
    let o = Overlayable::with_overlay(field, label, OverlayLocation::Center);
    let d = field.preferred_size();
    assert_eq!(o.preferred_size(), d);
    o.set_overlay_location_insets(Insets::new(3, 4, 5, 6));
    assert_eq!(o.preferred_size(), Dimension::new(d.width + 10, d.height + 8));
    layout(o.component(), 200, 100);
    assert_eq!(bounds(field), [4, 3, 190, 92]);
    assert_eq!(bounds(label), [93, 43, 12, 12]);
    for (location, x, y) in [(OverlayLocation::NorthWest, 0, 0), (OverlayLocation::SouthEast, 188, 88), (OverlayLocation::East, 188, 43), (OverlayLocation::South, 93, 88)] {
        o.set_overlay_location(label, location);
        layout(o.component(), 200, 100);
        assert_eq!((label.x(), label.y()), (x, y), "{location:?}");
    }
    assert_eq!(Overlayable::containing(field).map(|o| o.overlay_components()), Some(vec![label]));
    o.remove_overlay_component(label);
    assert_eq!(o.child_count(), 1);

    // the animation is above the component
    let p = InfiniteProgressPanel::new();
    o.add_overlay_component(&p, OverlayLocation::Center);
    let w = show(o.component(), 300, 200);
    assert!(!p.is_visible() && !p.is_running());
    p.start();
    w.validate();
    assert!(p.is_showing() && p.width() == 20);
    let before = shot(o.component(), "progress").to_argb();
    wait(150);
    assert_ne!(before, shot(o.component(), "progress2").to_argb());
    p.stop();
    assert!(!p.is_visible() && !p.is_running());
}

#[test]
fn meter() {
    setup();
    let m = MeterProgressBar::new(HORIZONTAL, 0, 100);
    assert_eq!(m.preferred_size(), Dimension::new(148, 6));
    m.set_value(30);
    let i = image(m.component(), 100, 20, "meter");
    // black background, bright cells up to the value and dark cells
    for (x, c) in [(0, 0x000000), (1, 0x008700), (3, 0x000000), (34, 0x008000)] {
        assert_pixel(&i, x, 10, c);
    }
    assert_pixel(&i, 1, 0, 0);
    m.set_style(MeterStyle::Plain);
    let i = image(m.component(), 100, 20, "meter-plain");
    assert_pixel(&i, 26, 10, 0x00ff00);
    assert_pixel(&i, 34, 10, 0x008000);
    let m = MeterProgressBar::new(VERTICAL, 0, 100);
    m.set_value(30);
    m.set_style(MeterStyle::Plain);
    let i = image(m.component(), 20, 80, "meter-vertical");
    assert_pixel(&i, 10, 78, 0x00ff00);
    assert_pixel(&i, 10, 1, 0x008000);
}

#[test]
fn marquee() {
    setup();
    let l = Component::label("A long text in a marquee");
    let m = MarqueePane::new(l);
    m.set_scroll_delay(10);
    m.set_scroll_amount(20);
    m.set_stay_delay(100);
    m.set_preferred_size(Some(Dimension::new(100, 20)));
    let p = Component::panel(FlowLayout::new(FlowAlign::Leading, 0, 0));
    p.add(m.component());
    m.start_auto_scrolling();
    let _w = show(p, 400, 100);
    let vp = m.viewport().unwrap();
    let max = l.width() - 100;
    assert!(max > 20 && vp.view_position().x == 0);
    let mut seen = Vec::new();
    for _ in 0..200 {
        wait(5);
        let x = vp.view_position().x;
        if seen.last() != Some(&x) {
            seen.push(x);
        }
    }
    // moves to the end and continues at the start
    assert!(seen.contains(&max) && seen.windows(2).any(|w| w == [max, 0]) && seen.contains(&20), "{seen:?}");
    m.stop_auto_scrolling();
    let x = vp.view_position().x;
    wait(200);
    assert_eq!(vp.view_position().x, x);
}

#[test]
fn text_components() {
    setup();
    let l = MultilineLabel::new("A long text that is wrapped in several lines");
    assert!(!l.is_opaque() && !l.is_focusable() && l.border().is_none());
    layout(l.component(), 100, 100);
    assert_eq!(l.preferred_size().height, 3 * l.font_metrics().height());

    let t = AutoResizingTextArea::new("one", 1, 3, 10);
    assert_eq!((t.rows(), t.min_rows(), t.max_rows()), (1, 1, 3));
    for (text, rows) in [("a\nb", 2), ("a\nb\nc\nd\ne", 3), ("", 1)] {
        t.set_text(text);
        assert_eq!(t.rows(), rows);
    }
    t.set_min_rows(2);
    assert_eq!(t.rows(), 2);

    let b = MultilineToggleButton::check_box("A long text that is wrapped in several lines");
    let w = show(b.component(), 200, 150);
    click(b.label().component());
    assert!(b.toggle_button().is_selected());
    b.set_enabled(false);
    click(b.label().component());
    assert!(b.toggle_button().is_selected() && !b.label().is_enabled());
    w.dispose();
}

#[test]
fn labeled_text_field() {
    setup();
    let f = LabeledTextField::new(None, "Find:");
    f.set_hint_text("hint");
    f.set_popup_menu_customizer(|_, menu| {
        menu.add(Component::menu_item("Match Case"));
    });
    let p = Component::panel(FlowLayout::new(FlowAlign::Leading, 5, 5));
    let other = Component::button("x");
    p.add(f.component());
    p.add(other);
    let w = show(p, 500, 300);
    other.request_focus();
    let hint = || f.text_field().client_property_str("JTextField.placeholderText");
    assert_eq!(hint().as_deref(), Some("hint"));
    f.text_field().request_focus();
    assert_eq!(hint(), None);
    type_text(w, "abc");
    assert_eq!(f.field_text(), "abc");
    assert!(flatlaf::ui::popup::popups(w).is_empty());
    key(w, "alt DOWN");
    assert_eq!(flatlaf::ui::popup::popups(w).len(), 1);
    flatlaf::ui::popup::popups(w)[0].hide();
}

/// Shows all small components in one picture.
#[test]
fn gallery() {
    setup();
    let p = Component::panel(FlowLayout::new(FlowAlign::Leading, 8, 8));
    let add = |c: Component, w: i32, h: i32| {
        c.set_preferred_size(Some(Dimension::new(w, h)));
        p.add(c);
    };
    for style in [MeterStyle::Plain, MeterStyle::Gradient] {
        let m = MeterProgressBar::new(HORIZONTAL, 0, 100);
        m.set_value(60);
        m.set_style(style);
        add(m.component(), 100, 20);
    }
    for kind in [SeparatorType::Etched, SeparatorType::Line, SeparatorType::GradientLine] {
        for a in [LEFT, CENTER, RIGHT] {
            for bar in [TOP, CENTER, BOTTOM] {
                let s = TitledSeparator::with_component(Component::label("Title"), kind, a);
                s.set_bar_alignment(bar);
                add(s.component(), 90, 20);
            }
        }
    }
    for s in [side::ALL, side::NORTH, side::EAST, side::VERTICAL, side::NORTH | side::WEST] {
        add(with_border(Rc::new(PartialLineBorder::new(Color::RED, 2, s)), "line"), 60, 30);
        add(with_border(Rc::new(PartialEtchedBorder::new(s)), "etched"), 60, 30);
        add(with_border(Rc::new(PartialGradientLineBorder::new(vec![Color::BLUE, Color::WHITE], 3, s)), "gradient"), 60, 30);
    }
    add(with_border(Rc::new(PartialLineBorder::rounded(Color::RED, 1, 5)), "round"), 60, 30);
    add(with_border(Rc::new(PartialLineBorder::rounded(Color::RED, 2, 9)), "round"), 60, 30);
    add(with_border(Rc::new(titled_border("Title", Rc::new(PartialEtchedBorder::new(side::NORTH)))), "text"), 110, 50);
    let b = titled_border("Title 2", Rc::new(PartialLineBorder::rounded(Color::GRAY, 1, 5))).with_justification(TitleJustification::Center);
    add(with_border(Rc::new(b), "text"), 110, 50);
    for icon in [OverlayIcon::Attention, OverlayIcon::Correct, OverlayIcon::Error, OverlayIcon::Info, OverlayIcon::Question] {
        p.add(overlay_label(icon));
        add(with_border(Rc::new(IconBorder::new(Rc::new(overlay_icon(icon)), BOTTOM)), "text"), 60, 30);
    }
    add(with_border(Rc::new(IconBorder::with_insets(Rc::new(overlay_icon(OverlayIcon::Info)), Insets::new(0, 20, 0, 0))), "text"), 60, 30);
    add(Gripper::new(HORIZONTAL).component(), 12, 30);
    add(Gripper::new(VERTICAL).component(), 30, 12);
    add(HeaderBox::new("Header").component(), 80, 24);
    for vertical in [true, false] {
        let g = PaintPanel::new(BorderLayout::new(0, 0));
        g.set_gradient_paint(Color::YELLOW, Color::CYAN, vertical);
        add(g.component(), 60, 30);
    }
    let g = PaintPanel::new(BorderLayout::new(0, 0));
    g.set_background_paint(Some(Paint::Color(Color::PINK)));
    add(g.component(), 60, 30);
    let i = InfiniteProgressPanel::new();
    i.start();
    add(i.component(), 40, 40);
    let f = LabeledTextField::new(Some(Rc::new(overlay_icon(OverlayIcon::Info))), "Label");
    f.set_hint_text("hint");
    let d = f.preferred_size();
    add(f.component(), 200, d.height);
    let b = MultilineToggleButton::check_box("A long text that is wrapped in several lines");
    add(b.component(), 150, 60);
    let b = MultilineToggleButton::radio_button("A long text that is wrapped in several lines");
    b.set_top_alignment();
    add(b.component(), 150, 60);
    let source = flatlaf::graphics::Image::paint(40, 20, |g| {
        g.set_color(Color::RED);
        g.fill_round_rect(0.0, 0.0, 40.0, 20.0, 8.0, 8.0);
    });
    let shadow = source.as_ref().and_then(|s| create_shadow(s, 5, 0.5, Color::BLACK)).unwrap();
    assert_eq!((shadow.width(), shadow.height()), (50, 30));
    let l = Component::panel(BorderLayout::new(0, 0));
    l.set_painter(move |g, _| {
        g.draw_image(&shadow, 5.0, 5.0);
        g.draw_image(source.as_ref().unwrap(), 8.0, 8.0);
    });
    add(l, 70, 50);
    p.set_size(900, 420);
    let img = shot(p, "gallery");
    assert_eq!(img.width() / 900, img.height() / 420);
}
