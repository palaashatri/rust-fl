//! Localized texts.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use flatlaf::defaults::properties::Properties;
use flatlaf::laf::resources::locale;

macro_rules! bundles {
    ($($name:literal)*) => {
        const BUNDLES: &[(&str, &str)] = &[$(($name, include_str!(concat!("../resources/messages_", $name, ".properties")))),*];
    };
}
bundles! { "ar" "de" "es" "fi" "fr" "hu" "in" "it" "ja" "ko" "nl" "pl" "pt" "pt_BR" "ru" "tr" "uk" "zh_CN" "zh_TW" }
const DEFAULT: &str = include_str!("../resources/messages.properties");

/// Texts of a locale. Texts of the language and English texts are used if the bundle does not have a text.
fn bundle(locale: &str) -> Properties {
    let locale = if locale.starts_with("id") { "in" } else { locale };
    let language = locale.split('_').next().unwrap_or_default();
    let mut result = Properties::parse(DEFAULT);
    let names = if language == locale { vec![locale] } else { vec![language, locale] };
    for (_, text) in names.iter().filter_map(|n| BUNDLES.iter().find(|b| b.0 == *n)) {
        for (k, v) in Properties::parse(text).iter() {
            result.insert(k.clone(), v.clone());
        }
    }
    result
}

/// A text for the current locale, or an empty string.
pub(crate) fn message(key: &str) -> String {
    thread_local! {
        static CACHE: RefCell<HashMap<String, Rc<Properties>>> = RefCell::default();
    }
    let locale = locale();
    let bundle = CACHE.with(|c| c.borrow_mut().entry(locale.clone()).or_insert_with(|| Rc::new(bundle(&locale))).clone());
    bundle.get(key).unwrap_or_default().to_string()
}

/// A text with a parameter.
pub(crate) fn message_with(key: &str, parameter: &str) -> String {
    message(key).replace("{0}", parameter)
}
