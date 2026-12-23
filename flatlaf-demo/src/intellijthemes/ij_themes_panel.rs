use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::SystemTime;

use flatlaf::laf::themes::*;
use flatlaf::laf;
use flatlaf::swing::list::{cell_bounds, configure_default_renderer};
use flatlaf::swing::selection::SelectionMode;
use flatlaf::ui::border::CompoundBorder;
use flatlaf::ui::flat::list::paint_cell_selection;
use flatlaf::util::logging;
use flatlaf::Rectangle;
use flatlaf_extras::{animated_laf_change, desktop};

use super::{IJThemeInfo, IJThemesManager, ListCellTitledBorder};
use crate::demo_prefs;
use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub tool_bar: Component,
    pub plugin_button: Component,
    pub source_code_button: Component,
    pub filter_combo_box: Component,
    pub themes_scroll_pane: Component,
    pub themes_list: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let themes_label = Component::label("");
        let tool_bar = Component::tool_bar(HORIZONTAL);
        let plugin_button = Component::button("");
        let source_code_button = Component::button("");
        let filter_combo_box = Component::combo_box([] as [&str; 0]);
        let themes_scroll_pane = Component::new(Kind::ScrollPane);
        let themes_list = Component::list([] as [&str; 0]);
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[grow,fill]",
            "[]3[grow,fill]",
        )));
        themes_label.set_text("Themes:");
        this.add_to(themes_label, "cell 0 0");
        tool_bar.set_floatable(false);
        plugin_button.set_tooltip_text(Some("Opens the IntelliJ plugin page of selected IntelliJ theme in the browser."));
        plugin_button.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/plugin.svg"));
        tool_bar.add(plugin_button);
        source_code_button.set_tooltip_text(Some("Opens the source code repository of selected IntelliJ theme in the browser."));
        source_code_button.set_icon(svg_icon("com/formdev/flatlaf/demo/icons/github.svg"));
        tool_bar.add(source_code_button);
        this.add_to(tool_bar, "cell 0 0,alignx right,growx 0");
        filter_combo_box.set_combo_items(strings(&["all", "light", "dark"]));
        filter_combo_box.put_client_property(MINIMUM_WIDTH, 0);
        filter_combo_box.set_focusable(false);
        this.add_to(filter_combo_box, "cell 0 0,alignx right,growx 0");
        themes_list.set_selection_mode(SelectionMode::Single);
        themes_scroll_pane.set_viewport_view(Some(themes_list));
        this.add_to(themes_scroll_pane, "cell 0 1");
        Form {
            this,
            tool_bar,
            plugin_button,
            source_code_button,
            filter_combo_box,
            themes_scroll_pane,
            themes_list,
        }
    }
}

pub struct IJThemesPanel {
    form: Form,
    themes_manager: RefCell<IJThemesManager>,
    themes: RefCell<Vec<Rc<IJThemeInfo>>>,
    categories: Rc<RefCell<HashMap<usize, String>>>,
    is_adjusting_themes_list: Cell<bool>,
    last_laf_change_time: Cell<SystemTime>,
}

impl Deref for IJThemesPanel {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl IJThemesPanel {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [plugin_button] => browse_plugin);
        connect!(self, on_action, [source_code_button] => browse_source_code);
        connect!(self, on_action, [filter_combo_box] => filter_changed);
    }
}

impl IJThemesPanel {
    pub fn new() -> Rc<IJThemesPanel> {
        let t = Rc::new(IJThemesPanel {
            form: Form::new(Component::panel(FlowLayout::centered())),
            themes_manager: RefCell::default(),
            themes: RefCell::default(),
            categories: Rc::default(),
            is_adjusting_themes_list: Cell::new(false),
            last_laf_change_time: Cell::new(SystemTime::now()),
        });
        t.connect();
        connect!(t, on_selection, [themes_list] => themes_list_value_changed);
        t.plugin_button.set_enabled(false);
        t.source_code_button.set_enabled(false);
        t.init_renderer();
        t.update_themes_list();
        t.select_current_look_and_feel();

        let weak = Rc::downgrade(&t);
        on_ui_manager_change(t.this, move |name| {
            let weak = weak.clone();
            if name == "lookAndFeel" {
                invoke_later(move || {
                    if let Some(t) = weak.upgrade().filter(|t| t.this.is_alive()) {
                        t.select_current_look_and_feel();
                        t.last_laf_change_time.set(SystemTime::now());
                    }
                });
            }
        });
        t
    }

    /// Reloads the list or the current theme if files have changed while another application was active.
    pub fn install_window_listener(self: &Rc<Self>, w: Component) {
        let weak = Rc::downgrade(self);
        w.add_property_listener(Rc::new(move |_, name, _, active| {
            if name == "active" && active.as_bool() == Some(true) {
                if let Some(t) = weak.upgrade() {
                    t.window_activated();
                }
            }
        }));
    }

    fn init_renderer(&self) {
        let renderer = Component::label("");
        self.this.on_dispose(move || renderer.dispose());

        // paints selection below the title
        let state = Rc::new(Cell::new((0, false, 0)));
        let list = self.themes_list;
        let s = state.clone();
        renderer.set_painter(move |g, c| {
            let (index, selected, title_height) = s.get();
            if title_height > 0 && selected {
                if let Some(b) = c.background() {
                    g.set_color(b);
                }
                paint_cell_selection(list, g, index, Rectangle::new(0, title_height, c.width(), c.height() - title_height));
            }
            c.paint_ui(g);
        });

        let categories = self.categories.clone();
        list.set_list_renderer(Some(Rc::new(move |list, value, st| {
            let Some(info) = value.as_object::<IJThemeInfo>() else {
                configure_default_renderer(renderer, list, value, st);
                return renderer;
            };
            let name = info.name.split_once('/').map_or(info.name.as_str(), |(_, n)| n.trim());
            configure_default_renderer(renderer, list, &Value::str(name), st);
            renderer.set_tooltip_text(Some(&info.tooltip()));
            let mut title_height = 0;
            if let Some(title) = categories.borrow().get(&st.index) {
                let titled_border: Rc<dyn Border> = Rc::new(ListCellTitledBorder::new(list, title));
                title_height = titled_border.border_insets(renderer).top;
                renderer.set_border(Some(Rc::new(CompoundBorder::new(Some(titled_border), renderer.border()))));
            }
            state.set((st.index, st.selected, title_height));
            renderer.set_opaque(!(title_height > 0 && st.selected));
            renderer
        })));
    }

    fn update_themes_list(&self) {
        let filter = flatlaf::swing::combo::selected_index(self.filter_combo_box);
        let show = |t: &IJThemeInfo| match filter {
            Some(1) => !t.dark,
            Some(2) => t.dark,
            _ => true,
        };
        let old_sel = self.selected_theme();

        // load theme infos and sort them
        let mut m = self.themes_manager.borrow_mut();
        m.load_bundled_themes();
        m.load_themes_from_directory();

        // remember positions of the titles (the last one wins if a category is empty)
        let mut themes: Vec<Rc<IJThemeInfo>> = Vec::new();
        let mut categories = HashMap::new();
        categories.insert(themes.len(), "Core Themes".to_string());
        let core = [
            ("FlatLaf Light", false, FlatLightLaf::CLASS_NAME),
            ("FlatLaf Dark", true, FlatDarkLaf::CLASS_NAME),
            ("FlatLaf IntelliJ", false, FlatIntelliJLaf::CLASS_NAME),
            ("FlatLaf Darcula", true, FlatDarculaLaf::CLASS_NAME),
            ("FlatLaf macOS Light", false, FlatMacLightLaf::CLASS_NAME),
            ("FlatLaf macOS Dark", true, FlatMacDarkLaf::CLASS_NAME),
        ];
        themes.extend(core.iter().map(|&(name, dark, class_name)| Rc::new(IJThemeInfo::core(name, dark, class_name))).filter(|t| show(t)));
        categories.insert(themes.len(), "Current Directory".to_string());
        themes.extend(m.more_themes.iter().cloned());
        categories.insert(themes.len(), "IntelliJ Themes".to_string());
        themes.extend(m.bundled_themes.iter().filter(|t| show(t) && !t.name.contains('/')).cloned());
        let mut last_category = "";
        for t in m.bundled_themes.iter().filter(|t| show(t)) {
            let Some((category, _)) = t.name.split_once('/') else { continue };
            let category = category.trim();
            if category != last_category {
                last_category = category;
                categories.insert(themes.len(), category.to_string());
            }
            themes.push(t.clone());
        }
        drop(m);
        *self.categories.borrow_mut() = categories;
        *self.themes.borrow_mut() = themes.clone();

        // fill themes list
        let list = self.themes_list;
        list.set_list_items(themes.iter().map(|t| Value::Object(t.clone())).collect());

        // restore selection
        if let Some(old) = old_sel {
            let i = themes.iter().position(|t| t.name == old.name && t.theme_file == old.theme_file && t.laf_class_name == old.laf_class_name);
            // select first theme if none selected
            list.set_selected_index(Some(i.unwrap_or(0)));
        }
        if let Some(b) = list.selected_index().and_then(|i| cell_bounds(list, i)) {
            flatlaf::swing::scroll::scroll_rect_to_visible(list, b);
        }
    }

    pub fn select_previous_theme(&self) {
        if let Some(i) = self.themes_list.selected_index().filter(|&i| i > 0) {
            self.select_theme(i - 1);
        }
    }
    pub fn select_next_theme(&self) {
        let i = self.themes_list.selected_index().map_or(0, |i| i + 1);
        if i < self.themes_list.list_len() {
            self.select_theme(i);
        }
    }
    fn select_theme(&self, i: usize) {
        self.themes_list.set_selected_index(Some(i));
        self.themes_list.ensure_index_is_visible(i);
    }

    pub fn selected_theme(&self) -> Option<Rc<IJThemeInfo>> {
        self.themes_list.selected_index().and_then(|i| self.themes.borrow().get(i).cloned())
    }

    fn themes_list_value_changed(self: &Rc<Self>) {
        let theme = self.selected_theme();
        self.plugin_button.set_enabled(theme.as_ref().is_some_and(|t| t.plugin_url.is_some()));
        self.source_code_button.set_enabled(theme.as_ref().is_some_and(|t| t.source_code_path.is_some()));
        if self.is_adjusting_themes_list.get() {
            return;
        }
        let Some(theme) = theme else { return };
        let this = self.clone();
        invoke_later(move || {
            if this.this.is_alive() {
                this.set_theme(&theme, false);
            }
        });
    }

    fn set_theme(&self, info: &IJThemeInfo, reload: bool) {
        // change look and feel
        let result = if let Some(class_name) = &info.laf_class_name {
            if !reload && ui_manager::look_and_feel().is_some_and(|l| l.class_name() == *class_name) {
                return;
            }
            if !reload {
                animated_laf_change::show_snapshot();
            }
            demo_prefs::set_look_and_feel(class_name).map_err(|e| (format!("Failed to create '{class_name}'."), e))
        } else if let Some(file) = &info.theme_file {
            if !reload {
                animated_laf_change::show_snapshot();
            }
            demo_prefs::load_theme_file(file).map_err(|e| (format!("Failed to load '{}'.", file.display()), e)).map(|laf| {
                demo_prefs::state().put(demo_prefs::KEY_LAF_THEME_FILE, &file.to_string_lossy());
                laf::setup(Rc::new(laf));
            })
        } else {
            option_pane::show_message_dialog(self.this.window(), format!("Missing lafClassName for '{}'", info.name), Some("FlatLaf"), INFORMATION_MESSAGE);
            return;
        };
        if let Err((message, e)) = &result {
            logging::severe(&format!("{message} {e}"));
        }

        // update all components
        laf::update_ui();
        if !reload {
            animated_laf_change::hide_snapshot_with_animation();
        }
        if let Err((message, e)) = result {
            self.show_information_dialog(&message, &e);
        }
    }

    fn browse_plugin(&self) {
        if let Some(url) = self.selected_theme().and_then(|t| t.plugin_url.clone()) {
            self.browse(&url);
        }
    }
    fn browse_source_code(&self) {
        let Some(t) = self.selected_theme() else { return };
        let Some(url) = &t.source_code_url else { return };
        match &t.source_code_path {
            Some(path) => self.browse(&format!("{url}/{path}")),
            None => self.browse(url),
        }
    }
    fn browse(&self, url: &str) {
        let url = url.replace(' ', "%20");
        if let Err(e) = desktop::browse(&url) {
            self.show_information_dialog(&format!("Failed to browse '{url}'."), &e.to_string());
        }
    }
    fn show_information_dialog(&self, message: &str, e: &str) {
        option_pane::show_message_dialog(self.this.window(), format!("{message}\n\n{e}"), Some("FlatLaf"), INFORMATION_MESSAGE);
    }

    fn window_activated(&self) {
        // refresh themes list on window activation
        if self.themes_manager.borrow().have_themes_from_directory_changed() {
            self.update_themes_list();
            return;
        }
        // reload the current theme if its file was modified
        let Some(theme) = self.selected_theme() else { return };
        let modified = theme.theme_file.as_ref().and_then(|f| f.metadata().ok()).and_then(|m| m.modified().ok());
        if modified.is_some_and(|m| m > self.last_laf_change_time.get()) {
            self.set_theme(&theme, true);
        }
    }

    fn select_current_look_and_feel(&self) {
        let Some(class_name) = ui_manager::look_and_feel().map(|l| l.class_name()) else { return };
        let i = if class_name == demo_prefs::PROPERTIES_LAF || class_name == demo_prefs::THEME_LAF {
            let Some(file) = demo_prefs::state().get(demo_prefs::KEY_LAF_THEME_FILE).map(PathBuf::from) else { return };
            self.themes.borrow().iter().position(|t| t.theme_file.as_ref() == Some(&file))
        } else {
            self.themes.borrow().iter().position(|t| t.laf_class_name.as_deref() == Some(&class_name))
        };
        self.is_adjusting_themes_list.set(true);
        if i != self.themes_list.selected_index() {
            self.themes_list.set_selected_index(i);
        }
        self.is_adjusting_themes_list.set(false);
    }

    fn filter_changed(&self) {
        self.update_themes_list();
    }
}
