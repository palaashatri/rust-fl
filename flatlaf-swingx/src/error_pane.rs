//! Shows information about an error (`JXErrorPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::icons::Icon;
use flatlaf::swing::html::{self, is_html};
use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::swing::{button, clipboard, window};
use flatlaf::ui::component::Kind;
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Component, Dimension, Rectangle};

use crate::error::{ErrorInfo, ErrorLevel, ErrorReporter};
use crate::strings::text;

struct Data {
    info: RefCell<ErrorInfo>,
    icon: Component,
    message: Component,
    message_scroll: Component,
    close: Component,
    report: Component,
    toggle: Component,
    details: Component,
    details_text: Component,
    custom_icon: RefCell<Option<Rc<dyn Icon>>>,
    reporter: RefCell<Option<Rc<dyn ErrorReporter>>>,
    fatal_action: RefCell<Option<Rc<dyn Fn()>>>,
    expanded: Cell<bool>,
}

component_type! {
    /// Shows a message about an error, and details on request (`JXErrorPane`). The error can be
    /// reported if there is a [reporter](JXErrorPane::set_reporter).
    JXErrorPane, Data
}

fn html_pane() -> Component {
    let c = Component::new(Kind::EditorPane);
    c.set_editable(false);
    c.set_opaque(false);
    c
}
/// Sets plain text or HTML.
fn set_content(c: Component, s: &str) {
    c.set_prop("contentType", if is_html(s) { "text/html" } else { "text/plain" });
    c.set_text(s);
}

impl JXErrorPane {
    pub fn new(info: ErrorInfo) -> JXErrorPane {
        let t = |k: &str| text(&format!("ErrorPane.{k}"));
        let c = Component::panel(MigLayout::new("insets 16 24 16 17,hidemode 3,gap 5 0", "[32]12[grow,fill]", "[][]6[grow,fill]"));
        let (message, details_text) = (html_pane(), html_pane());
        let message_scroll = Component::scroll_pane(message);
        message_scroll.set_border(None);
        message_scroll.set_opaque(false);
        let details = Component::panel(MigLayout::new("insets 0", "[grow,fill]", "[grow,fill]6[]"));
        let copy = Component::button(&t("copy"));
        let details_scroll = Component::scroll_pane(details_text);
        details_scroll.set_preferred_size(Some(Dimension::new(scale(300), scale(265))));
        details.add_to(details_scroll, "wrap");
        details.add_to(copy, "alignx right,growx 0");
        details.set_visible(false);
        let d = Data {
            info: RefCell::new(info),
            icon: Component::label(""),
            message,
            message_scroll,
            close: Component::button(&t("close")),
            report: Component::button(&t("report")),
            toggle: Component::button(&t("showDetails")),
            details,
            details_text,
            custom_icon: RefCell::default(),
            reporter: RefCell::default(),
            fatal_action: RefCell::default(),
            expanded: Cell::default(),
        };
        c.add_to(d.icon, "aligny top");
        c.add_to(d.message_scroll, "wrap");
        let buttons = Component::panel(MigLayout::new("insets 0,gap 5,hidemode 3,alignx right", "", ""));
        buttons.add(d.close);
        buttons.add_to(d.report, "sizegroup b");
        buttons.add_to(d.toggle, "sizegroup b");
        c.add_to(buttons, "cell 1 1");
        c.add_to(d.details, "cell 1 2");

        let on = |b: Component, f: fn(&JXErrorPane)| {
            b.on_action(move |_| {
                if let Some(p) = JXErrorPane::of(c) {
                    f(&p);
                }
            })
        };
        on(d.close, JXErrorPane::close);
        on(d.report, JXErrorPane::report);
        on(d.toggle, |p| p.set_expanded(!p.is_expanded()));
        on(copy, |p| clipboard::set_text(&p.details_as_text()));
        let p = JXErrorPane::attach(c, d);
        p.update();
        p
    }

    pub fn error_info(&self) -> ErrorInfo {
        self.data.info.borrow().clone()
    }
    pub fn set_error_info(&self, info: ErrorInfo) {
        *self.data.info.borrow_mut() = info;
        self.update();
    }
    /// Sets the icon; `None` for an icon that fits to the error level.
    pub fn set_icon(&self, icon: Option<Rc<dyn Icon>>) {
        *self.data.custom_icon.borrow_mut() = icon;
        self.update();
    }
    /// Shows a button for reporting the error if there is a reporter.
    pub fn set_reporter(&self, r: Option<Rc<dyn ErrorReporter>>) {
        *self.data.reporter.borrow_mut() = r;
        self.update();
    }
    /// Action of the button that replaces "Close" for fatal errors. By default, it ends the process.
    pub fn set_fatal_action(&self, f: impl Fn() + 'static) {
        *self.data.fatal_action.borrow_mut() = Some(Rc::new(f));
    }
    /// Sends the error to the reporter.
    pub fn report(&self) {
        let r = self.data.reporter.borrow().clone();
        if let Some(r) = r {
            r.report_error(&self.error_info());
        }
    }
    fn is_fatal(&self) -> bool {
        self.data.info.borrow().level == ErrorLevel::Fatal
    }
    fn close(&self) {
        if self.is_fatal() {
            let f = self.data.fatal_action.borrow().clone();
            match f {
                Some(f) => f(),
                None => std::process::exit(1),
            }
        }
        let mut c = Some(self.component);
        while let Some(x) = c {
            if x.kind() == Kind::InternalFrame {
                x.dispose();
                return;
            }
            c = x.parent();
        }
        if let Some(w) = self.component.window() {
            window::close(w);
        }
    }
    /// Whether details are shown.
    pub fn is_expanded(&self) -> bool {
        self.data.expanded.get()
    }
    /// Shows or hides details, and changes the height of the window.
    pub fn set_expanded(&self, v: bool) {
        let d = &self.data;
        if d.expanded.replace(v) == v {
            return;
        }
        let old = self.component.preferred_size().height;
        d.details.set_visible(v);
        d.toggle.set_text(&text(if v { "ErrorPane.hideDetails" } else { "ErrorPane.showDetails" }));
        self.component.revalidate();
        if let Some(w) = self.component.window() {
            w.set_size(w.width(), w.height() + self.component.preferred_size().height - old);
        }
    }
    fn update(&self) {
        let d = &self.data;
        let info = self.error_info();
        let key = match info.level {
            ErrorLevel::Fatal | ErrorLevel::Severe => "OptionPane.errorIcon",
            ErrorLevel::Warning => "OptionPane.warningIcon",
            _ => "OptionPane.informationIcon",
        };
        d.icon.set_icon(d.custom_icon.borrow().clone().or_else(|| ui_manager::get_icon(key)));
        let message = info.basic_message.as_deref().unwrap_or_default();
        let plain = || format!("<html>{}</html>", html::escape(message).replace('\n', "<br>"));
        set_content(d.message, &if is_html(message) { message.to_string() } else { plain() });
        // wrap long messages
        let i = d.message.insets();
        d.message.set_size(0, 0);
        let mut size = d.message.preferred_size();
        if size.width > scale(450) {
            d.message.set_size(scale(450), scale(1000));
            size = Dimension::new(scale(450), d.message.preferred_size().height);
        }
        let height = size.height.max(i.height()).clamp(scale(24), scale(300)) + scale(12);
        d.message_scroll.set_preferred_size(Some(Dimension::new(size.width.max(scale(313)), height)));
        let details = self.details_html();
        d.toggle.set_visible(details.is_some());
        if details.is_none() {
            self.set_expanded(false);
        }
        set_content(d.details_text, &details.unwrap_or_default());
        d.report.set_visible(d.reporter.borrow().is_some());
        d.close.set_text(&text(if self.is_fatal() { "ErrorPane.exit" } else { "ErrorPane.close" }));
        self.component.revalidate();
        self.component.repaint();
    }
    /// The details, or a description of the error if there are none.
    fn details_html(&self) -> Option<String> {
        let info = self.data.info.borrow();
        if let Some(s) = info.detailed_message.as_ref().filter(|s| !s.is_empty()) {
            return Some(if is_html(s) || !s.contains('<') { s.clone() } else { format!("<html>{s}</html>") });
        }
        info.error.as_ref()?;
        let t = |k: &str| text(&format!("ErrorPane.{k}"));
        let mut s = format!("<html><h2>{}</h2><hr>", html::escape(&info.title));
        let message = info.basic_message.as_deref().map(|m| if is_html(m) { html::to_text(m) } else { m.to_string() });
        for (name, value) in [("message", message), ("level", Some(info.level.name().to_string())), ("category", info.category.clone())] {
            if let Some(v) = value {
                s += &format!("<div><b>{}</b> {}</div>", t(name), html::escape(&v));
            }
        }
        s += &format!("<div><b>{}</b></div><pre>{}</pre></html>", t("error"), html::escape(&info.error_text()));
        Some(s)
    }
    /// The details as they are copied to the clipboard.
    pub fn details_as_text(&self) -> String {
        let s = self.details_html().unwrap_or_default();
        if is_html(&s) {
            html::to_text(&s)
        } else {
            s
        }
    }

    //---- windows ----

    fn title(&self) -> String {
        self.data.info.borrow().title.clone()
    }
    fn init_window(&self, w: Component, parent: Option<Component>) -> Component {
        window::set_content_pane(w, self.component);
        window::pack(w);
        window::set_location_relative_to(w, parent);
        if let Some(rp) = window::root_pane(w) {
            button::set_default_button(rp, Some(self.data.close));
        }
        w
    }
    /// Creates a modal dialog that shows the pane.
    pub fn create_dialog(&self, parent: Option<Component>) -> Component {
        self.init_window(window::dialog(parent.and_then(|p| p.window()), &self.title(), true), parent)
    }
    pub fn create_frame(&self, parent: Option<Component>) -> Component {
        self.init_window(window::frame(&self.title()), parent)
    }
    /// Creates an internal frame in the center of a desktop pane.
    pub fn create_internal_frame(&self, desktop: Component) -> Component {
        let f = Component::internal_frame(&self.title(), true, true, true, true);
        window::set_content_pane(f, self.component);
        desktop.add(f);
        let d = f.preferred_size();
        f.set_bounds(Rectangle::new((desktop.width() - d.width).max(0) / 2, (desktop.height() - d.height).max(0) / 2, d.width, d.height));
        window::move_to_front(f);
        f
    }
    /// Shows a modal dialog and returns the pane.
    pub fn show_dialog(parent: Option<Component>, info: ErrorInfo) -> JXErrorPane {
        let p = JXErrorPane::new(info);
        window::show(p.create_dialog(parent));
        p
    }
    pub fn show_frame(parent: Option<Component>, info: ErrorInfo) -> JXErrorPane {
        let p = JXErrorPane::new(info);
        window::show(p.create_frame(parent));
        p
    }
    pub fn show_internal_frame(desktop: Component, info: ErrorInfo) -> JXErrorPane {
        let p = JXErrorPane::new(info);
        p.create_internal_frame(desktop).set_visible(true);
        p
    }
}
