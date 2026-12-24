//! Completions for text components: a port of [AutoComplete](https://github.com/bobbylight/AutoComplete) 3.3.1.
//!
//! ```no_run
//! use std::rc::Rc;
//! use flatlaf_rsyntaxtextarea::autocomplete::{AutoCompletion, Completion, DefaultCompletionProvider};
//! use flatlaf_rsyntaxtextarea::RSyntaxTextArea;
//!
//! let area = RSyntaxTextArea::new("", 20, 60);
//! let provider = DefaultCompletionProvider::with_words(["abstract", "assert", "boolean"]);
//! provider.add(Completion::shorthand("sysout", "System.out.println("));
//! AutoCompletion::new(Rc::new(provider)).install(area.component());
//! ```

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::document::{Document, DocumentEvent};
use flatlaf::swing::list::{configure_default_renderer, ListCellRenderer};
use flatlaf::swing::renderer::new_default_renderer;
use flatlaf::swing::text;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind};
use flatlaf::ui::timer::{invoke_later, Timer};
use flatlaf::ui::{self, focus, popup};
use flatlaf::{Color, Component, Dimension, Point, Rectangle, Value};

mod completion;
mod parameters;
mod popup_window;
mod provider;
mod renderer;

pub use completion::{Completion, CompletionKind, InsertionInfo, Parameter, TemplatePiece};
pub use parameters::{parameter_colors, set_parameter_colors, ParameterColors};
pub use provider::{tool_tip_supplier, CompletionProvider, DefaultCompletionProvider, LanguageAwareCompletionProvider, ParameterChoicesProvider, ParameterSyntax};
pub use renderer::{completion, value, CompletionCellRenderer};

use crate::RSyntaxTextArea;
use parameters::ParameterContext;
use popup_window::ChoicesWindow;

/// Whether the window with completions was shown or hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupEvent {
    Shown,
    Hidden,
}

/// Invoked with the address of a clicked link in a description and the completion that is described.
pub type LinkHandler = Rc<dyn Fn(&AutoCompletion, &str, &Rc<Completion>)>;
/// Returns the text to insert for a completion at an offset. The number of chars that are replaced is also given.
pub type ReplacementTextFunction = Rc<dyn Fn(&Completion, &Document, usize, usize) -> String>;
/// Returns another address for a link, or `None` for the original one.
pub type LinkRedirector = Rc<dyn Fn(&str) -> Option<String>>;
type PopupListener = Rc<dyn Fn(&AutoCompletion, PopupEvent)>;
type Trigger = Rc<dyn Fn(&AutoCompletion)>;

thread_local! {
    static REDIRECTOR: RefCell<Option<LinkRedirector>> = const { RefCell::new(None) };
}

/// Sets a function that can change the addresses of links in descriptions.
pub fn set_link_redirector(r: Option<LinkRedirector>) {
    REDIRECTOR.with(|d| *d.borrow_mut() = r);
}
fn redirect(url: &str) -> String {
    let r = REDIRECTOR.with(|r| r.borrow().clone());
    r.and_then(|r| r(url)).unwrap_or(url.into())
}

struct Data {
    provider: RefCell<Rc<dyn CompletionProvider>>,
    component: Cell<Option<Component>>,
    /// changed if this is installed or uninstalled; older listeners do nothing
    install_id: Cell<u64>,
    document: RefCell<Option<(Rc<Document>, u64, u64)>>,

    trigger_key: RefCell<KeyStroke>,
    trigger: RefCell<Option<Trigger>>,
    enabled: Cell<bool>,
    single_choices: Cell<bool>,
    auto_activation: Cell<bool>,
    auto_activation_delay: Cell<u64>,
    auto_activation_timer: Timer,
    show_description: Cell<bool>,
    hide_on_no_text: Cell<bool>,
    hide_on_provider_change: Cell<bool>,
    parameter_assistance: Cell<bool>,
    truncate_threshold: Cell<usize>,
    choices_size: Cell<Dimension>,
    description_size: Cell<Dimension>,
    description_color: Cell<Option<Color>>,
    renderer: RefCell<Option<ListCellRenderer>>,
    parameter_renderer: RefCell<Option<ListCellRenderer>>,
    link_handler: RefCell<Option<LinkHandler>>,
    replacement_text: RefCell<Option<ReplacementTextFunction>>,
    listeners: RefCell<Vec<PopupListener>>,

    window: RefCell<Option<Rc<ChoicesWindow>>>,
    /// line for which completions are shown
    line: Cell<usize>,
    refresh_pending: Cell<bool>,
    parameters: RefCell<Option<Rc<ParameterContext>>>,
}

/// Shows completions for a text component. Clones are the same object.
#[derive(Clone)]
pub struct AutoCompletion(Rc<Data>);

#[derive(Clone)]
struct WeakAutoCompletion(Weak<Data>);

impl WeakAutoCompletion {
    fn upgrade(&self) -> Option<AutoCompletion> {
        self.0.upgrade().map(AutoCompletion)
    }
}

macro_rules! options {
    ($($(#[$doc:meta])* $getter:ident, $setter:ident, $field:ident: $t:ty;)*) => {
        impl AutoCompletion {
            $(
                pub fn $getter(&self) -> $t {
                    self.0.$field.get()
                }
                $(#[$doc])*
                pub fn $setter(&self, v: $t) {
                    self.0.$field.set(v);
                }
            )*
        }
    };
}
options! {
    /// Whether a completion is inserted without asking if it is the only one. The default is true.
    is_auto_complete_single_choices, set_auto_complete_single_choices, single_choices: bool;
    /// Whether completions are shown automatically while typing. The provider decides for which chars. The default is false.
    is_auto_activation_enabled, set_auto_activation_enabled, auto_activation: bool;
    /// Delay in milliseconds until completions are shown automatically. The default is 200.
    auto_activation_delay, set_auto_activation_delay, auto_activation_delay: u64;
    /// Whether the window is hidden if there is no text for a completion. The default is true.
    is_hide_on_no_text, set_hide_on_no_text, hide_on_no_text: bool;
    /// Whether the window is hidden if the provider is changed. The default is true.
    is_hide_on_provider_change, set_hide_on_provider_change, hide_on_provider_change: bool;
    /// Whether the user is assisted with entering the parameters of functions and templates. The default is false.
    is_parameter_assistance_enabled, set_parameter_assistance_enabled, parameter_assistance: bool;
    /// Maximum length of the parameter list in tooltips. Only the current parameter is shown if it is longer. The default is 300.
    parameter_description_truncate_threshold, set_parameter_description_truncate_threshold, truncate_threshold: usize;
}

impl AutoCompletion {
    pub fn new(provider: Rc<dyn CompletionProvider>) -> AutoCompletion {
        AutoCompletion(Rc::new(Data {
            provider: RefCell::new(provider),
            component: Cell::default(),
            install_id: Cell::default(),
            document: RefCell::default(),
            trigger_key: RefCell::new(KeyStroke::parse("ctrl SPACE").expect("valid key")),
            trigger: RefCell::default(),
            enabled: Cell::new(true),
            single_choices: Cell::new(true),
            auto_activation: Cell::new(false),
            auto_activation_delay: Cell::new(200),
            auto_activation_timer: Timer::new(),
            show_description: Cell::new(false),
            hide_on_no_text: Cell::new(true),
            hide_on_provider_change: Cell::new(true),
            parameter_assistance: Cell::new(false),
            truncate_threshold: Cell::new(300),
            choices_size: Cell::new(Dimension::new(350, 200)),
            description_size: Cell::new(Dimension::new(350, 250)),
            description_color: Cell::default(),
            renderer: RefCell::default(),
            parameter_renderer: RefCell::default(),
            link_handler: RefCell::default(),
            replacement_text: RefCell::default(),
            listeners: RefCell::default(),
            window: RefCell::default(),
            line: Cell::default(),
            refresh_pending: Cell::default(),
            parameters: RefCell::default(),
        }))
    }
    fn downgrade(&self) -> WeakAutoCompletion {
        WeakAutoCompletion(Rc::downgrade(&self.0))
    }

    //---- installation ----

    /// Adds completions to a text component. This object lives at least as long as the component.
    pub fn install(&self, c: Component) {
        self.uninstall();
        self.0.component.set(Some(c));
        let id = self.0.install_id.get();
        let ac = self.clone();
        let installed = move || Some(ac.clone()).filter(|ac| ac.0.install_id.get() == id && c.is_alive());
        ui::add_event_handler(c, {
            let installed = installed.clone();
            Rc::new(move |_, e| installed().is_some_and(|ac| ac.handle_event(c, e)))
        });
        c.on_selection({
            let installed = installed.clone();
            move |_| {
                if let Some(ac) = installed() {
                    ac.caret_moved(c);
                }
            }
        });
        c.add_property_listener({
            let installed = installed.clone();
            Rc::new(move |_, name, _, _| {
                if name == "document" {
                    if let Some(ac) = installed() {
                        ac.hide_child_windows();
                        ac.listen_to_document(c);
                    }
                }
            })
        });
        // the component is not alive anymore
        let ac = self.clone();
        c.on_dispose(move || {
            if ac.0.install_id.get() == id {
                ac.uninstall();
            }
        });
        self.listen_to_document(c);
    }
    /// Removes the completions from the text component.
    pub fn uninstall(&self) {
        let d = &self.0;
        d.install_id.set(d.install_id.get() + 1);
        self.hide_child_windows();
        d.auto_activation_timer.stop();
        self.remove_document_listeners();
        if let Some(w) = d.window.take() {
            w.dispose();
        }
        d.component.set(None);
    }
    /// The text component to which this was added.
    pub fn text_component(&self) -> Option<Component> {
        self.0.component.get().filter(|c| c.is_alive())
    }
    fn remove_document_listeners(&self) {
        if let Some((doc, a, b)) = self.0.document.take() {
            doc.remove_listener(a);
            doc.remove_listener(b);
        }
    }
    fn listen_to_document(&self, c: Component) {
        self.remove_document_listeners();
        let Some(doc) = c.document() else { return };
        let weak = self.downgrade();
        // locations have to be updated before the caret is moved
        let first = doc.add_first_listener({
            let weak = weak.clone();
            Rc::new(move |e| {
                if let Some(p) = weak.upgrade().and_then(|ac| ac.parameters()) {
                    p.adjust(e);
                }
            })
        });
        let last = doc.add_listener(Rc::new(move |e| {
            if let Some(ac) = weak.upgrade() {
                ac.text_changed(c, e);
            }
        }));
        *self.0.document.borrow_mut() = Some((doc, first, last));
    }

    //---- options ----

    pub fn provider(&self) -> Rc<dyn CompletionProvider> {
        self.0.provider.borrow().clone()
    }
    pub fn set_provider(&self, provider: Rc<dyn CompletionProvider>) {
        *self.0.provider.borrow_mut() = provider;
        if self.is_hide_on_provider_change() {
            self.hide_popup();
        }
    }
    /// The provider of a completion.
    fn provider_of(&self, c: &Completion) -> Rc<dyn CompletionProvider> {
        c.provider().unwrap_or_else(|| self.provider())
    }
    pub fn trigger_key(&self) -> KeyStroke {
        self.0.trigger_key.borrow().clone()
    }
    /// Sets the key that shows completions, e.g. `ctrl SPACE`, which is the default.
    pub fn set_trigger_key(&self, key: &str) {
        *self.0.trigger_key.borrow_mut() = KeyStroke::parse(key).unwrap_or_else(|| panic!("invalid key stroke '{key}'"));
    }
    pub fn is_auto_complete_enabled(&self) -> bool {
        self.0.enabled.get()
    }
    pub fn set_auto_complete_enabled(&self, enabled: bool) {
        if self.0.enabled.replace(enabled) != enabled {
            self.hide_popup();
        }
    }
    pub fn is_showing_description_window(&self) -> bool {
        self.0.show_description.get()
    }
    /// Whether a window with the description of the selected completion is shown. The default is false.
    pub fn set_showing_description_window(&self, show: bool) {
        self.hide_popup();
        self.0.show_description.set(show);
    }
    /// Size of the window with completions (not scaled). The default is 350x200.
    pub fn set_choices_window_size(&self, size: Dimension) {
        self.0.choices_size.set(size);
        if let Some(w) = self.window() {
            w.set_size(size);
        }
    }
    pub fn description_window_size(&self) -> Dimension {
        self.0.description_size.get()
    }
    /// Size of the window with descriptions (not scaled). The default is 350x250.
    pub fn set_description_window_size(&self, size: Dimension) {
        self.0.description_size.set(size);
        if let Some(d) = self.window().and_then(|w| w.description.borrow().clone()) {
            d.set_size(size);
        }
    }
    pub fn description_window_color(&self) -> Option<Color> {
        self.0.description_color.get()
    }
    /// Background of the window with descriptions. The default is the background of tooltips.
    pub fn set_description_window_color(&self, color: Option<Color>) {
        self.0.description_color.set(color);
    }
    /// Sets how completions are shown; see [`CompletionCellRenderer`]. By default, only the text is shown.
    pub fn set_list_renderer(&self, r: Option<ListCellRenderer>) {
        self.hide_popup();
        *self.0.renderer.borrow_mut() = r;
        if let Some(w) = self.window() {
            w.list.set_list_renderer(Some(self.renderer()));
        }
    }
    /// Sets how the choices for parameters are shown.
    pub fn set_parameter_choices_renderer(&self, r: Option<ListCellRenderer>) {
        *self.0.parameter_renderer.borrow_mut() = r;
    }
    pub fn link_handler(&self) -> Option<LinkHandler> {
        self.0.link_handler.borrow().clone()
    }
    /// Sets a function that handles all links in descriptions. By default, addresses are shown in the browser of the system,
    /// and other links show the description of the completion with that name.
    pub fn set_link_handler(&self, h: Option<LinkHandler>) {
        *self.0.link_handler.borrow_mut() = h;
    }
    /// Sets a function that can change the text that is inserted.
    pub fn set_replacement_text_function(&self, f: Option<ReplacementTextFunction>) {
        *self.0.replacement_text.borrow_mut() = f;
    }
    /// Adds a function that is invoked after the window with completions was shown or hidden.
    pub fn on_popup(&self, l: impl Fn(&AutoCompletion, PopupEvent) + 'static) {
        self.0.listeners.borrow_mut().push(Rc::new(l));
    }
    fn fire(&self, e: PopupEvent) {
        let listeners = self.0.listeners.borrow().clone();
        for l in listeners {
            l(self, e);
        }
    }
    fn renderer(&self) -> ListCellRenderer {
        self.0.renderer.borrow().clone().unwrap_or_else(default_renderer)
    }
    fn parameter_renderer(&self) -> ListCellRenderer {
        self.0.parameter_renderer.borrow().clone().unwrap_or_else(default_renderer)
    }

    //---- windows ----

    fn window(&self) -> Option<Rc<ChoicesWindow>> {
        self.0.window.borrow().clone()
    }
    fn parameters(&self) -> Option<Rc<ParameterContext>> {
        self.0.parameters.borrow().clone()
    }
    pub fn is_popup_visible(&self) -> bool {
        self.window().is_some_and(|w| w.is_visible())
    }
    /// The window with completions if it is visible.
    pub fn popup(&self) -> Option<popup::Popup> {
        self.window().and_then(|w| w.popup())
    }
    /// The window with the description of a completion if it is visible.
    pub fn description_popup(&self) -> Option<popup::Popup> {
        self.window().and_then(|w| w.description.borrow().as_ref().and_then(|d| d.popup()))
    }
    /// HTML text of the visible description.
    pub fn description_text(&self) -> Option<String> {
        self.window().and_then(|w| w.description.borrow().as_ref().filter(|d| d.popup().is_some()).map(|d| d.pane.html()))
    }
    /// Shows the description of a completion, e.g. from a link handler. `anchor` is the name of a location in the text.
    pub fn show_description(&self, c: Rc<Completion>, anchor: Option<&str>) {
        if let Some(d) = self.window().and_then(|w| w.description.borrow().clone()) {
            d.show_later(c, anchor.map(Into::into), true);
        }
    }
    /// The completions that are currently shown.
    pub fn visible_completions(&self) -> Vec<Rc<Completion>> {
        self.window().filter(|w| w.is_visible()).map_or_else(Vec::new, |w| w.completions())
    }
    pub fn selected_completion(&self) -> Option<Rc<Completion>> {
        self.window().filter(|w| w.is_visible()).and_then(|w| w.selected())
    }
    /// Hides the window with completions. Returns whether it was visible.
    pub fn hide_popup(&self) -> bool {
        let Some(w) = self.window().filter(|w| w.is_visible()) else { return false };
        w.hide();
        self.fire(PopupEvent::Hidden);
        true
    }
    /// Hides all windows. Returns whether there was a visible one.
    pub fn hide_child_windows(&self) -> bool {
        let hidden = self.hide_popup();
        match self.parameters() {
            Some(p) => {
                p.deactivate();
                true
            }
            None => hidden,
        }
    }
    /// Whether the user currently enters the parameters of a function or template.
    pub fn is_entering_parameters(&self) -> bool {
        self.0.parameters.borrow().is_some()
    }
    /// Text of the tooltip with the parameters of a function (HTML), and the visible choices for the current parameter.
    pub fn parameter_info(&self) -> (Option<String>, Vec<Rc<Completion>>) {
        self.parameters().map_or_else(Default::default, |p| (p.tip_text(), p.visible_choices()))
    }

    //---- completions ----

    /// Same as pressing the trigger key.
    pub fn do_completion(&self) {
        if !self.is_auto_complete_enabled() {
            return;
        }
        let trigger = self.0.trigger.borrow().clone();
        match trigger {
            Some(t) => t(self),
            None => self.refresh(),
        }
    }
    /// Shows the completions for the text at the caret, or inserts the only one, or hides the window.
    fn refresh(&self) {
        self.0.refresh_pending.set(false);
        let Some(c) = self.text_component().filter(|c| c.is_editable() && c.is_enabled()) else { return };
        let (provider, visible) = (self.provider(), self.is_popup_visible());
        self.0.line.set(line_start(c));
        let text = provider.already_entered_text(c);
        if text.is_none() && !visible {
            return;
        }
        let no_text = text.is_none_or(|t| t.is_empty());
        if no_text && visible && self.is_hide_on_no_text() {
            self.hide_popup();
            return;
        }
        let completions = provider.completions(c);
        if completions.is_empty() {
            self.hide_popup();
        } else if completions.len() == 1 && !visible && !no_text && self.is_auto_complete_single_choices() {
            let ac = self.downgrade();
            invoke_later(move || {
                if let Some(ac) = ac.upgrade() {
                    ac.insert_completion(&completions[0]);
                }
            });
        } else {
            let w = self.window().unwrap_or_else(|| {
                let w = ChoicesWindow::new(self, self.0.choices_size.get(), self.renderer());
                *self.0.window.borrow_mut() = Some(w.clone());
                w
            });
            w.set_completions(completions);
            if !visible {
                w.show(c, caret_rect(c, c.caret_position()));
                self.fire(PopupEvent::Shown);
            }
        }
    }
    /// Updates the window after all other listeners were notified.
    fn refresh_later(&self) {
        if !self.0.refresh_pending.replace(true) {
            let ac = self.downgrade();
            invoke_later(move || {
                if let Some(ac) = ac.upgrade() {
                    ac.refresh_if_pending();
                }
            });
        }
    }
    fn refresh_if_pending(&self) {
        if self.0.refresh_pending.replace(false) && self.is_popup_visible() {
            self.refresh();
        }
    }
    /// Inserts the completion that is selected in the visible window.
    pub fn insert_selected_completion(&self) {
        self.refresh_if_pending();
        if let Some(c) = self.selected_completion() {
            self.insert_completion(&c);
        }
    }
    /// Replaces the already entered text with a completion.
    pub fn insert_completion(&self, completion: &Rc<Completion>) {
        self.insert(completion, false);
    }
    fn insert(&self, completion: &Rc<Completion>, typed_start: bool) {
        self.hide_popup();
        let (Some(c), provider) = (self.text_component(), self.provider_of(completion)) else { return };
        let Some(doc) = c.document() else { return };
        let dot = c.caret_position();
        let len = provider.already_entered_text(c).map_or(0, |t| t.chars().count()).min(dot);
        let f = self.0.replacement_text.borrow().clone();
        let text = f.map_or_else(|| completion.replacement_text().into(), |f| f(completion, &doc, dot - len, len));
        let assist = self.is_parameter_assistance_enabled() && completion.is_parameterized();
        doc.end_undo_merge();
        doc.as_one_edit(|| {
            c.select(dot - len, dot);
            replace_selection(c, &text);
            if assist {
                self.start_parameters(c, completion, provider, typed_start);
            } else if completion.is_template() {
                let info = insertion_info(c, completion);
                let start = c.selection_start();
                replace_selection(c, &info.text);
                c.set_caret_position(start + info.end);
            }
        });
        doc.end_undo_merge();
    }
    fn start_parameters(&self, c: Component, completion: &Rc<Completion>, provider: Rc<dyn CompletionProvider>, typed_start: bool) {
        if let Some(p) = self.parameters() {
            p.deactivate();
        }
        let mut completion = completion.clone();
        if completion.params().is_empty() && !completion.is_template() {
            let Some(s) = provider.parameter_syntax() else { return };
            let end = s.end.map(String::from).unwrap_or_default();
            replace_selection(c, &if typed_start { s.start.into() } else { format!("{}{end}", s.start) });
            if !typed_start {
                return;
            }
            // the user can still enter something between the brackets
            completion = Rc::new(Completion::template("", "", &format!("${{}}{end}${{cursor}}")));
        }
        let context = ParameterContext::start(self, c, completion, provider);
        *self.0.parameters.borrow_mut() = context.clone();
        if let Some(p) = context {
            p.show_windows();
        }
    }

    //---- events ----

    fn text_changed(&self, c: Component, e: &DocumentEvent) {
        if let Some(p) = self.parameters() {
            p.text_changed();
        }
        self.0.auto_activation_timer.stop();
        if e.inserted != 1 || !self.is_auto_complete_enabled() || !self.is_auto_activation_enabled() || self.is_popup_visible() {
            return;
        }
        // the text may be inserted by an application
        if focus::focus_owner() != Some(c) {
            return;
        }
        let ac = self.downgrade();
        let caret = e.offset + 1;
        invoke_later(move || {
            let Some(ac) = ac.upgrade().filter(|ac| ac.text_component() == Some(c)) else { return };
            if c.caret_position() != caret || !ac.provider().is_auto_activate_okay(c) {
                return;
            }
            let weak = ac.downgrade();
            ac.0.auto_activation_timer.start(ac.auto_activation_delay(), None, move || {
                if let Some(ac) = weak.upgrade().filter(|ac| !ac.is_popup_visible()) {
                    ac.do_completion();
                }
            });
        });
    }
    fn caret_moved(&self, c: Component) {
        self.0.auto_activation_timer.stop();
        if let Some(p) = self.parameters() {
            p.caret_moved();
        }
        if self.is_popup_visible() {
            if line_start(c) == self.0.line.get() {
                self.refresh_later();
            } else {
                self.hide_popup();
            }
        }
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Key(k) => self.handle_key(c, k),
            Event::Focus(f) if !f.gained => {
                self.0.auto_activation_timer.stop();
                // the focus may be moved temporarily
                let ac = self.downgrade();
                invoke_later(move || {
                    if focus::focus_owner() != Some(c) {
                        if let Some(ac) = ac.upgrade().filter(|ac| ac.text_component() == Some(c)) {
                            ac.hide_child_windows();
                        }
                    }
                });
                false
            }
            _ => false,
        }
    }
    fn handle_key(&self, c: Component, k: &KeyEvent) -> bool {
        if k.kind == KeyEventKind::Pressed && self.trigger_key().matches(k) && self.is_auto_complete_enabled() {
            self.do_completion();
            return true;
        }
        if self.is_popup_visible() && self.handle_popup_key(c, k) {
            return true;
        }
        self.parameters().is_some_and(|p| p.handle_key(k))
    }
    fn handle_popup_key(&self, c: Component, k: &KeyEvent) -> bool {
        if k.kind == KeyEventKind::Typed {
            let start = self.provider().parameter_syntax().map(|s| s.start);
            if start.is_none() || k.ch != start {
                return false;
            }
            // the name of the function is complete
            self.refresh_if_pending();
            let selected = self.selected_completion();
            self.hide_popup();
            return match selected.filter(|s| self.is_parameter_assistance_enabled() && s.is_parameterized() && !s.is_template()) {
                Some(s) => {
                    self.insert(&s, true);
                    true
                }
                None => false,
            };
        }
        if k.kind != KeyEventKind::Pressed || k.modifiers != 0 {
            return false;
        }
        let Some(w) = self.window() else { return false };
        let key = k.key.as_str();
        if matches!(key, "UP" | "DOWN" | "PAGE_UP" | "PAGE_DOWN" | "HOME" | "END") {
            self.refresh_if_pending();
            if !self.is_popup_visible() {
                return false;
            }
        }
        let (i, last) = (w.list.selected_index().unwrap_or(0), w.list.list_len().saturating_sub(1));
        match key {
            "ESCAPE" => {
                self.hide_popup();
            }
            "UP" => w.select(i.checked_sub(1).unwrap_or(last)),
            "DOWN" => w.select(if i >= last { 0 } else { i + 1 }),
            "PAGE_UP" => w.select(i.saturating_sub(w.visible_rows())),
            "PAGE_DOWN" => w.select((i + w.visible_rows()).min(last)),
            "HOME" => w.select(0),
            "END" => w.select(last),
            "LEFT" => c.set_caret_position(c.caret_position().saturating_sub(1)),
            "RIGHT" => c.set_caret_position((c.caret_position() + 1).min(c.document().map_or(0, |d| d.len()))),
            "ENTER" | "TAB" => {
                self.refresh_if_pending();
                if !self.is_popup_visible() {
                    return false;
                }
                self.insert_selected_completion();
            }
            _ => return false,
        }
        true
    }
}

/// Shows the text of a completion.
fn default_renderer() -> ListCellRenderer {
    let r = new_default_renderer();
    Rc::new(move |list, value, st| {
        let c = completion(value);
        configure_default_renderer(r, list, &Value::from(c.as_ref().map(|c| c.to_string()).unwrap_or_default().as_str()), st);
        r.set_icon(c.and_then(|c| c.icon()));
        r
    })
}

/// Offset of the line of the caret.
fn line_start(c: Component) -> usize {
    c.document().map_or(0, |d| d.line_at(c.caret_position()).0)
}
fn replace_selection(c: Component, text: &str) {
    match RSyntaxTextArea::of(c) {
        Some(a) => a.replace_selection(text),
        None => c.replace_selection(text),
    }
}
/// Location of a char relative to the window.
fn caret_rect(c: Component, offset: usize) -> Rectangle {
    let r = text::model_to_view(c, offset);
    let p = popup::to_window(c, Point::new(r.x, r.y));
    Rectangle::new(p.x, p.y, r.width, r.height)
}
fn insertion_info(c: Component, completion: &Completion) -> InsertionInfo {
    let start = c.selection_start();
    let line = c.document().map(|d| d.text_range(d.line_at(start).0, start)).unwrap_or_default();
    completion.insertion_info(&line, RSyntaxTextArea::of(c).filter(|a| a.are_tabs_emulated()).map(|a| a.tab_size()))
}

/// Has several providers. Pressing the trigger key again shows the completions of the next one.
#[derive(Clone)]
pub struct RoundRobinAutoCompletion {
    ac: AutoCompletion,
    providers: Rc<RefCell<Vec<Rc<dyn CompletionProvider>>>>,
}

impl std::ops::Deref for RoundRobinAutoCompletion {
    type Target = AutoCompletion;
    fn deref(&self) -> &AutoCompletion {
        &self.ac
    }
}

impl RoundRobinAutoCompletion {
    pub fn new(provider: Rc<dyn CompletionProvider>) -> RoundRobinAutoCompletion {
        let ac = AutoCompletion::new(provider.clone());
        ac.set_hide_on_provider_change(false);
        ac.set_hide_on_no_text(false);
        ac.set_auto_complete_single_choices(false);
        let providers = Rc::new(RefCell::new(vec![provider]));
        let (p, current) = (providers.clone(), Cell::new(0));
        *ac.0.trigger.borrow_mut() = Some(Rc::new(move |ac| {
            let providers = p.borrow().clone();
            let show = |i: usize| {
                current.set(i);
                ac.set_provider(providers[i].clone());
            };
            show(if ac.is_popup_visible() { (current.get() + 1) % providers.len() } else { 0 });
            // skip providers without completions
            for _ in 1..providers.len() {
                if ac.text_component().is_none_or(|c| !ac.provider().completions(c).is_empty()) {
                    break;
                }
                show((current.get() + 1) % providers.len());
            }
            ac.refresh();
        }));
        RoundRobinAutoCompletion { ac, providers }
    }
    /// Adds a provider at the end.
    pub fn add_provider(&self, p: Rc<dyn CompletionProvider>) {
        self.providers.borrow_mut().push(p);
    }
}
