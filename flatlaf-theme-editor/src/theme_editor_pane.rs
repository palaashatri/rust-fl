//! Editor for one properties file (port of `FlatThemeEditorPane`).

use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use flatlaf::Font;

use crate::completion::AutoCompletion;
use crate::error_strip::ErrorStrip;
use crate::find_replace_bar::FlatFindReplaceBar;
use crate::gutter::Gutter;
use crate::prelude::*;
use crate::properties_base_manager::PropertiesBaseManager;
use crate::search::SearchContext;
use crate::syntax_text_area::{FlatSyntaxTextArea, DIRTY_PROPERTY};
use crate::theme_preview::FlatThemePreview;

thread_local! {
    // shared by all editors
    static FIND_REPLACE_VISIBLE: Cell<bool> = const { Cell::new(false) };
    static FIND_REPLACE_CONTEXT: RefCell<Option<Rc<RefCell<SearchContext>>>> = const { RefCell::new(None) };
}

pub struct FlatThemeEditorPane {
    pub component: Component,
    pub text_area: FlatSyntaxTextArea,
    editor_panel: Component,
    gutter: Gutter,
    error_strip: ErrorStrip,
    find_replace_bar: RefCell<Option<Rc<FlatFindReplaceBar>>>,
    preview: RefCell<Option<Rc<FlatThemePreview>>>,
    file: RefCell<PathBuf>,
    /// Whether the user is asked what to do with a file that was changed or deleted.
    asking: Cell<bool>,
    _auto_completion: Rc<AutoCompletion>,
}

fn create_editor_font(size_incr: i32) -> Font {
    let size = ui_manager::get_font("defaultFont").map_or(12, |f| f.size()) + size_incr;
    let family = if flatlaf::fonts::family_exists(flatlaf_fonts_jetbrains_mono::FAMILY) { flatlaf_fonts_jetbrains_mono::FAMILY } else { Font::MONOSPACED };
    Font::new(family, Font::PLAIN, size as f32)
}

impl FlatThemeEditorPane {
    pub fn new() -> Rc<FlatThemeEditorPane> {
        // create text area
        let text_area = FlatSyntaxTextArea::new();
        let auto_completion = AutoCompletion::install(&text_area);

        // create scroll pane
        let scroll_pane = Component::scroll_pane(text_area.component());
        scroll_pane.set_border(empty_border());
        let gutter = Gutter::new(&text_area);
        scroll_pane.set_header_view("ROW_HEADER", Some(gutter.component));

        // avoid that the scroll pane catches Ctrl+PageUp/Down
        flatlaf::ui::add_event_handler(
            scroll_pane,
            Rc::new(|c, e| match e {
                Event::Key(k) if k.key.starts_with("PAGE_") && k.key_stroke().to_string() == menu_key(&k.key) => {
                    if let Some(p) = c.ancestor_of_kind(Kind::TabbedPane) {
                        flatlaf::ui::dispatch_event(p, e);
                    }
                    true
                }
                _ => false,
            }),
        );

        // create error strip
        let error_strip = ErrorStrip::new(&text_area);

        // create editor panel
        let editor_panel = Component::panel(BorderLayout::new(0, 0));
        editor_panel.add_to(scroll_pane, BORDER_CENTER);
        editor_panel.add_to(error_strip.component, EAST);
        let component = Component::panel(BorderLayout::new(0, 0));
        component.add_to(editor_panel, BORDER_CENTER);

        let t = Rc::new(FlatThemeEditorPane {
            component,
            text_area,
            editor_panel,
            gutter,
            error_strip,
            find_replace_bar: RefCell::new(None),
            preview: RefCell::new(None),
            file: RefCell::default(),
            asking: Cell::new(false),
            _auto_completion: auto_completion,
        });
        t.update_theme(0);
        t
    }

    /// Releases the components of the editor.
    pub fn dispose(&self) {
        self.show_preview(false);
        self.component.dispose();
    }

    /// Invokes a function if the text was modified or saved.
    pub fn on_dirty_changed(&self, f: impl Fn() + 'static) {
        self.text_area.add_property_listener(Rc::new(move |_, name, _, _| {
            if name == DIRTY_PROPERTY {
                f();
            }
        }));
    }

    pub fn update_theme(&self, font_size_incr: i32) {
        self.update_font_size(font_size_incr);
        self.error_strip.update_theme();
        if let Some(p) = &*self.preview.borrow() {
            p.update_later();
        }
    }

    pub fn update_font_size(&self, size_incr: i32) {
        let font = create_editor_font(size_incr);
        self.text_area.update_theme(&font);
        self.gutter.update_theme(&font);
    }

    pub fn selected(self: &Rc<Self>) {
        if FIND_REPLACE_VISIBLE.get() {
            self.show_find_replace_bar(false);
        } else {
            self.hide_find_replace_bar();
        }
    }

    pub fn window_activated(&self) {
        if let Some(p) = &*self.preview.borrow() {
            p.this.repaint();
        }
    }

    pub fn request_focus(&self) {
        self.text_area.request_focus();
    }

    pub fn init_base_property_provider(&self, manager: &PropertiesBaseManager) {
        let support = self.text_area.support();
        support.set_base_property_provider(manager.create(&self.file(), support));
    }

    pub fn file(&self) -> PathBuf {
        self.file.borrow().clone()
    }

    pub fn load(&self, file: &Path) -> io::Result<()> {
        *self.file.borrow_mut() = file.to_path_buf();
        self.text_area.load(file)
    }

    /// Loads the file again if it was changed. `on_removed` is invoked if the file was deleted (maybe later if the user is asked).
    pub fn reload_if_necessary(self: &Rc<Self>, on_removed: impl FnOnce() + 'static) {
        if self.asking.get() {
            return;
        }
        let name = self.text_area.file_name();
        if !self.file().is_file() {
            if !self.is_dirty() {
                return on_removed();
            }
            self.asking.set(true);
            let t = self.clone();
            option_pane::show_option_dialog(
                Some(self.component),
                format!("The file '{name}' has been deleted. Replace the editor contents with these changes?"),
                &self.window_title(),
                QUESTION_MESSAGE,
                vec!["Save".into(), "Close".into()],
                Some(0),
                move |v| {
                    t.asking.set(false);
                    if v == YES_OPTION {
                        t.save_if_dirty();
                    } else {
                        on_removed();
                    }
                },
            );
            return;
        }

        if self.text_area.is_modified_outside_editor() {
            if !self.is_dirty() {
                return self.reload();
            }
            self.asking.set(true);
            let t = self.clone();
            option_pane::show_confirm_dialog(
                Some(self.component),
                format!("The file '{name}' has been changed. Replace the editor contents with these changes?"),
                Some(&self.window_title()),
                YES_NO_OPTION,
                QUESTION_MESSAGE,
                move |v| {
                    t.asking.set(false);
                    if v == YES_OPTION {
                        t.reload();
                    } else {
                        t.text_area.sync_last_save_or_load_time();
                    }
                },
            );
        }
    }

    fn reload(self: &Rc<Self>) {
        let (start, end) = (self.text_area.selection_start(), self.text_area.selection_end());
        if let Err(e) = self.text_area.reload() {
            return self.show_warning("reload", &e);
        }
        self.text_area.select(start, end);
        if let Some(b) = self.find_replace_bar.borrow().as_ref().filter(|b| b.this.is_visible()) {
            b.mark_all();
        }
    }

    fn show_warning(self: &Rc<Self>, action: &str, e: &io::Error) {
        let message = format!("Failed to {action} '{}'\n\nReason: {e}", self.text_area.file_name());
        // showing the dialog deactivates the window, which saves all files
        self.asking.set(true);
        let t = self.clone();
        let pane = Component::option_pane(message, WARNING_MESSAGE, DEFAULT_OPTION);
        option_pane::show_dialog(pane, Some(self.component), &self.window_title(), move |_, _| t.asking.set(false));
    }

    /// Returns `false` if saving has failed.
    pub fn save_if_dirty(self: &Rc<Self>) -> bool {
        // do not overwrite the file as long as the user is asked
        if self.is_dirty() && !self.asking.get() {
            if let Err(e) = self.text_area.save() {
                self.show_warning("save", &e);
                return false;
            }
        }
        true
    }

    pub fn is_dirty(&self) -> bool {
        self.text_area.is_dirty()
    }

    fn window_title(&self) -> String {
        self.component.window().and_then(|w| w.prop_str("title")).unwrap_or_default()
    }

    pub fn show_find_replace_bar(self: &Rc<Self>, find_editor_selection: bool) {
        if self.find_replace_bar.borrow().is_none() {
            let b = FlatFindReplaceBar::new(&self.text_area);
            let t = self.text_area.component();
            b.on_closed(move || {
                FIND_REPLACE_VISIBLE.set(false);
                t.request_focus();
            });
            self.editor_panel.add_to(b.this, SOUTH);
            self.editor_panel.revalidate();
            *self.find_replace_bar.borrow_mut() = Some(b);
        }
        let bar = self.find_replace_bar.borrow().clone().unwrap();

        FIND_REPLACE_VISIBLE.set(true);
        let context = FIND_REPLACE_CONTEXT.with(|c| c.borrow_mut().get_or_insert_with(|| bar.search_context()).clone());
        bar.set_search_context(context);

        bar.this.set_visible(true);
        bar.activate(find_editor_selection);
    }

    pub fn hide_find_replace_bar(&self) {
        if let Some(b) = self.find_replace_bar.borrow().as_ref().filter(|b| b.this.is_visible()) {
            b.hide();
        }
    }

    pub fn show_preview(&self, show: bool) {
        let mut preview = self.preview.borrow_mut();
        if show == preview.is_some() {
            return;
        }
        if show {
            let p = FlatThemePreview::new(&self.text_area);
            self.component.add_to(p.this, EAST);
            *preview = Some(p);
        } else if let Some(p) = preview.take() {
            self.component.remove(p.this);
            p.dispose();
        }
        self.component.revalidate();
        self.component.repaint();
    }

    pub fn show_color_function_preview(&self, show: bool) {
        if let Some(p) = &*self.preview.borrow() {
            p.show_color_function_preview(show);
        }
    }

    pub fn perform_text_area_action(&self, action: &str) {
        self.text_area.perform_action(action);
    }
}
