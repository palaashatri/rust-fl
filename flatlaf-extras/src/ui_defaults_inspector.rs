//! Window that shows all UI defaults (port of `FlatUIDefaultsInspector`).
//!
//! ```no_run
//! // show the inspector when Ctrl+Shift+Alt+Y is pressed
//! flatlaf_extras::ui_defaults_inspector::install("ctrl shift alt Y");
//! ```

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::defaults::properties::Properties;
use flatlaf::defaults::ui_manager;
use flatlaf::graphics::{Cap, Graphics2D, Join, Stroke};
use flatlaf::icons::{FlatIcon, Icon};
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::laf::is_laf_dark;
use flatlaf::swing::button::{layout_compound_label, LabelLayout, LabelSpec};
use flatlaf::swing::constants::{CENTER, LEADING, TRAILING};
use flatlaf::swing::layout::{BorderLayout, CENTER as LAYOUT_CENTER, NORTH};
use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::swing::table::{self, configure_default_renderer, ColumnClass, RowSorter, SortOrder, TableModel};
use flatlaf::swing::{clipboard, input, renderer, scroll, window};
use flatlaf::ui::border::{Border, EmptyBorder, FlatEmptyBorder, FlatLineBorder, FlatMatteBorder, ScaledEmptyBorder};
use flatlaf::ui::event::{Event, KeyEventKind, MouseButton, MouseEventKind};
use flatlaf::ui::{add_event_handler, flat_ui_utils, popup, timer};
use flatlaf::util::color_functions;
use flatlaf::util::hsl::HslColor;
use flatlaf::util::ui_scale::scale;
use flatlaf::{Color, Component, Insets, Rectangle, Value};

use crate::components::FlatTextField;
use crate::prefs::Preferences;

const DERIVED_COLOR_KEYS: &str = include_str!("../resources/DerivedColorKeys.properties");

const VALUE_TYPES: [&str; 14] = [
    "(any)", "Boolean", "Border", "Color", "Color (\u{3b1})", "Color (\u{192})", "Dimension", "Float", "Font", "Icon", "Insets", "Integer",
    "String", "(other)",
];

thread_local! {
    static FRAME: Cell<Option<Component>> = const { Cell::new(None) };
}

fn frame() -> Option<Component> {
    FRAME.get().filter(|f| f.is_alive())
}

/// Installs a key listener that shows the inspector window.
/// `activation_keys` is a key stroke, e.g. `"ctrl shift alt Y"`.
pub fn install(activation_keys: &str) {
    let Some(key_stroke) = KeyStroke::parse(activation_keys) else {
        return flatlaf::util::logging::severe(&format!("FlatUIDefaultsInspector: invalid key stroke '{activation_keys}'"));
    };
    input::add_event_listener(move |_, e| {
        if let Event::Key(k) = e {
            if k.kind == KeyEventKind::Released && k.key == key_stroke.key && k.modifiers & 0xf == key_stroke.modifiers & 0xf {
                show();
            }
        }
        false
    });
}

/// Shows the inspector window.
pub fn show() {
    if let Some(f) = frame() {
        ensure_on_screen(f);
        window::show(f);
        return;
    }
    let f = create_frame(&Inspector::new());
    FRAME.set(Some(f));
    window::show(f);
}

/// Closes the inspector window.
pub fn hide() {
    if let Some(f) = frame() {
        window::close(f);
    }
}

/// Creates a panel with the inspector that can be embedded into own windows.
pub fn create_inspector_panel() -> Component {
    Inspector::new().panel
}

fn prefs() -> Preferences {
    Preferences::user_node("flatlaf-uidefaults-inspector")
}

/// An UI default.
#[derive(Clone)]
struct Item {
    key: String,
    value: Value,
    /// look and feel value if it is overridden with `ui_manager::put()`
    laf_value: Option<Value>,
    /// resolved color and base color of a derived color
    derived: Option<(Color, Color)>,
    text: String,
}

struct Inspector {
    panel: Component,
    filter_field: Component,
    value_type_field: Component,
    table: Component,
    model: Rc<ItemsTableModel>,
    refresh_pending: Cell<bool>,
    derived_color_keys: Properties,
}

impl Inspector {
    fn new() -> Rc<Inspector> {
        let border = |t, b| -> Option<Rc<dyn Border>> { Some(Rc::new(ScaledEmptyBorder(Insets::new(t, if t > 0 { 10 } else { 0 }, b, if t > 0 { 10 } else { 0 })))) };
        let panel = Component::panel(BorderLayout::new(0, 0));
        panel.set_border(border(10, 10));

        // filter
        let filter_panel = Component::panel(MigLayout::new("insets 0", "[]10[grow,fill]10[]10[]", "[center]"));
        filter_panel.set_border(border(0, 10));
        let filter_label = Component::label("Filter:");
        let filter_field = FlatTextField::new("", 0);
        filter_field.set_placeholder_text(Some("enter one or more filter strings, separated by space characters"));
        filter_field.set_show_clear_button(true);
        filter_label.set_label_for(Some(*filter_field));
        filter_label.set_mnemonic('F');
        filter_panel.add_to(filter_label, "cell 0 0");
        filter_panel.add_to(*filter_field, "cell 1 0");
        let value_type_label = Component::label("Value Type:");
        let value_type_field = Component::combo_box(VALUE_TYPES);
        value_type_label.set_label_for(Some(value_type_field));
        value_type_label.set_mnemonic('T');
        filter_panel.add_to(value_type_label, "cell 2 0");
        filter_panel.add_to(value_type_field, "cell 3 0");
        panel.add_to(filter_panel, NORTH);

        // table
        let model = Rc::new(ItemsTableModel::default());
        let table = Component::table(model.clone());
        table.set_row_sorter(Some(Rc::new(RowSorter::new())));
        table.set_sort_keys(vec![(0, SortOrder::Ascending)]);
        let scroll_pane = Component::scroll_pane(table);
        panel.add_to(scroll_pane, LAYOUT_CENTER);
        let i = Rc::new(Inspector {
            panel,
            filter_field: *filter_field,
            value_type_field,
            table,
            model,
            refresh_pending: Cell::new(false),
            derived_color_keys: Properties::parse(DERIVED_COLOR_KEYS),
        });
        i.install_renderers();
        i.install_popup_menu();
        i.model.set_items(i.ui_defaults_items());
        table.table_data_changed();

        // restore column widths and filter
        let prefs = prefs();
        for c in 0..2 {
            if let Some(column) = table.table_column(c) {
                column.set_preferred_width(prefs.get_int(&format!("column{}width", c + 1), 100));
            }
        }
        if let Some(f) = prefs.get("filter").filter(|f| !f.is_empty()) {
            i.filter_field.set_text(&f);
        }
        if let Some(t) = prefs.get("valueType") {
            value_type_field.set_selected_item(t.as_str());
        }
        i.filter_changed();

        // listeners
        let weak = Rc::downgrade(&i);
        i.filter_field.on_text_change(move |_| {
            if let Some(i) = weak.upgrade() {
                i.filter_changed();
            }
        });
        let weak = Rc::downgrade(&i);
        value_type_field.on_action(move |_| {
            if let Some(i) = weak.upgrade() {
                i.filter_changed();
            }
        });
        // delegate keys of the filter field to the table
        add_event_handler(
            i.filter_field,
            Rc::new(move |_, e| {
                let Event::Key(k) = e else { return false };
                let action = match k.key.as_str() {
                    "UP" => "unitScrollUp",
                    "DOWN" => "unitScrollDown",
                    "PAGE_UP" => "scrollUp",
                    "PAGE_DOWN" => "scrollDown",
                    _ => return false,
                };
                k.kind == KeyEventKind::Pressed && k.modifiers == 0 && scroll::perform_action(scroll_pane, action)
            }),
        );
        // refresh if UI defaults have changed; the listener keeps the inspector alive as long as the panel exists
        let this = i.clone();
        let id = Rc::new(Cell::new(0));
        let id2 = id.clone();
        id.set(ui_manager::add_property_change_listener(move |_, _, _| {
            if !this.panel.is_alive() {
                let id = id2.get();
                timer::invoke_later(move || ui_manager::remove_property_change_listener(id));
            } else if !this.refresh_pending.replace(true) {
                let i = this.clone();
                timer::invoke_later(move || {
                    i.refresh_pending.set(false);
                    if i.panel.is_alive() {
                        i.refresh();
                    }
                });
            }
        }));
        // F5 key to refresh
        let weak = Rc::downgrade(&i);
        add_event_handler(
            panel,
            Rc::new(move |_, e| {
                let refresh = matches!(e, Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key == "F5" && k.modifiers == 0);
                if let Some(i) = weak.upgrade().filter(|_| refresh) {
                    i.refresh();
                }
                refresh
            }),
        );
        i
    }

    fn refresh(&self) {
        self.model.set_items(self.ui_defaults_items());
        self.table.table_data_changed();
        if let Some(w) = self.panel.window().filter(|w| Some(*w) == frame()) {
            update_window_title(w);
        }
    }

    fn ui_defaults_items(&self) -> Vec<Item> {
        let laf_defaults = ui_manager::look_and_feel_defaults();
        let user_defaults = ui_manager::user_defaults();
        let mut keys: Vec<&String> = laf_defaults.keys().chain(user_defaults.keys()).collect();
        keys.sort();
        keys.dedup();
        keys.into_iter()
            .filter(|k| !k.starts_with("FlatLaf.internal."))
            .filter_map(|key| {
                let value = ui_manager::get(key);
                // ignore class names of UI delegates
                if value.is_null() || matches!(value, Value::Class(_)) || key.ends_with("UI") && !key.contains('.') {
                    return None;
                }
                let laf_value = user_defaults.contains_key(key).then(|| laf_defaults.get_raw(key)).flatten().cloned();
                let derived = self.resolve_derived_color(key, &value);
                let text = value_as_string(&value, derived.map(|d| d.0));
                Some(Item { key: key.clone(), value, laf_value, derived, text })
            })
            .collect()
    }

    /// Returns resolved color and base color.
    fn resolve_derived_color(&self, key: &str, value: &Value) -> Option<(Color, Color)> {
        let color = value.as_ui_color().filter(|c| c.is_derived())?;
        // "null" is used for keys that may be defined as derived colors, but do not derive them at runtime
        let base_key = self.derived_color_keys.get(key).filter(|k| *k != "null")?;
        let base = ui_manager::get(base_key);
        let base_color = self.resolve_derived_color(base_key, &base).map(|c| c.0).or_else(|| base.as_color())?;
        Some((color.derive(base_color), base_color))
    }

    fn filter_changed(&self) {
        let filter = self.filter_field.text().trim().to_string();
        let value_type = self.value_type_field.selected_item().as_str().unwrap_or("(any)").to_string();
        let filters: Vec<Pattern> = filter.split_whitespace().map(Pattern::new).collect();
        let t = value_type.clone();
        self.model.set_filter(Rc::new(move |item| {
            if t != "(any)" && !type_of_value(&item.value).starts_with(&t) {
                return false;
            }
            let (key, value) = (item.key.to_lowercase(), item.text.to_lowercase());
            filters.is_empty() || filters.iter().any(|f| f.matches(&key) || f.matches(&value))
        }));
        self.table.table_data_changed();
        let prefs = prefs();
        prefs.put("filter", &filter);
        prefs.put("valueType", &value_type);
    }

    fn install_popup_menu(self: &Rc<Self>) {
        let menu = Component::new_popup_menu();
        for (text, column) in [("Copy Key", Some(0)), ("Copy Value", Some(1)), ("Copy Key and Value", None)] {
            let item = Component::menu_item(text);
            let table = self.table;
            item.on_action(move |_| copy_to_clipboard(table, column));
            menu.add(item);
        }
        self.table.set_component_popup_menu(Some(menu));
        // select row on right-click
        add_event_handler(
            self.table,
            Rc::new(|t, e| {
                if let Event::Mouse(m) = e {
                    if m.kind == MouseEventKind::Pressed && m.button == MouseButton::Right {
                        if let Some(row) = table::row_at(t, m.y).filter(|r| !t.row_selection().is_selected(*r)) {
                            t.row_selection().set_interval(row, row);
                        }
                    }
                }
                false
            }),
        );
    }

    fn install_renderers(self: &Rc<Self>) {
        let current: Rc<RefCell<Option<Cell_>>> = Rc::default();
        let key_renderer = renderer::new_renderer(flatlaf::ui::Kind::Label);
        let c2 = current.clone();
        key_renderer.set_painter(move |g, c| {
            if let Some(cell) = &*c2.borrow() {
                paint_key(g, c, cell);
            }
        });
        let c2 = current.clone();
        let model = self.model.clone();
        self.table.set_default_table_renderer(
            ColumnClass::Object,
            Some(Rc::new(move |t, value, st| {
                let row = st.row.unwrap_or(0);
                let Some(item) = model.item(t.convert_row_to_model(row)) else { return key_renderer };
                configure_default_renderer(key_renderer, t, value, st, ColumnClass::Object);
                let mut tip = item.key.clone();
                if item.laf_value.is_some() {
                    tip.push_str("    \n\nLaF UI default value was overridden with ui_manager::put(key,value).");
                }
                key_renderer.set_tooltip_text(Some(&tip));
                *c2.borrow_mut() = Some(Cell_ { first: is_first(t, &item.key, row), item, selected: st.selected });
                key_renderer
            })),
        );

        let value_renderer = renderer::new_default_renderer();
        let current: Rc<RefCell<Option<Cell_>>> = Rc::default();
        let c2 = current.clone();
        value_renderer.set_painter(move |g, c| {
            if let Some(cell) = &*c2.borrow() {
                paint_value(g, c, cell);
            }
        });
        let model = self.model.clone();
        if let Some(column) = self.table.table_column(1) {
            *column.renderer.borrow_mut() = Some(Rc::new(move |t, value, st| {
                let r = value_renderer;
                let row = st.row.unwrap_or(0);
                let Some(item) = model.item(t.convert_row_to_model(row)) else { return r };
                configure_default_renderer(r, t, value, st, ColumnClass::Object);
                if let Some(c) = item.color() {
                    r.set_foreground(Some(if color_functions::is_dark(c) { Color::WHITE } else { Color::BLACK }));
                }
                r.set_icon(item.value.as_icon().map(|i| -> Rc<dyn Icon> { Rc::new(SafeIcon(i)) }));
                let mut tip = item.text.clone();
                if let Value::List(l) = &item.value {
                    tip = l.iter().map(renderer::value_text).collect::<Vec<_>>().join(",\n");
                }
                if let Some(v) = &item.laf_value {
                    tip.push_str("    \n\nLaF UI default value was overridden with ui_manager::put(key,value):\n    ");
                    tip.push_str(&value_as_string(v, None));
                }
                r.set_tooltip_text(Some(&tip));
                *current.borrow_mut() = Some(Cell_ { first: is_first(t, &item.key, row), item, selected: st.selected });
                r
            }));
        }
    }
}

fn copy_to_clipboard(table: Component, column: Option<usize>) {
    let lines: Vec<String> = table
        .row_selection()
        .indices()
        .into_iter()
        .map(|row| {
            let text = |c| renderer::value_text(&table.cell_value(row, c));
            column.map_or_else(|| format!("{} = {}", text(0), text(1)), text)
        })
        .collect();
    if !lines.is_empty() {
        clipboard::set_text(&lines.join("\n"));
    }
}

//---- window ----

fn create_frame(i: &Rc<Inspector>) -> Component {
    let f = window::frame("UI Defaults Inspector");
    window::set_close_operation(f, window::CloseOperation::Dispose);
    update_window_title(f);
    window::content_pane(f).add_to(i.panel, LAYOUT_CENTER);

    // restore window bounds
    let prefs = prefs();
    f.set_size(prefs.get_int("width", scale(600)), prefs.get_int("height", scale(800)));
    let (x, y) = (prefs.get_int("x", -1), prefs.get_int("y", -1));
    if x != -1 && y != -1 {
        f.set_location(x, y);
        ensure_on_screen(f);
    } else {
        window::set_location_relative_to(f, None);
    }

    let table = i.table;
    window::on_closing(f, move |f| {
        save_window_bounds(f, table);
        true
    });
    f.add_property_listener(Rc::new(move |f, name, _, new| {
        if name == "active" && new.as_bool() == Some(false) {
            save_window_bounds(f, table);
        }
    }));
    // ESC key to close frame
    add_event_handler(
        window::content_pane(f),
        Rc::new(move |_, e| {
            let esc = matches!(e, Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key == "ESCAPE" && k.modifiers == 0);
            if esc {
                save_window_bounds(f, table);
                window::close(f);
            }
            esc
        }),
    );
    f
}

fn save_window_bounds(f: Component, table: Component) {
    if window::is_maximized(f) {
        return;
    }
    let prefs = prefs();
    let b = f.bounds();
    prefs.put_int("x", b.x);
    prefs.put_int("y", b.y);
    prefs.put_int("width", b.width);
    prefs.put_int("height", b.height);
    for c in 0..2 {
        if let Some(column) = table.table_column(c) {
            prefs.put_int(&format!("column{}width", c + 1), column.width.get());
        }
    }
}

fn update_window_title(f: Component) {
    const SEP: &str = "  -  ";
    let title = f.prop_str("title").unwrap_or_default();
    let title = title.split(SEP).next().unwrap_or_default();
    let laf = ui_manager::look_and_feel().map(|l| l.name()).unwrap_or_default();
    f.set_prop("title", format!("{title}{SEP}{laf}"));
}

fn ensure_on_screen(f: Component) {
    let screen = popup::screen_bounds(f);
    // bounds of the screen are relative to the window
    if !screen.intersects(&Rectangle::new(0, 0, f.width(), f.height())) {
        window::set_location_relative_to(f, None);
    }
}

//---- filter ----

/// Filter string with simple wildcard matching
/// - `*` matches any number of characters
/// - `?` matches a single character
/// - `^` beginning of line
/// - `$` end of line
struct Pattern(Vec<char>);

impl Pattern {
    fn new(filter: &str) -> Pattern {
        let mut f = filter.to_lowercase();
        let begin = f.strip_prefix('^').map(str::to_string);
        let match_begin = begin.is_some();
        f = begin.unwrap_or(f);
        let end = f.strip_suffix('$').map(str::to_string);
        let match_end = end.is_some();
        f = end.unwrap_or(f);
        Pattern(format!("{}{f}{}", if match_begin { "" } else { "*" }, if match_end { "" } else { "*" }).chars().collect())
    }
    fn matches(&self, s: &str) -> bool {
        let (p, s) = (&self.0, s.chars().collect::<Vec<_>>());
        let (mut i, mut j) = (0, 0);
        let mut star: Option<(usize, usize)> = None;
        while j < s.len() {
            if i < p.len() && p[i] == '*' {
                star = Some((i, j));
                i += 1;
            } else if i < p.len() && (p[i] == '?' || p[i] == s[j]) {
                i += 1;
                j += 1;
            } else if let Some((si, sj)) = star {
                star = Some((si, sj + 1));
                i = si + 1;
                j = sj + 1;
            } else {
                return false;
            }
        }
        p[i..].iter().all(|c| *c == '*')
    }
}

fn type_of_value(value: &Value) -> &'static str {
    match value {
        Value::Bool(_) => "Boolean",
        Value::Border(_) => "Border",
        Value::Color(c) if c.color.alpha() != 255 => "Color (\u{3b1})",
        Value::Color(c) if c.is_derived() => "Color (\u{192})",
        Value::Color(_) => "Color",
        Value::Dimension(_) => "Dimension",
        Value::Float(_) => "Float",
        Value::Font(_) => "Font",
        Value::Icon(_) => "Icon",
        Value::Insets(_) => "Insets",
        Value::Int(_) => "Integer",
        Value::Str(_) => "String",
        _ => "(other)",
    }
}

fn insets_text(i: Insets) -> String {
    format!("{},{},{},{}", i.top, i.left, i.bottom, i.right)
}

fn value_as_string(value: &Value, resolved: Option<Color>) -> String {
    match value {
        Value::Color(c) => {
            let c = resolved.unwrap_or(c.color);
            let hsl = HslColor::from_color(c);
            let mut s = format!("{:<9} HSL {:3} {:3} {:3}", color2hex(Some(c)), hsl.hue().round(), hsl.saturation().round(), hsl.luminance().round());
            if !c.is_opaque() {
                s.push_str(&format!(" {:2}", (hsl.alpha() * 100.).round()));
            }
            s
        }
        Value::Insets(i) => insets_text(*i),
        Value::Dimension(d) => format!("{},{}", d.width, d.height),
        Value::Font(f) => {
            let mut s = format!("{} {}", f.family(), f.size());
            if f.is_bold() {
                s.push_str(" bold");
            }
            if f.is_italic() {
                s.push_str(" italic");
            }
            s
        }
        Value::Icon(i) => format!("{}x{}   {}", i.icon_width(), i.icon_height(), i.type_name()),
        Value::Border(b) => {
            let any = b.as_any();
            if let Some(l) = any.downcast_ref::<FlatLineBorder>() {
                format!("{}  {}  {}    {}", insets_text(l.unscaled_border_insets()), color2hex(l.line_color()), l.line_thickness(), b.type_name())
            } else if let Some(m) = any.downcast_ref::<FlatMatteBorder>() {
                format!("{}  {}    {}", insets_text(m.unscaled_border_insets()), color2hex(Some(m.matte_color())), b.type_name())
            } else if let Some(i) = any.downcast_ref::<FlatEmptyBorder>().map(|b| b.unscaled_border_insets()).or(any.downcast_ref::<EmptyBorder>().map(|b| b.insets)) {
                format!("{}    {}", insets_text(i), b.type_name())
            } else {
                b.type_name().to_string()
            }
        }
        Value::GrayFilter(g) => format!("{},{} {}    GrayFilter", g.brightness(), g.contrast(), g.alpha()),
        Value::List(l) => format!("[{}]", l.iter().map(renderer::value_text).collect::<Vec<_>>().join(", ")),
        Value::StrMap(m) => format!("Map ({})", m.len()),
        Value::Lazy(_) | Value::Active(_) | Value::Object(_) => value.type_name().to_string(),
        v => renderer::value_text(v),
    }
}

fn color2hex(color: Option<Color>) -> String {
    let Some(c) = color else { return String::new() };
    let (r, g, b, a) = (c.red(), c.green(), c.blue(), c.alpha());
    let short = [r, g, b, a].iter().all(|v| v >> 4 == v & 0xf);
    match (short, a != 255) {
        (true, false) => format!("#{:X}{:X}{:X}", r & 0xf, g & 0xf, b & 0xf),
        (true, true) => format!("#{:X}{:X}{:X}{:X}", r & 0xf, g & 0xf, b & 0xf, a & 0xf),
        (false, false) => format!("#{r:02X}{g:02X}{b:02X}"),
        (false, true) => format!("#{r:02X}{g:02X}{b:02X}{a:02X}"),
    }
}

impl Item {
    /// Color that is shown as background of the value.
    fn color(&self) -> Option<Color> {
        if let Some((c, _)) = self.derived {
            return Some(c);
        }
        match &self.value {
            Value::Color(c) => Some(c.color),
            Value::Border(b) => {
                let any = b.as_any();
                any.downcast_ref::<FlatLineBorder>().and_then(|b| b.line_color()).or(any.downcast_ref::<FlatMatteBorder>().map(|b| b.matte_color()))
            }
            _ => None,
        }
    }
}

//---- table model ----

type Filter = Rc<dyn Fn(&Item) -> bool>;

#[derive(Default)]
struct ItemsTableModel {
    all_items: RefCell<Vec<Item>>,
    items: RefCell<Vec<Item>>,
    filter: RefCell<Option<Filter>>,
}

impl ItemsTableModel {
    fn set_items(&self, items: Vec<Item>) {
        *self.all_items.borrow_mut() = items;
        self.update();
    }
    fn set_filter(&self, f: Filter) {
        *self.filter.borrow_mut() = Some(f);
        self.update();
    }
    fn update(&self) {
        let filter = self.filter.borrow();
        *self.items.borrow_mut() = self.all_items.borrow().iter().filter(|i| filter.as_ref().is_none_or(|f| f(i))).cloned().collect();
    }
    fn item(&self, row: usize) -> Option<Item> {
        self.items.borrow().get(row).cloned()
    }
}

impl TableModel for ItemsTableModel {
    fn row_count(&self) -> usize {
        self.items.borrow().len()
    }
    fn column_count(&self) -> usize {
        2
    }
    fn column_name(&self, column: usize) -> String {
        ["Name", "Value"][column].to_string()
    }
    fn value_at(&self, row: usize, column: usize) -> Value {
        self.items.borrow().get(row).map_or(Value::Null, |i| Value::str(if column == 0 { &i.key } else { &i.text }))
    }
}

//---- renderers ----

/// State of the painted cell.
struct Cell_ {
    item: Item,
    selected: bool,
    /// first item with a key prefix
    first: bool,
}

fn is_first(t: Component, key: &str, row: usize) -> bool {
    if row == 0 {
        return false;
    }
    let previous = renderer::value_text(&t.cell_value(row - 1, 0));
    match key.find('.') {
        Some(dot) if dot > 0 => !previous.starts_with(&key[..=dot]),
        _ => previous.find('.').is_some_and(|i| i > 0),
    }
}

fn paint_separator(g: &mut Graphics2D, c: Component, cell: &Cell_) {
    if cell.first && !cell.selected {
        g.set_color(if is_laf_dark() { Color::GRAY } else { Color::LIGHT_GRAY });
        g.fill_rect(0, 0, c.width() - 1, 1);
    }
}

fn layout_label(c: Component, text: &str) -> LabelLayout {
    let view = c.local_bounds().inset(c.insets());
    let spec = LabelSpec {
        ltr: c.is_left_to_right(),
        text: Some(text),
        icon_size: None,
        vertical_alignment: CENTER,
        horizontal_alignment: LEADING,
        vertical_text_position: CENTER,
        horizontal_text_position: TRAILING,
        icon_text_gap: 4,
    };
    layout_compound_label(&c.font_metrics(), &spec, view)
}

fn paint_key(g: &mut Graphics2D, c: Component, cell: &Cell_) {
    if let Some(bg) = c.background() {
        g.set_color(bg);
        g.fill_rect(0, 0, c.width(), c.height());
    }
    let fm = c.font_metrics();
    let l = layout_label(c, &cell.item.key);
    let (x, y) = (l.text_rect.x, l.text_rect.y + fm.ascent());
    let fg = c.foreground().unwrap_or(Color::BLACK);
    let dimmed = || ui_manager::get_color("Label.disabledForeground").or_else(|| ui_manager::get_color("Label.disabledText")).unwrap_or(Color::GRAY);
    match cell.item.key.find('.').filter(|d| *d > 0 && !cell.selected) {
        Some(dot) if dot >= l.text.len() => {
            g.set_color(dimmed());
            flat_ui_utils::draw_string(Some(c), g, &l.text, x, y);
        }
        Some(dot) => {
            let (prefix, sub_key) = l.text.split_at(dot + 1);
            g.set_color(dimmed());
            flat_ui_utils::draw_string(Some(c), g, prefix, x, y);
            g.set_color(fg);
            flat_ui_utils::draw_string(Some(c), g, sub_key, x + fm.string_width(prefix), y);
        }
        None => {
            g.set_color(fg);
            flat_ui_utils::draw_string(Some(c), g, &l.text, x, y);
        }
    }
    if cell.item.laf_value.is_some() {
        let icon = FlatIcon::new("OverriddenIcon", 16, 16, None, |_, g| {
            g.set_color(ui_manager::get_color("Actions.Red").unwrap_or(Color::RED));
            g.set_stroke(Stroke::with(2., Cap::Butt, Join::Miter));
            g.draw(&flat_ui_utils::create_path_ex(false, &[3., 10., 8., 5., 13., 10.]));
        });
        icon.paint_icon(Some(c), g, c.width() - icon.icon_width(), (c.height() - icon.icon_height()) / 2);
    }
    paint_separator(g, c, cell);
}

fn paint_value(g: &mut Graphics2D, c: Component, cell: &Cell_) {
    let Some(background) = cell.item.color() else {
        c.paint_ui(g);
        return paint_separator(g, c, cell);
    };
    let (width, height) = (c.width(), c.height());
    let mut fill_rect = |color: Color, x: i32, w: i32| {
        // fill white if color is translucent
        if !color.is_opaque() {
            g.set_color(Color::WHITE);
            g.fill_rect(x, 0, w, height);
        }
        g.set_color(color);
        g.fill_rect(x, 0, w, height);
    };
    fill_rect(background, 0, width);
    if let Some((_, base)) = cell.item.derived {
        // paint base color
        fill_rect(base, width - height * 2, height * 2);
        // paint default color
        if let Some(c) = cell.item.value.as_color().filter(|c| *c != background) {
            fill_rect(c, width - height / 2, height / 2);
        }
        // paint "derived color" indicator
        fill_rect(Color::MAGENTA, width - height / 4, height / 4);
    }
    let fm = c.font_metrics();
    let l = layout_label(c, &cell.item.text);
    let (x, y) = (l.text_rect.x, l.text_rect.y + fm.ascent());
    g.set_color(c.foreground().unwrap_or(Color::BLACK));
    // paint HSL horizontally aligned
    match l.text.find("HSL").filter(|i| *i > 0) {
        Some(i) => {
            let (hex, hsl) = l.text.split_at(i);
            let hex_width = fm.string_width(hex).max(fm.string_width("#12345678  "));
            flat_ui_utils::draw_string(Some(c), g, hex, x, y);
            flat_ui_utils::draw_string(Some(c), g, hsl, x + hex_width, y);
        }
        None => flat_ui_utils::draw_string(Some(c), g, &l.text, x, y),
    }
    paint_separator(g, c, cell);
}

/// Icon with background.
#[derive(Debug)]
struct SafeIcon(Rc<dyn Icon>);

impl Icon for SafeIcon {
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        g.with_saved(|g| {
            if let Some(bg) = ui_manager::get_color("Panel.background") {
                g.set_color(bg);
                g.fill_rect(x, y, self.icon_width(), self.icon_height());
            }
            self.0.paint_icon(c, g, x, y);
        });
    }
    fn icon_width(&self) -> i32 {
        self.0.icon_width()
    }
    fn icon_height(&self) -> i32 {
        self.0.icon_height()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns() {
        let m = |p: &str, s: &str| Pattern::new(p).matches(s);
        assert!(m("ton", "button.arc") && m("^but", "button.arc") && !m("^ton", "button.arc"));
        assert!(m("arc$", "button.arc") && !m("but$", "button.arc") && m("^b*n.arc$", "button.arc"));
        assert!(m("b?t", "button.arc") && !m("^b?t$", "button.arc") && m("", ""));
    }
    #[test]
    fn hex() {
        assert_eq!(color2hex(Some(Color::rgb(255, 0, 17))), "#F01");
        assert_eq!(color2hex(Some(Color::rgba(255, 0, 17, 34))), "#F012");
        assert_eq!(color2hex(Some(Color::rgb(1, 2, 3))), "#010203");
    }
}
