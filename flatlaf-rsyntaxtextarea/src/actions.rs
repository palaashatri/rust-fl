//! Editor actions, key bindings and the popup menu
//! (`RTextAreaEditorKit`, `RSyntaxTextAreaEditorKit`, `RTADefaultInputMap` and `RSyntaxTextAreaDefaultInputMap`).
//!
//! Besides the actions below, the names of Swing (e.g. `caret-next-word`, `select-all` or `insert-break`) are supported.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use flatlaf::icons::Icon;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::laf::provide_error_feedback;
use flatlaf::swing::{clipboard, scroll, text};
use flatlaf::ui::event::modifiers;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind};
use flatlaf::{Component, Rectangle};

use crate::clipboard_history::{self, ClipboardHistory};
use crate::fold::{Fold, FoldType};
use crate::macros;
use crate::messages::message;
use crate::search::{self, SearchContext};
use crate::syntax::TokenRef;
use crate::templates;
use crate::text_area::{RSyntaxTextArea, TextMode};
use crate::theme::Theme;
use crate::token as t;
use crate::{html_util, rtf};

macro_rules! actions {
    ($($(#[$m:meta])* $name:ident = $id:literal;)*) => {
        $($(#[$m])* pub const $name: &str = $id;)*
    };
}

actions! {
    BEGIN_RECORDING_MACRO = "RTA.BeginRecordingMacroAction";
    END_RECORDING_MACRO = "RTA.EndRecordingMacroAction";
    PLAYBACK_LAST_MACRO = "RTA.PlaybackLastMacroAction";
    DECREASE_FONT_SIZE = "RTA.DecreaseFontSizeAction";
    INCREASE_FONT_SIZE = "RTA.IncreaseFontSizeAction";
    DELETE_LINE = "RTA.DeleteLineAction";
    DELETE_PREV_WORD = "RTA.DeletePrevWordAction";
    DELETE_REST_OF_LINE = "RTA.DeleteRestOfLineAction";
    /// Completes a word with one of the previous words in the text.
    DUMB_COMPLETE_WORD = "RTA.DumbCompleteWordAction";
    INVERT_SELECTION_CASE = "RTA.InvertCaseAction";
    LOWER_SELECTION_CASE = "RTA.LowerCaseAction";
    UPPER_SELECTION_CASE = "RTA.UpperCaseAction";
    JOIN_LINES = "RTA.JoinLinesAction";
    /// Moves the selected lines down.
    LINE_DOWN = "RTA.LineDownAction";
    /// Moves the selected lines up.
    LINE_UP = "RTA.LineUpAction";
    NEXT_OCCURRENCE = "RTA.NextOccurrenceAction";
    PREV_OCCURRENCE = "RTA.PrevOccurrenceAction";
    NEXT_BOOKMARK = "RTA.NextBookmarkAction";
    PREV_BOOKMARK = "RTA.PrevBookmarkAction";
    TOGGLE_BOOKMARK = "RTA.ToggleBookmarkAction";
    /// Shows a list with texts that were copied recently.
    PASTE_HISTORY = "RTA.PasteHistoryAction";
    REDO = "RTA.RedoAction";
    UNDO = "RTA.UndoAction";
    SCROLL_DOWN = "RTA.ScrollDownAction";
    SCROLL_UP = "RTA.ScrollUpAction";
    SELECTION_PAGE_UP = "RTA.SelectionPageUpAction";
    SELECTION_PAGE_DOWN = "RTA.SelectionPageDownAction";
    SELECTION_PAGE_LEFT = "RTA.SelectionPageLeftAction";
    SELECTION_PAGE_RIGHT = "RTA.SelectionPageRightAction";
    TIME_DATE = "RTA.TimeDateAction";
    /// Changes between insert and overwrite mode.
    TOGGLE_TEXT_MODE = "RTA.ToggleTextModeAction";
    UNSELECT = "RTA.UnselectAction";

    BACKTICK = "RSTA.BacktickAction";
    DOUBLE_QUOTE = "RSTA.DoubleQuoteAction";
    SINGLE_QUOTE = "RSTA.SingleQuoteAction";
    OPEN_PAREN = "RSTA.OpenParenAction";
    OPEN_SQUARE_BRACKET = "RSTA.OpenSquareBracketAction";
    OPEN_CURLY = "RSTA.OpenCurlyAction";
    CLOSE_CURLY_BRACE = "RSTA.CloseCurlyBraceAction";
    CLOSE_MARKUP_TAG = "RSTA.CloseMarkupTagAction";
    COLLAPSE_ALL_FOLDS = "RSTA.CollapseAllFoldsAction";
    COLLAPSE_ALL_COMMENT_FOLDS = "RSTA.CollapseAllCommentFoldsAction";
    COLLAPSE_FOLD = "RSTA.CollapseFoldAction";
    EXPAND_ALL_FOLDS = "RSTA.ExpandAllFoldsAction";
    EXPAND_FOLD = "RSTA.ExpandFoldAction";
    TOGGLE_CURRENT_FOLD = "RSTA.ToggleCurrentFoldAction";
    COPY_AS_STYLED_TEXT = "RSTA.CopyAsStyledTextAction";
    CUT_AS_STYLED_TEXT = "RSTA.CutAsStyledTextAction";
    DECREASE_INDENT = "RSTA.DecreaseIndentAction";
    GO_TO_MATCHING_BRACKET = "RSTA.GoToMatchingBracketAction";
    POSSIBLY_INSERT_TEMPLATE = "RSTA.TemplateAction";
    TOGGLE_COMMENT = "RSTA.ToggleCommentAction";
}

/// Default key bindings. `menu` is Ctrl (macOS: Command), `word` is Ctrl (macOS: Alt).
const KEYS: &[(&str, &str)] = &[
    ("menu HOME", "caret-begin"),
    ("shift menu HOME", "selection-begin"),
    ("menu END", "caret-end"),
    ("shift menu END", "selection-end"),
    ("LEFT", "caret-backward"),
    ("KP_LEFT", "caret-backward"),
    ("shift LEFT", "selection-backward"),
    ("word LEFT", "caret-previous-word"),
    ("shift word LEFT", "selection-previous-word"),
    ("DOWN", "caret-down"),
    ("KP_DOWN", "caret-down"),
    ("shift DOWN", "selection-down"),
    ("alt DOWN", LINE_DOWN),
    ("RIGHT", "caret-forward"),
    ("KP_RIGHT", "caret-forward"),
    ("shift RIGHT", "selection-forward"),
    ("word RIGHT", "caret-next-word"),
    ("shift word RIGHT", "selection-next-word"),
    ("UP", "caret-up"),
    ("KP_UP", "caret-up"),
    ("shift UP", "selection-up"),
    ("alt UP", LINE_UP),
    ("PAGE_UP", "page-up"),
    ("shift PAGE_UP", SELECTION_PAGE_UP),
    ("shift menu PAGE_UP", SELECTION_PAGE_LEFT),
    ("PAGE_DOWN", "page-down"),
    ("shift PAGE_DOWN", SELECTION_PAGE_DOWN),
    ("shift menu PAGE_DOWN", SELECTION_PAGE_RIGHT),
    ("CUT", CUT_AS_STYLED_TEXT),
    ("COPY", COPY_AS_STYLED_TEXT),
    ("PASTE", "paste-from-clipboard"),
    ("menu X", CUT_AS_STYLED_TEXT),
    ("menu C", COPY_AS_STYLED_TEXT),
    ("menu V", "paste-from-clipboard"),
    ("shift menu V", PASTE_HISTORY),
    ("DELETE", "delete-next"),
    ("shift DELETE", CUT_AS_STYLED_TEXT),
    ("menu DELETE", DELETE_REST_OF_LINE),
    ("INSERT", TOGGLE_TEXT_MODE),
    ("shift INSERT", "paste-from-clipboard"),
    ("menu INSERT", COPY_AS_STYLED_TEXT),
    ("menu A", "select-all"),
    ("menu D", DELETE_LINE),
    ("menu J", JOIN_LINES),
    ("BACK_SPACE", "delete-previous"),
    ("shift BACK_SPACE", "delete-previous"),
    ("word BACK_SPACE", DELETE_PREV_WORD),
    ("TAB", "insert-tab"),
    ("ENTER", "insert-break"),
    ("shift ENTER", "insert-break"),
    ("menu ENTER", DUMB_COMPLETE_WORD),
    ("menu Z", UNDO),
    ("menu Y", REDO),
    ("F2", NEXT_BOOKMARK),
    ("shift F2", PREV_BOOKMARK),
    ("menu F2", TOGGLE_BOOKMARK),
    ("shift menu K", PREV_OCCURRENCE),
    ("menu K", NEXT_OCCURRENCE),
    ("shift TAB", DECREASE_INDENT),
    ("typed }", CLOSE_CURLY_BRACE),
    ("typed (", OPEN_PAREN),
    ("typed [", OPEN_SQUARE_BRACKET),
    ("typed {", OPEN_CURLY),
    ("typed '", SINGLE_QUOTE),
    ("typed \"", DOUBLE_QUOTE),
    ("typed `", BACKTICK),
    ("typed /", CLOSE_MARKUP_TAG),
    ("menu SLASH", TOGGLE_COMMENT),
    ("menu OPEN_BRACKET", GO_TO_MATCHING_BRACKET),
    ("menu SUBTRACT", COLLAPSE_FOLD),
    ("menu ADD", EXPAND_FOLD),
    ("menu DIVIDE", COLLAPSE_ALL_FOLDS),
    ("menu MULTIPLY", EXPAND_ALL_FOLDS),
    ("shift menu SPACE", POSSIBLY_INSERT_TEMPLATE),
];
const OTHER_KEYS: &[(&str, &str)] = &[
    ("HOME", "caret-begin-line"),
    ("shift HOME", "selection-begin-line"),
    ("END", "caret-end-line"),
    ("shift END", "selection-end-line"),
    ("menu DOWN", SCROLL_DOWN),
    ("menu UP", SCROLL_UP),
];
const MAC_KEYS: &[(&str, &str)] = &[
    ("HOME", "caret-begin"),
    ("shift HOME", "selection-begin"),
    ("END", "caret-end"),
    ("shift END", "selection-end"),
    ("menu LEFT", "caret-begin-line"),
    ("menu RIGHT", "caret-end-line"),
    ("shift menu LEFT", "selection-begin-line"),
    ("shift menu RIGHT", "selection-end-line"),
    ("menu UP", "caret-begin"),
    ("shift menu UP", "selection-begin"),
    ("menu DOWN", "caret-end"),
    ("shift menu DOWN", "selection-end"),
    ("ctrl F", "caret-forward"),
    ("ctrl B", "caret-backward"),
    ("ctrl A", "caret-begin-line"),
    ("ctrl E", "caret-end-line"),
    ("ctrl P", "caret-up"),
    ("ctrl N", "caret-down"),
    ("ctrl O", "insert-break"),
    ("shift menu Z", REDO),
];

/// Actions that are not recorded in macros.
const NOT_RECORDED: &[&str] = &[BEGIN_RECORDING_MACRO, END_RECORDING_MACRO, PLAYBACK_LAST_MACRO, "set-read-only", "set-writable"];
/// Actions that work only if the text can be edited.
const EDITING: &[&str] = &[
    DELETE_LINE, DELETE_PREV_WORD, DELETE_REST_OF_LINE, DUMB_COMPLETE_WORD, INVERT_SELECTION_CASE, LOWER_SELECTION_CASE, UPPER_SELECTION_CASE, JOIN_LINES, LINE_DOWN, LINE_UP, TIME_DATE,
    BACKTICK, DOUBLE_QUOTE, SINGLE_QUOTE, OPEN_PAREN, OPEN_SQUARE_BRACKET, OPEN_CURLY, CLOSE_CURLY_BRACE, CLOSE_MARKUP_TAG, CUT_AS_STYLED_TEXT, DECREASE_INDENT, POSSIBLY_INSERT_TEMPLATE,
    TOGGLE_COMMENT, UNDO, REDO, "undo", "redo", "insert-break", "insert-content", "default-typed", "insert-tab", "delete-previous", "delete-next", "delete-previous-word", "delete-next-word",
    "cut-to-clipboard", "paste-from-clipboard",
];

/// An own action. Gets the text area and the command, e.g. the char that was typed.
pub type Action = Rc<dyn Fn(&RSyntaxTextArea, &str)>;
pub type ActionIcons = Rc<dyn Fn(&str) -> Option<Rc<dyn Icon>>>;
thread_local! {
    static ICONS: RefCell<Option<ActionIcons>> = const { RefCell::new(None) };
}
/// Sets icons for the default popup menu (`IconGroup`). The function gets one of the names
/// `undo`, `redo`, `cut`, `copy`, `paste`, `delete` and `selectall`. By default, there are no icons.
pub fn set_action_icons(icons: Option<ActionIcons>) {
    ICONS.set(icons);
}

/// Creates the popup menu before it is shown.
pub type PopupMenuFactory = Rc<dyn Fn(&RSyntaxTextArea) -> Option<Component>>;

/// The word that is completed by [`DUMB_COMPLETE_WORD`].
struct Completion {
    word_start: usize,
    dot: usize,
    search_offset: usize,
    prefix: Vec<char>,
}

#[derive(Default)]
pub(crate) struct ActionState {
    actions: RefCell<HashMap<String, Action>>,
    keys: RefCell<Vec<(KeyStroke, Option<String>)>>,
    popup_menu: RefCell<Option<PopupMenuFactory>>,
    completion: RefCell<Option<Completion>>,
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}
fn is_blank(c: char) -> bool {
    matches!(c, ' ' | '\t')
}
/// Text with exchanged upper and lower case.
fn invert_case(s: &str) -> String {
    s.chars().flat_map(|c| if c.is_uppercase() { c.to_lowercase().collect::<Vec<_>>() } else { c.to_uppercase().collect() }).collect()
}

fn default_action(k: &KeyEvent) -> Option<&'static str> {
    let mac = cfg!(target_os = "macos");
    let (menu, word) = if mac { ("meta", "alt") } else { ("ctrl", "ctrl") };
    let keys = if mac { MAC_KEYS } else { OTHER_KEYS };
    keys.iter().chain(KEYS).find(|(s, _)| KeyStroke::parse(&s.replace("menu", menu).replace("word", word)).is_some_and(|s| s.matches(k))).map(|(_, a)| *a)
}

impl RSyntaxTextArea {
    //---- key bindings and events ----

    /// Adds an own action or replaces an existing one.
    pub fn add_action(&self, name: &str, action: Action) {
        self.action_state().actions.borrow_mut().insert(name.into(), action);
    }
    pub fn remove_action(&self, name: &str) {
        self.action_state().actions.borrow_mut().remove(name);
    }
    /// Sets the action for a key, e.g. `ctrl shift F` or `typed <`. With `None` the key does nothing.
    pub fn set_key_binding(&self, key: &str, action: Option<&str>) {
        let Some(key) = KeyStroke::parse(key) else { panic!("invalid key stroke '{key}'") };
        let mut keys = self.action_state().keys.borrow_mut();
        keys.retain(|(k, _)| k.to_string() != key.to_string());
        keys.push((key, action.map(Into::into)));
    }
    /// Name of the action for a key.
    pub fn action_for_key(&self, k: &KeyEvent) -> Option<String> {
        if let Some((_, a)) = self.action_state().keys.borrow().iter().find(|(s, _)| s.matches(k)) {
            return a.clone();
        }
        default_action(k).map(Into::into)
    }
    pub(crate) fn handle_event(&self, e: &Event, base: &dyn Fn(&Event) -> bool) -> bool {
        if self.handle_tip_event(e) {
            return true;
        }
        match e {
            Event::Key(k) => self.handle_key(k),
            Event::Mouse(m) => {
                self.handle_link_mouse_event(m);
                if !self.component().is_alive() {
                    return true;
                }
                if m.popup_trigger && matches!(m.kind, MouseEventKind::Pressed | MouseEventKind::Released) && self.is_enabled() && self.show_popup_menu(m) {
                    return true;
                }
                let consumed = base(e);
                if m.kind == MouseEventKind::Pressed && m.is_left() && m.click_count == 2 && self.is_enabled() {
                    self.set_caret_position(self.view_to_model(m.x, m.y));
                    self.select_word();
                }
                consumed
            }
            _ => base(e),
        }
    }
    fn handle_key(&self, k: &KeyEvent) -> bool {
        if !self.is_enabled() || k.kind == KeyEventKind::Released {
            return false;
        }
        let command = k.ch.map(String::from).unwrap_or_default();
        if k.kind == KeyEventKind::Pressed {
            return self.action_for_key(k).is_some_and(|a| self.perform_action_with_command(&a, &command));
        }
        let ctrl_alt = k.modifiers & (modifiers::CTRL | modifiers::ALT);
        if (ctrl_alt != 0 && ctrl_alt != modifiers::CTRL | modifiers::ALT) || k.modifiers & modifiers::META != 0 || k.ch.is_none_or(char::is_control) {
            return false;
        }
        self.perform_action_with_command(&self.action_for_key(k).unwrap_or("default-typed".into()), &command)
    }

    //---- popup menu ----

    /// Sets a function that creates the popup menu. The default menu is created by [`RSyntaxTextArea::create_popup_menu`].
    pub fn set_popup_menu(&self, factory: Option<PopupMenuFactory>) {
        *self.action_state().popup_menu.borrow_mut() = factory;
    }
    fn popup_menu_item(&self, action: &'static str, key: &str) -> Component {
        let item = Component::menu_item(&message(&format!("Action.{key}.Name")));
        if let Some(c) = message(&format!("Action.{key}.Mnemonic")).chars().next() {
            item.set_mnemonic(c);
        }
        let c = self.component();
        item.on_action(move |_| {
            if let Some(a) = c.is_alive().then(|| RSyntaxTextArea::of(c)).flatten() {
                a.perform_action(action);
            }
        });
        item
    }
    /// The default popup menu.
    pub fn create_popup_menu(&self) -> Component {
        let popup = Component::new_popup_menu();
        let editable = self.is_editable() && self.is_enabled();
        let selection = self.selection_start() < self.selection_end();
        let item = |action: &'static str, key: &str, enabled: bool| {
            let item = self.popup_menu_item(action, key);
            item.set_enabled(enabled);
            let icons = ICONS.with_borrow(|i| i.clone());
            item.set_icon(icons.and_then(|f| f(&key.trim_start_matches("Cant").to_lowercase())));
            popup.add(item);
        };
        item(UNDO, if self.can_undo() { "Undo" } else { "CantUndo" }, editable && self.can_undo());
        item(REDO, if self.can_redo() { "Redo" } else { "CantRedo" }, editable && self.can_redo());
        popup.add_separator();
        item(CUT_AS_STYLED_TEXT, "Cut", editable && selection);
        item(COPY_AS_STYLED_TEXT, "Copy", selection);
        item("paste-from-clipboard", "Paste", editable);
        item("delete-next", "Delete", editable);
        popup.add_separator();
        item("select-all", "SelectAll", true);
        popup.add_separator();
        let folding = Component::menu(&message("ContextMenu.Folding"));
        let folds = [(TOGGLE_CURRENT_FOLD, "ToggleCurrentFold"), (COLLAPSE_ALL_COMMENT_FOLDS, "CollapseCommentFolds"), (COLLAPSE_ALL_FOLDS, "CollapseAllFolds"), (EXPAND_ALL_FOLDS, "ExpandAllFolds")];
        for (action, key) in folds {
            folding.add(self.popup_menu_item(action, key));
        }
        folding.set_enabled(self.fold_manager().is_code_folding_supported_and_enabled());
        popup.add(folding);
        popup
    }
    fn show_popup_menu(&self, m: &MouseEvent) -> bool {
        self.request_focus();
        let factory = self.action_state().popup_menu.borrow().clone();
        let menu = factory.map_or_else(|| Some(self.create_popup_menu()), |f| f(self));
        if let Some(menu) = menu {
            menu.show_popup(self.component(), m.x, m.y);
        }
        menu.is_some()
    }

    //---- actions ----

    /// Performs an action. Returns `false` if there is no action with this name.
    pub fn perform_action(&self, name: &str) -> bool {
        self.perform_action_with_command(name, "")
    }
    /// Performs an action. The command is the text for `default-typed` and `insert-content`.
    pub fn perform_action_with_command(&self, name: &str, command: &str) -> bool {
        if !NOT_RECORDED.contains(&name) {
            macros::record(name, command);
        }
        let own = self.action_state().actions.borrow().get(name).cloned();
        if let Some(action) = own {
            action(self, command);
            return true;
        }
        if EDITING.contains(&name) && !(self.is_editable() && self.is_enabled()) {
            self.beep();
            return true;
        }
        let dot = self.caret_position();
        match name {
            BEGIN_RECORDING_MACRO => macros::begin_recording(),
            END_RECORDING_MACRO => macros::end_recording(),
            PLAYBACK_LAST_MACRO => self.playback_last_macro(),
            DECREASE_FONT_SIZE => self.change_font_size(-1.0),
            INCREASE_FONT_SIZE => self.change_font_size(1.0),
            DELETE_LINE => {
                let (first, last) = self.selected_lines();
                let end = (self.line_range(last).end + 1).min(self.doc().len());
                self.replace_range("", self.line_range(first).start..end);
            }
            DELETE_PREV_WORD | "delete-previous-word" => {
                let end = self.selection_start();
                if end > 0 {
                    self.replace_range("", self.previous_word_to_delete(end)..end);
                } else {
                    self.beep();
                }
            }
            "delete-next-word" => {
                let start = self.selection_start();
                self.replace_range("", start..self.next_word(start));
            }
            DELETE_REST_OF_LINE => self.replace_range("", dot..self.line_range(self.caret_line_number()).end),
            DUMB_COMPLETE_WORD => self.complete_word(),
            INVERT_SELECTION_CASE => self.change_selection(invert_case),
            LOWER_SELECTION_CASE => self.change_selection(str::to_lowercase),
            UPPER_SELECTION_CASE => self.change_selection(str::to_uppercase),
            JOIN_LINES => {
                let end = self.line_range(self.caret_line_number()).end;
                if end < self.doc().len() {
                    self.set_caret_position(end);
                    self.replace_range("", end..end + 1);
                } else {
                    self.beep();
                }
            }
            LINE_UP => self.move_lines(true),
            LINE_DOWN => self.move_lines(false),
            NEXT_OCCURRENCE => self.go_to_occurrence(true),
            PREV_OCCURRENCE => self.go_to_occurrence(false),
            NEXT_BOOKMARK => self.go_to_bookmark(true),
            PREV_BOOKMARK => self.go_to_bookmark(false),
            TOGGLE_BOOKMARK => {
                if let Some(g) = self.gutter() {
                    g.toggle_bookmark(self.caret_line_number());
                }
            }
            PASTE_HISTORY => clipboard_history::show_popup(self),
            UNDO | "undo" => self.undo_last_action(),
            REDO | "redo" => self.redo_last_action(),
            SCROLL_DOWN => self.scroll_lines(1),
            SCROLL_UP => self.scroll_lines(-1),
            "page-up" => self.page(-1, false),
            "page-down" => self.page(1, false),
            SELECTION_PAGE_UP | "selection-page-up" => self.page(-1, true),
            SELECTION_PAGE_DOWN | "selection-page-down" => self.page(1, true),
            SELECTION_PAGE_LEFT => return text::perform_action(self.component(), "selection-page-left"),
            SELECTION_PAGE_RIGHT => return text::perform_action(self.component(), "selection-page-right"),
            TIME_DATE => self.replace_selection(&chrono::Local::now().format("%b %-d, %Y, %-I:%M:%S %p").to_string()),
            TOGGLE_TEXT_MODE => self.set_text_mode(if self.text_mode() == TextMode::Insert { TextMode::Overwrite } else { TextMode::Insert }),
            UNSELECT | "unselect" => self.set_caret_position(dot),
            // the first key press only removes the selection
            "caret-forward" if dot != self.caret_mark() => self.set_caret_position(self.selection_end()),
            "caret-backward" if dot != self.caret_mark() => self.set_caret_position(self.selection_start()),
            "caret-up" if self.is_in_last_row(dot, true) => self.set_caret_position(0),
            "selection-up" if self.is_in_last_row(dot, true) => self.move_caret_position(0),
            "caret-down" if self.is_in_last_row(dot, false) => self.set_caret_position(self.doc().len()),
            "selection-down" if self.is_in_last_row(dot, false) => self.move_caret_position(self.doc().len()),
            "caret-begin-line" => self.set_caret_position(self.line_start(dot)),
            "selection-begin-line" => self.move_caret_position(self.line_start(dot)),
            "caret-end" => self.set_caret_position(self.last_visible_offset()),
            "selection-end" => self.move_caret_position(self.last_visible_offset()),
            "caret-begin-word" => self.set_caret_position(self.word_start(dot)),
            "selection-begin-word" => self.move_caret_position(self.word_start(dot)),
            "caret-end-word" => self.set_caret_position(self.word_end(dot)),
            "selection-end-word" => self.move_caret_position(self.word_end(dot)),
            "caret-next-word" => self.set_caret_position(self.next_word(dot)),
            "selection-next-word" => self.move_caret_position(self.next_word(dot)),
            "caret-previous-word" if dot > 0 => self.set_caret_position(self.previous_word(dot)),
            "selection-previous-word" if dot > 0 => self.move_caret_position(self.previous_word(dot)),
            "select-word" => self.select_word(),
            "default-typed" | "insert-content" => {
                if !command.is_empty() && !(name == "default-typed" && command.starts_with(char::is_control)) {
                    self.replace_selection(command);
                }
            }
            "insert-break" => self.insert_break(),
            "insert-tab" => self.insert_tab(),
            "copy-to-clipboard" => self.copy(),
            "cut-to-clipboard" => self.cut(),
            "paste-from-clipboard" => self.paste(),
            BACKTICK => self.insert_quote('`', t::LITERAL_BACKQUOTE, None),
            DOUBLE_QUOTE => self.insert_quote('"', t::LITERAL_STRING_DOUBLE_QUOTE, Some(t::ERROR_STRING_DOUBLE)),
            SINGLE_QUOTE => self.insert_quote('\'', t::LITERAL_CHAR, Some(t::ERROR_CHAR)),
            OPEN_PAREN => self.insert_paired_char('(', ')'),
            OPEN_SQUARE_BRACKET => self.insert_paired_char('[', ']'),
            OPEN_CURLY => self.insert_paired_char('{', '}'),
            CLOSE_CURLY_BRACE => self.close_curly_brace(),
            CLOSE_MARKUP_TAG => self.doc().as_one_edit(|| self.close_markup_tag()),
            COLLAPSE_ALL_FOLDS | COLLAPSE_ALL_COMMENT_FOLDS | COLLAPSE_FOLD | EXPAND_ALL_FOLDS | EXPAND_FOLD | TOGGLE_CURRENT_FOLD => self.perform_fold_action(name),
            COPY_AS_STYLED_TEXT => self.copy_as_styled_text(None),
            CUT_AS_STYLED_TEXT => {
                self.copy_as_styled_text(None);
                self.replace_range("", self.selection_start()..self.selection_end());
            }
            DECREASE_INDENT => self.decrease_indent(),
            GO_TO_MATCHING_BRACKET => match self.matching_brackets() {
                Some((_, other)) => self.set_caret_position(other + 1),
                None => self.beep(),
            },
            POSSIBLY_INSERT_TEMPLATE => match templates::find(self) {
                Some(template) => template.invoke(self),
                None => self.replace_selection(" "),
            },
            TOGGLE_COMMENT => self.toggle_comment(),
            _ => return text::perform_action_with_command(self.component(), name, command),
        }
        true
    }
    fn beep(&self) {
        provide_error_feedback(Some(self.component()));
    }

    /// Replaces the selected text. If tabs are emulated, they are replaced by spaces.
    /// In overwrite mode chars after the caret are replaced if nothing is selected.
    pub fn replace_selection(&self, text: &str) {
        let start = self.selection_start();
        let expanded = (self.are_tabs_emulated() && text.contains('\t')).then(|| self.expand_tabs(text, start));
        let text = expanded.as_deref().unwrap_or(text);
        if self.text_mode() == TextMode::Overwrite && text != "\n" && start == self.selection_end() {
            let end = self.line_range(self.caret_line_number()).end;
            self.move_caret_position((start + text.chars().count()).min(end));
        }
        self.component().replace_selection(text);
    }
    fn expand_tabs(&self, text: &str, offset: usize) -> String {
        let (line, size) = (self.line_range(self.line_of_offset(offset)), self.tab_size().max(1));
        let mut column = 0;
        for c in self.doc().text_range(line.start, offset).chars() {
            column = if c == '\t' { 0 } else { (column + 1) % size };
        }
        let mut s = String::new();
        for c in text.chars() {
            match c {
                '\t' => {
                    s.push_str(&" ".repeat(size - column % size));
                    column = 0;
                    continue;
                }
                '\n' => column = 0,
                _ => column += 1,
            }
            s.push(c);
        }
        s
    }

    //---- clipboard ----

    pub fn copy(&self) {
        if let Some(s) = self.selected_text() {
            clipboard::set_text(&s);
            ClipboardHistory::add(&s);
        }
    }
    pub fn cut(&self) {
        if self.is_editable() && self.is_enabled() {
            self.copy();
            self.component().replace_selection("");
        }
    }
    pub fn paste(&self) {
        if let Some(s) = clipboard::get_text().filter(|_| self.is_editable() && self.is_enabled()) {
            self.doc().as_one_edit(|| self.replace_selection(&s));
        }
    }
    /// Copies the selected text with colors and fonts of this text area or of a theme.
    pub fn copy_as_styled_text(&self, theme: Option<&Theme>) {
        let range = self.selection_start()..self.selection_end();
        let Some(s) = self.selected_text().filter(|_| !range.is_empty()) else { return };
        let old = theme.map(|theme| {
            let old = Theme::of(self);
            theme.apply(self);
            old
        });
        clipboard::set_styled_text(&s, &html_util::text_as_html(self, range.clone()), &rtf::text_as_rtf(self, range));
        if let Some(old) = old {
            old.apply(self);
        }
        ClipboardHistory::add(&s);
    }

    //---- movement ----

    /// First char that is not white space, or the beginning of the line if the caret is already there.
    fn line_start(&self, dot: usize) -> usize {
        if self.is_line_wrap() {
            let l = text::view(self.component()).0;
            return l.rows[text::row_index(&l, dot)].start;
        }
        let line = self.line_of_offset(dot);
        let start = self.line_range(line).start;
        let text = start + self.line_text(line).iter().take_while(|c| is_blank(**c)).count();
        if dot == text { start } else { text }
    }
    fn is_word_char(&self, c: char) -> bool {
        self.token_maker().is_identifier_char(0, c)
    }
    /// Line, chars of the line and index of the offset in the line.
    fn line_at_offset(&self, offset: usize) -> (usize, Vec<char>, usize) {
        let line = self.line_of_offset(offset);
        (line, self.line_text(line), offset - self.line_range(line).start)
    }
    fn word_start(&self, offset: usize) -> usize {
        let (_, chars, i) = self.line_at_offset(offset);
        if i == 0 {
            return offset;
        }
        let word = self.is_word_char(chars[i - 1]);
        let same = |c: &char| if word { self.is_word_char(*c) } else { c.is_whitespace() };
        if !same(&chars[i - 1]) || chars.get(i).is_some_and(|c| !same(c)) {
            return offset;
        }
        offset - chars[..i].iter().rev().take_while(|c| same(c)).count()
    }
    fn word_end(&self, offset: usize) -> usize {
        let (_, chars, i) = self.line_at_offset(offset);
        let word = chars.get(i).is_some_and(|c| self.is_word_char(*c));
        offset + chars[i..].iter().take_while(|c| if word { self.is_word_char(**c) } else { c.is_whitespace() }).count()
    }
    fn select_word(&self) {
        let start = self.word_start(self.caret_position());
        self.select(start, self.word_end(start));
    }
    /// Begin of the next word, or end of the line.
    pub fn next_word(&self, offset: usize) -> usize {
        let (line, chars, mut i) = self.line_at_offset(offset);
        if i == chars.len() {
            return match self.fold_manager().visible_line_below(line) {
                Some(l) => self.line_range(l).start,
                None => offset,
            };
        }
        let start = i;
        let skip = |i: &mut usize, f: &dyn Fn(char) -> bool| *i += chars[*i..].iter().take_while(|c| f(**c)).count();
        if self.is_word_char(chars[i]) {
            skip(&mut i, &|c| self.is_word_char(c));
        } else {
            skip(&mut i, &|c| !self.is_word_char(c) && !c.is_whitespace());
        }
        skip(&mut i, &char::is_whitespace);
        offset + i - start
    }
    /// Begin of the current or previous word, or end of the previous line.
    pub fn previous_word(&self, offset: usize) -> usize {
        let (line, _, i) = self.line_at_offset(offset);
        if i > 0 {
            return self.previous_word_in_line(offset);
        }
        self.fold_manager().visible_line_above(line).map_or(offset, |l| self.line_range(l).end)
    }
    fn previous_word_in_line(&self, offset: usize) -> usize {
        let (_, chars, mut i) = self.line_at_offset(offset);
        let end = i;
        let skip = |i: &mut usize, f: &dyn Fn(char) -> bool| *i -= chars[..*i].iter().rev().take_while(|c| f(**c)).count();
        skip(&mut i, &char::is_whitespace);
        if i > 0 && self.is_word_char(chars[i - 1]) {
            skip(&mut i, &|c| self.is_word_char(c));
        } else {
            skip(&mut i, &|c| !self.is_word_char(c) && !c.is_whitespace());
        }
        offset - (end - i)
    }
    fn previous_word_to_delete(&self, offset: usize) -> usize {
        if offset == self.line_range(self.line_of_offset(offset)).start { offset - 1 } else { self.previous_word_in_line(offset) }
    }
    fn scroll_lines(&self, delta: i32) {
        self.scroll_by(delta * self.line_height());
    }
    fn scroll_by(&self, dy: i32) {
        let r = scroll::visible_rect(self.component());
        let y = (r.y + dy).clamp(0, (self.height() - r.height).max(0));
        scroll::scroll_rect_to_visible(self.component(), Rectangle::new(r.x, y, r.width, r.height));
    }
    fn page(&self, direction: i32, extend: bool) {
        let height = self.line_height().max(1);
        let rows = (scroll::visible_rect(self.component()).height + height - 1) / height - 1;
        let dy = direction * rows.max(1) * height;
        self.scroll_by(dy);
        text::move_caret_vertically(self.component(), dy, extend);
    }
    fn go_to_bookmark(&self, forward: bool) {
        let Some(gutter) = self.gutter() else { return };
        let lines: Vec<usize> = gutter.bookmarks().iter().map(|b| self.line_of_offset(b.offset())).collect();
        let current = self.caret_line_number();
        let next = if forward { lines.iter().find(|l| **l > current).or(lines.first()) } else { lines.iter().rev().find(|l| **l < current).or(lines.last()) };
        let Some(line) = next else { return self.beep() };
        let offset = self.line_range(*line).start;
        self.fold_manager().ensure_offset_not_in_closed_fold(offset);
        self.set_caret_position(offset);
    }
    fn go_to_occurrence(&self, forward: bool) {
        let Some(s) = self.selected_text().filter(|s| !s.is_empty()).or_else(search::selected_occurrence_text) else { return self.beep() };
        let context = SearchContext { mark_all: self.is_marking_all_on_occurrence_searches(), forward, ..SearchContext::new(&s) };
        if !search::find(self, &context).was_found() {
            self.beep();
        }
        search::set_selected_occurrence_text(Some(&s));
    }

    //---- editing ----

    fn change_selection(&self, f: impl Fn(&str) -> String) {
        if let Some(s) = self.selected_text() {
            self.replace_selection(&f(&s));
        }
    }
    fn change_font_size(&self, delta: f32) {
        let new_size = |old: f32| if delta > 0.0 { (old + delta).min(old.max(40.0)) } else { (old + delta).max(old.min(2.0)) };
        let mut scheme = (*self.syntax_scheme()).clone();
        let mut changed = false;
        for i in 0..t::COUNT {
            if let Some(f) = &mut scheme.style_mut(i as t::TokenType).font {
                let size = new_size(f.size2d());
                changed |= size != f.size2d();
                *f = f.derive_size(size);
            }
        }
        let font = self.font_or_default();
        let size = new_size(font.size2d());
        if !changed && size == font.size2d() {
            return self.beep();
        }
        self.set_syntax_scheme(scheme);
        self.set_font(Some(font.derive_size(size)));
    }
    /// First and last selected line. The last line is not included if the selection ends at its beginning.
    fn selected_lines(&self) -> (usize, usize) {
        let end = self.selection_end();
        let (first, last) = (self.line_of_offset(self.selection_start()), self.line_of_offset(end));
        (first, if last > first && end == self.line_range(last).start { last - 1 } else { last })
    }
    fn move_lines(&self, up: bool) {
        let (first, last) = self.selected_lines();
        // if the selection ends at the beginning of the line below, then the lines can not be moved over the last line
        if if up { first == 0 } else { self.line_of_offset(self.selection_end()) + 1 >= self.line_count() } {
            return self.beep();
        }
        let doc = self.doc();
        let lines = self.line_range(first).start..self.line_range(last).end;
        let text = doc.text_range(lines.start, lines.end);
        let other = self.line_range(if up { first - 1 } else { last + 1 });
        let other_text = doc.text_range(other.start, other.end);
        let start = if up {
            doc.replace(other.start, lines.end - other.start, &format!("{text}\n{other_text}"));
            other.start
        } else {
            doc.replace(lines.start, other.end - lines.start, &format!("{other_text}\n{text}"));
            lines.start + other.len() + 1
        };
        self.select(start, start + lines.len());
    }
    fn insert_paired_char(&self, open: char, close: char) {
        let (start, end) = (self.selection_start(), self.selection_end());
        if start == end || !self.is_inserting_paired_chars() {
            return self.replace_selection(&open.to_string());
        }
        self.doc().as_one_edit(|| {
            self.insert(&open.to_string(), start);
            self.insert(&close.to_string(), end + 1);
        });
        self.select(start + 1, end + 1);
    }
    /// Type of the token at an offset, or of the last token at the end of a line. The second value is the end of the token.
    fn token_at_or_before(&self, offset: usize) -> (t::TokenType, usize) {
        let line = self.token_line(self.line_of_offset(offset));
        line.token_at(offset).or_else(|| line.last()).map_or((t::NULL, offset), |k| (k.token_type, k.end_offset()))
    }
    fn insert_quote(&self, quote: char, valid: t::TokenType, invalid: Option<t::TokenType>) {
        let selection = self.selection_start() < self.selection_end();
        if !self.is_inserting_paired_chars() || selection || self.text_mode() == TextMode::Overwrite {
            return self.insert_paired_char(quote, quote);
        }
        let s = quote.to_string();
        let offset = self.caret_position();
        let (token_type, end) = self.token_at_or_before(offset);
        if token_type == valid && offset + 1 == end {
            // type over the closing quote
            self.move_caret_position(offset + 1);
            self.replace_selection(&s);
        } else if token_type == valid || Some(token_type) == invalid || t::is_comment(token_type) {
            self.replace_selection(&s);
        } else {
            self.doc().as_one_edit(|| {
                self.replace_selection(&s);
                let token_type = self.token_at_or_before(self.caret_position()).0;
                if token_type == valid || Some(token_type) == invalid {
                    self.replace_selection(&s);
                    self.set_caret_position(self.caret_position() - 1);
                }
            });
        }
    }
    fn insert_tab(&self) {
        if self.selection_start() == self.selection_end() {
            return self.replace_selection("\t");
        }
        let tab = if self.are_tabs_emulated() { " ".repeat(self.tab_size()) } else { "\t".into() };
        self.edit_selected_lines(|_, start| self.insert(&tab, start));
    }
    fn decrease_indent(&self) {
        self.edit_selected_lines(|line, start| {
            let text = self.line_text(line);
            let remove = if text.first() == Some(&'\t') { 1 } else { text.iter().take(self.tab_size().max(1)).take_while(|c| **c == ' ').count() };
            self.replace_range("", start..start + remove);
        });
    }
    /// Invokes a function with all selected lines, except for the last one if the selection ends at its beginning.
    fn edit_selected_lines(&self, f: impl Fn(usize, usize)) {
        let single = self.selection_start() == self.selection_end();
        let (first, last) = (self.line_of_offset(self.selection_start()), self.line_of_offset(self.selection_end()));
        self.doc().as_one_edit(|| {
            for line in first..=last {
                let start = self.line_range(line).start;
                if line < last || single || self.selection_end() != start {
                    f(line, start);
                }
            }
        });
    }
    fn toggle_comment(&self) {
        let (first, last) = self.selected_lines();
        let language = self.token_line(first).first().map_or(0, |k| k.language_index);
        let Some(comment) = self.token_maker().line_comment(language) else { return self.beep() };
        let (start, end) = (comment.start.chars().count(), comment.end.map_or(0, |e| e.chars().count()));
        let is_commented = |line: usize| {
            let s: String = self.line_text(line).into_iter().collect();
            s.starts_with(comment.start) && comment.end.is_none_or(|e| s.ends_with(e))
        };
        let commented = (first..=last).all(is_commented);
        self.doc().as_one_edit(|| {
            for line in first..=last {
                let r = self.line_range(line);
                if !commented {
                    if let Some(end) = comment.end {
                        self.insert(end, r.end);
                    }
                    self.insert(comment.start, r.start);
                } else if r.len() >= start + end {
                    if end > 0 {
                        self.replace_range("", r.end - end..r.end);
                    }
                    self.replace_range("", r.start..r.start + start);
                }
            }
        });
    }
    fn close_curly_brace(&self) {
        let dot = self.caret_position();
        let language = if dot > 0 { self.token_line(self.line_of_offset(dot - 1)).token_at(dot - 1).map_or(0, |k| k.language_index) } else { 0 };
        if !self.is_auto_indent_enabled() || !self.token_maker().curly_braces_denote_code_blocks(language) {
            return self.replace_selection("}");
        }
        self.doc().as_one_edit(|| {
            self.replace_selection("}");
            // align with line of opening bracket
            let dot = self.caret_position() - 1;
            let start = self.line_range(self.line_of_offset(dot)).start;
            if self.doc().text_range(start, dot).chars().all(char::is_whitespace) {
                if let Some((_, other)) = self.matching_brackets() {
                    let line = self.line_text(self.line_of_offset(other));
                    let indent: String = line.iter().take_while(|c| is_blank(**c)).collect();
                    self.replace_range(&indent, start..dot);
                }
            }
        });
    }
    /// Whether an offset is in the first or last row.
    fn is_in_last_row(&self, offset: usize, first: bool) -> bool {
        let rows = text::view(self.component()).0;
        text::row_index(&rows, offset) == if first { 0 } else { rows.rows.len() - 1 }
    }
    fn close_markup_tag(&self) {
        let selection = self.selection_start() < self.selection_end();
        self.replace_selection("/");
        let (dot, maker) = (self.caret_position(), self.token_maker());
        if !maker.is_markup_language() || !maker.completes_closing_tags() || selection || !self.is_closing_markup_tags() || dot < 2 {
            return;
        }
        let close = match self.doc().char_at(dot - 2) {
            Some('<') => '>',
            Some('[') => ']',
            _ => return,
        };
        let line = self.token_line(self.caret_line_number());
        if line.token_at(dot - 1).is_some_and(|k| k.token_type == t::MARKUP_TAG_DELIMITER) {
            if let Some(name) = self.open_tag_name(dot) {
                self.replace_selection(&format!("{name}{close}"));
            }
        }
    }
    /// Name of the tag that is closed at an offset.
    fn open_tag_name(&self, dot: usize) -> Option<String> {
        let mut open = Vec::new();
        for line in 0..=self.line_of_offset(dot) {
            let line = self.token_line(line);
            for k in line.iter().filter(|k| k.token_type == t::MARKUP_TAG_DELIMITER) {
                match k.lexeme().as_str() {
                    "<" | "[" => open.extend(line.iter().skip(k.index + 1).find(|k| matches!(k.token_type, t::MARKUP_TAG_NAME | t::MARKUP_TAG_ATTRIBUTE)).map(|k| k.lexeme())),
                    "/>" | "/]" => {
                        open.pop();
                    }
                    "</" | "[/" => {
                        let name = open.pop();
                        if k.end_offset() >= dot {
                            return name;
                        }
                    }
                    _ => {}
                }
            }
        }
        None
    }

    //---- line breaks ----

    fn insert_break(&self) {
        if self.selection_start() < self.selection_end() {
            return self.replace_selection("\n");
        }
        let line = self.caret_line_number();
        let end_type = self.token_maker().standard_token_type(self.end_type_of_line(line));
        let in_comment = self.token_maker().continues_comments() && matches!(end_type, t::COMMENT_DOCUMENTATION | t::COMMENT_MULTILINE);
        if !in_comment || !self.insert_break_in_comment(line) {
            self.doc().as_one_edit(|| self.insert_indented_break(line));
        }
    }
    fn insert_indented_break(&self, line: usize) {
        let caret = self.caret_position();
        let r = self.line_range(line);
        let chars = self.line_text(line);
        let (before, after) = chars.split_at(caret - r.start);
        let indent: String = if self.is_auto_indent_enabled() { before.iter().take_while(|c| is_blank(**c)).collect() } else { String::new() };
        if self.is_clear_whitespace_lines_enabled() && before.iter().all(|c| c.is_whitespace()) {
            self.set_caret_position(r.start);
        }
        // white space after the caret is replaced by the indentation
        self.move_caret_position(caret + after.iter().take_while(|c| is_blank(**c)).count());
        self.replace_selection(&format!("\n{indent}"));
        if self.should_indent_next_line(line) {
            self.replace_selection("\t");
        }
        if self.is_closing_curly_braces() {
            self.possibly_close_curly_brace(&indent);
        }
    }
    fn possibly_close_curly_brace(&self, indent: &str) {
        let line = self.caret_line_number();
        let previous = self.token_line(line - 1);
        let Some(language) = previous.last_important().filter(|k| k.is_left_curly()).map(|k| k.language_index) else { return };
        if !self.token_maker().curly_braces_denote_code_blocks(language) || self.open_brace_count(language) <= 0 {
            return;
        }
        let dot = self.caret_position();
        let last = line == self.line_count() - 1;
        let end = (self.line_range(line).end + 1).min(self.doc().len());
        self.insert(&format!("{}{indent}}}\n", if last { "\n" } else { "" }), end);
        self.set_caret_position(dot);
    }
    fn open_brace_count(&self, language: usize) -> i32 {
        let count = |k: TokenRef| match k.language_index == language {
            true if k.is_char_of(t::SEPARATOR, '{') => 1,
            true if k.is_char_of(t::SEPARATOR, '}') => -1,
            _ => 0,
        };
        (0..self.line_count()).map(|l| self.token_line(l).iter().map(count).sum::<i32>()).sum()
    }
    /// Continues a comment like `/* … */`. Returns `false` if the line does not begin with `*` or `/*`.
    fn insert_break_in_comment(&self, line: usize) -> bool {
        let chars = self.line_text(line);
        let r = self.line_range(line);
        let count = |from: usize, f: fn(char) -> bool| from + chars[from..].iter().take_while(|c| f(**c)).count();
        let marker = count(0, is_blank);
        let first_line = chars.get(marker) == Some(&'/');
        let marker_end = count(marker + first_line as usize, |c| c == '*');
        if marker_end == marker + first_line as usize {
            return false;
        }
        let i = self.caret_position() - r.start;
        if i < marker_end {
            if first_line {
                return false;
            }
            self.set_caret_position(r.end);
        } else {
            self.set_caret_position(r.start + count(i, char::is_whitespace));
        }
        let nested = self.appears_nested(line, marker + 2);
        let (indent, rest): (String, String) = (chars[..marker].iter().collect(), chars[marker_end..count(marker_end, is_blank)].iter().collect());
        let space = if first_line { " " } else { "" };
        let star = if first_line { " * " } else { "*" };
        self.doc().as_one_edit(|| {
            self.replace_selection(&format!("\n{indent}{star}{rest}"));
            if nested {
                let dot = self.caret_position();
                self.insert(&format!("\n{indent}{space}*/"), dot);
                self.set_caret_position(dot);
            }
        });
        true
    }
    /// Whether the comment is not closed: another one begins before the end, or it goes to the end of the text.
    fn appears_nested(&self, first: usize, index: usize) -> bool {
        for l in first..self.line_count() {
            let line = self.token_line(l);
            let from = if l == first { line.start + index } else { line.start };
            let Some(k) = (if l == first { line.token_at(from) } else { line.first() }) else { continue };
            let text = &k.text()[from - k.offset()..];
            if text.windows(2).any(|w| w == ['/', '*']) {
                return true;
            }
            if k.next().is_some() || !matches!(self.token_maker().standard_token_type(self.end_type_of_line(l)), t::COMMENT_DOCUMENTATION | t::COMMENT_MULTILINE) {
                return false;
            }
        }
        true
    }

    //---- completion ----

    fn complete_word(&self) {
        let dot = self.caret_position();
        if dot == 0 {
            return self.beep();
        }
        let chars: Vec<char> = self.text().chars().collect();
        let start = word_start_in_line(&chars, dot);
        let mut state = self.action_state().completion.take();
        if state.as_ref().is_none_or(|s| s.word_start != start || s.dot != dot) {
            if start == dot {
                return self.beep();
            }
            state = Some(Completion { word_start: start, dot, search_offset: start.saturating_sub(1), prefix: chars[start..dot].to_vec() });
        }
        let mut s = state.unwrap();
        while s.search_offset > 0 {
            let Some(start) = previous_word_start(&chars, s.search_offset) else { break };
            let word: String = chars[start..].iter().take_while(|c| is_ident(**c)).collect();
            s.search_offset = start;
            if word.chars().take(s.prefix.len()).eq(s.prefix.iter().copied()) {
                self.replace_range(&word, s.word_start..dot);
                s.dot = self.caret_position();
                *self.action_state().completion.borrow_mut() = Some(s);
                return;
            }
        }
        *self.action_state().completion.borrow_mut() = Some(s);
        self.beep();
    }

    //---- folds ----

    fn closest_fold(&self) -> Option<Fold> {
        let folds = self.fold_manager();
        folds.fold_for_line(self.caret_line_number()).or_else(|| folds.deepest_open_fold_containing(self.caret_position()))
    }
    fn perform_fold_action(&self, name: &str) {
        if !self.is_code_folding_enabled() {
            return self.beep();
        }
        let folds = self.fold_manager();
        match name {
            COLLAPSE_ALL_FOLDS => folds.collapse_if(&|_| true),
            COLLAPSE_ALL_COMMENT_FOLDS => folds.collapse_types(&[FoldType::Comment]),
            EXPAND_ALL_FOLDS => folds.expand_all(),
            _ => {
                if let Some(f) = self.closest_fold() {
                    match name {
                        COLLAPSE_FOLD => f.set_collapsed(true),
                        EXPAND_FOLD => f.set_collapsed(false),
                        _ => f.toggle_collapsed(),
                    }
                }
            }
        }
        self.repaint_gutter();
    }

    //---- macros ----

    /// Performs all actions of the macro that was recorded or loaded last.
    pub fn playback_last_macro(&self) {
        if let Some(m) = macros::current_macro() {
            self.doc().as_one_edit(|| {
                for r in &m.records {
                    self.perform_action_with_command(&r.id, &r.command);
                }
            });
        }
    }
}

/// Begin of the word before an offset if the char at the offset also belongs to the word or ends the line.
fn word_start_in_line(chars: &[char], offset: usize) -> usize {
    match chars.get(offset) {
        Some(c) if !is_ident(*c) && *c != '\n' => offset,
        _ => offset - chars[..offset].iter().rev().take_while(|c| is_ident(**c)).count(),
    }
}
/// Begin of the word before an offset, also in previous lines.
fn previous_word_start(chars: &[char], offset: usize) -> Option<usize> {
    let mut end = offset;
    if end < chars.len() && !is_ident(chars[end]) {
        end += 1;
    }
    while end > 0 && !is_ident(chars[end - 1]) {
        end -= 1;
    }
    let start = end - chars[..end].iter().rev().take_while(|c| is_ident(**c)).count();
    (start < end).then_some(start)
}
