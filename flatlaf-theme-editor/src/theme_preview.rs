//! Preview of the edited theme (port of `FlatThemePreview`).

use std::cell::{Cell, RefCell};

use flatlaf::defaults::loader::KEY_VARIABLES;
use flatlaf::defaults::value::LazyValue;
use flatlaf::ui::timer::Timer;

use crate::color_function_preview::FlatColorFunctionPreview;
use crate::prefs;
use crate::prelude::*;
use crate::properties_base_manager::defined_core_keys;
use crate::properties_support::PropertiesSupport;
use crate::syntax_text_area::FlatSyntaxTextArea;
use crate::theme_preview_all::FlatThemePreviewAll;
use crate::theme_preview_buttons::FlatThemePreviewButtons;
use crate::theme_preview_fonts::FlatThemePreviewFonts;
use crate::theme_preview_switches::FlatThemePreviewSwitches;

const KEY_SELECTED_TAB: &str = "preview.selectedTab";

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub center_panel: Component,
    pub tabbed_pane: Component,
    pub preview_separator: Component,
    pub preview_label: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let center_panel = Component::panel(BorderLayout::new(0, 0));
        let tabbed_pane = *FlatTabbedPane::new();
        let preview_separator = Component::separator(HORIZONTAL);
        let preview_label = Component::label("");
        this.set_layout(Some(BorderLayout::new(0, 0)));
        center_panel.set_layout(Some(BorderLayout::new(0, 0)));
        tabbed_pane.put_client_property(TABBED_PANE_LEADING_COMPONENT, Value::Object(Rc::new(preview_label)));
        tabbed_pane.put_client_property(TABBED_PANE_TAB_AREA_ALIGNMENT, TABBED_PANE_ALIGN_TRAILING);
        tabbed_pane.set_tab_layout_policy(SCROLL_TAB_LAYOUT);
        center_panel.add_to(tabbed_pane, BORDER_CENTER);
        this.add_to(center_panel, BORDER_CENTER);
        preview_separator.set_orientation(VERTICAL);
        this.add_to(preview_separator, WEST);
        preview_label.set_text(" Preview ");
        preview_label.put_client_property(STYLE_CLASS, "h2");
        Form {
            this,
            center_panel,
            tabbed_pane,
            preview_separator,
            preview_label,
        }
    }
}

pub struct FlatThemePreview {
    form: Form,
    defaults: Rc<PreviewDefaults>,
    all_tab: Rc<FlatThemePreviewAll>,
    buttons_tab: Rc<FlatThemePreviewButtons>,
    switches_tab: Rc<FlatThemePreviewSwitches>,
    color_function_preview: Rc<FlatColorFunctionPreview>,
    timer: Timer,
    updating: Cell<bool>,
}

impl Deref for FlatThemePreview {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

/// UI defaults of the edited theme.
pub struct PreviewDefaults {
    support: Rc<PropertiesSupport>,
    level: Cell<usize>,
    lazy_values: RefCell<Vec<(LazyValue, Value)>>,
    in_get_default_font: Cell<bool>,
    in_get_variables: Cell<bool>,
}

impl PreviewDefaults {
    pub fn new(support: Rc<PropertiesSupport>) -> Rc<PreviewDefaults> {
        Rc::new(PreviewDefaults {
            support,
            level: Cell::new(0),
            lazy_values: RefCell::default(),
            in_get_default_font: Cell::new(false),
            in_get_variables: Cell::new(false),
        })
    }

    /// Runs a function that uses the UI defaults of the edited theme.
    pub fn run(self: &Rc<Self>, f: &mut dyn FnMut()) {
        self.level.set(self.level.get() + 1);
        if self.level.get() == 1 {
            let t = self.clone();
            ui_manager::run_with_ui_defaults_getter(move |key| t.get(key), f);
        } else {
            f();
        }
        self.level.set(self.level.get() - 1);
    }

    /// Removes cached values.
    fn clear(&self) {
        self.lazy_values.borrow_mut().clear();
    }

    fn get(&self, key: &str) -> Option<Value> {
        // avoid endless recursion because "defaultFont" is an active value that itself uses "defaultFont" to get the base font
        if self.in_get_default_font.get() {
            return None;
        }

        // ignore custom UI delegates because those are not available in the theme editor
        if key.ends_with("UI") {
            return None;
        }

        // variables are used in styles
        if key == KEY_VARIABLES {
            return self.variables();
        }

        let is_default_font = key == "defaultFont";
        self.in_get_default_font.set(is_default_font);
        let value = match self.support.parsed_property(key) {
            Some(Value::Lazy(v)) => Some(self.lazy_value(&v)),
            Some(Value::Active(v)) => Some(ui_manager::create_active_value(&v)),
            v => v,
        };
        self.in_get_default_font.set(false);

        match value {
            // never use a value that is not a font for "defaultFont" (e.g. a color for "defaultFont = #fff")
            v if is_default_font => v.filter(|v| v.as_font().is_some()),

            // If a property is defined in a core theme, but not in the edited theme (or if it is explicitly set to null),
            // then force the value to null. Otherwise the value of the current look and feel would be used.
            // E.g. FlatLightLaf defines Button.focusedBackground, but FlatDarkLaf does not.
            None | Some(Value::Null) => defined_core_keys().contains(key).then_some(Value::Null),
            v => v,
        }
    }

    fn lazy_value(&self, v: &LazyValue) -> Value {
        if let Some((_, value)) = self.lazy_values.borrow().iter().find(|(k, _)| k == v) {
            return value.clone();
        }
        let value = ui_manager::create_lazy_value(v);
        self.lazy_values.borrow_mut().push((v.clone(), value.clone()));
        value
    }

    fn variables(&self) -> Option<Value> {
        if self.in_get_variables.replace(true) {
            return None;
        }
        let mut variables = match ui_manager::get(KEY_VARIABLES) {
            Value::StrMap(m) => (*m).clone(),
            _ => Default::default(),
        };
        self.in_get_variables.set(false);
        for key in self.support.all_keys().iter().filter(|k| k.starts_with('@')) {
            if let Some(v) = self.support.property(key) {
                variables.insert(key.clone(), v);
            }
        }
        Some(Value::StrMap(Rc::new(variables)))
    }
}

impl FlatThemePreview {
    pub fn new(text_area: &FlatSyntaxTextArea) -> Rc<FlatThemePreview> {
        let form = Form::new(Component::panel(BorderLayout::new(0, 0)));
        let defaults = PreviewDefaults::new(text_area.support().clone());

        // add tabs
        let all_tab = FlatThemePreviewAll::new(&defaults);
        let buttons_tab = FlatThemePreviewButtons::new();
        let switches_tab = FlatThemePreviewSwitches::new();
        let fonts_tab = FlatThemePreviewFonts::new();
        for (title, c) in [("All", all_tab.this), ("Buttons", buttons_tab.this), ("Switches", switches_tab.this), ("Fonts", fonts_tab.this)] {
            form.tabbed_pane.add_tab(title, create_preview_tab(c, &defaults));
        }

        let t = Rc::new(FlatThemePreview {
            form,
            defaults,
            all_tab,
            buttons_tab,
            switches_tab,
            color_function_preview: FlatColorFunctionPreview::new(text_area),
            timer: Timer::new(),
            updating: Cell::new(false),
        });
        t.select_recent_tab();
        let t2 = Rc::downgrade(&t);
        t.tabbed_pane.on_change(move |_| {
            if let Some(t) = t2.upgrade() {
                t.selected_tab_changed();
            }
        });

        // listen to changes in text area to automatically update preview
        let t2 = Rc::downgrade(&t);
        text_area.on_text_change(move |_| {
            if let Some(t) = t2.upgrade() {
                let t2 = t2.clone();
                t.timer.start(300, None, move || {
                    if let Some(t) = t2.upgrade() {
                        t.update();
                    }
                });
            }
        });
        t.update_later();
        t
    }

    fn select_recent_tab(&self) {
        let selected = prefs::state().get_int(KEY_SELECTED_TAB, -1);
        if selected >= 0 && (selected as usize) < self.tabbed_pane.tab_count() {
            self.tabbed_pane.set_selected_tab(Some(selected as usize));
            self.defaults.run(&mut || match selected {
                0 => self.all_tab.activated(),
                1 => self.buttons_tab.activated(),
                2 => self.switches_tab.activated(),
                _ => {}
            });
        }
    }

    fn selected_tab_changed(&self) {
        self.update();
        prefs::state().put_int(KEY_SELECTED_TAB, self.tabbed_pane.selected_tab().map_or(-1, |i| i as i32));
    }

    /// Invoked if the preview was made visible.
    pub fn shown(self: &Rc<Self>) {
        self.select_recent_tab();
        self.update_later();
    }

    pub fn show_color_function_preview(&self, show: bool) {
        let p = self.color_function_preview.this;
        if show == (p.parent() == Some(self.center_panel)) {
            return;
        }
        if show {
            self.center_panel.add_to(p, SOUTH);
            self.color_function_preview.update_later();
        } else {
            self.center_panel.remove(p);
        }
        self.this.revalidate();
        self.this.repaint();
    }

    pub fn update_later(self: &Rc<Self>) {
        let t = Rc::downgrade(self);
        invoke_later(move || {
            if let Some(t) = t.upgrade() {
                t.update();
            }
        });
    }

    fn update(&self) {
        if !self.this.is_alive() || !self.this.is_showing() || self.updating.replace(true) {
            return;
        }
        self.defaults.clear();
        self.defaults.run(&mut || {
            if let Some(c) = self.tabbed_pane.selected_component().and_then(|c| c.view()) {
                c.update_component_tree_ui();
                c.revalidate();
                c.repaint();
            }
        });
        self.updating.set(false);
    }

    /// Releases components that are not visible.
    pub fn dispose(&self) {
        self.timer.stop();
        self.color_function_preview.this.dispose();
        self.this.dispose();
    }
}

/// Creates a scroll pane whose contents use the UI defaults of the edited theme.
fn create_preview_tab(c: Component, defaults: &Rc<PreviewDefaults>) -> Component {
    let panel = Component::panel(BorderLayout::new(0, 0));
    let defaults = defaults.clone();
    panel.set_scope(move |f| defaults.run(f));
    panel.add_to(c, BORDER_CENTER);

    let scroll_pane = Component::scroll_pane(panel);
    scroll_pane.set_prop("horizontalScrollBarPolicy", flatlaf::swing::scroll::NEVER);
    scroll_pane.set_border(empty_border());
    for b in [scroll_pane.vertical_scroll_bar(), scroll_pane.horizontal_scroll_bar()].into_iter().flatten() {
        b.set_prop("unitIncrement", 20);
    }
    scroll_pane
}
