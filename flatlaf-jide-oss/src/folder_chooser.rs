//! Panel for choosing a folder in a tree (`FolderChooser`).

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{Path2D, Shape};
use flatlaf::icons::{FlatIcon, Icon};
use flatlaf::swing::file_chooser::{default_file_icon, default_shortcut_files, home_directory, roots};
use flatlaf::swing::layout::{BorderLayout, FlowAlign, FlowLayout};
use flatlaf::swing::selection::SelectionMode;
use flatlaf::swing::tree::{NodeId, TreeModel};
use flatlaf::swing::{option_pane, tree};
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::swing::constants::TRAILING;
use flatlaf::ui::add_event_handler;
use flatlaf::ui::border::EmptyBorder;
use flatlaf::{ui_manager, Color, Component, Insets, Value};

use crate::dialog::{DialogResult, StandardDialog, StandardDialogPane};
use crate::{button_names, ButtonPanel, ButtonType};

/// Buttons in the toolbar, for [`FolderChooser::set_available_buttons`].
pub mod folder_button {
    pub const ALL: u32 = u32::MAX;
    pub const DELETE: u32 = 1;
    pub const NEW: u32 = 2;
    pub const REFRESH: u32 = 4;
    pub const HOME: u32 = 8;
    pub const DESKTOP: u32 = 16;
}

type PathComparator = Rc<dyn Fn(&Path, &Path) -> Ordering>;
type PathFilter = Rc<dyn Fn(&Path) -> bool>;

struct Node {
    path: PathBuf,
    parent: Option<NodeId>,
    children: Option<Vec<NodeId>>,
}

/// Tree with the folders of the file system. The first node is a hidden root for the file system roots.
#[derive(Default)]
struct FolderModel {
    nodes: RefCell<Vec<Node>>,
    comparator: RefCell<Option<PathComparator>>,
    filter: RefCell<Option<PathFilter>>,
}

fn is_hidden(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))
}

impl FolderModel {
    fn reset(&self) {
        *self.nodes.borrow_mut() = vec![Node { path: PathBuf::new(), parent: None, children: None }];
        self.set_children(0, roots());
    }
    fn set_children(&self, node: NodeId, paths: Vec<PathBuf>) -> Vec<NodeId> {
        let mut nodes = self.nodes.borrow_mut();
        let first = nodes.len();
        nodes.extend(paths.into_iter().map(|path| Node { path, parent: Some(node), children: None }));
        let ids: Vec<NodeId> = (first..nodes.len()).collect();
        nodes[node].children = Some(ids.clone());
        ids
    }
    fn path(&self, node: NodeId) -> PathBuf {
        self.nodes.borrow().get(node).map(|n| n.path.clone()).unwrap_or_default()
    }
    fn accepts(&self, p: &Path) -> bool {
        let filter = self.filter.borrow().clone();
        p.is_dir() && !is_hidden(p) && filter.is_none_or(|f| f(p))
    }
    fn folders(&self, dir: &Path) -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| self.accepts(p)).collect();
        let comparator = self.comparator.borrow().clone();
        match comparator {
            Some(f) => v.sort_by(|a, b| f(a, b)),
            None => v.sort_by_cached_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase())),
        }
        v
    }
    /// Child nodes. The folder is read at the first time.
    fn children(&self, node: NodeId) -> Vec<NodeId> {
        let (path, children) = {
            let nodes = self.nodes.borrow();
            let Some(n) = nodes.get(node) else { return Vec::new() };
            (n.path.clone(), n.children.clone())
        };
        children.unwrap_or_else(|| self.set_children(node, self.folders(&path)))
    }
    /// Finds the node of a folder.
    fn find(&self, path: &Path) -> Option<NodeId> {
        let mut node = self.children(0).into_iter().find(|n| path.starts_with(self.path(*n)))?;
        while self.path(node) != path {
            let children = self.children(node);
            let next = children.iter().find(|n| path.starts_with(self.path(**n))).copied();
            node = match next {
                Some(n) => n,
                // hidden folders are only shown if they were chosen
                None => {
                    let rest = path.strip_prefix(self.path(node)).ok()?;
                    let p = self.path(node).join(rest.components().next()?);
                    if !p.is_dir() {
                        return None;
                    }
                    let mut nodes = self.nodes.borrow_mut();
                    let id = nodes.len();
                    nodes.push(Node { path: p, parent: Some(node), children: None });
                    nodes[node].children.get_or_insert_default().push(id);
                    id
                }
            };
        }
        Some(node)
    }
}

impl TreeModel for FolderModel {
    fn root(&self) -> Option<NodeId> {
        Some(0)
    }
    fn parent(&self, node: NodeId) -> Option<NodeId> {
        self.nodes.borrow().get(node)?.parent
    }
    fn child_count(&self, node: NodeId) -> usize {
        self.children(node).len()
    }
    fn child(&self, node: NodeId, index: usize) -> Option<NodeId> {
        self.children(node).get(index).copied()
    }
    fn is_leaf(&self, node: NodeId) -> bool {
        {
            let nodes = self.nodes.borrow();
            if let Some(c) = nodes.get(node).and_then(|n| n.children.as_ref()) {
                return c.is_empty();
            }
        }
        // does not read the attributes of all files
        !std::fs::read_dir(self.path(node)).into_iter().flatten().flatten().any(|e| self.accepts(&e.path()))
    }
    fn value(&self, node: NodeId) -> Value {
        let p = self.path(node);
        Value::from(p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned()))
    }
}

struct Data {
    model: Rc<FolderModel>,
    tree: Component,
    tool_bar: Component,
    recent_label: Component,
    recent: Component,
    navigation: Component,
    navigation_panel: Component,
    delete: Component,
    new: Component,
    refresh: Component,
    home: Component,
    desktop: Component,
    buttons: ButtonPanel,
    available: Cell<u32>,
    updating: Cell<bool>,
    result: Cell<Option<bool>>,
}

component_type! {
    /// Lets the user choose a folder in a tree. Fires a selection event if another folder is selected,
    /// and an action event if the user presses a button; see [`is_approved`](FolderChooser::is_approved).
    FolderChooser, Data
}

fn painted_icon(name: &'static str, paint: impl Fn(&mut flatlaf::graphics::Graphics2D) + 'static) -> Rc<dyn Icon> {
    Rc::new(FlatIcon::new(name, 16, 16, None, move |c, g| {
        let enabled = c.is_none_or(|c| c.is_enabled());
        g.set_color(ui_manager::get_color(if enabled { "Actions.Grey" } else { "Actions.GreyInline" }).unwrap_or(Color::GRAY));
        paint(g);
    }))
}

impl FolderChooser {
    /// Shows a folder, or the home folder.
    pub fn new(folder: Option<&Path>) -> FolderChooser {
        let model = Rc::new(FolderModel::default());
        model.reset();
        let tree = Component::tree(model.clone());
        tree.set_prop("rootVisible", false);
        tree.set_prop("showsRootHandles", true);
        tree.set_tree_selection_mode(SelectionMode::Single);
        let m = model.clone();
        tree.set_tree_renderer(Some(Rc::new(move |t, value, st| {
            let r = tree::configure_default_renderer(t, value, st);
            if let Some(i) = default_file_icon(&m.path(st.node), true) {
                r.set_icon(Some(i));
            }
            r
        })));

        let button = |icon: Option<Rc<dyn Icon>>, tip: &str| {
            let b = Component::button("");
            b.set_icon(icon);
            b.put_client_property("JButton.buttonType", "toolBarButton");
            b.set_focusable(false);
            b.set_tooltip_text(Some(tip));
            b
        };
        let theme_icon = |key: &str| ui_manager::get_icon(key);
        let home = button(theme_icon("FileChooser.homeFolderIcon"), "Go to the home folder");
        let desktop = button(
            Some(painted_icon("folderChooser.desktop", |g| {
                g.draw_rect(1, 2, 13, 9);
                g.fill_rect(7, 11, 2, 2);
                g.fill_rect(4, 13, 8, 1);
            })),
            "Go to the desktop",
        );
        let delete = button(Some(painted_icon("folderChooser.delete", |g| crate::ui_utils::paint_cross_shape(g, 8, 8, 4, 2))), "Delete the selected folder");
        let new = button(theme_icon("FileChooser.newFolderIcon"), "Create a folder in the selected folder");
        let refresh = button(
            Some(painted_icon("folderChooser.refresh", |g| {
                let mut s = Path2D::new();
                s.append_arc(3.0, 3.0, 10.0, 10.0, 30.0, 270.0, 0, false);
                g.draw(&Shape::Path(s));
                g.fill_polygon(&[10.0, 15.0, 12.5], &[7.0, 7.0, 3.5]);
            })),
            "Read the folders again",
        );
        let recent_label = Component::label("Recent:");
        let recent = Component::combo_box(Vec::<Value>::new());
        let tool_buttons = Component::panel(FlowLayout::new(FlowAlign::Leading, 0, 0));
        for b in [home, desktop, delete, new, refresh] {
            tool_buttons.add(b);
        }
        let tool_bar = Component::panel(BorderLayout::new(4, 0));
        tool_bar.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 0, 6, 0)))));
        tool_bar.add_to(recent_label, "Before");
        tool_bar.add_to(recent, "Center");
        tool_bar.add_to(tool_buttons, "After");

        let navigation = Component::text_field("", 0);
        let navigation_panel = Component::panel(BorderLayout::new(0, 0));
        navigation_panel.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(0, 0, 6, 0)))));
        navigation_panel.add_to(navigation, "Center");
        let top = Component::panel(BorderLayout::new(0, 0));
        top.add_to(tool_bar, "North");
        top.add_to(navigation_panel, "South");

        let buttons = ButtonPanel::new(TRAILING);
        buttons.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(6, 0, 0, 0)))));
        let (open, cancel) = (button_names::button(button_names::OPEN), button_names::button(button_names::CANCEL));
        buttons.add_button(open, ButtonType::Affirmative);
        buttons.add_button(cancel, ButtonType::Cancel);

        let c = Component::panel(BorderLayout::new(0, 0));
        c.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(6, 6, 6, 6)))));
        c.add_to(top, "North");
        c.add_to(Component::scroll_pane(tree), "Center");
        c.add_to(buttons.component(), "South");

        let data = Data {
            model,
            tree,
            tool_bar,
            recent_label,
            recent,
            navigation,
            navigation_panel,
            delete,
            new,
            refresh,
            home,
            desktop,
            buttons,
            available: Cell::new(folder_button::ALL),
            updating: Cell::new(false),
            result: Cell::new(None),
        };
        let f = FolderChooser::attach(c, data);
        f.set_recent_list(&[]);
        f.set_navigation_field_visible(false);
        f.install_listeners(open, cancel);
        f.set_selected_folder(folder.map(Path::to_path_buf).or_else(home_directory).as_deref());
        f
    }
    fn install_listeners(&self, open: Component, cancel: Component) {
        let c = self.component;
        let action = |b: Component, f: fn(&FolderChooser)| {
            b.on_action(move |_| {
                if let Some(x) = FolderChooser::of(c) {
                    f(&x);
                }
            });
        };
        let d = &self.data;
        action(open, |f| f.finish(true));
        action(cancel, |f| f.finish(false));
        action(d.home, |f| {
            f.set_selected_folder(home_directory().as_deref());
        });
        action(d.desktop, |f| {
            f.set_selected_folder(default_shortcut_files().iter().find(|p| p.ends_with("Desktop")).map(|p| p.as_path()));
        });
        action(d.refresh, |f| f.refresh());
        action(d.new, |f| f.ask_for_new_folder());
        action(d.delete, |f| f.ask_for_deletion());
        action(d.navigation, |f| {
            let p = PathBuf::from(f.data.navigation.text());
            if !f.set_selected_folder(Some(&p)) {
                f.data.navigation.put_client_property("JComponent.outline", "error");
            }
        });
        action(d.recent, |f| {
            if !f.data.updating.get() {
                if let Some(p) = f.data.recent.selected_item().as_str() {
                    f.set_selected_folder(Some(Path::new(&p)));
                }
            }
        });
        d.tree.on_selection(move |_| {
            if let Some(f) = FolderChooser::of(c) {
                f.selection_changed();
            }
        });
        add_event_handler(
            d.tree,
            Rc::new(move |t, e| {
                let Event::Mouse(m) = e else { return false };
                // double-click on a folder without children
                if m.kind == MouseEventKind::Pressed && m.is_left() && m.click_count == 2 {
                    let node = tree::closest_row(t, m.y).and_then(|r| t.node_of_row(r));
                    if let (Some(n), Some(f)) = (node, FolderChooser::of(c)) {
                        if f.data.model.is_leaf(n) && t.is_node_selected(n) {
                            f.finish(true);
                            return true;
                        }
                    }
                }
                false
            }),
        );
    }
    fn selection_changed(&self) {
        let folder = self.selected_folder();
        let d = &self.data;
        d.navigation.set_text(&folder.as_ref().map(|p| p.display().to_string()).unwrap_or_default());
        d.navigation.put_client_property("JComponent.outline", Value::Null);
        d.new.set_enabled(folder.is_some());
        d.delete.set_enabled(folder.as_ref().is_some_and(|p| p.parent().is_some()));
        if let Some(b) = d.buttons.button_by_name(button_names::OPEN) {
            b.set_enabled(folder.is_some());
        }
        self.component.fire(ListenerKind::Selection);
    }
    fn finish(&self, approved: bool) {
        self.data.result.set(Some(approved));
        self.component.fire(ListenerKind::Action);
    }
    /// Whether the user has pressed the button Open (`true`) or Cancel (`false`).
    pub fn is_approved(&self) -> Option<bool> {
        self.data.result.get()
    }
    pub fn tree(&self) -> Component {
        self.data.tree
    }
    pub fn button_panel(&self) -> ButtonPanel {
        self.data.buttons.clone()
    }
    pub fn selected_folder(&self) -> Option<PathBuf> {
        self.data.tree.selected_node().map(|n| self.data.model.path(n))
    }
    /// Selects a folder and expands its parents. Returns `false` if the folder does not exist.
    pub fn set_selected_folder(&self, folder: Option<&Path>) -> bool {
        let d = &self.data;
        let Some(folder) = folder else {
            d.tree.clear_tree_selection();
            return true;
        };
        let folder = std::path::absolute(folder).unwrap_or_else(|_| folder.to_path_buf());
        let Some(node) = folder.is_dir().then(|| d.model.find(&folder)).flatten() else { return false };
        d.tree.tree_changed();
        let mut parents = Vec::new();
        let mut p = d.model.parent(node);
        while let Some(n) = p {
            parents.push(n);
            p = d.model.parent(n);
        }
        parents.iter().rev().for_each(|n| d.tree.expand_node(*n));
        d.tree.set_selected_nodes(&[node]);
        d.tree.scroll_node_to_visible(node);
        true
    }
    /// Reads the folders again.
    pub fn refresh(&self) {
        let d = &self.data;
        let selected = self.selected_folder();
        let expanded: Vec<PathBuf> = d.tree.tree_rows().iter().filter(|r| d.tree.is_node_expanded(r.node)).map(|r| d.model.path(r.node)).collect();
        d.model.reset();
        d.tree.set_tree_model(d.model.clone());
        for p in expanded {
            if let Some(n) = p.is_dir().then(|| d.model.find(&p)).flatten() {
                d.tree.expand_node(n);
            }
        }
        // the parent if the folder no longer exists
        let folder = selected.as_deref().and_then(|p| p.ancestors().find(|p| p.is_dir()));
        self.set_selected_folder(folder);
    }
    /// Creates a folder in the selected folder and selects it.
    pub fn create_folder(&self, name: &str) -> std::io::Result<PathBuf> {
        let p = self.selected_folder().unwrap_or_default().join(name);
        std::fs::create_dir(&p)?;
        self.refresh();
        self.set_selected_folder(Some(&p));
        Ok(p)
    }
    fn show_error(&self, e: &std::io::Error) {
        option_pane::show_message_dialog(Some(self.component), e.to_string(), None, option_pane::ERROR_MESSAGE);
    }
    fn ask_for_new_folder(&self) {
        let c = self.component;
        let pane = Component::option_pane("Name of the new folder:", option_pane::QUESTION_MESSAGE, option_pane::OK_CANCEL_OPTION);
        pane.set_wants_input(None, Value::str("New Folder"));
        option_pane::show_dialog(pane, Some(c), "New Folder", move |pane, option| {
            let name = pane.input_value().and_then(|v| v.as_str().map(|s| s.to_string())).unwrap_or_default();
            if let (true, Some(f)) = (option == option_pane::OK_OPTION && !name.trim().is_empty(), FolderChooser::of(c)) {
                if let Err(e) = f.create_folder(name.trim()) {
                    f.show_error(&e);
                }
            }
        });
    }
    fn ask_for_deletion(&self) {
        let c = self.component;
        let Some(folder) = self.selected_folder() else { return };
        let message = format!("Delete the folder \"{}\" and all its contents?", folder.display());
        let pane = Component::option_pane(message, option_pane::WARNING_MESSAGE, option_pane::YES_NO_OPTION);
        option_pane::show_dialog(pane, Some(c), "Delete Folder", move |_, option| {
            if let (option_pane::YES_OPTION, Some(f)) = (option, FolderChooser::of(c)) {
                match std::fs::remove_dir_all(&folder) {
                    Ok(()) => f.refresh(),
                    Err(e) => f.show_error(&e),
                }
            }
        });
    }
    /// Whether the text field for the path of the folder is shown; default is `false`.
    pub fn is_navigation_field_visible(&self) -> bool {
        self.data.navigation_panel.is_visible()
    }
    pub fn set_navigation_field_visible(&self, v: bool) {
        self.data.navigation_panel.set_visible(v);
        self.component.revalidate();
    }
    pub fn recent_list(&self) -> Vec<String> {
        self.data.recent.combo_items().iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect()
    }
    /// Folders in the combo box of the toolbar. The combo box is hidden if there are no folders.
    pub fn set_recent_list(&self, folders: &[String]) {
        let d = &self.data;
        d.updating.set(true);
        d.recent.set_combo_items(folders.iter().map(|f| Value::str(f)).collect());
        d.updating.set(false);
        self.set_recent_list_visible(!folders.is_empty());
    }
    pub fn is_recent_list_visible(&self) -> bool {
        self.data.recent.is_visible()
    }
    pub fn set_recent_list_visible(&self, v: bool) {
        self.data.recent_label.set_visible(v);
        self.data.recent.set_visible(v);
        self.data.tool_bar.revalidate();
    }
    pub fn available_buttons(&self) -> u32 {
        self.data.available.get()
    }
    /// Sets the buttons in the toolbar, a combination of the constants in [`folder_button`].
    pub fn set_available_buttons(&self, buttons: u32) {
        let d = &self.data;
        d.available.set(buttons);
        for (flag, b) in [(folder_button::DELETE, d.delete), (folder_button::NEW, d.new), (folder_button::REFRESH, d.refresh), (folder_button::HOME, d.home), (folder_button::DESKTOP, d.desktop)] {
            b.set_visible(buttons & flag != 0);
        }
        d.tool_bar.revalidate();
    }
    /// Sets the order of the folders. Default is by name.
    pub fn set_file_comparator(&self, f: impl Fn(&Path, &Path) -> Ordering + 'static) {
        *self.data.model.comparator.borrow_mut() = Some(Rc::new(f));
        self.refresh();
    }
    /// Shows only the folders that are accepted by a function.
    pub fn set_file_filter(&self, f: impl Fn(&Path) -> bool + 'static) {
        *self.data.model.filter.borrow_mut() = Some(Rc::new(f));
        self.refresh();
    }
    /// Shows the panel in a modal dialog. The function returns immediately; `on_close` is invoked with the
    /// chosen folder, or `None` if the user has cancelled.
    pub fn show_dialog(&self, parent: Option<Component>, title: &str, on_close: impl FnOnce(Option<PathBuf>) + 'static) -> Component {
        let pane = StandardDialogPane::new(None, self.component, None);
        pane.set_initial_focused_component(self.data.tree);
        let dialog = StandardDialog::new(parent.and_then(|p| p.window()), title, true, pane.clone());
        let w = dialog.component();
        let c = self.component;
        c.on_action(move |c| {
            if let (Some(f), Some(d)) = (FolderChooser::of(c), StandardDialog::of(w)) {
                d.close(if f.is_approved() == Some(true) { DialogResult::Affirmed } else { DialogResult::Cancelled });
            }
        });
        let on_close = Cell::new(Some(on_close));
        flatlaf::swing::window::on_closed(w, move |w| {
            if let Some(f) = on_close.take() {
                let approved = StandardDialog::of(w).is_some_and(|d| d.dialog_result() == DialogResult::Affirmed);
                f(FolderChooser::of(c).filter(|_| approved).and_then(|f| f.selected_folder()));
            }
            w.dispose();
        });
        dialog.show();
        w
    }
}
