//! CSS-like styling support (port of `FlatStylingSupport`).
//!
//! Java FlatLaf uses reflection on fields annotated with `@Styleable`. Here,
//! the [`style_fields!`](crate::style_fields) macro declares a struct whose
//! fields are accessible both directly (typed) and by style key (dynamic).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::defaults::value::{UIColor, Value};
use crate::defaults::ui_manager;
use crate::icons::Icon;
use crate::laf::client_properties::{STYLE, STYLE_CLASS};
use crate::ui::border::Border;
use crate::ui::component::Component;
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets};
use crate::util::string_utils;

/// Styling errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StyleError {
    /// `UnknownStyleException`
    Unknown(String),
    /// `IllegalArgumentException`
    Illegal(String),
}

impl fmt::Display for StyleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StyleError::Unknown(k) => write!(f, "unknown style '{}'", k),
            StyleError::Illegal(m) => f.write_str(m),
        }
    }
}
impl std::error::Error for StyleError {}

pub type StyleResult = Result<Value, StyleError>;

pub fn unknown(key: &str) -> StyleResult {
    Err(StyleError::Unknown(key.to_string()))
}

//---- typed fields ----

/// Types that may be used for styleable fields and component properties.
pub trait StyleType: Clone + 'static {
    /// Java type name (as reported by `getStyleableInfos()`).
    const JAVA_TYPE: &'static str;
    fn from_value(v: &Value) -> Option<Self>;
    fn to_value(&self) -> Value;
}

macro_rules! style_type {
    ($t:ty, $java:literal, |$v:ident| $from:expr, |$s:ident| $to:expr) => {
        impl StyleType for $t {
            const JAVA_TYPE: &'static str = $java;
            fn from_value($v: &Value) -> Option<Self> {
                $from
            }
            fn to_value(&self) -> Value {
                let $s = self;
                $to
            }
        }
    };
}

fn nullable<T>(v: &Value, f: impl FnOnce(&Value) -> Option<T>) -> Option<Option<T>> {
    if v.is_null() {
        Some(None)
    } else {
        f(v).map(Some)
    }
}

style_type!(i32, "int", |v| if let Value::Int(i) = v { Some(*i) } else { None }, |s| Value::Int(*s));
style_type!(f32, "float", |v| v.as_float(), |s| Value::Float(*s));
style_type!(bool, "boolean", |v| if let Value::Bool(b) = v { Some(*b) } else { None }, |s| Value::Bool(*s));
style_type!(char, "char", |v| v.as_char(), |s| Value::Char(*s));
style_type!(Option<bool>, "java.lang.Boolean", |v| nullable(v, |v| if let Value::Bool(b) = v { Some(*b) } else { None }), |s| s.map(Value::Bool).unwrap_or(Value::Null));
style_type!(Option<i32>, "java.lang.Integer", |v| nullable(v, |v| if let Value::Int(i) = v { Some(*i) } else { None }), |s| s.map(Value::Int).unwrap_or(Value::Null));
style_type!(Option<f32>, "java.lang.Float", |v| nullable(v, |v| v.as_float()), |s| s.map(Value::Float).unwrap_or(Value::Null));
style_type!(Option<UIColor>, "java.awt.Color", |v| nullable(v, |v| v.as_ui_color().cloned()), |s| s.clone().map(Value::Color).unwrap_or(Value::Null));
style_type!(Option<String>, "java.lang.String", |v| nullable(v, |v| v.as_str().map(|s| s.to_string())), |s| s.clone().map(Value::from).unwrap_or(Value::Null));
style_type!(String, "java.lang.String", |v| v.as_str().map(|s| s.to_string()), |s| Value::str(s));
style_type!(Option<Insets>, "java.awt.Insets", |v| nullable(v, |v| v.as_insets()), |s| s.map(Value::Insets).unwrap_or(Value::Null));
style_type!(Insets, "java.awt.Insets", |v| v.as_insets(), |s| Value::Insets(*s));
style_type!(Option<Dimension>, "java.awt.Dimension", |v| nullable(v, |v| v.as_dimension()), |s| s.map(Value::Dimension).unwrap_or(Value::Null));
style_type!(Dimension, "java.awt.Dimension", |v| v.as_dimension(), |s| Value::Dimension(*s));
style_type!(Option<Font>, "java.awt.Font", |v| nullable(v, |v| v.as_font().cloned()), |s| s.clone().map(Value::Font).unwrap_or(Value::Null));
style_type!(Option<Rc<dyn Icon>>, "javax.swing.Icon", |v| nullable(v, |v| v.as_icon()), |s| s.clone().map(Value::Icon).unwrap_or(Value::Null));
style_type!(Option<Rc<dyn Border>>, "javax.swing.border.Border", |v| nullable(v, |v| v.as_border()), |s| s.clone().map(Value::Border).unwrap_or(Value::Null));
style_type!(Value, "java.lang.Object", |v| Some(v.clone()), |s| s.clone());

/// A field that can be modified through a shared reference.
pub struct Field<T>(RefCell<T>);

impl<T: Clone> Field<T> {
    pub fn new(v: T) -> Field<T> {
        Field(RefCell::new(v))
    }
    pub fn get(&self) -> T {
        self.0.borrow().clone()
    }
    pub fn set(&self, v: T) {
        *self.0.borrow_mut() = v;
    }
    pub fn replace(&self, v: T) -> T {
        self.0.replace(v)
    }
}

impl Field<Option<UIColor>> {
    /// The plain color (without color functions).
    pub fn color(&self) -> Option<Color> {
        self.0.borrow().as_ref().map(|c| c.color)
    }
    pub fn is_some(&self) -> bool {
        self.0.borrow().is_some()
    }
    /// Applies derived color functions to the base color (`FlatUIUtils.deriveColor`).
    pub fn derive(&self, base: Option<Color>) -> Option<Color> {
        crate::ui::flat_ui_utils::derive_color(self.0.borrow().as_ref(), base)
    }
}

impl<T: Clone + Default> Default for Field<T> {
    fn default() -> Self {
        Field::new(T::default())
    }
}

impl<T: fmt::Debug> fmt::Debug for Field<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.borrow().fmt(f)
    }
}

/// Sets a field from a dynamic value; returns the old value.
pub fn set_field<T: StyleType>(f: &Field<T>, key: &str, v: &Value) -> StyleResult {
    match T::from_value(v) {
        Some(n) => Ok(f.replace(n).to_value()),
        None => Err(StyleError::Illegal(format!("failed to access field '{}': cannot assign {} to {}", key, v.type_name(), T::JAVA_TYPE))),
    }
}

/// Struct with fields accessible by style key (replacement for reflection on `@Styleable`).
pub trait StyleFields: Any {
    /// Applies a style property; returns the old value.
    fn apply(&self, key: &str, value: &Value) -> StyleResult;
    /// Style keys and Java types.
    fn infos(&self) -> Vec<(&'static str, &'static str)>;
    fn value(&self, key: &str) -> Option<Value>;
    fn as_any_rc(self: Rc<Self>) -> Rc<dyn Any>;
}

/// Tries several field structs in order (class, then its superclasses).
pub fn apply_chain(chain: &[&dyn StyleFields], key: &str, value: &Value) -> StyleResult {
    for f in chain {
        match f.apply(key, value) {
            Err(StyleError::Unknown(_)) => continue,
            r => return r,
        }
    }
    unknown(key)
}
pub fn infos_chain(chain: &[&dyn StyleFields]) -> Vec<(String, &'static str)> {
    let mut v: Vec<(String, &'static str)> = Vec::new();
    for f in chain {
        for (k, t) in f.infos() {
            if !v.iter().any(|(k2, _)| k2 == k) {
                v.push((k.to_string(), t));
            }
        }
    }
    v
}
pub fn value_chain(chain: &[&dyn StyleFields], key: &str) -> Option<Value> {
    chain.iter().find_map(|f| f.value(key))
}

/// Declares a struct with styleable fields.
///
/// ```ignore
/// style_fields! {
///     pub struct MyStyle(prefix: &str) {
///         "arc" arc: i32 = ui_manager::get_int("Button.arc"),
///         "error.borderColor" error_border_color: Option<UIColor> = ui_manager::get_ui_color("..."),
///     }
/// }
/// ```
#[macro_export]
macro_rules! style_fields {
    ($(#[$m:meta])* $vis:vis struct $name:ident $(($($p:ident : $pt:ty),*))? {
        $($key:literal $field:ident : $ty:ty = $init:expr),* $(,)?
    }) => {
        $(#[$m])*
        #[derive(Debug)]
        $vis struct $name { $(pub $field: $crate::ui::styling::Field<$ty>),* }
        impl $name {
            #[allow(clippy::new_without_default)]
            pub fn new($($($p: $pt),*)?) -> Self {
                $(let $field: $ty = $init;)*
                $name { $($field: $crate::ui::styling::Field::new($field)),* }
            }
        }
        impl $crate::ui::styling::StyleFields for $name {
            fn apply(&self, key: &str, value: &$crate::defaults::value::Value) -> $crate::ui::styling::StyleResult {
                match key {
                    $($key => $crate::ui::styling::set_field(&self.$field, key, value),)*
                    _ => $crate::ui::styling::unknown(key),
                }
            }
            fn infos(&self) -> Vec<(&'static str, &'static str)> {
                vec![$(($key, <$ty as $crate::ui::styling::StyleType>::JAVA_TYPE)),*]
            }
            fn value(&self, key: &str) -> Option<$crate::defaults::value::Value> {
                #[allow(unused_imports)]
                use $crate::ui::styling::StyleType;
                match key {
                    $($key => Some(self.$field.get().to_value()),)*
                    _ => None,
                }
            }
            fn as_any_rc(self: std::rc::Rc<Self>) -> std::rc::Rc<dyn std::any::Any> {
                self
            }
        }
    };
}

//---- styles ----

/// Client property [`STYLE`].
pub fn style(c: Component) -> Value {
    c.client_property(STYLE)
}
/// Client property [`STYLE_CLASS`].
pub fn style_class(c: Component) -> Value {
    c.client_property(STYLE_CLASS)
}
pub fn has_style_property(c: Component) -> bool {
    !style(c).is_null() || !style_class(c).is_null()
}

/// Style map (a parsed style), stored as [`Value::Object`].
pub type StyleMap = IndexMap<String, Value>;

pub fn style_map_value(m: StyleMap) -> Value {
    Value::Object(Rc::new(m))
}

fn to_map(v: &Value) -> Result<Option<StyleMap>, StyleError> {
    match v {
        Value::Str(s) => parse(s),
        Value::Object(o) => Ok(o.downcast_ref::<StyleMap>().cloned()),
        Value::StrMap(m) => {
            let mut r = StyleMap::new();
            for (k, v) in m.iter() {
                r.insert(k.clone(), Value::str(v));
            }
            Ok(Some(r))
        }
        _ => Ok(None),
    }
}

/// Style of component: styles of style classes joined with the component style.
pub fn resolved_style(c: Component, style_type: &str) -> Result<Value, StyleError> {
    let classes = style_for_classes(&style_class(c), style_type)?;
    join_styles(classes, style(c))
}

/// Style for style class(es); `style_class` may be a string (space separated) or a list.
pub fn style_for_classes(style_class: &Value, style_type: &str) -> Result<Value, StyleError> {
    let classes: Vec<String> = match style_class {
        Value::Str(s) => s.split_whitespace().map(|s| s.to_string()).collect(),
        Value::List(l) => l.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect(),
        _ => return Ok(Value::Null),
    };
    let mut style = Value::Null;
    for cls in classes {
        let s = join_styles(ui_manager::get(&format!("[style].{}", cls)), ui_manager::get(&format!("[style]{}.{}", style_type, cls)))?;
        style = join_styles(style, s)?;
    }
    Ok(style)
}

/// Joins two styles; second style overrides first.
pub fn join_styles(s1: Value, s2: Value) -> Result<Value, StyleError> {
    if s1.is_null() {
        return Ok(s2);
    }
    if s2.is_null() {
        return Ok(s1);
    }
    if let (Value::Str(a), Value::Str(b)) = (&s1, &s2) {
        return Ok(Value::from(format!("{}; {}", a, b)));
    }
    let Some(mut m1) = to_map(&s1)? else { return Ok(s2) };
    let Some(m2) = to_map(&s2)? else { return Ok(s1) };
    for (k, v) in m2 {
        m1.insert(k, v);
    }
    Ok(style_map_value(m1))
}

/// Concatenates two styles in CSS syntax.
pub fn concat_styles(s1: Option<&str>, s2: Option<&str>) -> Option<String> {
    match (s1, s2) {
        (Some(a), Some(b)) => Some(format!("{}; {}", a, b)),
        (a, b) => a.or(b).map(|s| s.to_string()),
    }
}

thread_local! {
    static IN_RESTORE: Cell<bool> = const { Cell::new(false) };
}

/// Whether old style values are being restored (used for "styled" flags).
pub fn is_restoring_old_values() -> bool {
    IN_RESTORE.with(|r| r.get())
}

/// Restores old style values, then parses the style and applies it.
/// Returns the old values of all changed properties.
pub fn parse_and_apply(old: Option<StyleMap>, style: &Value, apply: &mut dyn FnMut(&str, &Value) -> StyleResult) -> Result<Option<StyleMap>, StyleError> {
    if let Some(old) = old {
        let prev = IN_RESTORE.with(|r| r.replace(true));
        let mut res = Ok(());
        for (k, v) in &old {
            if let Err(e) = apply(k, v) {
                res = Err(e);
                break;
            }
        }
        IN_RESTORE.with(|r| r.set(prev));
        res?;
    }
    let Some(map) = to_map(style)? else { return Ok(None) };
    if map.is_empty() {
        return Ok(None);
    }
    let light_dark = crate::laf::ui_key_light_or_dark_prefix(crate::laf::is_laf_dark());
    let mut old = StyleMap::new();
    'outer: for (k, v) in &map {
        let mut key = k.as_str();
        while key.starts_with('[') {
            let Some(ci) = key.find(']') else { continue 'outer };
            let prefix = &key[..=ci];
            if prefix != light_dark && !crate::laf::ui_key_platform_prefixes().contains(prefix) {
                continue 'outer;
            }
            key = &key[ci + 1..];
        }
        let o = apply(key, v)?;
        old.entry(key.to_string()).or_insert(o);
    }
    Ok(Some(old))
}

/// Parses styles in CSS syntax (`key: value; key: value`).
pub fn parse(style: &str) -> Result<Option<StyleMap>, StyleError> {
    if style.trim().is_empty() {
        return Ok(None);
    }
    let mut map = StyleMap::new();
    for part in string_utils::split(style, ';', true, true) {
        let Some(sep) = part.find(':') else { return Err(StyleError::Illegal(format!("missing colon in '{}'", part))) };
        let key = part[..sep].trim();
        let value = part[sep + 1..].trim();
        if key.is_empty() {
            return Err(StyleError::Illegal(format!("missing key in '{}'", part)));
        }
        if value.is_empty() {
            return Err(StyleError::Illegal(format!("missing value in '{}'", part)));
        }
        map.insert(key.to_string(), parse_value(key, value)?);
    }
    Ok(if map.is_empty() { None } else { Some(map) })
}

fn parse_value(key: &str, value: &str) -> StyleResult {
    if let Some(k) = value.strip_prefix('$') {
        return Ok(ui_manager::get(k));
    }
    let key = if key.starts_with('[') { key.find(']').map(|i| &key[i + 1..]).unwrap_or(key) } else { key };
    crate::laf::parse_defaults_value(key, value, None).map(resolve_lazy).map_err(StyleError::Illegal)
}

fn resolve_lazy(v: Value) -> Value {
    match &v {
        Value::Lazy(l) => ui_manager::create_lazy_value(l),
        Value::Active(a) => ui_manager::create_active_value(a),
        _ => v,
    }
}

//---- components ----

/// Applies a style property to the fields, then to the border (which is cloned
/// if shared) and finally to a component property
/// (port of `applyToAnnotatedObjectOrBorder()`).
pub fn apply_to_fields_or_border(chain: &[&dyn StyleFields], c: Component, key: &str, value: &Value) -> StyleResult {
    match apply_chain(chain, key, value) {
        Err(StyleError::Unknown(_)) => {}
        r => return r,
    }
    match apply_to_border(c, key, value) {
        Err(StyleError::Unknown(_)) => {}
        r => return r,
    }
    apply_to_property(c, key, value)
}

/// Applies a style property to the component border.
pub fn apply_to_border(c: Component, key: &str, value: &Value) -> StyleResult {
    let Some(border) = c.border() else { return unknown(key) };
    if !border.is_styleable() {
        return unknown(key);
    }
    let border = if c.with(|d| d.border_shared) {
        let Some(b) = border.clone_border() else { return unknown(key) };
        let ui_res = c.with(|d| d.border.ui_resource);
        c.set_border_ex(Some(b.clone()), ui_res);
        c.with_mut(|d| d.border_shared = false);
        b
    } else {
        border
    };
    border.apply_style_property(key, value)
}

/// Applies a style property to the fields, then to a component property
/// (port of `applyToAnnotatedObjectOrComponent()`).
pub fn apply_to_fields_or_component(chain: &[&dyn StyleFields], c: Component, key: &str, value: &Value) -> StyleResult {
    match apply_chain(chain, key, value) {
        Err(StyleError::Unknown(_)) => apply_to_property(c, key, value),
        r => r,
    }
}

/// Applies a style property to a component property (port of `applyToProperty()`).
pub fn apply_to_property(c: Component, key: &str, value: &Value) -> StyleResult {
    c.set_property_value(key, value)
}

/// Resolves and applies the style of a component (`installStyle()`); errors are logged.
pub fn install_style(c: Component) {
    if let Err(e) = try_install_style(c) {
        crate::util::logging::severe(&e.to_string());
    }
}

pub fn try_install_style(c: Component) -> Result<(), StyleError> {
    let Some(ui) = c.ui() else { return Ok(()) };
    let Some(style_type) = ui.style_type(c) else { return Ok(()) };
    let style = resolved_style(c, &style_type)?;
    apply_style(c, &style)
}

/// Applies a style (string, map or null) to a component (`applyStyle()`).
pub fn apply_style(c: Component, style: &Value) -> Result<(), StyleError> {
    let Some(ui) = c.ui() else { return Ok(()) };
    let old = c.with_mut(|d| d.old_style_values.take());
    if old.is_none() && style.is_null() {
        return Ok(());
    }
    let new_old = parse_and_apply(old, style, &mut |k, v| ui.apply_style_property(c, k, v))?;
    c.with_mut(|d| d.old_style_values = new_old);
    ui.style_applied(c);
    Ok(())
}

/// Whether a style key is currently applied to a component.
pub fn is_styled(c: Component, key: &str) -> bool {
    c.with(|d| d.old_style_values.as_ref().map(|m| m.contains_key(key)).unwrap_or(false))
}

/// Style keys and Java types supported by a component (`getStyleableInfos(c)`).
pub fn styleable_infos(c: Component) -> Vec<(String, &'static str)> {
    c.ui().map(|ui| ui.styleable_infos(c)).unwrap_or_default()
}

/// Current value of a style key (`getStyleableValue(c, key)`).
pub fn styleable_value(c: Component, key: &str) -> Option<Value> {
    c.ui().and_then(|ui| ui.styleable_value(c, key))
}

/// Applies `prefix.key` to an icon that is cloned on first modification.
pub fn apply_to_icon(icon: &RefCell<Option<Rc<dyn Icon>>>, shared: &Cell<bool>, full_key: &str, key: &str, value: &Value) -> StyleResult {
    let Some(i) = icon.borrow().clone() else { return unknown(full_key) };
    if !i.is_styleable() {
        return unknown(full_key);
    }
    let i = if shared.get() {
        let Some(n) = i.clone_icon() else { return unknown(full_key) };
        *icon.borrow_mut() = Some(n.clone());
        shared.set(false);
        n
    } else {
        i
    };
    i.apply_style_property(key, value)
}

/// Appends infos with a key prefix (`putAllPrefixKey()`).
pub fn put_all_prefix_key(infos: &mut Vec<(String, &'static str)>, prefix: &str, other: Vec<(String, &'static str)>) {
    infos.extend(other.into_iter().map(|(k, t)| (format!("{}{}", prefix, k), t)));
}

/// Appends the style infos of the component border (keys already present win).
pub fn add_border_infos(infos: &mut Vec<(String, &'static str)>, c: Component) {
    if let Some(b) = c.border() {
        for (k, t) in b.styleable_infos() {
            if !infos.iter().any(|(x, _)| *x == k) {
                infos.push((k, t));
            }
        }
    }
}
