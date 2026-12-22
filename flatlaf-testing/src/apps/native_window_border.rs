//! Bounds and states of windows (port of `FlatNativeWindowBorderTest`).

use super::prelude::*;
use flatlaf::laf::themes::*;
use flatlaf::laf::FlatLaf;
use flatlaf::ui::border::FlatLineBorder;
use flatlaf::ui::timer;
use flatlaf::util::geom::Rectangle;
use crate::test_laf::FlatTestLaf;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub info: Component,
    pub resizable_check_box: Component,
    pub maximized_bounds_check_box: Component,
    pub undecorated_check_box: Component,
    pub full_screen_check_box: Component,
    pub native_check_box: Component,
    pub native2_check_box: FlatTriStateCheckBox,
    pub open_dialog_button: Component,
    pub hide_window_button: Component,
    pub reopen_button: Component,
    pub replace_root_pane_button: Component,
    pub open_frame_button: Component,
    pub show_hidden_window_button: Component,
    pub reshow_button: Component,
    pub revalidate_button: Component,
    pub h_spacer1: Component,
    pub close_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let info = Component::label("");
        let resizable_check_box = Component::check_box("");
        let maximized_bounds_check_box = Component::check_box("");
        let undecorated_check_box = Component::check_box("");
        let full_screen_check_box = Component::check_box("");
        let native_check_box = Component::check_box("");
        let native2_check_box = FlatTriStateCheckBox::new("");
        let open_dialog_button = Component::button("");
        let hide_window_button = Component::button("");
        let reopen_button = Component::button("");
        let replace_root_pane_button = Component::button("");
        let open_frame_button = Component::button("");
        let show_hidden_window_button = Component::button("");
        let reshow_button = Component::button("");
        let revalidate_button = Component::button("");
        let h_spacer1 = null_panel();
        let close_button = Component::button("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[][][grow,fill]",
            "[grow,top]para[]0[]0[][][]",
        )));
        info.set_text("text");
        this.add_to(info, "cell 0 0 2 1");
        resizable_check_box.set_text("resizable");
        resizable_check_box.set_selected(true);
        resizable_check_box.set_mnemonic('R');
        this.add_to(resizable_check_box, "cell 0 1");
        maximized_bounds_check_box.set_text("maximized bounds (50,100, 1000,700)");
        maximized_bounds_check_box.set_mnemonic('M');
        this.add_to(maximized_bounds_check_box, "cell 1 1");
        undecorated_check_box.set_text("undecorated");
        undecorated_check_box.set_mnemonic('U');
        this.add_to(undecorated_check_box, "cell 0 2");
        full_screen_check_box.set_text("full screen");
        full_screen_check_box.set_mnemonic('F');
        this.add_to(full_screen_check_box, "cell 1 2");
        native_check_box.set_text("FlatLaf native window decorations");
        native_check_box.set_selected(true);
        this.add_to(native_check_box, "cell 0 3 3 1");
        native2_check_box.set_text("JRootPane.useWindowDecorations");
        this.add_to(*native2_check_box, "cell 0 3 3 1");
        open_dialog_button.set_text("Open Dialog");
        open_dialog_button.set_mnemonic('D');
        this.add_to(open_dialog_button, "cell 0 4 3 1");
        hide_window_button.set_text("Hide");
        this.add_to(hide_window_button, "cell 0 4 3 1");
        reopen_button.set_text("Dispose and Reopen");
        this.add_to(reopen_button, "cell 0 4 3 1");
        replace_root_pane_button.set_text("replace rootpane");
        this.add_to(replace_root_pane_button, "cell 0 4 3 1");
        open_frame_button.set_text("Open Frame");
        open_frame_button.set_mnemonic('A');
        this.add_to(open_frame_button, "cell 0 5 3 1");
        show_hidden_window_button.set_text("Show hidden");
        this.add_to(show_hidden_window_button, "cell 0 5 3 1");
        reshow_button.set_text("Hide and Show");
        this.add_to(reshow_button, "cell 0 5 3 1");
        revalidate_button.set_text("revalidate");
        this.add_to(revalidate_button, "cell 0 5 3 1");
        this.add_to(h_spacer1, "cell 0 5 3 1,growx");
        close_button.set_text("Close");
        this.add_to(close_button, "cell 0 5 3 1");
        Form {
            this,
            info,
            resizable_check_box,
            maximized_bounds_check_box,
            undecorated_check_box,
            full_screen_check_box,
            native_check_box,
            native2_check_box,
            open_dialog_button,
            hide_window_button,
            reopen_button,
            replace_root_pane_button,
            open_frame_button,
            show_hidden_window_button,
            reshow_button,
            revalidate_button,
            h_spacer1,
            close_button,
        }
    }
}

pub struct FlatNativeWindowBorderTest {
    form: Form,
    window: Component,
    window_id: u32,
}

impl Deref for FlatNativeWindowBorderTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatNativeWindowBorderTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [resizable_check_box] => resizable_changed);
        connect!(self, on_action, [maximized_bounds_check_box] => maximized_bounds_changed);
        connect!(self, on_action, [undecorated_check_box] => undecorated_changed);
        connect!(self, on_action, [full_screen_check_box] => full_screen_changed);
        connect!(self, on_action, [native_check_box] => native_changed);
        connect!(self, on_action, [native2_check_box] => native2_changed);
        connect!(self, on_action, [open_dialog_button] => open_dialog);
        connect!(self, on_action, [hide_window_button] => hide_window);
        connect!(self, on_action, [reopen_button] => reopen);
        connect!(self, on_action, [replace_root_pane_button] => replace_root_pane);
        connect!(self, on_action, [open_frame_button] => open_frame);
        connect!(self, on_action, [show_hidden_window_button] => show_hidden_window);
        connect!(self, on_action, [reshow_button] => reshow);
        connect!(self, on_action, [revalidate_button] => revalidate_layout);
        connect!(self, on_action, [close_button] => close);
    }
}

thread_local! {
    static HIDDEN_WINDOWS: RefCell<Vec<Component>> = const { RefCell::new(Vec::new()) };
    static NEXT_WINDOW_ID: Cell<u32> = const { Cell::new(1) };
}

fn show_frame() {
    let frame = window::frame("FlatNativeWindowBorderTest");
    init_window(frame, None, 20 * window::all_windows().len() as i32);
}
fn show_dialog(owner: Component) {
    let dialog = window::dialog(Some(owner), "FlatNativeWindowBorderTest Dialog", true);
    init_window(dialog, Some(owner), 20);
}
fn init_window(w: Component, relative_to: Option<Component>, offset: i32) {
    window::set_close_operation(w, window::CloseOperation::Dispose);
    window::content_pane(w).add(FlatNativeWindowBorderTest::new(w).this);
    register_key(window::content_pane(w), "ESCAPE", move || dispose(w));

    w.set_size(800, 600);
    window::set_location_relative_to(w, relative_to);
    w.set_location(w.x() + offset, w.y() + offset);
    window::show(w);
}
fn dispose(w: Component) {
    window::close(w);
    if w.is_alive() {
        w.dispose();
    }
}

impl FlatNativeWindowBorderTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        ui_manager::put("FlatLaf.debug.titlebar.showRectangles", true);
        let w = frame.this;
        frame.set_content(move || Self::new(w).this);
    }

    pub fn new(window: Component) -> Rc<FlatNativeWindowBorderTest> {
        let id = NEXT_WINDOW_ID.with(|n| n.replace(n.get() + 1));
        let t = Rc::new(FlatNativeWindowBorderTest { form: Form::new(test_panel()), window, window_id: id });
        t.connect();
        if id == 1 {
            t.hide_window_button.set_enabled(false);
        }
        t.this.set_border(Some(Rc::new(FlatLineBorder::new(Insets::default(), Some(Color::RED), 1.0, 0))));

        t.update_info();
        let t2 = t.clone();
        window.add_property_listener(Rc::new(move |_, name, old, new| {
            let old_new = |s: &str| println!("{} {s}  {old:?} --> {new:?}", t2.window_id);
            match name {
                "bounds" if t2.this.is_alive() => {
                    // component has its new bounds after layout
                    let t = t2.clone();
                    invoke_later(move || t.update_info());
                }
                "visible" | "active" | "maximized" | "iconified" | "fullScreen" => old_new(name),
                _ => {}
            }
        }));
        let t2 = t.clone();
        t.this.add_property_listener(Rc::new(move |_, name, _, _| {
            if name == "ancestor" {
                let t = t2.clone();
                invoke_later(move || t.update_info());
            }
        }));
        window::on_closing(window, move |_| {
            println!("{id} windowClosing");
            true
        });
        window::on_closed(window, move |_| println!("{id} windowClosed"));

        let content_pane = window::content_pane(window);
        let lafs: [(&str, fn() -> FlatLaf); 7] = [
            ("F1", FlatLightLaf::new),
            ("F2", FlatDarkLaf::new),
            ("F3", FlatIntelliJLaf::new),
            ("F4", FlatDarculaLaf::new),
            ("F5", FlatMacLightLaf::new),
            ("F6", FlatMacDarkLaf::new),
            ("F8", FlatTestLaf::new),
        ];
        for (key, laf) in lafs {
            register_key(content_pane, key, move || {
                invoke_later(move || {
                    laf().setup();
                    laf::update_ui();
                })
            });
        }
        t
    }

    fn update_info(&self) {
        if !self.this.is_alive() {
            return;
        }
        if self.this.window().is_some() {
            self.window.validate();
        }
        let screen_bounds = window::screen_bounds(Some(self.window));
        let window_bounds = self.window.bounds();
        let l = self.this.location_in_root();
        let client_bounds = Rectangle::new(window_bounds.x + l.x, window_bounds.y + l.y, self.this.width(), self.this.height());

        let mut rows = vec![
            ("Window bounds", bounds_to_string(window_bounds)),
            ("Client bounds", bounds_to_string(client_bounds)),
            ("Window / Panel gap", bounds_to_string(diff(window_bounds, client_bounds))),
        ];
        if window::is_maximized(self.window) {
            rows.push(("Screen / Window gap", bounds_to_string(diff(screen_bounds, window_bounds))));
        }
        rows.push(("", String::new()));
        if let Some(b) = window::maximized_bounds(self.window) {
            rows.push(("Maximized bounds", bounds_to_string(b)));
            rows.push(("", String::new()));
        }
        rows.push(("Screen bounds", bounds_to_string(screen_bounds)));
        rows.push(("Scale factor", format!("{}%", (window::scale_factor(self.window) * 100.0) as i32)));

        let rows: String = rows
            .iter()
            .map(|(key, value)| if key.is_empty() { "<tr><td></td><td></td></tr>".to_string() } else { format!("<tr><td>{key}:</td><td>{value}</td></tr>") })
            .collect();
        self.info.set_text(&format!("<html><style>td {{ padding: 0 10 0 0; }}</style><table>{rows}</table></html>"));
    }

    fn resizable_changed(&self) {
        self.window.set_prop("resizable", self.resizable_check_box.is_selected());
    }
    fn undecorated_changed(&self) {
        window::set_undecorated(self.window, self.undecorated_check_box.is_selected());
    }
    fn maximized_bounds_changed(&self) {
        if self.window.kind() == Kind::Frame {
            window::set_maximized_bounds(self.window, self.maximized_bounds_check_box.is_selected().then_some(Rectangle::new(50, 100, 1000, 700)));
            self.update_info();
        }
    }
    fn full_screen_changed(&self) {
        window::set_full_screen(self.window, self.full_screen_check_box.is_selected());
    }
    fn native_changed(&self) {
        laf::set_use_native_window_decorations(self.native_check_box.is_selected());
    }
    fn native2_changed(&self) {
        if let Some(rp) = window::root_pane(self.window) {
            rp.put_client_property(USE_WINDOW_DECORATIONS, self.native2_check_box.checked().map_or(Value::Null, Value::Bool));
        }
    }
    fn revalidate_layout(&self) {
        self.window.revalidate();
    }

    fn replace_root_pane(&self) {
        let w = self.window;
        // this component is removed
        invoke_later(move || {
            let rp = window::new_root_pane();
            let style = window::root_pane(w).map_or(window::decoration::NONE, |rp| rp.prop_int("windowDecorationStyle"));
            // do not dispose old root pane because the frame may still use its components
            window::set_root_pane(w, rp);
            rp.set_prop("windowDecorationStyle", style);
            window::content_pane(rp).add(FlatNativeWindowBorderTest::new(w).this);
            w.revalidate();
            w.repaint();
        });
    }

    fn open_dialog(&self) {
        show_dialog(self.window);
    }
    fn open_frame(&self) {
        show_frame();
    }
    fn hide_window(&self) {
        window::close(self.window);
        HIDDEN_WINDOWS.with(|h| h.borrow_mut().push(self.window));
    }
    fn show_hidden_window(&self) {
        if let Some(w) = HIDDEN_WINDOWS.with(|h| h.borrow_mut().pop()).filter(|w| w.is_alive()) {
            window::show(w);
        }
    }
    fn reopen(&self) {
        window::close(self.window);
        window::show(self.window);
    }
    fn reshow(&self) {
        let w = self.window;
        window::close(w);
        timer::start(100, None, move || window::show(w));
    }
    fn close(&self) {
        dispose(self.window);
    }
}

fn bounds_to_string(r: Rectangle) -> String {
    format!("{}, {}, {}, {}", r.x, r.y, r.width, r.height)
}
fn diff(r1: Rectangle, r2: Rectangle) -> Rectangle {
    Rectangle::new(r2.x - r1.x, r2.y - r1.y, (r1.x + r1.width) - (r2.x + r2.width), (r1.y + r1.height) - (r2.y + r2.height))
}
