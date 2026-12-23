//! FlatLaf look and feel (port of `com.formdev.flatlaf.FlatLaf` and the theme classes).

pub mod action_maps;
pub mod addons;
pub mod client_properties;
pub mod icon_colors;
pub mod input_maps;
mod input_maps_data;
pub mod intellij_theme;
mod linux_font_policy;
pub mod properties_laf;
pub mod resources;
pub mod system_properties;
pub mod themes;

pub use intellij_theme::IntelliJTheme;
pub use properties_laf::FlatPropertiesLaf;
pub use themes::*;

use crate::swing::window;
use crate::defaults::loader::{self, LoadRequest};
use crate::defaults::properties::Properties;
use crate::defaults::ui_manager::{self, LookAndFeelInfo};
use crate::defaults::value::{ActiveFont, ActiveValue, Value};
use crate::defaults::UIDefaults;
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::{system_info, ui_scale};
use indexmap::IndexMap;
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::RwLock;

/// A look and feel (port of `javax.swing.LookAndFeel`).
pub trait LookAndFeel: Any {
    fn name(&self) -> String;
    fn id(&self) -> String {
        self.name()
    }
    fn description(&self) -> String {
        self.name()
    }
    /// Java class name of the look and feel (e.g. `com.formdev.flatlaf.FlatLightLaf`).
    fn class_name(&self) -> String;
    fn is_dark(&self) -> bool;
    fn is_native_look_and_feel(&self) -> bool {
        false
    }
    fn is_supported_look_and_feel(&self) -> bool {
        true
    }
    fn supports_window_decorations(&self) -> bool {
        false
    }
    fn initialize(&self) {}
    fn uninitialize(&self) {}
    /// Creates the UI defaults of this look and feel.
    fn get_defaults(&self) -> UIDefaults;
    /// Invoked after the defaults have been installed in the UI manager.
    fn after_defaults_installed(&self) {}
    fn as_any(&self) -> &dyn Any;
}

/// Internal kind of a FlatLaf theme.
#[derive(Clone)]
pub(crate) enum ThemeSource {
    /// Core theme with properties files of the given classes.
    Core,
    /// IntelliJ `.theme.json` theme.
    IntelliJ(Rc<IntelliJTheme>),
    /// Properties based theme (`FlatPropertiesLaf`).
    Properties(Rc<Properties>),
}

/// The FlatLaf look and feel.
///
/// Instances are created with the theme constructors, e.g. [`FlatLightLaf::new()`],
/// [`FlatDarkLaf::new()`], [`IntelliJTheme::create_laf()`] or [`FlatPropertiesLaf::new()`].
pub struct FlatLaf {
    name: String,
    class_name: String,
    dark: bool,
    /// Simple class names whose properties are loaded (in order).
    laf_classes: Vec<String>,
    /// Properties of own look and feel classes (key is the simple class name).
    class_properties: Vec<(String, String)>,
    pub(crate) source: ThemeSource,
    extra_defaults: RefCell<Option<IndexMap<String, String>>>,
}

impl FlatLaf {
    pub(crate) fn new_core(name: &str, class_name: &str, dark: bool, laf_classes: &[&str]) -> FlatLaf {
        FlatLaf {
            name: name.to_string(),
            class_name: class_name.to_string(),
            dark,
            laf_classes: laf_classes.iter().map(|s| s.to_string()).collect(),
            class_properties: Vec::new(),
            source: ThemeSource::Core,
            extra_defaults: RefCell::new(None),
        }
    }

    pub(crate) fn new_with_source(name: &str, class_name: &str, dark: bool, laf_classes: Vec<String>, source: ThemeSource) -> FlatLaf {
        FlatLaf {
            name: name.to_string(),
            class_name: class_name.to_string(),
            dark,
            laf_classes,
            class_properties: Vec::new(),
            source,
            extra_defaults: RefCell::new(None),
        }
    }

    /// Creates an own theme that is based on `FlatLaf.properties` only
    /// (like a Java class that extends `FlatLaf`).
    ///
    /// `properties` is the text of the properties file of the theme.
    /// It has to define all colors that the core themes define.
    /// Use [`extend`](FlatLaf::extend) to create a theme that is based on another theme.
    pub fn custom(name: &str, class_name: &str, dark: bool, properties: &str) -> FlatLaf {
        FlatLaf::new_core("", "", dark, &["FlatLaf"]).extend(name, class_name, properties)
    }

    /// Creates an own theme that is based on this theme (like a Java class that extends e.g. `FlatLightLaf`).
    ///
    /// `properties` is the text of the properties file of the theme.
    ///
    /// ```
    /// use flatlaf::laf::{themes::FlatLightLaf, LookAndFeel};
    /// let laf = FlatLightLaf::new().extend("My Theme", "com.myapp.MyTheme", "Button.arc = 10");
    /// assert_eq!(laf.get_defaults().get_raw("Button.arc").and_then(|v| v.as_int()), Some(10));
    /// ```
    pub fn extend(mut self, name: &str, class_name: &str, properties: &str) -> FlatLaf {
        let simple_name = class_name.rsplit('.').next().unwrap_or(class_name).to_string();
        self.name = name.to_string();
        self.class_name = class_name.to_string();
        self.laf_classes.push(simple_name.clone());
        self.class_properties.push((simple_name, properties.to_string()));
        self
    }

    /// Classes (simple names) whose properties files are loaded.
    pub fn laf_classes_for_defaults_loading(&self) -> &[String] {
        &self.laf_classes
    }

    /// Returns the IntelliJ theme (if this is an IntelliJ theme look and feel).
    pub fn intellij_theme(&self) -> Option<&IntelliJTheme> {
        match &self.source {
            ThemeSource::IntelliJ(t) => Some(t),
            _ => None,
        }
    }

    /// Extra defaults (properties syntax) applied to this look and feel.
    pub fn extra_defaults(&self) -> Option<IndexMap<String, String>> {
        self.extra_defaults.borrow().clone()
    }

    /// Sets extra defaults (properties syntax) for this look and feel.
    pub fn set_extra_defaults(&self, extra: Option<IndexMap<String, String>>) {
        *self.extra_defaults.borrow_mut() = extra;
    }

    fn additional_defaults(&self) -> Option<Properties> {
        // FlatPropertiesLaf uses its properties as additional defaults
        if let ThemeSource::Properties(p) = &self.source {
            return Some((**p).clone());
        }
        let global = global_extra_defaults();
        let extra = self.extra_defaults.borrow();
        if global.is_none() && extra.is_none() {
            return None;
        }
        let mut p = Properties::new();
        if let Some(g) = global {
            for (k, v) in g {
                p.insert(k, v);
            }
        }
        if let Some(e) = extra.as_ref() {
            for (k, v) in e {
                p.insert(k.clone(), v.clone());
            }
        }
        Some(p)
    }

    fn apply_additional_properties(&self, properties: &mut Properties) {
        match &self.source {
            ThemeSource::IntelliJ(theme) => theme.apply_properties(properties),
            ThemeSource::Properties(_) => {}
            ThemeSource::Core => {}
        }
    }

    /// Sets this look and feel as the current one (like `FlatLaf.setup()`).
    pub fn setup(self) -> bool {
        setup(Rc::new(self))
    }

    /// Port of `FlatLaf.getDefaults()`.
    fn create_defaults(&self) -> UIDefaults {
        let mut defaults = UIDefaults::new();
        let dark = self.dark;

        // basic defaults (initClassDefaults, initSystemColorDefaults, initComponentDefaults)
        crate::defaults::basic_defaults::init_basic_defaults(&mut defaults);
        // focus accelerator key mask is ctrl+alt on macOS, alt on other platforms
        if system_info::is_macos() {
            defaults.put("Menu.shortcutKeys", Value::List(Rc::new(vec![Value::Int(2 | 8)])));
        }
        // Basic LaF borders that FlatLaf.properties does not replace
        defaults.put("List.noFocusBorder", Value::Border(Rc::new(crate::ui::border::EmptyBorder { insets: crate::util::geom::Insets::new(1, 1, 1, 1), ui_resource: true })));
        defaults.put("ToolTip.border", Value::Border(Rc::new(crate::ui::border::LineBorder::new(Color::BLACK, 1))));
        resources::init_basic_resource_bundle(&mut defaults);

        defaults.put("laf.dark", dark);

        // resource bundle for localized texts
        resources::init_resource_bundle(&mut defaults);

        // defaults used in UI delegates that are not set in BasicLookAndFeel
        let control = defaults.get_raw("control").cloned().unwrap_or(Value::Null);
        for &key in KEYS_CONTROL {
            defaults.put(key, control.clone());
        }
        let inactive = defaults.get_raw("textInactiveText").cloned().unwrap_or(Value::Null);
        for &key in KEYS_INACTIVE_TEXT {
            defaults.put(key, inactive.clone());
        }
        let text = defaults.get_raw("textText").cloned().unwrap_or(Value::Null);
        for key in ["DesktopIcon.foreground", "RootPane.foreground"] {
            defaults.put(key, text.clone());
        }

        init_fonts(&mut defaults);
        init_icon_colors(&mut defaults, dark);
        input_maps::init_input_maps(&mut defaults);

        // load defaults from properties
        let hook = |p: &mut Properties| self.apply_additional_properties(p);
        let req = LoadRequest {
            laf_classes: &self.laf_classes,
            class_properties: &self.class_properties,
            dark,
            intellij_themes_hook: Some(&hook),
            additional_defaults: self.additional_defaults(),
        };
        loader::load_defaults_from_properties(&req, &mut defaults);

        // setup default font after loading defaults from properties
        init_default_font(&mut defaults);

        // allow addons modifying UI defaults
        for addon in addons::addons() {
            addon.after_defaults_loading(self, &mut defaults);
        }

        // add user scale factor to allow layout managers to use it
        defaults.put("laf.scaleFactor", Value::Active(Rc::new(ActiveValue::UserScaleFactor)));

        defaults
    }
}

/// Keys used in UI delegates that are not set in `BasicLookAndFeel`; default is `control`.
const KEYS_CONTROL: &[&str] = &[
    "Button.disabledBackground",
    "EditorPane.disabledBackground",
    "EditorPane.inactiveBackground",
    "FormattedTextField.disabledBackground",
    "PasswordField.disabledBackground",
    "RootPane.background",
    "Spinner.disabledBackground",
    "TextArea.disabledBackground",
    "TextArea.inactiveBackground",
    "TextField.disabledBackground",
    "TextPane.disabledBackground",
    "TextPane.inactiveBackground",
    "ToggleButton.disabledBackground",
];
/// Keys used in UI delegates that are not set in `BasicLookAndFeel`; default is `textInactiveText`.
const KEYS_INACTIVE_TEXT: &[&str] = &[
    "Button.disabledText",
    "CheckBox.disabledText",
    "CheckBoxMenuItem.disabledForeground",
    "Menu.disabledForeground",
    "MenuItem.disabledForeground",
    "RadioButton.disabledText",
    "RadioButtonMenuItem.disabledForeground",
    "Spinner.disabledForeground",
    "ToggleButton.disabledText",
];

/// Keys to which wildcards (e.g. `*.background`) in properties files are applied.
pub fn keys_allowed_for_wildcard() -> Vec<String> {
    let mut defaults = UIDefaults::new();
    crate::defaults::basic_defaults::init_basic_defaults(&mut defaults);
    let mut keys: Vec<String> = defaults.keys().map(|k| k.to_string()).collect();
    keys.extend(KEYS_CONTROL.iter().chain(KEYS_INACTIVE_TEXT).chain(&["DesktopIcon.foreground"]).map(|k| k.to_string()));
    keys
}

impl LookAndFeel for FlatLaf {
    fn name(&self) -> String {
        self.name.clone()
    }
    fn id(&self) -> String {
        format!("FlatLaf - {}", self.name)
    }
    fn description(&self) -> String {
        self.name.clone()
    }
    fn class_name(&self) -> String {
        self.class_name.clone()
    }
    fn is_dark(&self) -> bool {
        self.dark
    }
    fn supports_window_decorations(&self) -> bool {
        system_info::is_windows_10_or_later() || system_info::is_linux()
    }
    fn get_defaults(&self) -> UIDefaults {
        self.create_defaults()
    }
    fn after_defaults_installed(&self) {
        // update user scale factor from default font
        if let Some(font) = ui_manager::get_font("defaultFont") {
            ui_scale::update_scale_factor_from_font(font.size(), font.family(), true);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Sets the given look and feel as the current one (port of `FlatLaf.setup()`).
pub fn setup(laf: Rc<dyn LookAndFeel>) -> bool {
    ui_manager::set_look_and_feel(laf);
    true
}

/// Returns the current look and feel if it is FlatLaf.
pub fn current_flatlaf() -> Option<Rc<dyn LookAndFeel>> {
    ui_manager::look_and_feel().filter(|l| l.as_any().is::<FlatLaf>())
}

/// Checks whether the current look and feel is dark (port of `FlatLaf.isLafDark()`).
pub fn is_laf_dark() -> bool {
    current_flatlaf().is_some_and(|l| l.is_dark())
}

/// Installs look and feel info (port of `FlatLaf.installLafInfo()`).
pub fn install_laf_info(name: &str, class_name: &str, factory: fn() -> Rc<dyn LookAndFeel>) {
    ui_manager::install_look_and_feel(LookAndFeelInfo { name: name.to_string(), class_name: class_name.to_string(), factory });
}

//---- fonts ----

fn init_fonts(defaults: &mut UIDefaults) {
    let active = Value::Active(Rc::new(ActiveValue::Font(ActiveFont::base())));
    let keys: Vec<String> = defaults.keys().filter(|k| k.ends_with(".font") || k.ends_with("Font")).cloned().collect();
    for key in keys {
        defaults.put(key, active.clone());
    }
    defaults.put("RootPane.font", active.clone());
    defaults.put("TitlePane.font", active);
}

/// Creates a font that is able to display all Unicode characters
/// (port of `FlatLaf.createCompositeFont()`). If the family is not available,
/// the logical `Dialog` family is used.
pub fn create_composite_font(family: &str, style: i32, size: i32) -> Font {
    let family = if crate::fonts::family_exists(family) { family } else { Font::DIALOG };
    Font::new(family, style, size as f32)
}

fn is_fallback_font(font: &Font) -> bool {
    font.family().eq_ignore_ascii_case(Font::DIALOG)
}

fn is_dialog_family(family: &str) -> bool {
    family.eq_ignore_ascii_case(Font::DIALOG)
}

fn init_default_font(defaults: &mut UIDefaults) {
    let mut ui_font: Option<Font> = None;

    if system_info::is_windows() {
        ui_font = Some(create_composite_font("Segoe UI", Font::PLAIN, 12));
    } else if system_info::is_macos() {
        let name = if system_info::is_macos_10_15_catalina_or_later() { "Helvetica Neue" } else { "Lucida Grande" };
        ui_font = Some(create_composite_font(name, Font::PLAIN, 13));
    } else if system_info::is_linux() {
        ui_font = Some(linux_font_policy::get_font());
    }

    let mut ui_font = ui_font.unwrap_or_else(|| create_composite_font(Font::SANS_SERIF, Font::PLAIN, 12));

    // use preferred font family (if specified)
    if let Some(pref) = preferred_font_family() {
        let preferred = create_composite_font(&pref, ui_font.style(), ui_font.size());
        if !is_fallback_font(&preferred) || is_dialog_family(&pref) {
            ui_font = preferred;
        }
    }

    // get/remove "defaultFont" from defaults if set in properties files
    let default_font = defaults.remove("defaultFont");
    match default_font {
        Some(Value::Active(a)) => {
            if let ActiveValue::Font(af) = &*a {
                let base = ui_font.clone();
                ui_font = derive_active_font(af, &base, |size| {
                    crate::util::color_functions::java_round(size as f32 * ui_scale::compute_font_scale_factor(base.size(), base.family()))
                });
            }
        }
        Some(Value::Font(f)) => ui_font = f,
        Some(Value::Lazy(l)) => {
            if let Value::Font(f) = ui_manager::create_lazy_value(&l) {
                ui_font = f;
            }
        }
        _ => {}
    }

    // increase font size if "flatlaf.uiScale" is set
    let size = ui_scale::apply_custom_scale_factor(ui_font.size(), ui_font.family());
    if size != ui_font.size() {
        ui_font = ui_font.derive_size(size as f32);
    }

    // apply zoom factor to font size
    let zoom = ui_scale::zoom_factor();
    if zoom != 1.0 {
        let unzoomed = ui_font.size();
        defaults.put("defaultFont.unzoomedSize", unzoomed);
        let new_size = crate::util::color_functions::java_round(unzoomed as f32 * zoom).max(1);
        ui_font = ui_font.derive_size(new_size as f32);
    }

    defaults.put("defaultFont", ui_font);
}

/// Computes an active font (port of `ActiveFont.createValue()`).
pub fn active_font_create(af: &ActiveFont) -> Option<Font> {
    let mut base: Option<Font> = None;
    if let Some(key) = &af.base_font_key {
        base = ui_manager::lazy_ui_manager_get(key).as_font().cloned();
    }
    if base.is_none() {
        base = ui_manager::get_font("defaultFont");
    }
    if base.is_none() {
        base = match ui_manager::with_look_and_feel_defaults(|d| d.get_raw("Label.font").cloned()) {
            Some(Value::Font(f)) => Some(f),
            _ => None,
        };
    }
    let base = base?;
    Some(derive_active_font(af, &base, ui_scale::scale))
}

/// Derives a font from a base font (port of `ActiveFont.derive()`).
pub fn derive_active_font(af: &ActiveFont, base: &Font, scale: impl Fn(i32) -> i32) -> Font {
    let base_style = base.style();
    let base_size = base.size();

    let new_style = if af.style != -1 {
        af.style
    } else if af.style_change != 0 {
        (base_style & !((af.style_change >> 16) & 0xffff)) | (af.style_change & 0xffff)
    } else {
        base_style
    };

    let mut new_size = if af.absolute_size > 0 {
        scale(af.absolute_size)
    } else if af.relative_size != 0 {
        base_size + scale(af.relative_size)
    } else if af.scale_size > 0.0 {
        crate::util::color_functions::java_round(base_size as f32 * af.scale_size)
    } else {
        base_size
    };
    if new_size <= 0 {
        new_size = 1;
    }

    if let Some(families) = &af.families {
        if !families.is_empty() {
            if let Some(pf) = preferred_family(families) {
                let font = create_composite_font(&pf, new_style, new_size);
                if !is_fallback_font(&font) || is_dialog_family(&pf) {
                    return font;
                }
            }
            for family in families {
                let font = create_composite_font(family, new_style, new_size);
                if !is_fallback_font(&font) || is_dialog_family(family) {
                    return font;
                }
            }
        }
    }

    if new_style != base_style || new_size != base_size {
        if base.name().eq_ignore_ascii_case("Ubuntu Medium") {
            let font = create_composite_font("Ubuntu Medium", new_style, new_size);
            if !is_fallback_font(&font) {
                return font;
            }
        }
        base.derive(new_style, new_size as f32)
    } else {
        base.clone()
    }
}

fn preferred_family(families: &[String]) -> Option<String> {
    for family in families {
        let f = family.to_lowercase();
        if f.ends_with(" light") || f.ends_with("-thin") {
            return preferred_light_font_family();
        }
        if f.ends_with(" semibold") || f.ends_with("-medium") {
            return preferred_semibold_font_family();
        }
        if f.eq_ignore_ascii_case("monospaced") {
            return preferred_monospaced_font_family();
        }
    }
    None
}

/// Creates an active font value with a scale factor (port of `FlatLaf.createActiveFontValue()`).
pub fn create_active_font_value(scale_factor: f32) -> Value {
    Value::Active(Rc::new(ActiveValue::Font(ActiveFont { scale_size: scale_factor, ..ActiveFont::base() })))
}

#[derive(Default)]
struct FontPrefs {
    regular: Option<String>,
    light: Option<String>,
    semibold: Option<String>,
    monospaced: Option<String>,
}

static FONT_PREFS: RwLock<FontPrefs> = RwLock::new(FontPrefs { regular: None, light: None, semibold: None, monospaced: None });

pub fn preferred_font_family() -> Option<String> {
    FONT_PREFS.read().unwrap().regular.clone()
}
pub fn set_preferred_font_family(f: Option<&str>) {
    FONT_PREFS.write().unwrap().regular = f.map(String::from);
}
pub fn preferred_light_font_family() -> Option<String> {
    FONT_PREFS.read().unwrap().light.clone()
}
pub fn set_preferred_light_font_family(f: Option<&str>) {
    FONT_PREFS.write().unwrap().light = f.map(String::from);
}
pub fn preferred_semibold_font_family() -> Option<String> {
    FONT_PREFS.read().unwrap().semibold.clone()
}
pub fn set_preferred_semibold_font_family(f: Option<&str>) {
    FONT_PREFS.write().unwrap().semibold = f.map(String::from);
}
pub fn preferred_monospaced_font_family() -> Option<String> {
    FONT_PREFS.read().unwrap().monospaced.clone()
}
pub fn set_preferred_monospaced_font_family(f: Option<&str>) {
    FONT_PREFS.write().unwrap().monospaced = f.map(String::from);
}

/// Adds the default color palette for action and object icons (port of `FlatLaf.initIconColors()`).
pub fn init_icon_colors(defaults: &mut UIDefaults, dark: bool) {
    for c in icon_colors::FlatIconColors::values() {
        if c.light == !dark || c.dark == dark {
            defaults.put(c.key, Color::from_rgb_u32(c.rgb));
        }
    }
}

//---- prefixes ----

static PLATFORM_PREFIXES: RwLock<Option<HashSet<String>>> = RwLock::new(None);
static SPECIAL_PREFIXES: RwLock<Option<HashSet<String>>> = RwLock::new(None);

/// `[dark]` or `[light]`.
pub fn ui_key_light_or_dark_prefix(dark: bool) -> &'static str {
    if dark {
        "[dark]"
    } else {
        "[light]"
    }
}

/// Platform prefixes used in properties files (port of `FlatLaf.getUIKeyPlatformPrefixes()`).
pub fn ui_key_platform_prefixes() -> HashSet<String> {
    if let Some(p) = PLATFORM_PREFIXES.read().unwrap().as_ref() {
        return p.clone();
    }
    compute_platform_prefixes()
}

fn compute_platform_prefixes() -> HashSet<String> {
    let mut set = HashSet::new();
    set.insert(
        match system_info::platform() {
            system_info::Platform::Windows => "[win]",
            system_info::Platform::MacOS => "[mac]",
            system_info::Platform::Linux => "[linux]",
            system_info::Platform::Unknown => "[unknown]",
        }
        .to_string(),
    );
    if system_info::is_linux() {
        if system_info::is_gnome() {
            set.insert("[gnome]".to_string());
        } else if system_info::is_kde() {
            set.insert("[kde]".to_string());
        }
        if let Ok(desktop) = std::env::var("XDG_CURRENT_DESKTOP") {
            for d in crate::util::string_utils::split(&desktop.to_lowercase(), ':', true, true) {
                set.insert(format!("[{}]", d));
            }
        }
    }
    set
}

/// Sets custom platform prefixes (`None` restores the computed defaults).
pub fn set_ui_key_platform_prefixes(prefixes: Option<HashSet<String>>) {
    *PLATFORM_PREFIXES.write().unwrap() = prefixes;
}

/// Adds a platform prefix (must be enclosed in `[` `]`).
pub fn add_ui_key_platform_prefix(prefix: &str) {
    let mut set = ui_key_platform_prefixes();
    set.insert(prefix.to_string());
    set_ui_key_platform_prefixes(Some(set));
}

/// Special prefixes preserved in UI defaults (default: `[style]`).
pub fn ui_key_special_prefixes() -> HashSet<String> {
    if let Some(p) = SPECIAL_PREFIXES.read().unwrap().as_ref() {
        return p.clone();
    }
    let mut set = HashSet::new();
    set.insert("[style]".to_string());
    set
}

pub fn add_ui_key_special_prefix(prefix: &str) {
    let mut set = ui_key_special_prefixes();
    set.insert(prefix.to_string());
    *SPECIAL_PREFIXES.write().unwrap() = Some(set);
}

//---- system color getter ----

type SystemColorGetter = Box<dyn Fn(&str) -> Option<Color> + Send + Sync>;
static SYSTEM_COLOR_GETTER: RwLock<Option<SystemColorGetter>> = RwLock::new(None);

/// Sets a system color getter used by the `systemColor()` function in properties files.
pub fn set_system_color_getter(getter: Option<SystemColorGetter>) {
    *SYSTEM_COLOR_GETTER.write().unwrap() = getter;
}

pub fn has_system_color_getter() -> bool {
    SYSTEM_COLOR_GETTER.read().unwrap().is_some()
}

pub fn system_color(name: &str) -> Option<Color> {
    SYSTEM_COLOR_GETTER.read().unwrap().as_ref().and_then(|g| g(name))
}

//---- global extra defaults ----

static GLOBAL_EXTRA_DEFAULTS: RwLock<Option<IndexMap<String, String>>> = RwLock::new(None);

pub fn global_extra_defaults() -> Option<IndexMap<String, String>> {
    GLOBAL_EXTRA_DEFAULTS.read().unwrap().clone()
}

/// Sets extra defaults (properties syntax) applied to all FlatLaf themes.
pub fn set_global_extra_defaults(extra: Option<IndexMap<String, String>>) {
    *GLOBAL_EXTRA_DEFAULTS.write().unwrap() = extra;
}

/// Parses a single value in properties syntax (port of `FlatLaf.parseDefaultsValue()`).
pub fn parse_defaults_value(key: &str, value: &str, java_type: Option<loader::JavaType>) -> Result<Value, String> {
    let resolved = loader::resolve_value_from_ui_manager(value)?;
    let resolver = |v: &str| loader::resolve_value_from_ui_manager(v);
    loader::parse_value_full(key, &resolved, java_type, &mut loader::ValueType::Unknown, &resolver)
}

//---- custom defaults sources ----

/// A source of custom properties files (port of `FlatLaf.registerCustomDefaultsSource()`).
pub trait CustomDefaultsSource: Send + Sync {
    /// Returns properties text for a look and feel class (simple name), if any.
    fn load(&self, laf_class: &str) -> Option<String>;
    fn id(&self) -> String;
}

struct FolderSource(std::path::PathBuf);
impl CustomDefaultsSource for FolderSource {
    fn load(&self, laf_class: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(format!("{}.properties", laf_class))).ok()
    }
    fn id(&self) -> String {
        format!("folder:{}", self.0.display())
    }
}

struct MapSource(String, std::collections::HashMap<String, String>);
impl CustomDefaultsSource for MapSource {
    fn load(&self, laf_class: &str) -> Option<String> {
        self.1.get(laf_class).cloned()
    }
    fn id(&self) -> String {
        format!("map:{}", self.0)
    }
}

static CUSTOM_SOURCES: RwLock<Vec<std::sync::Arc<dyn CustomDefaultsSource>>> = RwLock::new(Vec::new());

/// Registers a folder that contains properties files named like the look and feel classes
/// (e.g. `FlatLaf.properties`, `FlatLightLaf.properties`).
pub fn register_custom_defaults_source_folder(folder: impl Into<std::path::PathBuf>) {
    register_custom_defaults_source(std::sync::Arc::new(FolderSource(folder.into())));
}

/// Unregisters a folder source.
pub fn unregister_custom_defaults_source_folder(folder: impl Into<std::path::PathBuf>) {
    let id = FolderSource(folder.into()).id();
    CUSTOM_SOURCES.write().unwrap().retain(|s| s.id() != id);
}

/// Registers in-memory properties files (key is the look and feel class simple name).
/// This is the Rust replacement for registering a package with properties resources.
pub fn register_custom_defaults_source_map(name: &str, files: std::collections::HashMap<String, String>) {
    register_custom_defaults_source(std::sync::Arc::new(MapSource(name.to_string(), files)));
}

pub fn unregister_custom_defaults_source_map(name: &str) {
    let id = format!("map:{}", name);
    CUSTOM_SOURCES.write().unwrap().retain(|s| s.id() != id);
}

pub fn register_custom_defaults_source(source: std::sync::Arc<dyn CustomDefaultsSource>) {
    let mut s = CUSTOM_SOURCES.write().unwrap();
    let id = source.id();
    if !s.iter().any(|x| x.id() == id) {
        s.push(source);
    }
}

/// Unregisters the source with the given ID ([`CustomDefaultsSource::id`]).
pub fn unregister_custom_defaults_source(id: &str) {
    CUSTOM_SOURCES.write().unwrap().retain(|s| s.id() != id);
}

pub fn custom_defaults_sources() -> Vec<std::sync::Arc<dyn CustomDefaultsSource>> {
    CUSTOM_SOURCES.read().unwrap().clone()
}

//---- updates ----

/// Updates the UI of all components of all windows (port of `FlatLaf.updateUI()`).
pub fn update_ui() {
    for w in window::all_windows() {
        w.update_component_tree_ui();
    }
    for p in crate::ui::popup::all_popups() {
        p.container().update_component_tree_ui();
    }
    revalidate_and_repaint_all_frames_and_dialogs();
}

/// Same as [`update_ui`], but runs later on the UI thread.
pub fn update_ui_later() {
    crate::ui::timer::invoke_later(update_ui);
}

pub fn revalidate_and_repaint_all_frames_and_dialogs() {
    for w in window::all_windows() {
        w.revalidate();
        w.repaint();
    }
}

pub fn repaint_all_frames_and_dialogs() {
    for w in window::all_windows() {
        w.repaint();
    }
}

/// Invoked by [`ui_scale::set_zoom_factor`] to update the default font.
pub(crate) fn on_zoom_changed(old_zoom: f32, zoom: f32) {
    if current_flatlaf().is_none() {
        return;
    }
    let font = ui_manager::with_look_and_feel_defaults(|d| d.get_raw("defaultFont").cloned());
    let Some(Value::Font(font)) = font else { return };
    let mut unzoomed = ui_manager::with_look_and_feel_defaults(|d| d.get_raw("defaultFont.unzoomedSize").and_then(|v| v.as_int()).unwrap_or(0));
    if unzoomed == 0 {
        unzoomed = font.size();
        ui_manager::with_look_and_feel_defaults(|d| d.put("defaultFont.unzoomedSize", unzoomed));
    }
    let app_font = ui_manager::user_defaults().get_raw("defaultFont").cloned();
    let new_size = crate::util::color_functions::java_round(unzoomed as f32 * zoom).max(1);
    ui_manager::with_look_and_feel_defaults(|d| d.put("defaultFont", font.derive_size(new_size as f32)));
    if let Some(Value::Font(app)) = app_font {
        let new_app = crate::util::color_functions::java_round((app.size() as f32 / old_zoom) * zoom).max(1);
        ui_manager::put("defaultFont", app.derive_size(new_app as f32));
    }
}

//---- mnemonics ----

static SHOW_MNEMONICS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn is_show_mnemonics() -> bool {
    SHOW_MNEMONICS.load(std::sync::atomic::Ordering::Relaxed) || !ui_manager::get_bool("Component.hideMnemonics")
}

/// Whether mnemonics have been made visible with [`show_mnemonics`].
pub fn is_mnemonics_shown() -> bool {
    SHOW_MNEMONICS.load(std::sync::atomic::Ordering::Relaxed)
}

thread_local! {
    static BEEP_HANDLER: std::cell::Cell<Option<fn()>> = const { std::cell::Cell::new(None) };
}

/// Sets the function that plays the system beep. This is done by the windowing layer.
pub fn set_beep_handler(f: Option<fn()>) {
    BEEP_HANDLER.set(f);
}

/// Invoked if the user attempts an invalid operation. Plays the system beep
/// (`LookAndFeel.provideErrorFeedback()`).
pub fn provide_error_feedback(_c: Option<crate::ui::component::Component>) {
    if let Some(f) = BEEP_HANDLER.get() {
        f();
    }
}

pub fn show_mnemonics() {
    SHOW_MNEMONICS.store(true, std::sync::atomic::Ordering::Relaxed);
    repaint_all_frames_and_dialogs();
}

pub fn hide_mnemonics() {
    SHOW_MNEMONICS.store(false, std::sync::atomic::Ordering::Relaxed);
    repaint_all_frames_and_dialogs();
}

/// Whether title bars that are painted by the look and feel support the features of the operating system
/// (e.g. moving and resizing windows, shadow and snapping on Windows).
pub fn supports_native_window_decorations() -> bool {
    system_info::is_windows_10_or_later() && system_properties::get_boolean(system_properties::USE_NATIVE_LIBRARY, true)
}

/// Whether native window decorations are used (`TitlePane.useWindowDecorations`).
pub fn is_use_native_window_decorations() -> bool {
    ui_manager::get_bool("TitlePane.useWindowDecorations")
}

pub fn set_use_native_window_decorations(enabled: bool) {
    ui_manager::put("TitlePane.useWindowDecorations", enabled);
    revalidate_and_repaint_all_frames_and_dialogs();
}
