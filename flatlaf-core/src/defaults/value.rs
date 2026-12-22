//! Values stored in UI defaults (Rust counterpart of the Java objects stored in `UIDefaults`).

use crate::icons::Icon;
use crate::ui::border::Border;
use crate::util::color::Color;
use crate::util::color_functions::{self, ColorFunction};
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets};
use crate::util::gray_filter::GrayFilter;
use std::any::Any;
use std::fmt;
use std::rc::Rc;

/// A color stored in UI defaults. May be a *derived color*
/// (port of `com.formdev.flatlaf.util.DerivedColor`), which remembers the color
/// functions that were used to compute it from a base color, so that UI delegates
/// can re-apply them to the actual (e.g. component specific) base color.
#[derive(Clone, PartialEq)]
pub struct UIColor {
    pub color: Color,
    pub functions: Option<Rc<[ColorFunction]>>,
}

impl UIColor {
    pub fn plain(color: Color) -> UIColor {
        UIColor { color, functions: None }
    }
    pub fn derived(color: Color, functions: Vec<ColorFunction>) -> UIColor {
        UIColor { color, functions: Some(functions.into()) }
    }
    pub fn is_derived(&self) -> bool {
        self.functions.is_some()
    }
    /// Applies the derived color functions to the given base color
    /// (port of `DerivedColor.derive()`).
    pub fn derive(&self, base: Color) -> Color {
        match &self.functions {
            Some(f) => color_functions::apply_functions(base, f),
            None => self.color,
        }
    }
}

impl fmt::Debug for UIColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.color)?;
        if let Some(funcs) = &self.functions {
            for func in funcs.iter() {
                write!(f, " {}", func)?;
            }
        }
        Ok(())
    }
}

/// Lazily evaluated font (port of `FlatLaf.ActiveFont`).
///
/// Derives a font from a base font (`defaultFont` or another font key).
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveFont {
    pub base_font_key: Option<String>,
    pub families: Option<Vec<String>>,
    /// new style, or `-1`
    pub style: i32,
    /// lower 16 bits are added, upper 16 bits are removed
    pub style_change: i32,
    pub absolute_size: i32,
    pub relative_size: i32,
    pub scale_size: f32,
}

impl ActiveFont {
    pub fn base() -> ActiveFont {
        ActiveFont { base_font_key: None, families: None, style: -1, style_change: 0, absolute_size: 0, relative_size: 0, scale_size: 0.0 }
    }
}

/// Parameters for instantiating a class specified in properties files
/// (e.g. `com.formdev.flatlaf.icons.FlatCheckBoxIcon` or `FlatLineBorder(1,1,1,1,#f00)`).
#[derive(Clone, Debug, PartialEq)]
pub struct InstanceParams {
    pub class_name: String,
    /// Raw parameter strings.
    pub params: Vec<String>,
    /// Parameters resolved through variables/properties (`$key`, `@var`).
    pub resolved: Vec<Option<String>>,
}

impl InstanceParams {
    pub fn len(&self) -> usize {
        self.params.len()
    }
    pub fn is_empty(&self) -> bool {
        self.params.is_empty()
    }
    pub fn string(&self, i: usize) -> Option<&str> {
        self.params.get(i).map(|s| s.as_str())
    }
    pub fn int(&self, i: usize) -> Option<i32> {
        self.params.get(i)?.trim().parse().ok()
    }
    pub fn float(&self, i: usize) -> Option<f32> {
        self.params.get(i)?.trim().parse().ok()
    }
    pub fn boolean(&self, i: usize) -> Option<bool> {
        match self.params.get(i)?.as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        }
    }
    pub fn color(&self, i: usize) -> Option<Color> {
        let s = self.resolved.get(i)?.as_deref().unwrap_or(self.params.get(i)?);
        match crate::defaults::loader::parse_color_or_function_standalone(s) {
            Ok(Some(c)) => Some(c.color),
            _ => None,
        }
    }
}

/// A lazy value: created on first access and then replaces itself in the UI defaults
/// (port of `UIDefaults.LazyValue` usages in FlatLaf).
#[derive(Clone, Debug, PartialEq)]
pub enum LazyValue {
    /// `lazy(uiKey)` - gets value of another key; `?` prefix means optional.
    UIKey(String),
    /// Lazy color function applied to color of `ui_key`.
    ColorFunction { ui_key: String, function: ColorFunction },
    /// Instance of a registered class (border, icon, ...).
    Instance(InstanceParams),
    /// `empty(top,left,bottom,right)` or insets-only border.
    EmptyBorder(Insets),
    /// `line(...)` or insets with line color.
    LineBorder { insets: Insets, color: Option<Color>, thickness: f32, arc: i32 },
    /// `matte(top,left,bottom,right,color)`
    MatteBorder { insets: Insets, color: Color },
    /// Compound border; first is outermost.
    CompoundBorder(Vec<LazyValue>),
    /// Class reference.
    Class(String),
    /// Gray filter.
    GrayFilter(GrayFilter),
}

/// An active value: computed on every access (port of `UIDefaults.ActiveValue`).
#[derive(Clone, Debug, PartialEq)]
pub enum ActiveValue {
    Font(ActiveFont),
    ScaledInt(i32),
    ScaledFloat(f32),
    ScaledInsets(Insets),
    ScaledDimension(Dimension),
    /// `laf.scaleFactor`
    UserScaleFactor,
    Fn(ActiveFn),
}

/// Function that computes an [`ActiveValue`].
#[derive(Clone)]
pub struct ActiveFn(pub Rc<dyn Fn() -> Value>);

impl std::fmt::Debug for ActiveFn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ActiveFn")
    }
}
impl PartialEq for ActiveFn {
    fn eq(&self, other: &ActiveFn) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// A value in UI defaults.
#[derive(Clone, Default)]
pub enum Value {
    #[default]
    Null,
    Bool(bool),
    Char(char),
    Int(i32),
    Float(f32),
    Str(Rc<str>),
    Color(UIColor),
    Insets(Insets),
    Dimension(Dimension),
    Font(Font),
    Border(Rc<dyn Border>),
    Icon(Rc<dyn Icon>),
    GrayFilter(GrayFilter),
    /// Class name (resolved `{class}` value).
    Class(Rc<str>),
    /// List of strings (e.g. `AuditoryCues.cueList` or input maps).
    List(Rc<Vec<Value>>),
    /// String to string map (e.g. `FlatLaf.internal.variables`).
    StrMap(Rc<indexmap::IndexMap<String, String>>),
    Lazy(Rc<LazyValue>),
    Active(Rc<ActiveValue>),
    /// Arbitrary object (e.g. instances created by registered factories that are not borders or icons).
    Object(Rc<dyn Any>),
}

impl Value {
    /// A value that is computed on every access.
    pub fn active(f: impl Fn() -> Value + 'static) -> Value {
        Value::Active(Rc::new(ActiveValue::Fn(ActiveFn(Rc::new(f)))))
    }
    pub fn str(s: &str) -> Value {
        Value::Str(Rc::from(s))
    }
    pub fn color(c: Color) -> Value {
        Value::Color(UIColor::plain(c))
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            Value::Str(s) if &**s == "true" => Some(true),
            Value::Str(s) if &**s == "false" => Some(false),
            _ => None,
        }
    }
    pub fn as_int(&self) -> Option<i32> {
        match self {
            Value::Int(i) => Some(*i),
            Value::Float(f) => Some(*f as i32),
            Value::Str(s) => s.parse().ok(),
            _ => None,
        }
    }
    pub fn as_float(&self) -> Option<f32> {
        match self {
            Value::Float(f) => Some(*f),
            Value::Int(i) => Some(*i as f32),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            Value::Class(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_char(&self) -> Option<char> {
        match self {
            Value::Char(c) => Some(*c),
            _ => None,
        }
    }
    pub fn as_color(&self) -> Option<Color> {
        match self {
            Value::Color(c) => Some(c.color),
            _ => None,
        }
    }
    pub fn as_ui_color(&self) -> Option<&UIColor> {
        match self {
            Value::Color(c) => Some(c),
            _ => None,
        }
    }
    pub fn as_insets(&self) -> Option<Insets> {
        match self {
            Value::Insets(i) => Some(*i),
            _ => None,
        }
    }
    pub fn as_dimension(&self) -> Option<Dimension> {
        match self {
            Value::Dimension(d) => Some(*d),
            _ => None,
        }
    }
    pub fn as_font(&self) -> Option<&Font> {
        match self {
            Value::Font(f) => Some(f),
            _ => None,
        }
    }
    pub fn as_border(&self) -> Option<Rc<dyn Border>> {
        match self {
            Value::Border(b) => Some(b.clone()),
            _ => None,
        }
    }
    pub fn as_icon(&self) -> Option<Rc<dyn Icon>> {
        match self {
            Value::Icon(i) => Some(i.clone()),
            _ => None,
        }
    }
    pub fn as_object<T: 'static>(&self) -> Option<&T> {
        match self {
            Value::Object(o) => o.downcast_ref(),
            _ => None,
        }
    }

    /// Short type name (for diagnostics and dumps).
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "boolean",
            Value::Char(_) => "char",
            Value::Int(_) => "int",
            Value::Float(_) => "float",
            Value::Str(_) => "String",
            Value::Color(c) if c.is_derived() => "DerivedColor",
            Value::Color(_) => "Color",
            Value::Insets(_) => "Insets",
            Value::Dimension(_) => "Dimension",
            Value::Font(_) => "Font",
            Value::Border(_) => "Border",
            Value::Icon(_) => "Icon",
            Value::GrayFilter(_) => "GrayFilter",
            Value::Class(_) => "Class",
            Value::List(_) => "List",
            Value::StrMap(_) => "Map",
            Value::Lazy(_) => "LazyValue",
            Value::Active(_) => "ActiveValue",
            Value::Object(_) => "Object",
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Color(a), Value::Color(b)) => a == b,
            (Value::Insets(a), Value::Insets(b)) => a == b,
            (Value::Dimension(a), Value::Dimension(b)) => a == b,
            (Value::Font(a), Value::Font(b)) => a == b,
            (Value::Border(a), Value::Border(b)) => Rc::ptr_eq(a, b),
            (Value::Icon(a), Value::Icon(b)) => Rc::ptr_eq(a, b),
            (Value::GrayFilter(a), Value::GrayFilter(b)) => a == b,
            (Value::Class(a), Value::Class(b)) => a == b,
            (Value::List(a), Value::List(b)) => a == b,
            (Value::StrMap(a), Value::StrMap(b)) => a == b,
            (Value::Lazy(a), Value::Lazy(b)) => a == b,
            (Value::Active(a), Value::Active(b)) => a == b,
            (Value::Object(a), Value::Object(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => write!(f, "null"),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Char(c) => write!(f, "{}", c),
            Value::Int(i) => write!(f, "{}", i),
            Value::Float(v) => write!(f, "{:?}", v),
            Value::Str(s) => write!(f, "{}", s),
            Value::Color(c) => write!(f, "{:?}", c),
            Value::Insets(i) => write!(f, "{}", i),
            Value::Dimension(d) => write!(f, "{}", d),
            Value::Font(font) => write!(f, "{:?}", font),
            Value::Border(b) => write!(f, "{:?}", b),
            Value::Icon(i) => write!(f, "{:?}", i),
            Value::GrayFilter(g) => write!(f, "{:?}", g),
            Value::Class(c) => write!(f, "class {}", c),
            Value::List(l) => write!(f, "{:?}", l),
            Value::StrMap(m) => write!(f, "{:?}", m),
            Value::Lazy(l) => write!(f, "[lazy] {:?}", l),
            Value::Active(a) => write!(f, "[active] {:?}", a),
            Value::Object(_) => write!(f, "[object]"),
        }
    }
}

impl From<bool> for Value {
    fn from(v: bool) -> Value {
        Value::Bool(v)
    }
}
impl From<i32> for Value {
    fn from(v: i32) -> Value {
        Value::Int(v)
    }
}
impl From<f32> for Value {
    fn from(v: f32) -> Value {
        Value::Float(v)
    }
}
impl From<&str> for Value {
    fn from(v: &str) -> Value {
        Value::str(v)
    }
}
impl From<String> for Value {
    fn from(v: String) -> Value {
        Value::Str(Rc::from(v.as_str()))
    }
}
impl From<Color> for Value {
    fn from(v: Color) -> Value {
        Value::color(v)
    }
}
impl From<Insets> for Value {
    fn from(v: Insets) -> Value {
        Value::Insets(v)
    }
}
impl From<Dimension> for Value {
    fn from(v: Dimension) -> Value {
        Value::Dimension(v)
    }
}
impl From<Font> for Value {
    fn from(v: Font) -> Value {
        Value::Font(v)
    }
}
impl From<Rc<dyn Border>> for Value {
    fn from(v: Rc<dyn Border>) -> Value {
        Value::Border(v)
    }
}
impl From<Rc<dyn Icon>> for Value {
    fn from(v: Rc<dyn Icon>) -> Value {
        Value::Icon(v)
    }
}
impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Value {
        v.map(Into::into).unwrap_or(Value::Null)
    }
}
