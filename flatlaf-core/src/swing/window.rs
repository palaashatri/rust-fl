//! Windows and root panes (`JFrame`, `JDialog`, `JRootPane`, `JLayeredPane`).
//!
//! Windows are shown by a [`WindowHost`], which is installed by the windowing layer.
//! Without host, windows can be used for layout and off-screen painting.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::layout::{BorderLayout};
use crate::defaults::value::Value;
use crate::graphics::Image;
use crate::laf::client_properties::USE_WINDOW_DECORATIONS;
use crate::style_fields;
use crate::ui::component::{Component, Kind};
use crate::ui::flat_ui_utils as fuu;
use crate::ui::LayoutManager;
use crate::util::geom::{Dimension, Insets, Point, Rectangle};

style_fields! {
    /// Properties of windows.
    pub struct WindowProps {
        "title" title: Option<String> = None,
        "resizable" resizable: bool = true,
        "undecorated" undecorated: bool = false,
        "maximized" maximized: bool = false,
        "iconified" iconified: bool = false,
        "fullScreen" full_screen: bool = false,
        "alwaysOnTop" always_on_top: bool = false,
        "opacity" opacity: f32 = 1.0,
        "modal" modal: bool = false,
    }
}

/// Window decoration styles (`JRootPane.setWindowDecorationStyle()`).
pub mod decoration {
    pub const NONE: i32 = 0;
    pub const FRAME: i32 = 1;
    pub const PLAIN_DIALOG: i32 = 2;
    pub const INFORMATION_DIALOG: i32 = 3;
    pub const ERROR_DIALOG: i32 = 4;
    pub const COLOR_CHOOSER_DIALOG: i32 = 5;
    pub const FILE_CHOOSER_DIALOG: i32 = 6;
    pub const QUESTION_DIALOG: i32 = 7;
    pub const WARNING_DIALOG: i32 = 8;
}

style_fields! {
    /// Properties of root panes.
    pub struct RootPaneProps {
        "windowDecorationStyle" window_decoration_style: i32 = decoration::NONE,
    }
}

/// Layers of layered panes (`JLayeredPane`).
pub mod layer {
    pub const FRAME_CONTENT: i32 = -30000;
    pub const DEFAULT: i32 = 0;
    pub const PALETTE: i32 = 100;
    pub const MODAL: i32 = 200;
    pub const POPUP: i32 = 300;
    pub const DRAG: i32 = 400;
}

/// What happens when the user closes a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CloseOperation {
    DoNothing,
    #[default]
    Hide,
    Dispose,
    /// Exits the application.
    Exit,
}

/// Type of a window (`java.awt.Window.Type`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowType {
    #[default]
    Normal,
    /// Small window such as a tool window or palette.
    Utility,
}

type WindowListener = Rc<dyn Fn(Component)>;
type ClosingListener = Rc<dyn Fn(Component) -> bool>;

#[derive(Default)]
struct WindowModel {
    owner: Cell<Option<Component>>,
    icon_images: RefCell<Vec<Image>>,
    close_operation: Cell<CloseOperation>,
    closing_listeners: RefCell<Vec<ClosingListener>>,
    closed_listeners: RefCell<Vec<WindowListener>>,
    /// bounds to restore if the window is maximized
    normal_bounds: Cell<Option<Rectangle>>,
    /// bounds of the maximized window
    maximized_bounds: Cell<Option<Rectangle>>,
    window_type: Cell<WindowType>,
    /// last focus owner while the window was active
    recent_focus: Cell<Option<Component>>,
}

#[derive(Default)]
struct RootPaneModel {
    layered_pane: Cell<Option<Component>>,
    content_pane: Cell<Option<Component>>,
    glass_pane: Cell<Option<Component>>,
    menu_bar: Cell<Option<Component>>,
}

/// Direction for resizing windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeDirection {
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

/// Shows windows on the screen.
pub trait WindowHost {
    fn window_shown(&self, w: Component);
    fn window_hidden(&self, w: Component);
    /// Moves the window to the front.
    fn window_to_front(&self, _w: Component) {}
    /// Lets the window system move the window; returns `false` if not supported.
    fn begin_move(&self, _w: Component) -> bool {
        false
    }
    /// Lets the window system resize the window; returns `false` if not supported.
    fn begin_resize(&self, _w: Component, _d: ResizeDirection) -> bool {
        false
    }
    /// The property "maximized", "iconified" or "fullScreen" of the window was changed.
    fn window_state_changed(&self, _w: Component) {}
    /// Shows the menu of the window system for a window.
    fn show_window_menu(&self, _w: Component, _p: Point) {}
    /// Usable bounds of the screen that contains the window.
    fn screen_bounds(&self, _w: Option<Component>) -> Option<Rectangle> {
        None
    }
    /// Scale factor of the screen that contains the window.
    fn scale_factor(&self, _w: Component) -> f32 {
        1.0
    }
    /// Picture of the screen that contains the window, in physical pixels, and bounds of the screen.
    fn capture_screen(&self, _w: Option<Component>) -> Option<(Image, Rectangle)> {
        None
    }
    fn exit(&self) {}
}

thread_local! {
    static HOST: RefCell<Option<Rc<dyn WindowHost>>> = const { RefCell::new(None) };
    /// visible windows in the order in which they were shown
    static WINDOWS: RefCell<Vec<Component>> = const { RefCell::new(Vec::new()) };
    /// all windows, including hidden windows
    static ALL_WINDOWS: RefCell<Vec<Component>> = const { RefCell::new(Vec::new()) };
    static FRAME_DECORATED: Cell<bool> = const { Cell::new(false) };
    static SCREEN_MENU_BAR: Cell<bool> = const { Cell::new(false) };
    static DIALOG_DECORATED: Cell<bool> = const { Cell::new(false) };
}

pub fn set_window_host(h: Option<Rc<dyn WindowHost>>) {
    HOST.with(|x| *x.borrow_mut() = h);
}
pub(crate) fn host() -> Option<Rc<dyn WindowHost>> {
    HOST.with(|h| h.borrow().clone())
}
/// Scale factor of the screen that contains the window (number of pixels per logical unit).
pub fn scale_factor(w: Component) -> f32 {
    host().map_or(1.0, |h| h.scale_factor(w))
}
/// The window is now shown on a screen with another scale factor: discards cached text widths
/// and fires the property event "scaleFactor". Invoked by the window host.
pub fn scale_factor_changed(w: Component, scale: f32) {
    fn update(c: Component) {
        // UI delegates discard cached sizes if the font was changed
        let f = c.font().map_or(Value::Null, Value::Font);
        c.fire_property_change("font", &f, &f);
        c.children().into_iter().filter(|c| c.is_alive()).for_each(update);
    }
    crate::graphics::set_device_scale(scale);
    update(w);
    w.invalidate_tree();
    w.fire_property_change("scaleFactor", &Value::Null, &Value::Float(scale));
    w.repaint();
}
/// Visible windows.
pub fn windows() -> Vec<Component> {
    WINDOWS.with(|w| {
        w.borrow_mut().retain(|c| c.is_alive());
        w.borrow().clone()
    })
}

/// All existing windows, including hidden windows (`Window.getWindows()`).
pub fn all_windows() -> Vec<Component> {
    ALL_WINDOWS.with(|w| {
        w.borrow_mut().retain(|c| c.is_alive());
        w.borrow().clone()
    })
}

/// Whether new frames use title bars painted by the look and feel
/// (`JFrame.setDefaultLookAndFeelDecorated()`).
pub fn set_default_frame_decorated(v: bool) {
    FRAME_DECORATED.set(v);
}
pub fn is_default_frame_decorated() -> bool {
    FRAME_DECORATED.get()
}
/// Whether new dialogs use title bars painted by the look and feel
/// (`JDialog.setDefaultLookAndFeelDecorated()`).
pub fn set_default_dialog_decorated(v: bool) {
    DIALOG_DECORATED.set(v);
}
pub fn is_default_dialog_decorated() -> bool {
    DIALOG_DECORATED.get()
}

pub(crate) fn init_window(c: Component) {
    c.set_model(Rc::new(WindowModel::default()));
    ALL_WINDOWS.with(|w| {
        w.borrow_mut().retain(|c| c.is_alive());
        w.borrow_mut().push(c);
    });
}
fn model(w: Component) -> Rc<WindowModel> {
    w.model::<WindowModel>().expect("window")
}

/// Layout of a window: the root pane fills the window.
struct FillLayout;

impl LayoutManager for FillLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        p.child(0).map(|c| c.preferred_size()).unwrap_or_default()
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        p.child(0).map(|c| c.minimum_size()).unwrap_or_default()
    }
    fn layout_container(&self, p: Component) {
        for c in p.children() {
            c.set_bounds(p.local_bounds());
        }
    }
}

//---- creating windows ----

fn create(kind: Kind, title: &str, owner: Option<Component>, style: i32) -> Component {
    let w = Component::new(kind);
    w.with_mut(|d| d.visible = false);
    w.set_background_ex(crate::defaults::ui_manager::get_color("control"), true);
    w.set_layout(Some(Rc::new(FillLayout)));
    if !title.is_empty() {
        w.set_prop("title", title);
    }
    model(w).owner.set(owner);
    let rp = Component::new(Kind::RootPane);
    w.add(rp);
    let decorated = match kind {
        Kind::Frame => is_default_frame_decorated(),
        Kind::Dialog => is_default_dialog_decorated(),
        _ => false,
    };
    if decorated {
        w.set_prop("undecorated", true);
        rp.set_prop("windowDecorationStyle", style);
    }
    w
}

/// Creates a (hidden) frame.
pub fn frame(title: &str) -> Component {
    create(Kind::Frame, title, None, decoration::FRAME)
}
/// Creates a (hidden) dialog.
pub fn dialog(owner: Option<Component>, title: &str, modal: bool) -> Component {
    let d = create(Kind::Dialog, title, owner, decoration::PLAIN_DIALOG);
    d.set_prop("modal", modal);
    d
}

/// Sets the decoration style of a dialog that uses title bars painted by the look and feel.
pub fn set_dialog_decoration_style(d: Component, style: i32) {
    if let Some(rp) = root_pane(d).filter(|rp| has_window_decorations(*rp)) {
        rp.set_prop("windowDecorationStyle", style);
    }
}

/// Changes whether the window has a title bar and borders at all (`Frame.setUndecorated()`).
pub fn set_undecorated(w: Component, undecorated: bool) {
    w.set_prop("undecorated", undecorated);
}

/// Changes whether the title bar of a window is painted by the look and feel (`true`) or by the window system (`false`).
pub fn set_decorated(w: Component, decorated: bool) {
    let style = match (decorated, w.kind()) {
        (false, _) => decoration::NONE,
        (true, Kind::Dialog) => decoration::PLAIN_DIALOG,
        _ => decoration::FRAME,
    };
    w.set_prop("undecorated", decorated);
    if let Some(rp) = root_pane(w) {
        rp.set_prop("windowDecorationStyle", style);
        rp.revalidate();
        rp.repaint();
    }
}

pub(crate) fn init_root_pane(c: Component) {
    let m = Rc::new(RootPaneModel::default());
    c.set_model(m.clone());
    let lp = Component::new(Kind::LayeredPane);
    let content = Component::panel(BorderLayout::new(0, 0));
    content.set_name(Some("null.contentPane"));
    let glass = Component::new(Kind::Panel);
    glass.set_name(Some("null.glassPane"));
    glass.set_opaque(false);
    glass.set_visible(false);
    c.add(glass);
    c.add(lp);
    add_to_layer(lp, content, layer::FRAME_CONTENT);
    m.layered_pane.set(Some(lp));
    m.content_pane.set(Some(content));
    m.glass_pane.set(Some(glass));
    c.set_layout(Some(Rc::new(RootLayout)));
}

//---- layered panes ----

/// Layer of a child of a layered pane.
pub fn layer_of(c: Component) -> i32 {
    c.layout_constraints().and_then(|v| v.as_int()).unwrap_or(layer::DEFAULT)
}
/// Adds a component to a layered pane at the top of the given layer.
pub fn add_to_layer(layered_pane: Component, c: Component, layer: i32) {
    if let Some(p) = c.parent() {
        p.remove(c);
    }
    let i = layered_pane.children().iter().position(|x| layer_of(*x) <= layer).unwrap_or(usize::MAX);
    layered_pane.insert(c, i, Some(Value::Int(layer)));
    layered_pane.repaint();
}
/// Moves a child of a layered pane to the top of its layer.
pub fn move_to_front(c: Component) {
    if let Some(p) = c.parent() {
        let l = layer_of(c);
        if p.children().iter().find(|x| layer_of(**x) == l) != Some(&c) {
            p.with_mut(|d| {
                d.children.retain(|x| *x != c);
            });
            let i = p.children().iter().position(|x| layer_of(*x) <= l).unwrap_or(p.child_count());
            p.with_mut(|d| d.children.insert(i, c));
            p.repaint();
        }
    }
}
/// Moves a child of a layered pane to the bottom of its layer.
pub fn move_to_back(c: Component) {
    if let Some(p) = c.parent() {
        let l = layer_of(c);
        p.with_mut(|d| d.children.retain(|x| *x != c));
        let i = p.children().iter().rposition(|x| layer_of(*x) >= l).map_or(0, |i| i + 1);
        p.with_mut(|d| d.children.insert(i, c));
        p.repaint();
    }
}

//---- root panes ----

/// Layout of root panes without title pane (`JRootPane.RootLayout`).
struct RootLayout;

impl RootLayout {
    fn size(&self, p: Component, f: fn(Component) -> Dimension) -> Dimension {
        let mut d = f(content_pane(p));
        if let Some(m) = menu_bar_in_window(p) {
            let s = f(m);
            d = Dimension::new(d.width.max(s.width), d.height + s.height);
        }
        fuu::add_insets_dim(d, p.insets())
    }
}
impl LayoutManager for RootLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, Component::preferred_size)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, Component::minimum_size)
    }
    fn layout_container(&self, p: Component) {
        let r = p.local_bounds().inset(p.insets());
        layered_pane(p).set_bounds(r);
        glass_pane(p).set_bounds(r);
        let mut y = 0;
        if let Some(m) = menu_bar(p).filter(|m| is_screen_menu_bar(*m)) {
            m.set_bounds(Rectangle::default());
        }
        if let Some(m) = menu_bar_in_window(p) {
            let h = m.preferred_size().height;
            m.set_bounds_xywh(0, 0, r.width, h);
            y = h;
        }
        content_pane(p).set_bounds_xywh(0, y, r.width, (r.height - y).max(0));
    }
}

/// Root pane that contains the component (`SwingUtilities.getRootPane()`),
/// or the root pane of the given window.
pub fn root_pane(c: Component) -> Option<Component> {
    match c.kind() {
        Kind::RootPane => Some(c),
        k if k.is_window() || k == Kind::InternalFrame => c.children().into_iter().find(|x| x.kind() == Kind::RootPane),
        _ => c.ancestor_of_kind(Kind::RootPane),
    }
}
/// Creates a root pane that can be used with [`set_root_pane`].
pub fn new_root_pane() -> Component {
    Component::new(Kind::RootPane)
}
/// Replaces the root pane of a window. Returns the old root pane, which should be disposed if no longer used.
pub fn set_root_pane(w: Component, new: Component) -> Option<Component> {
    let old = root_pane(w).filter(|o| *o != new);
    if let Some(old) = old {
        w.remove(old);
    }
    w.add(new);
    w.revalidate();
    w.repaint();
    old
}
fn root_model(c: Component) -> Rc<RootPaneModel> {
    root_pane(c).and_then(|rp| rp.model::<RootPaneModel>()).expect("window has no root pane")
}
/// Container for the contents of a window, internal frame or root pane.
pub fn content_pane(c: Component) -> Component {
    root_model(c).content_pane.get().expect("content pane")
}
pub fn set_content_pane(c: Component, content: Component) {
    let m = root_model(c);
    let old = content_pane(c);
    if let Some(p) = old.parent() {
        p.remove(old);
    }
    m.content_pane.set(Some(content));
    add_to_layer(layered_pane(c), content, layer::FRAME_CONTENT);
    layered_pane(c).revalidate();
}
pub fn layered_pane(c: Component) -> Component {
    root_model(c).layered_pane.get().expect("layered pane")
}
pub fn glass_pane(c: Component) -> Component {
    root_model(c).glass_pane.get().expect("glass pane")
}
/// Sets the component that is painted above all other components of the window.
pub fn set_glass_pane(c: Component, glass: Component) {
    let m = root_model(c);
    let old = glass_pane(c);
    glass.set_visible(old.is_visible());
    if let Some(p) = old.parent() {
        p.remove(old);
        p.insert(glass, 0, None);
        p.revalidate();
        p.repaint();
    }
    m.glass_pane.set(Some(glass));
}
/// Menu bar of a window or root pane.
pub fn menu_bar(c: Component) -> Option<Component> {
    root_pane(c)?.model::<RootPaneModel>()?.menu_bar.get().filter(|m| m.is_alive())
}
pub fn set_menu_bar(c: Component, menu_bar: Option<Component>) {
    let Some(rp) = root_pane(c) else { return };
    let m = root_model(rp);
    let lp = layered_pane(rp);
    if let Some(old) = m.menu_bar.replace(menu_bar).filter(|o| o.is_alive() && o.parent() == Some(lp)) {
        lp.remove(old);
    }
    if let Some(b) = menu_bar {
        add_to_layer(lp, b, layer::FRAME_CONTENT);
    }
    crate::ui::flat::root_pane::menu_bar_changed(rp);
    lp.revalidate();
    lp.repaint();
}
/// Menu bar that is shown in the window.
pub(crate) fn menu_bar_in_window(c: Component) -> Option<Component> {
    menu_bar(c).filter(|m| m.is_visible() && !is_screen_menu_bar(*m))
}
/// Whether the menu bar is shown at the top of the screen instead of in the window
/// (macOS only, requires the system property `apple.laf.useScreenMenuBar`).
pub fn is_screen_menu_bar(menu_bar: Component) -> bool {
    use crate::laf::system_properties as sp;
    SCREEN_MENU_BAR.get()
        && sp::get_boolean(sp::APPLE_USE_SCREEN_MENU_BAR, false)
        && root_pane(menu_bar).is_some_and(|rp| self::menu_bar(rp) == Some(menu_bar) && rp.parent().is_some_and(|p| p.kind() == Kind::Frame))
}
/// Whether the windowing layer is able to show menu bars at the top of the screen.
pub fn set_screen_menu_bar_supported(supported: bool) {
    SCREEN_MENU_BAR.set(supported);
}
/// Whether the root pane belongs to a window (and not to an internal frame).
pub fn is_window_root_pane(rp: Component) -> bool {
    rp.parent().is_some_and(|p| p.kind().is_window())
}
/// `JRootPane.getWindowDecorationStyle() != NONE`
pub fn has_window_decorations(rp: Component) -> bool {
    rp.prop_int("windowDecorationStyle") != decoration::NONE
}
/// Whether the menu bar is shown in the title pane.
pub fn is_menu_bar_embedded(rp: Component) -> bool {
    crate::ui::flat::root_pane::title_pane(rp).is_some_and(|t| t.is_menu_bar_embedded())
}
/// Minimum width of the title if the menu bar is embedded in the title pane; `None` if not embedded.
pub(crate) fn embedded_menu_bar_min_title_width(menu_bar: Component) -> Option<i32> {
    let rp = root_pane(menu_bar).filter(|rp| self::menu_bar(*rp) == Some(menu_bar))?;
    let t = crate::ui::flat::root_pane::title_pane(rp).filter(|t| t.is_menu_bar_embedded())?;
    Some(t.min_title_width())
}
/// Whether the component is a horizontal glue (`Box.createHorizontalGlue()`).
pub(crate) fn is_horizontal_glue(c: Component) -> bool {
    c.kind() == Kind::Custom("") && c.child_count() == 0 && c.minimum_size().width == 0 && c.maximum_size().width >= i16::MAX as i32
}

//---- window state ----

/// Whether the window that contains the component is a maximized frame.
pub fn is_maximized(c: Component) -> bool {
    c.window().filter(|w| w.kind() == Kind::Frame).map(|w| w.prop_bool("maximized")).unwrap_or(false)
}
/// Whether the window that contains the component is in full screen mode.
pub fn is_full_screen(c: Component) -> bool {
    c.window().map(|w| w.prop_bool("fullScreen")).unwrap_or(false)
}
/// Bounds of the window when it is maximized (`Frame.getMaximizedBounds()`); `None` to fill the screen.
pub fn maximized_bounds(w: Component) -> Option<Rectangle> {
    model(w).maximized_bounds.get()
}
/// Changes the bounds that are used the next time when the window is maximized.
pub fn set_maximized_bounds(w: Component, r: Option<Rectangle>) {
    model(w).maximized_bounds.set(r);
}
pub fn window_type(w: Component) -> WindowType {
    model(w).window_type.get()
}
/// Must be invoked before the window is shown.
pub fn set_window_type(w: Component, t: WindowType) {
    model(w).window_type.set(t);
}
/// Opacity of the window in range 0 (invisible) to 1 (`Window.getOpacity()`).
pub fn opacity(w: Component) -> f32 {
    w.prop("opacity").as_float().unwrap_or(1.0)
}
/// Sets the opacity of the window, including its contents. The window should be undecorated.
///
/// To make only the background translucent, set the background of the window to a translucent color
/// and make the components in the window non-opaque.
pub fn set_opacity(w: Component, opacity: f32) {
    w.set_prop("opacity", opacity.clamp(0.0, 1.0));
}
/// Maximizes or restores the window.
pub fn set_maximized(w: Component, v: bool) {
    if w.prop_bool("maximized") == v {
        return;
    }
    let m = model(w);
    if v {
        m.normal_bounds.set(Some(w.bounds()));
    }
    w.set_prop("maximized", v);
    match host() {
        Some(h) => {
            h.window_state_changed(w);
            if let Some(r) = m.maximized_bounds.get().filter(|_| v) {
                w.set_bounds(r);
            }
            // restored size is needed immediately when dragging a maximized window
            if let Some(r) = m.normal_bounds.take().filter(|_| !v) {
                w.set_bounds(r);
            }
        }
        None => {
            if let Some(r) = if v { Some(m.maximized_bounds.get().unwrap_or(Rectangle::new(0, 0, 1920, 1080))) } else { m.normal_bounds.take() } {
                w.set_bounds(r);
            }
        }
    }
    w.invalidate_tree();
    w.revalidate();
    w.repaint();
}
pub fn set_iconified(w: Component, v: bool) {
    if w.prop_bool("iconified") != v {
        w.set_prop("iconified", v);
        if let Some(h) = host() {
            h.window_state_changed(w);
        }
    }
}
pub fn set_full_screen(w: Component, v: bool) {
    if w.prop_bool("fullScreen") != v {
        w.set_prop("fullScreen", v);
        if let Some(h) = host() {
            h.window_state_changed(w);
        }
        w.invalidate_tree();
        w.revalidate();
        w.repaint();
    }
}
/// Updates the properties of a window after its state was changed by the window system.
/// Unlike the `set_*()` functions, this does not invoke the [`WindowHost`].
pub fn state_changed_by_host(w: Component, maximized: bool, iconified: bool, full_screen: bool) {
    let mut changed = false;
    for (name, v) in [("maximized", maximized), ("iconified", iconified), ("fullScreen", full_screen)] {
        if w.prop_bool(name) != v {
            w.set_prop(name, v);
            changed = true;
        }
    }
    if changed {
        w.invalidate_tree();
        w.repaint();
    }
}
pub fn owner(w: Component) -> Option<Component> {
    w.model::<WindowModel>()?.owner.get().filter(|o| o.is_alive())
}
/// Icon of the window in different sizes.
pub fn icon_images(w: Component) -> Vec<Image> {
    w.model::<WindowModel>().map(|m| m.icon_images.borrow().clone()).unwrap_or_default()
}
pub fn set_icon_images(w: Component, images: Vec<Image>) {
    *model(w).icon_images.borrow_mut() = images;
    w.fire_property_change("iconImage", &Value::Null, &Value::Bool(true));
}
pub fn set_close_operation(w: Component, op: CloseOperation) {
    model(w).close_operation.set(op);
}
/// Invoked if the user wants to close the window; return `false` to keep the window open.
pub fn on_closing(w: Component, f: impl Fn(Component) -> bool + 'static) {
    model(w).closing_listeners.borrow_mut().push(Rc::new(f));
}
/// Invoked after the window was hidden.
pub fn on_closed(w: Component, f: impl Fn(Component) + 'static) {
    model(w).closed_listeners.borrow_mut().push(Rc::new(f));
}

/// Whether the window should have a title bar painted by the look and feel.
pub fn use_window_decorations(w: Component) -> bool {
    let default = crate::defaults::ui_manager::get_bool("TitlePane.useWindowDecorations");
    root_pane(w).map_or(default, |rp| rp.client_property_bool(USE_WINDOW_DECORATIONS, default))
}

//---- showing windows ----

/// Resizes the window to the preferred size of its contents.
pub fn pack(w: Component) {
    let p = w.preferred_size();
    let m = w.minimum_size();
    w.set_size(p.width.max(if w.with(|d| d.minimum_size.is_some()) { m.width } else { 0 }), p.height.max(if w.with(|d| d.minimum_size.is_some()) { m.height } else { 0 }));
    w.validate();
}
/// Bounds of the screen that shows a window, or of the primary screen.
pub fn screen_bounds(w: Option<Component>) -> Rectangle {
    host().and_then(|h| h.screen_bounds(w)).unwrap_or(Rectangle::new(0, 0, 1920, 1080))
}
/// Picture of the screen that contains the window, in physical pixels, and bounds of the screen.
/// Returns `None` if the system does not support or allow it.
pub fn capture_screen(w: Option<Component>) -> Option<(Image, Rectangle)> {
    host().and_then(|h| h.capture_screen(w))
}
/// Centers the window over a component, or on the screen.
pub fn set_location_relative_to(w: Component, c: Option<Component>) {
    let screen = screen_bounds(c.and_then(|c| c.window()));
    let r = match c.filter(|c| c.is_alive() && c.window().is_some_and(|w| w.is_visible())) {
        Some(c) => {
            let l = c.window().unwrap().location();
            let p = c.location_in_root();
            let p = if c.kind().is_window() { Point::new(0, 0) } else { p };
            Rectangle::new(l.x + p.x, l.y + p.y, c.width(), c.height())
        }
        None => screen,
    };
    let x = r.x + (r.width - w.width()) / 2;
    let y = r.y + (r.height - w.height()) / 2;
    w.set_location(x.min(screen.x + screen.width - w.width()).max(screen.x), y.min(screen.y + screen.height - w.height()).max(screen.y));
}
pub fn show(w: Component) {
    w.set_visible(true);
}
/// Hides the window without asking.
pub fn close(w: Component) {
    w.set_visible(false);
}
/// The user wants to close the window (`WindowEvent.WINDOW_CLOSING`).
pub fn request_close(w: Component) {
    let m = model(w);
    let listeners = m.closing_listeners.borrow().clone();
    if !listeners.iter().all(|l| l(w)) || !w.is_alive() {
        return;
    }
    match m.close_operation.get() {
        CloseOperation::DoNothing => {}
        CloseOperation::Hide => w.set_visible(false),
        CloseOperation::Dispose => {
            w.set_visible(false);
            if w.is_alive() {
                w.dispose();
            }
        }
        CloseOperation::Exit => {
            w.set_visible(false);
            if let Some(h) = host() {
                h.exit();
            }
        }
    }
}

pub(crate) fn visibility_changed(w: Component, visible: bool) {
    let Some(m) = w.model::<WindowModel>() else { return };
    if visible {
        WINDOWS.with(|v| v.borrow_mut().push(w));
        w.validate();
        if let Some(h) = host() {
            h.window_shown(w);
        }
        return;
    }
    crate::ui::popup::hide_popups_of(w);
    WINDOWS.with(|v| v.borrow_mut().retain(|x| *x != w));
    if let Some(h) = host() {
        h.window_hidden(w);
    }
    if fuu::active_window() == Some(w) {
        set_active(owner(w).filter(|o| o.is_visible()));
    }
    let listeners = m.closed_listeners.borrow().clone();
    for l in listeners {
        l(w);
    }
}

/// Topmost visible modal dialog that blocks input for the window.
pub fn modal_blocker(w: Component) -> Option<Component> {
    let all = windows();
    let d = all.iter().rev().copied().find(|d| d.kind() == Kind::Dialog && d.prop_bool("modal"))?;
    // windows owned by the dialog are not blocked
    let mut x = Some(w);
    while let Some(o) = x {
        if o == d {
            return None;
        }
        x = owner(o);
    }
    Some(d)
}

/// Changes the active window (invoked by the windowing layer).
pub fn set_active(w: Option<Component>) {
    let old = fuu::active_window();
    if old == w {
        return;
    }
    if let Some(m) = old.and_then(|o| o.model::<WindowModel>()) {
        m.recent_focus.set(crate::ui::focus::focus_owner());
    }
    fuu::set_active_window(w);
    for (x, active) in [(old, false), (w, true)] {
        if let Some(x) = x.filter(|x| x.is_alive()) {
            x.fire_property_change("active", &Value::Bool(!active), &Value::Bool(active));
            x.repaint();
        }
    }
    let Some(w) = w else { return };
    let recent = w.model::<WindowModel>().and_then(|m| m.recent_focus.get());
    let f = recent.filter(|f| f.is_alive() && f.window() == Some(w) && f.is_showing()).or_else(|| {
        crate::ui::focus::focus_owner().filter(|f| f.window() == Some(w)).or_else(|| crate::ui::focus::focus_cycle(w).first().copied())
    });
    match f {
        Some(f) => {
            crate::ui::focus::request_focus(f);
        }
        None => crate::ui::focus::clear_focus(),
    }
}

/// Insets of the root pane of a window.
pub fn root_insets(w: Component) -> Insets {
    root_pane(w).map(|r| r.insets()).unwrap_or_default()
}
