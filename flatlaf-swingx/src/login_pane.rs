//! Asks for user name and password (`JXLoginPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{Graphics2D, Image, Paint, Path2D, Shape};
use flatlaf::swing::layout::{BorderLayout, CardLayout};
use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::swing::{button, window};
use flatlaf::ui::border::FlatLineBorder;
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::focus;
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::{ui_manager, Color, Component, Dimension, Font, Insets};

use crate::auth::{Credentials, LoginEvent, LoginService, PasswordStore, UserNameStore};
use crate::strings::text;

/// State of a login (`JXLoginPane.Status`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginStatus {
    NotStarted,
    InProgress,
    Failed,
    Cancelled,
    Succeeded,
}

/// What is stored if the user wants that (`JXLoginPane.SaveMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveMode {
    None,
    UserName,
    Password,
    Both,
}

/// Text field, or combo box with known user names.
#[derive(Clone, Copy)]
struct NameField {
    component: Component,
    combo: bool,
}

impl NameField {
    fn text(&self) -> String {
        if self.combo {
            self.component.combo_editor().map(|e| e.text()).unwrap_or_default()
        } else {
            self.component.text()
        }
    }
    fn editor(&self) -> Component {
        if self.combo { self.component.combo_editor().unwrap_or(self.component) } else { self.component }
    }
}

struct Data {
    service: RefCell<Rc<LoginService>>,
    listener: Cell<u64>,
    passwords: RefCell<Option<Rc<dyn PasswordStore>>>,
    names: RefCell<Option<Rc<UserNameStore>>>,
    servers: RefCell<Vec<String>>,
    save_mode: Cell<SaveMode>,
    status: Cell<LoginStatus>,
    banner_text: RefCell<String>,
    banner_image: RefCell<Option<Image>>,
    banner: Component,
    cards: Component,
    card_layout: Rc<CardLayout>,
    fields: Component,
    message: Component,
    error: Component,
    name: Cell<NameField>,
    password: Component,
    server: Cell<Option<Component>>,
    remember: Component,
    caps_lock: Component,
    progress_message: Component,
}

component_type! {
    /// A panel for logging in (`JXLoginPane`). The [service](LoginService) checks user name and
    /// password.
    ///
    /// Fires [change listeners](Component::on_change) if the [status](JXLoginPane::status) was changed.
    JXLoginPane, Data
}

fn t(key: &str) -> String {
    text(&format!("LoginPane.{key}"))
}

impl JXLoginPane {
    /// Creates a pane that does not store user names and passwords.
    pub fn new(service: Rc<LoginService>) -> JXLoginPane {
        JXLoginPane::with(service, None, None, Vec::new())
    }
    /// The user can choose one of the `servers` if there are any.
    pub fn with(service: Rc<LoginService>, passwords: Option<Rc<dyn PasswordStore>>, names: Option<Rc<UserNameStore>>, servers: Vec<String>) -> JXLoginPane {
        let c = Component::panel(BorderLayout::new(0, 0));
        let banner = Component::panel(BorderLayout::new(0, 0));
        banner.set_preferred_size(Some(Dimension::new(scale(400), scale(60))));
        banner.set_painter(move |g, b| {
            if let Some(p) = JXLoginPane::of(c) {
                p.paint_banner(g, b);
            }
        });
        let label = || Component::label("");
        let password = Component::password_field("", 0);
        let mode = match (&passwords, &names) {
            (Some(_), Some(_)) => SaveMode::Both,
            (Some(_), None) => SaveMode::Password,
            (None, Some(_)) => SaveMode::UserName,
            _ => SaveMode::None,
        };
        let card_layout = CardLayout::new();
        let data = Data {
            listener: Cell::new(0),
            service: RefCell::new(service.clone()),
            passwords: RefCell::new(passwords),
            names: RefCell::new(names),
            servers: RefCell::new(servers),
            save_mode: Cell::new(mode),
            status: Cell::new(LoginStatus::NotStarted),
            banner_text: RefCell::new(t("banner")),
            banner_image: RefCell::default(),
            banner,
            cards: Component::panel(card_layout.clone()),
            card_layout,
            fields: Component::panel(MigLayout::new("insets 0 39 0 11,hidemode 3,gap 11 5", "[][grow,fill]", "")),
            message: label(),
            error: label(),
            name: Cell::new(NameField { component: Component::text_field("", 0), combo: false }),
            password,
            server: Cell::default(),
            remember: Component::check_box(""),
            caps_lock: label(),
            progress_message: Component::label(&t("wait")),
        };
        let d = &data;
        if let Some(f) = d.message.font() {
            d.message.set_font(Some(f.derive_style(Font::BOLD)));
        }
        d.error.set_visible(false);
        d.error.set_opaque(true);
        d.error.set_icon(Some(Rc::new(crate::icons::login_error_icon())));
        d.error.set_prop("verticalAlignment", flatlaf::swing::constants::TOP);
        d.error.set_prop("verticalTextPosition", flatlaf::swing::constants::TOP);
        d.error.set_text(&t("error"));

        let login = Component::panel(MigLayout::new("insets 0,hidemode 3,gap 0 0", "[grow,fill]", "[36]0[]9[]"));
        login.add_to(d.message, "cell 0 0,gapleft 12,gapright 11");
        login.add_to(d.fields, "cell 0 1");
        login.add_to(d.error, "cell 0 2,gapleft 36,gapright 11,wmin 0,hmin 80,width 353");
        let progress = Component::panel(MigLayout::new("insets 0 12 0 11,filly", "[grow,fill]", "push[]20[]20[]push"));
        let bar = Component::progress_bar(flatlaf::swing::constants::HORIZONTAL, 0, 100);
        bar.set_prop("indeterminate", true);
        let stop = Component::button(&t("stop"));
        progress.add_to(d.progress_message, "wrap");
        progress.add_to(bar, "gapleft 12,gapright 98,wrap");
        progress.add_to(stop, "alignx right,growx 0");
        d.cards.add_to(login, "login");
        d.cards.add_to(progress, "progress");
        c.add_with(d.banner, "North");
        c.add_with(d.cards, "Center");

        let pane = JXLoginPane::attach(c, data);
        stop.on_action(move |_| {
            if let Some(p) = JXLoginPane::of(c) {
                p.cancel_login();
            }
        });
        flatlaf::ui::add_event_handler(
            password,
            Rc::new(move |_, _| {
                if let Some(p) = JXLoginPane::of(c) {
                    p.update_caps_lock();
                }
                false
            }),
        );
        pane.rebuild();
        pane.set_login_service(service);
        let p = pane.clone();
        c.on_dispose(move || p.login_service().remove_listener(p.data.listener.get()));
        pane
    }

    /// Creates the fields, which depend on stores, servers and save mode.
    fn rebuild(&self) {
        let (d, c) = (&self.data, self.component);
        let (name, enabled) = (self.user_name(), self.is_user_name_enabled());
        for x in d.fields.children() {
            d.fields.remove(x);
        }
        let old = d.name.get().component;
        let names = d.names.borrow().as_ref().map(|n| n.user_names());
        let field = match names {
            Some(names) => {
                let combo = Component::combo_box(names);
                combo.set_editable(true);
                NameField { component: combo, combo: true }
            }
            None => NameField { component: Component::text_field("", 0), combo: false },
        };
        d.name.set(field);
        old.dispose();
        self.set_user_name(&name);
        self.set_user_name_enabled(enabled);
        // stored password of the user
        let load = move || {
            if let Some(p) = JXLoginPane::of(c) {
                p.load_password();
            }
        };
        field.editor().on_text_change(move |_| load());

        let add = |label: &str, field: Component, row: usize| {
            d.fields.add_to(Component::label(label), &format!("cell 0 {row}"));
            d.fields.add_to(field, &format!("cell 1 {row}"));
        };
        add(&t("name"), field.component, 0);
        add(&t("password"), d.password, 1);
        let servers = d.servers.borrow().clone();
        if let Some(old) = d.server.take() {
            old.dispose();
        }
        if !servers.is_empty() {
            let current = self.login_service().server();
            let combo = Component::combo_box(servers.clone());
            let i = servers.iter().position(|s| Some(s) == current.as_ref()).unwrap_or(0);
            combo.set_selected_index(Some(i));
            self.login_service().set_server(Some(&servers[i]));
            combo.on_action(move |_| {
                if let Some(p) = JXLoginPane::of(c) {
                    p.login_service().set_server(p.server().as_deref());
                    p.load_password();
                }
            });
            d.server.set(Some(combo));
            add(&t("server"), combo, 2);
        }
        d.fields.add_to(d.remember, "cell 0 3 2 1");
        d.fields.add_to(d.caps_lock, "cell 0 4 2 1,hmin 17");
        let mode = d.save_mode.get();
        d.remember.set_visible(mode != SaveMode::None);
        d.remember.set_text(&t(match mode {
            SaveMode::UserName => "rememberName",
            SaveMode::Both => "rememberBoth",
            _ => "rememberPassword",
        }));
        c.revalidate();
        self.load_password();
    }
    fn update_caps_lock(&self) {
        let s = if focus::is_caps_lock_on() { t("capsLock") } else { String::new() };
        if self.data.caps_lock.text() != s {
            self.data.caps_lock.set_text(&s);
        }
    }
    fn load_password(&self) {
        let store = self.data.passwords.borrow().clone();
        if let Some(p) = store.and_then(|s| s.get(&self.user_name(), self.server().as_deref())) {
            self.set_password(&p);
            self.data.remember.set_selected(true);
        }
    }

    //---- properties ----

    pub fn login_service(&self) -> Rc<LoginService> {
        self.data.service.borrow().clone()
    }
    pub fn set_login_service(&self, s: Rc<LoginService>) {
        self.login_service().remove_listener(self.data.listener.get());
        let c = self.component;
        self.data.listener.set(s.add_listener(move |e| {
            if let Some(p) = c.is_alive().then(|| JXLoginPane::of(c)).flatten() {
                p.login_event(e);
            }
        }));
        *self.data.service.borrow_mut() = s;
    }
    pub fn set_password_store(&self, s: Option<Rc<dyn PasswordStore>>) {
        *self.data.passwords.borrow_mut() = s;
        self.load_password();
    }
    /// The user can choose one of the stored names.
    pub fn set_user_name_store(&self, s: Option<Rc<UserNameStore>>) {
        *self.data.names.borrow_mut() = s;
        self.rebuild();
    }
    pub fn servers(&self) -> Vec<String> {
        self.data.servers.borrow().clone()
    }
    pub fn set_servers(&self, s: Vec<String>) {
        *self.data.servers.borrow_mut() = s;
        self.rebuild();
    }
    /// The chosen server.
    pub fn server(&self) -> Option<String> {
        let i = self.data.server.get()?.selected_index()?;
        self.data.servers.borrow().get(i).cloned()
    }
    pub fn save_mode(&self) -> SaveMode {
        self.data.save_mode.get()
    }
    pub fn set_save_mode(&self, m: SaveMode) {
        self.data.save_mode.set(m);
        self.rebuild();
    }
    /// Whether the user wants to store name or password.
    pub fn is_remember(&self) -> bool {
        self.data.remember.is_selected() && self.save_mode() != SaveMode::None
    }
    pub fn set_remember(&self, v: bool) {
        self.data.remember.set_selected(v);
    }
    pub fn user_name(&self) -> String {
        self.data.name.get().text()
    }
    pub fn set_user_name(&self, s: &str) {
        self.data.name.get().editor().set_text(s);
    }
    pub fn is_user_name_enabled(&self) -> bool {
        self.data.name.get().component.is_enabled()
    }
    pub fn set_user_name_enabled(&self, v: bool) {
        self.data.name.get().component.set_enabled(v);
    }
    pub fn password(&self) -> String {
        self.data.password.text()
    }
    pub fn set_password(&self, s: &str) {
        self.data.password.set_text(s);
    }
    pub fn message(&self) -> String {
        self.data.message.text()
    }
    /// Text above the fields.
    pub fn set_message(&self, s: &str) {
        self.data.message.set_text(s);
    }
    pub fn error_message(&self) -> String {
        self.data.error.text()
    }
    /// Text or HTML that is shown if logging in has failed.
    pub fn set_error_message(&self, s: &str) {
        self.data.error.set_text(s);
    }
    pub fn banner_text(&self) -> String {
        self.data.banner_text.borrow().clone()
    }
    pub fn set_banner_text(&self, s: &str) {
        *self.data.banner_text.borrow_mut() = s.to_string();
        self.data.banner.repaint();
    }
    /// Sets an image that replaces the banner with text.
    pub fn set_banner(&self, i: Option<Image>) {
        let size = i.as_ref().map_or(Dimension::new(400, 60), |i| Dimension::new(i.width() as i32, i.height() as i32));
        self.data.banner.set_preferred_size(Some(Dimension::new(scale(size.width), scale(size.height))));
        *self.data.banner_image.borrow_mut() = i;
        self.component.revalidate();
        self.data.banner.repaint();
    }
    pub fn is_caps_lock_on(&self) -> bool {
        focus::is_caps_lock_on()
    }

    //---- login ----

    pub fn status(&self) -> LoginStatus {
        self.data.status.get()
    }
    /// Checks user name and password.
    pub fn start_login(&self) {
        if self.status() == LoginStatus::InProgress {
            return;
        }
        let c = Credentials { user_name: self.user_name(), password: self.password(), server: self.server() };
        self.login_service().start_authentication(c);
    }
    /// Cancels a running login.
    pub fn cancel_login(&self) {
        self.login_service().cancel_authentication();
    }
    fn login_event(&self, e: &LoginEvent) {
        match e {
            LoginEvent::Started => self.set_status(LoginStatus::InProgress),
            LoginEvent::Canceled => self.set_status(LoginStatus::Cancelled),
            LoginEvent::Failed(_) => self.set_status(LoginStatus::Failed),
            LoginEvent::Succeeded => {
                self.store();
                self.set_status(LoginStatus::Succeeded);
            }
        }
    }
    fn set_status(&self, s: LoginStatus) {
        let d = &self.data;
        if d.status.replace(s) == s {
            return;
        }
        if s == LoginStatus::Failed {
            let bg = ui_manager::get_color("Panel.background").unwrap_or(Color::WHITE);
            let color = if flatlaf::laf::is_laf_dark() { crate::paint_utils::interpolate(bg, Color::rgb(255, 0, 0), 0.2) } else { Color::rgb(255, 215, 215) };
            d.error.set_background(Some(color));
            d.error.set_border(Some(Rc::new(FlatLineBorder::simple(Insets::new(5, 8, 5, 5), Color::rgb(110, 110, 110)))));
        }
        let was_visible = d.error.is_visible();
        d.error.set_visible(s == LoginStatus::Failed);
        d.card_layout.show(d.cards, if s == LoginStatus::InProgress { "progress" } else { "login" });
        if s == LoginStatus::Failed {
            d.password.request_focus();
            d.password.select_all();
        }
        if was_visible != d.error.is_visible() {
            self.component.revalidate();
            if let Some(w) = self.component.window() {
                window::pack(w);
            }
        }
        self.component.fire(ListenerKind::Change);
    }
    /// Stores or removes name and password.
    fn store(&self) {
        let (mode, remember, user) = (self.save_mode(), self.is_remember(), self.user_name());
        if user.trim().is_empty() {
            return;
        }
        if let Some(n) = self.data.names.borrow().as_ref().filter(|_| matches!(mode, SaveMode::UserName | SaveMode::Both)) {
            if remember {
                n.add(&user);
            } else {
                n.remove(&user);
            }
            let _ = n.save();
        }
        if let Some(p) = self.data.passwords.borrow().as_ref().filter(|_| matches!(mode, SaveMode::Password | SaveMode::Both)) {
            if remember {
                p.set(&user, self.server().as_deref(), &self.password());
            } else {
                p.remove(&user);
            }
        }
    }

    //---- banner ----

    fn paint_banner(&self, g: &mut Graphics2D, b: Component) {
        let (w, h) = (b.width() as f32, b.height() as f32);
        if let Some(i) = &*self.data.banner_image.borrow() {
            let (iw, ih) = (scale(i.width() as i32) as f32, scale(i.height() as i32) as f32);
            g.draw_image_scaled(i, (w - iw) / 2.0, (h - ih) / 2.0, iw, ih);
            return;
        }
        let gray = |v: u8| Color::rgb(v, v, v);
        g.set_antialiasing(true);
        g.set_color(gray(128));
        g.fill_rect(0, 0, b.width(), b.height());
        let mut wave = Path2D::new();
        wave.move_to(0.0, h * 0.6);
        wave.curve_to(w * 0.375, h * 1.33, w * 0.625, h * -0.42, w, h * 0.75);
        wave.line_to(w, h);
        wave.line_to(0.0, h);
        wave.close();
        g.set_paint(Paint::vertical_gradient(gray(170), h * 0.33, gray(128), h));
        g.fill(&Shape::Path(wave));
        if let Some(f) = b.font() {
            let f = f.derive_size(scale_f(36.0));
            g.set_font(&f);
            g.set_color(Color::WHITE);
            g.draw_string(&self.data.banner_text.borrow(), scale_f(20.0), h * 0.75);
        }
    }

    //---- windows ----

    fn init_window(&self, w: Component, parent: Option<Component>, on_close: impl FnOnce(LoginStatus) + 'static) -> Component {
        let (login, cancel) = (Component::button(&t("login")), Component::button(&t("cancel")));
        let buttons = Component::panel(MigLayout::new("insets 5 0 12 11,gap 5,alignx right", "[sizegroup b,fill][sizegroup b,fill]", "[]"));
        buttons.add(login);
        buttons.add(cancel);
        let content = window::content_pane(w);
        content.add_with(self.component, "Center");
        content.add_with(buttons, "South");
        w.set_prop("resizable", false);
        if let Some(rp) = window::root_pane(w) {
            button::set_default_button(rp, Some(login));
        }
        let c = self.component;
        login.on_action(move |_| {
            if let Some(p) = JXLoginPane::of(c) {
                p.start_login();
            }
        });
        cancel.on_action(move |_| {
            if let Some(p) = JXLoginPane::of(c) {
                p.cancel_login();
                p.set_status(LoginStatus::Cancelled);
            }
            window::close(w);
        });
        self.component.on_change(move |c| {
            let Some(p) = JXLoginPane::of(c) else { return };
            login.set_enabled(p.status() != LoginStatus::InProgress);
            if p.status() == LoginStatus::Succeeded {
                window::close(w);
            }
        });
        let (on_close, this) = (Cell::new(Some(on_close)), self.clone());
        window::on_closed(w, move |_| {
            if let Some(f) = on_close.take() {
                // closing the window cancels the login
                f(match this.status() {
                    LoginStatus::Succeeded => LoginStatus::Succeeded,
                    _ => LoginStatus::Cancelled,
                });
            }
        });
        window::pack(w);
        window::set_location_relative_to(w, parent);
        window::show(w);
        if self.user_name().is_empty() { self.data.name.get().editor() } else { self.data.password }.request_focus();
        w
    }
    /// Shows a modal dialog. `on_close` gets [`LoginStatus::Succeeded`] or [`LoginStatus::Cancelled`].
    pub fn show_dialog(&self, parent: Option<Component>, on_close: impl FnOnce(LoginStatus) + 'static) -> Component {
        self.init_window(window::dialog(parent.and_then(|p| p.window()), &t("title"), true), parent, on_close)
    }
    /// Shows a frame. `on_close` gets [`LoginStatus::Succeeded`] or [`LoginStatus::Cancelled`].
    pub fn show_frame(&self, on_close: impl FnOnce(LoginStatus) + 'static) -> Component {
        self.init_window(window::frame(&t("title")), None, on_close)
    }
}
