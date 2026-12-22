//! Internal frames (port of `FlatInternalFrameTest`).

use super::prelude::*;
use flatlaf::swing::internal_frame;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub desktop_pane: Component,
    pub palette: Component,
    pub resizable_check_box: Component,
    pub closable_check_box: Component,
    pub iconifiable_check_box: Component,
    pub maximizable_check_box: Component,
    pub icon_check_box: FlatTriStateCheckBox,
    pub menu_bar_check_box: Component,
    pub min_size_check_box: Component,
    pub max_size_check_box: Component,
    pub title_label: Component,
    pub title_field: Component,
    pub create_frame_button: Component,
    pub panel1: Component,
    pub custom_desktop_manager_check_box: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let desktop_pane = Component::desktop_pane();
        let palette = Component::internal_frame("", false, false, false, false);
        let resizable_check_box = Component::check_box("");
        let closable_check_box = Component::check_box("");
        let iconifiable_check_box = Component::check_box("");
        let maximizable_check_box = Component::check_box("");
        let icon_check_box = FlatTriStateCheckBox::new("");
        let menu_bar_check_box = Component::check_box("");
        let min_size_check_box = Component::check_box("");
        let max_size_check_box = Component::check_box("");
        let title_label = Component::label("");
        let title_field = Component::text_field("", 0);
        let create_frame_button = Component::button("");
        let panel1 = Component::panel(FlowLayout::centered());
        let custom_desktop_manager_check_box = Component::check_box("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[grow,fill]",
            "[grow,fill][]",
        )));
        palette.set_visible(true);
        palette.set_prop("title", "Internal Frame Generator");
        palette.set_prop("resizable", true);
        palette.put_client_property("JInternalFrame.isPalette", true);
        palette.set_prop("iconable", true);
        let palette_content_pane = window::content_pane(palette);
        palette_content_pane.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][fill]",
            "[fill]0[]0[]0[]0[]0[]unrel[]unrel",
        )));
        resizable_check_box.set_text("Resizable");
        resizable_check_box.set_selected(true);
        palette_content_pane.add_to(resizable_check_box, "cell 0 0,alignx left,growx 0");
        closable_check_box.set_text("Closable");
        closable_check_box.set_selected(true);
        palette_content_pane.add_to(closable_check_box, "cell 1 0,alignx left,growx 0");
        iconifiable_check_box.set_text("Iconifiable");
        iconifiable_check_box.set_selected(true);
        palette_content_pane.add_to(iconifiable_check_box, "cell 0 1,alignx left,growx 0");
        maximizable_check_box.set_text("Maximizable");
        maximizable_check_box.set_selected(true);
        palette_content_pane.add_to(maximizable_check_box, "cell 1 1,alignx left,growx 0");
        icon_check_box.set_text("Frame icon");
        palette_content_pane.add_to(*icon_check_box, "cell 0 2");
        menu_bar_check_box.set_text("Menu Bar");
        palette_content_pane.add_to(menu_bar_check_box, "cell 1 2");
        min_size_check_box.set_text("Minimum size 300,150");
        palette_content_pane.add_to(min_size_check_box, "cell 0 3 2 1,alignx left,growx 0");
        max_size_check_box.set_text("Maximum size 400,200");
        palette_content_pane.add_to(max_size_check_box, "cell 0 4 2 1,alignx left,growx 0");
        title_label.set_text("Frame title:");
        palette_content_pane.add_to(title_label, "cell 0 5");
        palette_content_pane.add_to(title_field, "cell 1 5");
        create_frame_button.set_text("Create Frame");
        palette_content_pane.add_to(create_frame_button, "cell 1 6,alignx right,growx 0");
        window::add_to_layer(desktop_pane, palette, 100);
        palette.set_bounds_xywh(15, 25, scale(275), scale(275));
        this.add_to(desktop_pane, "cell 0 0,width 600,height 600");
        panel1.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3",
            "[fill]",
            "[]",
        )));
        custom_desktop_manager_check_box.set_text("custom desktop manager");
        panel1.add_to(custom_desktop_manager_check_box, "cell 0 0");
        this.add_to(panel1, "cell 0 1");
        Form {
            this,
            desktop_pane,
            palette,
            resizable_check_box,
            closable_check_box,
            iconifiable_check_box,
            maximizable_check_box,
            icon_check_box,
            menu_bar_check_box,
            min_size_check_box,
            max_size_check_box,
            title_label,
            title_field,
            create_frame_button,
            panel1,
            custom_desktop_manager_check_box,
        }
    }
}

pub struct FlatInternalFrameTest {
    form: Form,
    frame_count: Cell<i32>,
    /// prints state changes of internal frames if enabled,
    custom_desktop_manager: Rc<Cell<bool>>,
}

impl Deref for FlatInternalFrameTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatInternalFrameTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [create_frame_button] => create_internal_frame);
        connect!(self, on_action, [custom_desktop_manager_check_box] => custom_desktop_manager_changed);
    }
}

impl FlatInternalFrameTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatInternalFrameTest> {
        let t = Rc::new(FlatInternalFrameTest { form: Form::new(test_panel()), frame_count: Cell::new(0), custom_desktop_manager: Rc::default() });
        t.connect();
        t.create_internal_frame();
        t
    }
    fn create_internal_frame(&self) {
        let frame_count = self.frame_count.replace(self.frame_count.get() + 1);
        let mut title = self.title_field.text();
        if title.is_empty() {
            title = format!("Frame {}", frame_count + 1);
        }

        let internal_frame = Component::internal_frame(
            &title,
            self.resizable_check_box.is_selected(),
            self.closable_check_box.is_selected(),
            self.maximizable_check_box.is_selected(),
            self.iconifiable_check_box.is_selected(),
        );
        match self.icon_check_box.state() {
            State::Selected => internal_frame.set_prop("frameIcon", icon_value(ui_manager::get_icon("FileView.floppyDriveIcon"))),
            State::Unselected => internal_frame.set_prop("frameIcon", Value::Null),
            State::Indeterminate => {}
        }

        if self.menu_bar_check_box.is_selected() {
            let menu_bar = Component::menu_bar();
            let menu = Component::menu("I'm a Menu Bar");
            menu.add(Component::menu_item("Menu Item"));
            menu_bar.add(menu);
            window::set_menu_bar(internal_frame, Some(menu_bar));
        }

        let panel = Component::panel(FlowLayout::centered());
        let color = Color::from_argb(0x20000000 | (random() & 0xffffff));
        panel.set_painter(move |g, c| {
            c.paint_ui(g);
            g.set_color(color);
            g.fill_rect(20, 20, c.width() - 40, c.height() - 40);
        });
        window::set_content_pane(internal_frame, panel);

        if self.min_size_check_box.is_selected() {
            internal_frame.set_minimum_size(Some(Dimension::new(300, 150)));
            panel.add(Component::label("min 300,150"));
        }
        if self.max_size_check_box.is_selected() {
            internal_frame.set_maximum_size(Some(Dimension::new(400, 200)));
            panel.add(Component::label("max 400,200"));
        }
        if !self.palette.is_left_to_right() {
            internal_frame.set_left_to_right(false);
        }

        let gap = scale(GAP);
        let offset = gap * (frame_count % 10);
        internal_frame.set_bounds_xywh(self.palette.x() + self.palette.width() + gap + offset, gap + offset, scale(200), scale(200));
        self.desktop_pane.add(internal_frame);
        internal_frame.set_visible(true);
        window::move_to_front(internal_frame);
        internal_frame::set_selected(internal_frame, true);

        let custom = self.custom_desktop_manager.clone();
        internal_frame.add_property_listener(Rc::new(move |f, name, _, _| {
            if custom.get() && matches!(name, "selected" | "icon") {
                println!("{name} = {}: {}", f.prop_bool(name), f.prop_str("title").unwrap_or_default());
            }
        }));
    }
    fn custom_desktop_manager_changed(&self) {
        self.custom_desktop_manager.set(self.custom_desktop_manager_check_box.is_selected());
    }
}

const GAP: i32 = 20;

fn random() -> u32 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish() as u32
}
