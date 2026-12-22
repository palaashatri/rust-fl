//! Full window content and title bar buttons on macOS (port of `FlatMacOSTest`).
//! 
//! Has no effect on other platforms.

use super::prelude::*;
use flatlaf::util::geom::Rectangle;
use flatlaf::util::system_info;
use flatlaf_winit::native::macos;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub placeholder_panel: Component,
    pub full_window_content_check_box: Component,
    pub full_window_content_hint: Component,
    pub transparent_title_bar_check_box: Component,
    pub transparent_title_bar_hint: Component,
    pub window_title_visible_check_box: Component,
    pub window_title_visible_hint: Component,
    pub buttons_spacing_default_radio_button: Component,
    pub buttons_spacing_medium_radio_button: Component,
    pub buttons_spacing_large_radio_button: Component,
    pub buttons_spacing_hint: Component,
    pub full_window_content_buttons_bounds_field: Component,
    pub native_buttons_bounds_field: Component,
    pub caption_demo_buttons_panel: Component,
    pub caption_true_button: Component,
    pub caption_false_button: Component,
    pub caption_demo_check_box: Component,
    pub toggle_full_screen_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let panel1 = Component::panel(FlowLayout::centered());
        let placeholder_panel = Component::panel(FlowLayout::centered());
        let panel2 = Component::panel(FlowLayout::centered());
        let full_window_content_check_box = Component::check_box("");
        let full_window_content_hint = Component::label("");
        let transparent_title_bar_check_box = Component::check_box("");
        let transparent_title_bar_hint = Component::label("");
        let window_title_visible_check_box = Component::check_box("");
        let window_title_visible_hint = Component::label("");
        let buttons_spacing_label = Component::label("");
        let buttons_spacing_default_radio_button = Component::radio_button("");
        let buttons_spacing_medium_radio_button = Component::radio_button("");
        let buttons_spacing_large_radio_button = Component::radio_button("");
        let buttons_spacing_hint = Component::label("");
        let full_window_content_buttons_bounds_label = Component::label("");
        let full_window_content_buttons_bounds_field = Component::label("");
        let native_buttons_bounds_label = Component::label("");
        let native_buttons_bounds_field = Component::label("");
        let toggle_full_screen_button = Component::button("");
        let caption_demo_buttons_panel = Component::panel(FlowLayout::centered());
        let caption_true_button = Component::button("");
        let caption_false_button = Component::button("");
        let caption_demo_check_box = Component::check_box("");
        this.set_layout(Some(BorderLayout::new(0, 0)));
        panel1.set_layout(Some(BorderLayout::new(0, 0)));
        placeholder_panel.set_background(Some(Color::GREEN));
        placeholder_panel.set_layout(Some(FlowLayout::centered()));
        panel1.add_to(placeholder_panel, WEST);
        caption_demo_buttons_panel.set_visible(false);
        caption_demo_buttons_panel.set_layout(Some(FlowLayout::centered()));
        caption_true_button.set_text("caption=true (clicks: 0)");
        caption_demo_buttons_panel.add(caption_true_button);
        caption_false_button.set_text("caption=false (clicks: 0)");
        caption_demo_buttons_panel.add(caption_false_button);
        panel1.add_to(caption_demo_buttons_panel, EAST);
        this.add_to(panel1, NORTH);
        panel2.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[left][left][left][left]para[fill]",
            "[][][][fill][][]para[][]",
        )));
        full_window_content_check_box.set_text("fullWindowContent");
        panel2.add_to(full_window_content_check_box, "cell 0 0");
        full_window_content_hint.set_text("requires Java 12, 11.0.8 or 8u292");
        full_window_content_hint.set_foreground(Some(Color::RED));
        panel2.add_to(full_window_content_hint, "cell 4 0");
        transparent_title_bar_check_box.set_text("transparentTitleBar");
        panel2.add_to(transparent_title_bar_check_box, "cell 0 1");
        transparent_title_bar_hint.set_text("requires Java 12, 11.0.8 or 8u292");
        transparent_title_bar_hint.set_foreground(Some(Color::RED));
        panel2.add_to(transparent_title_bar_hint, "cell 4 1");
        window_title_visible_check_box.set_text("windowTitleVisible");
        panel2.add_to(window_title_visible_check_box, "cell 0 2");
        window_title_visible_hint.set_text("requires Java 17");
        window_title_visible_hint.set_foreground(Some(Color::RED));
        panel2.add_to(window_title_visible_hint, "cell 4 2");
        buttons_spacing_label.set_text("Buttons spacing:");
        panel2.add_to(buttons_spacing_label, "cell 0 3");
        buttons_spacing_default_radio_button.set_text("Default");
        buttons_spacing_default_radio_button.set_selected(true);
        panel2.add_to(buttons_spacing_default_radio_button, "cell 1 3");
        buttons_spacing_medium_radio_button.set_text("Medium");
        panel2.add_to(buttons_spacing_medium_radio_button, "cell 2 3");
        buttons_spacing_large_radio_button.set_text("Large");
        panel2.add_to(buttons_spacing_large_radio_button, "cell 3 3");
        buttons_spacing_hint.set_text("requires Java 17");
        buttons_spacing_hint.set_foreground(Some(Color::RED));
        panel2.add_to(buttons_spacing_hint, "cell 4 3");
        full_window_content_buttons_bounds_label.set_text("Buttons bounds:");
        panel2.add_to(full_window_content_buttons_bounds_label, "cell 0 4");
        full_window_content_buttons_bounds_field.set_text("null");
        panel2.add_to(full_window_content_buttons_bounds_field, "cell 1 4 3 1");
        native_buttons_bounds_label.set_text("Native buttons bounds:");
        panel2.add_to(native_buttons_bounds_label, "cell 0 5");
        native_buttons_bounds_field.set_text("null");
        panel2.add_to(native_buttons_bounds_field, "cell 1 5 3 1");
        toggle_full_screen_button.set_text("Toggle Full Screen");
        panel2.add_to(toggle_full_screen_button, "cell 0 6");
        caption_demo_check_box.set_text("Show caption demo buttons");
        panel2.add_to(caption_demo_check_box, "cell 0 7 4 1");
        this.add_to(panel2, BORDER_CENTER);
        let buttons_spacing_button_group = ButtonGroup::new();
        buttons_spacing_button_group.add(buttons_spacing_default_radio_button);
        buttons_spacing_button_group.add(buttons_spacing_medium_radio_button);
        buttons_spacing_button_group.add(buttons_spacing_large_radio_button);
        Form {
            this,
            placeholder_panel,
            full_window_content_check_box,
            full_window_content_hint,
            transparent_title_bar_check_box,
            transparent_title_bar_hint,
            window_title_visible_check_box,
            window_title_visible_hint,
            buttons_spacing_default_radio_button,
            buttons_spacing_medium_radio_button,
            buttons_spacing_large_radio_button,
            buttons_spacing_hint,
            full_window_content_buttons_bounds_field,
            native_buttons_bounds_field,
            caption_demo_buttons_panel,
            caption_true_button,
            caption_false_button,
            caption_demo_check_box,
            toggle_full_screen_button,
        }
    }
}

pub struct FlatMacOSTest {
    form: Form,
    caption_true_click_count: Cell<u32>,
    caption_false_click_count: Cell<u32>,
}

impl Deref for FlatMacOSTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatMacOSTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [caption_true_button] => caption_true_clicked);
        connect!(self, on_action, [caption_false_button] => caption_false_clicked);
        connect!(self, on_action, [full_window_content_check_box] => full_window_content_changed);
        connect!(self, on_action, [transparent_title_bar_check_box] => transparent_title_bar_changed);
        connect!(self, on_action, [window_title_visible_check_box] => window_title_visible_changed);
        connect!(self, on_action, [buttons_spacing_default_radio_button, buttons_spacing_medium_radio_button, buttons_spacing_large_radio_button] => buttons_spacing_changed);
        connect!(self, on_action, [toggle_full_screen_button] => toggle_full_screen);
        connect!(self, on_action, [caption_demo_check_box] => caption_demo_changed);
    }
}

impl FlatMacOSTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.apply_component_orientation_to_frame.set(true);

        if let Some(rp) = window::root_pane(frame.this) {
            rp.put_client_property(APPLE_FULL_WINDOW_CONTENT, true);
            rp.put_client_property(APPLE_TRANSPARENT_TITLE_BAR, true);
            rp.put_client_property(APPLE_WINDOW_TITLE_VISIBLE, false);
        }

        frame.set_content(|| Self::new().this);
    }

    pub fn new() -> Rc<FlatMacOSTest> {
        let t = Rc::new(FlatMacOSTest { form: Form::new(test_panel()), caption_true_click_count: Cell::new(0), caption_false_click_count: Cell::new(0) });
        t.connect();

        for c in [t.full_window_content_hint, t.transparent_title_bar_hint, t.window_title_visible_hint, t.buttons_spacing_hint] {
            c.set_text("requires macOS");
            c.set_visible(!system_info::is_macos());
        }

        t.placeholder_panel.put_client_property(FULL_WINDOW_CONTENT_BUTTONS_PLACEHOLDER, "mac zeroInFullScreen");
        ui_manager::put("FlatLaf.debug.panel.showPlaceholders", true);

        t.caption_true_button.put_client_property(COMPONENT_TITLE_BAR_CAPTION, true);
        t.caption_false_button.put_client_property(COMPONENT_TITLE_BAR_CAPTION, false);

        let t2 = t.clone();
        on_update_ui(t.this, move || t2.update_native_button_bounds());
        // initialize when added to a window
        let t2 = t.clone();
        t.this.add_property_listener(Rc::new(move |_, name, old, new| {
            if name == "ancestor" && old.is_null() && !new.is_null() {
                let t = t2.clone();
                invoke_later(move || t.added_to_window());
            }
        }));
        t
    }

    fn root_pane(&self) -> Option<Component> {
        window::root_pane(self.this.window()?)
    }

    fn added_to_window(self: Rc<Self>) {
        let Some(rp) = self.this.is_alive().then(|| self.root_pane()).flatten() else { return };
        self.full_window_content_check_box.set_selected(rp.client_property_bool(APPLE_FULL_WINDOW_CONTENT, false));
        self.transparent_title_bar_check_box.set_selected(rp.client_property_bool(APPLE_TRANSPARENT_TITLE_BAR, false));
        self.window_title_visible_check_box.set_selected(rp.client_property_bool(APPLE_WINDOW_TITLE_VISIBLE, true));

        let t = self.clone();
        rp.add_property_listener(Rc::new(move |_, name, _, new| {
            if name == FULL_WINDOW_CONTENT_BUTTONS_BOUNDS && t.this.is_alive() {
                t.full_window_content_buttons_bounds_field.set_text(&bounds_to_string(new.as_object::<Rectangle>()));
            }
        }));
        self.update_native_button_bounds();
    }

    fn put_root_property(&self, name: &str, check_box: Component) {
        if let Some(rp) = self.root_pane() {
            rp.put_client_property(name, check_box.is_selected());
        }
    }
    fn full_window_content_changed(&self) {
        self.put_root_property(APPLE_FULL_WINDOW_CONTENT, self.full_window_content_check_box);
    }
    fn transparent_title_bar_changed(&self) {
        self.put_root_property(APPLE_TRANSPARENT_TITLE_BAR, self.transparent_title_bar_check_box);
    }
    fn window_title_visible_changed(&self) {
        self.put_root_property(APPLE_WINDOW_TITLE_VISIBLE, self.window_title_visible_check_box);
    }

    fn buttons_spacing_changed(self: &Rc<Self>) {
        let spacing = if self.buttons_spacing_medium_radio_button.is_selected() {
            Value::str(MACOS_WINDOW_BUTTONS_SPACING_MEDIUM)
        } else if self.buttons_spacing_large_radio_button.is_selected() {
            Value::str(MACOS_WINDOW_BUTTONS_SPACING_LARGE)
        } else {
            Value::Null
        };
        if let Some(rp) = self.root_pane() {
            rp.put_client_property(MACOS_WINDOW_BUTTONS_SPACING, spacing);
        }
        let t = self.clone();
        invoke_later(move || t.update_native_button_bounds());
    }

    fn update_native_button_bounds(&self) {
        if !macos::is_loaded() {
            return;
        }
        let bounds = self.this.window().and_then(macos::window_buttons_bounds);
        self.native_buttons_bounds_field.set_text(&bounds_to_string(bounds.as_ref()));
    }

    fn toggle_full_screen(&self) {
        if let Some(w) = self.this.window() {
            macos::toggle_window_full_screen(w);
        }
    }

    fn caption_demo_changed(&self) {
        self.caption_demo_buttons_panel.set_visible(self.caption_demo_check_box.is_selected());
    }
    fn caption_true_clicked(&self) {
        self.caption_true_click_count.set(self.caption_true_click_count.get() + 1);
        self.caption_true_button.set_text(&format!("caption=true (clicks: {})", self.caption_true_click_count.get()));
    }
    fn caption_false_clicked(&self) {
        self.caption_false_click_count.set(self.caption_false_click_count.get() + 1);
        self.caption_false_button.set_text(&format!("caption=false (clicks: {})", self.caption_false_click_count.get()));
    }
}

fn bounds_to_string(b: Option<&Rectangle>) -> String {
    b.map_or("null".to_string(), |b| format!("{}, {}   @ {}, {}", b.width, b.height, b.x, b.y))
}
