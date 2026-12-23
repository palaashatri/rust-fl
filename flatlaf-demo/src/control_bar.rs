use std::cell::{Cell, RefCell};
use std::rc::Weak;

use flatlaf::laf::themes::*;
use flatlaf::laf;
use flatlaf::swing::button;
use flatlaf::util::ui_scale;
use flatlaf_extras::animated_laf_change;

use crate::demo_frame::DemoFrame;
use crate::demo_prefs;
use crate::look_and_feels_combo_box::LookAndFeelsComboBox;
use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub separator1: Component,
    pub look_and_feel_combo_box: LookAndFeelsComboBox,
    pub right_to_left_check_box: Component,
    pub enabled_check_box: Component,
    pub info_label: Component,
    pub close_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let separator1 = Component::separator(HORIZONTAL);
        let look_and_feel_combo_box = LookAndFeelsComboBox::new();
        let right_to_left_check_box = Component::check_box("");
        let enabled_check_box = Component::check_box("");
        let info_label = Component::label("");
        let close_button = Component::button("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog",
            "[fill][fill][fill][grow,fill][button,fill]",
            "[bottom][]",
        )));
        this.add_to(separator1, "cell 0 0 5 1");
        this.add_to(look_and_feel_combo_box.0, "cell 0 1");
        right_to_left_check_box.set_text("right-to-left");
        right_to_left_check_box.set_mnemonic('R');
        this.add_to(right_to_left_check_box, "cell 1 1");
        enabled_check_box.set_text("enabled");
        enabled_check_box.set_mnemonic('E');
        enabled_check_box.set_selected(true);
        this.add_to(enabled_check_box, "cell 2 1");
        info_label.set_text("text");
        this.add_to(info_label, "cell 3 1,alignx center,growx 0");
        close_button.set_text("Close");
        this.add_to(close_button, "cell 4 1");
        Form {
            this,
            separator1,
            look_and_feel_combo_box,
            right_to_left_check_box,
            enabled_check_box,
            info_label,
            close_button,
        }
    }
}

pub struct ControlBar {

    form: Form,
    frame: RefCell<Weak<DemoFrame>>,
    tabbed_pane: Cell<Option<Component>>,
}

impl Deref for ControlBar {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl ControlBar {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [look_and_feel_combo_box] => look_and_feel_changed);
        connect!(self, on_action, [right_to_left_check_box] => right_to_left_changed);
        connect!(self, on_action, [enabled_check_box] => enabled_changed);
        connect!(self, on_action, [close_button] => close_performed);
    }
}

impl ControlBar {
    pub fn new() -> Rc<ControlBar> {
        let form = Form::new(Component::panel(FlowLayout::centered()));
        let t = Rc::new(ControlBar { form, frame: RefCell::default(), tabbed_pane: Cell::new(None) });

        // remove top insets
        with_mig_layout(t.this, |l| l.set_layout_constraints("insets 0 dialog dialog dialog"));

        // initialize look and feels combo box
        for (name, class_name) in [
            ("FlatLaf Light (F1)", FlatLightLaf::CLASS_NAME),
            ("FlatLaf Dark (F2)", FlatDarkLaf::CLASS_NAME),
            ("FlatLaf IntelliJ (F3)", FlatIntelliJLaf::CLASS_NAME),
            ("FlatLaf Darcula (F4)", FlatDarculaLaf::CLASS_NAME),
            ("FlatLaf macOS Light (F5)", FlatMacLightLaf::CLASS_NAME),
            ("FlatLaf macOS Dark (F6)", FlatMacDarkLaf::CLASS_NAME),
        ] {
            t.look_and_feel_combo_box.add_look_and_feel(name, class_name);
        }
        for info in ui_manager::installed_look_and_feels() {
            if t.look_and_feel_combo_box.index_of_look_and_feel(&info.class_name).is_none() {
                t.look_and_feel_combo_box.add_look_and_feel(&info.name, &info.class_name);
            }
        }
        t.look_and_feel_combo_box.select_current_look_and_feel();
        t.connect();

        let weak = Rc::downgrade(&t);
        on_ui_manager_change(t.this, move |name| {
            let weak = weak.clone();
            if name == "lookAndFeel" {
                // update info label because user scale factor may change
                invoke_later(move || {
                    let Some(t) = weak.upgrade().filter(|t| t.this.is_alive()) else { return };
                    t.update_info_label();
                    let Some(frame) = t.frame.borrow().upgrade() else { return };
                    frame.update_font_menu_items();
                    // this is necessary because the root pane is updated
                    if let Some(rp) = window::root_pane(frame.this) {
                        button::set_default_button(rp, Some(t.close_button));
                    }
                });
            }
        });
        let weak = Rc::downgrade(&t);
        on_scale_change(t.this, move |name, _, _| {
            let Some(t) = weak.upgrade() else { return };
            // update info label because user scale factor may change
            t.update_info_label();
            if name == ui_scale::PROP_ZOOM_FACTOR {
                if let Some(f) = t.frame.borrow().upgrade() {
                    f.update_font_menu_items();
                }
            }
        });
        t
    }

    pub fn initialize(self: &Rc<Self>, frame: &Rc<DemoFrame>, tabbed_pane: Component) {
        *self.frame.borrow_mut() = Rc::downgrade(frame);
        self.tabbed_pane.set(Some(tabbed_pane));
        let content_pane = window::content_pane(frame.this);

        // register F1, F2, ... keys to switch to Light, Dark or other LaFs
        for (key, class_name) in [
            ("F1", FlatLightLaf::CLASS_NAME),
            ("F2", FlatDarkLaf::CLASS_NAME),
            ("F3", FlatIntelliJLaf::CLASS_NAME),
            ("F4", FlatDarculaLaf::CLASS_NAME),
            ("F5", FlatMacLightLaf::CLASS_NAME),
            ("F6", FlatMacDarkLaf::CLASS_NAME),
        ] {
            let combo_box = self.look_and_feel_combo_box;
            register_key(content_pane, key, move || combo_box.set_selected_look_and_feel(class_name));
        }

        // register Alt+UP and Alt+DOWN to switch to previous/next theme
        let themes_panel = frame.themes_panel.clone();
        register_key(content_pane, "alt UP", move || themes_panel.select_previous_theme());
        let themes_panel = frame.themes_panel.clone();
        register_key(content_pane, "alt DOWN", move || themes_panel.select_next_theme());

        // register Alt+Shift+F1, F2, ... keys to change system scale factor
        demo_prefs::register_system_scale_factors(frame.this);

        // register Alt+Shift+S to enable/disable FlatLaf sync
        demo_prefs::init_laf_sync(frame.this);

        // register ESC key to close frame
        let w = frame.this;
        register_key(content_pane, "ESCAPE", move || window::request_close(w));

        // make the "close" button the default button
        if let Some(rp) = window::root_pane(frame.this) {
            button::set_default_button(rp, Some(self.close_button));
        }

        self.update_info_label();

        let weak = Rc::downgrade(self);
        let opened = Cell::new(false);
        frame.this.add_property_listener(Rc::new(move |_, name, _, _| {
            let Some(t) = weak.upgrade() else { return };
            if name == "active" && !opened.replace(true) {
                // window was opened
                t.update_info_label();
                t.close_button.request_focus();
            } else if name == "scaleFactor" {
                // window was moved to another screen
                t.update_info_label();
            }
        }));
    }

    pub fn update_info_label(&self) {
        let zoom_factor = ui_scale::zoom_factor();
        let system_scale_factor = self.this.window().map_or(1.0, window::scale_factor);
        let user_scale_factor = ui_scale::user_scale_factor();
        let mut s = format!("(FlatLaf for Rust {}", env!("CARGO_PKG_VERSION"));
        if zoom_factor != 1.0 {
            s += &format!(";  zoom {zoom_factor:?}");
        }
        if system_scale_factor != 1.0 {
            s += &format!(";  system scale {system_scale_factor:?}");
        }
        if user_scale_factor != 1.0 {
            s += &format!(";  user scale {user_scale_factor:?}");
        }
        if system_scale_factor == 1.0 && user_scale_factor == 1.0 {
            s += "; no scaling";
        }
        if let Some(font) = ui_manager::get_font("Label.font") {
            s += &format!("; {} {}", font.family(), font.size());
            if font.is_bold() {
                s += " BOLD";
            }
            if font.is_italic() {
                s += " ITALIC";
            }
        }
        s += ")";
        if s != self.info_label.text() {
            self.info_label.set_text(&s);
        }
    }

    fn look_and_feel_changed(&self) {
        let Some(class_name) = self.look_and_feel_combo_box.selected_look_and_feel() else { return };
        if ui_manager::look_and_feel().is_some_and(|l| l.class_name() == class_name) {
            return;
        }
        let frame = self.frame.borrow().clone();

        // hide popup before updating LaF
        invoke_later(move || {
            animated_laf_change::show_snapshot();
            if let Err(e) = demo_prefs::set_look_and_feel(&class_name) {
                flatlaf::util::logging::severe(&e);
            }

            // update all components
            laf::update_ui();
            animated_laf_change::hide_snapshot_with_animation();

            // increase size of frame if necessary
            let Some(w) = frame.upgrade().map(|f| f.this).filter(|w| w.is_alive()) else { return };
            let (size, pref) = (w.size(), w.preferred_size());
            if pref.width > size.width || pref.height > size.height {
                w.set_size(pref.width.max(size.width), pref.height.max(size.height));
            }
        });
    }

    fn right_to_left_changed(&self) {
        if let Some(w) = self.this.window() {
            w.set_left_to_right_tree(!self.right_to_left_check_box.is_selected());
            w.revalidate();
            w.repaint();
        }
    }

    fn enabled_changed(&self) {
        if let Some(t) = self.tabbed_pane.get() {
            enable_disable(t, self.enabled_check_box.is_selected());
            t.repaint();
        }
    }

    fn close_performed(&self) {
        if let Some(w) = self.this.window() {
            window::request_close(w);
        }
    }
}

fn enable_disable(container: Component, enabled: bool) {
    for c in container.children() {
        match c.kind() {
            Kind::Panel => {
                enable_disable(c, enabled);
                continue;
            }
            // popup menus have their own state
            Kind::PopupMenu => continue,
            _ => {}
        }
        c.set_enabled(enabled);
        match c.kind() {
            Kind::ScrollPane => {
                if let Some(v) = c.view() {
                    v.set_enabled(enabled);
                }
            }
            Kind::TabbedPane => {
                for i in 0..c.tab_count() {
                    if let Some(tab) = c.tab(i).and_then(|t| t.component) {
                        tab.set_enabled(enabled);
                    }
                }
            }
            Kind::ToolBar => enable_disable(c, enabled),
            _ => {}
        }
    }
}
