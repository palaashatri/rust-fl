//! Converts between HTML and styled documents.
//!
//! Supports paragraphs, headings, preformatted text, lists, rules, alignment, links, images and
//! styles of characters. The cells of tables become text that is separated with tabs.

use std::any::Any;
use std::fmt;
use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::icons::Icon;
use flatlaf::swing::document::{Align, CharStyle, Document, ListMarker, ParagraphKind, ParagraphStyle};
use flatlaf::swing::html::{self, Element, Node};
use flatlaf::util::ui_scale::scale_f;
use flatlaf::{ui_manager, Color, Component, Font};

/// Placeholder for images in the text.
const OBJECT: char = '\u{fffc}';
/// Font sizes for `<font size="1">` to `<font size="7">`.
const FONT_SIZES: [f32; 7] = [8.0, 10.0, 12.0, 14.0, 18.0, 24.0, 36.0];

/// Indent of the items of a list.
fn list_indent() -> f32 {
    scale_f(40.0)
}
fn list_depth(p: &ParagraphStyle) -> usize {
    (p.left_indent / list_indent()).round().max(0.0) as usize
}

/// Sets the kind of a paragraph and the space around it.
pub(crate) fn set_kind(p: &mut ParagraphStyle, kind: ParagraphKind) {
    p.kind = kind;
    let space = match kind {
        ParagraphKind::Rule => 0.0,
        ParagraphKind::Heading(_) => scale_f(8.0),
        _ => scale_f(6.0),
    };
    (p.space_above, p.space_below) = (space, space);
}
pub(crate) fn set_list_item(p: &mut ParagraphStyle, marker: ListMarker) {
    let indent = p.left_indent.max(list_indent());
    *p = ParagraphStyle { marker: Some(marker), left_indent: indent, align: p.align, ..Default::default() };
}

/// Image of a document.
struct HtmlImage {
    src: String,
    alt: String,
    image: Option<Image>,
}
impl fmt::Debug for HtmlImage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "HtmlImage({})", self.src)
    }
}
impl Icon for HtmlImage {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn icon_width(&self) -> i32 {
        self.image.as_ref().map_or(20, |i| i.width() as i32)
    }
    fn icon_height(&self) -> i32 {
        self.image.as_ref().map_or(20, |i| i.height() as i32)
    }
    fn paint_icon(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        match &self.image {
            Some(i) => g.draw_image(i, x as f32, y as f32),
            None => {
                g.set_color(Color::GRAY);
                g.draw_rect(x + 2, y + 2, 15, 15);
            }
        }
    }
}

//---- import ----

struct Import {
    paragraphs: Vec<(ParagraphStyle, Vec<(String, CharStyle)>)>,
    /// whether the last paragraph is used although it is empty
    keep: bool,
}

#[derive(Clone)]
struct State {
    text: CharStyle,
    paragraph: ParagraphStyle,
    marker: Option<ListMarker>,
}

impl Import {
    fn is_empty(&self) -> bool {
        !self.keep && self.paragraphs.last().unwrap().1.is_empty()
    }
    fn begin(&mut self, p: ParagraphStyle) {
        if self.is_empty() {
            self.paragraphs.last_mut().unwrap().0 = p;
        } else {
            self.trim_end();
            self.paragraphs.push((p, vec![]));
        }
        self.keep = false;
    }
    fn trim_end(&mut self) {
        let (p, runs) = self.paragraphs.last_mut().unwrap();
        if let Some(r) = runs.last_mut().filter(|_| p.kind != ParagraphKind::Preformatted) {
            r.0.truncate(r.0.trim_end_matches(' ').len());
            if r.0.is_empty() {
                runs.pop();
            }
        }
    }
    fn text(&mut self, t: &str, s: &State) {
        if s.paragraph.kind == ParagraphKind::Preformatted {
            for (i, line) in t.replace("\r\n", "\n").split('\n').enumerate() {
                if i > 0 {
                    self.line_break();
                }
                if !line.is_empty() {
                    self.push(line, s);
                }
            }
            return;
        }
        let mut out = String::new();
        let mut space = self.paragraphs.last().unwrap().1.last().is_none_or(|r| r.0.ends_with([' ', '\t']));
        for c in t.chars() {
            let blank = c.is_ascii_whitespace();
            if !blank || !space {
                out.push(if blank { ' ' } else { c });
            }
            space = blank;
        }
        if !out.is_empty() {
            self.push(&out, s);
        }
    }
    fn push(&mut self, t: &str, s: &State) {
        self.paragraphs.last_mut().unwrap().1.push((t.replace('\u{a0}', " "), s.text.clone()));
    }
    /// The parts of a paragraph have no space between them.
    fn line_break(&mut self) {
        self.trim_end();
        let p = &mut self.paragraphs.last_mut().unwrap().0;
        let next = ParagraphStyle { space_above: 0.0, marker: None, ..*p };
        p.space_below = 0.0;
        self.paragraphs.push((next, vec![]));
        self.keep = true;
    }

    fn children(&mut self, e: &Element, s: &State) {
        for n in &e.children {
            match n {
                Node::Text(t) => self.text(t, s),
                Node::Element(c) => self.element(c, s.clone()),
            }
        }
    }
    fn element(&mut self, e: &Element, mut s: State) {
        let tag = e.tag.as_str();
        let outer = s.paragraph;
        apply_attributes(e, &mut s);
        let t = &mut s.text;
        let kind = match tag {
            "head" | "style" | "script" | "title" => return,
            "b" | "strong" => {
                t.bold = Some(true);
                None
            }
            "i" | "em" | "cite" | "var" | "address" => {
                t.italic = Some(true);
                None
            }
            "u" => {
                t.underline = true;
                None
            }
            "s" | "strike" | "del" => {
                t.strike_through = true;
                None
            }
            "sup" => {
                t.superscript = true;
                None
            }
            "sub" => {
                t.subscript = true;
                None
            }
            "code" | "tt" | "kbd" | "samp" => {
                t.family = Some(Font::MONOSPACED.into());
                None
            }
            "a" => {
                if let Some(h) = e.attr("href") {
                    t.href = Some(h.into());
                    t.underline = true;
                    t.foreground = ui_manager::get_color("Component.linkColor").or(t.foreground);
                }
                None
            }
            "br" => return self.line_break(),
            "hr" => {
                self.begin(ParagraphStyle { kind: ParagraphKind::Rule, left_indent: s.paragraph.left_indent, ..Default::default() });
                self.keep = true;
                return self.begin(outer);
            }
            "img" => {
                let src = e.attr("src").unwrap_or_default().to_string();
                t.icon = Some(Rc::new(HtmlImage { image: html::load_image(&src), src, alt: e.attr("alt").unwrap_or_default().into() }));
                return self.push(&OBJECT.to_string(), &s);
            }
            "td" | "th" => {
                if !self.paragraphs.last().unwrap().1.is_empty() {
                    self.trim_end();
                    self.push("\t", &s);
                }
                if tag == "th" {
                    s.text.bold = Some(true);
                }
                None
            }
            "ul" | "ol" | "dir" | "menu" => {
                s.marker = Some(if tag == "ol" { ListMarker::Number } else { ListMarker::Bullet });
                s.paragraph.left_indent += list_indent();
                (s.paragraph.space_above, s.paragraph.space_below) = (0.0, 0.0);
                s.paragraph.kind = ParagraphKind::Normal;
                Some(s.paragraph)
            }
            "li" => Some(ParagraphStyle { marker: s.marker.or(Some(ListMarker::Bullet)), ..s.paragraph }),
            "blockquote" | "dd" => {
                s.paragraph.left_indent += list_indent();
                Some(s.paragraph)
            }
            "center" => {
                s.paragraph.align = Align::Center;
                Some(s.paragraph)
            }
            "p" => {
                // the first paragraph of a list item belongs to the marker
                if s.marker.is_some() && self.is_empty() {
                    None
                } else {
                    set_kind(&mut s.paragraph, ParagraphKind::Normal);
                    Some(s.paragraph)
                }
            }
            "pre" => {
                set_kind(&mut s.paragraph, ParagraphKind::Preformatted);
                Some(s.paragraph)
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                set_kind(&mut s.paragraph, ParagraphKind::Heading(tag.as_bytes()[1] - b'0'));
                Some(s.paragraph)
            }
            "div" | "tr" | "table" | "dt" | "dl" | "form" | "caption" | "body" => Some(s.paragraph),
            _ => None,
        };
        let Some(p) = kind else { return self.children(e, &s) };
        self.begin(p);
        // empty items and paragraphs are shown
        self.keep = matches!(tag, "li" | "p" | "pre") || tag.starts_with('h') && tag != "html";
        let (was_kept, count) = (self.keep, self.paragraphs.len());
        self.children(e, &s);
        self.trim_end();
        if was_kept && self.paragraphs.len() == count && self.paragraphs.last().unwrap().1.is_empty() {
            self.keep = true;
        }
        self.begin(ParagraphStyle { marker: None, ..outer });
    }
}

fn apply_attributes(e: &Element, s: &mut State) {
    let align = |v: &str| match v.trim().to_ascii_lowercase().as_str() {
        "center" | "middle" => Some(Align::Center),
        "right" => Some(Align::Right),
        "left" => Some(Align::Left),
        _ => None,
    };
    if e.tag != "img" && e.tag != "table" && e.tag != "td" && e.tag != "th" {
        if let Some(a) = e.attr("align").and_then(align) {
            s.paragraph.align = a;
        }
    }
    let t = &mut s.text;
    if e.tag == "font" {
        t.foreground = e.attr("color").and_then(html::parse_color).or(t.foreground);
        if let Some(f) = e.attr("face") {
            t.family = f.split(',').next().map(|f| f.trim().to_string());
        }
        if let Some(v) = e.attr("size").map(str::trim) {
            let n = v.parse::<i32>().ok().map(|n| if v.starts_with(['+', '-']) { 3 + n } else { n });
            t.size = n.map(|n| FONT_SIZES[(n.clamp(1, 7) - 1) as usize]).or(t.size);
        }
    }
    for (name, v) in e.attr("style").unwrap_or_default().split(';').filter_map(|d| d.split_once(':')) {
        let v = v.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "text-align" => s.paragraph.align = align(v).unwrap_or(s.paragraph.align),
            "color" => t.foreground = html::parse_color(v).or(t.foreground),
            "background-color" | "background" => t.background = html::parse_color(v).or(t.background),
            "font-family" => t.family = v.split(',').next().map(|f| f.trim().trim_matches(['"', '\'']).to_string()),
            "font-size" => t.size = v.trim_end_matches(|c: char| c.is_ascii_alphabetic()).trim().parse().ok().filter(|_| v.ends_with("px") || v.ends_with("pt") || v.ends_with(|c: char| c.is_ascii_digit())).or(t.size),
            "font-weight" => t.bold = Some(matches!(v, "bold" | "bolder") || v.parse::<i32>().is_ok_and(|w| w > 500)),
            "font-style" => t.italic = Some(v == "italic" || v == "oblique"),
            "text-decoration" => {
                t.underline = v.contains("underline");
                t.strike_through = v.contains("line-through");
            }
            _ => {}
        }
    }
}

/// Creates a document with the contents of an HTML text.
pub(crate) fn from_html(s: &str) -> Document {
    let mut i = Import { paragraphs: vec![(ParagraphStyle::default(), vec![])], keep: false };
    i.children(&html::parse(s), &State { text: CharStyle::default(), paragraph: ParagraphStyle::default(), marker: None });
    i.trim_end();
    if i.is_empty() && i.paragraphs.len() > 1 {
        i.paragraphs.pop();
    }
    let d = Document::styled();
    let mut styles = Vec::new();
    for (n, (p, runs)) in i.paragraphs.into_iter().enumerate() {
        if n > 0 {
            d.append_styled("\n", CharStyle::default());
        }
        styles.push((d.len(), p));
        for (t, st) in runs {
            d.append_styled(&t, st);
        }
    }
    for (o, p) in styles {
        d.set_paragraph_style(o, 0, |x| *x = p);
    }
    d
}

//---- export ----

fn char_tags(st: &CharStyle, kind: ParagraphKind) -> (String, String) {
    let (mut open, mut close) = (String::new(), String::new());
    let mut add = |tag: &str, attrs: String| {
        open += &format!("<{tag}{attrs}>");
        close = format!("</{tag}>{close}");
    };
    if let Some(h) = &st.href {
        add("a", format!(" href=\"{}\"", html::escape(h)));
    }
    let mut css = Vec::new();
    let color = |c: Color| format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b);
    if let Some(c) = st.foreground.filter(|_| st.href.is_none()) {
        css.push(format!("color: {}", color(c)));
    }
    if let Some(c) = st.background {
        css.push(format!("background-color: {}", color(c)));
    }
    if let Some(s) = st.size {
        css.push(format!("font-size: {s}px"));
    }
    let code = st.family.as_deref() == Some(Font::MONOSPACED);
    if let Some(f) = st.family.as_ref().filter(|_| !code) {
        css.push(format!("font-family: {}", f.replace(['"', ';', '\''], "")));
    }
    // text that is not bold in a heading
    if st.bold == Some(false) && matches!(kind, ParagraphKind::Heading(_)) {
        css.push("font-weight: normal".into());
    }
    if !css.is_empty() {
        add("span", format!(" style=\"{}\"", html::escape(&css.join("; "))));
    }
    for (tag, on) in [
        ("code", code),
        ("b", st.bold == Some(true)),
        ("i", st.italic == Some(true)),
        ("u", st.underline && st.href.is_none()),
        ("strike", st.strike_through),
        ("sup", st.superscript),
        ("sub", st.subscript),
    ] {
        if on {
            add(tag, String::new());
        }
    }
    (open, close)
}

fn runs_to_html(d: &Document, start: usize, end: usize, kind: ParagraphKind) -> String {
    let mut out = String::new();
    for (a, b, st) in d.style_runs(start, end) {
        if let Some(i) = &st.icon {
            if let Some(i) = i.as_any().downcast_ref::<HtmlImage>() {
                let alt = if i.alt.is_empty() { String::new() } else { format!(" alt=\"{}\"", html::escape(&i.alt)) };
                out += &format!("<img src=\"{}\"{alt}>", html::escape(&i.src));
            }
            continue;
        }
        let (open, close) = char_tags(&st, kind);
        out += &(open + &html::escape(&d.text_range(a, b)) + &close);
    }
    out
}

/// Creates HTML for a document.
pub(crate) fn to_html(d: &Document) -> String {
    let mut out = String::from("<html>\n  <head>\n  </head>\n  <body>\n");
    // paragraphs that belong together
    let mut blocks: Vec<(ParagraphStyle, Vec<String>)> = Vec::new();
    let mut last_below = 0.0;
    let mut start = 0;
    loop {
        let end = d.line_at(start).1;
        let p = d.paragraph_style(start);
        let kind = if p.kind == ParagraphKind::Rule && start < end { ParagraphKind::Normal } else { p.kind };
        let p = ParagraphStyle { kind, ..p };
        let line = runs_to_html(d, start, end, kind);
        match blocks.last_mut() {
            Some((q, lines)) if p.marker.is_none() && p.space_above == 0.0 && last_below == 0.0 && kind != ParagraphKind::Rule && q.kind == kind && q.left_indent == p.left_indent && q.align == p.align => lines.push(line),
            _ => blocks.push((p, vec![line])),
        }
        last_below = p.space_below;
        if end >= d.len() {
            break;
        }
        start = end + 1;
    }

    // open lists: marker, and whether there is an open item
    let mut lists: Vec<(ListMarker, bool)> = Vec::new();
    fn close_lists(lists: &mut Vec<(ListMarker, bool)>, depth: usize, out: &mut String) {
        while lists.len() > depth {
            let (m, item) = lists.pop().unwrap();
            if item {
                *out += "</li>\n";
            }
            *out += if m == ListMarker::Number { "</ol>\n" } else { "</ul>\n" };
        }
    }
    for (p, lines) in &blocks {
        let align = match p.align {
            Align::Left => "",
            Align::Center => " align=\"center\"",
            Align::Right => " align=\"right\"",
        };
        let content = lines.join(if p.kind == ParagraphKind::Preformatted { "\n" } else { "<br>" });
        if let Some(m) = p.marker {
            let depth = list_depth(p).max(1);
            close_lists(&mut lists, depth, &mut out);
            if lists.len() == depth && lists[depth - 1].0 != m {
                close_lists(&mut lists, depth - 1, &mut out);
            }
            while lists.len() < depth {
                out += if m == ListMarker::Number { "<ol>\n" } else { "<ul>\n" };
                lists.push((m, false));
            }
            let l = lists.last_mut().unwrap();
            if std::mem::replace(&mut l.1, true) {
                out += "</li>\n";
            }
            out += &format!("<li{align}>{content}");
            continue;
        }
        let in_list = !lists.is_empty() && p.left_indent > 0.0;
        if !in_list || lists.len() > list_depth(p) {
            close_lists(&mut lists, if in_list { list_depth(p) } else { 0 }, &mut out);
        }
        let quotes = if in_list { 0 } else { list_depth(p) };
        out += &"<blockquote>".repeat(quotes);
        out += &match p.kind {
            ParagraphKind::Rule => "<hr>".into(),
            ParagraphKind::Heading(n) => format!("<h{n}{align}>{content}</h{n}>"),
            ParagraphKind::Preformatted => format!("<pre{align}>{content}</pre>"),
            ParagraphKind::Normal if p.space_above > 0.0 => format!("<p{align}>{content}</p>"),
            ParagraphKind::Normal if !align.is_empty() || blocks.len() > 1 => format!("<div{align}>{content}</div>"),
            ParagraphKind::Normal => content,
        };
        out += &"</blockquote>".repeat(quotes);
        out.push('\n');
    }
    close_lists(&mut lists, 0, &mut out);
    out + "  </body>\n</html>\n"
}
