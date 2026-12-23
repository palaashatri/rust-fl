//! Frame that is used by all test windows (port of `FlatTestFrame`).

use super::prelude::*;
use flatlaf::laf::system_properties::{self, UI_SCALE};
use flatlaf::laf::themes::*;
use flatlaf::laf::FlatLaf;
use flatlaf::swing::button;
use flatlaf::util::font;
use flatlaf_demo::demo_prefs;
use flatlaf_demo::intellijthemes::IJThemesPanel;
use flatlaf_demo::look_and_feels_combo_box::LookAndFeelsComboBox;
use flatlaf_extras::components::State;
use flatlaf_extras::inspector::FlatInspector;
use flatlaf_extras::ui_defaults_inspector;

use crate::test_laf::FlatTestLaf;

#[derive(Clone)]
pub struct Form {
    pub this: Component,
    pub dialog_pane: Component,
    pub content_panel: Component,
    pub button_bar: Component,
    pub look_and_feel_combo_box: LookAndFeelsComboBox,
    pub scale_factor_combo_box: Component,
    pub font_size_spinner: Component,
    pub right_to_left_check_box: Component,
    pub enabled_check_box: Component,
    pub inspect_check_box: Component,
    pub ui_defaults_inspector_check_box: Component,
    pub explicit_colors_check_box: Component,
    pub background_check_box: Component,
    pub opaque_tri_state_check_box: FlatTriStateCheckBox,
    pub close_button: Component,
    pub themes_panel: Rc<IJThemesPanel>,
}

impl Form {
    fn new(this: Component) -> Form {
        let dialog_pane = Component::panel(FlowLayout::centered());
        let content_panel = Component::panel(FlowLayout::centered());
        let button_bar = Component::panel(FlowLayout::centered());
        let look_and_feel_combo_box = LookAndFeelsComboBox::new();
        let scale_factor_combo_box = Component::combo_box([] as [&str; 0]);
        let font_size_spinner = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let right_to_left_check_box = Component::check_box("");
        let enabled_check_box = Component::check_box("");
        let inspect_check_box = Component::check_box("");
        let ui_defaults_inspector_check_box = Component::check_box("");
        let explicit_colors_check_box = Component::check_box("");
        let background_check_box = Component::check_box("");
        let opaque_tri_state_check_box = FlatTriStateCheckBox::new("");
        let close_button = Component::button("");
        let themes_panel = IJThemesPanel::new();
        let content_pane = window::content_pane(this);
        content_pane.set_layout(Some(BorderLayout::new(0, 0)));
        dialog_pane.set_layout(Some(BorderLayout::new(0, 0)));
        content_panel.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[grow,fill]",
            "[grow,fill]",
        )));
        dialog_pane.add_to(content_panel, BORDER_CENTER);
        button_bar.set_layout(Some(MigLayout::new(
            "insets dialog",
            "[fill][fill][fill][fill][fill][fill][fill][fill][fill][fill][fill][grow,fill][button,fill]",
            "",
        )));
        look_and_feel_combo_box.set_prop("maximumRowCount", 20);
        button_bar.add_to(*look_and_feel_combo_box, "cell 0 0");
        scale_factor_combo_box.set_combo_items(strings(&["default", "1", "1.25", "1.5", "1.75", "2", "2.25", "2.5", "3", "3.5", "4", "5", "6"]));
        scale_factor_combo_box.set_prop("maximumRowCount", 20);
        button_bar.add_to(scale_factor_combo_box, "cell 1 0");
        font_size_spinner.put_client_property(MINIMUM_WIDTH, 50);
        font_size_spinner.set_spinner_model(Rc::new(SpinnerNumberModel::int(0, Some(0), None, 1)));
        button_bar.add_to(font_size_spinner, "cell 2 0");
        right_to_left_check_box.set_text("right-to-left");
        right_to_left_check_box.set_mnemonic('R');
        button_bar.add_to(right_to_left_check_box, "cell 3 0");
        enabled_check_box.set_text("enabled");
        enabled_check_box.set_mnemonic('E');
        enabled_check_box.set_selected(true);
        button_bar.add_to(enabled_check_box, "cell 4 0");
        inspect_check_box.set_text("inspect");
        inspect_check_box.set_mnemonic('I');
        button_bar.add_to(inspect_check_box, "cell 5 0");
        ui_defaults_inspector_check_box.set_text("UI defaults");
        ui_defaults_inspector_check_box.set_mnemonic('U');
        button_bar.add_to(ui_defaults_inspector_check_box, "cell 6 0");
        explicit_colors_check_box.set_text("explicit colors");
        explicit_colors_check_box.set_mnemonic('X');
        button_bar.add_to(explicit_colors_check_box, "cell 7 0");
        background_check_box.set_text("background");
        background_check_box.set_mnemonic('B');
        button_bar.add_to(background_check_box, "cell 8 0");
        opaque_tri_state_check_box.set_text("opaque");
        opaque_tri_state_check_box.set_mnemonic('O');
        button_bar.add_to(*opaque_tri_state_check_box, "cell 9 0");
        close_button.set_text("Close");
        button_bar.add_to(close_button, "cell 12 0");
        dialog_pane.add_to(button_bar, SOUTH);
        dialog_pane.add_to(themes_panel.this, EAST);
        content_pane.add_to(dialog_pane, BORDER_CENTER);
        Form {
            this,
            dialog_pane,
            content_panel,
            button_bar,
            look_and_feel_combo_box,
            scale_factor_combo_box,
            font_size_spinner,
            right_to_left_check_box,
            enabled_check_box,
            inspect_check_box,
            ui_defaults_inspector_check_box,
            explicit_colors_check_box,
            background_check_box,
            opaque_tri_state_check_box,
            close_button,
            themes_panel,
        }
    }
}

pub struct FlatTestFrame {
    form: Form,
    title: String,
    content: Cell<Component>,
    content_factory: RefCell<Option<Rc<dyn Fn() -> Component>>>,
    inspector: RefCell<Option<FlatInspector>>,
    /// Whether `applyComponentOrientation()` is used, which also changes children of components.,
    pub use_apply_component_orientation: Cell<bool>,
    pub apply_component_orientation_to_frame: Cell<bool>,
}

impl Deref for FlatTestFrame {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatTestFrame {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [look_and_feel_combo_box] => look_and_feel_changed);
        connect!(self, on_action, [scale_factor_combo_box] => scale_factor_changed);
        connect!(self, on_change, [font_size_spinner] => font_size_changed);
        connect!(self, on_action, [right_to_left_check_box] => right_to_left_changed);
        connect!(self, on_action, [enabled_check_box] => enabled_changed);
        connect!(self, on_action, [inspect_check_box] => inspect_changed);
        connect!(self, on_action, [ui_defaults_inspector_check_box] => ui_defaults_inspector_changed);
        connect!(self, on_action, [explicit_colors_check_box] => explicit_colors_changed);
        connect!(self, on_action, [background_check_box] => background_changed);
        connect!(self, on_action, [opaque_tri_state_check_box] => opaque_changed);
    }
}

const PREFS_ROOT_PATH: &str = "flatlaf-test";
const KEY_SCALE_FACTOR: &str = "scaleFactor";

pub(super) fn create_laf(class_name: &str) -> Option<FlatLaf> {
    if class_name == FlatTestLaf::CLASS_NAME {
        FlatTestLaf::install_addons();
        return Some(FlatTestLaf::new());
    }
    demo_prefs::create_laf(class_name)
}

/// Creates a new instance of the current look and feel.
fn recreate_laf() -> Option<FlatLaf> {
    let class_name = ui_manager::look_and_feel()?.class_name();
    create_laf(&class_name).or_else(|| {
        let file = demo_prefs::state().get(demo_prefs::KEY_LAF_THEME_FILE)?;
        demo_prefs::load_theme_file(file.as_ref()).ok()
    })
}

/// Must be invoked once before the first test window is shown.
pub fn init(args: &[String]) {
    init_with(PREFS_ROOT_PATH, KEY_SCALE_FACTOR, args);
}

pub(super) fn init_with(prefs_root_path: &str, key_scale_factor: &str, args: &[String]) {
    demo_prefs::init(prefs_root_path);
    demo_prefs::init_system_scale();

    // set scale factor
    if system_properties::get(UI_SCALE).is_none() {
        if let Some(f) = demo_prefs::state().get(key_scale_factor) {
            system_properties::set(UI_SCALE, &f);
        }
    }

    // install inspectors
    flatlaf_extras::inspector::install("ctrl shift alt X");
    ui_defaults_inspector::install("ctrl shift alt Y");

    flatlaf_swingx::install();
    flatlaf_jide_oss::install();
    flatlaf_demo::resources::install();
    super::resources::install();

    // test loading custom defaults
    let files = [
        ("FlatLaf.properties", include_str!("../../resources/customdefaults/FlatLaf.properties")),
        ("FlatLightLaf.properties", include_str!("../../resources/customdefaults/FlatLightLaf.properties")),
        ("FlatDarkLaf.properties", include_str!("../../resources/customdefaults/FlatDarkLaf.properties")),
    ];
    laf::register_custom_defaults_source_map("com.formdev.flatlaf.testing.customdefaults", files.map(|(n, s)| (n.to_string(), s.to_string())).into());

    // set look and feel
    let class_name = args.first().cloned().or_else(|| demo_prefs::state().get(demo_prefs::KEY_LAF_CLASS_NAME));
    if class_name.as_deref() == Some(FlatTestLaf::CLASS_NAME) {
        demo_prefs::setup_laf(&[FlatLightLaf::CLASS_NAME.to_string()]);
        FlatTestLaf::setup();
    } else {
        demo_prefs::setup_laf(args);
    }
}

impl FlatTestFrame {
    pub fn new(title: &str) -> Rc<FlatTestFrame> {
        let form = Form::new(window::frame(title));
        let t = Rc::new(FlatTestFrame {
            content: Cell::new(form.content_panel),
            form,
            title: title.to_string(),
            content_factory: RefCell::default(),
            inspector: RefCell::default(),
            use_apply_component_orientation: Cell::new(false),
            apply_component_orientation_to_frame: Cell::new(false),
        });
        window::set_close_operation(t.this, window::CloseOperation::Dispose);

        // initialize look and feels combo box
        for (i, (name, class_name)) in [
            ("FlatLaf Light (F1)", FlatLightLaf::CLASS_NAME),
            ("FlatLaf Dark (F2)", FlatDarkLaf::CLASS_NAME),
            ("FlatLaf IntelliJ (F3)", FlatIntelliJLaf::CLASS_NAME),
            ("FlatLaf Darcula (F4)", FlatDarculaLaf::CLASS_NAME),
            ("FlatLaf macOS Light (F5)", FlatMacLightLaf::CLASS_NAME),
            ("FlatLaf macOS Dark (F6)", FlatMacDarkLaf::CLASS_NAME),
            ("FlatLaf Test (F8)", FlatTestLaf::CLASS_NAME),
        ]
        .into_iter()
        .enumerate()
        {
            let combo_box = t.look_and_feel_combo_box;
            combo_box.add_look_and_feel(name, class_name);
            // register F1, F2, ... keys to switch to Light, Dark or other LaFs
            let key = format!("F{}", if i == 6 { 8 } else { i + 1 });
            t.register_key(&key, move |_| combo_box.set_selected_look_and_feel(class_name));
        }
        t.look_and_feel_combo_box.select_current_look_and_feel();

        if let Some(f) = system_properties::get(UI_SCALE) {
            t.scale_factor_combo_box.set_selected_item(f.as_str());
        }
        t.update_font_size_spinner();
        t.connect();

        // register Alt+Shift+F1, F2, ... keys to change system scale factor
        demo_prefs::register_system_scale_factors(t.this);

        // register Alt+Shift+S to enable/disable FlatLaf sync
        demo_prefs::init_laf_sync(t.this);

        // register Ctrl+0, Ctrl++ and Ctrl+- to change font size
        t.register_key(&menu_key("0"), |t| _ = t.font_size_spinner.set_spinner_value(0.into()));
        t.register_key(&menu_key("PLUS"), |t| flatlaf::swing::spinner::step(t.font_size_spinner, true));
        t.register_key(&menu_key("MINUS"), |t| flatlaf::swing::spinner::step(t.font_size_spinner, false));

        // register Alt+UP and Alt+DOWN to switch to previous/next theme
        t.register_key("alt UP", |t| t.themes_panel.select_previous_theme());
        t.register_key("alt DOWN", |t| t.themes_panel.select_next_theme());

        // register ESC key to close frame
        t.register_key("ESCAPE", |t| window::request_close(t.this));

        // make the "close" button the default button
        t.set_default_button();
        let w = t.this;
        t.close_button.on_action(move |_| window::request_close(w));
        window::on_closed(w, |_| ui_defaults_inspector::hide());

        let weak = Rc::downgrade(&t);
        t.this.add_property_listener(Rc::new(move |_, name, _, _| {
            // window was opened or moved to another screen
            if name == "active" || name == "scaleFactor" {
                if let Some(t) = weak.upgrade() {
                    t.update_title();
                }
            }
        }));
        let weak = Rc::downgrade(&t);
        on_ui_manager_change(t.this, move |name| {
            let weak = weak.clone();
            if name == "lookAndFeel" {
                invoke_later(move || {
                    let Some(t) = weak.upgrade().filter(|t| t.this.is_alive()) else { return };
                    // update title because user scale factor may change
                    t.update_title();
                    t.update_font_size_spinner();
                    // this is necessary because embedded option panes "steal" the default button
                    t.set_default_button();
                });
            }
        });
        let weak = Rc::downgrade(&t);
        on_scale_change(t.this, move |_, _, _| {
            if let Some(t) = weak.upgrade() {
                t.update_title();
            }
        });
        t
    }

    fn register_key(self: &Rc<Self>, key: &str, f: impl Fn(&Rc<FlatTestFrame>) + 'static) {
        let weak = Rc::downgrade(self);
        register_key(window::content_pane(self.this), key, move || {
            if let Some(t) = weak.upgrade() {
                f(&t);
            }
        });
    }

    fn set_default_button(&self) {
        if let Some(rp) = window::root_pane(self.this) {
            button::set_default_button(rp, Some(self.close_button));
        }
    }

    fn update_title(&self) {
        let system_scale_factor = window::scale_factor(self.this);
        let user_scale_factor = ui_scale::user_scale_factor();
        let mut s = format!("{} (FlatLaf for Rust {}", self.title, env!("CARGO_PKG_VERSION"));
        if system_scale_factor != 1.0 {
            s += &format!(";  system scale factor {system_scale_factor:?}");
        }
        if user_scale_factor != 1.0 {
            s += &format!(";  user scale factor {user_scale_factor:?}");
        }
        if system_scale_factor == 1.0 && user_scale_factor == 1.0 {
            s += "; no scaling";
        }
        s += ")";
        if self.this.prop_str("title").as_ref() != Some(&s) {
            self.this.set_prop("title", s.as_str());
        }
    }

    /// The component that is tested.
    pub fn content(&self) -> Component {
        self.content.get()
    }

    /// Sets the function that creates the component. The function may be invoked again to recreate the component.
    /// The component may have a menu bar in the client property [`FRAME_MENU_BAR`].
    pub fn set_content(&self, factory: impl Fn() -> Component + 'static) {
        self.content.set(factory());
        *self.content_factory.borrow_mut() = Some(Rc::new(factory));
        self.add_content_to_content_panel();
        window::pack(self.this);
    }

    pub fn show(self: &Rc<Self>) {
        window::set_location_relative_to(self.this, None);
        window::show(self.this);
        let (t, b) = (self.clone(), self.close_button);
        // keep this object as long as the window exists
        self.this.on_dispose(move || _ = &t);
        invoke_later(move || b.request_focus());
    }

    fn add_content_to_content_panel(&self) {
        let content = self.content.get();
        let size = content.preferred_size();
        let screen = window::screen_bounds(Some(self.this));

        let menu_bar = content.client_property(FRAME_MENU_BAR).as_object::<Component>().copied();
        if menu_bar.is_some() {
            window::set_menu_bar(self.this, menu_bar);
        }

        // add scroll pane if content is larger than screen
        let too_large = size.width > screen.width || size.height + self.button_bar.preferred_size().height > screen.height;
        if content.kind() != Kind::ScrollPane && too_large && !screen.is_empty() {
            let scroll_pane = Component::scroll_pane(content);
            scroll_pane.set_border(empty_border());
            self.content_panel.add(scroll_pane);
        } else {
            self.content_panel.add(content);
        }
    }

    fn look_and_feel_changed(self: &Rc<Self>) {
        let Some(class_name) = self.look_and_feel_combo_box.selected_look_and_feel() else { return };
        if ui_manager::look_and_feel().is_some_and(|l| l.class_name() == class_name) {
            return;
        }

        // hide popup before updating LaF
        self.look_and_feel_combo_box.set_combo_popup_visible(false);
        self.apply_look_and_feel(move || create_laf(&class_name), false);
    }

    fn apply_look_and_feel(self: &Rc<Self>, laf: impl FnOnce() -> Option<FlatLaf> + 'static, pack: bool) {
        let t = self.clone();
        invoke_later(move || {
            // clear custom default font before switching to other LaF
            let default_font = ui_manager::user_defaults().get_raw("defaultFont").and_then(|v| v.as_font().cloned());
            ui_manager::put("defaultFont", Value::Null);

            // change look and feel
            if let Some(laf) = laf() {
                laf.setup();
            }

            // restore custom default font when switched to other FlatLaf LaF
            if let Some(f) = default_font {
                ui_manager::put("defaultFont", f);
            }

            // update all components
            laf::update_ui();

            let w = t.this;
            if !w.is_alive() {
                return;
            }
            // increase size of frame if necessary
            if pack {
                window::pack(w);
            } else {
                let (size, pref) = (w.size(), w.preferred_size());
                if pref.width > size.width || pref.height > size.height {
                    w.set_size(pref.width.max(size.width), pref.height.max(size.height));
                }
            }

            // limit frame size to screen size
            let screen = window::screen_bounds(Some(w));
            if !screen.is_empty() {
                if w.width() > screen.width || w.height() > screen.height {
                    w.set_size(w.width().min(screen.width), w.height().min(screen.height));
                }
                // move frame to left/top if necessary
                let (x, y) = (screen.x + screen.width - w.width(), screen.y + screen.height - w.height());
                if w.x() > x || w.y() > y {
                    w.set_location(w.x().min(x), w.y().min(y));
                }
            }
            if let Some(i) = &*t.inspector.borrow() {
                i.update();
            }
        });
    }

    fn explicit_colors_changed(self: &Rc<Self>) {
        let t = self.clone();
        invoke_later(move || {
            let explicit = t.explicit_colors_check_box.is_selected();
            let dark = laf::is_laf_dark();
            let color = |c: Color| explicit.then_some(if dark { c.darker() } else { c });
            let (magenta, orange, blue, green) = (color(Color::MAGENTA), color(Color::ORANGE), color(Color::BLUE), color(Color::GREEN));

            update_components_recur(t.content(), &mut |mut c, part| {
                if part == Some("view") || part == Some("tab") || c.kind() == Kind::Slider || c.kind() == Kind::InternalFrame {
                    if c.kind() == Kind::InternalFrame {
                        c = window::content_pane(c);
                    }
                    c.set_foreground(magenta);
                    c.set_background(orange);
                } else {
                    c.set_foreground(blue);
                    c.set_background(green);
                }
            });

            // because colors may depend on state (e.g. disabled text field)
            // it is best to update all UI delegates to get correct result
            if !explicit {
                t.content().update_component_tree_ui();
            }
        });
    }

    fn background_changed(&self) {
        let paint_pattern = self.background_check_box.is_selected();
        for_each_component(self.content_panel, &mut |c| {
            if !is_test_panel(c) {
                return;
            }
            // use red background to see what components paint background with color from parent
            let old_background = c.is_background_set().then(|| c.background()).flatten().filter(|&b| b != Color::RED);
            c.set_background(if paint_pattern { Some(Color::RED) } else { old_background });
            if !paint_pattern && old_background.is_none() {
                c.update_ui();
            }
            c.set_painter(move |g, c| {
                if !paint_pattern {
                    return c.paint_ui(g);
                }
                let (w, h) = (c.width(), c.height());
                if let Some(b) = c.parent().and_then(|p| p.background()).filter(|_| c.is_opaque()) {
                    g.set_color(b);
                    g.fill_rect(0, 0, w, h);
                }
                g.set_color(Color::MAGENTA);
                for y in (0..h).step_by(2) {
                    g.fill_rect(0, y, w, 1);
                }
            });
        });
        self.content_panel.repaint();
    }

    pub fn is_paint_background_pattern(&self) -> bool {
        self.background_check_box.is_selected()
    }

    /// Changes the component orientation (as if the check box is clicked).
    pub fn set_left_to_right(&self, ltr: bool) {
        self.right_to_left_check_box.set_selected(!ltr);
        self.right_to_left_changed();
    }

    fn right_to_left_changed(&self) {
        let ltr = !self.right_to_left_check_box.is_selected();
        if self.apply_component_orientation_to_frame.get() {
            self.this.set_left_to_right_tree(ltr);
        } else if self.use_apply_component_orientation.get() {
            self.content().set_left_to_right_tree(ltr);
        } else {
            update_components_recur(self.content(), &mut |c, _| c.set_left_to_right(ltr));
        }
        self.content_panel.revalidate();
        self.content_panel.repaint();
    }

    fn enabled_changed(&self) {
        let enabled = self.enabled_check_box.is_selected();
        update_components_recur(self.content(), &mut |c, _| c.set_enabled(enabled));
    }

    fn inspect_changed(&self) {
        let inspector = {
            let mut i = self.inspector.borrow_mut();
            if i.is_none() {
                let Some(rp) = window::root_pane(self.this) else { return };
                let new = FlatInspector::new(rp);
                let check_box = self.inspect_check_box;
                new.on_enabled(move |enabled| check_box.set_selected(enabled));
                *i = Some(new);
            }
            i.clone()
        };
        if let Some(i) = inspector {
            i.set_enabled(self.inspect_check_box.is_selected());
        }
    }

    fn ui_defaults_inspector_changed(&self) {
        let content_pane = window::content_pane(self.this);
        let focus_owner = flatlaf::ui::focus::focus_owner();
        for c in content_pane.children() {
            content_pane.remove(c);
            if c != self.dialog_pane {
                c.set_left_component(None);
                c.dispose();
            }
        }
        if self.ui_defaults_inspector_check_box.is_selected() {
            let split_pane = Component::split_pane(HORIZONTAL_SPLIT, self.dialog_pane, ui_defaults_inspector::create_inspector_panel());
            content_pane.add_to(split_pane, BORDER_CENTER);
        } else {
            content_pane.add_to(self.dialog_pane, BORDER_CENTER);
        }
        if let Some(c) = focus_owner.filter(|c| c.is_alive() && c.is_showing()) {
            c.request_focus();
        }
        window::pack(self.this);
        window::set_location_relative_to(self.this, None);
    }

    fn scale_factor_changed(self: &Rc<Self>) {
        let factor = self.scale_factor_combo_box.selected_item();
        let factor = factor.as_str().filter(|&f| f != "default");

        // hide popup before updating LaF
        self.scale_factor_combo_box.set_combo_popup_visible(false);

        match factor {
            Some(f) => {
                system_properties::set(UI_SCALE, f);
                demo_prefs::state().put(KEY_SCALE_FACTOR, f);
            }
            None => {
                system_properties::clear(UI_SCALE);
                demo_prefs::state().remove(KEY_SCALE_FACTOR);
            }
        }

        // always clear default font because a new font size is computed based on the scale factor
        ui_manager::put("defaultFont", Value::Null);
        self.apply_look_and_feel(recreate_laf, true);
    }

    fn font_size_changed(&self) {
        let size = self.font_size_spinner.spinner_value().as_int().unwrap_or(0);
        let font: Option<font::Font> = ui_manager::get_font("defaultFont");
        let Some(font) = font.filter(|f| f.size() != size) else { return };

        let new_font = (size >= 8).then(|| font.derive_size(size as f32));
        let reset = new_font.is_none();
        ui_manager::put("defaultFont", new_font);
        if reset {
            self.update_font_size_spinner();
        }
        laf::update_ui();
    }

    fn update_font_size_spinner(&self) {
        if let Some(f) = ui_manager::get_font("Label.font") {
            self.font_size_spinner.set_spinner_value(f.size().into());
        }
    }

    fn opaque_changed(&self) {
        let opaque = match self.opaque_tri_state_check_box.state() {
            State::Indeterminate => return self.recreate_content(),
            s => s == State::Selected,
        };
        update_components_recur(self.content(), &mut |c, _| c.set_opaque(opaque));
        self.content_panel.repaint();
    }

    fn recreate_content(&self) {
        let Some(factory) = self.content_factory.borrow().clone() else { return };
        for c in self.content_panel.children() {
            self.content_panel.remove(c);
            c.dispose();
        }
        self.content.set(factory());
        self.add_content_to_content_panel();
        if self.right_to_left_check_box.is_selected() {
            self.right_to_left_changed();
        }
        if !self.enabled_check_box.is_selected() {
            self.enabled_changed();
        }
        self.content_panel.revalidate();
        self.content_panel.repaint();
    }
}

/// Client property of the content component that holds the menu bar of the frame.
pub const FRAME_MENU_BAR: &str = "FlatLaf.internal.testing.menuBar";

/// Client property for components that should not be changed by [`update_components_recur`].
pub const IGNORE: &str = "FlatLaf.internal.testing.ignore";

/// Invokes a function for all components that are not panels.
/// The second argument is `view`, `columnHeader` or `tab` for children of other components.
pub fn update_components_recur(container: Component, action: &mut dyn FnMut(Component, Option<&str>)) {
    for c in container.children() {
        if c.client_property_bool(IGNORE, false) {
            continue;
        }
        if c.kind() == Kind::Panel {
            update_components_recur(c, action);
            continue;
        }
        action(c, None);
        match c.kind() {
            Kind::ScrollPane => {
                if let Some(v) = c.view() {
                    action(v, Some("view"));
                }
                if let Some(h) = c.scroll_part(flatlaf::swing::scroll::COLUMN_HEADER).and_then(|h| h.child(0)) {
                    action(h, Some("columnHeader"));
                }
            }
            Kind::SplitPane => {
                for c in [c.left_component(), c.right_component()].into_iter().flatten() {
                    update_components_recur(c, action);
                }
            }
            Kind::TabbedPane => {
                for tab in (0..c.tab_count()).filter_map(|i| c.tab(i)?.component) {
                    action(tab, Some("tab"));
                }
            }
            Kind::DesktopPane => {
                for f in c.children().into_iter().filter(|f| f.kind() == Kind::InternalFrame) {
                    action(f, None);
                }
            }
            Kind::ToolBar => update_components_recur(c, action),
            _ => {}
        }
    }
}
