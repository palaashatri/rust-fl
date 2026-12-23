//! Actions that are shared by buttons and menu items (`org.jdesktop.swingx.action`).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use flatlaf::icons::Icon;
use flatlaf::swing::button::ButtonGroup;
use flatlaf::swing::constants::HORIZONTAL;
use flatlaf::{Component, Value};

/// What happens if an action is performed.
enum Behavior {
    /// Only the listeners are invoked (`BoundAction`).
    Bound,
    /// The command is sent to a target (`TargetableAction`).
    Targetable(Rc<TargetManager>),
    /// Performs other actions (`CompositeAction`).
    Composite(Weak<ActionManager>, RefCell<Vec<String>>),
    /// Sends parameters to a server (`ServerAction`).
    Server(ServerRequest, Rc<dyn Fn(&ServerRequest)>),
}

/// Data of a server action.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerRequest {
    pub url: String,
    pub params: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
}

impl ServerRequest {
    /// Parameters in the format `application/x-www-form-urlencoded`.
    pub fn body(&self) -> String {
        let encode = |s: &str| {
            s.bytes()
                .map(|b| match b {
                    b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'*' | b'_' => (b as char).to_string(),
                    b' ' => "+".into(),
                    b => format!("%{b:02X}"),
                })
                .collect::<String>()
        };
        self.params.iter().map(|(k, v)| format!("{}={}", encode(k), encode(v))).collect::<Vec<_>>().join("&")
    }
}

/// An action with an ID, texts, icons and state (`AbstractActionExt`).
///
/// A state action is on or off; only one of the state actions of a group is on.
/// Buttons and menu items created by [`ActionContainerFactory`] or [`Action::bind`] follow the action.
pub struct Action {
    id: String,
    name: RefCell<String>,
    mnemonic: Cell<Option<char>>,
    short_description: RefCell<Option<String>>,
    long_description: RefCell<Option<String>>,
    small_icon: RefCell<Option<Rc<dyn Icon>>>,
    large_icon: RefCell<Option<Rc<dyn Icon>>>,
    accelerator: RefCell<Option<String>>,
    group: RefCell<Option<String>>,
    state_action: Cell<bool>,
    selected: Cell<bool>,
    enabled: Cell<bool>,
    behavior: Behavior,
    listeners: RefCell<Vec<Rc<dyn Fn(&Action)>>>,
    changes: RefCell<Vec<Rc<dyn Fn(&Action)>>>,
    buttons: RefCell<Vec<Component>>,
}

impl Action {
    fn with(id: &str, name: &str, behavior: Behavior) -> Rc<Action> {
        let description = format!("{name} action with command {id}");
        Rc::new(Action {
            id: id.into(),
            name: RefCell::new(name.into()),
            mnemonic: Cell::new(None),
            short_description: RefCell::new(Some(description.clone())),
            long_description: RefCell::new(Some(description)),
            small_icon: RefCell::default(),
            large_icon: RefCell::default(),
            accelerator: RefCell::default(),
            group: RefCell::default(),
            state_action: Cell::new(false),
            selected: Cell::new(false),
            enabled: Cell::new(true),
            behavior,
            listeners: RefCell::default(),
            changes: RefCell::default(),
            buttons: RefCell::default(),
        })
    }
    /// An action that invokes its listeners (`BoundAction`).
    pub fn new(id: &str, name: &str) -> Rc<Action> {
        Action::with(id, name, Behavior::Bound)
    }
    /// An action that is executed by the current target (`TargetableAction`).
    pub fn targetable(id: &str, name: &str, targets: Rc<TargetManager>) -> Rc<Action> {
        Action::with(id, name, Behavior::Targetable(targets))
    }
    /// An action that performs other actions of the manager (`CompositeAction`).
    pub fn composite(id: &str, name: &str, manager: &Rc<ActionManager>, ids: &[&str]) -> Rc<Action> {
        Action::with(id, name, Behavior::Composite(Rc::downgrade(manager), RefCell::new(ids.iter().map(|s| s.to_string()).collect())))
    }
    /// An action that gives a request to a function, which should send it (`ServerAction`).
    pub fn server(id: &str, name: &str, request: ServerRequest, send: impl Fn(&ServerRequest) + 'static) -> Rc<Action> {
        Action::with(id, name, Behavior::Server(request, Rc::new(send)))
    }
    /// An action that opens a URL in the web browser (`OpenBrowserAction`).
    pub fn open_browser(url: &str) -> Rc<Action> {
        let a = Action::new(url, url);
        let url = url.to_string();
        a.on_action(move |_| {
            let _ = flatlaf::swing::desktop::browse(&url);
        });
        a
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn name(&self) -> String {
        self.name.borrow().clone()
    }
    pub fn set_name(&self, name: &str) {
        *self.name.borrow_mut() = name.into();
        self.changed();
    }
    pub fn mnemonic(&self) -> Option<char> {
        self.mnemonic.get()
    }
    pub fn set_mnemonic(&self, c: Option<char>) {
        self.mnemonic.set(c);
        self.changed();
    }
    /// Used as tool tip.
    pub fn short_description(&self) -> Option<String> {
        self.short_description.borrow().clone()
    }
    pub fn set_short_description(&self, s: Option<&str>) {
        *self.short_description.borrow_mut() = s.map(Into::into);
        self.changed();
    }
    /// May be used in a status bar.
    pub fn long_description(&self) -> Option<String> {
        self.long_description.borrow().clone()
    }
    pub fn set_long_description(&self, s: Option<&str>) {
        *self.long_description.borrow_mut() = s.map(Into::into);
    }
    pub fn small_icon(&self) -> Option<Rc<dyn Icon>> {
        self.small_icon.borrow().clone()
    }
    pub fn set_small_icon(&self, i: Option<Rc<dyn Icon>>) {
        *self.small_icon.borrow_mut() = i;
        self.changed();
    }
    /// Preferred for buttons in tool bars.
    pub fn large_icon(&self) -> Option<Rc<dyn Icon>> {
        self.large_icon.borrow().clone()
    }
    pub fn set_large_icon(&self, i: Option<Rc<dyn Icon>>) {
        *self.large_icon.borrow_mut() = i;
        self.changed();
    }
    /// Key stroke in the syntax of Java, e.g. `ctrl S`.
    pub fn accelerator(&self) -> Option<String> {
        self.accelerator.borrow().clone()
    }
    pub fn set_accelerator(&self, s: Option<&str>) {
        *self.accelerator.borrow_mut() = s.map(Into::into);
        self.changed();
    }
    pub fn group(&self) -> Option<String> {
        self.group.borrow().clone()
    }
    /// Only one of the state actions with the same group can be selected.
    pub fn set_group(&self, s: Option<&str>) {
        *self.group.borrow_mut() = s.map(Into::into);
    }
    pub fn is_state_action(&self) -> bool {
        self.state_action.get()
    }
    pub fn set_state_action(&self, v: bool) {
        self.state_action.set(v);
    }
    pub fn is_selected(&self) -> bool {
        self.selected.get()
    }
    pub fn set_selected(&self, v: bool) {
        if self.selected.replace(v) != v {
            self.changed();
        }
    }
    pub fn is_enabled(&self) -> bool {
        self.enabled.get()
    }
    pub fn set_enabled(&self, v: bool) {
        if self.enabled.replace(v) != v {
            self.changed();
        }
    }

    /// Adds a function that is invoked if the action is performed.
    pub fn on_action(&self, f: impl Fn(&Action) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(f));
    }
    /// Adds a function that is invoked if a property of the action is changed.
    pub fn on_change(&self, f: impl Fn(&Action) + 'static) {
        self.changes.borrow_mut().push(Rc::new(f));
    }
    fn changed(&self) {
        let mut buttons = self.buttons.borrow().clone();
        buttons.retain(|b| b.is_alive());
        buttons.iter().for_each(|b| self.configure(*b));
        *self.buttons.borrow_mut() = buttons;
        let list = self.changes.borrow().clone();
        list.iter().for_each(|f| f(self));
    }
    /// Performs the action if it is enabled.
    pub fn perform(&self) {
        if !self.is_enabled() {
            return;
        }
        match &self.behavior {
            Behavior::Bound => {}
            Behavior::Targetable(m) => {
                m.do_command(&self.id, &if self.is_state_action() { Value::Bool(self.is_selected()) } else { Value::Null });
            }
            Behavior::Composite(m, ids) => {
                if let Some(m) = m.upgrade() {
                    let actions: Vec<_> = ids.borrow().iter().filter_map(|id| m.action(id)).collect();
                    actions.iter().for_each(|a| a.perform());
                }
            }
            Behavior::Server(r, f) => f(r),
        }
        let list = self.listeners.borrow().clone();
        list.iter().for_each(|f| f(self));
    }
    /// IDs of the actions performed by a composite action.
    pub fn composite_ids(&self) -> Vec<String> {
        match &self.behavior {
            Behavior::Composite(_, ids) => ids.borrow().clone(),
            _ => Vec::new(),
        }
    }

    fn configure(&self, b: Component) {
        use flatlaf::ui::Kind;
        let tool_bar = matches!(b.kind(), Kind::Button | Kind::ToggleButton);
        b.set_text(&self.name());
        b.set_enabled(self.is_enabled());
        b.set_tooltip_text(self.short_description().as_deref());
        let large = self.large_icon().filter(|_| tool_bar);
        if let Some(i) = large.or_else(|| self.small_icon()) {
            b.set_icon(Some(i));
        }
        if let Some(m) = self.mnemonic() {
            b.set_prop("mnemonic", m.to_ascii_uppercase() as i32);
        }
        if let Some(a) = self.accelerator().filter(|_| !tool_bar && b.kind() != Kind::Menu) {
            b.set_accelerator(&a);
        }
        if self.is_state_action() && b.is_selected() != self.is_selected() {
            b.set_selected(self.is_selected());
        }
    }
    /// Uses the action for a button or menu item.
    pub fn bind(self: &Rc<Self>, b: Component) {
        self.configure(b);
        self.buttons.borrow_mut().push(b);
        let a = self.clone();
        b.on_action(move |_| a.perform());
        let a = self.clone();
        b.on_change(move |b| {
            if a.is_state_action() {
                a.set_selected(b.is_selected());
            }
        });
    }
}

//---- manager ----

/// Stores actions by ID (`ActionManager`).
#[derive(Default)]
pub struct ActionManager {
    actions: RefCell<Vec<Rc<Action>>>,
}

impl ActionManager {
    pub fn new() -> Rc<ActionManager> {
        Rc::default()
    }
    /// The manager shared by the application.
    pub fn shared() -> Rc<ActionManager> {
        thread_local! {
            static M: Rc<ActionManager> = ActionManager::new();
        }
        M.with(Rc::clone)
    }
    /// Adds an action. An action with the same ID is replaced.
    pub fn add(&self, a: Rc<Action>) {
        let mut l = self.actions.borrow_mut();
        l.retain(|x| x.id != a.id);
        l.push(a);
    }
    pub fn action(&self, id: &str) -> Option<Rc<Action>> {
        self.actions.borrow().iter().find(|a| a.id == id).cloned()
    }
    pub fn remove(&self, id: &str) {
        self.actions.borrow_mut().retain(|a| a.id != id);
    }
    pub fn ids(&self) -> Vec<String> {
        self.actions.borrow().iter().map(|a| a.id.clone()).collect()
    }
    pub fn is_enabled(&self, id: &str) -> bool {
        self.action(id).is_some_and(|a| a.is_enabled())
    }
    pub fn set_enabled(&self, id: &str, enabled: bool) {
        self.action(id).into_iter().for_each(|a| a.set_enabled(enabled));
    }
    pub fn is_selected(&self, id: &str) -> bool {
        self.action(id).is_some_and(|a| a.is_selected())
    }
    pub fn set_selected(&self, id: &str, selected: bool) {
        self.action(id).into_iter().for_each(|a| a.set_selected(selected));
    }
}

//---- containers ----

/// Describes the contents of menus and tool bars.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item<'a> {
    /// ID of an action
    Action(&'a str),
    Separator,
    /// A menu. The first item is the action that has the name of the menu.
    Menu(Vec<Item<'a>>),
}

/// Creates menus and tool bars for the actions of a manager (`ActionContainerFactory`).
/// Unknown IDs are ignored.
pub struct ActionContainerFactory {
    manager: Rc<ActionManager>,
}

impl ActionContainerFactory {
    pub fn new(manager: Rc<ActionManager>) -> ActionContainerFactory {
        ActionContainerFactory { manager }
    }
    pub fn create_tool_bar(&self, items: &[Item]) -> Component {
        let t = Component::tool_bar(HORIZONTAL);
        let groups = Groups::default();
        for i in items {
            match i {
                Item::Action(id) => {
                    if let Some(a) = self.manager.action(id) {
                        let b = groups.button(&a);
                        b.set_focusable(false);
                        t.add(b);
                    }
                }
                Item::Separator => t.add_separator(),
                Item::Menu(_) => {}
            }
        }
        t
    }
    /// A push button, or a toggle button for a state action.
    pub fn create_button(&self, a: &Rc<Action>) -> Component {
        Groups::default().button(a)
    }
    pub fn create_popup(&self, items: &[Item]) -> Component {
        let p = Component::new_popup_menu();
        self.fill(p, items);
        p
    }
    /// The first item is the action that has the name of the menu.
    pub fn create_menu(&self, items: &[Item]) -> Option<Component> {
        let (Item::Action(id), rest) = items.split_first()? else { return None };
        let a = self.manager.action(id)?;
        let m = Component::menu("");
        a.configure(m);
        m.set_tooltip_text(None);
        a.buttons.borrow_mut().push(m);
        self.fill(m, rest);
        Some(m)
    }
    pub fn create_menu_bar(&self, menus: &[Vec<Item>]) -> Component {
        let b = Component::menu_bar();
        menus.iter().filter_map(|m| self.create_menu(m)).for_each(|m| b.add(m));
        b
    }
    fn fill(&self, parent: Component, items: &[Item]) {
        let groups = Groups::default();
        for i in items {
            match i {
                Item::Action(id) => self.manager.action(id).into_iter().for_each(|a| parent.add(groups.menu_item(&a))),
                Item::Separator => parent.add_separator(),
                Item::Menu(items) => self.create_menu(items).into_iter().for_each(|m| parent.add(m)),
            }
        }
    }
}

/// Button groups of a container.
#[derive(Default)]
struct Groups(RefCell<Vec<(String, ButtonGroup)>>);

impl Groups {
    fn add(&self, a: &Action, b: Component) {
        let Some(name) = a.group().filter(|_| a.is_state_action()) else { return };
        let mut l = self.0.borrow_mut();
        let i = l.iter().position(|g| g.0 == name).unwrap_or_else(|| {
            l.push((name, ButtonGroup::new()));
            l.len() - 1
        });
        l[i].1.add(b);
    }
    fn button(&self, a: &Rc<Action>) -> Component {
        let b = if a.is_state_action() { Component::toggle_button("") } else { Component::button("") };
        a.bind(b);
        self.add(a, b);
        b
    }
    fn menu_item(&self, a: &Rc<Action>) -> Component {
        let b = match (a.is_state_action(), a.group()) {
            (false, _) => Component::menu_item(""),
            (_, None) => Component::check_box_menu_item("", a.is_selected()),
            _ => Component::radio_button_menu_item("", a.is_selected()),
        };
        a.bind(b);
        self.add(a, b);
        b
    }
}

//---- targets ----

/// Something that executes commands (`Targetable`).
pub trait Targetable {
    /// Returns whether the command was executed. The value is `true` or `false` for state actions.
    fn do_command(&self, command: &str, value: &Value) -> bool;
    fn has_command(&self, command: &str) -> bool;
    fn commands(&self) -> Vec<String> {
        Vec::new()
    }
}

/// Executes the actions of a component, such as `copy-to-clipboard` of a text field (`TargetableSupport`).
pub struct TargetableSupport(pub Component);

impl Targetable for TargetableSupport {
    fn do_command(&self, command: &str, _value: &Value) -> bool {
        self.0.is_alive() && flatlaf::swing::text::perform_action(self.0, command)
    }
    fn has_command(&self, _command: &str) -> bool {
        self.0.document().is_some()
    }
}

/// Knows who executes a command (`TargetManager`): the current target, then the focus owner,
/// then all other targets.
#[derive(Default)]
pub struct TargetManager {
    target: RefCell<Option<Rc<dyn Targetable>>>,
    targets: RefCell<Vec<Rc<dyn Targetable>>>,
}

impl TargetManager {
    pub fn new() -> Rc<TargetManager> {
        Rc::default()
    }
    /// The manager shared by the application.
    pub fn shared() -> Rc<TargetManager> {
        thread_local! {
            static M: Rc<TargetManager> = TargetManager::new();
        }
        M.with(Rc::clone)
    }
    pub fn target(&self) -> Option<Rc<dyn Targetable>> {
        self.target.borrow().clone()
    }
    pub fn set_target(&self, t: Option<Rc<dyn Targetable>>) {
        *self.target.borrow_mut() = t;
    }
    /// Adds a target. The one added last is asked first.
    pub fn add_target(&self, t: Rc<dyn Targetable>) {
        self.targets.borrow_mut().insert(0, t);
    }
    pub fn remove_target(&self, t: &Rc<dyn Targetable>) {
        self.targets.borrow_mut().retain(|x| !std::ptr::addr_eq(Rc::as_ptr(x), Rc::as_ptr(t)));
    }
    pub fn do_command(&self, command: &str, value: &Value) -> bool {
        let run = |t: &Rc<dyn Targetable>| t.has_command(command) && t.do_command(command, value);
        if self.target().is_some_and(|t| run(&t)) {
            return true;
        }
        if let Some(c) = flatlaf::ui::focus::focus_owner() {
            let t: Rc<dyn Targetable> = Rc::new(TargetableSupport(c));
            if run(&t) {
                return true;
            }
        }
        let list = self.targets.borrow().clone();
        list.iter().any(run)
    }
}
