//! Contexts and registries for comparators, converters and groupers.

use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::util::number_format::value_to_f64;
use flatlaf::Value;

/// Selects one of several comparators, converters or groupers for the same type
/// (`ComparatorContext`, `ConverterContext` and `GrouperContext`). Contexts are equal if they have
/// the same name.
#[derive(Clone, Debug, Default)]
pub struct Context {
    name: Rc<str>,
    user_object: Value,
}

impl Context {
    pub fn new(name: &str) -> Context {
        Context { name: name.into(), user_object: Value::Null }
    }
    /// Creates a context with an additional object, e.g. a format.
    pub fn with_user_object(name: &str, user_object: impl Into<Value>) -> Context {
        Context { name: name.into(), user_object: user_object.into() }
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn user_object(&self) -> &Value {
        &self.user_object
    }
    /// Whether the context is for lists; its name ends with `[]`.
    pub fn is_array(&self) -> bool {
        self.name.ends_with("[]")
    }
    /// Context for the elements of a list.
    pub fn element(&self) -> Context {
        Context { name: self.name.strip_suffix("[]").unwrap_or(&self.name).into(), user_object: self.user_object.clone() }
    }
    /// Context for lists whose elements use this context.
    pub fn array(&self) -> Context {
        Context { name: format!("{}[]", self.name).into(), user_object: self.user_object.clone() }
    }
}

impl From<&str> for Context {
    fn from(name: &str) -> Context {
        Context::new(name)
    }
}
impl PartialEq for Context {
    fn eq(&self, other: &Context) -> bool {
        self.name == other.name
    }
}
impl Eq for Context {}

/// Type key for all kinds of numbers.
pub struct AnyNumber;
/// Type key for everything.
pub struct AnyValue;

/// Type of a [`Value`], or of the object in a [`Value::Object`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TypeKey(TypeId);

impl TypeKey {
    /// The key for a Rust type: `String` for texts, `i32` and `f32` for the numbers in a `Value`,
    /// `Vec<Value>` for lists, or the type of an object.
    pub fn of<T: 'static>() -> TypeKey {
        TypeKey(TypeId::of::<T>())
    }
    pub fn of_value(v: &Value) -> TypeKey {
        match v {
            Value::Bool(_) => TypeKey::of::<bool>(),
            Value::Char(_) => TypeKey::of::<char>(),
            Value::Int(_) => TypeKey::of::<i32>(),
            Value::Float(_) => TypeKey::of::<f32>(),
            Value::Str(_) | Value::Class(_) => TypeKey::of::<String>(),
            Value::Color(_) => TypeKey::of::<flatlaf::Color>(),
            Value::Insets(_) => TypeKey::of::<flatlaf::Insets>(),
            Value::Dimension(_) => TypeKey::of::<flatlaf::Dimension>(),
            Value::Font(_) => TypeKey::of::<flatlaf::Font>(),
            Value::List(_) => TypeKey::of::<Vec<Value>>(),
            Value::Object(o) => {
                let o: &dyn Any = &**o;
                TypeKey(o.type_id())
            }
            _ => TypeKey::of::<AnyValue>(),
        }
    }
    pub fn is_number(self) -> bool {
        [
            TypeKey::of::<i32>(),
            TypeKey::of::<f32>(),
            TypeKey::of::<f64>(),
            TypeKey::of::<i64>(),
            TypeKey::of::<u64>(),
            TypeKey::of::<u32>(),
            TypeKey::of::<i16>(),
            TypeKey::of::<u16>(),
            TypeKey::of::<i8>(),
            TypeKey::of::<u8>(),
            TypeKey::of::<usize>(),
            TypeKey::of::<isize>(),
            TypeKey::of::<bigdecimal::BigDecimal>(),
        ]
        .contains(&self)
    }
    /// The type itself and the more general ones.
    fn supertypes(self) -> impl Iterator<Item = TypeKey> {
        let any = TypeKey::of::<AnyValue>();
        [Some(self), self.is_number().then(TypeKey::of::<AnyNumber>), (self != any).then_some(any)].into_iter().flatten()
    }
}

/// Change of a registry (`RegistrationEvent`).
#[derive(Clone, Debug, PartialEq)]
pub enum RegistrationEvent {
    Added(TypeKey, Context),
    Removed(TypeKey, Context),
    Cleared,
}
type RegistrationListener = Rc<dyn Fn(&RegistrationEvent)>;

struct Entry<T> {
    key: TypeKey,
    context: Context,
    object: T,
}

/// Objects that are registered for types and contexts (`CacheMap`).
pub struct Registry<T> {
    entries: RefCell<Vec<Entry<T>>>,
    listeners: RefCell<Vec<RegistrationListener>>,
    initialized: Cell<bool>,
}

impl<T> Default for Registry<T> {
    fn default() -> Registry<T> {
        Registry { entries: RefCell::default(), listeners: RefCell::default(), initialized: Cell::new(false) }
    }
}

impl<T: Clone> Registry<T> {
    /// Returns `true` for the first call.
    pub(crate) fn begin_init(&self) -> bool {
        !self.initialized.replace(true)
    }
    fn fire(&self, e: RegistrationEvent) {
        let l = self.listeners.borrow().clone();
        l.iter().for_each(|f| f(&e));
    }
    pub fn on_change(&self, f: impl Fn(&RegistrationEvent) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(f));
    }
    /// Registers an object and replaces the one with same type and context.
    pub fn register(&self, key: TypeKey, object: T, context: impl Into<Context>) {
        let context = context.into();
        {
            let mut e = self.entries.borrow_mut();
            e.retain(|e| e.key != key || e.context != context);
            e.push(Entry { key, context: context.clone(), object });
        }
        self.fire(RegistrationEvent::Added(key, context));
    }
    pub fn unregister(&self, key: TypeKey, context: impl Into<Context>) {
        let context = context.into();
        let n = self.entries.borrow().len();
        self.entries.borrow_mut().retain(|e| e.key != key || e.context != context);
        if self.entries.borrow().len() < n {
            self.fire(RegistrationEvent::Removed(key, context));
        }
    }
    /// Removes the objects for all contexts of a type.
    pub fn unregister_all(&self, key: TypeKey) {
        for c in self.contexts(key) {
            self.unregister(key, c);
        }
    }
    pub fn clear(&self) {
        self.entries.borrow_mut().clear();
        self.fire(RegistrationEvent::Cleared);
    }
    /// The object that is registered for exactly this type and context.
    pub fn registered(&self, key: TypeKey, context: &Context) -> Option<T> {
        self.entries.borrow().iter().find(|e| e.key == key && e.context == *context).map(|e| e.object.clone())
    }
    /// The best object for a type: for the context or the default context, and then for more general types.
    pub fn get(&self, key: TypeKey, context: &Context) -> Option<T> {
        let default = Context::default();
        let find = |c: &Context| key.supertypes().find_map(|k| self.registered(k, c));
        find(context).or_else(|| find(&default))
    }
    /// Contexts for which objects are registered for a type.
    pub fn contexts(&self, key: TypeKey) -> Vec<Context> {
        self.entries.borrow().iter().filter(|e| e.key == key).map(|e| e.context.clone()).collect()
    }
    pub fn values(&self) -> Vec<T> {
        self.entries.borrow().iter().map(|e| e.object.clone()).collect()
    }
}

/// The date and time in a value; also of objects that contain a `NaiveDate` or a
/// [`DateTime`](flatlaf::swing::spinner::DateTime), or the milliseconds since 1970 as `i64`.
pub fn value_to_date(v: &Value) -> Option<chrono::NaiveDateTime> {
    use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime};
    if let Some(d) = v.as_object::<NaiveDateTime>() {
        return Some(*d);
    }
    if let Some(d) = v.as_object::<NaiveDate>() {
        return Some(d.and_time(NaiveTime::MIN));
    }
    if let Some(d) = v.as_object::<flatlaf::swing::spinner::DateTime>() {
        return Some(DateTime::from_timestamp(d.to_unix(), 0)?.naive_utc());
    }
    Some(DateTime::from_timestamp_millis(*v.as_object::<i64>()?)?.naive_utc())
}
/// Creates a value with a date and time.
pub fn date_value(d: chrono::NaiveDateTime) -> Value {
    Value::Object(Rc::new(d))
}
/// Creates a value with a number of double precision.
pub fn double_value(d: f64) -> Value {
    Value::Object(Rc::new(d))
}
pub(crate) fn int_of(v: &Value) -> Option<i32> {
    value_to_f64(v).map(|v| v as i32)
}
