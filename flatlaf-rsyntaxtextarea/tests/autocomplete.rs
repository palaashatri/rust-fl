//! Completions. The files in `tests/data/autocomplete` were written by the Java library.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::swing::window;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use flatlaf::ui::{dispatch_event, focus, popup, timer};
use flatlaf::{Color, Component, Dimension, Point};
use flatlaf_rsyntaxtextarea::autocomplete::*;
use flatlaf_rsyntaxtextarea::token_maker::SYNTAX_STYLE_JAVA;
use flatlaf_rsyntaxtextarea::RSyntaxTextArea;

fn key(c: Component, kind: KeyEventKind, key: &str, ch: Option<char>, modifiers: u32) {
    dispatch_event(c, &Event::Key(KeyEvent { kind, key: key.into(), ch, modifiers, consumed: false }));
}
fn press(c: Component, k: &str) {
    let shift = k.starts_with("shift ") as u32;
    key(c, KeyEventKind::Pressed, k.trim_start_matches("shift "), None, shift);
    timer::run_due(Instant::now());
}
fn trigger(c: Component) {
    key(c, KeyEventKind::Pressed, "SPACE", Some(' '), 2);
    timer::run_due(Instant::now());
}
fn typed(c: Component, text: &str) {
    for ch in text.chars() {
        key(c, KeyEventKind::Typed, &ch.to_string(), Some(ch), 0);
        timer::run_due(Instant::now());
    }
}
fn wait(ms: u64) {
    timer::run_due(Instant::now() + Duration::from_millis(ms));
}
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t")
}
fn names(v: &[Rc<Completion>]) -> String {
    v.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", ")
}
/// Text with `[` and `]` around the selection, or `|` at the caret.
fn state(a: &RSyntaxTextArea) -> String {
    let mut t: Vec<char> = a.text().chars().collect();
    let (s, e) = (a.selection_start(), a.selection_end());
    if s == e {
        t.insert(s, '|');
    } else {
        t.insert(e, ']');
        t.insert(s, '[');
    }
    t.into_iter().collect()
}

const FOR: &str = "for (int ${i} = 0; ${i} < ${array}.length; ${i}++) {\n\t${cursor}\n}";

fn provider() -> DefaultCompletionProvider {
    let p = DefaultCompletionProvider::new();
    p.load_from_xml(include_str!("data/autocomplete/completions.xml")).unwrap();
    p.add_all([
        Completion::basic("basic").with_short_description("short").with_summary("<html>sum"),
        Completion::shorthand("sysout", "System.out.println("),
        Completion::shorthand("syserr", "System.err.println(").with_short_description("err"),
        Completion::template("for", "for-loop", FOR),
        Completion::template("cost", "cost-def", "cost $$${n}$").with_short_description("desc").with_summary("<b>s</b>"),
        Completion::template("blk", "blk-def", "{\n\t\n}"),
    ]);
    p
}

/// An area in a window.
fn editor(text: &str, p: Rc<dyn CompletionProvider>) -> (RSyntaxTextArea, AutoCompletion) {
    FlatLightLaf::setup();
    let area = RSyntaxTextArea::new(text, 20, 60);
    let frame = window::frame("test");
    window::content_pane(frame).add(area.component());
    window::pack(frame);
    frame.set_size(900, 600);
    frame.validate();
    window::show(frame);
    area.request_focus();
    area.set_caret_position(area.doc().len());
    assert_eq!(focus::focus_owner(), Some(area.component()));
    let ac = AutoCompletion::new(p);
    ac.install(area.component());
    (area, ac)
}

#[test]
fn completions_same_as_java() {
    let p = provider();
    let mut out = String::new();
    let null = |s: Option<String>| s.map_or("null".into(), |s| escape(&s));
    for c in p.all() {
        let replacement = (!c.is_template()).then(|| c.replacement_text().to_string());
        out += &format!("{c}\n  replacement {}\n  summary {}\n  tip {}\n", null(replacement), null(c.summary()), null(c.tool_tip_text()));
        if matches!(c.kind(), CompletionKind::Variable { .. } | CompletionKind::Function { .. } | CompletionKind::Template { .. }) {
            out += &format!("  definition {}\n", c.definition_string());
        }
    }
    out += "== info\n";
    for c in p.all().iter().filter(|c| c.is_parameterized()) {
        out += &format!("{c}\n");
        for tab_size in [None, Some(4)] {
            let i = c.insertion_info("\t  ", tab_size);
            // Java selects nothing at the start if there are no parameters
            let selection = if c.is_template() && c.params().is_empty() { 0..0 } else { i.selection };
            out += &format!("  {} | {:?} sel {selection:?} end {} params", escape(&i.text), i.caret_range, i.end);
            out.extend(i.replacements.iter().map(|r| format!(" {r:?}")));
            out += " copies";
            out.extend(i.copies.iter().map(|(n, r)| format!(" {n} {r:?}")));
            out.push('\n');
        }
    }
    FlatLightLaf::setup();
    let area = |s: &str| {
        let a = RSyntaxTextArea::new(s, 5, 20);
        a.set_caret_position(a.doc().len());
        a.component()
    };
    out += "== lists\n";
    for s in ["", "a", "AB", "x abs", "s", "foo.pr", "1i", "_"] {
        let a = area(s);
        out += &format!("{s} [{}] [{}]\n", p.already_entered_text(a).unwrap(), names(&p.completions(a)));
    }
    out += "== parameterized\n";
    for s in ["", "abs(", "abs  (", "foo(", "x.printf(", "stdin(", "("] {
        let v = p.parameterized_completions(area(s));
        out += &format!("{s} {}\n", if v.is_empty() { "null".into() } else { format!("[{}]", names(&v)) });
    }
    let java = include_str!("data/autocomplete/completions.txt");
    for (rust, java) in out.lines().zip(java.lines()) {
        assert_eq!(rust, java);
    }
    assert_eq!(out, java);
}

#[test]
fn language_aware_same_as_java() {
    FlatLightLaf::setup();
    let words = |w: &str| {
        let p = DefaultCompletionProvider::new();
        p.add(Completion::shorthand("", w));
        Rc::new(p) as Rc<dyn CompletionProvider>
    };
    let p = LanguageAwareCompletionProvider::new(words("d")).with_string_provider(words("s")).with_comment_provider(words("c")).with_doc_comment_provider(words("D"));
    let mut out = String::new();
    for text in [include_str!("data/autocomplete/Language.java"), include_str!("data/Demo.java")] {
        let a = RSyntaxTextArea::new(text, 5, 20);
        a.set_syntax_editing_style(SYNTAX_STYLE_JAVA);
        for (i, ch) in text.chars().map(Some).chain([None]).enumerate() {
            a.set_caret_position(i);
            out += &p.provider_for(a.component()).map_or("-".into(), |p| p.completions_by_input_text("").first().map_or("?".into(), |c| c.replacement_text().to_string()));
            if ch == Some('\n') {
                out.push('\n');
            }
        }
        out.push('\n');
    }
    let java = include_str!("data/autocomplete/language_aware.txt");
    for (i, (rust, java)) in out.lines().zip(java.lines()).enumerate() {
        assert_eq!(rust, java, "line {}", i + 1);
    }
}

#[test]
fn popup_keys() {
    let (a, ac) = editor("x a", Rc::new(provider()));
    let c = a.component();
    let events = Rc::new(RefCell::new(Vec::new()));
    let e = events.clone();
    ac.on_popup(move |_, event| e.borrow_mut().push(event));
    let selected = || ac.selected_completion().map(|c| c.definition_string()).unwrap_or_default();

    trigger(c);
    assert_eq!(names(&ac.visible_completions()), "ABDAY_1, abort, abs, abs");
    // below the caret
    let b = ac.popup().unwrap().bounds();
    let caret = a.char_rect(a.caret_position());
    let p = popup::to_window(c, Point::new(caret.x, caret.y));
    assert_eq!((b.x, b.y, b.width, b.height), (p.x, p.y + caret.height + 1, 350, 200));
    assert_eq!(selected(), "int ABDAY_1");
    press(c, "UP");
    assert_eq!(selected(), "int abs(int)");
    press(c, "DOWN");
    press(c, "DOWN");
    assert_eq!(selected(), "abort()");
    press(c, "END");
    assert_eq!(selected(), "int abs(int)");
    press(c, "HOME");
    press(c, "PAGE_DOWN");
    assert_eq!(selected(), "int abs(int)");
    // the list follows the text and the caret
    typed(c, "bs");
    assert_eq!(names(&ac.visible_completions()), "abs, abs");
    press(c, "LEFT");
    assert_eq!(names(&ac.visible_completions()), "ABDAY_1, abort, abs, abs");
    press(c, "RIGHT");
    press(c, "ESCAPE");
    assert!(!ac.is_popup_visible());
    assert_eq!(state(&a), "x abs|");
    trigger(c);
    press(c, "ENTER");
    assert_eq!(state(&a), "x abs|");
    assert_eq!(*events.borrow(), [PopupEvent::Shown, PopupEvent::Hidden, PopupEvent::Shown, PopupEvent::Hidden]);

    // the only completion is inserted without asking
    typed(c, " sysO");
    trigger(c);
    assert_eq!(state(&a), "x abs System.out.println(|");
    a.undo_last_action();
    assert_eq!(a.text(), "x abs sysO");
    ac.set_auto_complete_single_choices(false);
    trigger(c);
    assert_eq!(names(&ac.visible_completions()), "sysout");
    // fast typing: the list is not updated yet
    key(c, KeyEventKind::Typed, "x", Some('x'), 0);
    key(c, KeyEventKind::Pressed, "ENTER", None, 0);
    timer::run_due(Instant::now());
    assert!(!ac.is_popup_visible());
    assert_eq!(a.text(), "x abs sysOx\n");

    // other line
    a.set_text("a\nb");
    a.set_caret_position(1);
    trigger(c);
    assert!(ac.is_popup_visible());
    a.set_caret_position(3);
    assert!(!ac.is_popup_visible());
    // no text
    a.set_caret_position(1);
    trigger(c);
    press(c, "BACK_SPACE");
    assert!(!ac.is_popup_visible());
    trigger(c);
    assert_eq!(ac.visible_completions().len(), 16);
    a.set_editable(false);
    ac.hide_popup();
    trigger(c);
    assert!(!ac.is_popup_visible());
    a.set_editable(true);
    ac.uninstall();
    trigger(c);
    assert!(!ac.is_popup_visible() && ac.text_component().is_none());
}

#[test]
fn double_click_inserts() {
    let (a, ac) = editor("ab", Rc::new(provider()));
    trigger(a.component());
    let list = ac.popup().unwrap().contents().viewport().unwrap().children()[0];
    let row = list.preferred_size().height / 4;
    let l = list.location_in_root();
    for (kind, click_count) in [(MouseEventKind::Pressed, 1), (MouseEventKind::Released, 1), (MouseEventKind::Clicked, 1), (MouseEventKind::Pressed, 2), (MouseEventKind::Released, 2), (MouseEventKind::Clicked, 2)] {
        let (x, y) = (20, row + 3);
        dispatch_event(list, &Event::Mouse(MouseEvent { kind, x, y, window_x: l.x + x, window_y: l.y + y, button: MouseButton::Left, modifiers: 0, click_count, popup_trigger: false }));
    }
    timer::run_due(Instant::now());
    assert_eq!(state(&a), "abort|");
}

#[test]
fn auto_activation() {
    let p = provider();
    p.set_auto_activation_rules(true, ".");
    let (a, ac) = editor("", Rc::new(p));
    ac.set_auto_activation_enabled(true);
    typed(a.component(), "a");
    assert!(!ac.is_popup_visible());
    wait(100);
    assert!(!ac.is_popup_visible());
    wait(250);
    assert_eq!(names(&ac.visible_completions()), "ABDAY_1, abort, abs, abs");
    press(a.component(), "ESCAPE");
    typed(a.component(), "1");
    wait(250);
    assert!(!ac.is_popup_visible());
    // moving the caret stops the timer
    typed(a.component(), " a");
    a.set_caret_position(0);
    wait(250);
    assert!(!ac.is_popup_visible());
}

#[test]
fn descriptions() {
    let (a, ac) = editor("ab", Rc::new(provider()));
    let c = a.component();
    ac.set_showing_description_window(true);
    trigger(c);
    let (list, d) = (ac.popup().unwrap().bounds(), ac.description_popup().unwrap());
    assert_eq!((d.bounds().x, d.bounds().y, d.bounds().width, d.bounds().height), (list.x + list.width + 5, list.y, 350, 250));
    assert_eq!(ac.description_text().unwrap(), "");
    wait(150);
    assert!(ac.description_text().unwrap().contains("A day."));
    press(c, "DOWN");
    wait(150);
    assert!(ac.description_text().unwrap().contains("abort()"));
    let other = provider().completions_by_input_text("img")[0].clone();
    ac.show_description(other, None);
    wait(150);
    assert!(ac.description_text().unwrap().contains("An image."));
    // back to the previous description
    fn buttons(c: Component) -> Vec<Component> {
        let mut v: Vec<Component> = c.children().into_iter().flat_map(buttons).collect();
        v.extend(Some(c).filter(|c| c.tooltip_text().is_some_and(|t| t.contains(" to "))));
        v
    }
    let b = buttons(d.contents());
    assert_eq!((b.len(), b[0].tooltip_text().as_deref()), (1, Some("Back to abort")));
    b[0].do_click();
    assert!(ac.description_text().unwrap().contains("abort()"));
    assert_eq!(buttons(d.contents())[0].tooltip_text().as_deref(), Some("Forward to img"));
    ac.set_description_window_size(Dimension::new(200, 100));
    assert_eq!((d.bounds().width, d.bounds().height), (200, 100));
    ac.hide_child_windows();
    assert!(ac.description_popup().is_none());
}

#[test]
fn parameters_of_functions() {
    let p = provider();
    p.set_parameter_choices(Some(Rc::new(|_, param| {
        let words: &[&str] = if param.name.as_deref() == Some("format") { &["%d", "%s", "fmt"] } else { &[] };
        words.iter().map(|w| Rc::new(Completion::basic(w).with_relevance((*w == "fmt") as i32))).collect()
    })));
    let (a, ac) = editor("pr", Rc::new(p));
    let c = a.component();
    a.set_marking_occurrences(true);
    ac.set_parameter_assistance_enabled(true);
    trigger(c);
    assert_eq!(state(&a), "printf([format], ...)|".replace('|', ""));
    assert!(ac.is_entering_parameters() && !a.is_marking_occurrences());
    let (tip, choices) = ac.parameter_info();
    assert_eq!(tip.unwrap(), "<html><b>const char * format</b>, ...<br>The <b>format</b>.");
    assert_eq!(names(&choices), "fmt, %d, %s");
    let gray = Color::rgb(128, 128, 128);
    let green = Color::rgb(0, 0xb4, 0);
    assert_eq!(c.all_text_highlights(), [(7, 13, gray, true), (15, 18, gray, true), (20 - 1, 19, green, true)]);

    typed(c, "%");
    assert_eq!(state(&a), "printf(%|, ...)");
    assert_eq!(names(&ac.parameter_info().1), "%d, %s");
    press(c, "DOWN");
    press(c, "ENTER");
    assert_eq!(state(&a), "printf(%s, [...])");
    let (tip, choices) = ac.parameter_info();
    assert_eq!(tip.unwrap(), "<html>const char * format, <b>...</b>");
    assert!(choices.is_empty());
    press(c, "TAB");
    assert_eq!(state(&a), "printf(%s, ...)|");
    assert!(ac.parameter_info().0.is_none());
    press(c, "TAB");
    assert_eq!(state(&a), "printf([%s], ...)");
    press(c, "shift TAB");
    press(c, "shift TAB");
    assert_eq!(state(&a), "printf(%s, [...])");
    // the last parameter ends the assistance
    typed(c, "x");
    assert!(!ac.is_entering_parameters() && a.is_marking_occurrences());
    assert!(c.all_text_highlights().iter().all(|h| !h.3));
    assert_eq!(state(&a), "printf(%s, x|)");

    // closing brackets
    a.set_text("");
    typed(c, "abs");
    trigger(c);
    press(c, "ENTER");
    assert_eq!(state(&a), "abs([d])");
    typed(c, "f(1)");
    assert_eq!(state(&a), "abs(f(1)|)");
    assert!(ac.is_entering_parameters());
    typed(c, ")");
    assert_eq!(state(&a), "abs(f(1))|");
    assert!(!ac.is_entering_parameters());

    // ENTER goes to the end
    a.set_text("abs");
    a.set_caret_position(3);
    trigger(c);
    press(c, "ENTER");
    press(c, "ENTER");
    assert_eq!(state(&a), "abs(d)|");
    // leaving the parameters
    a.set_text(" abs");
    a.set_caret_position(4);
    trigger(c);
    press(c, "ENTER");
    assert!(ac.is_entering_parameters());
    a.set_caret_position(0);
    assert!(!ac.is_entering_parameters());

    // typed bracket, and functions without parameters
    a.set_text("abo");
    a.set_caret_position(3);
    ac.set_auto_complete_single_choices(false);
    trigger(c);
    typed(c, "(");
    assert_eq!(state(&a), "abort(|)");
    typed(c, ")");
    assert_eq!(state(&a), "abort()|");
    a.set_text("abo");
    a.set_caret_position(3);
    trigger(c);
    press(c, "ENTER");
    assert_eq!(state(&a), "abort()|");
    assert!(!ac.is_entering_parameters());
    // the bracket is not lost if nothing with parameters is selected
    a.set_text("std");
    a.set_caret_position(3);
    trigger(c);
    typed(c, "(");
    assert_eq!(a.text(), "std(");
    assert!(!ac.is_popup_visible());

    // long lists
    a.set_text("");
    ac.set_parameter_description_truncate_threshold(10);
    typed(c, "pri");
    trigger(c);
    press(c, "ENTER");
    assert_eq!(ac.parameter_info().0.unwrap(), "<html><b>const char * format</b>...<br>The <b>format</b>.");
    press(c, "ESCAPE");
    assert!(ac.parameter_info().1.is_empty() && ac.is_entering_parameters());
    press(c, "ESCAPE");
    assert!(!ac.is_entering_parameters());
}

#[test]
fn templates() {
    let (a, ac) = editor("  for", Rc::new(provider()));
    let c = a.component();
    // without assistance
    trigger(c);
    assert_eq!(state(&a), "  for (int i = 0; i < array.length; i++) {\n  \t|\n  }");
    a.undo_last_action();
    assert_eq!(a.text(), "  for");

    ac.set_parameter_assistance_enabled(true);
    a.set_tabs_emulated(true);
    a.set_tab_size(2);
    a.set_caret_position(5);
    trigger(c);
    assert_eq!(state(&a), "  for (int [i] = 0; i < array.length; i++) {\n    \n  }");
    assert_eq!(c.all_text_highlights().iter().filter(|h| !h.3).map(|h| (h.0, h.1)).collect::<Vec<_>>(), [(18, 19), (36, 37)]);
    let old = parameter_colors();
    let copy = Color::rgb(1, 2, 3);
    set_parameter_colors(ParameterColors { copy, ..old });
    typed(c, "idx");
    assert!(c.all_text_highlights().iter().all(|h| h.3 || h.2 == copy));
    set_parameter_colors(old);
    assert_eq!(state(&a), "  for (int idx| = 0; idx < array.length; idx++) {\n    \n  }");
    press(c, "BACK_SPACE");
    press(c, "BACK_SPACE");
    press(c, "BACK_SPACE");
    assert_eq!(state(&a), "  for (int | = 0;  < array.length; ++) {\n    \n  }");
    typed(c, "k");
    press(c, "TAB");
    typed(c, "a");
    assert_eq!(state(&a), "  for (int k = 0; k < a|.length; k++) {\n    \n  }");
    press(c, "ENTER");
    assert_eq!(state(&a), "  for (int k = 0; k < a.length; k++) {\n    |\n  }");
    assert!(!ac.is_entering_parameters());
    assert!(c.all_text_highlights().iter().all(|h| !h.3));
}

#[test]
fn round_robin() {
    let words = |w: &[&str]| Rc::new(DefaultCompletionProvider::with_words(w)) as Rc<dyn CompletionProvider>;
    let (a, other) = editor("a", words(&[]));
    let ac = RoundRobinAutoCompletion::new(words(&["a1", "a2"]));
    other.uninstall();
    ac.add_provider(words(&["b"]));
    ac.add_provider(words(&["a3"]));
    ac.install(a.component());
    for expected in ["a1, a2", "a3", "a1, a2"] {
        trigger(a.component());
        assert_eq!(names(&ac.visible_completions()), expected);
    }
}

#[test]
fn cell_text() {
    let p = provider();
    let r = CompletionCellRenderer::default();
    let text = |name: &str, selected: bool| r.text(&p.completions_by_input_text(name)[0], p.parameter_syntax().as_ref(), selected, Color::BLACK);
    assert_eq!(text("printf", false), "<html><nobr>printf(<font color='#aa0077'>const char *</font> format, ...) : <font color='#808080'>int</font>");
    assert_eq!(text("printf", true), "<html><nobr>printf(const char * format, ...) : int");
    assert_eq!(text("syserr", false), "<html><nobr>syserr - <font color='#808080'>err</font>");
    let (a, ac) = editor("ab", Rc::new(p.clone()));
    ac.set_list_renderer(Some(CompletionCellRenderer { alternate_background: Some(Color::rgb(240, 240, 240)), ..Default::default() }.into_list_renderer()));
    trigger(a.component());
    assert_eq!(ac.visible_completions().len(), 4);
}

#[test]
fn tool_tips() {
    FlatLightLaf::setup();
    let a = RSyntaxTextArea::new("x stdin y", 5, 20);
    a.set_size(400, 200);
    a.set_tool_tip_supplier(Some(tool_tip_supplier(Rc::new(provider()))));
    let supplier = a.tool_tip_supplier().unwrap();
    let r = a.char_rect(4);
    assert_eq!(supplier(&a, Point::new(r.x + 1, r.y + 2)).as_deref(), Some("FILE * stdin"));
    let r = a.char_rect(0);
    assert_eq!(supplier(&a, Point::new(r.x + 1, r.y + 2)), None);
}
