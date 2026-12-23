//! Colors and fonts of a text area and its gutter (`Theme`).

use std::fmt::Write;

use flatlaf::defaults::ui_manager;
use flatlaf::{Color, Font};
use roxmltree::Node;

use crate::scheme::SyntaxScheme;
use crate::text_area::{default_font, RSyntaxTextArea};
use crate::token as t;
use crate::xml;

/// Colors and fonts, which can be loaded from and saved to XML files.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub base_font: Font,
    pub background: Option<Color>,
    pub caret_color: Option<Color>,
    pub use_selection_foreground: bool,
    pub selection_foreground: Option<Color>,
    pub selection_background: Option<Color>,
    pub selection_rounded_edges: bool,
    pub current_line_highlight: Option<Color>,
    pub fade_current_line_highlight: bool,
    pub tab_line_color: Option<Color>,
    pub margin_line_color: Option<Color>,
    pub mark_all_highlight_color: Option<Color>,
    pub mark_occurrences_color: Option<Color>,
    pub mark_occurrences_border: bool,
    pub matched_bracket_foreground: Option<Color>,
    pub matched_bracket_background: Option<Color>,
    pub matched_bracket_highlight_both: bool,
    pub matched_bracket_animate: bool,
    pub hyperlink_foreground: Option<Color>,
    pub secondary_languages: [Option<Color>; 3],
    pub scheme: SyntaxScheme,
    pub gutter_background: Option<Color>,
    pub gutter_border_color: Option<Color>,
    pub active_line_range_color: Option<Color>,
    pub icon_area_inherits_gutter_background: bool,
    pub line_number_color: Option<Color>,
    pub current_line_number_color: Option<Color>,
    /// Family of the font for line numbers. By default, the base font is used.
    pub line_number_font: Option<String>,
    pub line_number_font_size: Option<i32>,
    pub fold_indicator_foreground: Option<Color>,
    pub fold_indicator_armed_foreground: Option<Color>,
    pub fold_background: Option<Color>,
    pub armed_fold_background: Option<Color>,
}

macro_rules! themes {
    ($($(#[$m:meta])* $constant:ident = $name:literal;)*) => {
        $($(#[$m])* pub const $constant: &str = include_str!(concat!("../themes/", $name, ".xml"));)*
        /// Names and contents of the themes that are part of this library.
        pub const THEMES: &[(&str, &str)] = &[$(($name, $constant)),*];
    };
}
themes! {
    DARK = "dark";
    DEFAULT = "default";
    /// Like the default theme, but with the system selection color.
    DEFAULT_ALT = "default-alt";
    DRUID = "druid";
    ECLIPSE = "eclipse";
    IDEA = "idea";
    MONOKAI = "monokai";
    VS = "vs";
}

/// `rrggbb` or `$rrggbb`; other texts (e.g. `default`) are `None`.
fn parse_color(s: Option<&str>) -> Option<Color> {
    let s = s.filter(|s| matches!(s.len(), 6 | 7))?;
    u32::from_str_radix(s.strip_prefix('$').unwrap_or(s), 16).ok().map(|c| Color::from_rgb_u32(c & 0xffffff))
}
fn hex(c: Color) -> String {
    format!("{:06x}", c.rgb_u32() & 0xffffff)
}

impl Theme {
    fn empty(base_font: Font) -> Theme {
        Theme {
            background: None,
            caret_color: None,
            use_selection_foreground: false,
            selection_foreground: None,
            selection_background: None,
            selection_rounded_edges: false,
            current_line_highlight: None,
            fade_current_line_highlight: false,
            tab_line_color: None,
            margin_line_color: None,
            mark_all_highlight_color: None,
            mark_occurrences_color: None,
            mark_occurrences_border: false,
            matched_bracket_foreground: None,
            matched_bracket_background: None,
            matched_bracket_highlight_both: false,
            matched_bracket_animate: false,
            hyperlink_foreground: None,
            secondary_languages: [None; 3],
            scheme: SyntaxScheme::with_font_styles(&base_font, false),
            gutter_background: None,
            gutter_border_color: None,
            active_line_range_color: Some(Color::rgb(51, 153, 255)),
            icon_area_inherits_gutter_background: false,
            line_number_color: None,
            current_line_number_color: None,
            line_number_font: None,
            line_number_font_size: None,
            fold_indicator_foreground: None,
            fold_indicator_armed_foreground: None,
            fold_background: None,
            armed_fold_background: None,
            base_font,
        }
    }

    /// The current colors and fonts of a text area and its gutter.
    pub fn of(area: &RSyntaxTextArea) -> Theme {
        let color = |name: &str| area.prop(name).as_color();
        let mut theme = Theme {
            background: area.background(),
            caret_color: color("caretColor"),
            use_selection_foreground: area.is_using_selected_text_color(),
            selection_foreground: color("selectedTextColor"),
            selection_background: color("selectionColor"),
            selection_rounded_edges: area.has_rounded_selection_edges(),
            current_line_highlight: Some(area.current_line_highlight_color()),
            fade_current_line_highlight: area.is_current_line_highlight_faded(),
            tab_line_color: Some(area.tab_line_color()),
            margin_line_color: Some(area.margin_line_color()),
            mark_all_highlight_color: Some(area.mark_all_highlight_color()),
            mark_occurrences_color: Some(area.mark_occurrences_color()),
            mark_occurrences_border: area.is_painting_mark_occurrences_border(),
            matched_bracket_foreground: Some(area.matched_bracket_border_color()),
            matched_bracket_background: area.matched_bracket_background(),
            matched_bracket_highlight_both: area.is_painting_matched_bracket_pair(),
            matched_bracket_animate: area.is_bracket_matching_animated(),
            hyperlink_foreground: Some(area.hyperlink_foreground()),
            secondary_languages: [0, 1, 2].map(|i| area.secondary_language_background(i)),
            scheme: (*area.syntax_scheme()).clone(),
            ..Theme::empty(area.font_or_default())
        };
        if let Some(g) = area.gutter() {
            theme.gutter_background = g.background();
            theme.gutter_border_color = Some(g.border_color());
            theme.active_line_range_color = Some(g.active_line_range_color());
            theme.icon_area_inherits_gutter_background = g.icon_area_inherits_gutter_background();
            theme.line_number_color = Some(g.line_number_color());
            theme.current_line_number_color = g.current_line_number_color();
            theme.line_number_font = Some(g.line_number_font().family().into());
            theme.line_number_font_size = Some(g.line_number_font().size());
            theme.fold_indicator_foreground = Some(g.fold_indicator_foreground());
            theme.fold_indicator_armed_foreground = g.fold_indicator_armed_foreground();
            theme.fold_background = Some(g.fold_background());
            theme.armed_fold_background = g.armed_fold_background();
        }
        theme
    }

    /// Changes colors and fonts of a text area and its gutter.
    pub fn apply(&self, area: &RSyntaxTextArea) {
        let set = |c: Option<Color>, f: &dyn Fn(&RSyntaxTextArea, Color)| {
            if let Some(c) = c {
                f(area, c);
            }
        };
        area.set_font(Some(self.base_font.clone()));
        area.set_background(self.background);
        area.set_prop("caretColor", self.caret_color);
        area.set_using_selected_text_color(self.use_selection_foreground);
        area.set_prop("selectedTextColor", self.selection_foreground);
        area.set_prop("selectionColor", self.selection_background);
        area.set_rounded_selection_edges(self.selection_rounded_edges);
        set(self.current_line_highlight, &RSyntaxTextArea::set_current_line_highlight_color);
        area.set_current_line_highlight_faded(self.fade_current_line_highlight);
        set(self.tab_line_color, &RSyntaxTextArea::set_tab_line_color);
        set(self.margin_line_color, &RSyntaxTextArea::set_margin_line_color);
        set(self.mark_all_highlight_color, &RSyntaxTextArea::set_mark_all_highlight_color);
        set(self.mark_occurrences_color, &RSyntaxTextArea::set_mark_occurrences_color);
        area.set_painting_mark_occurrences_border(self.mark_occurrences_border);
        area.set_matched_bracket_background(self.matched_bracket_background);
        set(self.matched_bracket_foreground, &RSyntaxTextArea::set_matched_bracket_border_color);
        area.set_painting_matched_bracket_pair(self.matched_bracket_highlight_both);
        area.set_bracket_matching_animated(self.matched_bracket_animate);
        set(self.hyperlink_foreground, &RSyntaxTextArea::set_hyperlink_foreground);
        for (i, c) in self.secondary_languages.iter().enumerate() {
            area.set_secondary_language_background(i, *c);
        }
        area.set_syntax_scheme(self.scheme.clone());

        if let Some(g) = area.gutter() {
            g.set_background(self.gutter_background);
            if let Some(c) = self.gutter_border_color {
                g.set_border_color(c);
            }
            g.set_active_line_range_color(self.active_line_range_color);
            g.set_icon_area_inherits_gutter_background(self.icon_area_inherits_gutter_background);
            if let Some(c) = self.line_number_color {
                g.set_line_number_color(c);
            }
            g.set_current_line_number_color(self.current_line_number_color);
            let family = self.line_number_font.as_deref().unwrap_or(self.base_font.family());
            let size = self.line_number_font_size.filter(|s| *s > 0).unwrap_or(self.base_font.size());
            g.set_line_number_font(Font::new(family, Font::PLAIN, size as f32));
            g.set_fold_indicator_foreground(self.fold_indicator_foreground);
            g.set_fold_indicator_armed_foreground(self.fold_indicator_armed_foreground);
            g.set_fold_background(self.fold_background);
            g.set_armed_fold_background(self.armed_fold_background);
        }
    }

    /// Loads a theme. The base font is used for tokens without own font; the theme may change its family and size.
    pub fn from_xml(text: &str, base_font: Option<&Font>) -> Result<Theme, String> {
        let doc = xml::parse(text)?;
        let root = doc.root_element();
        if root.tag_name().name() != "RSyntaxTheme" {
            return Err("not a theme".into());
        }
        let mut theme = Theme::empty(base_font.cloned().unwrap_or_else(default_font));
        for e in root.descendants().filter(Node::is_element) {
            theme.load_element(&e)?;
        }
        Ok(theme)
    }
    fn load_element(&mut self, e: &Node) -> Result<(), String> {
        let color = |name: &str| parse_color(e.attribute(name));
        let color_or = |name: &str, default: &dyn Fn() -> Option<Color>| match e.attribute(name) {
            Some(s) if !s.eq_ignore_ascii_case("default") => parse_color(Some(s)),
            _ => default(),
        };
        let first = |keys: &[&str], default: Color| keys.iter().find_map(|k| ui_manager::get_color(k)).or(Some(default));
        let flag = |name: &str| xml::is_true(e.attribute(name));
        let int = |name: &str| e.attribute(name).map(|s| s.parse::<i32>().map_err(|_| format!("invalid number '{s}'"))).transpose();
        match e.tag_name().name() {
            "baseFont" => {
                let size = int("size")?;
                self.base_font = match e.attribute("family") {
                    Some(f) => Font::new(f, Font::PLAIN, size.unwrap_or(self.base_font.size()) as f32),
                    None => size.map_or(self.base_font.clone(), |s| self.base_font.derive_size(s as f32)),
                };
            }
            "background" if e.has_attribute("color") => {
                self.background = color_or("color", &|| first(&["nimbusLightBackground", "TextArea.background"], Color::WHITE));
                self.gutter_background = self.background;
            }
            "background" if e.has_attribute("image") => return Err("background images are not supported".into()),
            "caret" => self.caret_color = color("color"),
            "currentLineHighlight" => {
                self.current_line_highlight = color("color");
                self.fade_current_line_highlight = flag("fade");
            }
            "tabLine" => self.tab_line_color = color("color"),
            "foldIndicator" => {
                self.fold_indicator_foreground = color("fg");
                self.fold_indicator_armed_foreground = color("armedFg");
                self.fold_background = color("iconBg");
                self.armed_fold_background = color_or("iconArmedBg", &|| color("iconBg"));
            }
            "gutterBackground" if e.has_attribute("color") => self.gutter_background = color("color"),
            "gutterBorder" => self.gutter_border_color = color("color"),
            "iconRowHeader" => {
                self.active_line_range_color = color("activeLineRange");
                self.icon_area_inherits_gutter_background = flag("inheritsGutterBG");
            }
            "lineNumbers" => {
                self.line_number_color = color("fg");
                self.current_line_number_color = color("currentFG");
                self.line_number_font = e.attribute("fontFamily").map(Into::into);
                self.line_number_font_size = int("fontSize").ok().flatten();
            }
            "marginLine" => self.margin_line_color = color("fg"),
            "markAllHighlight" => self.mark_all_highlight_color = color("color"),
            "markOccurrencesHighlight" => {
                self.mark_occurrences_color = color("color");
                self.mark_occurrences_border = flag("border");
            }
            "matchedBracket" => {
                self.matched_bracket_foreground = color("fg");
                self.matched_bracket_background = color("bg");
                self.matched_bracket_highlight_both = flag("highlightBoth");
                self.matched_bracket_animate = flag("animate");
            }
            "hyperlinks" => self.hyperlink_foreground = color("fg"),
            "language" => {
                let index = int("index")?.ok_or("language without index")?;
                if let Some(c) = usize::try_from(index - 1).ok().and_then(|i| self.secondary_languages.get_mut(i)) {
                    *c = color("bg");
                }
            }
            "selection" => {
                // the default is in the DTD
                self.use_selection_foreground = !e.has_attribute("useFG") || flag("useFG");
                self.selection_foreground = color_or("fg", &|| first(&["TextArea.selectionForeground", "textHighlightText"], Color::WHITE));
                self.selection_background = color_or("bg", &|| first(&["TextArea.selectionBackground", "textHighlight"], Color::rgb(0, 120, 215)));
                self.selection_rounded_edges = flag("roundedEdges");
            }
            "tokenStyles" => self.scheme = SyntaxScheme::with_font_styles(&self.base_font, false),
            "style" => {
                let Some(token_type) = e.attribute("token").and_then(t::type_by_name) else {
                    flatlaf::util::logging::config(&format!("RSyntaxTextArea: Invalid token type '{}'", e.attribute("token").unwrap_or_default()));
                    return Ok(());
                };
                let mut font = self.base_font.clone();
                if let Some(f) = e.attribute("fontFamily") {
                    font = Font::new(f, font.style(), font.size() as f32);
                }
                if let Some(size) = e.attribute("fontSize").and_then(|s| s.parse::<f32>().ok()) {
                    font = font.derive_size(size.max(1.0));
                }
                if let Some(style) = xml::font_style(e) {
                    font = font.derive_style(style);
                }
                let style = self.scheme.style_mut(token_type);
                style.foreground = color("fg");
                style.background = color("bg");
                style.font = Some(font).filter(|f| *f != self.base_font);
                if e.has_attribute("underline") {
                    style.underline = flag("underline");
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub fn to_xml(&self) -> String {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE RSyntaxTheme SYSTEM \"theme.dtd\">\n<RSyntaxTheme version=\"1.0\">\n");
        let color = |c: Option<Color>| c.map(hex);
        let flag = |b: bool| Some(b.to_string());
        let size = |s: Option<i32>| s.map(|s| s.to_string());
        let own_family = |f: &str, base: &str| Some(f.to_string()).filter(|f| f != base);
        type Attributes<'a> = &'a [(&'a str, Option<String>)];
        let elements: &[(&str, Attributes)] = &[
            ("baseFont", &[("family", own_family(self.base_font.family(), default_font().family())), ("size", size(Some(self.base_font.size())))]),
            ("background", &[("color", color(self.background))]),
            ("caret", &[("color", color(self.caret_color))]),
            ("selection", &[
                ("useFG", flag(self.use_selection_foreground)),
                ("fg", color(self.selection_foreground)),
                ("bg", color(self.selection_background)),
                ("roundedEdges", flag(self.selection_rounded_edges)),
            ]),
            ("currentLineHighlight", &[("color", color(self.current_line_highlight)), ("fade", flag(self.fade_current_line_highlight))]),
            ("tabLine", &[("color", color(self.tab_line_color))]),
            ("marginLine", &[("fg", color(self.margin_line_color))]),
            ("markAllHighlight", &[("color", color(self.mark_all_highlight_color))]),
            ("markOccurrencesHighlight", &[("color", color(self.mark_occurrences_color)), ("border", flag(self.mark_occurrences_border))]),
            ("matchedBracket", &[
                ("fg", color(self.matched_bracket_foreground)),
                ("bg", color(self.matched_bracket_background)),
                ("highlightBoth", flag(self.matched_bracket_highlight_both)),
                ("animate", flag(self.matched_bracket_animate)),
            ]),
            ("hyperlinks", &[("fg", color(self.hyperlink_foreground))]),
            ("secondaryLanguages", &[]),
            ("gutterBackground", &[("color", color(self.gutter_background))]),
            ("gutterBorder", &[("color", color(self.gutter_border_color))]),
            ("lineNumbers", &[
                ("fg", color(self.line_number_color)),
                ("currentFG", color(self.current_line_number_color)),
                ("fontFamily", self.line_number_font.clone()),
                ("fontSize", size(self.line_number_font_size.filter(|s| *s > 0))),
            ]),
            ("foldIndicator", &[
                ("fg", color(self.fold_indicator_foreground)),
                ("armedFg", color(self.fold_indicator_armed_foreground)),
                ("iconBg", color(self.fold_background)),
                ("iconArmedBg", color(self.armed_fold_background)),
            ]),
            ("iconRowHeader", &[("activeLineRange", color(self.active_line_range_color)), ("inheritsGutterBG", flag(self.icon_area_inherits_gutter_background))]),
            ("tokenStyles", &[]),
        ];
        let mut write = |indent: &str, name: &str, attributes: Attributes, end: &str| {
            let _ = write!(out, "{indent}<{name}");
            for (n, v) in attributes.iter().filter_map(|(n, v)| Some((n, v.as_ref()?))) {
                let _ = write!(out, " {n}=\"{}\"", xml::escape(v));
            }
            let _ = writeln!(out, "{end}>");
        };
        for (name, attributes) in elements {
            match *name {
                "secondaryLanguages" => {
                    write("    ", name, &[], "");
                    for (i, c) in self.secondary_languages.iter().enumerate() {
                        write("        ", "language", &[("index", size(Some(i as i32 + 1))), ("bg", color(*c).or(Some(String::new())))], "/");
                    }
                    write("    ", "/secondaryLanguages", &[], "");
                }
                "tokenStyles" => {
                    write("    ", name, &[], "");
                    for (i, s) in self.scheme.styles().iter().enumerate() {
                        let f = s.font.as_ref();
                        write("        ", "style", &[
                            ("token", Some(t::NAMES[i].into())),
                            ("fg", color(s.foreground)),
                            ("bg", color(s.background)),
                            ("fontFamily", f.and_then(|f| own_family(f.family(), self.base_font.family()))),
                            ("fontSize", size(f.map(|f| f.size()).filter(|s| *s != self.base_font.size()))),
                            ("bold", f.filter(|f| f.is_bold()).map(|_| "true".into())),
                            ("italic", f.filter(|f| f.is_italic()).map(|_| "true".into())),
                            ("underline", s.underline.then(|| "true".into())),
                        ], "/");
                    }
                    write("    ", "/tokenStyles", &[], "");
                }
                _ => write("    ", name, attributes, "/"),
            }
        }
        out.push_str("</RSyntaxTheme>\n");
        out
    }
}
