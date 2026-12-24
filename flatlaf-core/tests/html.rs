//! HTML text in components (counterpart of `TestFlatHTML` and `TestFlatTabbedPane.disabledHtmlTab`).

mod common;

use flatlaf::graphics::Image;
use flatlaf::laf::client_properties::STYLE;
use flatlaf::ui::{Component, Kind};
use flatlaf::Value;

fn height(html: &str) -> i32 {
    Component::label(html).preferred_size().height
}

/// Absolute font sizes are relative to the font of the component,
/// which requires a `BASE_SIZE` rule in Swing.
#[test]
fn absolute_font_sizes_scale() {
    let _lock = common::setup(false);
    let (h, small, large) = ("<html>some text</html>", "<html><small>some</small></html>", "<html><span style='font-size: x-large'>some</span></html>");
    let normal = [height(h), height(small), height(large)];
    assert!(normal[1] < normal[0] && normal[2] > normal[0], "{normal:?}");
    common::scale_font(2.0);
    for (html, normal) in [h, small, large].into_iter().zip(normal) {
        // tags may have any case, but values in CSS are case-sensitive in Swing
        let upper = if html.contains("style") { None } else { Some(html.to_uppercase()) };
        for html in [Some(html.to_string()), upper].into_iter().flatten() {
            let scaled = height(&html);
            assert!((scaled - normal * 2).abs() <= 2, "{html}: {normal} -> {scaled}");
        }
    }
}

#[test]
fn head_and_style_tags() {
    let _lock = common::setup(false);
    let body = "some <small>small</small> text";
    let expected = Component::label(&format!("<html>{body}</html>")).preferred_size();
    for html in [
        format!("<html><body>{body}</body></html>"),
        format!("<html><head><title>test</title></head>{body}</html>"),
        format!("<html><head id=\"abc\"><title>test</title></head><body>{body}</body></html>"),
        format!("<html><style>body {{ color: #f00; }}</style><body>{body}</body></html>"),
        format!("<html><style type='text/css'>body {{ color: #f00; }}</style><body>{body}</body></html>"),
    ] {
        assert_eq!(Component::label(&html).preferred_size(), expected, "{html}");
    }
}

#[test]
fn component_without_font() {
    let _lock = common::setup(false);
    let label = Component::label("");
    label.set_font(None);
    label.set_text("<html>foo<br>bar</html>");
    label.preferred_size();
}

/// Disabled tabs with HTML text use the disabled text color, and get their color back when enabled.
#[test]
fn disabled_html_tab() {
    let _lock = common::setup(false);
    let tabs = Component::tabbed_pane();
    tabs.add_tab("first", Component::new(Kind::Panel));
    tabs.add_tab("<html>some <b>bold</b> text</html>", Component::new(Kind::Panel));
    tabs.set_size(400, 200);
    tabs.do_layout();
    let paint = || {
        let image = Image::paint(400, 200, |g| tabs.paint(g)).unwrap();
        image.pixmap().data().to_vec()
    };

    let enabled = paint();
    tabs.set_tab_enabled_at(1, false);
    let disabled = paint();
    assert_ne!(enabled, disabled);
    assert_eq!(disabled, paint());

    tabs.put_client_property(STYLE, "disabledForeground: #f00");
    assert_ne!(disabled, paint());
    tabs.put_client_property(STYLE, Value::Null);
    tabs.set_tab_enabled_at(1, true);
    assert_eq!(enabled, paint());
}

#[test]
fn anchors() {
    let _lock = common::setup(false);
    let font = Component::label("").font_or_default();
    let v = flatlaf::swing::html::HtmlView::of("<html>first<br><a name='x'>second</a><p id=\"y\">third", &font);
    let (x, y) = (v.anchor_y(200, "x").unwrap(), v.anchor_y(200, "y").unwrap());
    assert!(0 < x && x < y && y < v.height, "{x} {y} {}", v.height);
    assert_eq!(v.anchor_y(200, "z"), None);
}
