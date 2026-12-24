//! Themes, copied text, macros, templates, files, tooltips and the error strip.
//! The files in `tests/data/java` were written by the Java library.

use std::cell::RefCell;
use std::rc::Rc;

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::window;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use flatlaf::ui::{dispatch_event, timer};
use flatlaf::{Color, Component, Font, Point};
use flatlaf_rsyntaxtextarea::actions;
use flatlaf_rsyntaxtextarea::macros::{self, Macro};
use flatlaf_rsyntaxtextarea::parser::{Level, Parser, ParserNotice, TaskTagParser};
use flatlaf_rsyntaxtextarea::templates::{self, CodeTemplate, StaticCodeTemplate};
use flatlaf_rsyntaxtextarea::text_area::default_font;
use flatlaf_rsyntaxtextarea::text_editor_pane::{self, LineSeparator, LocalFile};
use flatlaf_rsyntaxtextarea::theme::THEMES;
use flatlaf_rsyntaxtextarea::token_maker::{SYNTAX_STYLE_JAVA, SYNTAX_STYLE_NONE};
use flatlaf_rsyntaxtextarea::{html_util, rtf, ErrorStrip, RSyntaxTextArea, TextEditorPane, TextScrollPane, Theme};

fn typed(c: Component, text: &str) {
    for ch in text.chars() {
        dispatch_event(c, &Event::Key(KeyEvent { kind: KeyEventKind::Typed, key: ch.to_string(), ch: Some(ch), modifiers: 0, consumed: false }));
    }
}
fn mouse(c: Component, kind: MouseEventKind, x: i32, y: i32) {
    let l = c.location_in_root();
    let e = MouseEvent { kind, x, y, window_x: l.x + x, window_y: l.y + y, button: MouseButton::Left, modifiers: 0, click_count: 1, popup_trigger: false };
    dispatch_event(c, &Event::Mouse(e));
}
/// The default font in the size that it has on Linux, where the files were written.
fn java_font() -> Font {
    default_font().derive_size(13.0)
}
/// Replaces the default font of Linux in a file written by Java with that of this platform.
fn with_default_font(java: &str, name: &str) -> String {
    let font = default_font();
    if font.family() == Font::MONOSPACED { java.into() } else { java.replace(name, font.family()) }
}
fn java_area(text: &str) -> RSyntaxTextArea {
    let area = RSyntaxTextArea::new("", 20, 60);
    area.set_font(Some(java_font()));
    area.set_syntax_editing_style(SYNTAX_STYLE_JAVA);
    area.set_text(text);
    area
}
fn theme(name: &str) -> Theme {
    Theme::from_xml(THEMES.iter().find(|t| t.0 == name).unwrap().1, Some(&java_font())).unwrap()
}

#[test]
fn saved_themes() {
    FlatLightLaf::setup();
    for (name, java) in [
        ("dark", include_str!("data/java/dark.xml")),
        ("idea", include_str!("data/java/idea.xml")),
        ("monokai", include_str!("data/java/monokai.xml")),
        ("default", include_str!("data/java/default.xml")),
    ] {
        let area = java_area("");
        let _pane = TextScrollPane::new(&area);
        theme(name).apply(&area);
        let xml = Theme::of(&area).to_xml();
        // the order of attributes is different, and the color of selected text depends on the look and feel
        let lines = |s: &str| {
            let normalize = |l: &str| {
                let mut parts: Vec<_> = l.trim().trim_end_matches("/>").split(' ').filter(|p| !(l.contains("<selection") && p.starts_with("fg="))).collect();
                parts.sort();
                parts.join(" ")
            };
            s.lines().filter(|l| !l.contains("<?") && !l.contains("<!")).map(normalize).collect::<Vec<_>>()
        };
        assert_eq!(lines(&xml), lines(&with_default_font(java, Font::MONOSPACED)), "{name}");
        assert_eq!(Theme::from_xml(&xml, None).unwrap().to_xml(), xml);
    }
    assert!(Theme::from_xml("<foo/>", None).is_err());
}

#[test]
fn copied_text() {
    FlatLightLaf::setup();
    for (name, java_rtf, java_html) in
        [("dark", include_str!("data/java/dark.rtf"), include_str!("data/java/dark.html")), ("idea", include_str!("data/java/idea.rtf"), include_str!("data/java/idea.html"))]
    {
        let text = include_str!("data/Demo.java");
        let area = java_area(text);
        theme(name).apply(&area);
        let all = 0..area.doc().len();
        assert_eq!(rtf::text_as_rtf(&area, all.clone()), with_default_font(java_rtf, "Courier"));
        assert_eq!(html_util::text_as_html(&area, all), with_default_font(java_html, Font::MONOSPACED));
        assert_eq!(rtf::plain_text(java_rtf).unwrap(), text);
    }
    assert!(rtf::plain_text("foo").is_err());
}

#[test]
fn macros() {
    FlatLightLaf::setup();
    let m = Macro::from_xml(include_str!("data/java/macro.xml")).unwrap();
    assert_eq!(m.name, "a & b");
    assert_eq!(m.records.iter().map(|r| (r.id.as_str(), r.command.as_str())).collect::<Vec<_>>(), [("default-typed", "<]]>"), ("caret-down", "")]);
    assert_eq!(Macro::from_xml(&m.to_xml()).unwrap(), m);

    let area = RSyntaxTextArea::new("a\nb", 5, 20);
    area.set_caret_position(0);
    macros::begin_recording();
    typed(area.component(), "x{");
    area.perform_action("caret-end-line");
    macros::end_recording();
    typed(area.component(), "-");
    assert_eq!(area.text(), "x{a-\nb");
    area.set_caret_position(area.doc().len());
    area.playback_last_macro();
    assert_eq!(area.text(), "x{a-\nbx{");
}

#[test]
fn code_templates() {
    FlatLightLaf::setup();
    let t = StaticCodeTemplate::from_xml(include_str!("data/java/template.xml")).unwrap();
    assert_eq!(t, StaticCodeTemplate::new("for", "for (int i = 0; i < ", "; i++) {\n\t\n}<&\"'"));
    assert_eq!(StaticCodeTemplate::from_xml(&t.to_xml().unwrap()).unwrap(), t);

    templates::add(Rc::new(t));
    templates::set_enabled(true);
    let area = java_area("  for");
    area.perform_action("RSTA.TemplateAction");
    assert_eq!(area.text(), "  for (int i = 0; i < ; i++) {\n  \t\n  }<&\"'");
    assert_eq!(area.caret_position(), 22);
    area.doc().undo();
    assert_eq!(area.text(), "  for");

    let dir = std::env::temp_dir().join(format!("flatlaf-templates-{}", std::process::id()));
    templates::save(&dir).unwrap();
    assert!(templates::remove("for") && !templates::remove("for"));
    assert_eq!(templates::load(&dir).unwrap(), 1);
    assert_eq!(templates::all()[0].id(), "for");
    templates::set_enabled(false);
    assert!(templates::find(&area).is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn files() {
    FlatLightLaf::setup();
    let dir = std::env::temp_dir().join(format!("flatlaf-files-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.txt");
    std::fs::write(&path, b"\xff\xfea\0\r\0\n\0\xdf\0").unwrap();

    let pane = TextEditorPane::new(5, 20);
    assert_eq!((pane.file_name().as_str(), pane.is_dirty()), ("Untitled.txt", false));
    let changes: Rc<RefCell<Vec<String>>> = Rc::default();
    let c = changes.clone();
    pane.add_property_listener(Rc::new(move |_, name, _, new| {
        if name.starts_with("TextEditorPane") {
            c.borrow_mut().push(format!("{name}={new:?}"));
        }
    }));
    let changed = |name: &str| std::mem::take(&mut *changes.borrow_mut()).iter().any(|c| c.starts_with(name));

    pane.load(Rc::new(LocalFile::new(&path)), None).unwrap();
    assert!(changed(text_editor_pane::FULL_PATH_PROPERTY));
    assert_eq!((pane.text().as_str(), pane.encoding().as_str(), pane.line_separator()), ("a\nß", "UTF-16LE", LineSeparator::CrLf));
    assert!(!pane.is_dirty() && !pane.is_read_only() && !pane.is_modified_outside_editor() && pane.is_local_and_exists());
    assert!(!pane.doc().can_undo());

    typed(pane.component(), "x");
    assert!(pane.is_dirty() && changed(text_editor_pane::DIRTY_PROPERTY));
    pane.set_encoding("ISO-8859-1").unwrap();
    assert!(pane.set_encoding("foo").is_err());
    assert!(changed(text_editor_pane::ENCODING_PROPERTY));
    pane.save().unwrap();
    assert!(!pane.is_dirty());
    assert_eq!(std::fs::read(&path).unwrap(), b"xa\r\n\xdf");

    // changed by another program
    std::fs::write(&path, b"new\xdf\r").unwrap();
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(10);
    std::fs::File::options().write(true).open(&path).unwrap().set_modified(later).unwrap();
    assert!(pane.is_modified_outside_editor());
    pane.reload().unwrap();
    assert_eq!((pane.text().as_str(), pane.line_separator()), ("newß\n", LineSeparator::Cr));
    assert!(!pane.is_dirty() && !pane.is_modified_outside_editor());

    let copy = dir.join("b.txt");
    pane.save_as(Rc::new(LocalFile::new(&copy))).unwrap();
    assert_eq!((pane.file_name().as_str(), std::fs::read(&copy).unwrap().as_slice()), ("b.txt", &b"new\xdf\r"[..]));

    // a missing file is a new one
    pane.load(Rc::new(LocalFile::new(dir.join("c.txt"))), None).unwrap();
    assert_eq!((pane.text().as_str(), pane.file_name().as_str(), pane.is_dirty()), ("", "c.txt", false));
    std::fs::remove_dir_all(dir).unwrap();
}

struct TestParser;

impl Parser for TestParser {
    fn parse(&self, area: &RSyntaxTextArea) -> Vec<ParserNotice> {
        let start = area.text().find("foo").unwrap();
        let mut info = ParserNotice::new("info", 0);
        info.level = Level::Info;
        let mut warning = ParserNotice::new("other", 2);
        warning.level = Level::Warning;
        vec![ParserNotice::with_range("<unknown>", 2, start, 3), warning, info]
    }
}

#[test]
fn tips_and_error_strip() {
    FlatLightLaf::setup();
    let area = java_area(&format!("class A {{\n\n\tfoo a; // TODO: foo\n{}}}\n", "\n".repeat(16)));
    let pane = TextScrollPane::new(&area);
    let strip = ErrorStrip::new(&area);
    let w = window::frame("");
    let content = window::content_pane(w);
    content.add_with(pane.component(), "Center");
    content.add_with(strip.component(), "After");
    window::pack(w);
    window::show(w);
    assert_eq!(strip.height(), pane.height());
    assert_eq!(strip.width(), 14);

    area.add_parser(Rc::new(TestParser));
    area.add_parser(Rc::new(TaskTagParser::new()));
    area.run_parsers();
    assert_eq!(area.parser_notices().len(), 4);

    //---- tip at the text ----

    let r = area.char_rect(area.text().find("foo").unwrap() + 1);
    let p = Point::new(r.x + 1, r.y + 5);
    area.show_focusable_tip(p);
    let tip = area.focusable_tip().unwrap();
    assert!(tip.is_visible());
    let below = area.convert_point(Point::new(0, r.y + r.height), w).y;
    assert!(tip.bounds().y >= below - r.height, "{:?}", tip.bounds());
    area.show_focusable_tip(Point::new(1, r.y + 100));
    assert!(area.focusable_tip().is_none() && !tip.is_visible());

    //---- markers ----

    let height = flatlaf::swing::scroll::visible_rect(area.component()).height;
    let y = |line: i32| ((height - 1) as f32 * line as f32 / 21.0).round() as i32;
    let tip = |line: i32| flatlaf::swing::tooltip::provided_text(strip.component(), Point::new(5, y(line) + 1));
    assert_eq!(tip(2).unwrap(), "<html>Multiple markers at this line:<br>&nbsp;&nbsp;&nbsp;- <unknown><br>&nbsp;&nbsp;&nbsp;- other<br>&nbsp;&nbsp;&nbsp;- TODO: foo<br>");
    assert_eq!(tip(10).unwrap(), "Line: 11");
    strip.set_level_threshold(Level::Info);
    assert_eq!(tip(0).unwrap(), "info");
    strip.set_marker_tool_tip_provider(|n| n.len().to_string());
    assert_eq!(tip(2).unwrap(), "3");

    let image = |x: u32, y: i32| flatlaf::graphics::Image::paint(14, strip.height() as u32, |g| strip.paint(g)).unwrap().pixel(x, y as u32).unwrap();
    assert_eq!(image(2, y(2)), Color::rgb(255, 0, 128));
    assert_eq!(image(3, y(2) + 1), Color::rgb(255, 204, 229));
    assert_eq!(image(0, y(20)), Color::BLACK);

    mouse(strip.component(), MouseEventKind::Clicked, 5, y(2) + 1);
    assert_eq!(area.selected_text().as_deref(), Some("foo"));
    mouse(strip.component(), MouseEventKind::Clicked, 5, y(10) + 1);
    assert_eq!(area.caret_line_number(), 10);
    assert_eq!(image(0, y(10)), Color::BLACK);

    area.set_syntax_editing_style(SYNTAX_STYLE_NONE);
    area.run_parsers();
    assert_eq!(area.parser_notices().len(), 3);
    timer::run_due(std::time::Instant::now());
    window::close(w);
}

#[test]
fn popup_menu_icons() {
    FlatLightLaf::setup();
    let a = java_area("text");
    let icons = |a: &RSyntaxTextArea| a.create_popup_menu().children().iter().filter_map(|i| i.icon().map(|_| i.text())).collect::<Vec<_>>();
    assert!(icons(&a).is_empty());
    let names: Rc<RefCell<Vec<String>>> = Rc::default();
    let n = names.clone();
    actions::set_action_icons(Some(Rc::new(move |name| {
        n.borrow_mut().push(name.into());
        (name == "cut").then(|| flatlaf::icons::boolean_renderer_icon(true))
    })));
    assert_eq!(icons(&a), ["Cut"]);
    assert_eq!(*names.borrow(), ["undo", "redo", "cut", "copy", "paste", "delete", "selectall"]);
    actions::set_action_icons(None);
}
