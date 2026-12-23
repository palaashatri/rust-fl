//! Paints text areas. The images can be compared with those of the Java library if `SHOTS` is set to a directory.

use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::icons::Icon;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::ui::timer;
use flatlaf::{Color, Component, Font};
use flatlaf_rsyntaxtextarea::parser::{Level, Parser, ParserNotice};
use flatlaf_rsyntaxtextarea::search::{self, SearchContext};
use flatlaf_rsyntaxtextarea::theme::THEMES;
use flatlaf_rsyntaxtextarea::{RSyntaxTextArea, TextScrollPane, Theme};

#[derive(Debug)]
struct Dot;

impl Icon for Dot {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn icon_width(&self) -> i32 {
        10
    }
    fn icon_height(&self) -> i32 {
        10
    }
    fn paint_icon(&self, _: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        g.set_color(Color::RED);
        g.fill_oval(x as f32, y as f32, 9.0, 9.0);
    }
}

struct TestParser;

impl Parser for TestParser {
    fn parse(&self, area: &RSyntaxTextArea) -> Vec<ParserNotice> {
        let find = |s: &str| area.text().find(s).unwrap();
        let mut warning = ParserNotice::with_range("warn", 15, find("sum = 0"), 3);
        warning.level = Level::Warning;
        vec![ParserNotice::with_range("err", 13, find("return \"text"), 6), warning]
    }
}

fn shot(name: &str, i: &Image) {
    if let Ok(d) = std::env::var("SHOTS") {
        std::fs::write(format!("{d}/{name}.png"), i.encode_png().unwrap()).unwrap();
    }
}
fn paint(c: Component) -> Image {
    let d = c.preferred_size();
    c.set_size(d.width, d.height);
    c.validate();
    Image::paint(c.width() as u32, c.height() as u32, |g| c.paint(g)).unwrap()
}

#[test]
fn themes() {
    FlatLightLaf::setup();
    let text = include_str!("data/Demo.java");
    let font = Font::new("DejaVu Sans Mono", Font::PLAIN, 13.0);
    let find = |s: &str| text.find(s).unwrap();
    for name in ["none", "default", "dark", "monokai", "idea"] {
        let a = RSyntaxTextArea::new("", 25, 70);
        a.set_font(Some(font.clone()));
        a.set_syntax_editing_style("text/java");
        a.set_code_folding_enabled(true);
        a.set_text(text);
        a.set_marking_occurrences(true);
        a.set_mark_occurrences_delay(1);
        a.set_painting_tab_lines(true);
        a.set_margin_line_enabled(true);
        a.set_margin_line_position(60);
        let sp = TextScrollPane::new(&a);
        let g = sp.gutter();
        sp.set_icon_area_enabled(true);
        g.set_bookmarking_enabled(true);
        g.set_bookmark_icon(Some(Rc::new(Dot)));
        match THEMES.iter().find(|t| t.0 == name) {
            Some(t) => Theme::from_xml(t.1, Some(&font)).unwrap().apply(&a),
            None => g.set_line_number_font(font.derive_size(12.0)),
        }
        g.toggle_bookmark(6);
        let parser: Rc<dyn Parser> = Rc::new(TestParser);
        a.add_parser(parser.clone());
        a.force_reparsing(&parser);
        a.set_caret_position(find("n) {") + 4);
        search::mark_all(&a, &SearchContext::new("return"));
        std::thread::sleep(std::time::Duration::from_millis(5));
        timer::run_due(std::time::Instant::now());
        let i = paint(sp.component());
        println!("{name} {:?} area {:?} gutter {:?} line height {}", sp.size(), a.size(), g.size(), a.line_height());
        shot(&format!("rsta-{name}-rust"), &i);
    }
}
