//! Loads UI defaults from FlatLaf properties files (port of `com.formdev.flatlaf.UIDefaultsLoader`).
//!
//! Supports the complete FlatLaf properties syntax:
//! variables (`@var`), references (`$key`, `$?key`), prefixes (`[light]`, `[dark]`,
//! `[win]`, `[mac]`, `[linux]`, `[style]` ...), wildcards (`*.background`),
//! type prefixes (`{integer}`, `{scaledInteger}` ...), `if()`, `lazy()`,
//! color functions (`lighten()`, `darken()`, `mix()`, `contrast()`, `over()` ...),
//! border functions (`empty()`, `line()`, `matte()`), font syntax and class instances.

use super::properties::Properties;
use super::value::{ActiveFont, ActiveValue, InstanceParams, LazyValue, UIColor, Value};
use super::UIDefaults;
use crate::util::color::Color;
use crate::util::color_functions::{self, ColorFunction};
use crate::util::geom::{Dimension, Insets};
use crate::util::gray_filter::GrayFilter;
use crate::util::hsl;
use crate::util::logging;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

const TYPE_PREFIX: &str = "{";
const TYPE_PREFIX_END: &str = "}";
const VARIABLE_PREFIX: &str = "@";
const PROPERTY_PREFIX: &str = "$";
const OPTIONAL_PREFIX: &str = "?";
const WILDCARD_PREFIX: &str = "*.";

/// Key used to store variables in UI defaults.
pub const KEY_VARIABLES: &str = "FlatLaf.internal.variables";
/// Key used to store properties in UI defaults (for testing).
pub const KEY_PROPERTIES: &str = "FlatLaf.internal.properties";

/// Parse error (Java `IllegalArgumentException`).
pub type ParseResult<T> = Result<T, String>;

/// Resolves `$key` and `@var` references.
pub type Resolver<'a> = &'a dyn Fn(&str) -> ParseResult<String>;

thread_local! {
    static PARSE_COLOR_DEPTH: Cell<i32> = const { Cell::new(0) };
    static SYSTEM_COLOR_CACHE: std::cell::RefCell<Option<HashMap<String, Option<Color>>>> = const { std::cell::RefCell::new(None) };
}

/// Value types (port of `UIDefaultsLoader.ValueType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueType {
    Unknown,
    String,
    Boolean,
    Character,
    Integer,
    IntegerOrFloat,
    Float,
    Border,
    Icon,
    Insets,
    Dimension,
    Color,
    Font,
    ScaledInteger,
    ScaledFloat,
    ScaledInsets,
    ScaledDimension,
    Instance,
    Class,
    GrayFilter,
    Null,
    Lazy,
}

impl ValueType {
    fn from_type_prefix(s: &str) -> Option<ValueType> {
        Some(match s.to_ascii_uppercase().as_str() {
            "UNKNOWN" => ValueType::Unknown,
            "STRING" => ValueType::String,
            "BOOLEAN" => ValueType::Boolean,
            "CHARACTER" => ValueType::Character,
            "INTEGER" => ValueType::Integer,
            "INTEGERORFLOAT" => ValueType::IntegerOrFloat,
            "FLOAT" => ValueType::Float,
            "BORDER" => ValueType::Border,
            "ICON" => ValueType::Icon,
            "INSETS" => ValueType::Insets,
            "DIMENSION" => ValueType::Dimension,
            "COLOR" => ValueType::Color,
            "FONT" => ValueType::Font,
            "SCALEDINTEGER" => ValueType::ScaledInteger,
            "SCALEDFLOAT" => ValueType::ScaledFloat,
            "SCALEDINSETS" => ValueType::ScaledInsets,
            "SCALEDDIMENSION" => ValueType::ScaledDimension,
            "INSTANCE" => ValueType::Instance,
            "CLASS" => ValueType::Class,
            "GRAYFILTER" => ValueType::GrayFilter,
            "NULL" => ValueType::Null,
            "LAZY" => ValueType::Lazy,
            _ => return None,
        })
    }
}

/// Java value types that can be requested when parsing (e.g. for styling).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JavaType {
    String,
    Boolean,
    Character,
    Integer,
    Float,
    Border,
    Icon,
    Insets,
    Dimension,
    Color,
    Font,
}

//---- prefix handling ----

/// Filters keys with prefixes while loading properties files (port of `newUIProperties()`).
pub struct PrefixFilter {
    light_or_dark_prefix: String,
    platform_prefixes: HashSet<String>,
    special_prefixes: HashSet<String>,
}

impl PrefixFilter {
    pub fn new(dark: bool) -> PrefixFilter {
        PrefixFilter {
            light_or_dark_prefix: crate::laf::ui_key_light_or_dark_prefix(dark).to_string(),
            platform_prefixes: crate::laf::ui_key_platform_prefixes(),
            special_prefixes: crate::laf::ui_key_special_prefixes(),
        }
    }

    /// Processes prefixes of a key. Returns `None` if the property should be ignored.
    pub fn filter(&self, key: &str) -> Option<String> {
        let mut key = key;
        while key.starts_with('[') {
            let close = key.find(']')?;
            let prefix = &key[..close + 1];
            if self.special_prefixes.contains(prefix) {
                break;
            }
            if self.light_or_dark_prefix != prefix && !self.platform_prefixes.contains(prefix) {
                return None;
            }
            key = &key[close + 1..];
        }
        Some(key.to_string())
    }

    /// Loads a properties file into `properties`, applying prefix filtering.
    pub fn load(&self, properties: &mut Properties, text: &str) {
        Properties::load_with(text, |k, v| {
            if let Some(k) = self.filter(&k) {
                properties.insert(k, v);
            }
        });
    }

    /// Puts all entries from another properties map, applying prefix filtering.
    pub fn put_all(&self, properties: &mut Properties, other: &Properties) {
        for (k, v) in other.iter() {
            if let Some(k) = self.filter(k) {
                properties.insert(k, v.clone());
            }
        }
    }
}

/// Sources of properties (the "classes" whose properties files are loaded).
pub struct LoadRequest<'a> {
    /// Simple class names in load order (e.g. `["FlatLaf", "FlatLightLaf"]`).
    pub laf_classes: &'a [String],
    /// Properties of classes that are not included in FlatLaf.
    pub class_properties: &'a [(String, String)],
    pub dark: bool,
    /// Additional properties applied by IntelliJ themes.
    pub intellij_themes_hook: Option<&'a dyn Fn(&mut Properties)>,
    /// Additional defaults (e.g. extra defaults set by the application).
    pub additional_defaults: Option<Properties>,
}

/// Loads defaults from properties files of the given LaF classes, add-ons and
/// custom sources into `defaults` (port of `loadDefaultsFromProperties()`).
pub fn load_defaults_from_properties(req: &LoadRequest<'_>, defaults: &mut UIDefaults) {
    SYSTEM_COLOR_CACHE.with(|c| *c.borrow_mut() = if crate::laf::has_system_color_getter() { Some(HashMap::new()) } else { None });

    let filter = PrefixFilter::new(req.dark);
    let mut properties = Properties::new();

    // core properties files
    for laf_class in req.laf_classes {
        let own = req.class_properties.iter().find(|(c, _)| c == laf_class).map(|(_, text)| text.as_str());
        if let Some(text) = own.or_else(|| crate::laf::resources::core_properties(laf_class)) {
            filter.load(&mut properties, text);
        }
    }

    // add-ons
    for addon in crate::laf::addons::addons() {
        for laf_class in req.laf_classes {
            if let Some(text) = addon.get_defaults(laf_class) {
                filter.load(&mut properties, &text);
            }
        }
    }

    // IntelliJ themes
    if let Some(hook) = req.intellij_themes_hook {
        hook(&mut properties);
    }

    // custom properties (usually provided by applications)
    for source in crate::laf::custom_defaults_sources() {
        for laf_class in req.laf_classes {
            if let Some(text) = source.load(laf_class) {
                filter.load(&mut properties, &text);
            }
        }
    }

    // additional defaults
    if let Some(add) = &req.additional_defaults {
        filter.put_all(&mut properties, add);
    }

    // get (and remove) wildcard replacements
    let mut wildcards: HashMap<String, String> = HashMap::new();
    let mut wildcards_ordered: Vec<(String, String)> = Vec::new();
    properties.retain(|k, v| {
        if let Some(w) = k.strip_prefix(WILDCARD_PREFIX) {
            wildcards.insert(w.to_string(), v.clone());
            wildcards_ordered.push((w.to_string(), v.clone()));
            false
        } else {
            true
        }
    });

    // override UI defaults with wildcard replacements
    let default_keys: Vec<String> = defaults.keys().cloned().collect();
    for key in default_keys {
        if properties.contains_key(&key) {
            continue;
        }
        let Some(dot) = key.rfind('.') else { continue };
        if let Some(wv) = wildcards.get(&key[dot + 1..]) {
            properties.insert(key.clone(), wv.clone());
        }
    }

    let props = &properties;
    let getter = |key: &str| props.get(key).map(|s| s.to_string());
    let resolver = |value: &str| resolve_value(value, &getter);

    // parse and add properties to UI defaults
    let mut variables = indexmap::IndexMap::new();
    for (key, value) in properties.iter() {
        if key.starts_with(VARIABLE_PREFIX) {
            variables.insert(key.clone(), value.clone());
            continue;
        }
        let result = resolve_value(value, &getter).and_then(|v| parse_value_full(key, &v, None, &mut ValueType::Unknown, &resolver));
        match result {
            Ok(v) => defaults.put(key.clone(), v),
            Err(ex) => log_parse_error(key, value, &ex, true),
        }
    }

    defaults.put(KEY_VARIABLES, Value::StrMap(Rc::new(variables)));

    if crate::laf::system_properties::get_boolean(KEY_PROPERTIES, false) {
        let mut p2: indexmap::IndexMap<String, String> = properties.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (k, v) in wildcards_ordered {
            p2.insert(format!("{}{}", WILDCARD_PREFIX, k), v);
        }
        defaults.put(KEY_PROPERTIES, Value::StrMap(Rc::new(p2)));
    }

    SYSTEM_COLOR_CACHE.with(|c| *c.borrow_mut() = None);
}

pub fn log_parse_error(key: &str, value: &str, ex: &str, severe: bool) {
    let message = format!("FlatLaf: Failed to parse: '{}={}' ({})", key, value, ex);
    if severe {
        logging::severe(&message);
    } else {
        logging::config(&message);
    }
}

/// Resolves `$key` and `@var` references (port of `resolveValue()`).
pub fn resolve_value(value: &str, getter: &dyn Fn(&str) -> Option<String>) -> ParseResult<String> {
    let value = value.trim();
    let value0 = value;

    let mut v = if let Some(v) = value.strip_prefix(PROPERTY_PREFIX) {
        v
    } else if value.starts_with(VARIABLE_PREFIX) {
        value
    } else {
        return Ok(value.to_string());
    };

    let mut optional = false;
    if let Some(rest) = v.strip_prefix(OPTIONAL_PREFIX) {
        v = rest;
        optional = true;
    }

    match getter(v) {
        None => {
            if optional {
                Ok("null".to_string())
            } else {
                Err(format!("variable or property '{}' not found", v))
            }
        }
        Some(nv) => {
            if nv == value0 {
                return Err(format!("endless recursion in variable or property '{}'", v));
            }
            resolve_value(&nv, getter)
        }
    }
}

/// Resolves a value using variables and properties from the UI manager
/// (port of `resolveValueFromUIManager()`; used for styling).
pub fn resolve_value_from_ui_manager(value: &str) -> ParseResult<String> {
    use super::ui_manager;
    if value.starts_with(VARIABLE_PREFIX) {
        let vars = ui_manager::get(KEY_VARIABLES);
        let nv = match &vars {
            Value::StrMap(m) => m.get(value).cloned(),
            _ => None,
        };
        return match nv {
            Some(nv) => resolve_value_from_ui_manager(&nv),
            None => Err(format!("variable '{}' not found", value)),
        };
    }

    let Some(key) = value.strip_prefix(PROPERTY_PREFIX) else { return Ok(value.to_string()) };
    match ui_manager::get(key) {
        Value::Null => Err(format!("property '{}' not found", key)),
        Value::Color(c) => Ok(c.color.to_hex()),
        other => Err(format!("property value type '{}' not supported in references", other.type_name())),
    }
}

/// Parses a value without resolving references.
pub fn parse_value(key: &str, value: &str, java_type: Option<JavaType>) -> ParseResult<Value> {
    let identity = |v: &str| Ok(v.to_string());
    parse_value_full(key, value, java_type, &mut ValueType::Unknown, &identity)
}

/// Parses a value (port of `parseValue()`).
pub fn parse_value_full(
    key: &str,
    value: &str,
    java_type: Option<JavaType>,
    result_type: &mut ValueType,
    resolver: Resolver<'_>,
) -> ParseResult<Value> {
    // do not parse styles here
    if key.starts_with("[style]") {
        *result_type = ValueType::String;
        return Ok(Value::str(value));
    }

    let mut value = value.trim().to_string();

    if value == "null" || value.is_empty() {
        *result_type = ValueType::Null;
        return Ok(Value::Null);
    }

    // function "if"
    if value.starts_with("if(") && value.ends_with(')') {
        let params = split_function_params(&value[3..value.len() - 1], ',');
        if params.len() != 3 {
            return Err(missing_params(&value));
        }
        let cond = parse_condition(&params[0], resolver);
        let if_value = &params[if cond { 1 } else { 2 }];
        let resolved = resolver(if_value)?;
        return parse_value_full(key, &resolved, java_type, result_type, resolver);
    }

    let mut value_type = ValueType::Unknown;

    if let Some(jt) = java_type {
        value_type = match jt {
            JavaType::String => ValueType::String,
            JavaType::Boolean => ValueType::Boolean,
            JavaType::Character => ValueType::Character,
            JavaType::Integer => ValueType::Integer,
            JavaType::Float => ValueType::Float,
            JavaType::Border => ValueType::Border,
            JavaType::Icon => ValueType::Icon,
            JavaType::Insets => ValueType::Insets,
            JavaType::Dimension => ValueType::Dimension,
            JavaType::Color => ValueType::Color,
            JavaType::Font => ValueType::Font,
        };
        if value_type == ValueType::String && value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
            value = value[1..value.len() - 1].to_string();
        }
    } else {
        match value.as_str() {
            "false" => {
                *result_type = ValueType::Boolean;
                return Ok(Value::Bool(false));
            }
            "true" => {
                *result_type = ValueType::Boolean;
                return Ok(Value::Bool(true));
            }
            _ => {}
        }

        // function "lazy"
        if value.starts_with("lazy(") && value.ends_with(')') {
            *result_type = ValueType::Lazy;
            let ui_key = value[5..value.len() - 1].trim().to_string();
            return Ok(Value::Lazy(Rc::new(LazyValue::UIKey(ui_key))));
        }

        // value type specified in value
        if value.starts_with('#') {
            value_type = ValueType::Color;
        } else if value.starts_with(TYPE_PREFIX) {
            if let Some(end) = value.find(TYPE_PREFIX_END) {
                if let Some(t) = ValueType::from_type_prefix(&value[TYPE_PREFIX.len()..end]) {
                    value_type = t;
                    value = value[end + TYPE_PREFIX_END.len()..].to_string();
                }
            }
        }

        if value_type == ValueType::Unknown {
            value_type = known_value_type(key);
        }

        // determine value type from key
        if value_type == ValueType::Unknown {
            value_type = value_type_from_key(key);
        }
    }

    *result_type = value_type;

    match value_type {
        ValueType::String => Ok(Value::str(&value)),
        ValueType::Boolean => parse_boolean(&value).map(Value::Bool),
        ValueType::Character => parse_character(&value).map(Value::Char),
        ValueType::Integer => parse_integer(&value).map(Value::Int),
        ValueType::IntegerOrFloat => parse_integer_or_float(&value),
        ValueType::Float => parse_float(&value).map(Value::Float),
        ValueType::Border => parse_border(&value, resolver),
        ValueType::Icon => Ok(parse_instance(&value, resolver)),
        ValueType::Insets => parse_insets(&value).map(Value::Insets),
        ValueType::Dimension => parse_dimension(&value).map(Value::Dimension),
        ValueType::Color => parse_color_or_function(&value, resolver),
        ValueType::Font => parse_font(&value),
        ValueType::ScaledInteger => Ok(Value::Active(Rc::new(ActiveValue::ScaledInt(parse_integer(&value)?)))),
        ValueType::ScaledFloat => Ok(Value::Active(Rc::new(ActiveValue::ScaledFloat(parse_float(&value)?)))),
        ValueType::ScaledInsets => Ok(Value::Active(Rc::new(ActiveValue::ScaledInsets(parse_insets(&value)?)))),
        ValueType::ScaledDimension => Ok(Value::Active(Rc::new(ActiveValue::ScaledDimension(parse_dimension(&value)?)))),
        ValueType::Instance => Ok(parse_instance(&value, resolver)),
        ValueType::Class => Ok(Value::Lazy(Rc::new(LazyValue::Class(value)))),
        ValueType::GrayFilter => parse_gray_filter(&value),
        ValueType::Null | ValueType::Lazy | ValueType::Unknown => {
            // string
            if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
                *result_type = ValueType::String;
                return Ok(Value::str(&value[1..value.len() - 1]));
            }

            // colors
            if value.starts_with('#') || value.ends_with(')') {
                let color = parse_color_or_function(&value, resolver)?;
                *result_type = if color.is_null() { ValueType::Null } else { ValueType::Color };
                return Ok(color);
            }

            // integer or float
            let first = value.chars().next().unwrap();
            if first.is_ascii_digit() || first == '-' || first == '+' || first == '.' {
                if let Ok(i) = parse_integer(&value) {
                    *result_type = ValueType::Integer;
                    return Ok(Value::Int(i));
                }
                if let Ok(f) = parse_float(&value) {
                    *result_type = ValueType::Float;
                    return Ok(Value::Float(f));
                }
            }

            *result_type = ValueType::String;
            Ok(Value::str(&value))
        }
    }
}

fn known_value_type(key: &str) -> ValueType {
    match key {
        "activeCaptionBorder" | "inactiveCaptionBorder" | "windowBorder" => ValueType::Color,
        "SplitPane.dividerSize" | "SplitPaneDivider.gripDotSize" | "dividerSize" | "gripDotSize" => ValueType::Integer,
        "TabbedPane.closeCrossPlainSize" | "TabbedPane.closeCrossFilledSize" | "closeCrossPlainSize" | "closeCrossFilledSize" => {
            ValueType::Float
        }
        "Table.intercellSpacing" | "intercellSpacing" => ValueType::Dimension,
        _ => ValueType::Unknown,
    }
}

/// Determines the value type from the key suffix.
pub fn value_type_from_key(key: &str) -> ValueType {
    if key.ends_with("UI") {
        ValueType::String
    } else if key.ends_with("Color")
        || (key.ends_with("ground")
            && (key.ends_with(".background")
                || key.ends_with("Background")
                || key == "background"
                || key.ends_with(".foreground")
                || key.ends_with("Foreground")
                || key == "foreground"))
    {
        ValueType::Color
    } else if key.ends_with(".font") || key.ends_with("Font") || key == "font" {
        ValueType::Font
    } else if key.ends_with(".border") || key.ends_with("Border") || key == "border" {
        ValueType::Border
    } else if key.ends_with(".icon") || key.ends_with("Icon") || key == "icon" {
        ValueType::Icon
    } else if key.ends_with(".margin")
        || key == "margin"
        || key.ends_with(".padding")
        || key == "padding"
        || key.ends_with("Margins")
        || key.ends_with("Insets")
    {
        ValueType::Insets
    } else if key.ends_with("Size") {
        ValueType::Dimension
    } else if key.ends_with("Width") || key.ends_with("Height") {
        ValueType::IntegerOrFloat
    } else if key.ends_with("Char") {
        ValueType::Character
    } else if key.ends_with("grayFilter") {
        ValueType::GrayFilter
    } else {
        ValueType::Unknown
    }
}

fn parse_condition(condition: &str, resolver: Resolver<'_>) -> bool {
    let Ok(resolved) = resolver(condition) else { return false };
    match parse_value_full("", &resolved, None, &mut ValueType::Unknown, resolver) {
        Ok(v) => !matches!(v, Value::Null | Value::Bool(false) | Value::Int(0)),
        Err(_) => false,
    }
}

fn starts_with_letter(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_alphabetic())
}

fn parse_border(value: &str, resolver: Resolver<'_>) -> ParseResult<Value> {
    let params_start = value.find('(');
    if value.ends_with(')')
        && params_start.is_some_and(|p| p > 0)
        && starts_with_letter(value)
        && !value[..params_start.unwrap()].contains('.')
    {
        // border functions
        let functions = split_function_params(value, ',');
        let wrap = |ex: String| format!("invalid border '{}' ({})", value, ex);
        if functions.len() == 1 {
            return parse_border_function(&functions[0], resolver).map(|l| Value::Lazy(Rc::new(l))).map_err(wrap);
        }
        let mut borders = Vec::new();
        for f in &functions {
            borders.push(parse_border_function(f, resolver).map_err(wrap)?);
        }
        Ok(Value::Lazy(Rc::new(LazyValue::CompoundBorder(borders))))
    } else if !starts_with_letter(value) {
        // Syntax: top,left,bottom,right[,lineColor[,lineThickness[,arc]]]
        let params = split_function_params(value, ',');
        let wrap = |ex: String| format!("invalid border '{}' ({})", value, ex);
        let insets = parse_insets(value).map_err(wrap)?;
        let line_color = if params.len() > 4 && !params[4].is_empty() {
            to_color(parse_color_or_function(&resolver(&params[4]).map_err(wrap)?, resolver).map_err(wrap)?)
        } else {
            None
        };
        let thickness = if params.len() > 5 && !params[5].is_empty() {
            parse_float(&params[5]).map_err(wrap)?
        } else if line_color.is_some() {
            1.0
        } else {
            0.0
        };
        let arc = if params.len() > 6 && !params[6].is_empty() { parse_integer(&params[6]).map_err(wrap)? } else { -1 };

        Ok(Value::Lazy(Rc::new(if line_color.is_some() || arc > 0 {
            LazyValue::LineBorder { insets, color: line_color, thickness, arc }
        } else {
            LazyValue::EmptyBorder(insets)
        })))
    } else {
        Ok(parse_instance(value, resolver))
    }
}

fn to_color(v: Value) -> Option<Color> {
    match v {
        Value::Color(c) => Some(c.color),
        _ => None,
    }
}

fn parse_border_function(value: &str, resolver: Resolver<'_>) -> ParseResult<LazyValue> {
    let params_start = value.find('(').ok_or_else(|| format!("missing opening parenthesis in function '{}'", value))?;
    let function = value[..params_start].trim();
    let params = split_function_params(&value[params_start + 1..value.len() - 1], ',');
    if params.is_empty() {
        return Err(missing_params(value));
    }
    match function {
        "empty" => Ok(LazyValue::EmptyBorder(parse_insets_list(&params)?)),
        "line" => {
            let has_insets = params[0].chars().next().is_some_and(|c| c.is_ascii_digit());
            let i = if has_insets { 4 } else { 0 };
            let color = match params.get(i) {
                Some(p) if !p.is_empty() => to_color(parse_color_or_function(&resolver(p)?, resolver)?),
                _ => None,
            };
            let thickness = match params.get(i + 1) {
                Some(p) if !p.is_empty() => parse_float(p)?,
                _ => {
                    if color.is_some() {
                        1.0
                    } else {
                        0.0
                    }
                }
            };
            let arc = match params.get(i + 2) {
                Some(p) if !p.is_empty() => parse_integer(p)?,
                _ => -1,
            };
            let insets = if has_insets {
                parse_insets_list(&params)?
            } else {
                Insets::uniform(thickness.ceil() as i32)
            };
            Ok(LazyValue::LineBorder { insets, color, thickness, arc })
        }
        "matte" => {
            let insets = parse_insets_list(&params)?;
            let p = params.get(4).ok_or_else(|| missing_params(value))?;
            let color = to_color(parse_color_or_function(&resolver(p)?, resolver)?).ok_or_else(|| format!("invalid color '{}'", p))?;
            Ok(LazyValue::MatteBorder { insets, color })
        }
        _ => Err(format!("unknown border function '{}'", value)),
    }
}

/// Parses `className`, `className(p1,p2)` or `className,p1,p2` (port of `parseInstance()`).
fn parse_instance(value: &str, resolver: Resolver<'_>) -> Value {
    let (class_name, params): (String, Vec<String>) = if value.ends_with(')') {
        match value.find('(') {
            Some(ps) => (value[..ps].trim().to_string(), split_function_params(&value[ps + 1..value.len() - 1], ',')),
            None => (value.to_string(), Vec::new()),
        }
    } else if value.contains(',') {
        let mut p = split_function_params(value, ',');
        let c = p.remove(0);
        (c, p)
    } else {
        (value.to_string(), Vec::new())
    };
    let resolved = params.iter().map(|p| resolver(p).ok()).collect();
    Value::Lazy(Rc::new(LazyValue::Instance(InstanceParams { class_name, params, resolved })))
}

fn parse_insets(value: &str) -> ParseResult<Insets> {
    let numbers = crate::util::string_utils::split(value, ',', true, false);
    parse_insets_list(&numbers)
}

fn parse_insets_list(numbers: &[String]) -> ParseResult<Insets> {
    let err = || format!("invalid insets '{}'", numbers.join(","));
    let n = |i: usize| -> ParseResult<i32> { numbers.get(i).ok_or_else(err)?.parse::<i32>().map_err(|_| err()) };
    Ok(Insets::new(n(0)?, n(1)?, n(2)?, n(3)?))
}

fn parse_dimension(value: &str) -> ParseResult<Dimension> {
    let numbers = crate::util::string_utils::split(value, ',', true, false);
    let err = || format!("invalid size '{}'", value);
    let n = |i: usize| -> ParseResult<i32> { numbers.get(i).ok_or_else(err)?.parse::<i32>().map_err(|_| err()) };
    Ok(Dimension::new(n(0)?, n(1)?))
}

/// Parses a color or color function. Returns `Value::Color`, `Value::Lazy` (lazy color function) or `Value::Null`.
pub fn parse_color_or_function(value: &str, resolver: Resolver<'_>) -> ParseResult<Value> {
    if value.ends_with(')') {
        return parse_color_functions(value, resolver);
    }
    parse_color(value).map(Value::color)
}

/// Parses a color or color function without resolving references.
pub fn parse_color_or_function_standalone(value: &str) -> ParseResult<Option<UIColor>> {
    let identity = |v: &str| Ok(v.to_string());
    Ok(match parse_color_or_function(value, &identity)? {
        Value::Color(c) => Some(c),
        _ => None,
    })
}

/// Parses a hex color in `#RGB`, `#RGBA`, `#RRGGBB` or `#RRGGBBAA` format.
pub fn parse_color(value: &str) -> ParseResult<Color> {
    parse_color_rgba(value).map(Color::from_argb)
}

/// Parses a hex color and returns it as `0xAARRGGBB`.
pub fn parse_color_rgba(value: &str) -> ParseResult<u32> {
    let len = value.len();
    if (len != 4 && len != 5 && len != 7 && len != 9) || !value.starts_with('#') {
        return Err(format!("invalid color '{}'", value));
    }
    let mut n: u32 = 0;
    for ch in value[1..].chars() {
        let digit = ch.to_digit(16).ok_or_else(|| format!("invalid color '{}'", value))?;
        n = (n << 4) | digit;
    }
    if len <= 5 {
        let n1 = n & 0xf000;
        let n2 = n & 0xf00;
        let n3 = n & 0xf0;
        let n4 = n & 0xf;
        n = (n1 << 16) | (n1 << 12) | (n2 << 12) | (n2 << 8) | (n3 << 8) | (n3 << 4) | (n4 << 4) | n4;
    }
    Ok(if len == 4 || len == 7 { 0xff00_0000 | n } else { ((n >> 8) & 0xffffff) | ((n & 0xff) << 24) })
}

struct DepthGuard;
impl DepthGuard {
    fn enter(value: &str) -> ParseResult<DepthGuard> {
        let depth = PARSE_COLOR_DEPTH.with(|d| d.get());
        if depth > 100 {
            return Err(format!("endless recursion in color function '{}'", value));
        }
        PARSE_COLOR_DEPTH.with(|d| d.set(depth + 1));
        Ok(DepthGuard)
    }
}
impl Drop for DepthGuard {
    fn drop(&mut self) {
        PARSE_COLOR_DEPTH.with(|d| d.set(d.get() - 1));
    }
}

fn parse_color_functions(value: &str, resolver: Resolver<'_>) -> ParseResult<Value> {
    let params_start = value.find('(').ok_or_else(|| format!("missing opening parenthesis in function '{}'", value))?;
    let function = value[..params_start].trim();
    let params = split_function_params(&value[params_start + 1..value.len() - 1], ',');
    if params.is_empty() {
        return Err(missing_params(value));
    }

    let _guard = DepthGuard::enter(value)?;

    let p = |i: usize| -> ParseResult<&str> { params.get(i).map(|s| s.as_str()).ok_or_else(|| missing_params(value)) };

    match function {
        "if" => {
            if params.len() != 3 {
                return Err(missing_params(value));
            }
            let cond = parse_condition(&params[0], resolver);
            let v = &params[if cond { 1 } else { 2 }];
            parse_color_or_function(&resolver(v)?, resolver)
        }
        "lazy" => {
            if params.len() != 1 {
                return Err(missing_params(value));
            }
            parse_color_or_function(&resolver(&format!("{}{}", PROPERTY_PREFIX, params[0]))?, resolver)
        }
        "systemColor" => {
            if let Some(c) = get_system_color(&params[0]) {
                return Ok(Value::color(c));
            }
            let default = params.get(1).map(|s| s.as_str()).unwrap_or("");
            if default == "null" || default.is_empty() {
                return Ok(Value::Null);
            }
            parse_color_or_function(&resolver(default)?, resolver)
        }
        "rgb" | "rgba" => {
            let has_alpha = function == "rgba";
            if has_alpha && params.len() == 2 {
                let alpha = parse_integer_range(p(1)?, 0, 255, true)?;
                let color = expect_color(parse_color_or_function(&resolver(p(0)?)?, resolver)?)?;
                return Ok(Value::color(color.with_alpha(alpha as u8)));
            }
            let r = parse_integer_range(p(0)?, 0, 255, true)?;
            let g = parse_integer_range(p(1)?, 0, 255, true)?;
            let b = parse_integer_range(p(2)?, 0, 255, true)?;
            let a = if has_alpha { parse_integer_range(p(3)?, 0, 255, true)? } else { 255 };
            Ok(Value::color(Color::from_ints(r, g, b, a)))
        }
        "hsl" | "hsla" => {
            let has_alpha = function == "hsla";
            let h = parse_integer_range(p(0)?, 0, 360, false)?;
            let s = parse_percentage(p(1)?)?;
            let l = parse_percentage(p(2)?)?;
            let a = if has_alpha { parse_percentage(p(3)?)? } else { 100 };
            Ok(Value::color(hsl::to_rgb(h as f32, s as f32, l as f32, a as f32 / 100.0)))
        }
        "lighten" => parse_hsl_increase_decrease(2, true, &params, value, resolver),
        "darken" => parse_hsl_increase_decrease(2, false, &params, value, resolver),
        "saturate" => parse_hsl_increase_decrease(1, true, &params, value, resolver),
        "desaturate" => parse_hsl_increase_decrease(1, false, &params, value, resolver),
        "fadein" => parse_hsl_increase_decrease(3, true, &params, value, resolver),
        "fadeout" => parse_hsl_increase_decrease(3, false, &params, value, resolver),
        "fade" => {
            let amount = parse_percentage(p(1)?)?;
            let (derived, lazy) = derived_lazy_options(params.get(2));
            let f = ColorFunction::Fade { amount: amount as f32 };
            if lazy {
                return Ok(new_lazy_color_function(&params[0], f));
            }
            parse_function_base_color(&params[0], f, derived, resolver)
        }
        "spin" => {
            let amount = parse_integer(p(1)?)?;
            let (derived, lazy) = derived_lazy_options(params.get(2));
            let f = ColorFunction::HslIncreaseDecrease { hsl_index: 0, increase: true, amount: amount as f32, relative: false, auto_inverse: false };
            if lazy {
                return Ok(new_lazy_color_function(&params[0], f));
            }
            parse_function_base_color(&params[0], f, derived, resolver)
        }
        "changeHue" | "changeSaturation" | "changeLightness" | "changeAlpha" => {
            let hsl_index = match function {
                "changeHue" => 0,
                "changeSaturation" => 1,
                "changeLightness" => 2,
                _ => 3,
            };
            let v = if hsl_index == 0 { parse_integer(p(1)?)? } else { parse_percentage(p(1)?)? };
            let (derived, lazy) = derived_lazy_options(params.get(2));
            let f = ColorFunction::HslChange { hsl_index, value: v as f32 };
            if lazy {
                return Ok(new_lazy_color_function(&params[0], f));
            }
            parse_function_base_color(&params[0], f, derived, resolver)
        }
        "mix" => parse_color_mix(None, &params, value, resolver),
        "tint" => parse_color_mix(Some("#fff"), &params, value, resolver),
        "shade" => parse_color_mix(Some("#000"), &params, value, resolver),
        "contrast" => {
            let threshold = if params.len() > 3 { parse_percentage(&params[3])? } else { 43 };
            let color = parse_color_or_function(&resolver(p(0)?)?, resolver)?;
            let Value::Color(color) = color else { return Ok(Value::Null) };
            let dark_or_light = if color_functions::luma(color.color) * 100.0 < threshold as f32 { p(2)? } else { p(1)? };
            parse_color_or_function(&resolver(dark_or_light)?, resolver)
        }
        "over" => {
            let fg = parse_color_or_function(&resolver(p(0)?)?, resolver)?;
            let Value::Color(fg) = fg else { return Ok(Value::Null) };
            if fg.color.a == 255 {
                return Ok(Value::Color(fg));
            }
            let fg2 = fg.color.with_alpha(255);
            let bg = parse_color_or_function(&resolver(p(1)?)?, resolver)?;
            let Value::Color(bg) = bg else { return Ok(Value::color(fg2)) };
            let weight = fg.color.a as f32 / 255.0;
            Ok(Value::color(color_functions::mix(fg2, bg.color, weight)))
        }
        _ => Err(format!("unknown color function '{}'", value)),
    }
}

fn expect_color(v: Value) -> ParseResult<Color> {
    match v {
        Value::Color(c) => Ok(c.color),
        _ => Err("color expected".to_string()),
    }
}

fn derived_lazy_options(options: Option<&String>) -> (bool, bool) {
    match options {
        Some(o) => (has_option(o, "derived"), has_option(o, "lazy")),
        None => (false, false),
    }
}

fn parse_hsl_increase_decrease(hsl_index: usize, increase: bool, params: &[String], value: &str, resolver: Resolver<'_>) -> ParseResult<Value> {
    let color_str = &params[0];
    let amount = parse_percentage(params.get(1).ok_or_else(|| missing_params(value))?)?;
    let mut relative = false;
    let mut auto_inverse = false;
    let mut derived = false;
    let mut lazy = false;
    if let Some(options) = params.get(2) {
        relative = has_option(options, "relative");
        auto_inverse = has_option(options, "autoInverse");
        derived = has_option(options, "derived");
        lazy = has_option(options, "lazy");
        if derived && !has_option(options, "noAutoInverse") {
            auto_inverse = true;
        }
    }
    let f = ColorFunction::HslIncreaseDecrease { hsl_index, increase, amount: amount as f32, relative, auto_inverse };
    if lazy {
        return Ok(new_lazy_color_function(color_str, f));
    }
    parse_function_base_color(color_str, f, derived, resolver)
}

fn parse_color_mix(color1_str: Option<&str>, params: &[String], value: &str, resolver: Resolver<'_>) -> ParseResult<Value> {
    let mut i = 0;
    let color1_str = match color1_str {
        Some(c) => c.to_string(),
        None => {
            i += 1;
            params.first().ok_or_else(|| missing_params(value))?.clone()
        }
    };
    let color2_str = params.get(i).ok_or_else(|| missing_params(value))?.clone();
    i += 1;
    let mut weight = 50;
    let mut derived = false;
    let mut lazy = false;
    let mut method = color_functions::RGB;

    if let Some(w) = params.get(i) {
        if w.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            weight = parse_percentage(w)?;
            i += 1;
        }
    }
    if let Some(options) = params.get(i) {
        if has_option(options, "rgb") {
            method = color_functions::RGB;
        } else if has_option(options, "lrgb") {
            method = color_functions::LRGB;
        } else if has_option(options, "oklab") {
            method = color_functions::OKLAB;
        }
        derived = has_option(options, "derived");
        lazy = has_option(options, "lazy");
    }

    let color1 = parse_color_or_function(&resolver(&color1_str)?, resolver)?;
    let Value::Color(color1) = color1 else { return Ok(Value::Null) };

    let f = ColorFunction::Mix2 { color1: color1.color, weight: weight as f32, method };
    if lazy {
        return Ok(new_lazy_color_function(&color2_str, f));
    }
    parse_function_base_color(&color2_str, f, derived, resolver)
}

fn parse_function_base_color(color_str: &str, function: ColorFunction, derived: bool, resolver: Resolver<'_>) -> ParseResult<Value> {
    let resolved = resolver(color_str)?;
    let base = parse_color_or_function(&resolved, resolver)?;
    let Value::Color(base) = base else {
        if base.is_null() {
            return Ok(Value::Null);
        }
        return Err(format!("invalid color '{}'", color_str));
    };

    let new_color = color_functions::apply_functions(base.color, std::slice::from_ref(&function));

    if derived {
        let functions = match &base.functions {
            // if the base color is also derived, join the color functions
            // (but only if base color function is specified directly in this function)
            Some(bf) if resolved == color_str.trim() => {
                let mut f: Vec<ColorFunction> = bf.to_vec();
                f.push(function);
                f
            }
            _ => vec![function],
        };
        return Ok(Value::Color(UIColor::derived(new_color, functions)));
    }
    Ok(Value::color(new_color))
}

fn new_lazy_color_function(ui_key: &str, function: ColorFunction) -> Value {
    Value::Lazy(Rc::new(LazyValue::ColorFunction { ui_key: ui_key.to_string(), function }))
}

fn get_system_color(name: &str) -> Option<Color> {
    if !crate::laf::has_system_color_getter() {
        return None;
    }
    let cached = SYSTEM_COLOR_CACHE.with(|c| c.borrow().as_ref().and_then(|m| m.get(name).cloned()));
    if let Some(c) = cached {
        return c;
    }
    let color = crate::laf::system_color(name);
    SYSTEM_COLOR_CACHE.with(|c| {
        if let Some(m) = c.borrow_mut().as_mut() {
            m.insert(name.to_string(), color);
        }
    });
    color
}

/// Parses font syntax:
/// `[normal] [bold|+bold|-bold] [italic|+italic|-italic] [<size>|+<incr>|-<decr>|<percent>%] [family[, family]] [$baseFontKey]`
pub fn parse_font(value: &str) -> ParseResult<Value> {
    let mut style = -1;
    let mut style_change = 0;
    let mut absolute_size = 0;
    let mut relative_size = 0;
    let mut scale_size = 0.0f32;
    let mut families: Option<Vec<String>> = None;
    let mut base_font_key: Option<String> = None;

    let invalid = |msg: String| format!("invalid font '{}' ({})", value, msg);

    for param in tokenize_font(value) {
        match param.as_str() {
            "normal" => style = 0,
            "bold" => {
                if style == -1 {
                    style = 0;
                }
                style |= crate::util::font::Font::BOLD;
            }
            "italic" => {
                if style == -1 {
                    style = 0;
                }
                style |= crate::util::font::Font::ITALIC;
            }
            "+bold" => style_change |= crate::util::font::Font::BOLD,
            "-bold" => style_change |= crate::util::font::Font::BOLD << 16,
            "+italic" => style_change |= crate::util::font::Font::ITALIC,
            "-italic" => style_change |= crate::util::font::Font::ITALIC << 16,
            _ => {
                let first = param.chars().next().unwrap_or(' ');
                if first.is_ascii_digit() || first == '+' || first == '-' {
                    if absolute_size != 0 || relative_size != 0 || scale_size != 0.0 {
                        return Err(format!("size specified more than once in '{}'", value));
                    }
                    if first == '+' || first == '-' {
                        relative_size = parse_integer(&param).map_err(invalid)?;
                    } else if let Some(p) = param.strip_suffix('%') {
                        scale_size = parse_integer(p).map_err(invalid)? as f32 / 100.0;
                    } else {
                        absolute_size = parse_integer(&param).map_err(invalid)?;
                    }
                } else if first == '$' {
                    if base_font_key.is_some() {
                        return Err(format!("baseFontKey specified more than once in '{}'", value));
                    }
                    base_font_key = Some(param[1..].to_string());
                } else {
                    families.get_or_insert_with(Vec::new).push(param.clone());
                }
            }
        }
    }

    if style != -1 && style_change != 0 {
        return Err(format!(
            "invalid font '{}': can not mix absolute style (e.g. 'bold') with derived style (e.g. '+italic')",
            value
        ));
    }
    if style_change != 0 {
        let b = crate::util::font::Font::BOLD;
        let i = crate::util::font::Font::ITALIC;
        if (style_change & b) != 0 && (style_change & (b << 16)) != 0 {
            return Err(format!("invalid font '{}': can not use '+bold' and '-bold'", value));
        }
        if (style_change & i) != 0 && (style_change & (i << 16)) != 0 {
            return Err(format!("invalid font '{}': can not use '+italic' and '-italic'", value));
        }
    }

    Ok(Value::Active(Rc::new(ActiveValue::Font(ActiveFont {
        base_font_key,
        families,
        style,
        style_change,
        absolute_size,
        relative_size,
        scale_size,
    }))))
}

/// Tokenizes like `java.io.StreamTokenizer` configured in `parseFont()`:
/// whitespace and `,` separate words; `"` and `'` quote strings.
fn tokenize_font(value: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = value.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c <= ' ' || c == ',' {
            i += 1;
            continue;
        }
        if c == '"' || c == '\'' {
            let q = c;
            i += 1;
            let mut s = String::new();
            while i < chars.len() && chars[i] != q && chars[i] != '\n' && chars[i] != '\r' {
                s.push(chars[i]);
                i += 1;
            }
            i += 1;
            tokens.push(s);
            continue;
        }
        let mut s = String::new();
        while i < chars.len() {
            let c = chars[i];
            if c <= ' ' || c == ',' || c == '"' || c == '\'' {
                break;
            }
            s.push(c);
            i += 1;
        }
        tokens.push(s);
    }
    tokens
}

pub fn parse_percentage(value: &str) -> ParseResult<i32> {
    let v = value.strip_suffix('%').ok_or_else(|| format!("invalid percentage '{}'", value))?;
    let val: i32 = v.parse().map_err(|_| format!("invalid percentage '{}'", value))?;
    if !(0..=100).contains(&val) {
        return Err(format!("percentage out of range (0-100%) '{}'", value));
    }
    Ok(val)
}

fn parse_boolean(value: &str) -> ParseResult<bool> {
    match value {
        "false" => Ok(false),
        "true" => Ok(true),
        _ => Err(format!("invalid boolean '{}'", value)),
    }
}

fn parse_character(value: &str) -> ParseResult<char> {
    let mut it = value.chars();
    match (it.next(), it.next()) {
        (Some(c), None) => Ok(c),
        _ => Err(format!("invalid character '{}'", value)),
    }
}

fn parse_integer_range(value: &str, min: i32, max: i32, allow_percentage: bool) -> ParseResult<i32> {
    if allow_percentage && value.ends_with('%') {
        let percent = parse_percentage(value)?;
        return Ok((max * percent) / 100);
    }
    let i = parse_integer(value)?;
    if i < min || i > max {
        return Err(format!("integer '{}' out of range ({}-{})", value, min, max));
    }
    Ok(i)
}

/// Parses an integer like `Integer.parseInt` (allows leading `+`/`-`).
pub fn parse_integer(value: &str) -> ParseResult<i32> {
    value.parse::<i32>().map_err(|_| format!("invalid integer '{}'", value))
}

fn parse_integer_or_float(value: &str) -> ParseResult<Value> {
    if let Ok(i) = value.parse::<i32>() {
        return Ok(Value::Int(i));
    }
    parse_java_float(value).map(Value::Float).ok_or_else(|| format!("invalid integer or float '{}'", value))
}

/// Parses a float like `Float.parseFloat`.
pub fn parse_float(value: &str) -> ParseResult<f32> {
    parse_java_float(value).ok_or_else(|| format!("invalid float '{}'", value))
}

fn parse_java_float(value: &str) -> Option<f32> {
    let v = value.trim();
    let v = v.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(v);
    if v.is_empty() || v.eq_ignore_ascii_case("inf") || v.eq_ignore_ascii_case("infinity") || v.eq_ignore_ascii_case("nan") {
        return None;
    }
    v.parse::<f32>().ok()
}

fn parse_gray_filter(value: &str) -> ParseResult<Value> {
    let numbers = crate::util::string_utils::split(value, ',', true, false);
    let err = || format!("invalid gray filter '{}'", value);
    let n = |i: usize| -> ParseResult<i32> { numbers.get(i).ok_or_else(err)?.parse::<i32>().map_err(|_| err()) };
    let (b, c, a) = (n(0)?, n(1)?, n(2)?);
    Ok(Value::Lazy(Rc::new(LazyValue::GrayFilter(GrayFilter::new(b, c, a)))))
}

/// Splits function parameters, ignoring delimiters inside parentheses.
pub fn split_function_params(s: &str, delim: char) -> Vec<String> {
    let mut strs = Vec::new();
    let mut nest = 0;
    let mut start = 0;
    for (i, ch) in s.char_indices() {
        if ch == '(' {
            nest += 1;
        } else if ch == ')' {
            nest -= 1;
        } else if nest == 0 && ch == delim {
            strs.push(s[start..i].trim().to_string());
            start = i + ch.len_utf8();
        }
    }
    let last = s[start..].trim();
    if !last.is_empty() || !strs.is_empty() {
        strs.push(last.to_string());
    }
    strs
}

/// Checks whether `options` contains `option` as a whitespace separated word.
pub fn has_option(options: &str, option: &str) -> bool {
    let Some(index) = options.find(option) else { return false };
    let end = index + option.len();
    (index == 0 || options[..index].chars().last().is_some_and(char::is_whitespace))
        && (end == options.len() || options[end..].chars().next().is_some_and(char::is_whitespace))
}

fn missing_params(value: &str) -> String {
    format!("missing parameters in function '{}'", value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color(s: &str) -> Color {
        let identity = |v: &str| Ok(v.to_string());
        match parse_color_or_function(s, &identity).unwrap() {
            Value::Color(c) => c.color,
            v => panic!("not a color: {:?}", v),
        }
    }

    #[test]
    fn colors() {
        assert_eq!(parse_color_rgba("#f00").unwrap(), 0xffff0000);
        assert_eq!(parse_color_rgba("#f008").unwrap(), 0x88ff0000);
        assert_eq!(parse_color_rgba("#123456").unwrap(), 0xff123456);
        assert_eq!(parse_color_rgba("#12345678").unwrap(), 0x78123456);
        assert!(parse_color_rgba("#12").is_err());
        assert_eq!(color("rgb(255,0,0)"), Color::RED);
        assert_eq!(color("rgba(255,0,0,50%)"), Color::rgba(255, 0, 0, 127));
        assert_eq!(color("hsl(0,100%,50%)"), Color::RED);
        assert_eq!(color("darken(#fff,10%)"), Color::rgb(0xe6, 0xe6, 0xe6));
        assert_eq!(color("lighten(#000,10%)"), Color::rgb(0x1a, 0x1a, 0x1a));
        assert_eq!(color("mix(#fff,#000)"), Color::rgb(0x80, 0x80, 0x80));
        assert_eq!(color("tint(#000,50%)"), Color::rgb(0x80, 0x80, 0x80));
        assert_eq!(color("contrast(#fff,#111,#eee)"), Color::rgb(0x11, 0x11, 0x11));
        assert_eq!(color("contrast(#000,#111,#eee)"), Color::rgb(0xee, 0xee, 0xee));
        assert_eq!(color("over(#ff000080,#fff)"), Color::rgb(0xff, 0x7f, 0x7f));
        assert_eq!(color("fade(#f00,50%)"), Color::rgba(0xff, 0, 0, 128));
        assert_eq!(color("spin(#f00,120)"), Color::rgb(0, 0xff, 0));
    }

    #[test]
    fn values() {
        assert_eq!(parse_value("Button.arc", "6", None).unwrap(), Value::Int(6));
        assert_eq!(parse_value("x", "1.5", None).unwrap(), Value::Float(1.5));
        assert_eq!(parse_value("x", "\"abc\"", None).unwrap(), Value::str("abc"));
        assert_eq!(parse_value("Button.margin", "2,14,2,14", None).unwrap(), Value::Insets(Insets::new(2, 14, 2, 14)));
        assert_eq!(parse_value("Some.iconSize", "16,16", None).unwrap(), Value::Dimension(Dimension::new(16, 16)));
        assert_eq!(parse_value("Foo.focusWidth", "1.5", None).unwrap(), Value::Float(1.5));
        assert_eq!(parse_value("Foo.focusWidth", "2", None).unwrap(), Value::Int(2));
        assert!(matches!(parse_value("x", "{scaledInteger}5", None).unwrap(), Value::Active(_)));
        assert_eq!(parse_value("x", "if(true,1,2)", None).unwrap(), Value::Int(1));
        assert_eq!(parse_value("x", "if(0,1,2)", None).unwrap(), Value::Int(2));
    }

    #[test]
    fn fonts() {
        // absolute style + relative size is allowed; absolute + derived style is not (see TestUIDefaultsLoader.java)
        assert!(parse_font("+3 bold \"Segoe UI\", Arial $h1.font").is_ok());
        assert_eq!(
            parse_font("bold +italic").unwrap_err(),
            "invalid font 'bold +italic': can not mix absolute style (e.g. 'bold') with derived style (e.g. '+italic')"
        );
        assert_eq!(parse_font("+bold -bold").unwrap_err(), "invalid font '+bold -bold': can not use '+bold' and '-bold'");
        let v = parse_font("+3 \"Segoe UI\", Arial $h1.font").unwrap();
        match v {
            Value::Active(a) => match &*a {
                ActiveValue::Font(f) => {
                    assert_eq!(f.relative_size, 3);
                    assert_eq!(f.families.as_ref().unwrap(), &vec!["Segoe UI".to_string(), "Arial".to_string()]);
                    assert_eq!(f.base_font_key.as_deref(), Some("h1.font"));
                }
                _ => panic!(),
            },
            _ => panic!(),
        }
    }

    #[test]
    fn split_params() {
        assert_eq!(split_function_params("a, b(c,d), e", ','), vec!["a", "b(c,d)", "e"]);
        assert!(split_function_params("", ',').is_empty());
        assert!(has_option("derived lazy", "lazy"));
        assert!(!has_option("noAutoInverse", "autoInverse"));
    }
}
