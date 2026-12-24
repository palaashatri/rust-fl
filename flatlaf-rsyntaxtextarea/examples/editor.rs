//! A small source code editor with syntax highlighting, code folding, search and completions.
//!
//! Pass a file to open as argument.

use std::cell::RefCell;
use std::rc::Rc;

use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::swing::layout::BorderLayout;
use flatlaf::swing::window;
use flatlaf::Component;
use flatlaf_rsyntaxtextarea::autocomplete::{
    tool_tip_supplier, AutoCompletion, Completion, CompletionCellRenderer, CompletionProvider, DefaultCompletionProvider, LanguageAwareCompletionProvider, Parameter,
};
use flatlaf_rsyntaxtextarea::search::{self, SearchContext};
use flatlaf_rsyntaxtextarea::text_editor_pane::LocalFile;
use flatlaf_rsyntaxtextarea::theme::THEMES;
use flatlaf_rsyntaxtextarea::token_maker::{syntax_styles, SYNTAX_STYLE_JAVA};
use flatlaf_rsyntaxtextarea::{file_type, ErrorStrip, TextEditorPane, TextScrollPane, Theme};

const TEXT: &str = r#"/**
 * Press <b>Ctrl+Space</b> to see completions.
 */
public class Demo {

	// TODO: type "for" or "max" and press Ctrl+Space
	public static void main(String[] args) {
		System.out.println("Hello");
	}
}
"#;

fn main() {
    flatlaf_winit::run(|| {
        FlatLightLaf::setup();
        let frame = window::frame("Editor");
        window::set_close_operation(frame, window::CloseOperation::Exit);

        let area = TextEditorPane::new(25, 90);
        area.set_syntax_editing_style(SYNTAX_STYLE_JAVA);
        area.set_code_folding_enabled(true);
        area.set_marking_occurrences(true);
        match std::env::args().nth(1) {
            Some(path) => open(&area, path.into()),
            None => area.set_text(TEXT),
        }
        area.set_caret_position(0);
        area.discard_all_edits();
        add_completions(&area);

        let content = Component::panel(BorderLayout::new(0, 0));
        let scroll_pane = TextScrollPane::new(&area);
        content.add_with(scroll_pane.component(), "Center");
        content.add_with(ErrorStrip::new(&area).component(), "East");
        content.add_with(search_bar(&area), "South");
        window::set_content_pane(frame, content);
        window::set_menu_bar(frame, Some(menu_bar(&area)));
        window::pack(frame);
        window::set_location_relative_to(frame, None);
        window::show(frame);
        area.request_focus();
    })
    .unwrap();
}

fn show_error(area: &TextEditorPane, e: std::io::Error) {
    flatlaf::swing::option_pane::show_message_dialog(Some(area.component()), e.to_string().as_str(), Some("Error"), flatlaf::swing::option_pane::ERROR_MESSAGE);
}
fn open(area: &TextEditorPane, path: std::path::PathBuf) {
    let style = file_type::style_for_file_name(&path.file_name().unwrap_or_default().to_string_lossy());
    match area.load(Rc::new(LocalFile::new(path)), None) {
        Ok(()) => area.set_syntax_editing_style(style),
        Err(e) => show_error(area, e),
    }
}

fn add_completions(area: &TextEditorPane) {
    let code = DefaultCompletionProvider::with_words("abstract boolean break byte case catch char class const continue default double else enum extends final finally float if implements import instanceof int interface long native new null package private protected public return short static super switch synchronized this throw throws try void volatile while".split(' '));
    code.set_parameter_syntax('(', ", ", Some(')'));
    let int = |name: &str, text: &str| Parameter::new(Some("int"), Some(name)).with_description(text);
    code.add_all([
        Completion::shorthand("sysout", "System.out.println(").with_short_description("print a line"),
        Completion::template("for", "for-loop", "for (int ${i} = 0; ${i} < ${array}.length; ${i}++) {\n\t${cursor}\n}"),
        Completion::function("max", Some("int"), vec![int("a", "A number."), int("b", "Another number.")])
            .with_short_description("Returns the greater of two values. See also <a href='min'>min</a>.")
            .with_return_value_description("The larger one of both numbers.")
            .with_defined_in("java.lang.Math"),
        Completion::function("min", Some("int"), vec![int("a", "A number."), int("b", "Another number.")]).with_short_description("Returns the smaller of two values. See also <a href='max'>max</a>.").with_defined_in("java.lang.Math"),
        Completion::variable("PI", Some("double")).with_defined_in("java.lang.Math"),
    ]);
    let tags = DefaultCompletionProvider::with_words(["@author", "@param", "@return", "@see", "@since", "@throws"]);
    tags.set_word_chars(|c| c.is_alphanumeric() || c == '@');
    let provider: Rc<dyn CompletionProvider> = Rc::new(LanguageAwareCompletionProvider::new(Rc::new(code)).with_doc_comment_provider(Rc::new(tags)));

    let ac = AutoCompletion::new(provider.clone());
    ac.set_showing_description_window(true);
    ac.set_parameter_assistance_enabled(true);
    ac.set_list_renderer(Some(CompletionCellRenderer::default().into_list_renderer()));
    ac.install(area.component());
    area.set_tool_tip_supplier(Some(tool_tip_supplier(provider)));
}

fn search_bar(area: &TextEditorPane) -> Component {
    let bar = Component::tool_bar(flatlaf::swing::constants::HORIZONTAL);
    bar.set_prop("floatable", false);
    let field = Component::text_field("", 20);
    field.put_client_property("JTextField.placeholderText", "Search");
    bar.add(field);
    let find = |forward: bool| {
        let c = area.component();
        move |_: Component| {
            if let Some(a) = TextEditorPane::of(c) {
                search::find(&a, &SearchContext { search_for: field.text(), forward, ..Default::default() });
            }
        }
    };
    field.on_action(find(true));
    for (text, forward) in [("Find Next", true), ("Find Previous", false)] {
        let b = Component::button(text);
        b.on_action(find(forward));
        bar.add(b);
    }
    bar
}

fn menu_bar(area: &TextEditorPane) -> Component {
    let bar = Component::menu_bar();
    let c = area.component();
    let item = |menu: Component, item: Component, f: Box<dyn Fn(TextEditorPane)>| {
        item.on_action(move |_| {
            if let Some(a) = TextEditorPane::of(c) {
                f(a);
            }
        });
        menu.add(item);
    };
    let menu = |text: &str| {
        let m = Component::menu(text);
        bar.add(m);
        m
    };

    let file = menu("File");
    let open_item = Component::menu_item("Open...");
    open_item.set_accelerator("ctrl O");
    item(file, open_item, Box::new(|a| {
        let c = a.component();
        Component::file_chooser(None).show_open_dialog(Some(c), move |chooser, approved| {
            if let (true, Some(path), Some(a)) = (approved, chooser.selected_file(), TextEditorPane::of(c)) {
                open(&a, path);
            }
        });
    }));
    let save = Component::menu_item("Save");
    save.set_accelerator("ctrl S");
    item(file, save, Box::new(|a| {
        if let Err(e) = a.save() {
            show_error(&a, e);
        }
    }));

    let view = menu("View");
    for (text, dark) in [("Light", false), ("Dark", true)] {
        item(view, Component::menu_item(text), Box::new(move |a| {
            let theme = if dark {
                FlatDarkLaf::setup();
                "dark"
            } else {
                FlatLightLaf::setup();
                "default"
            };
            flatlaf::laf::update_ui();
            apply_theme(&a, theme);
        }));
    }
    let themes = Component::menu("Editor Theme");
    for (name, _) in THEMES {
        item(themes, Component::menu_item(name), Box::new(move |a| apply_theme(&a, name)));
    }
    view.add(themes);

    let languages = menu("Language");
    let current: Rc<RefCell<Option<Component>>> = Rc::default();
    for chunk in syntax_styles().chunks(20) {
        let name = |s: &str| s.trim_start_matches("text/").to_string();
        let sub = Component::menu(&format!("{} - {}", name(chunk[0]), name(chunk[chunk.len() - 1])));
        languages.add(sub);
        for style in chunk.iter().copied() {
            let i = Component::radio_button_menu_item(&name(style), style == area.syntax_editing_style());
            if i.is_selected() {
                *current.borrow_mut() = Some(i);
            }
            let current = current.clone();
            item(sub, i, Box::new(move |a| {
                if let Some(old) = current.replace(Some(i)) {
                    old.set_selected(false);
                }
                i.set_selected(true);
                a.set_syntax_editing_style(style);
            }));
        }
    }
    bar
}
fn apply_theme(a: &TextEditorPane, name: &str) {
    if let Some((_, xml)) = THEMES.iter().find(|t| t.0 == name) {
        Theme::from_xml(xml, None).expect("valid theme").apply(a);
    }
}
