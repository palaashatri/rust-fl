//! Dialogs with banner and buttons, and dialogs with several pages (package `com.jidesoft.dialog`).

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Paint;
use flatlaf::icons::Icon;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::button::set_default_button;
use flatlaf::swing::layout::{BorderLayout, CardLayout};
use flatlaf::swing::list::configure_default_renderer;
use flatlaf::swing::option_pane::{self, Message};
use flatlaf::swing::selection::SelectionMode;
use flatlaf::swing::tree::{configure_default_renderer as configure_default_tree_renderer, DefaultTreeModel, NodeId};
use flatlaf::swing::{scroll, window};
use flatlaf::swing::constants::{BOTTOM, CENTER, TOP, TRAILING};
use flatlaf::ui::add_event_handler;
use flatlaf::ui::border::EmptyBorder;
use flatlaf::ui::component::SizeKind;
use flatlaf::ui::event::Event;
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension, Font, Insets, Value};

use crate::{button_names, fill_gradient, side, ButtonEvent, ButtonPanel, ButtonType, ButtonStyle, JideButton, MultilineLabel, PartialLineBorder, SizeConstraint};

//---- BannerPanel ----

struct BannerData {
    title: Component,
    subtitle: MultilineLabel,
    icon: Cell<Component>,
    background: RefCell<Option<Paint>>,
    title_font: RefCell<Option<Font>>,
}

component_type! {
    /// Panel at the top of a dialog that shows a title, a description and an icon.
    BannerPanel, BannerData
}

impl BannerPanel {
    pub fn new(title: &str, subtitle: &str) -> BannerPanel {
        let c = Component::panel(BorderLayout::new(5, 0));
        let text = Component::panel(BorderLayout::new(0, 5));
        text.set_opaque(false);
        text.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(3, 10, 2, 10)))));
        let t = Component::label(title);
        text.add_to(t, "North");
        let subtitle = MultilineLabel::new(subtitle);
        subtitle.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 20, 0, 0)))));
        text.add_to(subtitle.component(), "Center");
        let sub = subtitle.component();
        // the subtitle shall not be wrapped if it is short
        text.set_size_filter(move |t, kind, d| {
            let width = sub.font_metrics().string_width(&sub.text()) + sub.insets().width() + t.insets().width() + 1;
            if kind == SizeKind::Preferred { Dimension::new(d.width.max(width.min(scale(400))), d.height) } else { d }
        });
        c.add_to(text, "Center");
        let icon = Component::label("");
        icon.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(5, 5, 5, 5)))));
        c.add_to(icon, "After");
        let b = BannerPanel::attach(c, BannerData { title: t, subtitle, icon: Cell::new(icon), background: RefCell::default(), title_font: RefCell::default() });
        b.update_font();
        // the font depends on the theme
        c.add_property_listener(Rc::new(|c, name, _, _| {
            if name == "UI" {
                if let Some(b) = BannerPanel::of(c) {
                    b.update_font();
                }
            }
        }));
        c.set_painter(|g, c| {
            let Some(b) = BannerPanel::of(c) else { return };
            let paint = b.data.background.borrow().clone();
            if let Some(p) = paint {
                g.set_paint(p);
                g.fill_rect(0, 0, c.width(), c.height());
            }
        });
        b
    }
    fn update_font(&self) {
        let font = self.data.title_font.borrow().clone().or_else(|| ui_manager::get_font("Label.font").map(|f| f.derive(Font::BOLD, f.size2d() + scale(2) as f32)));
        self.data.title.set_font(font);
    }
    pub fn title(&self) -> String {
        self.data.title.text()
    }
    pub fn set_title(&self, t: &str) {
        self.data.title.set_text(t);
    }
    pub fn subtitle(&self) -> String {
        self.data.subtitle.text()
    }
    pub fn set_subtitle(&self, t: &str) {
        self.data.subtitle.set_text(t);
    }
    pub fn set_title_font(&self, f: Option<Font>) {
        *self.data.title_font.borrow_mut() = f;
        self.update_font();
    }
    pub fn set_subtitle_font(&self, f: Option<Font>) {
        self.data.subtitle.set_font(f);
    }
    pub fn set_title_color(&self, c: Option<Color>) {
        self.data.title.set_foreground(c);
    }
    pub fn set_subtitle_color(&self, c: Option<Color>) {
        self.data.subtitle.set_foreground(c);
    }
    /// Unscaled space before the subtitle; default is 20.
    pub fn set_subtitle_indent(&self, indent: i32) {
        self.data.subtitle.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, indent, 0, 0)))));
    }
    pub fn set_icon(&self, icon: Option<Rc<dyn Icon>>) {
        self.data.icon.get().set_icon(icon);
    }
    /// The component that shows the icon.
    pub fn icon_component(&self) -> Component {
        self.data.icon.get()
    }
    pub fn set_icon_component(&self, icon: Component) {
        self.component.remove(self.data.icon.replace(icon));
        self.component.add_to(icon, "After");
        self.component.revalidate();
    }
    /// Places the icon at another side: `North`, `South`, `Before` or `After` (default).
    pub fn set_icon_location(&self, side: &str) {
        let icon = self.data.icon.get();
        self.component.remove(icon);
        self.component.add_to(icon, side);
        self.component.revalidate();
    }
    pub fn set_background_paint(&self, p: Option<Paint>) {
        *self.data.background.borrow_mut() = p;
        self.component.repaint();
    }
    /// Paints a gradient as background.
    pub fn set_gradient(&self, start: Color, end: Color, vertical: bool) {
        self.component.set_painter(move |g, c| fill_gradient(g, flatlaf::Rectangle::new(0, 0, c.width(), c.height()), start, end, vertical));
        self.component.repaint();
    }
}

//---- StandardDialog ----

/// How a dialog was closed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogResult {
    #[default]
    Cancelled,
    Affirmed,
    Other(i32),
}

type Action = Rc<dyn Fn()>;

struct PaneData {
    banner: Cell<Option<Component>>,
    content: Component,
    buttons: Option<ButtonPanel>,
    initial_focus: Cell<Option<Component>>,
    cancel: RefCell<Option<Action>>,
    default: RefCell<Option<Action>>,
}

component_type! {
    /// Panel with a banner, contents and buttons.
    StandardDialogPane, PaneData
}

impl StandardDialogPane {
    pub fn new(banner: Option<Component>, content: Component, buttons: Option<ButtonPanel>) -> StandardDialogPane {
        let c = Component::panel(BorderLayout::new(0, 0));
        c.add_to(content, "Center");
        if let Some(b) = banner {
            c.add_to(b, "North");
        }
        if let Some(b) = &buttons {
            c.add_to(b.component(), if matches!(b.alignment(), crate::side::EAST | crate::side::WEST) { "After" } else { "South" });
        }
        let p = StandardDialogPane::attach(c, PaneData { banner: Cell::new(banner), content, buttons, initial_focus: Cell::new(None), cancel: RefCell::default(), default: RefCell::default() });
        let (escape, enter) = (KeyStroke::parse("ESCAPE"), KeyStroke::parse("ENTER"));
        // invoked after the focused component
        add_event_handler(
            c,
            Rc::new(move |c, e| {
                let (Event::Key(k), Some(p)) = (e, StandardDialogPane::of(c)) else { return false };
                let action = if escape.as_ref().is_some_and(|s| s.matches(k)) {
                    p.data.cancel.borrow().clone()
                } else if enter.as_ref().is_some_and(|s| s.matches(k)) {
                    p.data.default.borrow().clone()
                } else {
                    None
                };
                action.map(|a| a()).is_some()
            }),
        );
        p
    }
    pub fn banner_panel(&self) -> Option<Component> {
        self.data.banner.get()
    }
    pub fn content_panel(&self) -> Component {
        self.data.content
    }
    pub fn button_panel(&self) -> Option<ButtonPanel> {
        self.data.buttons.clone()
    }
    /// Component that is focused when the dialog is shown.
    pub fn initial_focused_component(&self) -> Option<Component> {
        self.data.initial_focus.get()
    }
    pub fn set_initial_focused_component(&self, c: Component) {
        self.data.initial_focus.set(Some(c));
    }
    /// Invoked if the user presses the Escape key.
    pub fn set_default_cancel_action(&self, f: impl Fn() + 'static) {
        *self.data.cancel.borrow_mut() = Some(Rc::new(f));
    }
    /// Invoked if the user presses the Enter key, and the focused component does not use it.
    pub fn set_default_action(&self, f: impl Fn() + 'static) {
        *self.data.default.borrow_mut() = Some(Rc::new(f));
    }
}

#[derive(Default)]
struct DialogData {
    pane: OnceCell<StandardDialogPane>,
    result: Cell<DialogResult>,
}

component_type! {
    /// A dialog with a [`StandardDialogPane`]. The component is the window.
    StandardDialog, DialogData
}

impl StandardDialog {
    pub fn new(owner: Option<Component>, title: &str, modal: bool, pane: StandardDialogPane) -> StandardDialog {
        let w = window::dialog(owner, title, modal);
        let content = window::content_pane(w);
        content.set_layout(Some(BorderLayout::new(0, 0)));
        content.add_to(pane.component(), "Center");
        let d = StandardDialog::attach(w, DialogData { pane: OnceCell::from(pane.clone()), result: Cell::default() });
        // buttons with standard names close the dialog
        if let Some(b) = pane.button_panel() {
            for (name, result) in [(button_names::OK, DialogResult::Affirmed), (button_names::CANCEL, DialogResult::Cancelled), (button_names::CLOSE, DialogResult::Cancelled)] {
                if let Some(b) = b.button_by_name(name) {
                    b.on_action(move |_| {
                        if let Some(d) = StandardDialog::of(w) {
                            d.close(result);
                        }
                    });
                }
            }
            if let Some(ok) = b.button_by_name(button_names::OK) {
                set_default_button(w, Some(ok));
            }
        }
        if pane.data.cancel.borrow().is_none() {
            pane.set_default_cancel_action(move || {
                if let Some(d) = StandardDialog::of(w) {
                    d.close(DialogResult::Cancelled);
                }
            });
        }
        d
    }
    /// Panel with the buttons OK and Cancel.
    pub fn ok_cancel_button_panel() -> ButtonPanel {
        let p = ButtonPanel::new(TRAILING);
        p.add_button(button_names::button(button_names::OK), ButtonType::Affirmative);
        p.add_button(button_names::button(button_names::CANCEL), ButtonType::Cancel);
        p
    }
    pub fn pane(&self) -> StandardDialogPane {
        self.data.pane.get().expect("set in new()").clone()
    }
    pub fn dialog_result(&self) -> DialogResult {
        self.data.result.get()
    }
    pub fn set_dialog_result(&self, r: DialogResult) {
        self.data.result.set(r);
    }
    /// Shows the dialog in the center of its owner. The function returns immediately.
    /// Uses the preferred size if the size was not set.
    pub fn show(&self) {
        let w = self.component;
        if w.width() == 0 || w.height() == 0 {
            window::pack(w);
        }
        window::set_location_relative_to(w, window::owner(w));
        self.data.result.set(DialogResult::Cancelled);
        window::show(w);
        if let Some(c) = self.pane().initial_focused_component() {
            c.request_focus();
        }
    }
    /// Closes the dialog. Use [`window::on_closed`] to get notified.
    pub fn close(&self, result: DialogResult) {
        self.data.result.set(result);
        window::close(self.component);
    }
}

//---- pages ----

/// Event of a [`DialogPage`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageEvent {
    Opened,
    /// Listeners may call [`DialogPage::set_allow_closing`] to keep the page open.
    Closing,
    Closed,
}

type PageListener = Rc<dyn Fn(&DialogPage, PageEvent)>;
type ButtonListener = Rc<dyn Fn(&str, ButtonEvent)>;
type PageInit = Box<dyn FnOnce(&DialogPage)>;

struct PageData {
    title: RefCell<String>,
    description: RefCell<String>,
    icon: RefCell<Option<Rc<dyn Icon>>>,
    parent: RefCell<Option<DialogPage>>,
    enabled: Cell<bool>,
    allow_closing: Cell<bool>,
    init: Cell<Option<PageInit>>,
    listeners: RefCell<Vec<PageListener>>,
    button_listeners: RefCell<Vec<ButtonListener>>,
    default_focus: Cell<Option<Component>>,
}

component_type! {
    /// A page of a [`MultiplePageDialog`] (`AbstractDialogPage`). The component is a panel for the contents.
    DialogPage, PageData
}

impl DialogPage {
    pub fn new(title: &str) -> DialogPage {
        let data = PageData {
            title: RefCell::new(title.to_string()),
            description: RefCell::default(),
            icon: RefCell::default(),
            parent: RefCell::default(),
            enabled: Cell::new(true),
            allow_closing: Cell::new(true),
            init: Cell::new(None),
            listeners: RefCell::default(),
            button_listeners: RefCell::default(),
            default_focus: Cell::new(None),
        };
        DialogPage::attach(Component::panel(BorderLayout::new(0, 0)), data)
    }
    /// Creates a page whose contents are created when the page is shown for the first time (`Laziness`).
    pub fn lazy(title: &str, init: impl FnOnce(&DialogPage) + 'static) -> DialogPage {
        let p = DialogPage::new(title);
        p.data.init.set(Some(Box::new(init)));
        p
    }
    /// A page below this page.
    pub fn with_parent(self, parent: DialogPage) -> DialogPage {
        *self.data.parent.borrow_mut() = Some(parent);
        self
    }
    pub fn with_icon(self, icon: Rc<dyn Icon>) -> DialogPage {
        *self.data.icon.borrow_mut() = Some(icon);
        self
    }
    /// The description is used as tooltip of the button for the page.
    pub fn with_description(self, d: &str) -> DialogPage {
        *self.data.description.borrow_mut() = d.to_string();
        self
    }
    /// Invokes the function for creating the contents if not yet done.
    pub fn initialize(&self) {
        if let Some(f) = self.data.init.take() {
            f(self);
            self.component.revalidate();
        }
    }
    pub fn title(&self) -> String {
        self.data.title.borrow().clone()
    }
    pub fn description(&self) -> String {
        self.data.description.borrow().clone()
    }
    pub fn icon(&self) -> Option<Rc<dyn Icon>> {
        self.data.icon.borrow().clone()
    }
    pub fn parent_page(&self) -> Option<DialogPage> {
        self.data.parent.borrow().clone()
    }
    /// Titles of the parent pages and the title, separated by dots. Identifies the page in a [`PageList`].
    pub fn full_title(&self) -> String {
        match self.parent_page() {
            Some(p) => format!("{}.{}", p.full_title(), self.title()),
            None => self.title(),
        }
    }
    /// Disabled pages cannot be selected.
    pub fn is_page_enabled(&self) -> bool {
        self.data.enabled.get()
    }
    pub fn set_page_enabled(&self, v: bool) {
        let old = self.data.enabled.replace(v);
        self.component.fire_property_change("pageEnabled", &Value::Bool(old), &Value::Bool(v));
    }
    /// If `false`, then the dialog does not switch to another page.
    pub fn set_allow_closing(&self, v: bool) {
        self.data.allow_closing.set(v);
    }
    pub fn allow_closing(&self) -> bool {
        self.data.allow_closing.get()
    }
    pub fn on_page_event(&self, f: impl Fn(&DialogPage, PageEvent) + 'static) {
        self.data.listeners.borrow_mut().push(Rc::new(f));
    }
    fn fire(&self, e: PageEvent) {
        let listeners = self.data.listeners.borrow().clone();
        listeners.iter().for_each(|l| l(self, e));
    }
    /// Changes a button of the dialog, e.g. enables the button Apply.
    pub fn fire_button_event(&self, button_name: &str, e: ButtonEvent) {
        let listeners = self.data.button_listeners.borrow().clone();
        listeners.iter().for_each(|l| l(button_name, e.clone()));
    }
    pub fn on_button_event(&self, f: impl Fn(&str, ButtonEvent) + 'static) {
        self.data.button_listeners.borrow_mut().push(Rc::new(f));
    }
    /// Component that is focused when the page is shown.
    pub fn set_default_focus_component(&self, c: Component) {
        self.data.default_focus.set(Some(c));
    }
}

/// The pages of a [`MultiplePageDialog`].
#[derive(Clone, Default)]
pub struct PageList {
    pages: Vec<DialogPage>,
}

impl PageList {
    pub fn new() -> PageList {
        PageList::default()
    }
    pub fn append(&mut self, page: DialogPage) {
        self.pages.push(page);
    }
    /// Inserts a page after the page with the given full title.
    pub fn insert_after(&mut self, page: DialogPage, full_title: &str) {
        let i = self.index_of(full_title).map_or(self.pages.len(), |i| i + 1);
        self.pages.insert(i, page);
    }
    pub fn remove(&mut self, full_title: &str) -> Option<DialogPage> {
        self.index_of(full_title).map(|i| self.pages.remove(i))
    }
    pub fn clear(&mut self) {
        self.pages.clear();
    }
    pub fn len(&self) -> usize {
        self.pages.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }
    pub fn index_of(&self, full_title: &str) -> Option<usize> {
        self.pages.iter().position(|p| p.full_title() == full_title)
    }
    pub fn page(&self, full_title: &str) -> Option<DialogPage> {
        self.index_of(full_title).map(|i| self.pages[i].clone())
    }
    pub fn pages(&self) -> &[DialogPage] {
        &self.pages
    }
    pub fn titles(&self) -> Vec<String> {
        self.pages.iter().map(|p| p.title()).collect()
    }
}

/// How the user selects a page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageStyle {
    #[default]
    Tab,
    /// A tree at the left side. Shows which pages are below other pages.
    Tree,
    /// A list at the left side.
    List,
    /// Buttons with icons at the left side.
    Icon,
}

struct MultipleData {
    pages: PageList,
    style: PageStyle,
    dialog: StandardDialog,
    cards: Rc<CardLayout>,
    pages_panel: Component,
    index: Component,
    current: Cell<Option<usize>>,
    updating: Cell<bool>,
    icon_buttons: Vec<JideButton>,
    tree_nodes: Vec<NodeId>,
    apply: RefCell<Option<Action>>,
}

/// A dialog with several pages, and the buttons OK, Cancel and Apply.
///
/// Pages can enable the button Apply with [`DialogPage::fire_button_event`]; it is disabled again if it is pressed.
#[derive(Clone)]
pub struct MultiplePageDialog(Rc<MultipleData>);

impl MultiplePageDialog {
    pub fn new(owner: Option<Component>, title: &str, modal: bool, style: PageStyle, pages: PageList) -> MultiplePageDialog {
        let cards = CardLayout::new();
        let pages_panel = if style == PageStyle::Tab { Component::tabbed_pane() } else { Component::panel(cards.clone()) };
        for (i, p) in pages.pages.iter().enumerate() {
            if style == PageStyle::Tab {
                pages_panel.add_tab(&p.title(), p.component());
                pages_panel.set_tab_icon_at(i, p.icon());
                pages_panel.set_tab_enabled_at(i, p.is_page_enabled());
            } else {
                pages_panel.add_to(p.component(), &i.to_string());
            }
        }

        let mut icon_buttons = Vec::new();
        let mut tree_nodes = Vec::new();
        let index = match style {
            PageStyle::Tab => pages_panel,
            PageStyle::Tree => {
                let (tree, nodes) = page_tree(&pages);
                tree_nodes = nodes;
                tree
            }
            PageStyle::List => page_list(&pages),
            PageStyle::Icon => {
                let p = ButtonPanel::scrollable(TOP);
                p.set_size_constraint(SizeConstraint::SameSize);
                p.set_group_gap(0);
                p.set_button_gap(0);
                p.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(10, 10, 10, 10)))));
                for page in &pages.pages {
                    let b = JideButton::with_icon(&page.title(), page.icon());
                    b.set_button_style(ButtonStyle::Toolbox);
                    b.set_prop("horizontalAlignment", CENTER);
                    b.set_prop("verticalTextPosition", BOTTOM);
                    b.set_prop("horizontalTextPosition", CENTER);
                    b.set_focusable(false);
                    b.set_enabled(page.is_page_enabled());
                    b.set_tooltip_text(Some(&page.description()).filter(|d| !d.is_empty()).map(|d| d.as_str()));
                    p.add_button(b.component(), ButtonType::Affirmative);
                    icon_buttons.push(b);
                }
                p.component()
            }
        };
        let content = if style == PageStyle::Tab {
            pages_panel
        } else {
            let content = Component::panel(BorderLayout::new(10, 0));
            let sp = Component::scroll_pane(index);
            if style == PageStyle::Icon {
                sp.set_prop("horizontalScrollBarPolicy", scroll::NEVER);
            }
            content.add_to(sp, "Before");
            content.add_to(pages_panel, "Center");
            content
        };

        let buttons = StandardDialog::ok_cancel_button_panel();
        let apply = button_names::button(button_names::APPLY);
        apply.set_enabled(false);
        buttons.add_button(apply, ButtonType::Other);
        let pane = StandardDialogPane::new(None, content, Some(buttons.clone()));
        let dialog = StandardDialog::new(owner, title, modal, pane);

        let data = MultipleData {
            pages,
            style,
            dialog,
            cards,
            pages_panel,
            index,
            current: Cell::new(None),
            updating: Cell::new(false),
            icon_buttons,
            tree_nodes,
            apply: RefCell::default(),
        };
        let d = MultiplePageDialog(Rc::new(data));
        d.install_listeners(apply, buttons);
        if let Some(i) = d.0.pages.pages.iter().position(|p| p.is_page_enabled()) {
            d.select(i);
        }
        d
    }
    fn install_listeners(&self, apply: Component, buttons: ButtonPanel) {
        let this = Rc::downgrade(&self.0);
        // the dialog is owned by its window
        self.0.dialog.component().put_client_property("MultiplePageDialog", Value::Object(Rc::new(self.clone())));
        let w = this.clone();
        apply.on_action(move |b| {
            b.set_enabled(false);
            let f = w.upgrade().and_then(|d| d.apply.borrow().clone());
            if let Some(f) = f {
                f();
            }
        });
        for p in &self.0.pages.pages {
            let buttons = buttons.clone();
            p.on_button_event(move |name, e| buttons.fire(name, e));
        }
        let index = self.0.index;
        let selected = move |i: Option<usize>| {
            if let (Some(d), Some(i)) = (this.upgrade().map(MultiplePageDialog), i) {
                if !d.0.updating.get() && !d.select(i) {
                    d.update_index();
                }
            }
        };
        match self.0.style {
            PageStyle::Tab => {
                index.on_change(move |c| selected(c.selected_tab()));
            }
            PageStyle::List => {
                index.on_selection(move |c| selected(c.selected_index()));
            }
            PageStyle::Tree => {
                let nodes = self.0.tree_nodes.clone();
                index.on_selection(move |c| selected(c.selected_node().and_then(|n| nodes.iter().position(|x| *x == n))));
            }
            PageStyle::Icon => {
                let selected = Rc::new(selected);
                for (i, b) in self.0.icon_buttons.iter().enumerate() {
                    let selected = selected.clone();
                    b.on_action(move |_| selected(Some(i)));
                }
            }
        }
    }
    pub fn dialog(&self) -> StandardDialog {
        self.0.dialog.clone()
    }
    /// Button with one of the names in [`button_names`], e.g. OK, Cancel or Apply.
    pub fn button(&self, name: &str) -> Option<Component> {
        crate::ui_utils::find_first_by_name(self.0.dialog.pane().button_panel()?.component(), name)
    }
    pub fn style(&self) -> PageStyle {
        self.0.style
    }
    pub fn page_list(&self) -> &PageList {
        &self.0.pages
    }
    /// The tabbed pane, tree, list or panel with buttons.
    pub fn index_component(&self) -> Component {
        self.0.index
    }
    pub fn current_page(&self) -> Option<DialogPage> {
        self.0.current.get().and_then(|i| self.0.pages.pages.get(i)).cloned()
    }
    /// Shows the page with the given full title; returns `false` if this is not possible.
    pub fn set_current_page(&self, full_title: &str) -> bool {
        self.0.pages.index_of(full_title).is_some_and(|i| self.select(i))
    }
    /// Invoked if the user presses the button Apply.
    pub fn on_apply(&self, f: impl Fn() + 'static) {
        *self.0.apply.borrow_mut() = Some(Rc::new(f));
    }
    pub fn show(&self) {
        self.0.dialog.show();
    }
    fn select(&self, i: usize) -> bool {
        let d = &self.0;
        let page = d.pages.pages[i].clone();
        let old = self.current_page();
        if d.current.get() == Some(i) {
            return true;
        }
        if !page.is_page_enabled() {
            return false;
        }
        if let Some(old) = &old {
            old.fire(PageEvent::Closing);
            if !old.allow_closing() {
                return false;
            }
            old.fire(PageEvent::Closed);
        }
        d.current.set(Some(i));
        page.initialize();
        if d.style != PageStyle::Tab {
            d.cards.show(d.pages_panel, &i.to_string());
        }
        self.update_index();
        d.pages_panel.revalidate();
        d.pages_panel.repaint();
        if old.is_some() {
            page.fire(PageEvent::Opened);
        }
        if let Some(c) = page.data.default_focus.get() {
            c.request_focus();
        }
        true
    }
    /// Selects the current page in the index.
    fn update_index(&self) {
        let d = &self.0;
        let current = d.current.get();
        d.updating.set(true);
        match d.style {
            PageStyle::Tab => d.index.set_selected_tab(current),
            PageStyle::List => d.index.set_selected_index(current),
            PageStyle::Tree => d.index.set_selected_nodes(&current.map(|i| d.tree_nodes[i]).into_iter().collect::<Vec<_>>()),
            PageStyle::Icon => d.icon_buttons.iter().enumerate().for_each(|(i, b)| b.set_selected(current == Some(i))),
        }
        d.updating.set(false);
    }
}

fn page_list(pages: &PageList) -> Component {
    let list = Component::list(pages.titles());
    list.set_selection_mode(SelectionMode::Single);
    let p = pages.clone();
    list.set_list_renderer(Some(Rc::new(move |list, value, st| {
        let r = Component::label("");
        configure_default_renderer(r, list, value, st);
        if let Some(page) = p.pages.get(st.index) {
            r.set_icon(page.icon());
            r.set_enabled(page.is_page_enabled());
        }
        r
    })));
    list
}

/// Creates a tree and returns the nodes of the pages.
fn page_tree(pages: &PageList) -> (Component, Vec<NodeId>) {
    let model = DefaultTreeModel::new("");
    let mut nodes: Vec<Option<NodeId>> = vec![None; pages.len()];
    fn add(i: usize, pages: &PageList, model: &DefaultTreeModel, nodes: &mut Vec<Option<NodeId>>) -> NodeId {
        if let Some(n) = nodes[i] {
            return n;
        }
        // parents may be behind their children
        let parent = pages.pages[i].parent_page().and_then(|p| pages.index_of(&p.full_title())).filter(|p| *p != i);
        let parent = parent.map_or(0, |p| add(p, pages, model, nodes));
        let n = model.add(parent, pages.pages[i].title());
        nodes[i] = Some(n);
        n
    }
    for i in 0..pages.len() {
        add(i, pages, &model, &mut nodes);
    }
    let tree = Component::tree(Rc::new(model));
    tree.set_prop("rootVisible", false);
    tree.set_prop("showsRootHandles", true);
    tree.set_tree_selection_mode(SelectionMode::Single);
    let nodes: Vec<NodeId> = nodes.into_iter().flatten().collect();
    let (p, n) = (pages.clone(), nodes.clone());
    tree.set_tree_renderer(Some(Rc::new(move |t, value, st| {
        let r = configure_default_tree_renderer(t, value, st);
        let page = n.iter().position(|n| *n == st.node).and_then(|i| p.pages.get(i));
        r.set_icon(page.and_then(|p| p.icon()));
        r.set_enabled(page.is_none_or(|p| p.is_page_enabled()));
        r
    })));
    tree.expand_node(0);
    nodes.iter().for_each(|n| tree.expand_node(*n));
    (tree, nodes)
}

//---- JideOptionPane ----

struct OptionData {
    banner: BannerPanel,
    pane: Component,
    buttons: ButtonPanel,
    details_button: Component,
    details: Cell<Option<Component>>,
    details_visible: Cell<bool>,
    value: Cell<Option<i32>>,
    listeners: RefCell<Vec<Rc<dyn Fn(i32)>>>,
}

component_type! {
    /// An option pane with a title above the message, and details that the user can show with a button.
    JideOptionPane, OptionData
}

/// Option type with only a button Close.
pub const CLOSE_OPTION: i32 = 3;

impl JideOptionPane {
    /// `message_type` and `option_type` are constants from [`option_pane`], `option_type` may also be [`CLOSE_OPTION`].
    pub fn new(message: impl Into<Message>, message_type: i32, option_type: i32) -> JideOptionPane {
        use option_pane::*;
        let c = Component::panel(BorderLayout::new(0, 0));
        let banner = BannerPanel::new("", "");
        banner.set_visible(false);
        banner.set_border(Some(Rc::new(PartialLineBorder::new(ui_manager::get_color("Component.borderColor").unwrap_or(Color::GRAY), 1, side::SOUTH))));
        c.add_to(banner.component(), "North");
        let pane = Component::option_pane(message, message_type, DEFAULT_OPTION);
        pane.set_options(Some(Vec::new()), None);
        c.add_to(pane, "Center");
        let buttons = ButtonPanel::new(TRAILING);
        buttons.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 12, 12, 12)))));
        c.add_to(buttons.component(), "South");
        let details_button = button_names::button(button_names::DETAILS);
        details_button.set_text("Details >>");
        details_button.set_visible(false);
        buttons.add_button(details_button, ButtonType::Help);
        let data = OptionData {
            banner,
            pane,
            buttons: buttons.clone(),
            details_button,
            details: Cell::new(None),
            details_visible: Cell::new(false),
            value: Cell::new(None),
            listeners: RefCell::default(),
        };
        let o = JideOptionPane::attach(c, data);
        details_button.on_action(move |_| {
            if let Some(o) = JideOptionPane::of(c) {
                o.set_details_visible(!o.is_details_visible());
            }
        });
        let options: &[(&str, i32, ButtonType)] = match option_type {
            CLOSE_OPTION => &[(button_names::CLOSE, CLOSED_OPTION, ButtonType::Affirmative)],
            YES_NO_OPTION => &[(button_names::YES, YES_OPTION, ButtonType::Affirmative), (button_names::NO, NO_OPTION, ButtonType::Cancel)],
            YES_NO_CANCEL_OPTION => {
                &[(button_names::YES, YES_OPTION, ButtonType::Affirmative), (button_names::NO, NO_OPTION, ButtonType::Affirmative), (button_names::CANCEL, CANCEL_OPTION, ButtonType::Cancel)]
            }
            OK_CANCEL_OPTION => &[(button_names::OK, OK_OPTION, ButtonType::Affirmative), (button_names::CANCEL, CANCEL_OPTION, ButtonType::Cancel)],
            _ => &[(button_names::OK, OK_OPTION, ButtonType::Affirmative)],
        };
        for &(name, value, t) in options {
            let b = button_names::button(name);
            b.on_action(move |_| {
                if let Some(o) = JideOptionPane::of(c) {
                    o.set_value(value);
                }
            });
            buttons.add_button(b, t);
        }
        o
    }
    pub fn title(&self) -> String {
        self.data.banner.title()
    }
    /// Text in the banner above the message. The banner is hidden if the title is empty.
    pub fn set_title(&self, t: &str) {
        self.data.banner.set_title(t);
        self.data.banner.set_visible(!t.is_empty());
    }
    pub fn banner(&self) -> BannerPanel {
        self.data.banner.clone()
    }
    pub fn message_pane(&self) -> Component {
        self.data.pane
    }
    pub fn button_panel(&self) -> ButtonPanel {
        self.data.buttons.clone()
    }
    pub fn details(&self) -> Option<Component> {
        self.data.details.get()
    }
    /// Sets a component with details, which is shown below the buttons.
    pub fn set_details(&self, details: Option<Component>) {
        let visible = self.is_details_visible();
        self.set_details_visible(false);
        self.data.details.set(details);
        self.data.details_button.set_visible(details.is_some());
        self.set_details_visible(visible);
    }
    /// Shows a text as details.
    pub fn set_details_text(&self, t: &str) {
        let area = Component::text_area(t, 10, 60);
        area.set_prop("editable", false);
        let p = Component::panel(BorderLayout::new(0, 0));
        p.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 12, 12, 12)))));
        p.add_to(Component::scroll_pane(area), "Center");
        self.set_details(Some(p));
    }
    pub fn is_details_visible(&self) -> bool {
        self.data.details_visible.get()
    }
    /// Shows or hides the details, and adjusts the size of the dialog.
    pub fn set_details_visible(&self, v: bool) {
        let (c, d) = (self.component, &self.data);
        let Some(details) = d.details.get() else {
            d.details_visible.set(v);
            return;
        };
        if d.details_visible.replace(v) == v && v == details.parent().is_some() {
            return;
        }
        c.remove(d.buttons.component());
        if v {
            let south = Component::panel(BorderLayout::new(0, 0));
            south.add_to(d.buttons.component(), "North");
            south.add_to(details, "Center");
            c.add_to(south, "South");
        } else {
            if let Some(south) = details.parent() {
                south.remove_all();
                c.remove(south);
                south.dispose();
            }
            c.add_to(d.buttons.component(), "South");
        }
        d.details_button.set_text(if v { "<< Details" } else { "Details >>" });
        c.revalidate();
        if let Some(w) = c.window().filter(|w| w.is_visible()) {
            window::pack(w);
        }
    }
    /// The chosen option, `None` if the user has not yet chosen an option.
    pub fn value(&self) -> Option<i32> {
        self.data.value.get()
    }
    pub fn set_value(&self, v: i32) {
        self.data.value.set(Some(v));
        let listeners = self.data.listeners.borrow().clone();
        listeners.iter().for_each(|l| l(v));
    }
    pub fn on_value(&self, f: impl Fn(i32) + 'static) {
        self.data.listeners.borrow_mut().push(Rc::new(f));
    }
    /// Shows the option pane in a modal dialog. The function returns immediately;
    /// `on_close` is invoked with the chosen option when the dialog is closed.
    pub fn show_dialog(&self, parent: Option<Component>, title: &str, on_close: impl FnOnce(i32) + 'static) -> Component {
        let pane = StandardDialogPane::new(None, self.component, None);
        let dialog = StandardDialog::new(parent.and_then(|p| p.window()), title, true, pane.clone());
        let w = dialog.component();
        w.set_prop("resizable", false);
        self.on_value(move |_| {
            if w.is_alive() && w.is_visible() {
                window::close(w);
            }
        });
        let on_close = Cell::new(Some(on_close));
        let c = self.component;
        window::on_closed(w, move |w| {
            if let Some(f) = on_close.take() {
                f(JideOptionPane::of(c).and_then(|o| o.value()).unwrap_or(option_pane::CLOSED_OPTION));
            }
            w.dispose();
        });
        let first = self.data.buttons.children().into_iter().find(|b| b.is_visible() && *b != self.data.details_button);
        if let Some(b) = first {
            set_default_button(w, Some(b));
            pane.set_initial_focused_component(b);
        }
        dialog.show();
        w
    }
}
