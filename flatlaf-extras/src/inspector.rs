//! User interface inspector (port of `FlatInspector`).
//!
//! Shows information about the component under the mouse in a tool tip and highlights it.
//!
//! ```no_run
//! flatlaf_extras::inspector::install("ctrl shift alt X");
//! ```
//!
//! Then the inspector can be enabled and disabled for the active window with the keyboard shortcut
//! `Ctrl+Shift+Alt+X`. While the inspector is active, press `Ctrl` to inspect the parent of the
//! current component, `Shift` to go back to the child, `Alt` to show or hide class hierarchies and
//! `Esc` to disable the inspector.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::graphics::Graphics2D;
use flatlaf::laf::client_properties as cp;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::swing::input;
use flatlaf::swing::window::{self, layer};
use flatlaf::ui::border::Border;
use flatlaf::ui::event::{self, Event, KeyEvent, KeyEventKind, MouseEventKind};
use flatlaf::ui::flat_ui_utils::active_window;
use flatlaf::ui::popup::{self, Popup};
use flatlaf::ui::{timer, ComponentUI, Kind};
use flatlaf::util::ui_scale::scale;
use flatlaf::util::logging;
use flatlaf::{Color, Component, Dimension, Font, Insets, Point, Value};

const HIGHLIGHT_LAYER: i32 = layer::POPUP - 1;
const INSPECTOR: &str = "FlatInspector";

/// Information shown for a component, see [`add_info_provider`].
#[derive(Clone, Debug, Default)]
pub struct InfoRows {
    rows: Vec<(String, String)>,
    class_hierarchy: bool,
}

/// Function that adds information about a component.
pub type InfoProvider = Rc<dyn Fn(Component, &mut InfoRows)>;

thread_local! {
    static PROVIDERS: RefCell<Vec<(u64, InfoProvider)>> = const { RefCell::new(Vec::new()) };
}

/// Adds a function that can add information to the tool tip. Returns an ID.
pub fn add_info_provider(provider: impl Fn(Component, &mut InfoRows) + 'static) -> u64 {
    PROVIDERS.with(|p| {
        let mut p = p.borrow_mut();
        let id = p.last().map_or(1, |l| l.0 + 1);
        p.push((id, Rc::new(provider)));
        id
    })
}
pub fn remove_info_provider(id: u64) {
    PROVIDERS.with(|p| p.borrow_mut().retain(|x| x.0 != id));
}

/// Installs a key listener that enables and disables the inspector for the active window.
/// `activation_keys` is a key stroke, e.g. `"ctrl shift alt X"`.
pub fn install(activation_keys: &str) {
    let Some(key_stroke) = KeyStroke::parse(activation_keys) else {
        return logging::severe(&format!("FlatInspector: invalid key stroke '{activation_keys}'"));
    };
    input::add_event_listener(move |_, e| {
        let Event::Key(k) = e else { return false };
        if k.kind == KeyEventKind::Released && k.key == key_stroke.key && k.modifiers & 0xf == key_stroke.modifiers & 0xf {
            if let Some(root_pane) = active_window().and_then(window::root_pane) {
                match FlatInspector::installed(root_pane) {
                    Some(i) => {
                        i.set_enabled(false);
                        root_pane.put_client_property(INSPECTOR, Value::Null);
                    }
                    None => {
                        let i = FlatInspector::new(root_pane);
                        root_pane.put_client_property(INSPECTOR, Value::Object(Rc::new(i.clone())));
                        i.set_enabled(true);
                    }
                }
            }
        }
        false
    });
}

type EnabledListener = Rc<dyn Fn(bool)>;

struct Inspector {
    root_pane: Component,
    window: Component,
    enabled: Cell<bool>,
    listener: Cell<Option<u64>>,
    last_component: Cell<Option<Component>>,
    last: Cell<Point>,
    parent_level: Cell<i32>,
    was_modifier_key_pressed: Cell<bool>,
    show_class_hierarchy: Cell<bool>,
    highlight_figure: Cell<Option<Component>>,
    popup: RefCell<Option<Popup>>,
    enabled_listeners: RefCell<Vec<EnabledListener>>,
}

/// An inspector for a window. Usually it is used by invoking [`install`].
#[derive(Clone)]
pub struct FlatInspector(Rc<Inspector>);

/// Marks the inspected component.
struct HighlightUI;

impl ComponentUI for HighlightUI {
    fn update(&self, g: &mut Graphics2D, c: Component) {
        g.set_color(Color::rgba(255, 0, 0, 32));
        g.fill_rect(0, 0, c.width(), c.height());
        g.set_color(Color::rgb(255, 0, 0));
        g.draw_rect(0, 0, c.width() - 1, c.height() - 1);
    }
    fn contains(&self, _c: Component, _x: i32, _y: i32) -> Option<bool> {
        Some(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl FlatInspector {
    /// The inspector that is enabled for a root pane by keyboard.
    pub fn installed(root_pane: Component) -> Option<FlatInspector> {
        root_pane.client_property(INSPECTOR).as_object::<FlatInspector>().cloned()
    }

    /// Creates an inspector for a root pane.
    pub fn new(root_pane: Component) -> FlatInspector {
        FlatInspector(Rc::new(Inspector {
            root_pane,
            window: root_pane.window().unwrap_or(root_pane),
            enabled: Cell::new(false),
            listener: Cell::new(None),
            last_component: Cell::new(None),
            last: Cell::new(Point::new(0, 0)),
            parent_level: Cell::new(0),
            was_modifier_key_pressed: Cell::new(false),
            show_class_hierarchy: Cell::new(false),
            highlight_figure: Cell::new(None),
            popup: RefCell::new(None),
            enabled_listeners: RefCell::new(Vec::new()),
        }))
    }

    /// Adds a listener that is invoked if the inspector is enabled or disabled.
    pub fn on_enabled(&self, f: impl Fn(bool) + 'static) {
        self.0.enabled_listeners.borrow_mut().push(Rc::new(f));
    }
    pub fn is_enabled(&self) -> bool {
        self.0.enabled.get()
    }
    pub fn set_enabled(&self, enabled: bool) {
        let s = &self.0;
        if s.enabled.replace(enabled) == enabled {
            return;
        }
        if enabled {
            let weak = Rc::downgrade(s);
            s.listener.set(Some(input::add_event_listener(move |w, e| weak.upgrade().is_some_and(|i| FlatInspector(i).handle_event(w, e)))));
            if let Some((w, p)) = event::mouse_location() {
                if w == s.window {
                    s.last.set(p);
                }
            }
            self.inspect();
        } else {
            if let Some(id) = s.listener.take() {
                input::remove_event_listener(id);
            }
            s.last_component.set(None);
            s.parent_level.set(0);
            s.was_modifier_key_pressed.set(false);
            if let Some(f) = s.highlight_figure.take().filter(|f| f.is_alive()) {
                if let Some(p) = f.parent() {
                    p.remove(f);
                    p.repaint();
                }
                f.dispose();
            }
            self.hide_popup();
        }
        for l in s.enabled_listeners.borrow().clone() {
            l(enabled);
        }
    }

    /// Updates the information, e.g. after changing the look and feel.
    pub fn update(&self) {
        if !self.is_enabled() {
            return;
        }
        let i = self.clone();
        timer::invoke_later(move || {
            if i.is_enabled() && i.0.window.is_alive() {
                i.0.last_component.set(None);
                i.inspect();
            }
        });
    }

    fn handle_event(&self, w: Component, e: &Event) -> bool {
        let s = &self.0;
        if !s.window.is_alive() {
            self.set_enabled(false);
            return false;
        }
        match e {
            Event::Mouse(m) if w == s.window => {
                if matches!(m.kind, MouseEventKind::Moved | MouseEventKind::Dragged) {
                    s.last.set(m.point());
                    self.inspect();
                }
                true
            }
            Event::Wheel(_) => w == s.window,
            Event::Key(k) => self.handle_key(k),
            _ => false,
        }
    }

    fn handle_key(&self, k: &KeyEvent) -> bool {
        let s = &self.0;
        match (k.kind, k.key.as_str()) {
            // this avoids that the inspection level is changed when the inspector
            // is enabled with a keyboard shortcut (e.g. Ctrl+Shift+Alt+X)
            (KeyEventKind::Pressed, "CONTROL" | "SHIFT" | "ALT") => s.was_modifier_key_pressed.set(true),
            (KeyEventKind::Released, key) if s.was_modifier_key_pressed.get() => match key {
                "CONTROL" => {
                    s.parent_level.set(s.parent_level.get() + 1);
                    // limit level
                    let level = self.inspect();
                    s.parent_level.set(s.parent_level.get().min(level));
                }
                "SHIFT" if s.parent_level.get() > 0 => {
                    s.parent_level.set(s.parent_level.get() - 1);
                    let level = self.inspect();
                    // decrease level
                    if s.parent_level.get() > level {
                        s.parent_level.set((level - 1).max(0));
                        self.inspect();
                    }
                }
                "ALT" => {
                    if let Some(c) = s.last_component.get().filter(|c| c.is_alive()) {
                        s.show_class_hierarchy.set(!s.show_class_hierarchy.get());
                        self.show_tool_tip(Some(c), s.parent_level.get());
                    }
                }
                _ => {}
            },
            _ => {}
        }
        if k.key != "ESCAPE" {
            return false;
        }
        // consume pressed and released ESC key events to e.g. avoid that dialog is closed
        if k.kind == KeyEventKind::Pressed {
            let i = self.clone();
            i.set_enabled(false);
            if FlatInspector::installed(s.root_pane).is_some_and(|x| Rc::ptr_eq(&x.0, &i.0)) {
                s.root_pane.put_client_property(INSPECTOR, Value::Null);
            }
        }
        true
    }

    /// Shows information about the component at the last mouse location.
    /// Returns the actual parent level.
    fn inspect(&self) -> i32 {
        let s = &self.0;
        let origin = s.root_pane.location_in_root();
        let mut c = self.deepest_component_at(s.root_pane, s.last.get().x - origin.x, s.last.get().y - origin.y);
        let mut level = 0;
        while let Some(p) = c.filter(|_| level < s.parent_level.get()).and_then(|c| c.parent()) {
            c = Some(p);
            level += 1;
        }
        if c == s.last_component.get() {
            return level;
        }
        s.last_component.set(c);
        self.highlight(c);
        self.show_tool_tip(c, level);
        level
    }

    fn deepest_component_at(&self, parent: Component, x: i32, y: i32) -> Option<Component> {
        if !parent.is_visible() || !parent.contains(x, y) {
            return None;
        }
        let glass_pane = window::glass_pane(self.0.root_pane);
        let ignore = |c: Component| Some(c) == self.0.highlight_figure.get() || c == glass_pane || c.name().is_some_and(|n| n == "FlatWindowResizer");
        let child = parent.children().into_iter().filter(|c| !ignore(*c)).find_map(|c| self.deepest_component_at(c, x - c.x(), y - c.y()));
        child.or(Some(parent))
    }

    fn highlight(&self, c: Option<Component>) {
        let s = &self.0;
        let layered_pane = window::layered_pane(s.root_pane);
        let figure = s.highlight_figure.get().unwrap_or_else(|| {
            let f = Component::new_raw(Kind::Custom(""));
            f.set_ui_factory(|_| Rc::new(HighlightUI));
            s.highlight_figure.set(Some(f));
            window::add_to_layer(layered_pane, f, HIGHLIGHT_LAYER);
            f
        });
        figure.set_visible(c.is_some());
        if let Some(c) = c {
            let (o, l) = (layered_pane.location_in_root(), c.location_in_root());
            figure.set_bounds_xywh(l.x - o.x, l.y - o.y, c.width(), c.height());
        }
    }

    fn hide_popup(&self) {
        if let Some(p) = self.0.popup.take() {
            p.hide();
        }
    }

    fn show_tool_tip(&self, c: Option<Component>, parent_level: i32) {
        self.hide_popup();
        let s = &self.0;
        let Some(c) = c else { return };
        if active_window().is_some_and(|w| w != s.window) {
            return;
        }
        let tip = Component::tooltip(&self.tool_tip_text(c, parent_level));
        tip.put_client_property(cp::POPUP_FORCE_HEAVY_WEIGHT, true);
        let size = tip.preferred_size();
        let last = s.last.get();
        let (mut x, mut y) = (last.x + scale(8), last.y + scale(16));
        // position the tip in the visible area
        let b = popup::screen_bounds(s.window);
        if x + size.width > b.x + b.width {
            x -= size.width + scale(16);
        }
        if y + size.height > b.y + b.height {
            y -= size.height + scale(32);
        }
        let p = popup::show(Some(s.window), tip, x.max(b.x), y.max(b.y));
        *s.popup.borrow_mut() = Some(p);
    }

    /// HTML text with information about a component.
    fn tool_tip_text(&self, c: Component, parent_level: i32) -> String {
        let class_hierarchy = self.0.show_class_hierarchy.get();
        let rows = info_rows(c, class_hierarchy);
        let mut s = String::from("<html><style>td { padding: 0 10 0 0; }</style><table>");
        for (key, value) in &rows.rows {
            s.push_str(&format!("<tr><td valign=\"top\">{key}:</td><td>{value}</td></tr>"));
        }
        // parent level
        s.push_str("<tr><td colspan=\"2\">");
        if parent_level > 0 {
            s.push_str(&format!("<br>Parent level: {parent_level}"));
        }
        // hint about modifier keys
        let level = if parent_level > 0 { "press <b>Ctrl/Shift</b> to increase/decrease level" } else { "press <b>Ctrl</b> key to inspect parent" };
        let hierarchy = if class_hierarchy { "hide" } else { "show" };
        s.push_str(&format!("<br>({level}; &nbsp;press <b>Alt</b> key to {hierarchy} class hierarchy)</td></tr></table></html>"));
        s
    }
}

impl InfoRows {
    /// Adds a row at the end. `value` is HTML.
    pub fn add(&mut self, key: &str, value: impl ToString) {
        self.rows.push((key.to_string(), value.to_string()));
    }
    /// Inserts a row. The row is appended if the index is out of range.
    pub fn insert(&mut self, index: usize, key: &str, value: impl ToString) {
        self.rows.insert(index.min(self.rows.len()), (key.to_string(), value.to_string()));
    }
    pub fn remove(&mut self, index: usize) {
        if index < self.rows.len() {
            self.rows.remove(index);
        }
    }
    pub fn index_of(&self, key: &str) -> Option<usize> {
        self.rows.iter().position(|r| r.0 == key)
    }
    /// Value of a row.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.rows.iter().find(|r| r.0 == key).map(|r| r.1.as_str())
    }
    /// Whether class hierarchies are shown.
    pub fn is_class_hierarchy(&self) -> bool {
        self.class_hierarchy
    }
}

/// Collects information about a component.
pub fn info_rows(c: Component, class_hierarchy: bool) -> InfoRows {
    let mut r = InfoRows { rows: Vec::new(), class_hierarchy };
    r.add("Class", class_text(c, class_hierarchy));
    r.add("Size", format!("{}, {}&nbsp;&nbsp; @ {}, {}", c.width(), c.height(), c.x(), c.y()));
    r.add("Insets", insets_text(c.insets(), false));
    if let Some(m) = c.margin() {
        r.add("Margin", insets_text(m, false));
    }
    r.add("Pref size", dimension_text(c.preferred_size()));
    r.add("Min size", dimension_text(c.minimum_size()));
    r.add("Max size", dimension_text(c.maximum_size()));
    r.add("Border", c.border().map_or("null".to_string(), |b| border_text(c, &*b)));
    let not_set = |set: bool| if set { "" } else { "  NOT SET" };
    let bg = c.background_prop();
    r.add("Background", format!("{}{}", color_text(c.background(), bg.ui_resource), not_set(c.is_background_set())));
    let fg = c.foreground_prop();
    r.add("Foreground", format!("{}{}", color_text(c.foreground(), fg.ui_resource), not_set(c.is_foreground_set())));
    r.add("Font", format!("{}{}", font_text(c.font().as_ref(), c.font_prop().ui_resource), not_set(c.is_font_set())));
    r.add("UI", c.ui().map_or("null".to_string(), |ui| type_text(ui.type_name())));
    if let Some(l) = c.layout() {
        r.add("Layout", type_text(l.type_name()));
    }
    r.add("Enabled", c.is_enabled());
    r.add("Opaque", c.is_opaque());
    if c.kind().is_button() {
        r.add("ContentAreaFilled", c.prop_bool("contentAreaFilled"));
    }
    r.add("Focusable", c.is_focusable());
    r.add("Left-to-right", c.is_left_to_right());
    r.add("Parent", c.parent().map_or("null".to_string(), |p| class_text(p, class_hierarchy)));
    match c.client_property(cp::STYLE) {
        Value::Null => {}
        v => r.add("FlatLaf Style", v.as_str().map(str::to_string).unwrap_or_else(|| format!("{v:?}"))),
    }
    for (_, provider) in PROVIDERS.with(|p| p.borrow().clone()) {
        provider(c, &mut r);
    }
    r
}

/// Super classes of the Java class of a component.
fn super_classes(kind: Kind) -> &'static [&'static str] {
    use Kind::*;
    match kind {
        Button | MenuItem => &["AbstractButton"],
        ToggleButton => &["AbstractButton"],
        CheckBox | RadioButton => &["JToggleButton", "AbstractButton"],
        Menu | CheckBoxMenuItem | RadioButtonMenuItem => &["JMenuItem", "AbstractButton"],
        TextField | TextArea | EditorPane => &["JTextComponent"],
        PasswordField | FormattedTextField => &["JTextField", "JTextComponent"],
        TextPane => &["JEditorPane", "JTextComponent"],
        ToolBarSeparator | PopupMenuSeparator => &["JSeparator"],
        DesktopPane => &["JLayeredPane"],
        _ => &[],
    }
}

/// Name of the component type and its super types.
fn class_text(c: Component, class_hierarchy: bool) -> String {
    let kind = c.kind();
    let name = match kind {
        Kind::Custom("") => "JComponent".to_string(),
        Kind::Custom(ui) => ui.trim_end_matches("UI").to_string(),
        k => format!("J{k:?}"),
    };
    let mut s = match c.name() {
        Some(n) => format!("{name} {}", dimmed(&format!("({n})"))),
        None => name.clone(),
    };
    if class_hierarchy {
        let base: &[&str] = if kind.is_window() { &["Window", "Container", "Component"] } else { &["JComponent", "Container", "Component"] };
        let base = if name == "JComponent" { &base[1..] } else { base };
        for (i, cls) in super_classes(kind).iter().chain(base).enumerate() {
            s.push_str(&format!("<br>&nbsp;{}\u{2570} {cls}", "&nbsp;&nbsp;&nbsp;&nbsp;".repeat(i)));
        }
    }
    s
}

/// Splits a type path into name and module.
fn type_text(path: &str) -> String {
    match path.rfind("::") {
        Some(i) => format!("{} {}", escape(&path[i + 2..]), dimmed(&format!("({})", escape(&path[..i])))),
        None => escape(path),
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
fn ui(ui_resource: bool) -> &'static str {
    if ui_resource {
        " UI"
    } else {
        ""
    }
}
fn insets_text(i: Insets, ui_resource: bool) -> String {
    format!("{}, {}, {}, {}{}", i.top, i.left, i.bottom, i.right, ui(ui_resource))
}
fn dimension_text(d: Dimension) -> String {
    format!("{}, {}", d.width, d.height)
}
fn border_text(c: Component, b: &dyn Border) -> String {
    format!("{} ({}){}", type_text(b.type_name()), insets_text(b.border_insets(c), false), ui(b.is_ui_resource()))
}
fn font_text(f: Option<&Font>, ui_resource: bool) -> String {
    f.map_or("null".to_string(), |f| format!("{} {} {}{}", f.family(), f.size(), f.style(), ui(ui_resource)))
}
/// Color value and preview.
fn color_text(c: Option<Color>, ui_resource: bool) -> String {
    let Some(c) = c else { return "null".to_string() };
    let rgb = format!("#{:06x}", c.rgb_u32() & 0xffffff);
    let alpha = if c.is_opaque() { String::new() } else { format!("{:02x}", c.alpha()) };
    let mut s = format!(
        "<tt>{rgb}{alpha}</tt>{}&nbsp; &nbsp;<span style=\"background: {rgb};\">{}</span>",
        ui(ui_resource),
        "&nbsp; ".repeat(8) + "&nbsp;"
    );
    if !c.is_opaque() {
        s.push_str(&format!(" {}%", (c.alpha() as f32 / 2.55).round()));
    }
    s
}
fn dimmed(text: &str) -> String {
    let c = ui_manager::get_color("Label.disabledForeground").or_else(|| ui_manager::get_color("Label.disabledText")).unwrap_or(Color::rgb(128, 128, 128));
    format!("<span color=\"#{:06x}\">{text}</span>", c.rgb_u32() & 0xffffff)
}
