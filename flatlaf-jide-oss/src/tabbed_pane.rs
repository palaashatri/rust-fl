//! Tabbed panes (port of `FlatJideTabbedPaneUI`).
//!
//! The tab model of [`Component::tabbed_pane`] is also used for [`JideTabbedPane`]s,
//! so all methods for tabs (`add_tab()`, `set_selected_tab()`, etc.) are available.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{FontMetrics, Graphics2D, Path2D, Shape};
use flatlaf::icons::{disabled_icon, FlatTabbedPaneCloseIcon, Icon};
use flatlaf::laf::client_properties::{TABBED_PANE_HAS_FULL_BORDER, TABBED_PANE_SHOW_TAB_SEPARATORS, TABBED_PANE_TAB_CLOSABLE, TABBED_PANE_TAB_TYPE};
use flatlaf::laf::input_maps::lookup_action;
use flatlaf::swing::button::{layout_compound_label, LabelLayout, LabelSpec};
use flatlaf::swing::constants::{BOTTOM, CENTER, LEFT, RIGHT, TRAILING};
use flatlaf::swing::html::HtmlView;
use flatlaf::swing::menu::PopupMenuEvent;
use flatlaf::swing::tabbed_pane::{Tab, SCROLL_TAB_LAYOUT};
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::{Event, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind, MouseWheelEvent};
use flatlaf::ui::flat_ui_utils::{self as fuu, EAST, NORTH, SOUTH, WEST};
use flatlaf::ui::timer::{self, Timer};
use flatlaf::ui::{add_event_handler, focus, install_colors_and_font, install_opaque, set_ui_class, with_ui, ComponentUI};
use flatlaf::util::ui_scale::{scale, scale_f, scale_insets};
use flatlaf::{ui_manager, Color, Component, Dimension, Font, Insets, Rectangle, Value};

/// How the size of tabs is computed (`JideTabbedPane.setTabResizeMode()`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabResizeMode {
    /// tabs use their preferred size
    #[default]
    None,
    /// tabs are shrunk so that all tabs are visible
    Fit,
    /// all tabs have the same size
    Fixed,
    /// unselected tabs show only their icons
    Compressed,
}

/// Invoked when a tab should be closed.
pub type CloseAction = Rc<dyn Fn(&JideTabbedPane, usize)>;

/// Invoked after a tab title was edited.
type TitleListener = Rc<dyn Fn(&JideTabbedPane, usize)>;
type EditingListener = Rc<dyn Fn(&JideTabbedPane, usize, TabEditingEvent)>;
type StartValidator = Rc<dyn Fn(&JideTabbedPane, usize) -> bool>;
type TitleConverter = Rc<dyn Fn(&str) -> String>;
type TitleValidator = Rc<dyn Fn(&JideTabbedPane, usize, &str) -> bool>;

/// Sent when the user edits the title of a tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabEditingEvent {
    Started,
    /// The title was applied.
    Stopped,
    Canceled,
}

#[derive(Default)]
pub(crate) struct Data {
    show_close_button: Cell<bool>,
    close_button_on_tab: Cell<bool>,
    close_button_on_selected_tab: Cell<bool>,
    close_button_on_mouse_over: Cell<bool>,
    close_on_middle_button: Cell<bool>,
    close_action: RefCell<Option<CloseAction>>,
    show_tab_buttons: Cell<bool>,
    hide_one_tab: Cell<bool>,
    hide_tab_area: Cell<bool>,
    hide_tab_content: Cell<bool>,
    center_tabs: Cell<bool>,
    resize_mode: Cell<TabResizeMode>,
    bold_active_tab: Cell<bool>,
    show_gripper: Cell<bool>,
    editing_allowed: Cell<bool>,
    title_listener: RefCell<Option<TitleListener>>,
    editing_listeners: RefCell<Vec<EditingListener>>,
    start_validator: RefCell<Option<StartValidator>>,
    title_validator: RefCell<Option<TitleValidator>>,
    title_converter: RefCell<Option<TitleConverter>>,
    hide_icons: Cell<bool>,
    selected_font: RefCell<Option<Font>>,
    select_on_right_click: Cell<bool>,
    select_on_wheel: Cell<bool>,
    tab_insets: Cell<Option<Insets>>,
    tab_area_insets: Cell<Option<Insets>>,
    content_border_insets: Cell<Option<Insets>>,
    leading: Cell<Option<Component>>,
    trailing: Cell<Option<Component>>,
    hide_trailing: Cell<bool>,
    trailing_before_buttons: Cell<bool>,
    /// popup menu that lists the tabs
    list_popup: Cell<Option<Component>>,
    /// components that had the focus, by component of a tab
    last_focused: RefCell<Vec<(Component, Component)>>,
}

component_type! {
    /// A tabbed pane (`JideTabbedPane`) that has more features than [`Component::tabbed_pane`].
    /// Uses scroll tab layout by default.
    JideTabbedPane, Data
}

macro_rules! property {
    ($(#[$m:meta])* $get:ident, $set:ident, $field:ident: $t:ty) => {
        $(#[$m])*
        pub fn $get(&self) -> $t {
            self.data.$field.get()
        }
        pub fn $set(&self, value: $t) {
            self.data.$field.set(value);
            self.changed();
        }
    };
}

impl JideTabbedPane {
    #[allow(clippy::new_without_default)]
    pub fn new() -> JideTabbedPane {
        let c = Component::tabbed_pane();
        c.set_tab_layout_policy(SCROLL_TAB_LAYOUT);
        let t = JideTabbedPane::attach(c, Data::default());
        install_focus_listener();
        set_ui_class(c, "JideTabbedPaneUI", |_| Rc::new(FlatJideTabbedPaneUI::new()));
        t
    }
    fn changed(&self) {
        self.component.revalidate();
        self.component.repaint();
    }

    property! {
        /// Whether close buttons are shown.
        is_show_close_button, set_show_close_button, show_close_button: bool
    }
    property! {
        /// Whether each tab has a close button.
        /// Otherwise there is one close button, for the selected tab, beside the tabs.
        is_show_close_button_on_tab, set_show_close_button_on_tab, close_button_on_tab: bool
    }
    property! {
        /// Whether only the selected tab has a close button.
        is_show_close_button_on_selected_tab, set_show_close_button_on_selected_tab, close_button_on_selected_tab: bool
    }
    property! {
        /// Whether the close button of a tab is shown only if the mouse is over the tab.
        is_show_close_button_on_mouse_over, set_show_close_button_on_mouse_over, close_button_on_mouse_over: bool
    }
    property! {
        /// Whether clicking on a tab with the middle mouse button closes the tab.
        is_close_tab_on_middle_button, set_close_tab_on_middle_button, close_on_middle_button: bool
    }
    property! {
        /// Whether the buttons to scroll and to list tabs are always shown.
        is_show_tab_buttons, set_show_tab_buttons, show_tab_buttons: bool
    }
    property! {
        /// Whether the tab area is hidden if there is only one tab.
        is_hide_one_tab, set_hide_one_tab, hide_one_tab: bool
    }
    property! {
        /// Whether tabs are centered in the tab area (top and bottom tab placement only).
        is_center_tabs, set_center_tabs, center_tabs: bool
    }
    property! {
        tab_resize_mode, set_tab_resize_mode, resize_mode: TabResizeMode
    }
    property! {
        /// Whether the title of the selected tab uses a bold font.
        is_bold_active_tab, set_bold_active_tab, bold_active_tab: bool
    }
    property! {
        /// Whether tabs have extra space for a gripper.
        is_show_gripper, set_show_gripper, show_gripper: bool
    }
    property! {
        /// Whether double-clicking on a tab edits its title.
        is_tab_editing_allowed, set_tab_editing_allowed, editing_allowed: bool
    }
    property! {
        /// Whether the mouse wheel selects tabs if the mouse is over the tab area.
        is_scroll_selected_tab_on_wheel, set_scroll_selected_tab_on_wheel, select_on_wheel: bool
    }
    property! {
        /// Whether clicking on a tab with the right mouse button selects the tab.
        is_right_click_select, set_right_click_select, select_on_right_click: bool
    }
    property! {
        /// Whether the trailing component is shown only while there are buttons to scroll and to list tabs.
        is_hide_trailing_while_no_buttons, set_hide_trailing_while_no_buttons, hide_trailing: bool
    }
    property! {
        /// Whether the trailing component is before the buttons to scroll and to list tabs, instead of after them.
        is_layout_trailing_before_buttons, set_layout_trailing_before_buttons, trailing_before_buttons: bool
    }
    property! {
        /// Insets of tabs; `None` uses UI default `JideTabbedPane.tabInsets`.
        tab_insets, set_tab_insets, tab_insets: Option<Insets>
    }
    property! {
        /// Insets of the tab area; `None` uses UI default `JideTabbedPane.tabAreaInsets`.
        tab_area_insets, set_tab_area_insets, tab_area_insets: Option<Insets>
    }
    property! {
        /// Insets of the content; `None` uses UI default `JideTabbedPane.contentBorderInsets`.
        content_border_insets, set_content_border_insets, content_border_insets: Option<Insets>
    }

    /// Whether the icons of the tabs are shown. Default is `true`.
    pub fn is_show_icons_on_tab(&self) -> bool {
        !self.data.hide_icons.get()
    }
    pub fn set_show_icons_on_tab(&self, show: bool) {
        self.data.hide_icons.set(!show);
        self.changed();
    }
    /// Font of the title of the selected tab; `None` uses the font of the tabbed pane.
    pub fn selected_tab_font(&self) -> Option<Font> {
        self.data.selected_font.borrow().clone()
    }
    pub fn set_selected_tab_font(&self, font: Option<Font>) {
        *self.data.selected_font.borrow_mut() = font;
        self.changed();
    }
    /// Sets a function that converts the title of a tab to the text that is shown, e.g. to shorten long titles
    /// (`JideTabbedPane.setStringConverter()`).
    pub fn set_title_converter(&self, f: Option<Rc<dyn Fn(&str) -> String>>) {
        *self.data.title_converter.borrow_mut() = f;
        self.changed();
    }
    /// Text that is shown in a tab.
    pub fn display_title_at(&self, index: usize) -> Option<String> {
        let title = self.tab(index)?.title?;
        let f = self.data.title_converter.borrow().clone();
        Some(f.map_or(title.clone(), |f| f(&title)))
    }
    /// Moves the selected tab to another index. The tab stays selected.
    pub fn move_selected_tab_to(&self, index: usize) {
        let Some(from) = self.selected_tab().filter(|i| *i != index && index < self.tab_count()) else { return };
        let Some(tab) = self.tab(from) else { return };
        self.stop_tab_editing(true);
        self.remove_tab(from);
        self.insert_tab(index, tab);
        self.set_selected_tab(Some(index));
    }

    pub fn is_show_tab_area(&self) -> bool {
        !self.data.hide_tab_area.get()
    }
    pub fn set_show_tab_area(&self, show: bool) {
        self.data.hide_tab_area.set(!show);
        self.changed();
    }
    pub fn is_show_tab_content(&self) -> bool {
        !self.data.hide_tab_content.get()
    }
    pub fn set_show_tab_content(&self, show: bool) {
        self.data.hide_tab_content.set(!show);
        self.changed();
    }
    /// Whether tabs are currently shown.
    pub fn is_tab_shown(&self) -> bool {
        self.is_show_tab_area() && !(self.is_hide_one_tab() && self.tab_count() <= 1)
    }

    /// The component in a tab that had the focus last.
    pub fn last_focused_component(&self, tab_component: Component) -> Option<Component> {
        self.data.last_focused.borrow().iter().find(|(t, c)| *t == tab_component && c.is_alive()).map(|l| l.1)
    }
    /// Shows the popup menu that lists all tabs.
    pub fn show_tab_list_popup(&self) {
        with_ui::<FlatJideTabbedPaneUI, _>(self.component, |ui| {
            let g = ui.geometry(self);
            let r = g.buttons.iter().find(|b| b.0 == AreaButton::List).map(|b| b.1);
            ui.show_list(self, r.unwrap_or_else(|| Rectangle::new(g.view.right(), g.view.y, 0, g.view.height)));
        });
    }
    pub fn is_tab_list_popup_visible(&self) -> bool {
        self.tab_list_popup().is_some()
    }
    pub fn hide_tab_list_popup(&self) {
        if let Some(p) = self.tab_list_popup() {
            p.hide_popup();
        }
    }
    fn tab_list_popup(&self) -> Option<Component> {
        self.data.list_popup.get().filter(|p| p.is_alive() && p.is_popup_visible())
    }

    /// Component shown before the first tab.
    pub fn tab_leading_component(&self) -> Option<Component> {
        self.data.leading.get()
    }
    pub fn set_tab_leading_component(&self, c: Option<Component>) {
        self.set_edge(&self.data.leading, c);
    }
    /// Component shown at the end of the tab area.
    pub fn tab_trailing_component(&self) -> Option<Component> {
        self.data.trailing.get()
    }
    pub fn set_tab_trailing_component(&self, c: Option<Component>) {
        self.set_edge(&self.data.trailing, c);
    }
    fn set_edge(&self, cell: &Cell<Option<Component>>, c: Option<Component>) {
        if let Some(old) = cell.replace(c).filter(|o| o.is_alive() && o.parent() == Some(self.component)) {
            self.component.remove(old);
        }
        if let Some(c) = c {
            self.component.add(c);
        }
        self.changed();
    }

    pub fn is_tab_closable_at(&self, index: usize) -> bool {
        self.tab_component(index).and_then(|c| c.client_property(TABBED_PANE_TAB_CLOSABLE).as_bool()).unwrap_or(true)
    }
    /// Whether a tab can be closed by the user; stored in the content component of the tab.
    pub fn set_tab_closable_at(&self, index: usize, closable: bool) {
        if let Some(c) = self.tab_component(index) {
            c.put_client_property(TABBED_PANE_TAB_CLOSABLE, if closable { Value::Null } else { Value::Bool(false) });
            self.changed();
        }
    }
    /// Sets the function that is invoked to close a tab. The default removes the tab.
    pub fn set_close_action(&self, f: impl Fn(&JideTabbedPane, usize) + 'static) {
        *self.data.close_action.borrow_mut() = Some(Rc::new(f));
    }
    /// Closes a tab the same way as clicking on its close button.
    pub fn close_tab(&self, index: usize) {
        if index >= self.tab_count() || !self.is_tab_closable_at(index) {
            return;
        }
        let f = self.data.close_action.borrow().clone();
        match f {
            Some(f) => f(self, index),
            None => self.remove_tab(index),
        }
    }

    /// Shows a text field in a tab to edit its title.
    pub fn edit_tab(&self, index: usize) {
        with_ui::<FlatJideTabbedPaneUI, _>(self.component, |ui| ui.start_editing(self, index));
    }
    /// Finishes editing of a tab title.
    pub fn stop_tab_editing(&self, apply: bool) {
        with_ui::<FlatJideTabbedPaneUI, _>(self.component, |ui| ui.stop_editing(self, apply));
    }
    pub fn is_tab_editing(&self) -> bool {
        with_ui::<FlatJideTabbedPaneUI, _>(self.component, |ui| ui.editor.get().is_some()).unwrap_or(false)
    }
    /// Sets the function that is invoked after the user has changed the title of a tab.
    pub fn on_tab_title_edited(&self, f: impl Fn(&JideTabbedPane, usize) + 'static) {
        *self.data.title_listener.borrow_mut() = Some(Rc::new(f));
    }
    /// Adds a listener that is invoked if editing of a tab title was started, stopped or canceled.
    pub fn add_tab_editing_listener(&self, f: impl Fn(&JideTabbedPane, usize, TabEditingEvent) + 'static) {
        self.data.editing_listeners.borrow_mut().push(Rc::new(f));
    }
    /// Sets a function that returns whether the title of a tab may be edited.
    pub fn set_tab_editing_start_validator(&self, f: impl Fn(&JideTabbedPane, usize) -> bool + 'static) {
        *self.data.start_validator.borrow_mut() = Some(Rc::new(f));
    }
    /// Sets a function that returns whether an edited title is valid. The function may tell the user why it is not valid.
    /// Pressing Enter does not stop editing if the title is not valid. If the text field loses the focus, then the old title is kept.
    pub fn set_tab_title_validator(&self, f: impl Fn(&JideTabbedPane, usize, &str) -> bool + 'static) {
        *self.data.title_validator.borrow_mut() = Some(Rc::new(f));
    }
    fn fire_editing(&self, index: usize, e: TabEditingEvent) {
        let listeners = self.data.editing_listeners.borrow().clone();
        listeners.iter().for_each(|l| l(self, index, e));
    }
    fn is_title_valid(&self, index: usize, title: &str) -> bool {
        let v = self.data.title_validator.borrow().clone();
        v.is_none_or(|v| v(self, index, title))
    }
    /// Scrolls the tab area so that a tab is visible.
    pub fn scroll_tab_to_visible(&self, index: usize) {
        with_ui::<FlatJideTabbedPaneUI, _>(self.component, |ui| ui.ensure_visible(self, index));
        self.changed();
    }

    fn is_scroll(&self) -> bool {
        self.prop_int("tabLayoutPolicy") == SCROLL_TAB_LAYOUT
    }
    fn has_close_button(&self, index: usize) -> bool {
        self.is_show_close_button()
            && self.is_show_close_button_on_tab()
            && self.is_tab_closable_at(index)
            && (!self.is_show_close_button_on_selected_tab() || self.selected_tab() == Some(index))
            && self.tab(index).is_some_and(|t| t.tab_component.is_none())
    }
}

thread_local! {
    static FOCUS_LISTENER: Cell<bool> = const { Cell::new(false) };
}

/// Remembers the focused components of all tabbed panes.
fn install_focus_listener() {
    if FOCUS_LISTENER.replace(true) {
        return;
    }
    focus::add_focus_listener(Rc::new(|_, new| {
        let Some(focused) = new else { return };
        let mut child = focused;
        while let Some(p) = child.parent() {
            if let Some(t) = JideTabbedPane::of(p).filter(|t| t.index_of_tab(child).is_some()) {
                let mut l = t.data.last_focused.borrow_mut();
                l.retain(|(t, c)| *t != child && t.is_alive() && c.is_alive());
                l.push((child, focused));
            }
            child = p;
        }
    }));
}

/// Buttons in the tab area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AreaButton {
    Backward,
    Forward,
    List,
    Close,
}

/// What is at a location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hit {
    Tab(usize),
    TabClose(usize),
    Button(AreaButton),
}

/// Locations of all parts of a tabbed pane.
#[derive(Default)]
struct Geometry {
    /// bounds of the tabs; not translated by the scroll offset
    rects: Vec<Rectangle>,
    /// index of the first tab of each run; the first run is adjacent to the content
    runs: Vec<usize>,
    /// visible part of the tab area
    view: Rectangle,
    buttons: Vec<(AreaButton, Rectangle)>,
    leading: Option<Rectangle>,
    trailing: Option<Rectangle>,
    /// area beside the tabs, including the content separator
    content: Rectangle,
    /// size of the visible area and maximum scroll offset
    extent: i32,
    max_offset: i32,
}

/// Delegate for [`JideTabbedPane`]s.
pub struct FlatJideTabbedPaneUI {
    foreground: Option<Color>,
    disabled_foreground: Option<Color>,
    selected_background: Option<Color>,
    underline_color: Option<Color>,
    disabled_underline_color: Option<Color>,
    hover_color: Option<Color>,
    focus_color: Option<Color>,
    tab_separator_color: Option<Color>,
    content_area_color: Option<Color>,

    tab_height: i32,
    tab_selection_height: i32,
    content_separator_height: i32,
    show_tab_separators: bool,
    tab_separators_full_height: bool,
    has_full_border: bool,
    card_type: bool,
    card_tab_selection_height: i32,
    card_tab_arc: i32,

    arrow_type: Option<String>,
    button_insets: Insets,
    button_arc: i32,
    button_hover_background: Option<Color>,
    button_pressed_background: Option<Color>,

    tab_insets: Insets,
    tab_area_insets: Insets,
    content_border_insets: Insets,
    text_icon_gap: i32,
    fixed_size: i32,
    compressed_size: i32,
    compressed_icon_margin: i32,

    close_icon: FlatTabbedPaneCloseIcon,
    /// component that holds the state for painting close buttons
    close_button: Cell<Option<Component>>,
    /// container for components that render tabs, which clips them
    strip: Cell<Option<Component>>,
    editor: Cell<Option<(Component, usize)>>,
    /// scroll offset
    offset: Cell<i32>,
    scroll_to_selected: Cell<bool>,
    last_size: Cell<Dimension>,
    hover: Cell<Option<Hit>>,
    pressed: Cell<Option<Hit>>,
    auto_repeat: Timer,
}

fn is_horizontal(placement: i32) -> bool {
    placement != LEFT && placement != RIGHT
}
fn rotate_insets(i: Insets, placement: i32) -> Insets {
    match placement {
        LEFT => Insets::new(i.left, i.top, i.right, i.bottom),
        BOTTOM => Insets::new(i.bottom, i.left, i.top, i.right),
        RIGHT => Insets::new(i.left, i.bottom, i.right, i.top),
        _ => i,
    }
}
fn color(c: Option<Color>, fallback: Option<Color>) -> Option<Color> {
    c.or(fallback)
}

/// Clips a title the same way as JIDE does.
fn clip_title(fm: &FontMetrics, text: &str, width: i32) -> String {
    if fm.string_width(text) <= width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len())
        .rev()
        .map(|n| chars[..n].iter().collect::<String>() + "..")
        .find(|s| fm.string_width(s) <= width)
        .unwrap_or_default()
}

/// Reduces the length of the longest tabs until all tabs fit into the available space.
fn fit_lengths(lens: &mut [i32], avail: i32) {
    let mut order: Vec<usize> = (0..lens.len()).collect();
    order.sort_by_key(|i| lens[*i]);
    let mut rest = avail.max(0);
    for (n, i) in order.iter().enumerate() {
        let share = rest / (lens.len() - n) as i32;
        lens[*i] = lens[*i].min(share);
        rest -= lens[*i];
    }
}

/// Distributes tabs to runs; returns the index of the first tab of each run (starting with
/// the first tab) and the start location of each tab.
fn split_runs(lens: &[i32], avail: i32, vertical: bool) -> (Vec<usize>, Vec<i32>) {
    let mut runs = vec![0];
    let mut pos = vec![0; lens.len()];
    for i in 1..lens.len() {
        pos[i] = pos[i - 1] + lens[i - 1];
        if pos[i] + lens[i] > avail {
            runs.push(i);
            pos[i] = 0;
        }
    }
    if runs.len() < 2 {
        return (runs, pos);
    }
    // re-distribute tabs in case last run has leftover space
    let max = lens.iter().copied().max().unwrap_or(0) as f64 * if vertical { 2.0 } else { 1.0 };
    let last_of = |runs: &[usize], run: usize| runs.get(run + 1).copied().unwrap_or(lens.len()) - 1;
    let last_run = runs.len() - 1;
    let (mut run, mut weight, mut adjust) = (last_run, 1.25, true);
    while adjust {
        let (last, prev) = (last_of(&runs, run), runs[run] - 1);
        if avail - (pos[last] + lens[last]) > (max * weight) as i32 && prev > runs[run - 1] {
            // insert tab from previous row and shift rest over
            runs[run] = prev;
            pos[prev] = 0;
            for i in prev + 1..=last {
                pos[i] = pos[i - 1] + lens[i - 1];
            }
        } else if run == last_run {
            adjust = false;
        }
        if run > 1 {
            run -= 1;
        } else {
            // check last run again, but require a higher ratio
            run = last_run;
            weight += 0.25;
        }
    }
    (runs, pos)
}

/// Stretches the tabs of a run to the available space.
fn pad_run(pos: &mut [i32], lens: &mut [i32], avail: i32) {
    let n = lens.len() - 1;
    let total = pos[n] + lens[n] - pos[0];
    if total <= 0 {
        return;
    }
    let factor = (avail - pos[n] - lens[n]) as f32 / total as f32;
    for i in 0..=n {
        if i > 0 {
            pos[i] = pos[i - 1] + lens[i - 1];
        }
        lens[i] += (lens[i] as f32 * factor).round() as i32;
    }
    lens[n] = avail - pos[n];
}

impl FlatJideTabbedPaneUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatJideTabbedPaneUI {
        let col = |k: &str| ui_manager::get_color(&format!("TabbedPane.{k}"));
        let int = |k: &str| ui_manager::get_int(&format!("TabbedPane.{k}"));
        let bool = |k: &str| ui_manager::get_bool(&format!("TabbedPane.{k}"));
        let insets = |k: &str| ui_manager::get_insets(&format!("JideTabbedPane.{k}")).unwrap_or_default();
        // JIDE uses these values if they are not in UI defaults
        let size = |k: &str, default: i32| ui_manager::get(&format!("JideTabbedPane.{k}")).as_int().unwrap_or(default);
        FlatJideTabbedPaneUI {
            foreground: col("foreground"),
            disabled_foreground: col("disabledForeground"),
            selected_background: col("selectedBackground"),
            underline_color: col("underlineColor"),
            disabled_underline_color: col("disabledUnderlineColor"),
            hover_color: col("hoverColor"),
            focus_color: col("focusColor"),
            tab_separator_color: col("tabSeparatorColor"),
            content_area_color: col("contentAreaColor"),
            tab_height: int("tabHeight"),
            tab_selection_height: int("tabSelectionHeight"),
            content_separator_height: int("contentSeparatorHeight"),
            show_tab_separators: bool("showTabSeparators"),
            tab_separators_full_height: bool("tabSeparatorsFullHeight"),
            has_full_border: bool("hasFullBorder"),
            card_type: ui_manager::get_string("TabbedPane.tabType").as_deref() == Some("card"),
            card_tab_selection_height: int("cardTabSelectionHeight"),
            card_tab_arc: int("cardTabArc"),
            arrow_type: ui_manager::get_string("TabbedPane.arrowType"),
            button_insets: ui_manager::get_insets("TabbedPane.buttonInsets").unwrap_or_default(),
            button_arc: int("buttonArc"),
            button_hover_background: col("buttonHoverBackground"),
            button_pressed_background: col("buttonPressedBackground"),
            tab_insets: insets("tabInsets"),
            tab_area_insets: insets("tabAreaInsets"),
            content_border_insets: insets("contentBorderInsets"),
            text_icon_gap: size("textIconGap", 4),
            fixed_size: size("fixedStyleRectSize", 60),
            compressed_size: 12,
            compressed_icon_margin: size("compressedStyleIconMargin", 12),
            close_icon: FlatTabbedPaneCloseIcon::new(),
            close_button: Cell::default(),
            strip: Cell::default(),
            editor: Cell::default(),
            offset: Cell::default(),
            scroll_to_selected: Cell::default(),
            last_size: Cell::default(),
            hover: Cell::default(),
            pressed: Cell::default(),
            auto_repeat: Timer::new(),
        }
    }

    //---- metrics ----

    fn is_card(&self, t: &JideTabbedPane) -> bool {
        match t.client_property(TABBED_PANE_TAB_TYPE).as_str() {
            Some(s) => s == "card",
            None => self.card_type,
        }
    }
    fn bool_property(t: &JideTabbedPane, key: &str, default: bool) -> bool {
        t.client_property(key).as_bool().unwrap_or(default)
    }
    fn insets_of_tab(&self, t: &JideTabbedPane) -> Insets {
        scale_insets(t.tab_insets().unwrap_or(self.tab_insets))
    }
    fn insets_of_area(&self, t: &JideTabbedPane) -> Insets {
        scale_insets(rotate_insets(t.tab_area_insets().unwrap_or(self.tab_area_insets), t.tab_placement()))
    }
    /// Insets for the separator between tabs and content, or for the full border.
    fn separator_insets(&self, t: &JideTabbedPane, sh: i32) -> Insets {
        let full = Self::bool_property(t, TABBED_PANE_HAS_FULL_BORDER, self.has_full_border);
        rotate_insets(if full { Insets::new(sh, sh, sh, sh) } else { Insets::new(sh, 0, 0, 0) }, t.tab_placement())
    }
    fn insets_of_content(&self, t: &JideTabbedPane) -> Insets {
        let i = scale_insets(rotate_insets(t.content_border_insets().unwrap_or(self.content_border_insets), t.tab_placement()));
        fuu::add_insets(self.separator_insets(t, scale(self.content_separator_height)), i)
    }
    fn tab_font(&self, t: &JideTabbedPane, index: usize) -> Font {
        let selected = t.selected_tab() == Some(index);
        let f = t.selected_tab_font().filter(|_| selected).unwrap_or_else(|| t.font_or_default());
        if t.is_bold_active_tab() && selected {
            f.derive_style(Font::BOLD)
        } else {
            f
        }
    }
    fn tab_icon(t: &JideTabbedPane, tab: &Tab) -> Option<Rc<dyn Icon>> {
        if !t.is_show_icons_on_tab() {
            None
        } else if t.is_enabled() && tab.enabled {
            tab.icon.clone()
        } else {
            tab.disabled_icon.clone().or_else(|| tab.icon.clone().and_then(|i| disabled_icon(t.component, i)))
        }
    }
    fn close_size(&self) -> i32 {
        self.close_icon.icon_width()
    }
    /// Size of a tab along the tab area, and its thickness.
    fn preferred_tab_size(&self, t: &JideTabbedPane, index: usize) -> (i32, i32) {
        let i = self.insets_of_tab(t);
        let min = scale(self.tab_height);
        let horizontal = is_horizontal(t.tab_placement());
        let Some(tab) = t.tab(index) else { return (min, min) };
        if let Some(c) = tab.tab_component {
            let d = c.preferred_size();
            let (len, th) = if horizontal { (d.width, d.height) } else { (d.height, d.width) };
            return ((len + i.width()).max(min), (th + i.height()).max(min));
        }
        let fm = FontMetrics::new(&self.tab_font(t, index));
        let title = t.display_title_at(index).unwrap_or_default();
        let title = title.as_str();
        let text = match HtmlView::get(title, fm.font()) {
            Some(v) => Dimension::new(v.width, v.height),
            None => Dimension::new(fm.string_width(title), fm.height()),
        };
        let (mut len, mut th) = (text.width, text.height);
        if let Some(icon) = Self::tab_icon(t, &tab) {
            let (w, h) = if horizontal { (icon.icon_width(), icon.icon_height()) } else { (icon.icon_height(), icon.icon_width()) };
            len += w + if len > 0 { scale(self.text_icon_gap) } else { 0 };
            th = th.max(h);
        }
        len += i.width();
        if t.has_close_button(index) {
            len += self.close_size();
        }
        if t.is_show_gripper() {
            len += scale(if horizontal { 8 } else { 6 });
        }
        th += i.height();
        // same differences to the sizes of title and icon as in JIDE
        if horizontal {
            (len.max(min), (th + 2).max(min))
        } else {
            ((len + 3).max(min), (th - 1).max(min))
        }
    }
    /// Size of a tab along the tab area for the current resize mode.
    fn tab_length(&self, t: &JideTabbedPane, index: usize) -> i32 {
        let close = || if t.has_close_button(index) { self.close_size() } else { 0 };
        match t.tab_resize_mode() {
            TabResizeMode::Fixed => scale(self.fixed_size) + close(),
            TabResizeMode::Compressed if t.selected_tab() != Some(index) => {
                let icon = t.tab(index).and_then(|tab| Self::tab_icon(t, &tab));
                match icon {
                    Some(i) => i.icon_width() + scale(self.compressed_icon_margin) + close(),
                    None => scale(self.compressed_size) + close(),
                }
            }
            _ => self.preferred_tab_size(t, index).0,
        }
    }

    //---- layout ----

    fn geometry(&self, t: &JideTabbedPane) -> Geometry {
        let c = t.component;
        let i = c.insets();
        let b = Rectangle::new(i.left, i.top, (c.width() - i.width()).max(0), (c.height() - i.height()).max(0));
        if !t.is_tab_shown() || t.tab_count() == 0 {
            return Geometry { content: b, ..Geometry::default() };
        }
        let count = t.tab_count();
        let placement = t.tab_placement();
        let horizontal = is_horizontal(placement);
        let ltr = !horizontal || c.is_left_to_right();
        let area = self.insets_of_area(t);
        // insets along the tab area, and at its outer and inner sides
        let (area_start, area_end) = if !horizontal {
            (area.top, area.bottom)
        } else if ltr {
            (area.left, area.right)
        } else { (area.right, area.left) };
        let area_width = if horizontal { area.height() } else { area.width() };
        let area_inner = match placement {
            LEFT => area.right,
            RIGHT => area.left,
            BOTTOM => area.top,
            _ => area.bottom,
        };
        // length and thickness
        let edge = |c: Option<Component>| {
            let d = c.filter(|c| c.is_visible()).map(|c| c.preferred_size()).unwrap_or_default();
            if horizontal { (d.width, d.height) } else { (d.height, d.width) }
        };
        let (lead, mut trail) = (edge(t.tab_leading_component()), edge(t.tab_trailing_component()));
        let total = if horizontal { b.width } else { b.height };
        let mut lens: Vec<i32> = (0..count).map(|i| self.tab_length(t, i)).collect();
        let sum = lens.iter().sum::<i32>() + area_start + area_end;
        let fit = t.tab_resize_mode() == TabResizeMode::Fit;
        // hide the trailing component
        if t.is_hide_trailing_while_no_buttons() && !(t.is_scroll() && (t.is_show_tab_buttons() || !fit && sum > total - lead.0)) {
            trail = (0, 0);
        }
        let before_buttons = t.is_layout_trailing_before_buttons();
        let mut trail_end = total;
        let (start, mut end) = (lead.0, (if before_buttons { total } else { total - trail.0 }).max(lead.0));
        let th = (0..count).map(|i| self.preferred_tab_size(t, i).1).max().unwrap_or(0);

        let mut g = Geometry::default();
        let mut pos;
        // buttons (locations along the tab area)
        let mut buttons: Vec<(AreaButton, i32, i32)> = vec![];
        if t.is_scroll() {
            let mut button = |b: AreaButton, size: i32, end: &mut i32| {
                let s = scale(size);
                *end = (*end - s).max(start);
                buttons.push((b, *end, s));
            };
            if t.is_show_close_button() && !t.is_show_close_button_on_tab() {
                button(AreaButton::Close, 16, &mut end);
            }
            let space = end - start - if before_buttons { trail.0 } else { 0 };
            let scrolling = !fit && sum > space;
            if t.is_show_tab_buttons() || scrolling {
                button(AreaButton::List, 24, &mut end);
                if !fit {
                    button(AreaButton::Forward, 16, &mut end);
                    button(AreaButton::Backward, 16, &mut end);
                }
            }
            if before_buttons {
                trail_end = end;
                end = (end - trail.0).max(start);
            }
            g.extent = (end - start).max(0);
            if fit && sum > g.extent {
                fit_lengths(&mut lens, g.extent - area_start - area_end);
            } else if !buttons.is_empty() {
                // some extra space after the last tab
                g.max_offset = (sum + scale(10) - g.extent).max(0);
            }
            let mut p = start + area_start;
            if t.is_center_tabs() && horizontal && sum < g.extent {
                p += (g.extent - sum + 1) / 2;
            }
            pos = Vec::with_capacity(count);
            for l in &lens {
                pos.push(p);
                p += l;
            }
            g.runs = vec![0];
        } else {
            end = (total - trail.0).max(start);
            let avail = (end - start - area_start - area_end).max(0);
            (g.runs, pos) = split_runs(&lens, avail, !horizontal);
            let n = g.runs.len();
            if n > 1 {
                for r in 0..n {
                    let (s, e) = (g.runs[r], g.runs.get(r + 1).copied().unwrap_or(count));
                    pad_run(&mut pos[s..e], &mut lens[s..e], avail);
                }
                // rotate runs so that selected run is first
                let sel = t.selected_tab().unwrap_or(0);
                let run = g.runs.iter().rposition(|s| *s <= sel).unwrap_or(0);
                g.runs.rotate_left(run);
            }
            for p in &mut pos {
                *p += start + area_start;
            }
        }
        let run_of = |i: usize| {
            // the start of the run is the largest one that is not after the tab
            (0..g.runs.len()).filter(|r| g.runs[*r] <= i).max_by_key(|r| g.runs[*r]).unwrap_or(0) as i32
        };

        // thickness of tab area; everything is aligned to the side of the content
        let tabs_th = th * g.runs.len() as i32 + area_width;
        let band = tabs_th.max(lead.1).max(trail.1);
        // converts location along the tab area, and distance to the content
        let rect = |p: i32, len: i32, dist: i32, th: i32| {
            let r = match placement {
                LEFT => Rectangle::new(b.x + band - dist - th, b.y + p, th, len),
                RIGHT => Rectangle::new(b.right() - band + dist, b.y + p, th, len),
                BOTTOM => Rectangle::new(b.x + p, b.bottom() - band + dist, len, th),
                _ => Rectangle::new(b.x + p, b.y + band - dist - th, len, th),
            };
            if ltr { r } else { Rectangle::new(b.x + b.right() - r.right(), r.y, r.width, r.height) }
        };
        g.rects = (0..count).map(|i| rect(pos[i], lens[i], area_inner + run_of(i) * th, th)).collect();
        g.view = rect(start, end - start, 0, band);
        g.buttons = buttons.into_iter().map(|(b, p, s)| (b, rect(p, s, area_inner, th))).collect();
        g.leading = t.tab_leading_component().map(|_| rect(0, lead.0, 0, lead.1));
        g.trailing = t.tab_trailing_component().map(|_| rect(trail_end - trail.0, trail.0, 0, trail.1));
        g.content = match placement {
            LEFT => Rectangle::new(b.x + band, b.y, b.width - band, b.height),
            RIGHT => Rectangle::new(b.x, b.y, b.width - band, b.height),
            BOTTOM => Rectangle::new(b.x, b.y, b.width, b.height - band),
            _ => Rectangle::new(b.x, b.y + band, b.width, b.height - band),
        };
        self.offset.set(self.offset.get().clamp(0, g.max_offset));
        // translate by scroll offset
        let o = self.offset.get();
        for r in &mut g.rects {
            if !horizontal {
                r.y -= o;
            } else if ltr {
                r.x -= o;
            } else {
                r.x += o;
            }
        }
        g
    }

    /// Distance of the begin of a tab to the begin of the visible area.
    fn view_location(t: &JideTabbedPane, g: &Geometry, r: Rectangle) -> i32 {
        if !is_horizontal(t.tab_placement()) {
            r.y - g.view.y
        } else if t.is_left_to_right() {
            r.x - g.view.x
        } else {
            g.view.right() - r.right()
        }
    }
    fn length(t: &JideTabbedPane, r: Rectangle) -> i32 {
        if is_horizontal(t.tab_placement()) { r.width } else { r.height }
    }

    fn ensure_visible(&self, t: &JideTabbedPane, index: usize) {
        let g = self.geometry(t);
        let Some(r) = g.rects.get(index).filter(|_| g.max_offset > 0).copied() else { return };
        let (p, len) = (Self::view_location(t, &g, r), Self::length(t, r));
        if p < 0 || len > g.extent {
            self.offset.set(self.offset.get() + p);
        } else if p + len > g.extent {
            self.offset.set(self.offset.get() + p + len - g.extent);
        }
    }
    /// Scrolls to the next or previous tab.
    fn scroll(&self, t: &JideTabbedPane, forward: bool) {
        let g = self.geometry(t);
        let locations = g.rects.iter().map(|r| Self::view_location(t, &g, *r));
        let d = if forward { locations.filter(|p| *p > 0).min() } else { locations.filter(|p| *p < 0).max() };
        let o = if forward { d.unwrap_or(0) } else { d.unwrap_or(-self.offset.get()) };
        self.offset.set((self.offset.get() + o).clamp(0, g.max_offset));
        t.changed();
    }
    fn is_button_enabled(&self, t: &JideTabbedPane, g: &Geometry, b: AreaButton) -> bool {
        match b {
            AreaButton::Backward => self.offset.get() > 0,
            AreaButton::Forward => self.offset.get() < g.max_offset,
            AreaButton::List => t.tab_count() > 0,
            AreaButton::Close => t.is_enabled() && t.selected_tab().is_some_and(|i| t.is_tab_closable_at(i)),
        }
    }

    /// Bounds of the close button of a tab.
    fn close_bounds(&self, t: &JideTabbedPane, r: Rectangle) -> Rectangle {
        let (i, s) = (self.insets_of_tab(t), self.close_size());
        // use one-third of right/left tab insets as gap between tab text and close button
        if !is_horizontal(t.tab_placement()) {
            Rectangle::new(r.x + (r.width - s) / 2, r.bottom() - (i.right / 3 * 2) - s, s, s)
        } else if t.is_left_to_right() {
            Rectangle::new(r.right() - (i.right / 3 * 2) - s, r.y + (r.height - s) / 2, s, s)
        } else {
            Rectangle::new(r.x + (i.left / 3 * 2), r.y + (r.height - s) / 2, s, s)
        }
    }

    fn hit(&self, t: &JideTabbedPane, x: i32, y: i32) -> Option<Hit> {
        let g = self.geometry(t);
        if let Some((b, _)) = g.buttons.iter().find(|(_, r)| r.contains(x, y)) {
            return Some(Hit::Button(*b));
        }
        if !g.view.contains(x, y) {
            return None;
        }
        let i = g.rects.iter().position(|r| r.contains(x, y))?;
        Some(if t.has_close_button(i) && self.close_bounds(t, g.rects[i]).contains(x, y) { Hit::TabClose(i) } else { Hit::Tab(i) })
    }

    /// Moves components that render tabs into a container that clips them.
    fn install_tab_components(&self, t: &JideTabbedPane) {
        let Some(strip) = self.strip.get() else { return };
        for i in 0..t.tab_count() {
            if let Some(c) = t.tab(i).and_then(|tab| tab.tab_component) {
                if c.parent() != Some(strip) {
                    if let Some(p) = c.parent() {
                        p.remove(c);
                    }
                    strip.add(c);
                }
            }
        }
    }

    //---- painting ----

    fn paint_tab(&self, g: &mut Graphics2D, t: &JideTabbedPane, geo: &Geometry, index: usize) {
        let r = geo.rects[index];
        let selected = t.selected_tab() == Some(index);
        let Some(tab) = t.tab(index) else { return };
        self.paint_tab_background(g, t, index, &tab, r);
        if tab.tab_component.is_none() && !self.editor.get().is_some_and(|(_, i)| i == index) {
            self.paint_title(g, t, geo, index, &tab);
        }
        self.paint_tab_border(g, t, geo, index);
        if t.has_close_button(index) {
            let hovering = matches!(self.hover.get(), Some(Hit::Tab(i) | Hit::TabClose(i)) if i == index);
            if hovering || !t.is_show_close_button_on_mouse_over() {
                self.paint_close_button(g, t, self.close_bounds(t, r), Hit::TabClose(index));
            }
        }
        if selected && self.is_card(t) {
            self.paint_selection(g, t, r);
        }
    }

    fn paint_tab_background(&self, g: &mut Graphics2D, t: &JideTabbedPane, index: usize, tab: &Tab, r: Rectangle) {
        let selected = t.selected_tab() == Some(index);
        let hovering = t.is_enabled() && tab.enabled && matches!(self.hover.get(), Some(Hit::Tab(i) | Hit::TabClose(i)) if i == index);
        let bg = if hovering && self.hover_color.is_some() {
            self.hover_color
        } else if selected {
            self.selected_background(t, tab)
        } else {
            color(tab.background, t.background())
        };
        let Some(bg) = bg else { return };
        g.set_color(bg);
        if self.is_card(t) && self.card_tab_arc > 0 {
            g.fill(&self.card_path(t.tab_placement(), r, false));
        } else {
            g.fill_rect(r.x, r.y, r.width, r.height);
        }
    }
    fn selected_background(&self, t: &JideTabbedPane, tab: &Tab) -> Option<Color> {
        if t.is_enabled() && self.focus_color.is_some() && fuu::is_permanent_focus_owner(t.component) {
            return self.focus_color;
        }
        self.selected_background.filter(|_| t.is_enabled()).or(tab.background).or_else(|| t.background())
    }

    /// Layouts title and icon for the bounds of a tab; as if the tab is at the top.
    fn layout_label(&self, t: &JideTabbedPane, index: usize, fm: &FontMetrics, title: Option<&str>, icon: Option<Dimension>, len: i32, th: i32) -> LabelLayout {
        let horizontal = is_horizontal(t.tab_placement());
        let ltr = !horizontal || t.is_left_to_right();
        let mut i = self.insets_of_tab(t);
        // use smaller insets if titles are clipped
        let clip = matches!(t.tab_resize_mode(), TabResizeMode::Fit | TabResizeMode::Fixed);
        if clip {
            (i.left, i.right) = (i.left.min(scale(6)), i.right.min(scale(6)));
        }
        let mut view = Rectangle::new(i.left, i.top, len - i.width(), th - i.height());
        if t.has_close_button(index) {
            view.width -= self.close_size();
            view.x += if ltr { 0 } else { self.close_size() };
        }
        if t.is_show_gripper() {
            let s = scale(if horizontal { 8 } else { 6 });
            view.width -= s;
            view.x += if ltr { s } else { 0 };
        }
        let gap = scale(self.text_icon_gap);
        let text = title.map(|s| {
            if !clip || HtmlView::get(s, fm.font()).is_some() {
                s.to_string()
            } else {
                clip_title(fm, s, view.width - icon.map_or(0, |i| i.width + gap))
            }
        });
        let spec = LabelSpec {
            ltr,
            text: text.as_deref(),
            icon_size: icon,
            vertical_alignment: CENTER,
            horizontal_alignment: CENTER,
            vertical_text_position: CENTER,
            horizontal_text_position: TRAILING,
            icon_text_gap: gap,
        };
        layout_compound_label(fm, &spec, view)
    }
    /// Converts bounds in a tab at the top to the location of a tab.
    fn to_tab(t: &JideTabbedPane, tab: Rectangle, r: Rectangle) -> Rectangle {
        if is_horizontal(t.tab_placement()) {
            Rectangle::new(tab.x + r.x, tab.y + r.y, r.width, r.height)
        } else {
            Rectangle::new(tab.x + r.y, tab.y + r.x, r.height, r.width)
        }
    }

    fn paint_title(&self, g: &mut Graphics2D, t: &JideTabbedPane, geo: &Geometry, index: usize, tab: &Tab) {
        let placement = t.tab_placement();
        let horizontal = is_horizontal(placement);
        let tr = geo.rects[index];
        let (len, th) = if horizontal { (tr.width, tr.height) } else { (tr.height, tr.width) };
        let fm = FontMetrics::new(&self.tab_font(t, index));
        let icon = Self::tab_icon(t, tab);
        let icon_size = icon.as_ref().map(|i| if horizontal { Dimension::new(i.icon_width(), i.icon_height()) } else { Dimension::new(i.icon_height(), i.icon_width()) });
        let compressed = t.tab_resize_mode() == TabResizeMode::Compressed && t.selected_tab() != Some(index);
        let title = t.display_title_at(index).filter(|_| !compressed);
        let title = title.as_deref();
        let l = self.layout_label(t, index, &fm, title, icon_size, len, th);
        if let Some(icon) = icon {
            let r = Self::to_tab(t, tr, l.icon_rect);
            icon.paint_icon(Some(t.component), g, r.x, r.y);
        }
        let fg = if !t.is_enabled() || !tab.enabled { self.disabled_foreground } else { color(tab.foreground, t.foreground()) };
        let Some(fg) = fg.filter(|_| !l.text.is_empty()) else { return };
        let r = Self::to_tab(t, tr, l.text_rect);
        g.with_saved(|g| {
            match placement {
                LEFT => {
                    g.translate_i(0, r.height);
                    g.rotate_around(-std::f32::consts::FRAC_PI_2, r.x as f32, r.y as f32);
                }
                RIGHT => {
                    g.translate_i(r.width, 0);
                    g.rotate_around(std::f32::consts::FRAC_PI_2, r.x as f32, r.y as f32);
                }
                _ => {}
            }
            g.set_font(fm.font());
            g.set_color(fg);
            // bounds before rotation
            let r = Rectangle::new(r.x, r.y, l.text_rect.width, l.text_rect.height);
            if !HtmlView::paint_text(g, t.component, &l.text, fm.font(), r) {
                let mnemonic = if flatlaf::laf::is_show_mnemonics() { tab.mnemonic_index } else { -1 };
                fuu::draw_string_underline_char_at(Some(t.component), g, &l.text, mnemonic, r.x, r.y + fm.ascent());
            }
        });
    }

    fn separator_color(&self) -> Option<Color> {
        self.tab_separator_color.or(self.content_area_color)
    }
    fn paint_tab_border(&self, g: &mut Graphics2D, t: &JideTabbedPane, geo: &Geometry, index: usize) {
        let r = geo.rects[index];
        let sel = t.selected_tab();
        let card = self.is_card(t);
        let Some(col) = self.separator_color() else { return };
        let last_in_run = index + 1 == t.tab_count() || geo.runs.contains(&(index + 1));
        // some separators need to be omitted if selected tab is painted as card
        let omit = card && (sel == Some(index) || sel == Some(index + 1));
        if !last_in_run && !omit && Self::bool_property(t, TABBED_PANE_SHOW_TAB_SEPARATORS, self.show_tab_separators) {
            let sw = scale_f(1.0);
            let offset = if self.tab_separators_full_height { 0.0 } else { scale_f(5.0) };
            let (x, y, w, h) = (r.x as f32, r.y as f32, r.width as f32, r.height as f32);
            g.set_color(col);
            if !is_horizontal(t.tab_placement()) {
                // paint tab separator at bottom side
                g.fill_rect_f(x + offset, y + h - sw, w - offset * 2.0, sw);
            } else {
                // paint tab separator at right (or left) side
                g.fill_rect_f(if t.is_left_to_right() { x + w - sw } else { x }, y + offset, sw, h - offset * 2.0);
            }
        }
        if card && sel == Some(index) {
            let mut path = Path2D::even_odd();
            path.append(&self.card_path(t.tab_placement(), r, false));
            path.append(&self.card_path(t.tab_placement(), r, true));
            g.set_color(col);
            g.fill(&path.into());
        }
    }
    /// Path of a card tab; the inner path is reduced by the border at all sides except the
    /// one adjacent to the content.
    fn card_path(&self, placement: i32, r: Rectangle, inner: bool) -> Shape {
        let bw = if inner { scale_f(self.content_separator_height as f32) } else { 0.0 };
        let arc = scale_f(self.card_tab_arc as f32) / 2.0 - bw;
        let (x, y, w, h) = (r.x as f32, r.y as f32, r.width as f32, r.height as f32);
        let p = fuu::create_round_rectangle_path;
        match placement {
            BOTTOM => p(x + bw, y, w - bw * 2.0, h - bw, 0.0, 0.0, arc, arc),
            LEFT => p(x + bw, y + bw, w - bw, h - bw * 2.0, arc, 0.0, arc, 0.0),
            RIGHT => p(x, y + bw, w - bw, h - bw * 2.0, 0.0, arc, 0.0, arc),
            _ => p(x + bw, y + bw, w - bw * 2.0, h - bw, arc, arc, 0.0, 0.0),
        }
    }

    /// Paints the selection indicator of the tab at the given bounds.
    fn paint_selection(&self, g: &mut Graphics2D, t: &JideTabbedPane, r: Rectangle) {
        let Some(col) = (if t.is_enabled() { self.underline_color } else { self.disabled_underline_color }) else { return };
        g.set_color(col);
        let placement = t.tab_placement();
        if self.is_card(t) {
            let sh = scale(self.card_tab_selection_height);
            let s = match placement {
                BOTTOM => Rectangle::new(r.x, r.bottom() - sh, r.width, sh),
                LEFT => Rectangle::new(r.x, r.y, sh, r.height),
                RIGHT => Rectangle::new(r.right() - sh, r.y, sh, r.height),
                _ => Rectangle::new(r.x, r.y, r.width, sh),
            };
            if self.card_tab_arc <= 0 {
                g.fill_rect(s.x, s.y, s.width, s.height);
            } else {
                // selection may be part of the corner arc
                g.with_saved(|g| {
                    g.clip_rect_i(s.x, s.y, s.width, s.height);
                    g.fill(&self.card_path(placement, r, false));
                });
            }
            return;
        }
        let sh = scale(self.tab_selection_height);
        // also paint over the content separator
        let i = self.separator_insets(t, scale(self.content_separator_height));
        match placement {
            BOTTOM => g.fill_rect(r.x, r.y - i.bottom, r.width, sh),
            LEFT => g.fill_rect(r.right() + i.left - sh, r.y, sh, r.height),
            RIGHT => g.fill_rect(r.x - i.right, r.y, sh, r.height),
            _ => g.fill_rect(r.x, r.bottom() + i.top - sh, r.width, sh),
        }
    }

    fn paint_content_border(&self, g: &mut Graphics2D, t: &JideTabbedPane, geo: &Geometry) {
        let placement = t.tab_placement();
        let r = geo.content;
        let (x, y, w, h) = (r.x as f32, r.y as f32, r.width as f32, r.height as f32);
        let sh = scale_f(self.content_separator_height as f32);
        // multiply by 100 because insets do not use floats
        let i = self.separator_insets(t, (sh * 100.0).round() as i32);
        let f = |v: i32| v as f32 / 100.0;
        let mut path = Path2D::even_odd();
        path.append_rect(x, y, w, h);
        path.append_rect(x + f(i.left), y + f(i.top), w - f(i.left) - f(i.right), h - f(i.top) - f(i.bottom));

        // card tab gap for the selected tab
        if let Some(sel) = t.selected_tab().filter(|_| self.is_card(t)) {
            let tr = geo.rects[sel];
            // visible part of the tab along the tab area
            let clip = |start: i32, end: i32, v0: i32, v1: i32| ((start as f32 + sh).max(v0 as f32), (end as f32 - sh).min(v1 as f32));
            let v = geo.view;
            let gap = if is_horizontal(placement) {
                let (a, b) = clip(tr.x, tr.right(), v.x, v.right());
                (b > a).then_some((a, if placement == BOTTOM { y + h - sh } else { y }, b - a, sh))
            } else {
                let (a, b) = clip(tr.y, tr.bottom(), v.y, v.bottom());
                (b > a).then_some((if placement == LEFT { x } else { x + w - sh }, a, sh, b - a))
            };
            if let Some((x, y, w, h)) = gap {
                path.append_rect(x, y, w, h);
                // fill gap with the background of the tab
                if let Some(bg) = t.tab(sel).and_then(|tab| self.selected_background(t, &tab)) {
                    g.set_color(bg);
                    g.fill_rect_f(x, y, w, h);
                }
            }
        }
        if let Some(col) = self.content_area_color {
            g.set_color(col);
            g.fill(&path.into());
        }
    }

    fn paint_close_button(&self, g: &mut Graphics2D, t: &JideTabbedPane, r: Rectangle, hit: Hit) {
        let b = self.close_button.get().unwrap_or_else(|| {
            let b = Component::new(Kind::Button);
            self.close_button.set(Some(b));
            b
        });
        // update state
        let hover = self.hover.get() == Some(hit);
        b.set_rollover(hover);
        b.set_armed(hover && self.pressed.get() == Some(hit));
        b.set_pressed(hover && self.pressed.get() == Some(hit));
        b.set_background(t.background());
        b.set_foreground(t.foreground());
        let s = self.close_size();
        self.close_icon.paint_icon(Some(b), g, r.x + (r.width - s) / 2, r.y + (r.height - s) / 2);
    }

    fn paint_button(&self, g: &mut Graphics2D, t: &JideTabbedPane, geo: &Geometry, button: AreaButton, r: Rectangle) {
        let hit = Hit::Button(button);
        if button == AreaButton::Close {
            return self.paint_close_button(g, t, r, hit);
        }
        let placement = t.tab_placement();
        let enabled = self.is_button_enabled(t, geo, button);
        if enabled {
            // paint hover or pressed background
            let hover = self.hover.get() == Some(hit);
            let bg = self.button_pressed_background.filter(|_| hover && self.pressed.get() == Some(hit)).or(self.button_hover_background.filter(|_| hover));
            if let Some(bg) = bg {
                let i = rotate_insets(self.button_insets, placement);
                g.set_color(bg);
                fuu::paint_component_background(g, r.x + i.left, r.y + i.top, r.width - i.width(), r.height - i.height(), 0.0, scale_f(self.button_arc as f32));
            }
        }
        let ltr = t.is_left_to_right();
        let direction = match (button, placement) {
            (AreaButton::List, BOTTOM) => NORTH,
            (AreaButton::List, LEFT) => EAST,
            (AreaButton::List, RIGHT) => WEST,
            (AreaButton::List, _) => SOUTH,
            (AreaButton::Backward, LEFT | RIGHT) => NORTH,
            (_, LEFT | RIGHT) => SOUTH,
            (AreaButton::Backward, _) => if ltr { WEST } else { EAST },
            _ => if ltr { EAST } else { WEST },
        };
        if let Some(col) = if enabled { self.foreground } else { self.disabled_foreground } {
            g.set_color(col);
            fuu::paint_arrow(g, r.x, r.y, r.width, r.height, direction, fuu::is_chevron(self.arrow_type.as_deref()), 10, 1.0, 0.0, 0.0);
        }
    }

    //---- actions ----

    /// Shows a menu with all tabs.
    fn show_list(&self, t: &JideTabbedPane, r: Rectangle) {
        let c = t.component;
        let popup = Component::new_popup_menu();
        for i in 0..t.tab_count() {
            let Some(tab) = t.tab(i) else { continue };
            let title = t.display_title_at(i).filter(|s| !s.is_empty()).unwrap_or_else(|| format!("{}. Tab", i + 1));
            let item = Component::menu_item(&title);
            item.set_icon(tab.icon.clone());
            item.set_tooltip_text(tab.tooltip.as_deref());
            item.set_enabled(c.is_enabled() && tab.enabled);
            if t.selected_tab() == Some(i) {
                item.set_font(Some(item.font_or_default().derive_style(Font::BOLD)));
            }
            popup.add(item.on_action(move |_| {
                if let Some(t) = Some(c).filter(|c| c.is_alive()).and_then(JideTabbedPane::of) {
                    t.set_selected_tab(Some(i));
                    t.scroll_tab_to_visible(i);
                }
            }));
        }
        t.data.list_popup.set(Some(popup));
        popup.set_left_to_right_tree(c.is_left_to_right());
        popup.add_popup_menu_listener(|p, e| {
            if e == PopupMenuEvent::WillBecomeInvisible {
                timer::invoke_later(move || p.dispose());
            }
        });
        let d = popup.preferred_size();
        let (x, y) = match t.tab_placement() {
            BOTTOM => (r.right() - d.width, r.y - d.height),
            LEFT => (r.right(), r.bottom() - d.height),
            RIGHT => (r.x - d.width, r.bottom() - d.height),
            _ => (r.right() - d.width, r.bottom()),
        };
        let x = if is_horizontal(t.tab_placement()) && !c.is_left_to_right() { r.x } else { x };
        popup.show_popup(c, x, y);
    }

    fn start_editing(&self, t: &JideTabbedPane, index: usize) {
        self.stop_editing(t, true);
        let (Some(strip), Some(tab)) = (self.strip.get(), t.tab(index)) else { return };
        if !t.is_enabled() || !tab.enabled || tab.tab_component.is_some() {
            return;
        }
        let v = t.data.start_validator.borrow().clone();
        if v.is_some_and(|v| !v(t, index)) {
            return;
        }
        self.ensure_visible(t, index);
        let c = t.component;
        let f = Component::text_field(tab.title.as_deref().unwrap_or(""), 0);
        f.set_font(Some(self.tab_font(t, index)));
        let stop = move |apply: bool| {
            // the event may be sent while the text field is handling another event
            timer::invoke_later(move || {
                if let Some(t) = Some(c).filter(|c| c.is_alive()).and_then(JideTabbedPane::of) {
                    if with_ui::<FlatJideTabbedPaneUI, _>(c, |ui| ui.editor.get().map(|e| e.0)).flatten() == Some(f) {
                        t.stop_tab_editing(apply);
                    }
                }
            });
        };
        f.on_action(move |f| {
            if JideTabbedPane::of(c).is_some_and(|t| t.is_title_valid(index, &f.text())) {
                stop(true);
            }
        });
        add_event_handler(f, Rc::new(move |_, e| match e {
            Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key == "ESCAPE" => {
                stop(false);
                true
            }
            Event::Focus(e) if !e.gained && !e.temporary => {
                stop(true);
                false
            }
            _ => false,
        }));
        self.editor.set(Some((f, index)));
        strip.add(f);
        t.changed();
        t.validate();
        f.request_focus();
        f.select_all();
        t.fire_editing(index, TabEditingEvent::Started);
    }
    fn stop_editing(&self, t: &JideTabbedPane, apply: bool) {
        let Some((f, index)) = self.editor.take() else { return };
        let text = f.text();
        if f.has_focus() {
            t.request_focus();
        }
        f.dispose();
        t.changed();
        let old = t.tab(index).and_then(|tab| tab.title);
        let changed = index < t.tab_count() && old.as_deref() != Some(&text);
        if !apply || changed && !t.is_title_valid(index, &text) {
            t.fire_editing(index, TabEditingEvent::Canceled);
            return;
        }
        if changed {
            t.set_tab_title_at(index, Some(&text));
            let l = t.data.title_listener.borrow().clone();
            if let Some(l) = l {
                l(t, index);
            }
        }
        t.fire_editing(index, TabEditingEvent::Stopped);
    }

    fn set_hover(&self, t: &JideTabbedPane, hover: Option<Hit>) {
        if self.hover.replace(hover) != hover {
            t.repaint();
        }
    }
    fn press_button(&self, t: &JideTabbedPane, button: AreaButton) {
        let g = self.geometry(t);
        if !t.is_enabled() || !self.is_button_enabled(t, &g, button) {
            return;
        }
        match button {
            AreaButton::Backward | AreaButton::Forward => {
                let forward = button == AreaButton::Forward;
                self.scroll(t, forward);
                let c = t.component;
                self.auto_repeat.start(300, Some(100), move || {
                    if let Some(t) = Some(c).filter(|c| c.is_alive()).and_then(JideTabbedPane::of) {
                        with_ui::<FlatJideTabbedPaneUI, _>(c, |ui| {
                            if ui.hover.get() == Some(Hit::Button(button)) {
                                ui.scroll(&t, forward);
                            }
                        });
                    }
                });
            }
            AreaButton::List => {
                if let Some((_, r)) = g.buttons.iter().find(|(b, _)| *b == button) {
                    self.show_list(t, *r);
                }
            }
            AreaButton::Close => {}
        }
    }

    fn handle_mouse(&self, t: &JideTabbedPane, e: &MouseEvent) -> bool {
        let hit = if e.kind == MouseEventKind::Exited { None } else { self.hit(t, e.x, e.y) };
        match e.kind {
            MouseEventKind::Pressed => {
                self.set_hover(t, hit);
                if !e.is_left() {
                    if let (Some(Hit::Tab(i)), MouseButton::Right, true) = (hit, e.button, t.is_right_click_select() && t.is_enabled()) {
                        if t.is_tab_enabled_at(i) {
                            t.set_selected_tab(Some(i));
                        }
                    }
                    return hit.is_some();
                }
                self.pressed.set(hit);
                t.repaint();
                match hit {
                    Some(Hit::Button(b)) => self.press_button(t, b),
                    Some(Hit::Tab(i)) if t.is_enabled() && t.is_tab_enabled_at(i) => {
                        if e.click_count == 2 && t.is_tab_editing_allowed() {
                            self.start_editing(t, i);
                        } else if t.selected_tab() != Some(i) {
                            t.set_selected_tab(Some(i));
                        } else {
                            t.request_focus();
                        }
                    }
                    _ => {}
                }
                hit.is_some()
            }
            MouseEventKind::Released => {
                self.auto_repeat.stop();
                let pressed = self.pressed.take();
                self.set_hover(t, hit);
                t.repaint();
                if !t.is_enabled() || hit.is_none() {
                    return false;
                }
                match hit {
                    Some(Hit::TabClose(i)) if pressed == hit => t.close_tab(i),
                    Some(Hit::Button(AreaButton::Close)) if pressed == hit => {
                        if let Some(i) = t.selected_tab() {
                            t.close_tab(i);
                        }
                    }
                    Some(Hit::Tab(i) | Hit::TabClose(i)) if e.button == MouseButton::Middle && t.is_close_tab_on_middle_button() => t.close_tab(i),
                    _ => {}
                }
                if t.component.is_alive() {
                    // another tab may be at this location now
                    self.set_hover(t, self.hit(t, e.x, e.y));
                }
                true
            }
            MouseEventKind::Clicked => false,
            _ => {
                self.set_hover(t, hit);
                e.kind == MouseEventKind::Dragged && self.pressed.get().is_some()
            }
        }
    }

    fn handle_wheel(&self, t: &JideTabbedPane, e: &MouseWheelEvent) -> bool {
        if !t.is_scroll_selected_tab_on_wheel() || !t.is_enabled() || !self.geometry(t).view.contains(e.x, e.y) {
            return false;
        }
        let delta = if e.delta_y != 0.0 { e.delta_y } else { e.delta_x };
        if let Some(i) = self.next_enabled(t, delta > 0.0, false) {
            t.set_selected_tab(Some(i));
        }
        true
    }

    /// Next enabled tab after the selected tab.
    fn next_enabled(&self, t: &JideTabbedPane, forward: bool, wrap: bool) -> Option<usize> {
        let (n, cur) = (t.tab_count(), t.selected_tab()?);
        (1..n)
            .filter(|d| wrap || if forward { cur + d < n } else { *d <= cur })
            .map(|d| if forward { (cur + d) % n } else { (cur + n - d) % n })
            .find(|i| t.is_tab_enabled_at(*i))
    }
    /// Tab in the adjacent run.
    fn adjacent_tab(&self, t: &JideTabbedPane, dx: i32, dy: i32) -> Option<usize> {
        let g = self.geometry(t);
        let r = *g.rects.get(t.selected_tab()?)?;
        let (x, y) = (r.x + r.width / 2 + dx * r.width, r.y + r.height / 2 + dy * r.height);
        g.rects.iter().position(|r| r.contains(x, y)).filter(|i| t.is_tab_enabled_at(*i))
    }
    fn handle_key(&self, t: &JideTabbedPane, e: &KeyEvent) -> bool {
        if e.kind != KeyEventKind::Pressed || !t.is_enabled() {
            return false;
        }
        let ks = e.key_stroke();
        let action = t.has_focus().then(|| lookup_action("TabbedPane.focusInputMap", &ks)).flatten();
        let Some(action) = action.or_else(|| lookup_action("TabbedPane.ancestorInputMap", &ks)) else { return false };
        let horizontal = is_horizontal(t.tab_placement());
        let ltr = t.is_left_to_right();
        let target = match action.as_str() {
            "navigateNext" | "navigatePageDown" => self.next_enabled(t, true, true),
            "navigatePrevious" | "navigatePageUp" => self.next_enabled(t, false, true),
            "navigateRight" if horizontal => self.next_enabled(t, ltr, true),
            "navigateLeft" if horizontal => self.next_enabled(t, !ltr, true),
            "navigateDown" if !horizontal => self.next_enabled(t, true, true),
            "navigateUp" if !horizontal => self.next_enabled(t, false, true),
            "navigateRight" => self.adjacent_tab(t, 1, 0),
            "navigateLeft" => self.adjacent_tab(t, -1, 0),
            "navigateDown" => self.adjacent_tab(t, 0, 1),
            "navigateUp" => self.adjacent_tab(t, 0, -1),
            "requestFocus" => {
                t.request_focus();
                return true;
            }
            "requestFocusForVisibleComponent" => {
                if let Some(c) = t.selected_component() {
                    c.request_focus();
                }
                return true;
            }
            "scrollTabsForwardAction" => {
                self.scroll(t, true);
                return true;
            }
            "scrollTabsBackwardAction" => {
                self.scroll(t, false);
                return true;
            }
            _ => return false,
        };
        if target.is_some() {
            t.set_selected_tab(target);
        }
        true
    }

    fn size(&self, c: Component, minimum: bool) -> Option<Dimension> {
        let t = JideTabbedPane::of(c)?;
        let count = t.tab_count();
        let mut d = Dimension::default();
        if t.is_show_tab_content() {
            for p in (0..count).filter_map(|i| t.tab_component(i)) {
                let s = if minimum { p.minimum_size() } else { p.preferred_size() };
                d = Dimension::new(d.width.max(s.width), d.height.max(s.height));
            }
        }
        let i = self.insets_of_content(&t);
        let (mut w, mut h) = (d.width + i.width(), d.height + i.height());
        if t.is_tab_shown() && count > 0 {
            let horizontal = is_horizontal(t.tab_placement());
            let sizes: Vec<(i32, i32)> = (0..count).map(|i| self.preferred_tab_size(&t, i)).collect();
            let area = self.insets_of_area(&t);
            let (along, across) = if horizontal { (area.width(), area.height()) } else { (area.height(), area.width()) };
            let len = if horizontal { &mut w } else { &mut h };
            if !minimum && t.tab_resize_mode() != TabResizeMode::Fit {
                *len = (*len).max(sizes.iter().map(|s| s.0).max().unwrap_or(0) + along);
            }
            let runs = if t.is_scroll() {
                1
            } else {
                let lens: Vec<i32> = sizes.iter().map(|s| s.0).collect();
                split_runs(&lens, *len - along, !horizontal).0.len() as i32
            };
            let mut band = sizes.iter().map(|s| s.1).max().unwrap_or(0) * runs + across;
            for e in [t.tab_leading_component(), t.tab_trailing_component()].into_iter().flatten().filter(|e| e.is_visible()) {
                let d = e.preferred_size();
                band = band.max(if horizontal { d.height } else { d.width });
            }
            *(if horizontal { &mut h } else { &mut w }) += band;
        }
        let i = c.insets();
        Some(Dimension::new(w + i.width(), h + i.height()))
    }
}

impl ComponentUI for FlatJideTabbedPaneUI {
    fn is_title_bar_caption_at(&self, c: Component, x: i32, y: i32) -> Option<Option<bool>> {
        // location on tabs do not move the window; check children for other locations
        Some(ComponentUI::tab_at(self, c, x, y).map(|_| false))
    }
    fn tab_bounds(&self, c: Component, index: usize) -> Option<Rectangle> {
        self.geometry(&JideTabbedPane::of(c)?).rects.get(index).copied()
    }
    fn tab_at(&self, c: Component, x: i32, y: i32) -> Option<usize> {
        match self.hit(&JideTabbedPane::of(c)?, x, y)? {
            Hit::Tab(i) | Hit::TabClose(i) => Some(i),
            Hit::Button(_) => None,
        }
    }

    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "JideTabbedPane.");
        if ui_manager::get("JideTabbedPane.font").is_null() {
            c.set_font_ex(ui_manager::get_font("TabbedPane.font"), true);
        }
        install_opaque(c, true);
        let strip = Component::new_raw(Kind::Custom("tabs"));
        strip.set_opaque(false);
        strip.set_ui(Some(Rc::new(StripUI)));
        c.add(strip);
        self.strip.set(Some(strip));
        if let Some(t) = JideTabbedPane::of(c) {
            self.install_tab_components(&t);
        }
        self.scroll_to_selected.set(true);
    }
    fn uninstall_ui(&self, c: Component) {
        self.auto_repeat.stop();
        if let Some((f, _)) = self.editor.take() {
            f.dispose();
        }
        if let Some(strip) = self.strip.take() {
            // keep components of the application
            for i in 0..c.tab_count() {
                if let Some(t) = c.tab(i).and_then(|t| t.tab_component).filter(|t| t.is_alive() && t.parent() == Some(strip)) {
                    strip.remove(t);
                }
            }
            strip.dispose();
        }
        if let Some(b) = self.close_button.take() {
            b.dispose();
        }
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let Some(t) = JideTabbedPane::of(c) else { return };
        let geo = self.geometry(&t);
        if !t.is_tab_shown() || geo.rects.is_empty() {
            return;
        }
        let old = fuu::set_rendering_hints(g);
        self.paint_content_border(g, &t, &geo);
        let sel = t.selected_tab();
        let v = geo.view;
        g.with_saved(|g| {
            g.clip_rect_i(v.x, v.y, v.width, v.height);
            for i in (0..geo.rects.len()).filter(|i| Some(*i) != sel).chain(sel) {
                let r = geo.rects[i];
                if g.hit_clip(r.x, r.y, r.width, r.height) {
                    self.paint_tab(g, &t, &geo, i);
                }
            }
        });
        if let Some(i) = sel.filter(|_| !self.is_card(&t)) {
            // the selection indicator is also painted over the content separator
            let s = self.separator_insets(&t, scale(self.content_separator_height));
            g.with_saved(|g| {
                let (l, u) = if is_horizontal(t.tab_placement()) { (0, s.bottom) } else { (s.right, 0) };
                let (w, h) = if is_horizontal(t.tab_placement()) { (0, s.top + s.bottom) } else { (s.left + s.right, 0) };
                g.clip_rect_i(v.x - l, v.y - u, v.width + w, v.height + h);
                self.paint_selection(g, &t, geo.rects[i]);
            });
        }
        for (b, r) in &geo.buttons {
            self.paint_button(g, &t, &geo, *b, *r);
        }
        fuu::reset_rendering_hints(g, old);
    }

    fn layout(&self, c: Component) -> bool {
        let Some(t) = JideTabbedPane::of(c) else { return true };
        if self.last_size.replace(c.size()) != c.size() {
            self.scroll_to_selected.set(true);
        }
        if self.scroll_to_selected.take() {
            if let Some(i) = t.selected_tab() {
                self.ensure_visible(&t, i);
            }
        }
        let g = self.geometry(&t);
        // content
        if let Some(p) = t.selected_component() {
            p.set_bounds(if t.is_show_tab_content() { fuu::subtract_insets(g.content, self.insets_of_content(&t)) } else { Rectangle::default() });
        }
        for (edge, r) in [(t.tab_leading_component(), g.leading), (t.tab_trailing_component(), g.trailing)] {
            if let Some(e) = edge {
                e.set_bounds(r.unwrap_or_default());
            }
        }
        // components that render tabs, and editor
        if let Some(strip) = self.strip.get() {
            strip.set_bounds(g.view);
            let i = self.insets_of_tab(&t);
            for (n, r) in g.rects.iter().enumerate() {
                let r = Rectangle::new(r.x - g.view.x, r.y - g.view.y, r.width, r.height);
                if let Some(tc) = t.tab(n).and_then(|tab| tab.tab_component) {
                    let d = tc.preferred_size();
                    tc.set_bounds_xywh(r.x + (r.width - d.width) / 2, r.y + (r.height - d.height + 1) / 2, d.width, d.height);
                }
                if let Some((f, _)) = self.editor.get().filter(|e| e.1 == n) {
                    let d = f.preferred_size();
                    let (w, h) = (r.width - i.left, d.height.min(r.height));
                    f.set_bounds_xywh(r.x + i.left / 2, r.y + (r.height - h) / 2, w, h);
                }
            }
        }
        true
    }

    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        self.size(c, false)
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.size(c, true)
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i16::MAX as i32, i16::MAX as i32))
    }

    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        let Some(t) = JideTabbedPane::of(c) else { return };
        match name {
            "selectedIndex" => {
                if self.editor.get().is_some_and(|e| Some(e.1) != t.selected_tab()) {
                    self.stop_editing(&t, true);
                }
                self.scroll_to_selected.set(true);
                t.changed();
            }
            "tabPlacement" | "tabLayoutPolicy" | "componentOrientation" => {
                self.offset.set(0);
                self.scroll_to_selected.set(true);
                t.changed();
            }
            // a component that renders a tab was changed
            "indexForTabComponent" => {
                self.install_tab_components(&t);
                t.changed();
            }
            _ if name.starts_with("JTabbedPane.") => t.changed(),
            _ => {}
        }
    }

    fn handle_event(&self, c: Component, e: &Event) -> bool {
        let Some(t) = JideTabbedPane::of(c) else { return false };
        match e {
            Event::Mouse(m) => self.handle_mouse(&t, m),
            Event::Wheel(w) => self.handle_wheel(&t, w),
            Event::Key(k) => self.handle_key(&t, k),
            Event::Focus(_) => {
                c.repaint();
                false
            }
            _ => false,
        }
    }
    fn tooltip_text(&self, c: Component, x: i32, y: i32) -> Option<String> {
        c.tab(ComponentUI::tab_at(self, c, x, y)?)?.tooltip
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Container for components that render tabs.
struct StripUI;

impl ComponentUI for StripUI {
    fn layout(&self, _c: Component) -> bool {
        // done by the layout of the tabbed pane
        true
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_tabs_are_shrunk_first() {
        let mut l = [60, 99, 81];
        fit_lengths(&mut l, 200);
        assert_eq!(l, [60, 70, 70]);
        fit_lengths(&mut l, 100);
        assert_eq!(l, [33, 33, 34]);
    }

    #[test]
    fn runs() {
        // same tab sizes as in JIDE for a 300 pixel wide tabbed pane with 6 tabs
        let mut lens = [60, 99, 81, 60, 60, 60];
        let (runs, mut pos) = split_runs(&lens, 300, false);
        assert_eq!(runs, [0, 3]);
        pad_run(&mut pos[..3], &mut lens[..3], 300);
        assert_eq!((&pos[..3], &lens[..3]), (&[0, 75, 199][..], &[75, 124, 101][..]));
    }
}
