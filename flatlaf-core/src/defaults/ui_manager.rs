//! The UI manager (port of the relevant parts of `javax.swing.UIManager`).
//!
//! Like Swing, the UI manager is single-threaded: its state is stored per thread
//! (the UI thread). It keeps the current look and feel, its defaults and
//! user-set defaults that override look and feel defaults.

use super::value::{ActiveValue, LazyValue, Value};
use super::UIDefaults;
use crate::icons::Icon;
use crate::laf::LookAndFeel;
use crate::ui::border::Border;
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Information about an installed look and feel.
#[derive(Clone)]
pub struct LookAndFeelInfo {
    pub name: String,
    pub class_name: String,
    pub factory: fn() -> Rc<dyn LookAndFeel>,
}

impl std::fmt::Debug for LookAndFeelInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LookAndFeelInfo({}, {})", self.name, self.class_name)
    }
}

type ChangeListener = Rc<dyn Fn(&str, &Value, &Value)>;

#[derive(Default)]
struct State {
    laf: Option<Rc<dyn LookAndFeel>>,
    laf_defaults: UIDefaults,
    user_defaults: UIDefaults,
    listeners: Vec<(u64, ChangeListener)>,
    next_listener: u64,
    installed: Vec<LookAndFeelInfo>,
    /// FlatLaf UI defaults getters (see `FlatLaf.registerUIDefaultsGetter`)
    getters: Vec<(u64, Rc<dyn Fn(&str) -> Option<Value>>)>,
    resolving: HashMap<String, ()>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Sets the current look and feel.
pub fn set_look_and_feel(laf: Rc<dyn LookAndFeel>) {
    let old = with(|s| s.laf.take());
    if let Some(old) = &old {
        old.uninitialize();
    }
    laf.initialize();
    let defaults = laf.get_defaults();
    with(|s| {
        s.laf = Some(laf.clone());
        s.laf_defaults = defaults;
        s.resolving.clear();
    });
    laf.after_defaults_installed();
    fire("lookAndFeel", &Value::Null, &Value::str(&laf.class_name()));
}

/// Returns the current look and feel.
pub fn look_and_feel() -> Option<Rc<dyn LookAndFeel>> {
    with(|s| s.laf.clone())
}

/// Removes the current look and feel and all defaults (for tests).
pub fn reset() {
    with(|s| {
        s.laf = None;
        s.laf_defaults = UIDefaults::new();
        s.user_defaults = UIDefaults::new();
        s.resolving.clear();
    });
}

/// Replaces the look and feel defaults (without changing the look and feel).
pub fn set_look_and_feel_defaults(defaults: UIDefaults) {
    with(|s| s.laf_defaults = defaults);
}

/// Runs `f` with mutable access to the look and feel defaults.
pub fn with_look_and_feel_defaults<R>(f: impl FnOnce(&mut UIDefaults) -> R) -> R {
    with(|s| f(&mut s.laf_defaults))
}

/// Returns a copy of the look and feel defaults (unresolved values).
pub fn look_and_feel_defaults() -> UIDefaults {
    with(|s| s.laf_defaults.clone())
}

/// Returns a copy of the user defaults.
pub fn user_defaults() -> UIDefaults {
    with(|s| s.user_defaults.clone())
}

/// Puts a user default (like `UIManager.put`). `Value::Null` removes it.
pub fn put(key: &str, value: impl Into<Value>) {
    let value = value.into();
    let old = with(|s| {
        let old = s.user_defaults.get_raw(key).cloned().unwrap_or(Value::Null);
        s.user_defaults.put(key, value.clone());
        old
    });
    fire(key, &old, &value);
}

/// Puts a value into the look and feel defaults.
pub fn put_laf_default(key: &str, value: impl Into<Value>) {
    let value = value.into();
    let old = with(|s| {
        let old = s.laf_defaults.get_raw(key).cloned().unwrap_or(Value::Null);
        s.laf_defaults.put(key, value.clone());
        old
    });
    fire(key, &old, &value);
}

/// Returns `true` if the key is defined in user or look and feel defaults.
pub fn contains_key(key: &str) -> bool {
    with(|s| s.user_defaults.contains_key(key) || s.laf_defaults.contains_key(key))
}

fn raw(key: &str) -> Option<(Value, bool)> {
    // getters may use the UI manager
    let count = with(|s| s.getters.len());
    for i in (0..count).rev() {
        let getter = with(|s| s.getters.get(i).map(|(_, g)| g.clone()));
        if let Some(v) = getter.and_then(|g| g(key)) {
            return Some((v, false));
        }
    }
    with(|s| {
        if let Some(v) = s.user_defaults.get_raw(key) {
            return Some((v.clone(), true));
        }
        s.laf_defaults.get_raw(key).map(|v| (v.clone(), false))
    })
}

/// Gets a value, resolving lazy and active values.
pub fn get(key: &str) -> Value {
    let Some((v, user)) = raw(key) else { return Value::Null };
    match &v {
        Value::Lazy(lazy) => {
            // protect against endless recursion
            let recursive = with(|s| s.resolving.insert(key.to_string(), ()).is_some());
            if recursive {
                crate::util::logging::severe(&format!("FlatLaf: endless recursion in lazy value '{}'", key));
                return Value::Null;
            }
            let resolved = create_lazy_value(lazy);
            with(|s| {
                s.resolving.remove(key);
                let target = if user { &mut s.user_defaults } else { &mut s.laf_defaults };
                if resolved.is_null() {
                    target.replace_if(key, &v, Value::Null);
                } else {
                    target.replace_if(key, &v, resolved.clone());
                }
            });
            resolved
        }
        Value::Active(active) => create_active_value(active),
        _ => v,
    }
}

/// Resolves a lazy value.
pub fn create_lazy_value(lazy: &LazyValue) -> Value {
    match lazy {
        LazyValue::UIKey(key) => lazy_ui_manager_get(key),
        LazyValue::ColorFunction { ui_key, function } => match lazy_ui_manager_get(ui_key) {
            Value::Color(c) => Value::color(crate::util::color_functions::apply_functions(c.color, std::slice::from_ref(function))),
            _ => Value::Null,
        },
        LazyValue::Instance(params) => crate::registry::create_instance(params),
        LazyValue::EmptyBorder(insets) => Value::Border(Rc::new(crate::ui::border::FlatEmptyBorder::new(*insets))),
        LazyValue::LineBorder { insets, color, thickness, arc } => {
            Value::Border(Rc::new(crate::ui::border::FlatLineBorder::new(*insets, *color, *thickness, *arc)))
        }
        LazyValue::MatteBorder { insets, color } => Value::Border(Rc::new(crate::ui::border::FlatMatteBorder::new(*insets, *color))),
        LazyValue::CompoundBorder(borders) => {
            let mut resolved: Vec<Rc<dyn Border>> = Vec::new();
            for b in borders {
                if let Value::Border(b) = create_lazy_value(b) {
                    resolved.push(b);
                }
            }
            if resolved.is_empty() {
                return Value::Null;
            }
            // nest compound borders from inside to outside
            let mut border = resolved.pop().unwrap();
            while let Some(outer) = resolved.pop() {
                border = Rc::new(crate::ui::border::CompoundBorder::new(Some(outer), Some(border)));
            }
            Value::Border(border)
        }
        LazyValue::Class(name) => Value::Class(Rc::from(name.as_str())),
        LazyValue::GrayFilter(f) => Value::GrayFilter(*f),
    }
}

/// Computes an active value.
pub fn create_active_value(active: &ActiveValue) -> Value {
    use crate::util::ui_scale;
    match active {
        ActiveValue::Font(af) => crate::laf::active_font_create(af).map(Value::Font).unwrap_or(Value::Null),
        ActiveValue::ScaledInt(v) => Value::Int(ui_scale::scale(*v)),
        ActiveValue::ScaledFloat(v) => Value::Float(ui_scale::scale_f(*v)),
        ActiveValue::ScaledInsets(v) => Value::Insets(ui_scale::scale_insets(*v)),
        ActiveValue::ScaledDimension(v) => Value::Dimension(ui_scale::scale_dimension(*v)),
        ActiveValue::Fn(f) => (f.0)(),
        ActiveValue::UserScaleFactor => Value::Float(ui_scale::user_scale_factor()),
    }
}

/// Gets a value for use in lazy values; logs an error if not found,
/// except if key is prefixed with `?`.
pub fn lazy_ui_manager_get(key: &str) -> Value {
    let (key, optional) = match key.strip_prefix('?') {
        Some(k) => (k, true),
        None => (key, false),
    };
    let v = get(key);
    if v.is_null() && !optional {
        crate::util::logging::severe(&format!("FlatLaf: '{}' not found in UI defaults.", key));
    }
    v
}

pub fn get_color(key: &str) -> Option<Color> {
    get(key).as_color()
}
pub fn get_ui_color(key: &str) -> Option<super::value::UIColor> {
    match get(key) {
        Value::Color(c) => Some(c),
        _ => None,
    }
}
pub fn get_int(key: &str) -> i32 {
    get(key).as_int().unwrap_or(0)
}
pub fn get_int_or(key: &str, default: i32) -> i32 {
    match get(key) {
        Value::Int(i) => i,
        Value::Float(f) => f as i32,
        _ => default,
    }
}
pub fn get_float_or(key: &str, default: f32) -> f32 {
    get(key).as_float().unwrap_or(default)
}
pub fn get_bool(key: &str) -> bool {
    get(key).as_bool().unwrap_or(false)
}
pub fn get_bool_or(key: &str, default: bool) -> bool {
    get(key).as_bool().unwrap_or(default)
}
pub fn get_string(key: &str) -> Option<String> {
    get(key).as_str().map(|s| s.to_string())
}
pub fn get_font(key: &str) -> Option<Font> {
    get(key).as_font().cloned()
}
pub fn get_insets(key: &str) -> Option<Insets> {
    get(key).as_insets()
}
pub fn get_dimension(key: &str) -> Option<Dimension> {
    get(key).as_dimension()
}
pub fn get_border(key: &str) -> Option<Rc<dyn Border>> {
    get(key).as_border()
}
pub fn get_icon(key: &str) -> Option<Rc<dyn Icon>> {
    get(key).as_icon()
}

/// Adds a property change listener (invoked for `lookAndFeel` and key changes).
pub fn add_property_change_listener(l: impl Fn(&str, &Value, &Value) + 'static) -> u64 {
    with(|s| {
        s.next_listener += 1;
        let id = s.next_listener;
        s.listeners.push((id, Rc::new(l)));
        id
    })
}

pub fn remove_property_change_listener(id: u64) {
    with(|s| s.listeners.retain(|(i, _)| *i != id));
}

fn fire(prop: &str, old: &Value, new: &Value) {
    if (prop == "defaultFont" || prop == "Label.font") && old != new {
        crate::util::ui_scale::font_changed();
    }
    let listeners: Vec<ChangeListener> = with(|s| s.listeners.iter().map(|(_, l)| l.clone()).collect());
    for l in listeners {
        l(prop, old, new);
    }
}

/// Registers a UI defaults getter that is consulted before other defaults
/// (port of `FlatLaf.registerUIDefaultsGetter`).
pub fn register_ui_defaults_getter(f: impl Fn(&str) -> Option<Value> + 'static) -> u64 {
    with(|s| {
        s.next_listener += 1;
        let id = s.next_listener;
        s.getters.push((id, Rc::new(f)));
        id
    })
}

pub fn unregister_ui_defaults_getter(id: u64) {
    with(|s| s.getters.retain(|(i, _)| *i != id));
}

/// Runs `f` with a temporary UI defaults getter (port of `FlatLaf.runWithUIDefaultsGetter`).
pub fn run_with_ui_defaults_getter<R>(getter: impl Fn(&str) -> Option<Value> + 'static, f: impl FnOnce() -> R) -> R {
    let id = register_ui_defaults_getter(getter);
    let r = f();
    unregister_ui_defaults_getter(id);
    r
}

/// Installs look and feel info (like `UIManager.installLookAndFeel`).
pub fn install_look_and_feel(info: LookAndFeelInfo) {
    with(|s| {
        if !s.installed.iter().any(|i| i.class_name == info.class_name) {
            s.installed.push(info);
        }
    });
}

/// Returns installed look and feels.
pub fn installed_look_and_feels() -> Vec<LookAndFeelInfo> {
    with(|s| s.installed.clone())
}
